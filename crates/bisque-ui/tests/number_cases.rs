//! NumberField: the reference tests that `tests/numberfield.rs` doesn't cover. Base UI
//! (`NumberFieldInput`, `NumberFieldRoot`, `useNumberFieldStepperButton`), React Spectrum and
//! React Aria (`NumberField.test.js`).

use bisque_test::User;
use bisque_ui::{Button, Locale, NumberField, ScrollArea};
use egui::{Event, Key, Modifiers, PointerButton};
use egui_kittest::kittest::NodeT;
use egui_kittest::Harness;

type U = User<'static, S>;

struct S {
    value: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    step: Option<f64>,
    any: bool,
    decimals: Option<u32>,
    percent: bool,
    grouping: bool,
    disabled: bool,
    read_only: bool,
    scroll: bool,
    locale: &'static str,
    changes: usize,
}

fn field(ui: &mut egui::Ui, s: &mut S) {
    let mut f = NumberField::new("Amount", &mut s.value).range(s.min, s.max, s.step).any_number(s.any).percent(s.percent);
    if let Some(d) = s.decimals {
        f = f.decimals(d);
    }
    let f = f.grouping(s.grouping).disabled(s.disabled).read_only(s.read_only);
    let out = ui.horizontal(|ui| {
        f.show(ui, |ui, parts| {
            parts.decrement(ui, |ui, _| ui.label(" - "));
            parts.input(ui, 120.0);
            parts.increment(ui, |ui, _| ui.label(" + "));
        })
    });
    s.changes += usize::from(out.inner.changed.is_some());
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    bisque_ui::set_locale(ui.ctx(), Locale::new(s.locale));
    if s.scroll {
        ScrollArea::vertical("Page").show(
            ui,
            |_, _| {},
            |ui| {
                field(ui, s);
                ui.add_space(900.0);
            },
        );
    } else {
        field(ui, s);
        Button::new("After").show(ui, |ui, _| ui.label("After"));
    }
}

fn user(f: impl FnOnce(&mut S)) -> U {
    let mut s = S {
        value: None,
        min: None,
        max: None,
        step: None,
        any: false,
        decimals: None,
        percent: false,
        grouping: true,
        disabled: false,
        read_only: false,
        scroll: false,
        locale: "en-US",
        changes: 0,
    };
    f(&mut s);
    let h = Harness::builder().with_size(egui::vec2(400.0, 300.0)).with_step_dt(0.02).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn text(u: &U) -> String {
    u.find("Amount").accesskit_node().data().value().unwrap_or_default().to_string()
}

/// Type over everything and press Enter: the value and what is shown.
fn enter(u: &mut U, t: &str) -> (Option<f64>, String) {
    u.tab_to("Amount");
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text(t);
    u.key(Key::Enter);
    (u.state().value, text(u))
}

fn is_disabled(u: &U, name: &str) -> bool {
    u.find(name).accesskit_node().data().is_disabled()
}

// --- typing -----------------------------------------------------------------------------------

#[test]
fn a_refused_character_leaves_the_caret_where_it_was() {
    let mut u = user(|s| s.value = Some(1234.0));
    u.tab_to("Amount");
    u.key(Key::End);
    u.key(Key::ArrowLeft);
    u.type_text("x");
    u.type_text("-");
    u.type_text("5");
    assert_eq!(text(&u), "1,2354");
    // What was selected stays selected.
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("x");
    u.type_text("7");
    assert_eq!(text(&u), "7");
}

#[test]
fn base_ui_a_second_minus_only_over_the_first() {
    let mut u = user(|s| s.value = Some(-12.0));
    u.tab_to("Amount");
    u.key(Key::Home);
    u.type_text("-");
    assert_eq!(text(&u), "-12");
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("-");
    assert_eq!(text(&u), "-");
}

#[test]
fn base_ui_pasting_goes_to_the_caret_or_over_the_selection() {
    let mut u = user(|s| s.value = Some(12.0));
    u.tab_to("Amount");
    let paste = |u: &mut U, t: &str| {
        u.harness().event(Event::Paste(t.to_owned()));
        u.settle();
    };
    u.key(Key::End);
    u.key(Key::ArrowLeft);
    paste(&mut u, "34");
    assert_eq!(text(&u), "1342");
    u.type_text("5");
    assert_eq!(text(&u), "13452", "the caret is after what was pasted");
    paste(&mut u, "abc");
    paste(&mut u, "5kg");
    assert_eq!(text(&u), "13452");
    u.chord(Modifiers::COMMAND, Key::A);
    paste(&mut u, "1,234.4");
    u.key(Key::Enter);
    assert_eq!(u.state().value, Some(1234.0));
    // Nothing goes into one that is only read.
    u.state_mut().read_only = true;
    u.settle();
    paste(&mut u, "9");
    assert_eq!((text(&u).as_str(), u.state().value), ("1,234", Some(1234.0)));
}

#[test]
fn spectrum_the_first_digit_before_a_separator_can_be_deleted() {
    let mut u = user(|s| s.value = Some(1024.0));
    u.tab_to("Amount");
    u.key(Key::Home);
    u.key(Key::Delete);
    assert_eq!(text(&u), ",024");
    u.key(Key::Enter);
    assert_eq!((u.state().value, text(&u).as_str()), (Some(24.0), "24"));
}

#[test]
fn base_ui_a_wrong_number_of_minus_or_letters_never_changes_the_value() {
    let mut u = user(|s| s.value = Some(3.0));
    for t in ["-", ".", "+", ","] {
        u.tab_to("Amount");
        u.chord(Modifiers::COMMAND, Key::A);
        u.type_text(t);
        u.key(Key::Enter);
        assert_eq!((u.state().value, text(&u).as_str(), u.state().changes), (Some(3.0), "3", 0), "{t}");
    }
}

// --- which numbers ----------------------------------------------------------------------------

#[test]
fn spectrum_any_number_in_the_range_is_kept_without_snapping() {
    let mut u = user(|s| (s.any, s.min, s.max) = (true, Some(0.0), Some(100.0)));
    assert_eq!(enter(&mut u, "12.345"), (Some(12.345), "12.345".into()));
    u.key(Key::ArrowUp);
    assert_eq!(u.state().value, Some(13.345));
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    assert_eq!(u.state().value, Some(11.345));
    assert_eq!(enter(&mut u, "250"), (Some(100.0), "100".into()));
    // With the steps it snaps.
    let mut u = user(|s| (s.min, s.max) = (Some(0.0), Some(100.0)));
    assert_eq!(enter(&mut u, "12.345"), (Some(12.0), "12".into()));
}

#[test]
fn base_ui_decimals_are_shown_and_what_is_typed_is_rounded_to_them() {
    let mut u = user(|s| (s.any, s.decimals) = (true, Some(2)));
    assert_eq!(enter(&mut u, "12.5"), (Some(12.5), "12.50".into()));
    assert_eq!(enter(&mut u, "0.129"), (Some(0.13), "0.13".into()));
    let mut u = user(|s| s.decimals = Some(2));
    assert_eq!(enter(&mut u, "1234"), (Some(1234.0), "1,234.00".into()));
}

#[test]
fn base_ui_a_value_finer_than_what_is_shown_survives_a_visit() {
    let mut u = user(|s| (s.any, s.value) = (true, Some(1.0 / 3.0)));
    for _ in 0..3 {
        u.tab_to("Amount");
        u.key(Key::Enter);
        u.tab();
        u.tab();
    }
    assert_eq!((u.state().value, u.state().changes), (Some(1.0 / 3.0), 0));
    u.tab_to("Amount");
    u.key(Key::ArrowUp);
    let v = u.state().value.unwrap();
    assert!((v - 4.0 / 3.0).abs() < 1e-12, "stepped from the value, not from the text: {v}");
}

#[test]
fn spectrum_percents_are_shown_typed_and_stepped_as_percents() {
    let mut u = user(|s| (s.percent, s.min, s.max, s.step, s.value) = (true, Some(0.0), Some(1.0), Some(0.01), Some(0.1)));
    assert_eq!(text(&u), "10%");
    u.tab_to("Amount");
    u.key(Key::ArrowUp);
    assert_eq!((u.state().value, text(&u).as_str()), (Some(0.11), "11%"));
    for t in ["50", "50%", "50 %", "%50"] {
        assert_eq!(enter(&mut u, t), (Some(0.5), "50%".into()), "{t}");
    }
    assert_eq!(enter(&mut u, "500"), (Some(1.0), "100%".into()));
    // The decimals are those of the text, not of the value.
    let mut u = user(|s| (s.percent, s.any, s.decimals, s.value) = (true, true, Some(1), Some(0.125)));
    assert_eq!(text(&u), "12.5%");
    assert_eq!(enter(&mut u, "33.33"), (Some(0.333), "33.3%".into()));
    // Only in a field of percents.
    let mut u = user(|s| s.value = Some(1.0));
    assert_eq!(enter(&mut u, "5%").0, Some(1.0));
}

#[test]
fn spectrum_without_grouping_none_is_shown_but_it_is_read() {
    let mut u = user(|s| (s.grouping, s.value) = (false, Some(12345.0)));
    assert_eq!(text(&u), "12345");
    assert_eq!(enter(&mut u, "9,876"), (Some(9876.0), "9876".into()));
    u.state_mut().grouping = true;
    u.tab();
    assert_eq!(text(&u), "9,876", "shown anew when the form changes");
}

// --- the buttons ------------------------------------------------------------------------------

#[test]
fn spectrum_the_buttons_follow_what_is_typed() {
    let mut u = user(|s| (s.min, s.max, s.value) = (Some(0.0), Some(10.0), Some(10.0)));
    assert!(is_disabled(&u, "Increase Amount") && !is_disabled(&u, "Decrease Amount"));
    u.tab_to("Amount");
    u.chord(Modifiers::COMMAND, Key::A);
    u.key(Key::Backspace);
    assert!(!is_disabled(&u, "Increase Amount"), "empty: it starts anew");
    u.type_text("5");
    assert!(!is_disabled(&u, "Increase Amount"));
    u.type_text("0");
    assert!(is_disabled(&u, "Increase Amount"), "50 is more than 10");
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("0");
    assert!(is_disabled(&u, "Decrease Amount"));
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("5");
    u.click("Increase Amount");
    assert_eq!(u.state().value, Some(6.0));
}

#[test]
fn base_ui_a_press_on_a_button_puts_the_caret_at_the_end() {
    let mut u = user(|s| s.value = Some(41.0));
    u.click("Increase Amount");
    assert_eq!(u.focused().as_deref(), Some("Amount"));
    u.type_text("7");
    assert_eq!(text(&u), "427");
}

#[test]
fn react_aria_a_finger_steps_when_it_is_lifted() {
    let mut u = user(|s| s.value = Some(0.0));
    let p = u.rect("Increase Amount").center();
    for expected in [1.0, 2.0] {
        u.touch_down(p);
        assert_eq!(u.state().value, Some(expected - 1.0));
        u.touch_up(p);
        assert_eq!(u.state().value, Some(expected));
    }
    assert_ne!(u.focused().as_deref(), Some("Amount"), "no on-screen keyboard");
}

/// The system took the finger for a gesture of its own: no more steps, and no more frames.
#[test]
fn a_finger_that_is_cancelled_steps_no_more() {
    for browser in [false, true] {
        let mut u = user(|s| s.value = Some(0.0));
        if browser {
            u.in_a_browser();
        }
        let p = u.rect("Increase Amount").center();
        u.touch_down(p);
        u.frames(90);
        let held = u.state().value;
        assert!(held > Some(1.0), "{held:?}");
        u.touch_cancel(p);
        let wait = u.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        assert!(wait > std::time::Duration::from_secs(1), "it rests: {wait:?}");
        u.frames(60);
        assert_eq!(u.state().value, held, "in a browser: {browser}");
        u.tap_at(p);
        assert_eq!(u.state().value, held.map(|v| v + 1.0));
    }
}

#[test]
fn react_aria_a_finger_that_scrolls_does_not_step() {
    let mut u = user(|s| (s.scroll, s.value) = (true, Some(0.0)));
    let p = u.rect("Increase Amount").center();
    u.touch_down(p);
    for i in 1..=8 {
        u.touch_move(p - egui::vec2(0.0, 5.0 * i as f32));
    }
    // Resting there is no holding.
    u.frames(60);
    u.touch_up(p - egui::vec2(0.0, 40.0));
    assert_eq!((u.state().value, u.state().changes), (Some(0.0), 0));
    // Nor does it step if the button is still under it.
    let mut u = user(|s| s.value = Some(0.0));
    let r = u.rect("Increase Amount");
    let (from, to) = (r.left_center() + egui::vec2(1.0, 0.0), r.right_center() - egui::vec2(1.0, 0.0));
    assert!(to.x - from.x > 8.0, "{r:?}");
    u.touch_down(from);
    u.touch_move(from + (to - from) * 0.5);
    u.touch_move(to);
    u.touch_up(to);
    assert_eq!((u.state().value, u.state().changes), (Some(0.0), 0));
    // A tap that trembles is a tap.
    let p = r.center();
    u.touch_down(p);
    u.touch_move(p + egui::vec2(2.0, 1.0));
    u.touch_move(p + egui::vec2(-1.0, 2.0));
    u.touch_up(p + egui::vec2(-1.0, 2.0));
    assert_eq!(u.state().value, Some(1.0));
}

#[test]
fn base_ui_a_field_disabled_while_a_button_is_held_stops_for_good() {
    let mut u = user(|s| s.value = Some(0.0));
    let p = u.rect("Increase Amount").center();
    u.press_at(p, PointerButton::Primary);
    assert_eq!(u.state().value, Some(1.0));
    u.state_mut().disabled = true;
    u.frames(60);
    assert_eq!(u.state().value, Some(1.0));
    u.state_mut().disabled = false;
    u.frames(60);
    assert_eq!(u.state().value, Some(1.0), "still held, but it was given up");
    u.release_at(p, PointerButton::Primary);
    u.click("Increase Amount");
    assert_eq!(u.state().value, Some(2.0));
}

#[test]
fn base_ui_a_value_the_app_sets_while_a_button_is_held_is_stepped_from() {
    let mut u = user(|s| s.value = Some(0.0));
    let p = u.rect("Increase Amount").center();
    u.press_at(p, PointerButton::Primary);
    u.state_mut().value = Some(100.0);
    u.frames(30);
    let v = u.state().value.unwrap();
    assert!(v > 100.0, "{v}");
    u.release_at(p, PointerButton::Primary);
}

#[test]
fn base_ui_a_wheel_that_turns_sideways_steps_nothing() {
    let mut u = user(|s| s.value = Some(5.0));
    u.tab_to("Amount");
    let at = u.rect("Amount").center();
    u.wheel_at(at, egui::vec2(-40.0, 0.0));
    assert_eq!(u.state().value, Some(5.0));
    u.wheel_at(at, egui::vec2(3.0, 40.0));
    assert_eq!(u.state().value, Some(6.0), "up, with a little noise to the side");
}

/// egui lays selectable text over what is below it: a drag marked the sign, and Ctrl+C copied it.
#[test]
fn a_drag_on_a_stepper_marks_no_text() {
    let mut u = user(|s| s.value = Some(5.0));
    for (name, by) in [("Increase Amount", 1.0), ("Decrease Amount", -1.0)] {
        let (before, r) = (u.state().value.unwrap(), u.rect(name));
        u.press_at(r.left_center() + egui::vec2(1.0, 0.0), PointerButton::Primary);
        u.hover_at(r.right_center() - egui::vec2(1.0, 0.0));
        u.input_mut().events.push(Event::Copy);
        u.step();
        let copied: Vec<_> = u.output().platform_output.commands.iter().filter(|c| matches!(c, egui::OutputCommand::CopyText(_))).cloned().collect();
        assert!(copied.is_empty(), "{name}: {copied:?}");
        u.release_at(r.right_center(), PointerButton::Primary);
        assert_eq!(u.state().value, Some(before + by), "{name}: the press counts once");
    }
    u.frames(10);
    assert!(u.output().viewport_output.get(&egui::ViewportId::ROOT).is_some_and(|v| !v.repaint_delay.is_zero()));
}
