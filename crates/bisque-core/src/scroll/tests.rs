//! Scroll geometry and visibility. Cases from Base UI (`ScrollAreaRoot.test.tsx`,
//! `ScrollAreaScrollbar.test.tsx`, `ScrollAreaViewport.test.tsx`) and Radix (`scroll-area.tsx`).

use super::*;
use proptest::prelude::*;

const A: Axis = Axis { viewport: 200.0, content: 1000.0, track: 200.0, min_thumb: 24.0 };

#[test]
fn base_ui_the_thumb_is_as_long_as_what_shows() {
    assert_eq!(A.thumb(0.0), Some(Thumb { start: 0.0, size: 40.0 }));
    assert_eq!(A.thumb(800.0), Some(Thumb { start: 160.0, size: 40.0 }));
    assert_eq!(A.thumb(400.0), Some(Thumb { start: 80.0, size: 40.0 }));
    let long = Axis { content: 100_000.0, ..A };
    assert_eq!(long.thumb(long.max_offset()), Some(Thumb { start: 176.0, size: 24.0 }), "never shorter than the minimum");
}

#[test]
fn base_ui_no_thumb_without_overflow() {
    for content in [0.0, 199.0, 200.0, 200.9, f32::NAN, f32::INFINITY] {
        let a = Axis { content, ..A };
        assert_eq!((a.thumb(0.0), a.max_offset(), a.press(50.0, 0.0)), (None, 0.0, None), "{content}");
    }
    assert_eq!(Axis { track: 0.0, ..A }.thumb(0.0), None);
}

#[test]
fn base_ui_overscroll_keeps_the_thumb_at_the_edge() {
    assert_eq!(A.thumb(-60.0), A.thumb(0.0));
    assert_eq!(A.thumb(900.0), A.thumb(800.0));
}

#[test]
fn base_ui_a_track_press_centers_the_thumb_there_and_a_thumb_press_moves_nothing() {
    assert_eq!(A.press(100.0, 0.0), Some((20.0, 400.0)));
    assert_eq!(A.press(199.0, 0.0), Some((20.0, 800.0)));
    assert_eq!(A.press(30.0, 0.0), Some((30.0, 0.0)));
    assert_eq!(A.press(40.0, 0.0), Some((40.0, 0.0)), "its very edge");
}

#[test]
fn base_ui_dragging_a_thumb_that_fills_the_track_does_not_jump() {
    let a = Axis { track: 20.0, ..A };
    assert_eq!(a.thumb(300.0), Some(Thumb { start: 0.0, size: 20.0 }));
    assert_eq!(a.drag(15.0, 5.0, 300.0), 300.0);
    assert_eq!(a.press(10.0, 300.0), Some((10.0, 300.0)));
}

#[test]
fn a_drag_stops_at_the_ends_and_keeps_its_hold() {
    assert_eq!(A.drag(-500.0, 10.0, 400.0), 0.0);
    assert_eq!(A.drag(900.0, 10.0, 400.0), 800.0);
    assert_eq!(A.drag(90.0, 10.0, 0.0), 400.0);
}

#[test]
fn keys_move_by_line_and_page_and_to_the_ends() {
    assert_eq!(A.page(), 175.0);
    assert_eq!(Axis { viewport: 800.0, ..A }.page(), 760.0, "a tall page keeps 40 points");
    assert_eq!(A.moved(0.0, Move::Lines(2), LINE), 80.0);
    assert_eq!(A.moved(100.0, Move::Pages(1), LINE), 275.0);
    assert_eq!(A.moved(100.0, Move::Pages(-1), LINE), 0.0);
    assert_eq!((A.moved(100.0, Move::End, LINE), A.moved(100.0, Move::Start, LINE)), (800.0, 0.0));
    assert_eq!(A.moved(-90.0, Move::Lines(1), LINE), 40.0, "from the edge, not from beyond it");
}

#[test]
fn base_ui_hidden_content_near_an_edge_counts_as_none() {
    assert_eq!(A.hidden(0.4), (0.0, 799.6));
    assert_eq!(A.hidden(799.5), (799.5, 0.0));
    assert_eq!(A.hidden(300.0), (300.0, 500.0));
    assert_eq!(Axis { content: 100.0, ..A }.hidden(5.0), (0.0, 0.0));
}

fn see(b: &mut Bars, show: ShowBars, now: f64, s: Signals) -> bool {
    b.update(show, now, s);
    b.visible(show, true)
}

const IDLE: Signals = Signals { scrolled: false, dragging: false, over_area: false, over_bar: false };

#[test]
fn radix_auto_and_always() {
    let b = Bars::default();
    assert!(b.visible(ShowBars::Auto, true) && !b.visible(ShowBars::Auto, false));
    assert!(b.visible(ShowBars::Always, false));
    assert!(!b.visible(ShowBars::Hover, false) && !b.visible(ShowBars::Scroll, false));
}

#[test]
fn radix_hover_shows_while_over_the_area_and_hides_after_the_delay() {
    let (mut b, over) = (Bars::default(), Signals { over_area: true, ..IDLE });
    assert!(!see(&mut b, ShowBars::Hover, 0.0, IDLE));
    assert!(see(&mut b, ShowBars::Hover, 1.0, over));
    assert!(see(&mut b, ShowBars::Hover, 9.0, over));
    assert!(see(&mut b, ShowBars::Hover, 9.5, IDLE));
    assert_eq!(b.next_deadline(ShowBars::Hover), Some(9.6));
    assert!(!see(&mut b, ShowBars::Hover, 9.6, IDLE));
    assert_eq!(b.next_deadline(ShowBars::Hover), None);
}

#[test]
fn radix_scroll_shows_only_for_scrolling_and_stays_under_the_pointer() {
    let (mut b, bar) = (Bars::default(), Signals { over_area: true, over_bar: true, ..IDLE });
    assert!(!see(&mut b, ShowBars::Scroll, 0.0, bar), "a hidden bar can't be hovered");
    assert!(see(&mut b, ShowBars::Scroll, 1.0, Signals { scrolled: true, ..IDLE }));
    assert!(see(&mut b, ShowBars::Scroll, 1.5, bar));
    assert!(see(&mut b, ShowBars::Scroll, 2.0, bar), "it stays while pointed at");
    assert!(see(&mut b, ShowBars::Scroll, 2.5, Signals { dragging: true, ..IDLE }));
    assert!(!see(&mut b, ShowBars::Scroll, 3.2, IDLE));
}

#[test]
fn base_ui_scrolling_ends_after_a_timeout() {
    let mut b = Bars::default();
    b.update(ShowBars::Auto, 1.0, Signals { scrolled: true, ..IDLE });
    assert!(b.is_scrolling());
    assert_eq!(b.next_deadline(ShowBars::Auto), Some(1.5), "bars that stay need no other wake-up");
    b.update(ShowBars::Auto, 1.5, IDLE);
    assert!(!b.is_scrolling());
}

proptest! {
    /// Whatever the sizes: the thumb is on the track, follows the offset, and pressing where it is
    /// or dragging it there and back loses nothing.
    #[test]
    fn the_thumb_and_the_offset_agree(viewport in 1.0f32..2000.0, content in 1.0f32..1e6, track in 1.0f32..2000.0, a in 0.0f32..1.0, b in 0.0f32..1.0, at in -100.0f32..2100.0) {
        let axis = Axis { viewport, content, track, min_thumb: MIN_THUMB };
        let max = axis.max_offset();
        if let (Some(t), Some(u)) = (axis.thumb(a * max), axis.thumb(b * max)) {
            prop_assert!(t.start >= -0.01 && t.start + t.size <= track + 0.01 && t.size > 0.0);
            prop_assert_eq!(t.size, u.size);
            prop_assert!((a <= b) == (t.start <= u.start) || (t.start - u.start).abs() < 0.01);
            // Back from the thumb's place: within what a hundredth of a point of thumb is worth.
            if track - t.size > 1.0 {
                let slack = 0.01 * max / (track - t.size) + 0.01 * max.max(1.0) * 0.01;
                prop_assert!((axis.drag(t.start + 3.0, 3.0, 0.0) - a * max).abs() <= slack.max(0.5));
            }
            let (hold, offset) = axis.press(at, a * max).unwrap();
            prop_assert!((0.0..=t.size).contains(&hold) && (0.0..=max).contains(&offset));
        } else {
            prop_assert_eq!(max, 0.0);
        }
        for by in [Move::Lines(1), Move::Pages(1), Move::End, Move::Lines(-1), Move::Pages(-1), Move::Start] {
            prop_assert!((0.0..=max).contains(&axis.moved(a * max, by, LINE)));
        }
        let (before, after) = axis.hidden(a * max);
        prop_assert!(before >= 0.0 && after >= 0.0 && before + after <= max * 1.000_001 + 0.01);
    }

    /// Bars only hide after the whole delay without a reason, and always ask to be woken for it.
    #[test]
    fn overlay_bars_never_stay_or_vanish_early(steps in prop::collection::vec((0.0f64..0.4, any::<[bool; 4]>()), 1..60), hover: bool) {
        let show = if hover { ShowBars::Hover } else { ShowBars::Scroll };
        let (mut b, mut now, mut last) = (Bars::default(), 0.0, None);
        for (dt, [scrolled, dragging, over_area, over_bar]) in steps {
            now += dt;
            let was = last.is_some_and(|t: f64| t + HIDE_DELAY > now);
            let visible = see(&mut b, show, now, Signals { scrolled, dragging, over_area, over_bar });
            if scrolled || dragging || (hover && over_area) || (was && over_bar) {
                last = Some(now);
            }
            prop_assert_eq!(visible, last.is_some_and(|t| t + HIDE_DELAY > now));
            prop_assert_eq!(b.next_deadline(show).is_some(), visible);
        }
    }
}
