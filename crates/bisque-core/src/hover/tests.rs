//! Hover-intent tests. Sources: Base UI `safePolygon.test.ts`, Floating UI `useHover.test.tsx`
//! and `FloatingDelayGroup.test.tsx` (MIT), Radix Menu's pointer grace, WCAG 1.4.13, and egui's
//! frame sampling. See PORTED.md.

use super::*;

struct H {
    m: HoverIntent,
    cfg: HoverConfig,
    reference: Rect,
    floating: Rect,
    side: Side,
    kind: PointerType,
    child_open: bool,
    opens: usize,
    closes: usize,
    now: f64,
}

impl H {
    fn new(cfg: HoverConfig, reference: Rect, floating: Rect, side: Side) -> Self {
        Self { m: HoverIntent::default(), cfg, reference, floating, side, kind: PointerType::Mouse, child_open: false, opens: 0, closes: 0, now: 0.0 }
    }

    /// Right placement, Base UI's scenario: trigger 100×100 at the origin, popup 20 px right.
    fn right(cfg: HoverConfig) -> Self {
        Self::new(cfg, Rect::new(0.0, 0.0, 100.0, 100.0), Rect::new(120.0, 0.0, 100.0, 100.0), Side::Right)
    }

    fn frame(&mut self, pointer: Option<Point>) {
        let open = self.m.is_open();
        let frame = HoverFrame {
            now: self.now,
            pointer: pointer.map(|at| HoverPointer {
                at,
                kind: self.kind,
                over_reference: self.reference.contains(at),
                over_floating: open && self.floating.contains(at),
            }),
            reference: self.reference,
            floating: open.then_some(self.floating),
            side: self.side,
            child_open: self.child_open,
        };
        let mut out = Vec::new();
        self.m.update(&self.cfg, &frame, &mut out);
        for e in out {
            match e {
                HoverEffect::Open => self.opens += 1,
                HoverEffect::Close => self.closes += 1,
            }
        }
        if let Some(d) = self.m.next_deadline() {
            assert!(d > self.now, "deadline {d} not after now {}", self.now);
        }
    }

    /// A pointer sample at `(x, y)`, `dt` seconds after the last.
    fn at(&mut self, x: f32, y: f32, dt: f64) -> &mut Self {
        self.now += dt;
        self.frame(Some(Point::new(x, y)));
        self
    }

    /// Time passes with no input; the caller repaints at the deadline (or at `t`).
    fn wait(&mut self, dt: f64, at: Point) -> &mut Self {
        let end = self.now + dt;
        while let Some(d) = self.m.next_deadline().filter(|&d| d <= end) {
            self.now = d;
            self.frame(Some(at));
        }
        self.now = end;
        self.frame(Some(at));
        self
    }

    fn open(&self) -> bool {
        self.m.is_open()
    }

    /// Hover the trigger with zero delay so it is open, leaving the pointer at `(x, y)`.
    fn opened_at(&mut self, x: f32, y: f32) -> &mut Self {
        let delay = self.cfg.open_delay;
        self.at(x, y, 0.0);
        self.wait(delay, Point::new(x, y));
        assert!(self.open());
        self
    }
}

const INSTANT: HoverConfig = HoverConfig { open_delay: 0.0, close_delay: 0.0, rest: 0.0, safe_polygon: false, mouse_only: false };
const SAFE: HoverConfig = HoverConfig { safe_polygon: true, ..INSTANT };

// --- Floating UI useHover --------------------------------------------------------------------------

#[test]
fn opens_on_enter_and_closes_on_leave() {
    let mut h = H::right(INSTANT);
    h.at(50.0, 50.0, 0.0);
    assert!(h.open());
    h.at(-50.0, 50.0, 0.016);
    assert!(!h.open());
    assert_eq!((h.opens, h.closes), (1, 1));
}

#[test]
fn delay_open_waits_exactly() {
    let mut h = H::right(HoverConfig { open_delay: 1.0, ..INSTANT });
    h.at(50.0, 50.0, 0.0);
    h.wait(0.999, Point::new(50.0, 50.0));
    assert!(!h.open());
    h.wait(0.001, Point::new(50.0, 50.0));
    assert!(h.open());
}

#[test]
fn leaving_before_the_open_delay_cancels_it() {
    let mut h = H::right(HoverConfig { open_delay: 0.5, ..INSTANT });
    h.at(50.0, 50.0, 0.0).at(-10.0, 50.0, 0.3);
    h.wait(1.0, Point::new(-10.0, 50.0));
    assert_eq!(h.opens, 0);
    assert_eq!(h.m.next_deadline(), None, "no timer left running");
}

#[test]
fn delay_close_waits_exactly() {
    let mut h = H::right(HoverConfig { close_delay: 0.5, ..INSTANT });
    h.at(50.0, 50.0, 0.0).at(-10.0, 50.0, 0.0);
    h.wait(0.499, Point::new(-10.0, 50.0));
    assert!(h.open());
    h.wait(0.001, Point::new(-10.0, 50.0));
    assert!(!h.open());
}

#[test]
fn coming_back_during_the_close_delay_keeps_it_open() {
    let mut h = H::right(HoverConfig { close_delay: 0.5, ..INSTANT });
    h.at(50.0, 50.0, 0.0).at(-10.0, 50.0, 0.0).at(50.0, 50.0, 0.3);
    h.wait(1.0, Point::new(50.0, 50.0));
    assert!(h.open());
    assert_eq!(h.closes, 0);
}

#[test]
fn rest_opens_after_the_pointer_rests() {
    let mut h = H::right(HoverConfig { rest: 0.1, ..INSTANT });
    h.at(10.0, 10.0, 0.0).at(20.0, 20.0, 0.099);
    assert!(!h.open(), "movement restarts the rest timer");
    h.at(30.0, 30.0, 0.001);
    assert!(!h.open());
    h.wait(0.1, Point::new(30.0, 30.0));
    assert!(h.open());
}

#[test]
fn rest_ignores_tremor() {
    let mut h = H::right(HoverConfig { rest: 0.1, ..INSTANT });
    h.at(10.0, 10.0, 0.0).at(11.0, 10.0, 0.099).at(11.0, 10.0, 0.001);
    assert!(h.open());
}

#[test]
fn rest_with_an_open_delay_opens_at_whichever_comes_first() {
    let mut h = H::right(HoverConfig { rest: 0.1, open_delay: 0.5, ..INSTANT });
    // Steps of 1/16 s (exact in binary): entered at 0.0625, the delay ends at 0.5625.
    for i in 0..8 {
        h.at(10.0 + 5.0 * i as f32, 10.0, 0.0625);
    }
    assert!(!h.open(), "still moving at 0.5 s: the rest timer keeps restarting");
    h.at(70.0, 10.0, 0.0625);
    assert!(h.open(), "the open delay fired while moving");
}

#[test]
fn touch_opens_at_once_and_mouse_only_ignores_touch() {
    let mut h = H::right(HoverConfig { rest: 0.1, open_delay: 0.5, ..INSTANT });
    h.kind = PointerType::Touch;
    h.at(50.0, 50.0, 0.0);
    assert!(h.open(), "rest and delay don't apply to touch");

    let mut h = H::right(HoverConfig { mouse_only: true, ..INSTANT });
    h.kind = PointerType::Touch;
    h.at(50.0, 50.0, 0.0);
    assert!(!h.open());
}

#[test]
fn leaving_the_popup_closes_it() {
    let mut h = H::right(INSTANT);
    h.opened_at(50.0, 50.0).at(150.0, 50.0, 0.016);
    assert!(h.open(), "the popup holds it open");
    h.at(150.0, 300.0, 0.016);
    assert!(!h.open());
}

#[test]
fn the_pointer_leaving_the_window_closes_it() {
    let mut h = H::right(SAFE);
    h.opened_at(50.0, 50.0);
    h.now += 0.016;
    h.frame(None);
    assert!(!h.open());
}

// --- Base UI safePolygon ----------------------------------------------------------------------------

/// (side, popup rect, exit point, point in the trough, point away from the corridor)
fn scenarios() -> [(Side, Rect, Point, Point, Point); 4] {
    [
        (Side::Top, Rect::new(0.0, -120.0, 100.0, 100.0), Point::new(50.0, 0.0), Point::new(50.0, -10.0), Point::new(50.0, 150.0)),
        (Side::Bottom, Rect::new(0.0, 120.0, 100.0, 100.0), Point::new(50.0, 100.0), Point::new(50.0, 110.0), Point::new(50.0, -50.0)),
        (Side::Left, Rect::new(-120.0, 0.0, 100.0, 100.0), Point::new(0.0, 50.0), Point::new(-10.0, 50.0), Point::new(150.0, 50.0)),
        (Side::Right, Rect::new(120.0, 0.0, 100.0, 100.0), Point::new(100.0, 50.0), Point::new(110.0, 50.0), Point::new(-50.0, 50.0)),
    ]
}

#[test]
fn base_ui_keeps_open_while_moving_through_the_trough() {
    for (side, floating, exit, trough, _) in scenarios() {
        let mut h = H::new(SAFE, Rect::new(0.0, 0.0, 100.0, 100.0), floating, side);
        h.opened_at(exit.x, exit.y).at(trough.x, trough.y, 0.016);
        assert!(h.open(), "{side:?}");
    }
}

#[test]
fn base_ui_standing_still_in_the_gap_keeps_it_open() {
    // The trough is exempt from the intent checks: a user pausing between trigger and popup, or
    // drifting back and forth across the gap, doesn't lose it.
    for (side, floating, exit, trough, _) in scenarios() {
        let mut h = H::new(SAFE, Rect::new(0.0, 0.0, 100.0, 100.0), floating, side);
        h.opened_at(exit.x, exit.y).at(trough.x, trough.y, 0.016);
        h.wait(1.0, trough);
        assert!(h.open(), "{side:?}");
    }
}

#[test]
fn base_ui_closes_when_moving_away_from_the_corridor() {
    for (side, floating, exit, _, away) in scenarios() {
        let mut h = H::new(SAFE, Rect::new(0.0, 0.0, 100.0, 100.0), floating, side);
        let leave = Point::new(exit.x + (away.x - exit.x).signum() * 0.0, exit.y);
        h.opened_at(leave.x, leave.y).at(away.x, away.y, 0.016);
        assert!(!h.open(), "{side:?}");
    }
}

#[test]
fn base_ui_stays_open_inside_the_diagonal_polygon_and_closes_just_outside() {
    // right: trigger 100×30, popup 100×200
    // Base UI's exit point is (100, 15); the pointer crosses the edge there.
    let mut h = H::new(SAFE, Rect::new(0.0, 0.0, 100.0, 30.0), Rect::new(120.0, 0.0, 100.0, 200.0), Side::Right);
    h.opened_at(99.0, 15.0).at(101.0, 15.0, 0.004).at(110.0, 100.0, 0.016);
    assert!(h.open(), "inside the triangle, outside the trough");
    h.at(110.0, 115.0, 0.016);
    assert!(!h.open());
    // bottom: trigger 30×100, popup 200×100
    let mut h = H::new(SAFE, Rect::new(0.0, 0.0, 30.0, 100.0), Rect::new(0.0, 120.0, 200.0, 100.0), Side::Bottom);
    h.opened_at(15.0, 99.0).at(15.0, 101.0, 0.004).at(100.0, 110.0, 0.016);
    assert!(h.open());
    h.at(115.0, 110.0, 0.016);
    assert!(!h.open());
}

#[test]
fn base_ui_does_not_close_while_a_nested_child_is_open() {
    let mut h = H::right(SAFE);
    h.child_open = true;
    h.opened_at(99.0, 50.0).at(103.0, -1.0, 0.016);
    h.wait(0.05, Point::new(103.0, -1.0));
    assert!(h.open());
}

/// Trigger 100×30, popup 100×200 to its right: the triangle reaches beyond the trough.
fn tall(cfg: HoverConfig) -> H {
    H::new(cfg, Rect::new(0.0, 0.0, 100.0, 30.0), Rect::new(120.0, 0.0, 100.0, 200.0), Side::Right)
}

#[test]
fn base_ui_closes_after_the_intent_timeout() {
    let mut h = tall(SAFE);
    h.opened_at(99.0, 15.0).at(102.0, 35.0, 0.010);
    assert!(h.open(), "heading for the popup");
    h.wait(0.039, Point::new(102.0, 35.0));
    assert!(h.open());
    h.wait(0.002, Point::new(102.0, 35.0));
    assert!(!h.open(), "stood still in the triangle for 40 ms");
}

#[test]
fn base_ui_resets_traversal_for_a_new_exit() {
    let mut h = H::right(SAFE);
    h.opened_at(99.0, 50.0).at(130.0, 50.0, 0.016); // landed on the popup
    h.at(50.0, 50.0, 0.016); // back on the trigger: a new traversal
    h.at(110.0, 50.0, 0.016);
    assert!(h.open());
}

#[test]
fn after_landing_leaving_the_popup_closes_even_toward_the_trigger_side() {
    let mut h = H::right(SAFE);
    h.opened_at(99.0, 50.0).at(130.0, 50.0, 0.016).at(130.0, 150.0, 0.016);
    assert!(!h.open());
}

#[test]
fn moving_slowly_in_the_triangle_closes() {
    let mut h = tall(SAFE);
    h.opened_at(99.0, 15.0).at(102.0, 35.0, 0.016);
    assert!(h.open());
    h.at(102.5, 35.0, 0.016); // 0.5 pt in 16 ms = 0.03 px/ms
    assert!(!h.open());
}

// --- Radix Menu: pointer grace -----------------------------------------------------------------------

#[test]
fn radix_diagonal_move_to_the_submenu_is_traversing() {
    // A submenu trigger (item) 200×30 at y=60; the submenu to its right starting at its top.
    let mut h = H::new(HoverConfig::SUBMENU, Rect::new(0.0, 60.0, 200.0, 30.0), Rect::new(204.0, 56.0, 180.0, 240.0), Side::Right);
    h.opened_at(150.0, 75.0);
    let mut traversing = 0;
    for i in 1..=10 {
        // Down and right across the item below (y 90..120) toward the submenu's middle.
        h.at(200.0 + i as f32 * 0.4, 75.0 + i as f32 * 4.0, 0.008);
        traversing += usize::from(h.m.is_traversing());
    }
    assert!(h.open());
    assert!(traversing >= 8, "siblings must ignore hover while traversing ({traversing}/10)");
    h.at(210.0, 120.0, 0.008);
    assert!(!h.m.is_traversing(), "on the submenu: not traversing any more");
}

// --- WCAG 1.4.13 Content on Hover or Focus ----------------------------------------------------------

#[test]
fn wcag_1_4_13_hoverable_the_pointer_can_reach_the_tooltip() {
    let mut h = H::new(HoverConfig::TOOLTIP, Rect::new(100.0, 100.0, 80.0, 24.0), Rect::new(90.0, 130.0, 160.0, 40.0), Side::Bottom);
    h.opened_at(140.0, 115.0);
    for i in 1..=6 {
        h.at(140.0 + i as f32 * 2.0, 115.0 + i as f32 * 3.0, 0.008);
        assert!(h.open(), "step {i}");
    }
    h.wait(5.0, Point::new(160.0, 150.0));
    assert!(h.open(), "persistent while hovered");
}

#[test]
fn wcag_1_4_13_dismissed_content_does_not_come_back_until_the_pointer_leaves() {
    let mut h = H::right(HoverConfig::TOOLTIP);
    h.opened_at(50.0, 50.0);
    h.m.set_open(false); // Escape
    h.at(52.0, 50.0, 0.016);
    h.wait(2.0, Point::new(52.0, 50.0));
    assert!(!h.open());
    h.at(-10.0, 50.0, 0.016).at(50.0, 50.0, 0.016);
    h.wait(0.6, Point::new(50.0, 50.0));
    assert!(h.open(), "a new hover shows it again");
}

#[test]
fn wcag_1_4_13_dismissed_content_stays_dismissed_with_rest_too() {
    let mut h = H::right(HoverConfig { rest: 0.1, ..HoverConfig::TOOLTIP });
    h.opened_at(50.0, 50.0);
    h.wait(0.2, Point::new(50.0, 50.0));
    assert!(h.open());
    h.m.set_open(false);
    h.at(60.0, 50.0, 0.016).at(70.0, 50.0, 0.016);
    h.wait(1.0, Point::new(70.0, 50.0));
    assert!(!h.open(), "resting on the trigger after Escape doesn't bring it back");
}

#[test]
fn opened_by_click_is_not_closed_by_hover() {
    let mut h = H::right(SAFE);
    h.at(50.0, 50.0, 0.0);
    h.m.set_open(true);
    h.at(-100.0, -100.0, 0.016);
    h.wait(1.0, Point::new(-100.0, -100.0));
    assert!(h.open());
}

// --- egui frame sampling -----------------------------------------------------------------------------

#[test]
fn frames_without_movement_do_not_count_as_slow() {
    // An animation repaints every 2 ms while the pointer is between two OS move events.
    // Outside the trough (y > 30), so speed and intent really are checked.
    let mut h = tall(SAFE);
    h.opened_at(99.0, 15.0).at(101.0, 16.0, 0.004).at(104.0, 34.0, 0.008);
    for _ in 0..5 {
        h.at(104.0, 34.0, 0.002);
        assert!(h.open(), "a repaint without movement isn't slow movement");
    }
    h.at(110.0, 50.0, 0.008);
    assert!(h.open());
}

#[test]
fn a_stalled_frame_while_moving_does_not_close() {
    let mut h = tall(SAFE);
    h.opened_at(99.0, 15.0).at(101.0, 16.0, 0.004).at(103.0, 35.0, 0.008);
    h.at(112.0, 90.0, 0.200); // the app hitched for 200 ms; the pointer kept moving
    assert!(h.open());
}

#[test]
fn a_frame_that_jumps_past_the_edge_uses_where_the_pointer_crossed_it() {
    // From (99, 15) straight to (110, 100) in one frame: the pointer crossed x = 100 at y ≈ 22.7.
    // The safe area is built from there, so (110, 115) is outside it. (Clamping the first
    // outside sample would put the exit at the corner (100, 30) and keep it open.)
    let mut h = tall(SAFE);
    h.opened_at(99.0, 15.0).at(110.0, 100.0, 0.016);
    assert!(h.open());
    h.at(110.0, 115.0, 0.016);
    assert!(!h.open());
}

#[test]
fn a_fast_flick_that_skips_the_triangle_in_one_frame_lands() {
    let mut h = H::right(SAFE);
    h.opened_at(60.0, 50.0).at(160.0, 50.0, 0.016);
    assert!(h.open());
}

#[test]
fn deadlines_are_cleared_when_nothing_is_pending() {
    let mut h = H::right(HoverConfig::SUBMENU);
    h.at(-50.0, -50.0, 0.0);
    assert_eq!(h.m.next_deadline(), None);
    h.at(50.0, 50.0, 0.016);
    assert!(h.m.next_deadline().is_some(), "open delay pending");
    h.wait(0.2, Point::new(50.0, 50.0));
    assert!(h.open());
    assert_eq!(h.m.next_deadline(), None, "open and resting: no timers, no repaint loop");
}

// --- delay groups ------------------------------------------------------------------------------------

#[test]
fn floating_ui_groups_delays() {
    let mut g = DelayGroup::new(0.0);
    let cfg = HoverConfig { open_delay: 1.0, close_delay: 0.2, ..INSTANT };
    assert_eq!(g.config(cfg, 0.0).open_delay, 1.0, "cold: the full delay");
    assert_eq!(g.opened(1), None);
    assert_eq!(g.config(cfg, 1.0).open_delay, 0.0, "warm: instant");
    assert_eq!(g.opened(2), Some(1), "the first closes at once");
    g.closed(&1, 1.0); // already replaced: no effect
    assert!(g.is_instant(1.0));
    g.closed(&2, 2.0);
    assert!(!g.is_instant(2.0), "timeout 0: cold once the last closed");
}

#[test]
fn floating_ui_timeout_keeps_the_group_warm() {
    let mut g = DelayGroup::new(0.5);
    g.opened("one");
    g.closed(&"one", 1.0);
    assert!(g.is_instant(1.499));
    assert!(!g.is_instant(1.5));
}
