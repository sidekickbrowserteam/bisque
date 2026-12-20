//! Positioning tests.
//!
//! - `coords_*`: ported from Floating UI `packages/core/test/computeCoordsFromPlacement.test.ts`
//!   and `computePosition.test.ts` (same rects, same expected numbers).
//! - The middleware cases turn Floating UI's visual (Playwright) tests into numbers: each sets up
//!   the situation the screenshot shows (no room below, wider than the space, ...) and checks
//!   the coordinates by hand-worked arithmetic.
//! - `props`: property tests for the guarantees components rely on.

use super::*;

const BIG: Rect = Rect::new(-1000.0, -1000.0, 3000.0, 3000.0);
const REF: Rect = Rect::new(0.0, 0.0, 100.0, 100.0);
const FLOAT: (f32, f32) = (50.0, 50.0);

fn at(placement: Placement) -> (f32, f32) {
    let p = compute(REF, FLOAT, &Config::new(placement, BIG));
    (p.x, p.y)
}

// --- Floating UI computeCoordsFromPlacement.test.ts ------------------------------------------

#[test]
fn coords_bottom() {
    assert_eq!(at(Placement::BOTTOM), (25.0, 100.0));
    assert_eq!(at(Placement::BOTTOM_START), (0.0, 100.0));
    assert_eq!(at(Placement::BOTTOM_END), (50.0, 100.0));
}

#[test]
fn coords_top() {
    assert_eq!(at(Placement::TOP), (25.0, -50.0));
    assert_eq!(at(Placement::TOP_START), (0.0, -50.0));
    assert_eq!(at(Placement::TOP_END), (50.0, -50.0));
}

#[test]
fn coords_right() {
    assert_eq!(at(Placement::RIGHT), (100.0, 25.0));
    assert_eq!(at(Placement::RIGHT_START), (100.0, 0.0));
    assert_eq!(at(Placement::RIGHT_END), (100.0, 50.0));
}

#[test]
fn coords_left() {
    assert_eq!(at(Placement::LEFT), (-50.0, 25.0));
    assert_eq!(at(Placement::LEFT_START), (-50.0, 0.0));
    assert_eq!(at(Placement::LEFT_END), (-50.0, 50.0));
}

#[test]
fn returned_data() {
    // computePosition.test.ts 'returned data'
    let p = compute(REF, FLOAT, &Config::new(Placement::TOP, BIG));
    assert_eq!(p.placement, Placement::TOP);
    assert_eq!((p.x, p.y), (25.0, -50.0));
    assert_eq!((p.width, p.height), FLOAT);
    assert_eq!(p.available_height, None, "no size step, no measurement");
}

#[test]
fn rtl_mirrors_start_and_end_on_horizontal_edges_only() {
    let mut c = Config::new(Placement::BOTTOM_START, BIG);
    c.rtl = true;
    let p = compute(REF, FLOAT, &c);
    assert_eq!((p.x, p.y), (50.0, 100.0), "start = right edge in RTL");
    c.placement = Placement::RIGHT_START;
    let p = compute(REF, FLOAT, &c);
    assert_eq!((p.x, p.y), (100.0, 0.0), "vertical alignment is not mirrored");
}

// --- offset ----------------------------------------------------------------------------------

fn offset_cfg(placement: Placement, o: Offset) -> Config {
    Config::new(placement, BIG).with(Middleware::Offset(o))
}

#[test]
fn offset_moves_away_from_the_anchor_on_every_side() {
    let gap = Offset { main: 10.0, ..Offset::default() };
    let pos = |p| {
        let r = compute(REF, FLOAT, &offset_cfg(p, gap));
        (r.x, r.y)
    };
    assert_eq!(pos(Placement::BOTTOM), (25.0, 110.0));
    assert_eq!(pos(Placement::TOP), (25.0, -60.0));
    assert_eq!(pos(Placement::RIGHT), (110.0, 25.0));
    assert_eq!(pos(Placement::LEFT), (-60.0, 25.0));
}

#[test]
fn offset_cross_and_alignment_axis() {
    let p = compute(REF, FLOAT, &offset_cfg(Placement::BOTTOM, Offset { cross: 5.0, ..Offset::default() }));
    assert_eq!(p.x, 30.0);
    // alignmentAxis pushes inwards: towards the inside for `end`.
    let a = Offset { alignment: Some(5.0), ..Offset::default() };
    assert_eq!(compute(REF, FLOAT, &offset_cfg(Placement::BOTTOM_END, a)).x, 45.0);
    assert_eq!(compute(REF, FLOAT, &offset_cfg(Placement::BOTTOM_START, a)).x, 5.0);
    assert_eq!(compute(REF, FLOAT, &offset_cfg(Placement::BOTTOM, a)).x, 25.0, "ignored when centered");
}

// --- flip ------------------------------------------------------------------------------------

const SCREEN: Rect = Rect::new(0.0, 0.0, 400.0, 300.0);

fn flip_cfg(placement: Placement, f: Flip) -> Config {
    Config::new(placement, SCREEN).with(Middleware::Flip(f))
}

#[test]
fn flip_goes_above_when_there_is_no_room_below() {
    let reference = Rect::new(100.0, 250.0, 100.0, 30.0);
    let p = compute(reference, (50.0, 100.0), &flip_cfg(Placement::BOTTOM, Flip::default()));
    assert_eq!(p.placement, Placement::TOP);
    assert_eq!((p.x, p.y), (125.0, 150.0));
}

#[test]
fn flip_stays_when_it_fits() {
    let reference = Rect::new(100.0, 50.0, 100.0, 30.0);
    let p = compute(reference, (50.0, 100.0), &flip_cfg(Placement::BOTTOM, Flip::default()));
    assert_eq!(p.placement, Placement::BOTTOM);
}

#[test]
fn flip_best_fit_picks_the_side_that_overflows_least() {
    // 250 tall in a 300 tall screen: neither side fits.
    let low = Rect::new(100.0, 200.0, 100.0, 30.0); // 200 above, 70 below
    let p = compute(low, (50.0, 250.0), &flip_cfg(Placement::BOTTOM, Flip::default()));
    assert_eq!(p.placement, Placement::TOP);

    let high = Rect::new(100.0, 100.0, 100.0, 30.0); // 100 above, 170 below
    let p = compute(high, (50.0, 250.0), &flip_cfg(Placement::BOTTOM, Flip::default()));
    assert_eq!(p.placement, Placement::BOTTOM);
}

#[test]
fn flip_initial_strategy_keeps_the_asked_placement_when_nothing_fits() {
    let low = Rect::new(100.0, 200.0, 100.0, 30.0);
    let f = Flip { fallback_strategy: FallbackStrategy::Initial, ..Flip::default() };
    let p = compute(low, (50.0, 250.0), &flip_cfg(Placement::BOTTOM, f));
    assert_eq!(p.placement, Placement::BOTTOM);
}

#[test]
fn flip_tries_the_other_axis_with_fallback_axis_side() {
    let reference = Rect::new(100.0, 120.0, 50.0, 30.0);
    let f = Flip { fallback_axis_side: Some(Align::End), ..Flip::default() };
    let p = compute(reference, (100.0, 200.0), &flip_cfg(Placement::BOTTOM, f));
    assert_eq!(p.placement, Placement::RIGHT, "End tries right before left");
    assert_eq!((p.x, p.y), (150.0, 35.0));

    let f = Flip { fallback_axis_side: Some(Align::Start), ..Flip::default() };
    let p = compute(reference, (100.0, 200.0), &flip_cfg(Placement::BOTTOM, f));
    assert_eq!(p.placement, Placement::LEFT);
}

#[test]
fn flip_alignment_when_the_start_edge_runs_off_the_right() {
    let reference = Rect::new(300.0, 50.0, 80.0, 30.0);
    let f = Flip { cross_axis: CrossAxis::Alignment, ..Flip::default() };
    let p = compute(reference, (150.0, 100.0), &flip_cfg(Placement::BOTTOM_START, f));
    assert_eq!(p.placement, Placement::BOTTOM_END);
    assert_eq!((p.x, p.y), (230.0, 80.0));
}

#[test]
fn flip_uses_given_fallbacks_only() {
    let reference = Rect::new(100.0, 250.0, 100.0, 30.0);
    let f = Flip { fallbacks: Some(vec![Placement::RIGHT]), ..Flip::default() };
    let p = compute(reference, (50.0, 100.0), &flip_cfg(Placement::BOTTOM, f));
    assert_eq!(p.placement, Placement::RIGHT);
}

// --- shift / limitShift ----------------------------------------------------------------------

#[test]
fn shift_slides_back_on_screen_along_the_anchor() {
    let reference = Rect::new(370.0, 10.0, 20.0, 20.0);
    let c = Config::new(Placement::BOTTOM, SCREEN).with(Middleware::Shift(Shift { padding: 5.0.into(), ..Shift::default() }));
    let p = compute(reference, (100.0, 50.0), &c);
    assert_eq!((p.x, p.y), (295.0, 30.0));
    assert_eq!(p.shift, Some((-35.0, 0.0)));
    assert!(p.rect().is_within(&SCREEN.shrink(5.0.into())));
}

#[test]
fn limit_shift_keeps_the_popup_attached_to_an_offscreen_anchor() {
    let reference = Rect::new(500.0, 10.0, 20.0, 20.0); // right of the screen
    let free = Shift { padding: 5.0.into(), ..Shift::default() };
    let p = compute(reference, (100.0, 50.0), &Config::new(Placement::BOTTOM, SCREEN).with(Middleware::Shift(free)));
    assert_eq!(p.x, 295.0, "without a limit it detaches");
    let limited = Shift { limit: Some(LimitShift::default()), ..free };
    let p = compute(reference, (100.0, 50.0), &Config::new(Placement::BOTTOM, SCREEN).with(Middleware::Shift(limited)));
    assert_eq!(p.x, 400.0, "stops where its right edge meets the anchor's left edge");
}

// --- size ------------------------------------------------------------------------------------

#[test]
fn size_reports_the_room_and_fits_the_height() {
    let reference = Rect::new(100.0, 100.0, 100.0, 30.0);
    let c = Config::new(Placement::BOTTOM_START, SCREEN)
        .with(Middleware::Size(Size { fit_height: true, padding: 5.0.into(), ..Size::default() }));
    let p = compute(reference, (100.0, 400.0), &c);
    assert_eq!(p.available_height, Some(165.0));
    assert_eq!(p.available_width, Some(295.0));
    assert_eq!(p.height, 165.0);
    assert_eq!(p.rect().bottom(), 295.0);
}

#[test]
fn size_without_fit_only_measures() {
    let reference = Rect::new(100.0, 100.0, 100.0, 30.0);
    let c = Config::new(Placement::BOTTOM_START, SCREEN).with(Middleware::Size(Size { padding: 5.0.into(), ..Size::default() }));
    let p = compute(reference, (100.0, 400.0), &c);
    assert_eq!(p.height, 400.0);
    assert_eq!(p.available_height, Some(165.0));
}

// --- arrow -----------------------------------------------------------------------------------

#[test]
fn arrow_points_at_the_anchor_center() {
    let reference = Rect::new(100.0, 100.0, 20.0, 20.0);
    let c = Config::new(Placement::BOTTOM, SCREEN).with(Middleware::Arrow(Arrow { length: 10.0, padding: (5.0, 5.0) }));
    let p = compute(reference, (200.0, 50.0), &c);
    let a = p.arrow.unwrap();
    assert_eq!(a.offset, 95.0);
    assert_eq!(p.x + a.offset + 5.0, 110.0, "arrow center = anchor center");
    assert_eq!(a.center_offset, 0.0);
}

#[test]
fn arrow_follows_the_anchor_after_shift() {
    let reference = Rect::new(0.0, 100.0, 20.0, 20.0);
    let c = Config::new(Placement::BOTTOM, SCREEN)
        .with(Middleware::Shift(Shift::default()))
        .with(Middleware::Arrow(Arrow { length: 10.0, padding: (5.0, 5.0) }));
    let p = compute(reference, (200.0, 50.0), &c);
    assert_eq!(p.x, 0.0);
    let a = p.arrow.unwrap();
    assert_eq!(a.offset, 5.0);
    assert_eq!(a.center_offset, 0.0);
}

#[test]
fn arrow_keeps_its_padding_from_the_corner() {
    // Anchor's center is 2 pt from the popup's left edge; padding 8 wins.
    let reference = Rect::new(0.0, 100.0, 4.0, 20.0);
    let c = Config::new(Placement::BOTTOM, SCREEN)
        .with(Middleware::Shift(Shift::default()))
        .with(Middleware::Arrow(Arrow { length: 10.0, padding: (8.0, 8.0) }));
    let a = compute(reference, (200.0, 50.0), &c).arrow.unwrap();
    assert_eq!(a.offset, 8.0);
    assert!(a.center_offset < 0.0, "can't reach the center: reported");
}

// --- hide ------------------------------------------------------------------------------------

#[test]
fn hide_reports_a_clipped_anchor_and_an_escaped_popup() {
    let c = Config::new(Placement::BOTTOM, SCREEN).with(Middleware::Hide(Hide::default()));
    let p = compute(Rect::new(500.0, 10.0, 20.0, 20.0), (50.0, 50.0), &c);
    assert_eq!(p.reference_hidden, Some(true));
    assert_eq!(p.escaped, Some(true));
    let p = compute(Rect::new(100.0, 10.0, 20.0, 20.0), (50.0, 50.0), &c);
    assert_eq!((p.reference_hidden, p.escaped), (Some(false), Some(false)));
}

// --- the popup preset (Base UI defaults) -----------------------------------------------------

#[test]
fn popup_preset_drops_down_and_flips_up_near_the_bottom() {
    let high = Rect::new(50.0, 40.0, 200.0, 30.0);
    let p = compute(high, (200.0, 150.0), &Config::popup(Placement::BOTTOM_START, SCREEN, 4.0));
    assert_eq!(p.placement, Placement::BOTTOM_START);
    assert_eq!((p.x, p.y), (50.0, 74.0));

    let low = Rect::new(50.0, 240.0, 200.0, 30.0);
    let p = compute(low, (200.0, 150.0), &Config::popup(Placement::BOTTOM_START, SCREEN, 4.0));
    assert_eq!(p.placement, Placement::TOP_START);
    assert_eq!((p.x, p.y), (50.0, 86.0));
}

#[test]
fn popup_preset_list_shrinks_to_the_room_below() {
    // A long list under an input near the top: stays below, shrinks to fit.
    let input = Rect::new(50.0, 20.0, 200.0, 30.0);
    let c = Config::popup(Placement::BOTTOM_START, SCREEN, 4.0).fit(false, true);
    let p = compute(input, (200.0, 1000.0), &c);
    assert_eq!(p.placement, Placement::BOTTOM_START);
    assert_eq!(p.y, 54.0);
    assert_eq!(p.height, 300.0 - 5.0 - 54.0);
}

#[test]
fn a_degenerate_boundary_still_terminates() {
    let c = Config::popup(Placement::BOTTOM, Rect::new(0.0, 0.0, 0.0, 0.0), 4.0)
        .with(Middleware::Arrow(Arrow { length: 10.0, padding: (5.0, 5.0) }))
        .fit(true, true);
    let p = compute(Rect::new(10.0, 10.0, 10.0, 10.0), (100.0, 100.0), &c);
    assert!(p.x.is_finite() && p.y.is_finite());
}

// --- properties ------------------------------------------------------------------------------

mod props {
    use super::*;
    use proptest::prelude::*;

    fn placement() -> impl Strategy<Value = Placement> {
        let sides = prop_oneof![Just(Side::Top), Just(Side::Right), Just(Side::Bottom), Just(Side::Left)];
        let aligns = prop_oneof![Just(Align::Start), Just(Align::Center), Just(Align::End)];
        (sides, aligns).prop_map(|(s, a)| Placement::new(s, a))
    }

    /// A screen, an anchor inside its padded area, and a popup that fits on screen.
    fn scene() -> impl Strategy<Value = (Rect, Rect, (f32, f32))> {
        (200.0f32..1600.0, 200.0f32..1000.0).prop_flat_map(|(w, h)| {
            let screen = Rect::new(0.0, 0.0, w, h);
            (
                Just(screen),
                (5.0..w - 25.0, 5.0..h - 25.0, 1.0f32..200.0, 1.0f32..60.0)
                    .prop_map(move |(x, y, rw, rh)| Rect::new(x, y, rw.min(w - 5.0 - x), rh.min(h - 5.0 - y))),
                (1.0..w - 10.0, 1.0..h - 10.0),
            )
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 2000, max_global_rejects: 100_000, ..ProptestConfig::default() })]

        /// Shift (with limitShift) keeps the popup on screen along the anchor's edge whenever
        /// it fits, and never detaches it from the anchor.
        #[test]
        fn stays_on_screen_along_the_edge_and_touches_the_anchor((screen, anchor, size) in scene(), p in placement(), gap in 0.0f32..12.0) {
            let pos = compute(anchor, size, &Config::popup(p, screen, gap));
            let r = pos.rect();
            let inner = screen.shrink(5.0.into());
            let axis = pos.placement.align_axis();
            prop_assert!(r.pos(axis) >= inner.pos(axis) - 1e-2, "{r:?} {inner:?}");
            prop_assert!(r.pos(axis) + r.len(axis) <= inner.pos(axis) + inner.len(axis) + 1e-2, "{r:?} {inner:?}");
            // Attached: overlapping the anchor's extent along the edge (or touching it).
            prop_assert!(r.pos(axis) <= anchor.pos(axis) + anchor.len(axis) + 1e-2);
            prop_assert!(r.pos(axis) + r.len(axis) >= anchor.pos(axis) - 1e-2);
        }

        /// Whatever the placement, the popup sits on its side of the anchor, `gap` away: it
        /// never covers the anchor.
        #[test]
        fn never_covers_the_anchor((screen, anchor, size) in scene(), p in placement(), gap in 0.0f32..12.0) {
            let pos = compute(anchor, size, &Config::popup(p, screen, gap));
            let r = pos.rect();
            let ok = match pos.placement.side {
                Side::Bottom => (r.y - (anchor.bottom() + gap)).abs() < 1e-2,
                Side::Top => (r.bottom() - (anchor.y - gap)).abs() < 1e-2,
                Side::Right => (r.x - (anchor.right() + gap)).abs() < 1e-2,
                Side::Left => (r.right() - (anchor.x - gap)).abs() < 1e-2,
            };
            prop_assert!(ok, "{:?} {r:?} {anchor:?}", pos.placement);
        }

        /// If the popup fits on the asked side, it goes there (flip only moves it when needed).
        #[test]
        fn keeps_the_asked_side_when_it_fits((screen, anchor, size) in scene(), p in placement()) {
            let inner = screen.shrink(5.0.into());
            let room = match p.side {
                Side::Bottom => inner.bottom() - anchor.bottom() - size.1,
                Side::Top => anchor.y - inner.y - size.1,
                Side::Right => inner.right() - anchor.right() - size.0,
                Side::Left => anchor.x - inner.x - size.0,
            };
            prop_assume!(room >= 0.0);
            let pos = compute(anchor, size, &Config::popup(p, screen, 0.0));
            prop_assert_eq!(pos.placement.side, p.side);
        }

        /// With fit_height, a popup on a vertical side never runs off the top or bottom.
        #[test]
        fn fitted_lists_stay_on_screen((screen, anchor, size) in scene(), below in any::<bool>()) {
            let p = if below { Placement::BOTTOM_START } else { Placement::TOP_START };
            let pos = compute(anchor, (size.0, size.1 * 4.0), &Config::popup(p, screen, 4.0).fit(false, true));
            prop_assume!(pos.placement.side_axis() == Axis::Y);
            let r = pos.rect();
            prop_assert!(r.y >= -1e-2 && r.bottom() <= screen.bottom() + 1e-2, "{r:?}");
        }

        /// Finite output for any input, including garbage.
        #[test]
        fn always_finite(ax in -1e4f32..1e4, ay in -1e4f32..1e4, aw in 0.0f32..1e4, ah in 0.0f32..1e4,
                         fw in 0.0f32..1e4, fh in 0.0f32..1e4, sw in 0.0f32..1e4, sh in 0.0f32..1e4,
                         p in placement(), gap in -50.0f32..50.0) {
            let c = Config::popup(p, Rect::new(0.0, 0.0, sw, sh), gap)
                .fit(true, true)
                .with(Middleware::Arrow(Arrow { length: 10.0, padding: (5.0, 5.0) }))
                .with(Middleware::Hide(Hide::default()));
            let pos = compute(Rect::new(ax, ay, aw, ah), (fw, fh), &c);
            prop_assert!(pos.x.is_finite() && pos.y.is_finite() && pos.width.is_finite() && pos.height.is_finite());
        }
    }
}
