//! Battle, property and stress tests for hover intent and the announcer (Phase 1 step 4).
//!
//! The geometry guarantee users rely on: **moving straight from the trigger toward any point of
//! the popup never closes it**, at any frame rate and any sensible speed. Plus menu simulations
//! (diagonal moves to a submenu across sibling items), random storms (no busy repaint loops,
//! effects alternate, nothing stuck open) and throughput.

use bisque_core::announce::{Announcer, Politeness, CLEAR_AFTER, MAX_BATCH};
use bisque_core::hover::{DelayGroup, HoverConfig, HoverEffect, HoverFrame, HoverIntent, HoverPointer, INTENT_TIMEOUT};
use bisque_core::{Point, PointerType, Rect, Side};
use proptest::prelude::*;
use std::time::Instant;

const SAFE: HoverConfig = HoverConfig { open_delay: 0.0, close_delay: 0.0, rest: 0.0, safe_polygon: true, mouse_only: false };

struct Sim {
    m: HoverIntent,
    cfg: HoverConfig,
    reference: Rect,
    floating: Rect,
    side: Side,
    now: f64,
    effects: Vec<HoverEffect>,
}

impl Sim {
    fn new(cfg: HoverConfig, reference: Rect, floating: Rect, side: Side) -> Self {
        Self { m: HoverIntent::default(), cfg, reference, floating, side, now: 0.0, effects: Vec::new() }
    }

    fn frame(&mut self, at: Option<Point>, child_open: bool) {
        let open = self.m.is_open();
        let frame = HoverFrame {
            now: self.now,
            pointer: at.map(|at| HoverPointer {
                at,
                kind: PointerType::Mouse,
                over_reference: self.reference.contains(at),
                over_floating: open && self.floating.contains(at),
            }),
            reference: self.reference,
            floating: open.then_some(self.floating),
            side: self.side,
            child_open,
        };
        self.m.update(&self.cfg, &frame, &mut self.effects);
    }

    fn step(&mut self, at: Point, dt: f64) {
        self.now += dt;
        self.frame(Some(at), false);
    }

    /// Wait `dt` without input, repainting at every deadline like an egui app.
    fn idle(&mut self, at: Point, dt: f64) {
        let end = self.now + dt;
        while let Some(d) = self.m.next_deadline().filter(|&d| d <= end) {
            assert!(d > self.now, "deadline in the past: busy repaint loop");
            self.now = d;
            self.frame(Some(at), false);
        }
        self.now = end;
        self.frame(Some(at), false);
    }
}

fn lerp(a: Point, b: Point, t: f32) -> Point {
    Point::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
}

/// A trigger and a popup placed on `side` with a gap and a cross-axis offset.
fn scene(side: Side, rw: f32, rh: f32, fw: f32, fh: f32, gap: f32, offset: f32) -> (Rect, Rect) {
    let r = Rect::new(300.0, 300.0, rw, rh);
    let f = match side {
        Side::Right => Rect::new(r.right() + gap, r.y + offset, fw, fh),
        Side::Left => Rect::new(r.x - gap - fw, r.y + offset, fw, fh),
        Side::Bottom => Rect::new(r.x + offset, r.bottom() + gap, fw, fh),
        Side::Top => Rect::new(r.x + offset, r.y - gap - fh, fw, fh),
    };
    (r, f)
}

/// A point on the trigger's edge facing the popup, `u` ∈ [0, 1] along it, and the point 1 pt
/// inside from there.
fn edge(r: Rect, side: Side, u: f32) -> (Point, Point) {
    match side {
        Side::Right => (Point::new(r.right(), r.y + u * r.height), Point::new(r.right() - 1.0, r.y + u * r.height)),
        Side::Left => (Point::new(r.x, r.y + u * r.height), Point::new(r.x + 1.0, r.y + u * r.height)),
        Side::Bottom => (Point::new(r.x + u * r.width, r.bottom()), Point::new(r.x + u * r.width, r.bottom() - 1.0)),
        Side::Top => (Point::new(r.x + u * r.width, r.y), Point::new(r.x + u * r.width, r.y + 1.0)),
    }
}

fn side() -> impl Strategy<Value = Side> {
    prop_oneof![Just(Side::Top), Just(Side::Right), Just(Side::Bottom), Just(Side::Left)]
}

fn frame_dt() -> impl Strategy<Value = f64> {
    prop_oneof![Just(1.0 / 240.0), Just(1.0 / 144.0), Just(1.0 / 60.0), Just(1.0 / 30.0)]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(3000))]

    /// The promise of the safe polygon: a straight move from the trigger into the popup never
    /// closes it, whatever the sizes, gap, offset, frame rate or (sensible) speed.
    #[test]
    fn a_straight_move_into_the_popup_never_closes_it(
        side in side(),
        rw in 10.0f32..300.0, rh in 10.0f32..80.0, fw in 20.0f32..400.0, fh in 20.0f32..400.0,
        gap in 0.0f32..40.0, offset in -150.0f32..150.0,
        u in 0.02f32..0.98, tx in 0.02f32..0.98, ty in 0.02f32..0.98,
        speed in 0.3f32..4.0, // points per millisecond
        dt in frame_dt(),
    ) {
        let (r, f) = scene(side, rw, rh, fw, fh, gap, offset);
        let (_, start) = edge(r, side, u);
        let target = Point::new(f.x + tx * f.width, f.y + ty * f.height);
        let mut s = Sim::new(SAFE, r, f, side);
        s.step(start, 0.0);
        prop_assert!(s.m.is_open());
        let length = start.distance_sq(target).sqrt();
        let step = speed * 1000.0 * dt as f32;
        let steps = (length / step).ceil().max(1.0) as usize;
        for i in 1..=steps {
            let p = lerp(start, target, (i as f32 / steps as f32).min(1.0));
            s.step(p, dt);
            prop_assert!(s.m.is_open(), "closed at step {}/{} at {:?} (r {:?}, f {:?})", i, steps, p, r, f);
        }
    }

    /// Leaving through the far side closes at once.
    #[test]
    fn leaving_away_from_the_popup_closes_at_once(
        side in side(), rw in 10.0f32..300.0, rh in 10.0f32..80.0, gap in 0.0f32..40.0, offset in -50.0f32..50.0, u in 0.05f32..0.95, dt in frame_dt(),
    ) {
        let (r, f) = scene(side, rw, rh, 150.0, 150.0, gap, offset);
        let (_, inside) = edge(r, side.opposite(), u);
        let away = match side.opposite() {
            Side::Right => Point::new(r.right() + 5.0, inside.y),
            Side::Left => Point::new(r.x - 5.0, inside.y),
            Side::Bottom => Point::new(inside.x, r.bottom() + 5.0),
            Side::Top => Point::new(inside.x, r.y - 5.0),
        };
        let mut s = Sim::new(SAFE, r, f, side);
        s.step(inside, 0.0);
        s.step(away, dt);
        prop_assert!(!s.m.is_open());
    }

    /// Stopping outside both elements closes within the intent timeout (repainting at the
    /// deadlines), except in the gap between them (Base UI keeps that open).
    #[test]
    fn stopping_in_the_open_closes_soon(
        side in side(), gap in 0.0f32..40.0, offset in -50.0f32..50.0, u in 0.05f32..0.95, t in 0.05f32..0.95, dt in frame_dt(),
    ) {
        let (r, f) = scene(side, 120.0, 30.0, 200.0, 240.0, gap, offset);
        let (_, start) = edge(r, side, u);
        let target = Point::new(f.x + t * f.width, f.y + t * f.height);
        let mut s = Sim::new(SAFE, r, f, side);
        s.step(start, 0.0);
        // A third of the way, then stop.
        let stop = lerp(start, target, 0.33);
        s.step(lerp(start, target, 0.15), dt);
        s.step(stop, dt);
        // Base UI's trough: between the two, across the span of the narrower one.
        let in_gap = match side {
            Side::Right | Side::Left => {
                let n = if f.height > r.height { r } else { f };
                stop.y >= n.y && stop.y <= n.bottom()
            }
            Side::Top | Side::Bottom => {
                let n = if f.width > r.width { r } else { f };
                stop.x >= n.x && stop.x <= n.right()
            }
        };
        s.idle(stop, INTENT_TIMEOUT + dt + 0.001);
        if !in_gap && !r.contains(stop) && !f.contains(stop) {
            prop_assert!(!s.m.is_open(), "idling at {:?} kept it open", stop);
        }
    }
}

// --- storms -------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct Sample {
    at: Option<(f32, f32)>,
    kind: u8,
    dt: f64,
    child_open: bool,
    external: Option<bool>,
}

fn sample() -> impl Strategy<Value = Sample> {
    (
        prop::option::weighted(0.95, (0.0f32..800.0, 0.0f32..800.0)),
        0u8..3,
        prop_oneof![Just(0.0), 0.0f64..0.05, Just(0.25)],
        prop::bool::weighted(0.1),
        prop::option::weighted(0.03, any::<bool>()),
    )
        .prop_map(|(at, kind, dt, child_open, external)| Sample { at, kind, dt, child_open, external })
}

fn config() -> impl Strategy<Value = HoverConfig> {
    (0.0f64..0.7, 0.0f64..0.4, prop_oneof![Just(0.0), 0.05f64..0.2], any::<bool>(), any::<bool>())
        .prop_map(|(open_delay, close_delay, rest, safe_polygon, mouse_only)| HoverConfig { open_delay, close_delay, rest, safe_polygon, mouse_only })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1500))]

    /// Whatever happens: effects alternate with the state, deadlines are always in the future
    /// (no busy repaint loop), and once the pointer is gone everything settles closed.
    #[test]
    fn storms_keep_the_machine_sane(
        cfg in config(),
        side in side(),
        samples in prop::collection::vec(sample(), 0..200),
    ) {
        let (r, f) = scene(side, 120.0, 30.0, 180.0, 200.0, 4.0, 0.0);
        let mut m = HoverIntent::default();
        let mut now = 0.0;
        let mut out = Vec::new();
        let mut sticky = false;
        for s in samples {
            now += s.dt;
            if let Some(open) = s.external {
                m.set_open(open);
                sticky = open;
            }
            let was_open = m.is_open();
            let frame = HoverFrame {
                now,
                pointer: s.at.map(|(x, y)| {
                    let at = Point::new(x, y);
                    HoverPointer {
                        at,
                        kind: [PointerType::Mouse, PointerType::Pen, PointerType::Touch][s.kind as usize],
                        over_reference: r.contains(at),
                        over_floating: was_open && f.contains(at),
                    }
                }),
                reference: r,
                floating: was_open.then_some(f),
                side,
                child_open: s.child_open,
            };
            out.clear();
            m.update(&cfg, &frame, &mut out);
            prop_assert!(out.len() <= 1, "{:?}", out);
            match out.first() {
                Some(HoverEffect::Open) => { prop_assert!(!was_open); sticky = false; }
                Some(HoverEffect::Close) => prop_assert!(was_open),
                None => prop_assert_eq!(was_open, m.is_open()),
            }
            if let Some(d) = m.next_deadline() {
                prop_assert!(d > now, "deadline {} <= now {}", d, now);
            }
        }
        // The pointer leaves the window; repaint at deadlines.
        for _ in 0..50 {
            now = m.next_deadline().unwrap_or(now + 0.016).max(now + 0.001);
            out.clear();
            let frame = HoverFrame { now, pointer: None, reference: r, floating: m.is_open().then_some(f), side, child_open: false };
            m.update(&cfg, &frame, &mut out);
        }
        prop_assert!(!m.is_open() || sticky, "stuck open after the pointer left");
        prop_assert_eq!(m.next_deadline(), None, "a timer is still running with nothing to do");
    }

    /// The delay group never has two members open.
    #[test]
    fn a_delay_group_has_at_most_one_open(ops in prop::collection::vec((0u8..4, any::<bool>(), 0.0f64..0.5), 0..100)) {
        let mut g = DelayGroup::new(0.3);
        let mut open: Vec<u8> = Vec::new();
        let mut now = 0.0;
        for (id, opening, dt) in ops {
            now += dt;
            if opening {
                if let Some(prev) = g.opened(id) {
                    open.retain(|&x| x != prev);
                }
                if !open.contains(&id) {
                    open.push(id);
                }
            } else {
                g.closed(&id, now);
                open.retain(|&x| x != id);
            }
            prop_assert!(open.len() <= 1, "{:?}", open);
        }
    }

    /// The announcer never shows expired text, never more than MAX_BATCH messages, and every
    /// change of text comes with a new revision.
    #[test]
    fn the_announcer_stays_clean(ops in prop::collection::vec((0u8..4, 0u8..2, prop_oneof![Just(0.0), 0.0f64..3.0], "[a-c ]{0,4}"), 0..120)) {
        let mut a = Announcer::default();
        let mut now = 0.0;
        let mut last_announced = [f64::NEG_INFINITY; 2];
        for (op, region, dt, text) in ops {
            now += dt;
            let p = if region == 0 { Politeness::Polite } else { Politeness::Assertive };
            let before = (a.text(p), a.revision(p));
            match op {
                0 | 1 => {
                    a.announce(text.clone(), p, now);
                    if !text.trim().is_empty() {
                        last_announced[region as usize] = now;
                        prop_assert_ne!(a.text(p), before.0.clone(), "an announcement must change the name");
                    }
                }
                2 => a.clear(p),
                _ => { a.tick(now); }
            }
            let after = (a.text(p), a.revision(p));
            if after.0 != before.0 {
                prop_assert!(after.1 > before.1);
            }
            a.tick(now);
            for (i, q) in [Politeness::Polite, Politeness::Assertive].into_iter().enumerate() {
                if now - last_announced[i] >= CLEAR_AFTER {
                    prop_assert_eq!(a.text(q), "", "stale text");
                }
                let words = a.text(q).split_whitespace().count();
                prop_assert!(words <= MAX_BATCH * 2);
            }
            if let Some(d) = a.next_deadline() {
                prop_assert!(d > now);
            }
        }
    }
}

// --- menu simulation (Radix: a diagonal move to a submenu doesn't switch submenus) ----------------------

/// A menu of 8 items, 200×28, stacked; item 2 has its submenu open to the right. The pointer
/// moves from item 2 to a target in the submenu, crossing items 3.. diagonally. A menu highlights
/// the item under the pointer unless the submenu's intent says the pointer is on its way.
fn diagonal_to_submenu(dt: f64, speed: f32, target: Point) -> (bool, Vec<usize>) {
    let item = |i: usize| Rect::new(0.0, i as f32 * 28.0, 200.0, 28.0);
    let submenu = Rect::new(202.0, 2.0 * 28.0 - 4.0, 180.0, 260.0);
    let mut s = Sim::new(HoverConfig::SUBMENU, item(2), submenu, Side::Right);
    let start = Point::new(160.0, 2.0 * 28.0 + 14.0);
    s.step(start, 0.0);
    s.idle(start, 0.15);
    assert!(s.m.is_open(), "submenu opened after its 100 ms delay");
    let mut highlighted = vec![2];
    let steps = ((start.distance_sq(target).sqrt()) / (speed * 1000.0 * dt as f32)).ceil() as usize;
    for i in 1..=steps {
        let p = lerp(start, target, i as f32 / steps as f32);
        s.step(p, dt);
        let under = (0..8).find(|&k| item(k).contains(p));
        if let Some(k) = under {
            if !s.m.is_traversing() && !item(2).contains(p) && *highlighted.last().unwrap() != k {
                highlighted.push(k);
            }
        }
    }
    (s.m.is_open(), highlighted)
}

#[test]
fn diagonal_moves_to_a_submenu_keep_it_open_at_every_frame_rate() {
    for dt in [1.0 / 240.0, 1.0 / 144.0, 1.0 / 60.0, 1.0 / 30.0] {
        for speed in [0.3, 0.8, 2.0] {
            for target in [Point::new(260.0, 250.0), Point::new(220.0, 150.0), Point::new(300.0, 60.0)] {
                let (open, highlighted) = diagonal_to_submenu(dt, speed, target);
                assert!(open, "closed: dt {dt}, speed {speed}, target {target:?}");
                assert_eq!(highlighted, [2], "siblings stole the highlight: dt {dt}, speed {speed}, target {target:?}");
            }
        }
    }
}

#[test]
fn moving_down_the_menu_instead_closes_the_submenu() {
    // The user changes their mind: straight down the menu, away from the submenu.
    let item = Rect::new(0.0, 56.0, 200.0, 28.0);
    let mut s = Sim::new(HoverConfig::SUBMENU, item, Rect::new(202.0, 52.0, 180.0, 260.0), Side::Right);
    s.step(Point::new(100.0, 70.0), 0.0);
    s.idle(Point::new(100.0, 70.0), 0.15);
    for i in 1..=10 {
        s.step(Point::new(100.0, 70.0 + i as f32 * 6.0), 1.0 / 60.0);
    }
    assert!(!s.m.is_open());
}

// --- tooltips in a toolbar (delay group) ------------------------------------------------------------

#[test]
fn sweeping_across_a_toolbar_shows_one_tooltip_at_a_time_instantly_after_the_first() {
    let buttons: Vec<Rect> = (0..6).map(|i| Rect::new(i as f32 * 40.0, 0.0, 36.0, 36.0)).collect();
    let tips: Vec<Rect> = buttons.iter().map(|b| Rect::new(b.x - 20.0, 44.0, 76.0, 24.0)).collect();
    let mut intents = vec![HoverIntent::default(); 6];
    let mut group = DelayGroup::new(DelayGroup::<usize>::TOOLTIP_TIMEOUT);
    let mut now = 0.0;
    let mut opened_at = [None; 6];
    let mut x = 10.0;
    while x < 236.0 {
        now += 1.0 / 60.0;
        x += if now < 0.8 { 0.0 } else { 4.0 }; // rest on the first button, then sweep
        let at = Point::new(x, 18.0);
        let mut close_now = None;
        for i in 0..6 {
            let open = intents[i].is_open();
            let cfg = group.config(HoverConfig::TOOLTIP, now);
            let frame = HoverFrame {
                now,
                pointer: Some(HoverPointer {
                    at,
                    kind: PointerType::Mouse,
                    over_reference: buttons[i].contains(at),
                    over_floating: open && tips[i].contains(at),
                }),
                reference: buttons[i],
                floating: open.then_some(tips[i]),
                side: Side::Bottom,
                child_open: false,
            };
            let mut out = Vec::new();
            intents[i].update(&cfg, &frame, &mut out);
            for e in out {
                match e {
                    HoverEffect::Open => {
                        opened_at[i].get_or_insert(now);
                        close_now = group.opened(i);
                    }
                    HoverEffect::Close => group.closed(&i, now),
                }
            }
        }
        if let Some(prev) = close_now {
            intents[prev].set_open(false);
        }
        assert!(intents.iter().filter(|m| m.is_open()).count() <= 1, "two tooltips at {now}");
    }
    let first = opened_at[0].expect("first tooltip");
    assert!(first >= 0.6, "the first waits for the delay");
    for (i, t) in opened_at.iter().enumerate().skip(1) {
        let t = t.expect("each button's tooltip showed");
        let entered = (i as f32 * 40.0 - 10.0) / 4.0 / 60.0 + 0.8;
        assert!(t - (entered as f64) < 0.05, "tooltip {i} not instant: {t} vs {entered}");
    }
}

// --- throughput -----------------------------------------------------------------------------------------

#[test]
fn speed_hover_updates_are_cheap() {
    let (r, f) = scene(Side::Right, 200.0, 28.0, 180.0, 260.0, 2.0, 0.0);
    let mut s = Sim::new(SAFE, r, f, Side::Right);
    let start = Instant::now();
    let n = 1_000_000;
    for i in 0..n {
        let t = (i % 100) as f32 / 100.0;
        let at = lerp(Point::new(450.0, 310.0), Point::new(560.0, 400.0), t);
        s.step(at, 0.004);
        if !s.m.is_open() {
            s.m.set_open(false);
            s.step(Point::new(480.0, 314.0), 0.0);
        }
    }
    let per = start.elapsed() / n;
    eprintln!("hover update: {per:?}");
    assert!(per.as_nanos() < 2_000, "{per:?} per update");
}

#[test]
fn speed_announcing_is_cheap_even_when_flooded() {
    let mut a = Announcer::default();
    let start = Instant::now();
    for i in 0..200_000 {
        a.announce(format!("{i} results"), Politeness::Polite, (i / 100) as f64 * 0.016);
        if i % 100 == 0 {
            a.tick(i as f64);
        }
    }
    let elapsed = start.elapsed();
    eprintln!("200k announcements: {elapsed:?}");
    assert!(elapsed.as_millis() < 500);
    assert!(a.text(Politeness::Polite).len() < 64, "bounded text");
}

#[test]
fn floating_ui_a_popup_overlapping_its_trigger_does_not_flicker() {
    // floating-ui #1910: a popup drawn over part of its trigger. The pointer resting in the
    // overlap must not open/close/open... every frame.
    for side in Side::ALL {
        let reference = Rect::new(100.0, 100.0, 80.0, 30.0);
        let floating = match side {
            Side::Bottom => Rect::new(100.0, 120.0, 120.0, 80.0),
            Side::Top => Rect::new(100.0, 30.0, 120.0, 80.0),
            Side::Right => Rect::new(170.0, 90.0, 100.0, 60.0),
            Side::Left => Rect::new(10.0, 90.0, 100.0, 60.0),
        };
        let cfg = HoverConfig { open_delay: 0.1, close_delay: 0.1, ..SAFE };
        let mut s = Sim::new(cfg, reference, floating, side);
        let overlap = Point::new(
            (reference.x.max(floating.x) + reference.right().min(floating.right())) / 2.0,
            (reference.y.max(floating.y) + reference.bottom().min(floating.bottom())) / 2.0,
        );
        s.step(overlap, 0.0);
        s.idle(overlap, 0.5);
        assert!(s.m.is_open(), "{side:?}");
        let before = s.effects.len();
        for _ in 0..240 {
            s.step(overlap, 1.0 / 120.0);
        }
        assert_eq!(s.effects.len(), before, "{side:?}: flickered {:?}", &s.effects[before..]);
    }
}

#[test]
fn floating_ui_the_pointer_leaving_the_window_cancels_a_pending_open() {
    let reference = Rect::new(0.0, 0.0, 50.0, 20.0);
    let cfg = HoverConfig { open_delay: 0.5, ..SAFE };
    let mut s = Sim::new(cfg, reference, Rect::new(0.0, 25.0, 100.0, 100.0), Side::Bottom);
    s.step(Point::new(10.0, 10.0), 0.0);
    s.now += 0.1;
    s.frame(None, false); // pointer gone (left the window)
    while let Some(d) = s.m.next_deadline() {
        s.now = d;
        s.frame(None, false);
    }
    s.now += 1.0;
    s.frame(None, false);
    assert!(!s.m.is_open());
    assert!(s.effects.is_empty(), "never opened: {:?}", s.effects);
}
