//! Slider: APG slider and multi-thumb slider, ported cases from React Aria/Spectrum, Radix and
//! Base UI (docs/changes/0017), plus battle tests and a model test.

use bisque_test::User;
use bisque_ui::core::locale::Direction;
use bisque_ui::{Button, Locale, Orientation, PointerType, Slider};
use egui::accesskit::{Action, ActionData, Role};
use egui::{Key, Modifiers, PointerButton, Pos2, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Clone)]
struct S {
    values: Vec<f64>,
    min: f64,
    max: f64,
    step: Option<f64>,
    gap: u32,
    vertical: bool,
    rtl: bool,
    disabled: bool,
    percent: bool,
    labels: Vec<&'static str>,
    changes: Vec<(usize, PointerType)>,
    commits: usize,
    track: Rect,
    thumbs: Vec<Rect>,
}

impl Default for S {
    fn default() -> Self {
        Self {
            values: vec![50.0],
            min: 0.0,
            max: 100.0,
            step: Some(1.0),
            gap: 0,
            vertical: false,
            rtl: false,
            disabled: false,
            percent: false,
            labels: Vec::new(),
            changes: Vec::new(),
            commits: 0,
            track: Rect::NOTHING,
            thumbs: Vec::new(),
        }
    }
}

fn range(values: &[f64]) -> S {
    S { values: values.to_vec(), labels: vec!["Minimum", "Maximum"], ..S::default() }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let (orientation, size) = if s.vertical { (Orientation::Vertical, egui::vec2(20.0, 200.0)) } else { (Orientation::Horizontal, egui::vec2(200.0, 20.0)) };
    let mut slider = Slider::new("Volume", &mut s.values).range(s.min, s.max, s.step).min_steps_between(s.gap).orientation(orientation).disabled(s.disabled);
    if !s.labels.is_empty() {
        slider = slider.thumb_labels(s.labels.clone());
    }
    if s.percent {
        slider = slider.format(|v| format!("{v:.0}%"));
    }
    let (mut track, mut thumbs) = (Rect::NOTHING, Vec::new());
    let out = slider.show(ui, size, |_, st| {
        track = st.track;
        thumbs = st.thumbs.iter().map(|t| t.rect).collect();
    });
    s.track = track;
    s.thumbs = thumbs;
    if let Some(c) = out.changed {
        s.changes.push(c);
    }
    if out.committed {
        s.commits += 1;
    }
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

/// The point on the track at `value`.
fn at(u: &User<'_, S>, value: f64) -> Pos2 {
    let s = u.state();
    let f = ((value - s.min) / (s.max - s.min)) as f32;
    let t = s.track;
    if s.vertical {
        Pos2::new(t.center().x, t.bottom() - f * t.height())
    } else if s.rtl {
        Pos2::new(t.right() - f * t.width(), t.center().y)
    } else {
        Pos2::new(t.left() + f * t.width(), t.center().y)
    }
}

fn value(u: &User<'_, S>, name: &str) -> f64 {
    u.find(name).accesskit_node().data().numeric_value().unwrap()
}

fn bounds(u: &User<'_, S>, name: &str) -> (f64, f64) {
    let n = u.find(name).accesskit_node();
    (n.data().min_numeric_value().unwrap(), n.data().max_numeric_value().unwrap())
}

fn text(u: &User<'_, S>, name: &str) -> String {
    u.find(name).accesskit_node().data().value().unwrap().to_string()
}

fn focus(u: &mut User<'_, S>, name: &str) {
    u.tab_to(name);
}

// --- Semantics ---------------------------------------------------------------------------------

#[test]
fn semantics_single() {
    // APG "role=slider", aria-valuenow/min/max, orientation; RA "aria labels"; BU "has the
    // correct aria attributes".
    let u = user(S::default());
    let group = u.get_by_role(Role::Group).accesskit_node();
    assert_eq!(group.label().as_deref(), Some("Volume"));
    let n = u.find("Volume").accesskit_node();
    assert_eq!(n.role(), Role::Slider);
    assert_eq!(n.parent_id(), Some(group.id()), "the thumb sits in the group");
    let d = n.data();
    assert_eq!((d.numeric_value(), d.min_numeric_value(), d.max_numeric_value()), (Some(50.0), Some(0.0), Some(100.0)));
    assert_eq!(d.numeric_value_step(), Some(1.0));
    assert_eq!(d.numeric_value_jump(), Some(10.0));
    assert_eq!(d.value(), Some("50"));
    assert_eq!(d.orientation(), Some(egui::accesskit::Orientation::Horizontal));
    for a in [Action::Focus, Action::Increment, Action::Decrement, Action::SetValue] {
        assert!(d.supports_action(a), "{a:?}");
    }
    assert!(!d.is_disabled());
}

#[test]
fn semantics_range_each_thumb_is_bounded_by_its_neighbour() {
    // APG multi-thumb "aria-valuemax set on sliders" (thumb 0 max = thumb 1 value), "aria-valuemin".
    let u = user(range(&[20.0, 70.0]));
    assert_eq!(bounds(&u, "Minimum"), (0.0, 70.0));
    assert_eq!(bounds(&u, "Maximum"), (20.0, 100.0));
    let u = user(S { gap: 5, ..range(&[20.0, 70.0]) });
    assert_eq!(bounds(&u, "Minimum"), (0.0, 65.0));
    assert_eq!(bounds(&u, "Maximum"), (25.0, 100.0));
}

#[test]
fn default_thumb_names_for_several_thumbs() {
    let u = user(S { values: vec![10.0, 40.0, 90.0], ..S::default() });
    for name in ["Volume 1", "Volume 2", "Volume 3"] {
        assert_eq!(u.find(name).accesskit_node().role(), Role::Slider);
    }
}

#[test]
fn value_text_uses_the_step_decimals_or_a_custom_format() {
    // S1 "supports setting custom formatOptions", "custom getValueLabel"; BU "prop: format".
    let u = user(S { min: 0.0, max: 1.0, step: Some(0.05), values: vec![0.5], ..S::default() });
    assert_eq!(text(&u, "Volume"), "0.50");
    let u = user(S { percent: true, ..S::default() });
    assert_eq!(text(&u, "Volume"), "50%");
    let mut u = user(S { values: vec![1234.0], max: 5000.0, ..S::default() });
    assert_eq!(text(&u, "Volume"), "1,234");
    u.state_mut().rtl = false;
    bisque_ui::set_locale(&u.harness().ctx.clone(), Locale::new("de-DE"));
    u.settle();
    assert_eq!(text(&u, "Volume"), "1.234");
}

#[test]
fn vertical_announces_its_orientation() {
    let u = user(S { vertical: true, ..S::default() });
    assert_eq!(u.find("Volume").accesskit_node().data().orientation(), Some(egui::accesskit::Orientation::Vertical));
}

#[test]
fn screen_reader_hears_name_role_and_value() {
    let mut u = user(S::default());
    u.tab_to("Before");
    u.spoken();
    u.tab();
    let said = u.spoken().join(" | ");
    assert!(said.contains("Volume, slider, 50"), "{said}");
    u.key(Key::ArrowRight);
    let said = u.spoken().join(" | ");
    assert!(said.contains("51"), "the new value is read: {said}");
}

// --- Keyboard ---------------------------------------------------------------------------------

#[test]
fn arrows_step_up_and_down_and_commit_each_time() {
    // APG "right/up arrow increases by one step"; S1 "moves the slider in the correct direction".
    let mut u = user(S::default());
    focus(&mut u, "Volume");
    for (k, want) in [(Key::ArrowRight, 51.0), (Key::ArrowUp, 52.0), (Key::ArrowLeft, 51.0), (Key::ArrowDown, 50.0)] {
        u.key(k);
        assert_eq!(value(&u, "Volume"), want, "{k:?}");
    }
    assert_eq!(u.state().commits, 4);
    assert!(u.state().changes.iter().all(|c| c.1 == PointerType::Keyboard));
    assert_eq!(u.focused().as_deref(), Some("Volume"), "arrows don't move focus away");
}

#[test]
fn the_step_size_is_respected() {
    // S1 "respects the step size".
    let mut u = user(S { step: Some(20.0), values: vec![40.0], ..S::default() });
    focus(&mut u, "Volume");
    u.key(Key::ArrowRight);
    assert_eq!(value(&u, "Volume"), 60.0);
}

#[test]
fn at_the_ends_keys_do_nothing_and_commit_nothing() {
    // S1 "is clamped by min/max"; Radix "does not call onValueCommit when a key press does not
    // change the value".
    let mut u = user(S { values: vec![100.0], ..S::default() });
    focus(&mut u, "Volume");
    u.key(Key::ArrowRight);
    u.key(Key::End);
    u.key(Key::PageUp);
    assert_eq!(value(&u, "Volume"), 100.0);
    assert_eq!((u.state().commits, u.state().changes.len()), (0, 0));
    u.state_mut().values = vec![0.0];
    u.settle();
    u.key(Key::ArrowLeft);
    u.key(Key::Home);
    assert_eq!((u.state().commits, u.state().changes.len()), (0, 0));
}

#[test]
fn rtl_swaps_left_and_right_but_not_up_and_down() {
    // BU keyboardCases (rtl × horizontal); S1 "(left/right arrows, rtl)".
    let mut u = user(S { rtl: true, ..S::default() });
    focus(&mut u, "Volume");
    u.key(Key::ArrowLeft);
    assert_eq!(value(&u, "Volume"), 51.0);
    u.key(Key::ArrowRight);
    u.key(Key::ArrowRight);
    assert_eq!(value(&u, "Volume"), 49.0);
    u.key(Key::ArrowUp);
    assert_eq!(value(&u, "Volume"), 50.0);
}

#[test]
fn vertical_takes_all_four_arrows() {
    // BU keyboardCases (vertical): Up/Right increase, Down/Left decrease.
    let mut u = user(S { vertical: true, ..S::default() });
    focus(&mut u, "Volume");
    u.key(Key::ArrowUp);
    u.key(Key::ArrowRight);
    assert_eq!(value(&u, "Volume"), 52.0);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowLeft);
    assert_eq!(value(&u, "Volume"), 49.0);
}

#[test]
fn page_keys_and_shift_arrows_move_a_tenth_in_whole_steps() {
    // S1 "sets page size to a multiple of step" (0–230 step 10 → 20); Radix/BU Shift+arrow.
    let mut u = user(S { max: 230.0, step: Some(10.0), values: vec![50.0], ..S::default() });
    focus(&mut u, "Volume");
    u.key(Key::PageUp);
    assert_eq!(value(&u, "Volume"), 70.0);
    u.key(Key::PageDown);
    u.key(Key::PageDown);
    assert_eq!(value(&u, "Volume"), 30.0);
    u.chord(Modifiers::SHIFT, Key::ArrowRight);
    assert_eq!(value(&u, "Volume"), 50.0);
    u.chord(Modifiers::SHIFT, Key::ArrowDown);
    assert_eq!(value(&u, "Volume"), 30.0);
}

#[test]
fn home_and_end() {
    // APG "home sends value to minimum", "end ... maximum"; BU "key: End sets value to max".
    let mut u = user(S::default());
    focus(&mut u, "Volume");
    u.key(Key::End);
    assert_eq!(value(&u, "Volume"), 100.0);
    u.key(Key::Home);
    assert_eq!(value(&u, "Volume"), 0.0);
}

#[test]
fn home_and_end_on_a_range_stop_at_the_neighbour() {
    // APG multi-thumb "end ... on the lower thumb stops at the upper thumb's value"; BU "sets
    // value to the minimum possible value in a range slider".
    let mut u = user(S { gap: 2, ..range(&[20.0, 70.0]) });
    focus(&mut u, "Minimum");
    u.key(Key::End);
    assert_eq!(u.state().values, [68.0, 70.0]);
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Maximum"));
    u.key(Key::Home);
    assert_eq!(u.state().values, [68.0, 70.0]);
    u.key(Key::End);
    assert_eq!(u.state().values, [68.0, 100.0]);
}

#[test]
fn thumbs_never_cross_by_keyboard() {
    let mut u = user(range(&[48.0, 50.0]));
    focus(&mut u, "Minimum");
    for _ in 0..5 {
        u.key(Key::ArrowRight);
    }
    assert_eq!(u.state().values, [50.0, 50.0]);
    assert_eq!(u.focused().as_deref(), Some("Minimum"), "focus stays on the thumb (no swap)");
}

#[test]
fn modifier_arrows_do_nothing() {
    let mut u = user(S::default());
    focus(&mut u, "Volume");
    for m in [Modifiers::CTRL, Modifiers::ALT, Modifiers::COMMAND] {
        u.chord(m, Key::ArrowRight);
    }
    assert_eq!(value(&u, "Volume"), 50.0);
}

#[test]
fn holding_an_arrow_or_page_key_repeats() {
    // RAC "should support repeat keydown events when holding Page Up/Page Down".
    let mut u = user(S::default());
    focus(&mut u, "Volume");
    u.hold(Key::ArrowRight, 9);
    u.let_go(Key::ArrowRight);
    assert_eq!(value(&u, "Volume"), 60.0);
    u.hold(Key::PageDown, 2);
    u.let_go(Key::PageDown);
    assert_eq!(value(&u, "Volume"), 30.0);
}

#[test]
fn float_steps_land_on_round_numbers() {
    // BU "should round value to step precision"; S1 "does not lose precision".
    let mut u = user(S { min: 0.0, max: 1.0, step: Some(0.1), values: vec![0.0], ..S::default() });
    focus(&mut u, "Volume");
    for _ in 0..3 {
        u.key(Key::ArrowRight);
    }
    assert_eq!(u.state().values, [0.3]);
    assert_eq!(text(&u, "Volume"), "0.3");
    for _ in 0..7 {
        u.key(Key::ArrowRight);
    }
    assert_eq!(u.state().values, [1.0]);
}

#[test]
fn values_from_outside_are_put_in_range_and_order_silently() {
    // S1 "clamps value & defaultValue to the allowed range" (20 with max 10 step 3 → 9);
    // BU "clamps range values that fall outside the min and max bounds".
    let u = user(S { max: 10.0, step: Some(3.0), values: vec![20.0], ..S::default() });
    assert_eq!(u.state().values, [9.0]);
    assert!(u.state().changes.is_empty());
    let u = user(range(&[80.0, -5.0]));
    assert_eq!(u.state().values, [0.0, 80.0]);
    let u = user(S { values: vec![f64::NAN], ..S::default() });
    assert_eq!(u.state().values, [0.0]);
}

#[test]
fn an_off_grid_value_steps_to_the_next_grid_point() {
    // Radix "snaps to the next aligned value on arrow up/down without skipping a step".
    let mut u = user(S { step: None, values: vec![13.5], ..S::default() });
    assert_eq!(value(&u, "Volume"), 13.5, "no step: any value");
    u.state_mut().step = Some(10.0);
    u.state_mut().values = vec![10.0];
    u.settle();
    focus(&mut u, "Volume");
    u.key(Key::ArrowRight);
    assert_eq!(value(&u, "Volume"), 20.0);
}

#[test]
fn a_fractional_minimum_keeps_its_precision() {
    // Radix "steps from $min by $step without losing the minimum precision".
    let mut u = user(S { min: -0.5, max: 10.0, step: Some(1.0), values: vec![-0.5], ..S::default() });
    focus(&mut u, "Volume");
    u.key(Key::ArrowRight);
    assert_eq!(u.state().values, [0.5]);
}

// --- Pointer -----------------------------------------------------------------------------------

#[test]
fn pressing_the_track_moves_the_thumb_and_focuses_it() {
    // RAC "should support clicking on the track to move the thumb"; RA "set value of closest
    // thumb by clicking on track"; BU "should focus the slider when dragging".
    let mut u = user(S::default());
    let p = at(&u, 80.0);
    u.press_at(p, PointerButton::Primary);
    assert_eq!(value(&u, "Volume"), 80.0, "on press, not on release");
    assert_eq!(u.focused().as_deref(), Some("Volume"));
    assert_eq!(u.state().commits, 0, "commits on release");
    u.release_at(p, PointerButton::Primary);
    assert_eq!(u.state().commits, 1);
    assert_eq!(u.state().changes, [(0, PointerType::Mouse)]);
}

#[test]
fn dragging_follows_the_pointer_and_commits_once_on_release() {
    // RSt "should call onChange and onChangeEnd appropriately".
    let mut u = user(S::default());
    let (a, b) = (at(&u, 20.0), at(&u, 60.0));
    u.drag(a, b, 4);
    assert_eq!(value(&u, "Volume"), 60.0);
    assert!(u.state().changes.len() >= 4, "every move reports");
    assert_eq!(u.state().commits, 1);
}

#[test]
fn grabbing_a_thumb_off_centre_keeps_the_grab_point() {
    // Radix thumbAlignment; BU "preserves the grab offset when dragging".
    let mut u = user(S::default());
    let c = u.state().thumbs[0].center();
    let grab = c + egui::vec2(6.0, 0.0);
    u.press_at(grab, PointerButton::Primary);
    assert_eq!(value(&u, "Volume"), 50.0, "pressing a thumb doesn't move it");
    let px_per_unit = u.state().track.width() / 100.0;
    u.harness().event(egui::Event::PointerMoved(grab + egui::vec2(20.0 * px_per_unit, 0.0)));
    u.settle();
    assert_eq!(value(&u, "Volume"), 70.0, "moved by the drag, not jumped to the pointer");
    u.release_at(grab + egui::vec2(20.0 * px_per_unit, 0.0), PointerButton::Primary);
    assert_eq!(u.state().commits, 1);
}

#[test]
fn clicking_a_thumb_without_moving_changes_and_commits_nothing() {
    // BU "is not called when clicking on the thumb"; RSt "should not call onChange and
    // onChangeEnd if not being moved".
    let mut u = user(S::default());
    let c = u.state().thumbs[0].center();
    u.click_at(c + egui::vec2(3.0, 0.0));
    assert_eq!(value(&u, "Volume"), 50.0);
    assert_eq!((u.state().changes.len(), u.state().commits), (0, 0));
    assert_eq!(u.focused().as_deref(), Some("Volume"));
}

#[test]
fn a_drag_that_returns_to_the_start_commits_nothing() {
    let mut u = user(S::default());
    let (a, b) = (at(&u, 50.0), at(&u, 90.0));
    u.press_at(a, PointerButton::Primary);
    u.harness().event(egui::Event::PointerMoved(b));
    u.settle();
    u.harness().event(egui::Event::PointerMoved(a));
    u.settle();
    u.release_at(a, PointerButton::Primary);
    assert_eq!(value(&u, "Volume"), 50.0);
    assert_eq!(u.state().commits, 0);
}

#[test]
fn dragging_past_the_ends_clamps() {
    let mut u = user(S::default());
    let t = u.state().track;
    let (a, b) = (at(&u, 50.0), t.right_center() + egui::vec2(80.0, 30.0));
    u.drag(a, b, 3);
    assert_eq!(value(&u, "Volume"), 100.0);
    let c = t.left_center() - egui::vec2(80.0, 0.0);
    u.drag(at(&u, 100.0), c, 3);
    assert_eq!(value(&u, "Volume"), 0.0);
}

#[test]
fn vertical_drag_bottom_is_the_minimum() {
    let mut u = user(S { vertical: true, ..S::default() });
    let p = at(&u, 25.0);
    assert!(p.y > u.state().track.center().y);
    u.click_at(p);
    assert_eq!(value(&u, "Volume"), 25.0);
}

#[test]
fn rtl_track_fills_from_the_right() {
    // BU "should handle RTL": a press at 20% from the left gives 80.
    let mut u = user(S { rtl: true, ..S::default() });
    let t = u.state().track;
    u.click_at(Pos2::new(t.left() + 0.2 * t.width(), t.center().y));
    assert_eq!(value(&u, "Volume"), 80.0);
}

#[test]
fn the_closest_thumb_moves_and_stops_at_its_neighbour() {
    // RA "set value of closest thumb by clicking on track"; APG/S1: thumbs don't cross.
    let mut u = user(range(&[20.0, 70.0]));
    u.click_at(at(&u, 60.0));
    assert_eq!(u.state().values, [20.0, 60.0]);
    assert_eq!(u.focused().as_deref(), Some("Maximum"));
    u.click_at(at(&u, 30.0));
    assert_eq!(u.state().values, [30.0, 60.0]);
    u.drag(at(&u, 30.0), at(&u, 95.0), 4);
    assert_eq!(u.state().values, [60.0, 60.0], "the lower thumb stops at the upper one");
}

#[test]
fn stacked_thumbs_before_moves_the_lower_after_moves_the_upper() {
    // RA "should allow you to set value of before/after thumbs when thumbs stacked".
    let mut u = user(range(&[50.0, 50.0]));
    u.click_at(at(&u, 30.0));
    assert_eq!(u.state().values, [30.0, 50.0]);
    let mut u = user(range(&[50.0, 50.0]));
    u.click_at(at(&u, 80.0));
    assert_eq!(u.state().values, [50.0, 80.0]);
}

#[test]
fn right_click_and_ctrl_click_do_nothing() {
    // BU "should not react to right clicks".
    let mut u = user(S::default());
    let p = at(&u, 90.0);
    u.press_at(p, PointerButton::Secondary);
    u.release_at(p, PointerButton::Secondary);
    u.harness().event(egui::Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::CTRL });
    u.settle();
    u.release_at(p, PointerButton::Primary);
    assert_eq!(value(&u, "Volume"), 50.0);
}

#[test]
fn touch_drags_too() {
    let mut u = user(S::default());
    let (a, b) = (at(&u, 50.0), at(&u, 75.0));
    u.touch_down(a);
    u.harness().event(egui::Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(1), phase: egui::TouchPhase::Move, pos: b, force: None });
    u.harness().event(egui::Event::PointerMoved(b));
    u.settle();
    u.touch_up(b);
    assert_eq!(value(&u, "Volume"), 75.0);
    assert!(u.state().changes.iter().all(|c| c.1 == PointerType::Touch));
    assert_eq!(u.state().commits, 1);
}

#[test]
fn a_pointer_that_vanishes_mid_drag_still_commits() {
    // Radix "calls onValueCommit when capture is lost before pointerup"; BU "commits a track tap".
    let mut u = user(S::default());
    let (a, b) = (at(&u, 50.0), at(&u, 70.0));
    u.press_at(a, PointerButton::Primary);
    u.harness().event(egui::Event::PointerMoved(b));
    u.settle();
    u.harness().event(egui::Event::PointerGone);
    u.harness().event(egui::Event::PointerButton { pos: b, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    u.settle();
    assert_eq!(u.state().commits, 1);
    u.frames(3);
    assert_eq!(u.state().commits, 1, "once");
}

// --- Tab order, disabled, assistive technology ------------------------------------------------

#[test]
fn every_thumb_is_a_tab_stop_in_order() {
    // RAC "should support two thumbs"; BU Tab between thumbs.
    let mut u = user(range(&[20.0, 70.0]));
    u.tab_to("Before");
    for want in ["Minimum", "Maximum", "After"] {
        u.tab();
        assert_eq!(u.focused().as_deref(), Some(want));
    }
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Maximum"));
}

#[test]
fn disabled_ignores_everything_and_leaves_the_tab_order() {
    // S1 "(left/right arrows, isDisabled)", "cannot click and drag handle when disabled".
    let mut u = user(S { disabled: true, ..S::default() });
    assert!(u.find("Volume").accesskit_node().data().is_disabled());
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.click_at(at(&u, 90.0));
    u.drag(at(&u, 50.0), at(&u, 10.0), 3);
    u.at("Volume", Action::Increment);
    u.at_with("Volume", Action::SetValue, Some(ActionData::NumericValue(5.0)));
    assert_eq!(u.state().values, [50.0]);
    assert!(u.state().changes.is_empty());
}

#[test]
fn screen_reader_increment_decrement_and_set_value() {
    // AT-SPI / UIA RangeValue; S1 `fireEvent.change`; BU "does not change the value beyond min
    // and max".
    let mut u = user(S::default());
    u.at("Volume", Action::Increment);
    assert_eq!(value(&u, "Volume"), 51.0);
    u.at("Volume", Action::Decrement);
    u.at("Volume", Action::Decrement);
    assert_eq!(value(&u, "Volume"), 49.0);
    u.at_with("Volume", Action::SetValue, Some(ActionData::NumericValue(73.4)));
    assert_eq!(value(&u, "Volume"), 73.0, "snapped");
    u.at_with("Volume", Action::SetValue, Some(ActionData::NumericValue(500.0)));
    assert_eq!(value(&u, "Volume"), 100.0, "clamped");
    u.at_with("Volume", Action::SetValue, Some(ActionData::Value("12".into())));
    assert_eq!(value(&u, "Volume"), 12.0, "text is parsed");
    u.at_with("Volume", Action::SetValue, Some(ActionData::Value("loud".into())));
    assert_eq!(value(&u, "Volume"), 12.0, "nonsense is ignored");
    assert_eq!(u.state().commits, 6, "one per action that changed the value");
    assert!(u.state().changes.iter().all(|c| c.1 == PointerType::Virtual));
}

#[test]
fn screen_reader_set_value_respects_neighbours() {
    let mut u = user(range(&[20.0, 70.0]));
    u.at_with("Minimum", Action::SetValue, Some(ActionData::NumericValue(90.0)));
    assert_eq!(u.state().values, [70.0, 70.0]);
}

#[test]
fn screen_reader_focus() {
    let mut u = user(range(&[20.0, 70.0]));
    u.at("Maximum", Action::Focus);
    assert_eq!(u.focused().as_deref(), Some("Maximum"));
}

#[test]
fn min_steps_between_thumbs_holds_for_keys_pointer_and_screen_reader() {
    // Radix/BU minStepsBetweenThumbs.
    let mut u = user(S { gap: 10, ..range(&[20.0, 70.0]) });
    focus(&mut u, "Minimum");
    u.key(Key::End);
    assert_eq!(u.state().values, [60.0, 70.0]);
    u.click_at(at(&u, 55.0));
    u.drag(at(&u, 70.0), at(&u, 10.0), 3);
    assert_eq!(u.state().values[1] - u.state().values[0], 10.0, "{:?}", u.state().values);
    u.at_with("Maximum", Action::SetValue, Some(ActionData::NumericValue(0.0)));
    assert!(u.state().values[1] - u.state().values[0] >= 10.0);
}

// --- Battle ------------------------------------------------------------------------------------

#[test]
fn a_hundred_presses_in_one_frame_and_fast_clicks() {
    let mut u = user(S::default());
    focus(&mut u, "Volume");
    for _ in 0..100 {
        u.harness().event(egui::Event::Key { key: Key::ArrowRight, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE });
    }
    u.settle();
    assert_eq!(value(&u, "Volume"), 100.0);
    // Radix commits per key; we commit once per frame whose keys changed the value.
    let commits = u.state().commits;
    assert!((1..=50).contains(&commits), "{commits}");
    assert_eq!(commits, u.state().changes.len(), "one commit per changing frame");
    // Far enough apart that each click lands on the track, not on the thumb (a press on the
    // thumb grabs it without moving it).
    for i in 0..30 {
        let v = [10.0, 90.0, 30.0, 70.0, 50.0][i % 5];
        let p = at(&u, v);
        u.click_at(p);
        assert_eq!(value(&u, "Volume"), v);
    }
}

#[test]
fn a_range_that_changes_under_the_slider_stays_valid() {
    let mut u = user(range(&[20.0, 70.0]));
    focus(&mut u, "Maximum");
    u.state_mut().max = 50.0;
    u.settle();
    assert_eq!(u.state().values, [20.0, 50.0]);
    u.state_mut().min = 60.0;
    u.state_mut().max = 40.0; // swapped: repaired to 40..60
    u.settle();
    assert_eq!(u.state().values, [40.0, 50.0]);
    u.state_mut().step = Some(f64::NAN);
    u.state_mut().values = vec![];
    u.settle();
    u.key(Key::ArrowRight);
}

#[derive(Clone, Copy, Debug)]
struct Xs(u64);
impl Xs {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[test]
fn random_use_keeps_every_invariant_and_matches_a_key_model() {
    // Random keys (against a model of what each key does), clicks, drags and AT actions on a
    // three-thumb slider with a gap; after every step: ordered, apart, inside, on the grid,
    // nodes match the values, a change was reported exactly when a value changed.
    use bisque_ui::core::range::{Range, Thumbs};
    use bisque_ui::core::slider as core;
    for seed in 1..=8u64 {
        let mut rng = Xs(seed * 0x9E37_79B9_7F4A_7C15);
        let step = [1.0, 5.0, 0.5][seed as usize % 3];
        let gap = (seed % 3) as u32;
        let mut u = user(S { values: vec![10.0, 50.0, 90.0], step: Some(step), gap, rtl: seed % 2 == 0, labels: vec!["A", "B", "C"], ..S::default() });
        let thumbs = Thumbs { range: Range::new(0.0, 100.0, Some(step)), gap: f64::from(gap) };
        let names = ["A", "B", "C"];
        focus(&mut u, "A");
        for stepno in 0..40 {
            let before = u.state().values.clone();
            let changes_before = u.state().changes.len();
            let what = rng.below(10);
            let mut model: Option<Vec<f64>> = None;
            match what {
                0..=4 => {
                    let focused = u.focused().and_then(|f| names.iter().position(|n| *n == f));
                    let (key, sk) = match rng.below(8) {
                        0 => (Key::ArrowRight, core::SliderKey::Arrow(bisque_ui::core::locale::Arrow::Right, false)),
                        1 => (Key::ArrowLeft, core::SliderKey::Arrow(bisque_ui::core::locale::Arrow::Left, false)),
                        2 => (Key::ArrowUp, core::SliderKey::Arrow(bisque_ui::core::locale::Arrow::Up, false)),
                        3 => (Key::ArrowDown, core::SliderKey::Arrow(bisque_ui::core::locale::Arrow::Down, false)),
                        4 => (Key::PageUp, core::SliderKey::PageUp),
                        5 => (Key::PageDown, core::SliderKey::PageDown),
                        6 => (Key::Home, core::SliderKey::Home),
                        _ => (Key::End, core::SliderKey::End),
                    };
                    if let Some(i) = focused {
                        let mut m = before.clone();
                        let dir = if seed % 2 == 0 { Direction::Rtl } else { Direction::Ltr };
                        let to = core::apply(&thumbs.range, thumbs.bounds(&m, i), m[i], core::on_key(sk, dir));
                        thumbs.set(&mut m, i, to);
                        model = Some(m);
                    }
                    u.key(key);
                }
                5 => {
                    let v = rng.below(101) as f64;
                    let p = at(&u, v);
                    u.click_at(p);
                }
                6 => {
                    let (a, b) = (rng.below(101) as f64, rng.below(101) as f64);
                    let (pa, pb) = (at(&u, a), at(&u, b));
                    u.drag(pa, pb, 1 + rng.below(4) as usize);
                }
                7 => {
                    let name = names[rng.below(3) as usize];
                    u.at(name, if rng.below(2) == 0 { Action::Increment } else { Action::Decrement });
                }
                8 => u.tab(),
                _ => {
                    let name = names[rng.below(3) as usize];
                    u.at_with(name, Action::SetValue, Some(ActionData::NumericValue(rng.below(120) as f64 - 10.0)));
                }
            }
            let v = u.state().values.clone();
            let ctx = format!("seed {seed} step {stepno} action {what}: {before:?} -> {v:?}");
            if let Some(m) = model {
                assert_eq!(v, m, "{ctx}");
            }
            for w in v.windows(2) {
                assert!(w[1] - w[0] >= f64::from(gap) * step - 1e-9, "apart: {ctx}");
            }
            for (i, x) in v.iter().enumerate() {
                assert!((0.0..=100.0).contains(x), "inside: {ctx}");
                assert!(((x / step) - (x / step).round()).abs() < 1e-9, "on the grid: {ctx}");
                assert_eq!(value(&u, names[i]), *x, "node: {ctx}");
            }
            // A drag may go and come back: changes reported, same value at the end.
            if v != before || what != 6 {
                assert_eq!(u.state().changes.len() > changes_before, v != before, "a change is reported iff one happened: {ctx}");
            }
        }
    }
}
