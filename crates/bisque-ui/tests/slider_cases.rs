//! Slider: the reference tests that `tests/slider.rs` doesn't cover: thumbs on top of each other,
//! what changes while one is dragged, tiny steps, no range at all. Radix, Base UI (`SliderRoot`,
//! `SliderControl`, `SliderThumb`), React Aria (`useSlider`).

use bisque_test::User;
use bisque_ui::core::locale::Direction;
use bisque_ui::{Button, Locale, NumberField, Orientation, Slider};
use egui::accesskit::Role;
use egui::{pos2, vec2, Key, PointerButton, Pos2, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

type U = User<'static, S>;

struct S {
    values: Vec<f64>,
    range: (f64, f64, Option<f64>),
    disabled: bool,
    gap: u32,
    width: f32,
    changed: usize,
    committed: Vec<Vec<f64>>,
    rings: Vec<bool>,
    dragging: Vec<bool>,
    thumbs: Vec<Rect>,
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let (min, max, step) = s.range;
    let (mut rings, mut dragging, mut thumbs) = (vec![], vec![], vec![]);
    let out =
        Slider::new("Price", &mut s.values).range(min, max, step).disabled(s.disabled).min_steps_between(s.gap).show(ui, vec2(s.width, 24.0), |_, state| {
            for t in &state.thumbs {
                rings.push(t.focus_visible);
                dragging.push(t.dragging);
                thumbs.push(t.rect);
            }
        });
    (s.rings, s.dragging, s.thumbs) = (rings, dragging, thumbs);
    s.changed += usize::from(out.changed.is_some());
    if out.committed {
        s.committed.push(s.values.clone());
    }
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn user(values: &[f64]) -> U {
    let s = S {
        values: values.to_vec(),
        range: (0.0, 100.0, Some(1.0)),
        disabled: false,
        gap: 0,
        width: 200.0,
        changed: 0,
        committed: vec![],
        rings: vec![],
        dragging: vec![],
        thumbs: vec![],
    };
    let h = Harness::builder().with_size(vec2(400.0, 200.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn center(u: &U, thumb: usize) -> Pos2 {
    u.state().thumbs[thumb].center()
}

fn drag(u: &mut U, from: Pos2, by: f32) {
    u.drag(from, from + vec2(by, 0.0), 8);
    u.settle();
}

#[test]
fn base_ui_thumbs_on_top_of_each_other_can_always_be_pulled_apart() {
    for (values, by, want) in
        [([100.0, 100.0], -40.0, [80.0, 100.0]), ([0.0, 0.0], 40.0, [0.0, 20.0]), ([50.0, 50.0], -40.0, [30.0, 50.0]), ([50.0, 50.0], 40.0, [50.0, 70.0])]
    {
        let mut u = user(&values);
        let from = center(&u, 0);
        drag(&mut u, from, by);
        assert_eq!(u.state().values, want, "from {values:?} by {by}");
        assert_eq!(u.state().committed, [want.to_vec()]);
    }
}

#[test]
fn base_ui_of_three_the_one_that_can_move_moves() {
    for (values, by, want) in [([100.0, 100.0, 100.0], -40.0, [80.0, 100.0, 100.0]), ([0.0, 0.0, 0.0], 40.0, [0.0, 0.0, 20.0])] {
        let mut u = user(&values);
        let from = center(&u, 1);
        drag(&mut u, from, by);
        assert_eq!(u.state().values, want);
    }
}

#[test]
fn base_ui_the_dragged_one_keeps_moving_after_it_has_met_another() {
    let mut u = user(&[20.0, 60.0]);
    let p = center(&u, 0);
    u.press_at(p, PointerButton::Primary);
    u.hover_at(p + vec2(120.0, 0.0));
    assert_eq!(u.state().values, [60.0, 60.0]);
    u.hover_at(p + vec2(40.0, 0.0));
    assert_eq!(u.state().values, [40.0, 60.0]);
    assert_eq!(u.state().dragging, [true, false]);
    u.release_at(p + vec2(40.0, 0.0), PointerButton::Primary);
    assert_eq!(u.state().committed, [vec![40.0, 60.0]]);
}

#[test]
fn base_ui_values_that_come_and_go_during_a_drag() {
    let mut u = user(&[20.0, 60.0]);
    let p = center(&u, 1);
    u.press_at(p, PointerButton::Primary);
    u.hover_at(p + vec2(20.0, 0.0));
    assert_eq!(u.state().values, [20.0, 70.0]);
    u.state_mut().values = vec![20.0];
    u.hover_at(p + vec2(40.0, 0.0));
    assert_eq!(u.state().values, [20.0]);
    u.state_mut().values = vec![20.0, 60.0];
    u.hover_at(p + vec2(60.0, 0.0));
    u.release_at(p + vec2(60.0, 0.0), PointerButton::Primary);
    assert_eq!(u.state().values, [20.0, 60.0], "that drag is over");
    assert!(u.state().committed.is_empty());
    let p = center(&u, 1);
    drag(&mut u, p, -20.0);
    assert_eq!(u.state().values, [20.0, 50.0]);
    // The first one goes while it is dragged: the next one, which is the first now, isn't.
    u.state_mut().values = vec![20.0, 50.0, 80.0];
    u.settle();
    let p = center(&u, 0);
    u.press_at(p, PointerButton::Primary);
    u.hover_at(p + vec2(10.0, 0.0));
    let before = u.state().committed.len();
    u.state_mut().values = vec![50.0, 80.0];
    u.hover_at(p + vec2(20.0, 0.0));
    u.release_at(p + vec2(20.0, 0.0), PointerButton::Primary);
    assert_eq!((u.state().values.as_slice(), u.state().committed.len()), ([50.0, 80.0].as_slice(), before));
}

#[test]
fn base_ui_disabled_during_a_drag_it_stops_and_loses_the_focus() {
    let mut u = user(&[20.0]);
    let p = center(&u, 0);
    u.press_at(p, PointerButton::Primary);
    u.hover_at(p + vec2(20.0, 0.0));
    assert_eq!(u.state().values, [30.0]);
    u.state_mut().disabled = true;
    u.hover_at(p + vec2(60.0, 0.0));
    u.release_at(p + vec2(60.0, 0.0), PointerButton::Primary);
    u.settle();
    assert_eq!((u.state().values.as_slice(), u.state().dragging.as_slice()), ([30.0].as_slice(), [false].as_slice()));
    assert_eq!(u.focused(), None);
    u.state_mut().disabled = false;
    u.hover_at(p);
    assert_eq!(u.state().values, [30.0]);
    u.tab();
    assert!(u.focused().is_some());
}

#[test]
fn base_ui_the_ring_shows_for_the_keyboard_not_for_the_mouse() {
    let mut u = user(&[20.0]);
    let p = center(&u, 0);
    u.click_at(p);
    assert_eq!(u.focused().as_deref(), Some("Price"));
    assert_eq!(u.state().rings, [false]);
    u.key(Key::ArrowRight);
    assert_eq!((u.state().values[0], u.state().rings[0]), (21.0, true));
}

#[test]
fn radix_tiny_and_scientific_steps_stay_exact() {
    for (max, step, want) in [(1e-6, 1e-7, 3e-7), (3e-5, 1.5e-6, 4.5e-6), (0.3, 0.1, 0.3), (-1e-8, 1e-8, -7e-8)] {
        let mut u = user(&[0.0]);
        let min = if max < 0.0 { -1e-7 } else { 0.0 };
        (u.state_mut().range, u.state_mut().values) = ((min, max, Some(step)), vec![min]);
        u.tab_to("Price");
        for _ in 0..3 {
            u.key(Key::ArrowRight);
        }
        assert_eq!(u.state().values, [want], "steps of {step}");
    }
}

#[test]
fn base_ui_without_a_range_nothing_breaks() {
    for range in [(5.0, 5.0, Some(1.0)), (9.0, 3.0, Some(1.0)), (5.0, 5.0, None)] {
        let mut u = user(&[5.0]);
        u.state_mut().range = range;
        u.settle();
        u.tab_to("Price");
        for key in [Key::ArrowRight, Key::Home, Key::End, Key::PageUp] {
            u.key(key);
        }
        let p = center(&u, 0);
        assert!(p.x.is_finite() && p.y.is_finite(), "{range:?}: {p:?}");
        drag(&mut u, p, 30.0);
        assert!(u.state().values[0].is_finite());
        let node = u.get_by_role(Role::Slider).accesskit_node();
        assert!(node.data().min_numeric_value() <= node.data().max_numeric_value());
    }
}

#[test]
fn base_ui_it_may_be_resized_while_dragged() {
    let mut u = user(&[50.0]);
    let p = center(&u, 0);
    u.press_at(p, PointerButton::Primary);
    u.state_mut().width = 100.0;
    u.settle();
    let left = u.state().thumbs[0].center().x - u.state().values[0] as f32;
    u.hover_at(pos2(left + 30.0, p.y));
    assert_eq!(u.state().values, [30.0]);
    u.release_at(pos2(left + 30.0, p.y), PointerButton::Primary);
    assert_eq!(u.state().committed, [vec![30.0]]);
}

#[test]
fn a_slider_with_no_width_or_no_values_does_not_break() {
    let mut u = user(&[50.0]);
    u.state_mut().width = 0.0;
    u.settle();
    let p = center(&u, 0);
    drag(&mut u, p, 10.0);
    assert!(u.state().values[0].is_finite());
    u.state_mut().values = vec![];
    u.state_mut().width = 200.0;
    u.settle();
    u.click_at(pos2(60.0, p.y));
    u.key(Key::ArrowRight);
    assert!(u.state().values.is_empty() && u.state().committed.is_empty());
}

#[test]
fn thumbs_held_apart_by_a_gap_can_be_pulled_apart_too_and_the_focus_follows() {
    let mut u = user(&[98.0, 100.0]);
    u.state_mut().gap = 2;
    u.settle();
    let p = center(&u, 1);
    drag(&mut u, p, -40.0);
    assert_eq!(u.state().values, [78.0, 100.0], "by as much as the pointer moved");
    assert_eq!(u.focused().as_deref(), Some("Price 1"));
    u.key(Key::ArrowRight);
    assert_eq!(u.state().values, [79.0, 100.0]);
}

#[test]
fn once_one_has_moved_the_drag_never_changes_thumbs() {
    let mut u = user(&[50.0, 50.0]);
    let p = center(&u, 0);
    u.press_at(p, PointerButton::Primary);
    u.hover_at(p - vec2(20.0, 0.0));
    assert_eq!(u.state().values, [40.0, 50.0]);
    u.hover_at(p + vec2(60.0, 0.0));
    assert_eq!(u.state().values, [50.0, 50.0], "it stops at the other one");
    u.release_at(p + vec2(60.0, 0.0), PointerButton::Primary);
    assert!(u.state().committed.is_empty(), "back where it began");
}

#[test]
fn a_press_beside_two_on_one_spot_can_go_either_way() {
    for (by, want) in [(-80.0, [0.0, 1.0]), (80.0, [1.0, 2.0])] {
        let mut u = user(&[1.0, 1.0]);
        u.state_mut().range = (0.0, 3.0, Some(1.0));
        u.settle();
        // Within the same step, but not on the thumbs: nothing changes yet.
        let p = center(&u, 0) + vec2(15.0, 0.0);
        drag(&mut u, p, by);
        assert_eq!(u.state().values, want, "by {by}");
    }
}

#[test]
fn radix_thumbs_can_stay_inside_the_track_at_both_ends() {
    for (vertical, rtl) in [(false, false), (false, true), (true, false)] {
        let size = if vertical { vec2(24.0, 200.0) } else { vec2(200.0, 24.0) };
        let h = Harness::builder().with_size(vec2(400.0, 300.0)).build_ui_state(
            move |ui, s: &mut (f64, Rect, Rect, Pos2)| {
                if rtl {
                    bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
                }
                let orientation = if vertical { Orientation::Vertical } else { Orientation::Horizontal };
                let (mut track, mut thumb, mut fill) = (Rect::NOTHING, Rect::NOTHING, Pos2::ZERO);
                Slider::single("Price", &mut s.0).orientation(orientation).thumbs_inside(true).show(ui, size, |_, st| {
                    (track, thumb, fill) = (st.track, st.thumbs[0].rect, st.point_at(st.thumbs[0].fraction));
                });
                (s.1, s.2, s.3) = (track, thumb, fill);
            },
            (0.0, Rect::NOTHING, Rect::NOTHING, Pos2::ZERO),
        );
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        for value in [0.0, 25.0, 100.0] {
            u.state_mut().0 = value;
            u.settle();
            let (_, track, thumb, fill) = *u.state();
            assert!(track.expand(0.01).contains_rect(thumb), "{value}: {thumb:?} in {track:?}");
            assert_eq!(fill, thumb.center(), "a fill ends at the thumb");
            let end = if vertical {
                thumb.bottom() == track.bottom()
            } else if rtl {
                thumb.right() == track.right()
            } else {
                thumb.left() == track.left()
            };
            assert_eq!(end, value == 0.0);
        }
        // The thumb's centre goes to the pointer.
        let track = u.state().1;
        let p = track.center() + if vertical { vec2(0.0, -45.0) } else { vec2(45.0, 0.0) };
        u.click_at(p);
        assert_eq!(u.state().0, if rtl { 25.0 } else { 75.0 });
        assert_eq!(u.state().2.center(), p);
        // Past the end of the travel, still on the track.
        u.click_at(if vertical {
            pos2(track.center().x, track.bottom() - 2.0)
        } else if rtl {
            pos2(track.right() - 2.0, track.center().y)
        } else {
            pos2(track.left() + 2.0, track.center().y)
        });
        assert_eq!(u.state().0, 0.0);
    }
}

#[test]
fn react_aria_text_still_being_typed_counts_before_a_press_on_the_track() {
    for field_first in [true, false] {
        let h = Harness::builder().with_size(vec2(400.0, 200.0)).build_ui_state(
            move |ui, s: &mut (f64, Rect, Vec<f64>)| {
                let field = |ui: &mut egui::Ui, v: &mut f64| {
                    let mut n = Some(*v);
                    NumberField::new("Exact", &mut n).range(Some(0.0), Some(100.0), Some(1.0)).show(ui, |ui, parts| {
                        parts.input(ui, 80.0);
                    });
                    *v = n.unwrap_or(*v);
                };
                if field_first {
                    field(ui, &mut s.0);
                }
                let mut track = Rect::NOTHING;
                let out = Slider::single("Price", &mut s.0).show(ui, vec2(200.0, 24.0), |_, st| track = st.track);
                s.1 = track;
                if out.committed {
                    s.2.push(s.0);
                }
                if !field_first {
                    field(ui, &mut s.0);
                }
            },
            (20.0, Rect::NOTHING, vec![]),
        );
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        u.settle();
        u.tab_to("Exact");
        u.chord(egui::Modifiers::COMMAND, Key::A);
        u.type_text("40");
        let track = u.state().1;
        u.click_at(pos2(track.left() + 160.0, track.center().y));
        u.settle();
        assert_eq!(u.state().0, 80.0, "field first: {field_first}");
        assert_eq!(u.state().2, [80.0]);
    }
}

#[test]
fn react_spectrum_a_second_finger_changes_nothing() {
    let mut u = user(&[50.0]);
    let p = center(&u, 0);
    u.touch_down(p);
    u.touch_move(p + vec2(20.0, 0.0));
    let finger = |u: &mut U, phase| {
        let pos = p - vec2(80.0, 0.0);
        u.harness().event(egui::Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(2), phase, pos, force: None });
        u.settle();
    };
    finger(&mut u, egui::TouchPhase::Start);
    finger(&mut u, egui::TouchPhase::End);
    assert_eq!((u.state().values[0], u.state().dragging[0]), (60.0, true));
    u.touch_move(p + vec2(40.0, 0.0));
    u.touch_up(p + vec2(40.0, 0.0));
    assert_eq!(u.state().committed, [vec![70.0]]);
}

#[test]
fn radix_a_gap_of_fractional_steps_stops_exactly() {
    for (range, gap, values, end, want) in [
        ((0.025, 0.525, 0.05), 2, [0.125, 0.425], true, [0.325, 0.425]),
        ((0.0, 1.0, 0.1), 3, [0.1, 0.7], true, [0.4, 0.7]),
        ((0.0, 1.0, 0.1), 2, [0.1, 0.7], false, [0.1, 0.3]),
        ((0.0, 0.7, 0.1), 1, [0.1, 0.3], true, [0.2, 0.3]),
    ] {
        let mut u = user(&values);
        (u.state_mut().range, u.state_mut().gap) = ((range.0, range.1, Some(range.2)), gap);
        u.state_mut().values = values.to_vec();
        u.settle();
        u.tab_to(if end { "Price 1" } else { "Price 2" });
        u.key(if end { Key::End } else { Key::Home });
        assert_eq!(u.state().values, want, "gap {gap} of {}", range.2);
        u.frames(3);
        assert_eq!(u.state().values, want, "and it stays");
        assert_eq!(u.state().committed.len(), 1);
    }
}

#[test]
fn base_ui_a_release_that_never_came_ends_the_drag_with_the_window() {
    let mut u = user(&[50.0]);
    let from = center(&u, 0);
    u.press_at(from, PointerButton::Primary);
    u.hover_at(from + vec2(20.0, 0.0));
    let value = u.state().values.clone();
    assert!(value[0] > 50.0);
    u.one_frame([egui::Event::WindowFocused(false)]);
    assert_eq!(u.state().committed, std::slice::from_ref(&value), "it counts");
    u.one_frame([egui::Event::WindowFocused(true)]);
    u.hover_at(from - vec2(40.0, 0.0));
    assert_eq!((u.state().values.as_slice(), u.state().dragging[0]), (value.as_slice(), false));
}
