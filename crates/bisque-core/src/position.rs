//! Anchored positioning: where to put a popup (menu, listbox, tooltip, popover) next to the thing
//! that opened it, so it stays on screen.
//!
//! A port of Floating UI's core (`@floating-ui/core`: `computePosition`, `detectOverflow`, and the
//! `offset`, `flip`, `shift` + `limitShift`, `size`, `arrow` and `hide` middleware). The algorithm,
//! the middleware order and the *reset loop* are kept as they are: a middleware may ask to start
//! over with a new placement (flip) or new sizes (size), and the whole chain runs again, at most
//! [`MAX_RESETS`] times. That is what makes flip, shift and size cooperate.
//!
//! Differences from the web: there is one clipping boundary (the window or screen, minus whatever
//! the caller subtracts), not a chain of scrolling ancestors; there is no CSS scale; and `size`
//! can fit the popup into the space itself instead of calling back into the page.
//!
//! [`Config::popup`] is the default used by Bisque's components; it matches Base UI's Positioner
//! (`useAnchorPositioning.ts`): 5 pt collision padding, flip side first, then try the other axis
//! (`fallbackAxisSideDirection: 'end'`), flip alignment only along its own axis, shift along the
//! anchor but stay attached to it (`limitShift`).

use crate::geometry::{Axis, Rect, Side, Sides};

/// How many times the middleware chain may start over (Floating UI's `MAX_RESET_COUNT`).
pub const MAX_RESETS: usize = 50;

/// How a popup lines up with its anchor along the anchor's edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Align {
    /// Line up the start edges (left edges for top/bottom, flipped in right-to-left layouts).
    Start,
    /// Centered on the anchor.
    #[default]
    Center,
    /// Line up the end edges.
    End,
}

impl Align {
    fn opposite(self) -> Align {
        match self {
            Align::Start => Align::End,
            Align::End => Align::Start,
            Align::Center => Align::Center,
        }
    }
}

/// Which side of the anchor the popup goes on, and how it lines up (`bottom-start` etc.).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Placement {
    /// The side of the anchor.
    pub side: Side,
    /// Alignment along that side.
    pub align: Align,
}

impl Placement {
    /// A placement.
    pub const fn new(side: Side, align: Align) -> Self {
        Self { side, align }
    }
    /// Below, centered.
    pub const BOTTOM: Self = Self::new(Side::Bottom, Align::Center);
    /// Below, start edges lined up (the usual dropdown).
    pub const BOTTOM_START: Self = Self::new(Side::Bottom, Align::Start);
    /// Below, end edges lined up.
    pub const BOTTOM_END: Self = Self::new(Side::Bottom, Align::End);
    /// Above, centered (the usual tooltip).
    pub const TOP: Self = Self::new(Side::Top, Align::Center);
    /// Above, start edges lined up.
    pub const TOP_START: Self = Self::new(Side::Top, Align::Start);
    /// Above, end edges lined up.
    pub const TOP_END: Self = Self::new(Side::Top, Align::End);
    /// To the right, centered.
    pub const RIGHT: Self = Self::new(Side::Right, Align::Center);
    /// To the right, top edges lined up (the usual submenu).
    pub const RIGHT_START: Self = Self::new(Side::Right, Align::Start);
    /// To the right, bottom edges lined up.
    pub const RIGHT_END: Self = Self::new(Side::Right, Align::End);
    /// To the left, centered.
    pub const LEFT: Self = Self::new(Side::Left, Align::Center);
    /// To the left, top edges lined up.
    pub const LEFT_START: Self = Self::new(Side::Left, Align::Start);
    /// To the left, bottom edges lined up.
    pub const LEFT_END: Self = Self::new(Side::Left, Align::End);

    /// The axis the popup moves along to get away from the anchor.
    pub fn side_axis(self) -> Axis {
        self.side.axis()
    }

    /// The axis along the anchor's edge.
    pub fn align_axis(self) -> Axis {
        self.side.axis().other()
    }

    fn opposite(self) -> Self {
        Self::new(self.side.opposite(), self.align)
    }

    fn opposite_align(self) -> Self {
        Self::new(self.side, self.align.opposite())
    }
}

/// Distance between the popup and its anchor (Floating UI `offset`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Offset {
    /// Away from the anchor (the gap).
    pub main: f32,
    /// Along the anchor's edge (a nudge).
    pub cross: f32,
    /// Like `cross`, but only for start/end alignments, and towards the inside for `End`.
    pub alignment: Option<f32>,
}

/// Whether and how `flip` checks the axis along the anchor's edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CrossAxis {
    /// Don't check it.
    Off,
    /// Check it for every candidate placement.
    #[default]
    On,
    /// Check it only while trying placements on the initial axis (Base UI's choice).
    Alignment,
}

/// What `flip` falls back to when no placement fits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FallbackStrategy {
    /// The placement that overflows least.
    #[default]
    BestFit,
    /// The placement asked for.
    Initial,
}

/// Move to another side when there's no room (Floating UI `flip`).
#[derive(Clone, Debug, PartialEq)]
pub struct Flip {
    /// Check overflow away from the anchor.
    pub main_axis: bool,
    /// Check overflow along the anchor's edge.
    pub cross_axis: CrossAxis,
    /// Placements to try, in order, after the initial one. `None` derives them.
    pub fallbacks: Option<Vec<Placement>>,
    /// When nothing fits.
    pub fallback_strategy: FallbackStrategy,
    /// Also try the sides on the other axis, starting from `Start` (left/top) or `End`
    /// (right/bottom). `None` never leaves the initial axis.
    pub fallback_axis_side: Option<Align>,
    /// Also try the opposite alignment.
    pub flip_alignment: bool,
    /// Keep this far from the boundary.
    pub padding: Sides,
}

impl Default for Flip {
    fn default() -> Self {
        Self {
            main_axis: true,
            cross_axis: CrossAxis::On,
            fallbacks: None,
            fallback_strategy: FallbackStrategy::BestFit,
            fallback_axis_side: None,
            flip_alignment: true,
            padding: Sides::default(),
        }
    }
}

/// Keep the shifted popup touching its anchor (Floating UI `limitShift`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimitShift {
    /// How far before the anchor's far edge to stop, along the anchor's edge.
    pub main_offset: f32,
    /// The same on the other axis.
    pub cross_offset: f32,
    /// Limit along the anchor's edge.
    pub main_axis: bool,
    /// Limit away from the anchor.
    pub cross_axis: bool,
}

impl Default for LimitShift {
    fn default() -> Self {
        Self { main_offset: 0.0, cross_offset: 0.0, main_axis: true, cross_axis: true }
    }
}

/// Slide along the anchor's edge to stay on screen (Floating UI `shift`).
/// Note Floating UI's naming: `main_axis` here is the axis *along* the anchor's edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shift {
    /// Slide along the anchor's edge.
    pub main_axis: bool,
    /// Slide away from / over the anchor too.
    pub cross_axis: bool,
    /// Stop sliding before the popup detaches from the anchor.
    pub limit: Option<LimitShift>,
    /// Keep this far from the boundary.
    pub padding: Sides,
}

impl Default for Shift {
    fn default() -> Self {
        Self { main_axis: true, cross_axis: false, limit: None, padding: Sides::default() }
    }
}

/// Measure the room left on screen (Floating UI `size`). The result is in
/// [`Position::available_width`] / [`Position::available_height`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    /// Also shrink the popup's width to the room left (like `max-width: var(--available-width)`).
    pub fit_width: bool,
    /// Also shrink the popup's height to the room left (the usual scrolling list).
    pub fit_height: bool,
    /// Keep this far from the boundary.
    pub padding: Sides,
}

/// Point an arrow at the anchor (Floating UI `arrow`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Arrow {
    /// The arrow's length along the anchor's edge.
    pub length: f32,
    /// Keep the arrow this far from the popup's corners (start, end).
    pub padding: (f32, f32),
}

/// Report when the anchor or popup is clipped (Floating UI `hide`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hide {
    /// Padding for the check.
    pub padding: Sides,
}

/// One step of the chain, run in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Middleware {
    /// [`Offset`].
    Offset(Offset),
    /// [`Flip`].
    Flip(Flip),
    /// [`Shift`].
    Shift(Shift),
    /// [`Size`].
    Size(Size),
    /// [`Arrow`].
    Arrow(Arrow),
    /// [`Hide`].
    Hide(Hide),
}

/// What to compute.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// The placement asked for.
    pub placement: Placement,
    /// Right-to-left layout: start/end alignment along a horizontal edge is mirrored.
    pub rtl: bool,
    /// The area the popup must stay in (window or screen content rect).
    pub boundary: Rect,
    /// The chain, in order.
    pub middleware: Vec<Middleware>,
}

/// What [`Config::popup`] keeps free between a popup and the edges of its boundary (Base UI's
/// collision padding).
pub const POPUP_PADDING: f32 = 5.0;

impl Config {
    /// No middleware: just put it there.
    pub fn new(placement: Placement, boundary: Rect) -> Self {
        Self { placement, rtl: false, boundary, middleware: Vec::new() }
    }

    /// Bisque's default for popups, matching Base UI's Positioner: `gap` between popup and
    /// anchor, 5 pt collision padding, flip (side, then the other axis, alignment on its own
    /// axis only), shift with `limitShift`, then measure the room (`size`). For a centered
    /// placement shift runs before flip, as Floating UI recommends.
    pub fn popup(placement: Placement, boundary: Rect, gap: f32) -> Self {
        let padding = Sides::all(POPUP_PADDING);
        let flip = Middleware::Flip(Flip { cross_axis: CrossAxis::Alignment, fallback_axis_side: Some(Align::End), padding, ..Flip::default() });
        let shift = Middleware::Shift(Shift { limit: Some(LimitShift::default()), padding, ..Shift::default() });
        let mut middleware = vec![Middleware::Offset(Offset { main: gap, ..Offset::default() })];
        if placement.align == Align::Center {
            middleware.extend([shift, flip]);
        } else {
            middleware.extend([flip, shift]);
        }
        middleware.push(Middleware::Size(Size { padding, ..Size::default() }));
        Self { placement, rtl: false, boundary, middleware }
    }

    /// Add a middleware at the end.
    pub fn with(mut self, middleware: Middleware) -> Self {
        self.middleware.push(middleware);
        self
    }

    /// Change the [`Size`] step (adding one if missing).
    pub fn fit(mut self, fit_width: bool, fit_height: bool) -> Self {
        for m in &mut self.middleware {
            if let Middleware::Size(size) = m {
                size.fit_width = fit_width;
                size.fit_height = fit_height;
                return self;
            }
        }
        self.with(Middleware::Size(Size { fit_width, fit_height, padding: Sides::all(5.0) }))
    }
}

/// Where the arrow goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArrowData {
    /// Offset of the arrow's start from the popup's start, along the anchor's edge.
    pub offset: f32,
    /// How far the arrow is from pointing at the anchor's center (0 = exactly at it).
    pub center_offset: f32,
    /// How far the popup itself was moved so the arrow could still reach the anchor.
    pub alignment_offset: Option<f32>,
}

/// The result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    /// Left edge of the popup.
    pub x: f32,
    /// Top edge of the popup.
    pub y: f32,
    /// The popup's size (smaller than asked when [`Size`] fit it).
    pub width: f32,
    /// See `width`.
    pub height: f32,
    /// The placement used (after flipping).
    pub placement: Placement,
    /// Room for the popup's width, if a [`Size`] step ran.
    pub available_width: Option<f32>,
    /// Room for the popup's height, if a [`Size`] step ran.
    pub available_height: Option<f32>,
    /// How far [`Shift`] moved it.
    pub shift: Option<(f32, f32)>,
    /// The arrow, if an [`Arrow`] step ran.
    pub arrow: Option<ArrowData>,
    /// The anchor is fully clipped by the boundary (hide the popup), if a [`Hide`] step ran.
    pub reference_hidden: Option<bool>,
    /// The popup is fully outside the boundary, if a [`Hide`] step ran.
    pub escaped: Option<bool>,
}

impl Position {
    /// The popup's rectangle.
    pub fn rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }
}

/// Where a popup of `floating` size goes next to `reference`.
///
/// `floating` is the popup's natural size; only its width and height are used.
pub fn compute(reference: Rect, floating: (f32, f32), config: &Config) -> Position {
    let natural = (floating.0.max(0.0), floating.1.max(0.0));
    let mut st = State {
        reference,
        floating: Rect::new(0.0, 0.0, natural.0, natural.1),
        natural,
        boundary: config.boundary,
        rtl: config.rtl,
        initial: config.placement,
        placement: config.placement,
        x: 0.0,
        y: 0.0,
        data: Data::default(),
    };
    (st.x, st.y) = coords_from_placement(&st, st.placement);

    let mut resets = 0;
    let mut i = 0;
    while i < config.middleware.len() {
        let reset = match &config.middleware[i] {
            Middleware::Offset(o) => offset(&mut st, o),
            Middleware::Flip(f) => flip(&mut st, f),
            Middleware::Shift(s) => shift(&mut st, s),
            Middleware::Size(s) => size(&mut st, s),
            Middleware::Arrow(a) => arrow(&mut st, a),
            Middleware::Hide(h) => hide(&mut st, h),
        };
        i += 1;
        if let Some(reset) = reset {
            if resets < MAX_RESETS {
                resets += 1;
                match reset {
                    Reset::Restart => {}
                    Reset::Placement(p) => {
                        st.placement = p;
                        (st.x, st.y) = coords_from_placement(&st, p);
                    }
                    Reset::Rects => (st.x, st.y) = coords_from_placement(&st, st.placement),
                }
                i = 0;
            }
        }
    }

    Position {
        x: st.x,
        y: st.y,
        width: st.floating.width,
        height: st.floating.height,
        placement: st.placement,
        available_width: st.data.size.map(|s| s.0),
        available_height: st.data.size.map(|s| s.1),
        shift: st.data.shift.map(|s| (s.x, s.y)),
        arrow: st.data.arrow,
        reference_hidden: st.data.hide.map(|h| h.0),
        escaped: st.data.hide.map(|h| h.1),
    }
}

// ---------------------------------------------------------------------------------------------
// The machinery. Names follow Floating UI so the two can be compared side by side.

struct State {
    reference: Rect,
    floating: Rect,
    natural: (f32, f32),
    boundary: Rect,
    rtl: bool,
    initial: Placement,
    placement: Placement,
    x: f32,
    y: f32,
    data: Data,
}

impl State {
    fn coord(&self, axis: Axis) -> f32 {
        match axis {
            Axis::X => self.x,
            Axis::Y => self.y,
        }
    }

    fn set_coord(&mut self, axis: Axis, v: f32) {
        match axis {
            Axis::X => self.x = v,
            Axis::Y => self.y = v,
        }
    }

    /// Floating UI `detectOverflow`: how far the popup (or anchor) sticks out past each edge of
    /// the boundary shrunk by `padding`. Positive = overflowing.
    fn overflow(&self, padding: Sides, of_reference: bool) -> Sides {
        let r = if of_reference { self.reference } else { Rect::new(self.x, self.y, self.floating.width, self.floating.height) };
        let b = self.boundary;
        Sides {
            top: b.y - r.y + padding.top,
            bottom: r.bottom() - b.bottom() + padding.bottom,
            left: b.x - r.x + padding.left,
            right: r.right() - b.right() + padding.right,
        }
    }
}

#[derive(Default)]
struct Data {
    offset: Option<OffsetData>,
    flip: Option<FlipData>,
    shift: Option<ShiftData>,
    size: Option<(f32, f32)>,
    arrow: Option<ArrowData>,
    hide: Option<(bool, bool)>,
}

#[derive(Clone, Copy)]
struct OffsetData {
    x: f32,
    y: f32,
    placement: Placement,
}

#[derive(Default)]
struct FlipData {
    index: usize,
    overflows: Vec<(Placement, Vec<f32>)>,
}

#[derive(Clone, Copy)]
struct ShiftData {
    x: f32,
    y: f32,
    enabled_x: bool,
    enabled_y: bool,
}

enum Reset {
    /// Run the chain again from the start, keeping the coordinates.
    Restart,
    /// Start again from this placement.
    Placement(Placement),
    /// Sizes changed: recompute the coordinates for the current placement and start again.
    Rects,
}

/// Floating UI `computeCoordsFromPlacement`.
fn coords_from_placement(st: &State, p: Placement) -> (f32, f32) {
    let (reference, floating) = (st.reference, st.floating);
    let side_axis = p.side_axis();
    let align_axis = p.align_axis();
    let common_align = reference.len(align_axis) / 2.0 - floating.len(align_axis) / 2.0;
    let side_coord = if p.side.is_origin() { reference.pos(side_axis) - floating.len(side_axis) } else { reference.pos(side_axis) + reference.len(side_axis) };
    let mirror = if st.rtl && side_axis == Axis::Y { -1.0 } else { 1.0 };
    let shift = match p.align {
        Align::Center => 0.0,
        Align::Start => -common_align * mirror,
        Align::End => common_align * mirror,
    };
    let align_coord = reference.pos(align_axis) + common_align + shift;
    match side_axis {
        Axis::Y => (align_coord, side_coord),
        Axis::X => (side_coord, align_coord),
    }
}

fn offset(st: &mut State, o: &Offset) -> Option<Reset> {
    let p = st.placement;
    if st.data.offset.is_some_and(|d| d.placement == p) && st.data.arrow.and_then(|a| a.alignment_offset).is_some_and(|v| v != 0.0) {
        return None;
    }
    let vertical = p.side_axis() == Axis::Y;
    let main_multi = if p.side.is_origin() { -1.0 } else { 1.0 };
    let cross_multi = if st.rtl && vertical { -1.0 } else { 1.0 };
    let mut cross = o.cross;
    if let (Some(a), true) = (o.alignment, p.align != Align::Center) {
        cross = if p.align == Align::End { -a } else { a };
    }
    let (dx, dy) = if vertical { (cross * cross_multi, o.main * main_multi) } else { (o.main * main_multi, cross * cross_multi) };
    st.x += dx;
    st.y += dy;
    st.data.offset = Some(OffsetData { x: dx, y: dy, placement: p });
    None
}

/// Floating UI `getAlignmentSides`.
fn alignment_sides(st: &State, p: Placement) -> (Side, Side) {
    let axis = p.align_axis();
    let mut main = match axis {
        Axis::X => {
            let start = if st.rtl { Align::End } else { Align::Start };
            if p.align == start {
                Side::Right
            } else {
                Side::Left
            }
        }
        Axis::Y => {
            if p.align == Align::Start {
                Side::Bottom
            } else {
                Side::Top
            }
        }
    };
    if st.reference.len(axis) > st.floating.len(axis) {
        main = main.opposite();
    }
    (main, main.opposite())
}

/// Floating UI `getOppositeAxisPlacements`.
fn opposite_axis_placements(p: Placement, flip_alignment: bool, direction: Align, rtl: bool) -> Vec<Placement> {
    let is_start = direction == Align::Start;
    let sides = if p.side_axis() == Axis::Y {
        if is_start != rtl {
            [Side::Left, Side::Right]
        } else {
            [Side::Right, Side::Left]
        }
    } else if is_start {
        [Side::Top, Side::Bottom]
    } else {
        [Side::Bottom, Side::Top]
    };
    let mut list: Vec<Placement> = sides.iter().map(|&s| Placement::new(s, p.align)).collect();
    if p.align != Align::Center && flip_alignment {
        let flipped: Vec<Placement> = list.iter().map(|p| p.opposite_align()).collect();
        list.extend(flipped);
    }
    list
}

fn flip(st: &mut State, f: &Flip) -> Option<Reset> {
    if st.data.arrow.and_then(|a| a.alignment_offset).is_some_and(|v| v != 0.0) {
        return None;
    }
    let placement = st.placement;
    let initial = st.initial;
    let initial_axis = initial.side_axis();
    let is_base = initial.align == Align::Center;

    let mut fallbacks = match &f.fallbacks {
        Some(list) => list.clone(),
        None if is_base || !f.flip_alignment => vec![initial.opposite()],
        None => vec![initial.opposite_align(), initial.opposite(), initial.opposite().opposite_align()],
    };
    if f.fallbacks.is_none() {
        if let Some(direction) = f.fallback_axis_side {
            fallbacks.extend(opposite_axis_placements(initial, f.flip_alignment, direction, st.rtl));
        }
    }
    let placements: Vec<Placement> = std::iter::once(initial).chain(fallbacks).collect();

    let overflow = st.overflow(f.padding, false);
    let mut overflows = Vec::with_capacity(3);
    if f.main_axis {
        overflows.push(overflow.get(placement.side));
    }
    if f.cross_axis != CrossAxis::Off {
        let (a, b) = alignment_sides(st, placement);
        overflows.extend([overflow.get(a), overflow.get(b)]);
    }
    let mut history = st.data.flip.as_ref().map(|d| d.overflows.clone()).unwrap_or_default();
    history.push((placement, overflows.clone()));

    if overflows.iter().all(|&o| o <= 0.0) {
        return None;
    }

    let next_index = st.data.flip.as_ref().map_or(0, |d| d.index) + 1;
    if let Some(&next) = placements.get(next_index) {
        let ignore_cross = f.cross_axis == CrossAxis::Alignment && initial_axis != next.side_axis();
        let main_failed_on_initial_axis = history.iter().all(|(p, o)| p.side_axis() != initial_axis || o.first().is_some_and(|&v| v > 0.0));
        if !ignore_cross || main_failed_on_initial_axis {
            st.data.flip = Some(FlipData { index: next_index, overflows: history });
            return Some(Reset::Placement(next));
        }
    }

    // Nothing left to try: pick the best one seen. First, one that fits away from the anchor,
    // with the least overflow along it; else the least total overflow; else the initial one.
    let mut reset = history
        .iter()
        .filter(|(_, o)| o.first().is_some_and(|&v| v <= 0.0))
        .min_by(|a, b| a.1.get(1).unwrap_or(&0.0).total_cmp(b.1.get(1).unwrap_or(&0.0)))
        .map(|(p, _)| *p);
    if reset.is_none() {
        reset = match f.fallback_strategy {
            FallbackStrategy::BestFit => history
                .iter()
                .filter(|(p, _)| {
                    let axis = p.side_axis();
                    f.fallback_axis_side.is_none() || axis == initial_axis || axis == Axis::Y
                })
                .map(|(p, o)| (*p, o.iter().filter(|&&v| v > 0.0).sum::<f32>()))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(p, _)| p),
            FallbackStrategy::Initial => Some(initial),
        };
    }
    match reset {
        Some(p) if p != placement => Some(Reset::Placement(p)),
        _ => None,
    }
}

fn shift(st: &mut State, s: &Shift) -> Option<Reset> {
    let (x, y) = (st.x, st.y);
    let overflow = st.overflow(s.padding, false);
    let cross_axis = st.placement.side_axis();
    let main_axis = cross_axis.other();
    let clamp_coord = |axis: Axis, coord: f32| {
        let (min_side, max_side) = match axis {
            Axis::Y => (Side::Top, Side::Bottom),
            Axis::X => (Side::Left, Side::Right),
        };
        // Floating UI `clamp(coord + overflow.min, coord, coord - overflow.max)` = max(lo, min(v, hi)).
        (coord + overflow.get(min_side)).max(coord.min(coord - overflow.get(max_side)))
    };
    let mut main = st.coord(main_axis);
    let mut cross = st.coord(cross_axis);
    if s.main_axis {
        main = clamp_coord(main_axis, main);
    }
    if s.cross_axis {
        cross = clamp_coord(cross_axis, cross);
    }
    st.set_coord(main_axis, main);
    st.set_coord(cross_axis, cross);
    if let Some(limit) = s.limit {
        limit_shift(st, &limit);
    }
    let (enabled_x, enabled_y) = match main_axis {
        Axis::X => (s.main_axis, s.cross_axis),
        Axis::Y => (s.cross_axis, s.main_axis),
    };
    st.data.shift = Some(ShiftData { x: st.x - x, y: st.y - y, enabled_x, enabled_y });
    None
}

fn limit_shift(st: &mut State, l: &LimitShift) {
    let p = st.placement;
    let cross_axis = p.side_axis();
    let main_axis = cross_axis.other();
    let (r, f) = (st.reference, st.floating);
    if l.main_axis {
        let lo = r.pos(main_axis) - f.len(main_axis) + l.main_offset;
        let hi = r.pos(main_axis) + r.len(main_axis) - l.main_offset;
        let v = st.coord(main_axis);
        st.set_coord(
            main_axis,
            if v < lo {
                lo
            } else if v > hi {
                hi
            } else {
                v
            },
        );
    }
    if l.cross_axis {
        let origin = p.side.is_origin();
        let offset_data = st.data.offset.map_or(0.0, |o| match cross_axis {
            Axis::X => o.x,
            Axis::Y => o.y,
        });
        let lo = r.pos(cross_axis) - f.len(cross_axis) + if origin { offset_data } else { l.cross_offset };
        let hi = r.pos(cross_axis) + r.len(cross_axis) + if origin { -l.cross_offset } else { offset_data };
        let v = st.coord(cross_axis);
        st.set_coord(
            cross_axis,
            if v < lo {
                lo
            } else if v > hi {
                hi
            } else {
                v
            },
        );
    }
}

fn size(st: &mut State, s: &Size) -> Option<Reset> {
    let overflow = st.overflow(s.padding, false);
    let p = st.placement;
    let is_y = p.side_axis() == Axis::Y;
    let (width, height) = (st.floating.width, st.floating.height);
    let (height_side, width_side) = if is_y {
        let end = if st.rtl { Align::Start } else { Align::End };
        (p.side, if p.align == end { Side::Left } else { Side::Right })
    } else {
        (if p.align == Align::End { Side::Top } else { Side::Bottom }, p.side)
    };
    let max_clip_h = height - overflow.top - overflow.bottom;
    let max_clip_w = width - overflow.left - overflow.right;
    let mut avail_h = (height - overflow.get(height_side)).min(max_clip_h);
    let mut avail_w = (width - overflow.get(width_side)).min(max_clip_w);
    match st.data.shift {
        Some(shift) => {
            if shift.enabled_x {
                avail_w = max_clip_w;
            }
            if shift.enabled_y {
                avail_h = max_clip_h;
            }
        }
        None if p.align == Align::Center => {
            if is_y {
                avail_w = width - 2.0 * overflow.left.max(overflow.right);
            } else {
                avail_h = height - 2.0 * overflow.top.max(overflow.bottom);
            }
        }
        None => {}
    }
    let (avail_w, avail_h) = (avail_w.max(0.0), avail_h.max(0.0));
    st.data.size = Some((avail_w, avail_h));

    // `apply`: shrink to the room, from the natural size each time so it can grow back.
    let w = if s.fit_width { st.natural.0.min(avail_w) } else { st.natural.0 };
    let h = if s.fit_height { st.natural.1.min(avail_h) } else { st.natural.1 };
    if (w - width).abs() > 1e-3 || (h - height).abs() > 1e-3 {
        st.floating.width = w;
        st.floating.height = h;
        return Some(Reset::Rects);
    }
    None
}

fn arrow(st: &mut State, a: &Arrow) -> Option<Reset> {
    let p = st.placement;
    let axis = p.align_axis();
    let (r, f) = (st.reference, st.floating);
    let coord = st.coord(axis);
    let end_diff = r.len(axis) + r.pos(axis) - coord - f.len(axis);
    let start_diff = coord - r.pos(axis);
    let client = f.len(axis);
    let center_to_reference = end_diff / 2.0 - start_diff / 2.0;
    let largest_padding = client / 2.0 - a.length / 2.0 - 1.0;
    let min_padding = a.padding.0.min(largest_padding);
    let max_padding = a.padding.1.min(largest_padding);
    let max = client - a.length - max_padding;
    let center = client / 2.0 - a.length / 2.0 + center_to_reference;
    let offset = min_padding.max(center.min(max));
    let should_add_offset = st.data.arrow.is_none()
        && p.align != Align::Center
        && center != offset
        && r.len(axis) / 2.0 - (if center < min_padding { min_padding } else { max_padding }) - a.length / 2.0 < 0.0;
    let alignment_offset = if should_add_offset {
        if center < min_padding {
            center - min_padding
        } else {
            center - max
        }
    } else {
        0.0
    };
    st.set_coord(axis, coord + alignment_offset);
    let previous = st.data.arrow.and_then(|d| d.alignment_offset);
    st.data.arrow = Some(ArrowData {
        offset,
        center_offset: center - offset - alignment_offset,
        alignment_offset: if should_add_offset { Some(alignment_offset) } else { previous },
    });
    should_add_offset.then_some(Reset::Restart)
}

fn hide(st: &mut State, h: &Hide) -> Option<Reset> {
    let fully_clipped = |overflow: Sides, rect: Rect| {
        overflow.top - rect.height >= 0.0 || overflow.bottom - rect.height >= 0.0 || overflow.left - rect.width >= 0.0 || overflow.right - rect.width >= 0.0
    };
    let reference_hidden = fully_clipped(st.overflow(h.padding, true), st.reference);
    let escaped = fully_clipped(st.overflow(h.padding, false), st.floating);
    st.data.hide = Some((reference_hidden, escaped));
    None
}

#[cfg(test)]
mod tests;
