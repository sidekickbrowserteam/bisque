//! Hover intent: open a popup when the pointer hovers its trigger (after a delay, or once the
//! pointer rests), and keep it open while the pointer travels to it, using a **safe polygon**:
//! the triangle from where the pointer left the trigger to the popup's near edge, plus the gap
//! between them. Closing when the pointer leaves both is optionally delayed.
//!
//! Ported from Floating UI `useHover` + `safePolygon` (as maintained in Base UI) and
//! `FloatingDelayGroup`; the grace-area use for submenus follows Radix Menu. See PORTED.md.
//!
//! ## Frame sampling
//! The DOM reports `mousemove` only when the pointer moves. egui runs frames, and a frame can
//! come with the pointer standing still (an animation, a repaint). Speed is therefore only
//! measured between samples where the pointer *moved*; standing still is caught by the intent
//! timeout instead. The caller must repaint at [`HoverIntent::next_deadline`] so timers fire
//! when nothing else happens.
//!
//! Times are in seconds (egui's `input.time`); distances in logical points.

use crate::geometry::{Point, Rect, Side};
use crate::modality::PointerType;

/// How long the pointer may stand still inside the safe polygon before the popup closes
/// (Floating UI: 40 ms).
pub const INTENT_TIMEOUT: f64 = 0.040;
/// Slower than this (points per second) inside the safe polygon counts as not heading for the
/// popup (Floating UI: 0.1 px/ms).
pub const SLOW_SPEED: f32 = 100.0;
/// Pointer jitter below this distance (squared) doesn't restart the rest timer (Floating UI).
const TREMOR_SQ: f32 = 2.0;
/// Floating UI's polygon buffer.
const BUFFER: f32 = 0.5;

/// When hover opens and closes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoverConfig {
    /// Seconds the pointer must stay on the trigger before it opens.
    pub open_delay: f64,
    /// Seconds between the pointer leaving (trigger, popup and safe area) and closing.
    pub close_delay: f64,
    /// If > 0: open once the pointer has rested this long on the trigger (small jitter ignored).
    /// With an `open_delay` too, whichever comes first opens it.
    pub rest: f64,
    /// Keep the popup open while the pointer travels to it through the safe polygon.
    pub safe_polygon: bool,
    /// Ignore touch: hover means nothing on a touch screen (tooltips, hover cards).
    pub mouse_only: bool,
}

impl HoverConfig {
    /// Submenus: Base UI and Radix open after 100 ms; the safe polygon lets the pointer cross
    /// sibling items on its way.
    pub const SUBMENU: Self = Self { open_delay: 0.1, close_delay: 0.0, rest: 0.0, safe_polygon: true, mouse_only: false };
    /// Tooltips: Base UI's 600 ms. Hoverable (WCAG 1.4.13), so the pointer can reach the text.
    pub const TOOLTIP: Self = Self { open_delay: 0.6, close_delay: 0.0, rest: 0.0, safe_polygon: true, mouse_only: true };
    /// Hover cards (Base UI PreviewCard): 600 ms in, 300 ms out.
    pub const HOVER_CARD: Self = Self { open_delay: 0.6, close_delay: 0.3, rest: 0.0, safe_polygon: true, mouse_only: true };
    /// A popover that also opens on hover (Base UI `openOnHover`): 300 ms.
    pub const POPOVER: Self = Self { open_delay: 0.3, close_delay: 0.0, rest: 0.0, safe_polygon: true, mouse_only: false };
}

/// The pointer, as the caller sees it this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoverPointer {
    /// Where it is.
    pub at: Point,
    /// Mouse, pen or touch.
    pub kind: PointerType,
    /// Is it over the trigger (hit-tested by the caller, so popups on top count)?
    pub over_reference: bool,
    /// Is it over the popup?
    pub over_floating: bool,
}

/// One frame's input.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoverFrame {
    /// Now, in seconds.
    pub now: f64,
    /// The pointer; `None` when it left the window.
    pub pointer: Option<HoverPointer>,
    /// The trigger's rectangle.
    pub reference: Rect,
    /// The popup's rectangle while it is shown.
    pub floating: Option<Rect>,
    /// The side of the trigger the popup is on (after any flip).
    pub side: Side,
    /// A popup opened from this one (a submenu) is open: hover never closes this one then.
    pub child_open: bool,
}

/// What the caller must do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverEffect {
    /// Open the popup.
    Open,
    /// Close the popup.
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Exit {
    /// Where the pointer left the trigger (on its edge).
    at: Point,
    /// The pointer reached the popup since leaving.
    landed: bool,
    /// The last sample where the pointer moved.
    last: Option<(Point, f64)>,
}

/// The hover-intent machine for one trigger and its popup.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HoverIntent {
    open: bool,
    /// Opened by something other than hover (click, keyboard, code): hover doesn't close it.
    sticky: bool,
    /// Closed while the pointer was on the trigger (Escape, a click): stay closed until it leaves.
    suppressed: bool,
    was_over_reference: bool,
    /// The last pointer sample over the trigger (to find where it crossed the edge).
    last_inside: Option<Point>,
    open_at: Option<f64>,
    rest_at: Option<f64>,
    rest_from: Option<Point>,
    close_at: Option<f64>,
    exit: Option<Exit>,
    /// The pointer is in the safe area on its way to the popup.
    traversing: bool,
    intent_at: Option<f64>,
}

impl HoverIntent {
    /// Is the popup open?
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Is the pointer travelling from the trigger to the popup through the safe area? A menu
    /// ignores hover on sibling items meanwhile (Radix's pointer grace), so a diagonal move to a
    /// submenu doesn't switch submenus.
    pub fn is_traversing(&self) -> bool {
        self.open && self.traversing
    }

    /// The earliest time something may change without input. Repaint then (egui:
    /// `request_repaint_after`). Always later than the last frame's `now`.
    pub fn next_deadline(&self) -> Option<f64> {
        [self.open_at, self.rest_at, self.close_at, self.intent_at].into_iter().flatten().reduce(f64::min)
    }

    /// Something other than hover opened or closed the popup: a click, a key, code, Escape.
    /// A popup opened this way isn't closed by hover; one closed while the pointer is on the
    /// trigger stays closed until the pointer leaves (WCAG 1.4.13: dismissed content doesn't
    /// come back by itself).
    pub fn set_open(&mut self, open: bool) {
        let (over, last_inside) = (self.was_over_reference, self.last_inside);
        *self = Self { open, sticky: open, suppressed: !open && over, was_over_reference: over, last_inside, ..Self::default() };
    }

    /// Feed one frame.
    pub fn update(&mut self, config: &HoverConfig, frame: &HoverFrame, out: &mut Vec<HoverEffect>) {
        let now = frame.now;
        let pointer = frame.pointer.filter(|p| !(config.mouse_only && p.kind == PointerType::Touch));
        let over_reference = pointer.is_some_and(|p| p.over_reference);
        let entered = over_reference && !self.was_over_reference;
        self.was_over_reference = over_reference;
        if !over_reference {
            self.suppressed = false;
        }
        let last_inside = self.last_inside;
        self.last_inside = pointer.filter(|p| p.over_reference).map(|p| p.at).or(last_inside);

        if !self.open {
            self.close_at = None;
            self.exit = None;
            self.traversing = false;
            self.intent_at = None;
            match pointer.filter(|p| p.over_reference && !self.suppressed) {
                None => {
                    self.open_at = None;
                    self.rest_at = None;
                    self.rest_from = None;
                }
                Some(p) if p.kind == PointerType::Touch => self.open_now(out),
                Some(p) => {
                    if entered {
                        if config.open_delay > 0.0 {
                            self.open_at = Some(now + config.open_delay);
                        } else if config.rest <= 0.0 {
                            self.open_now(out);
                            return;
                        }
                    }
                    if config.rest > 0.0 {
                        let moved = self.rest_from.is_none_or(|from| from.distance_sq(p.at) >= TREMOR_SQ);
                        if moved {
                            self.rest_from = Some(p.at);
                            self.rest_at = Some(now + config.rest);
                        }
                    }
                    let due = |t: Option<f64>| t.is_some_and(|t| now >= t);
                    if due(self.open_at) || due(self.rest_at) {
                        self.open_now(out);
                    }
                }
            }
            return;
        }

        if self.sticky {
            return;
        }
        self.open_at = None;
        self.rest_at = None;
        let over_floating = pointer.is_some_and(|p| p.over_floating) && frame.floating.is_some();
        self.traversing = false;
        self.intent_at = None;

        let keep = if over_reference {
            self.exit = None;
            true
        } else if over_floating {
            let at = pointer.map_or(Point::default(), |p| p.at);
            self.exit.get_or_insert(Exit { at: exit_point(frame.reference, last_inside, at), landed: true, last: None }).landed = true;
            true
        } else if frame.child_open {
            true
        } else {
            match (pointer, frame.floating) {
                (Some(p), Some(floating)) if config.safe_polygon => {
                    self.exit.get_or_insert(Exit { at: exit_point(frame.reference, last_inside, p.at), landed: false, last: None });
                    self.in_safe_area(p.at, now, frame.reference, floating, frame.side)
                }
                _ => false,
            }
        };

        if keep {
            self.close_at = None;
        } else {
            self.traversing = false;
            self.intent_at = None;
            let at = *self.close_at.get_or_insert(now + config.close_delay);
            if now >= at {
                self.open = false;
                self.close_at = None;
                self.exit = None;
                out.push(HoverEffect::Close);
            }
        }
    }

    fn open_now(&mut self, out: &mut Vec<HoverEffect>) {
        self.open = true;
        self.open_at = None;
        self.rest_at = None;
        self.rest_from = None;
        out.push(HoverEffect::Open);
    }

    /// Base UI's `safePolygon` handler for one pointer sample outside both elements.
    fn in_safe_area(&mut self, at: Point, now: f64, reference: Rect, floating: Rect, side: Side) -> bool {
        let exit = self.exit.get_or_insert(Exit { at: reference.clamp(at), landed: false, last: None });


        // Leaving through the side away from the popup.
        let e = exit.at;
        let away = match side {
            Side::Top => e.y >= reference.bottom() - 1.0,
            Side::Bottom => e.y <= reference.y + 1.0,
            Side::Left => e.x >= reference.right() - 1.0,
            Side::Right => e.x <= reference.x + 1.0,
        };
        if away {
            return false;
        }

        if in_trough(at, reference, floating, side) {
            // Crossing the gap is always fine; the sample still counts for speed.
            exit.last = Some((at, now));
            self.traversing = !exit.landed;
            return true;
        }
        if exit.landed && !reference.contains(at) {
            return false;
        }

        // Intent: heading for the popup, not idling. Only samples where the pointer moved count.
        match exit.last {
            Some((last, t)) if last != at => {
                let elapsed = (now - t) as f32;
                if elapsed > 0.0 && last.distance_sq(at) < (elapsed * SLOW_SPEED).powi(2) {
                    return false;
                }
                exit.last = Some((at, now));
            }
            Some((_, t)) => {
                if now - t >= INTENT_TIMEOUT {
                    return false;
                }
            }
            None => exit.last = Some((at, now)),
        }

        if !in_triangle(at, exit.at, floating) {
            return false;
        }
        self.traversing = true;
        let moved_at = exit.last.map_or(now, |(_, t)| t);
        if !exit.landed {
            self.intent_at = Some((moved_at + INTENT_TIMEOUT).max(now + f64::EPSILON));
        }
        true
    }
}

/// Where the pointer crossed the trigger's edge, going from `inside` (the last sample over it) to
/// `outside` (the first sample off it). The DOM reports this point with `mouseleave`; frames can
/// sample far past the edge, so it is computed. Without an inside sample, the nearest edge point.
fn exit_point(reference: Rect, inside: Option<Point>, outside: Point) -> Point {
    let Some(a) = inside.filter(|p| reference.contains(*p)) else { return reference.clamp(outside) };
    let (dx, dy) = (outside.x - a.x, outside.y - a.y);
    let mut t = 1.0f32;
    if dx > 0.0 {
        t = t.min((reference.right() - a.x) / dx);
    } else if dx < 0.0 {
        t = t.min((reference.x - a.x) / dx);
    }
    if dy > 0.0 {
        t = t.min((reference.bottom() - a.y) / dy);
    } else if dy < 0.0 {
        t = t.min((reference.y - a.y) / dy);
    }
    let t = t.clamp(0.0, 1.0);
    reference.clamp(Point::new(a.x + dx * t, a.y + dy * t))
}

/// The rectangle bridging the gap between trigger and popup, as wide as the narrower of the two.
fn in_trough(p: Point, reference: Rect, floating: Rect, side: Side) -> bool {
    let wider = floating.width > reference.width;
    let taller = floating.height > reference.height;
    let (left, right) = if wider { (reference.x, reference.right()) } else { (floating.x, floating.right()) };
    let (top, bottom) = if taller { (reference.y, reference.bottom()) } else { (floating.y, floating.bottom()) };
    let within = |v: f32, a: f32, b: f32| v >= a.min(b) && v <= a.max(b);
    match side {
        Side::Top => within(p.x, left, right) && within(p.y, reference.y + 1.0, floating.bottom() - 1.0),
        Side::Bottom => within(p.x, left, right) && within(p.y, floating.y + 1.0, reference.bottom() - 1.0),
        Side::Left => within(p.y, top, bottom) && within(p.x, floating.right() - 1.0, reference.x + 1.0),
        Side::Right => within(p.y, top, bottom) && within(p.x, reference.right() - 1.0, floating.x + 1.0),
    }
}

/// The safe area beyond the trough: the convex hull of a small square around the exit point
/// and the popup's four corners. Where the popup faces the trigger this is Floating UI's
/// triangle to the near edge plus the popup itself.
///
/// Deviation from Base UI, found by `tests/battle_hover.rs`: Base UI's quadrilateral reaches
/// only the popup's near edge and leans along the placement side, so a straight move to a popup
/// shifted off the trigger's span (entering it through its side, or leaving the trigger through
/// a corner) closes it. The hull contains every straight path from the exit point into the
/// popup, for any geometry, because it contains the hull of the exit point and the popup.
fn in_triangle(p: Point, exit: Point, floating: Rect) -> bool {
    let b = BUFFER;
    let points = [
        Point::new(exit.x - b, exit.y - b),
        Point::new(exit.x + b, exit.y - b),
        Point::new(exit.x + b, exit.y + b),
        Point::new(exit.x - b, exit.y + b),
        Point::new(floating.x, floating.y),
        Point::new(floating.right(), floating.y),
        Point::new(floating.right(), floating.bottom()),
        Point::new(floating.x, floating.bottom()),
    ];
    let (hull, n) = convex_hull(points);
    point_in_polygon(p, &hull[..n])
}

/// Andrew's monotone chain (Radix's `getHull`). Returns the hull and its length.
fn convex_hull<const N: usize>(mut pts: [Point; N]) -> ([Point; 16], usize) {
    pts.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let cross = |o: Point, a: Point, b: Point| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut hull = [Point::default(); 16];
    let mut k = 0;
    for &p in pts.iter() {
        while k >= 2 && cross(hull[k - 2], hull[k - 1], p) <= 0.0 {
            k -= 1;
        }
        hull[k] = p;
        k += 1;
    }
    let lower = k + 1;
    for &p in pts.iter().rev().skip(1) {
        while k >= lower && cross(hull[k - 2], hull[k - 1], p) <= 0.0 {
            k -= 1;
        }
        hull[k] = p;
        k += 1;
    }
    (hull, k.saturating_sub(1))
}

/// Ray casting (crossing-number) point-in-polygon test.
pub fn point_in_polygon(p: Point, polygon: &[Point]) -> bool {
    let mut inside = false;
    let mut j = polygon.len().wrapping_sub(1);
    for i in 0..polygon.len() {
        let (a, b) = (polygon[i], polygon[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Delay groups (Floating UI `FloatingDelayGroup`, Base UI `TooltipProvider`, React Aria's
/// tooltip warm-up/cool-down): once one tooltip in the group is open, moving to another opens it
/// at once and closes the first at once; for `timeout` seconds after the last one closed, the
/// next still opens at once.
#[derive(Clone, Debug, PartialEq)]
pub struct DelayGroup<Id> {
    current: Option<Id>,
    instant_until: f64,
    /// Seconds after the last close during which the next opens instantly.
    pub timeout: f64,
}

impl<Id: PartialEq + Clone> DelayGroup<Id> {
    /// Base UI's TooltipProvider timeout (400 ms).
    pub const TOOLTIP_TIMEOUT: f64 = 0.4;

    /// A group with this skip window.
    pub fn new(timeout: f64) -> Self {
        Self { current: None, instant_until: f64::NEG_INFINITY, timeout }
    }

    /// Is the group warm (one open, or one closed within the timeout)? Then opening is
    /// instant, and an animation can be skipped (Base UI `data-instant`).
    pub fn is_instant(&self, now: f64) -> bool {
        self.current.is_some() || now < self.instant_until
    }

    /// The configuration to use for a member now: no open delay while the group is warm.
    pub fn config(&self, config: HoverConfig, now: f64) -> HoverConfig {
        if self.is_instant(now) {
            HoverConfig { open_delay: 0.0, rest: 0.0, ..config }
        } else {
            config
        }
    }

    /// `id` opened. Returns the member that must close now (the previously open one).
    pub fn opened(&mut self, id: Id) -> Option<Id> {
        match self.current.replace(id.clone()) {
            Some(previous) if previous != id => Some(previous),
            _ => None,
        }
    }

    /// `id` closed.
    pub fn closed(&mut self, id: &Id, now: f64) {
        if self.current.as_ref() == Some(id) {
            self.current = None;
            self.instant_until = now + self.timeout;
        }
    }
}

#[cfg(test)]
mod tests;
