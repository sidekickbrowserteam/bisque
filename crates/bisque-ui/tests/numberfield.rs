//! NumberField: APG spinbutton, ported cases from React Aria/Spectrum and Base UI
//! (docs/changes/0017), plus battle tests and a model test.

use bisque_test::User;
use bisque_ui::{Button, Locale, NumberField, PointerType};
use egui::accesskit::{Action, ActionData, Role};
use egui::{Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::NodeT;
use egui_kittest::Harness;

#[derive(Clone)]
struct S {
    value: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    step: Option<f64>,
    disabled: bool,
    read_only: bool,
    percent: bool,
    locale: &'static str,
    changes: Vec<PointerType>,
}

impl Default for S {
    fn default() -> Self {
        Self {
            value: Some(5.0),
            min: Some(0.0),
            max: Some(10.0),
            step: None,
            disabled: false,
            read_only: false,
            percent: false,
            locale: "en-US",
            changes: Vec::new(),
        }
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    bisque_ui::set_locale(ui.ctx(), Locale::new(s.locale));
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let out = ui
        .horizontal(|ui| {
            NumberField::new("Quantity", &mut s.value).range(s.min, s.max, s.step).disabled(s.disabled).read_only(s.read_only).percent(s.percent).show(
                ui,
                |ui, parts| {
                    parts.decrement(ui, |ui, _| ui.label(" - "));
                    parts.input(ui, 80.0);
                    parts.increment(ui, |ui, _| ui.label(" + "));
                },
            )
        })
        .inner;
    if let Some(c) = out.changed {
        s.changes.push(c);
    }
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(400.0, 300.0)).with_step_dt(0.02).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn text(u: &User<'_, S>) -> String {
    u.find("Quantity").accesskit_node().data().value().unwrap_or_default().to_string()
}

fn now(u: &mut User<'_, S>) -> f64 {
    u.harness().ctx.input(|i| i.time)
}

fn focus(u: &mut User<'_, S>) {
    u.tab_to("Quantity");
}

/// Clear the field and type `t` (keyboard focus selects all, so typing replaces).
fn retype(u: &mut User<'_, S>, t: &str) {
    focus(u);
    u.chord(Modifiers::COMMAND, Key::A);
    u.key(Key::Backspace);
    u.type_text(t);
}

// --- Semantics ---------------------------------------------------------------------------------

#[test]
fn semantics_spinbutton_and_steppers() {
    // APG spinbutton: role, aria-valuenow/min/max; buttons labelled and outside the Tab order.
    let u = user(S::default());
    let n = u.find("Quantity").accesskit_node();
    assert_eq!(n.role(), Role::SpinButton);
    let d = n.data();
    assert_eq!((d.numeric_value(), d.min_numeric_value(), d.max_numeric_value()), (Some(5.0), Some(0.0), Some(10.0)));
    assert_eq!((d.numeric_value_step(), d.numeric_value_jump()), (Some(1.0), Some(1.0)));
    assert!(d.supports_action(Action::Increment) && d.supports_action(Action::Decrement));
    assert_eq!(text(&u), "5");
    for name in ["Increase Quantity", "Decrease Quantity"] {
        let b = u.find(name).accesskit_node();
        assert_eq!(b.role(), Role::Button);
        assert!(b.data().supports_action(Action::Click));
    }
}

#[test]
fn the_buttons_are_not_tab_stops() {
    // APG spinbutton_quantity: buttons tabindex=-1.
    let mut u = user(S::default());
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Quantity"));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
}

#[test]
fn an_empty_field_has_no_value() {
    let u = user(S { value: None, ..S::default() });
    assert_eq!(u.find("Quantity").accesskit_node().data().numeric_value(), None);
    assert_eq!(text(&u), "");
}

#[test]
fn screen_reader_hears_name_role_and_value() {
    let mut u = user(S::default());
    u.tab_to("Before");
    u.spoken();
    u.tab();
    let said = u.spoken().join(" | ");
    assert!(said.contains("Quantity, spin button"), "{said}");
    assert!(said.contains('5'), "{said}");
}

// --- Keys --------------------------------------------------------------------------------------

#[test]
fn up_and_down_step_and_stop_at_the_limits() {
    // RA useSpinButton; APG "up arrow increases the value"; S1 clamped.
    let mut u = user(S::default());
    focus(&mut u);
    u.key(Key::ArrowUp);
    assert_eq!(u.state().value, Some(6.0));
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    assert_eq!(u.state().value, Some(4.0));
    assert_eq!(text(&u), "4");
    for _ in 0..20 {
        u.key(Key::ArrowUp);
    }
    assert_eq!(u.state().value, Some(10.0));
    assert!(u.state().changes.iter().all(|c| *c == PointerType::Keyboard));
    assert_eq!(u.focused().as_deref(), Some("Quantity"));
}

#[test]
fn page_keys_and_shift_arrows_move_a_page() {
    let mut u = user(S { max: Some(100.0), value: Some(50.0), ..S::default() });
    focus(&mut u);
    u.key(Key::PageUp);
    assert_eq!(u.state().value, Some(60.0));
    u.chord(Modifiers::SHIFT, Key::ArrowDown);
    u.chord(Modifiers::SHIFT, Key::ArrowDown);
    assert_eq!(u.state().value, Some(40.0));
    let mut u = user(S { min: None, max: None, value: Some(0.0), step: Some(2.0), ..S::default() });
    focus(&mut u);
    u.key(Key::PageDown);
    assert_eq!(u.state().value, Some(-20.0), "unbounded: 10 steps");
}

#[test]
fn home_and_end_go_to_the_limits_when_there_are_limits() {
    // BU "should set the value to min/max on keydown Home/End"; "does not prevent native caret
    // movement for Home/End without min/max".
    let mut u = user(S::default());
    focus(&mut u);
    u.key(Key::End);
    assert_eq!(u.state().value, Some(10.0));
    u.key(Key::Home);
    assert_eq!(u.state().value, Some(0.0));
    let mut u = user(S { min: None, max: None, ..S::default() });
    focus(&mut u);
    u.key(Key::Home);
    u.key(Key::End);
    assert_eq!(u.state().value, Some(5.0));
    u.type_text("0");
    u.key(Key::Enter);
    assert_eq!(u.state().value, Some(50.0), "End moved the caret: typing appended");
}

#[test]
fn holding_an_arrow_repeats() {
    // RAC "should support repeat keydown events when holding an arrow key".
    let mut u = user(S { max: Some(100.0), value: Some(0.0), ..S::default() });
    focus(&mut u);
    u.hold(Key::ArrowUp, 7);
    u.let_go(Key::ArrowUp);
    assert_eq!(u.state().value, Some(8.0));
}

#[test]
fn modifier_arrows_do_nothing() {
    let mut u = user(S::default());
    focus(&mut u);
    for m in [Modifiers::CTRL, Modifiers::ALT] {
        u.chord(m, Key::ArrowUp);
    }
    assert_eq!(u.state().value, Some(5.0));
}

// --- Typing and commit ------------------------------------------------------------------------

#[test]
fn typing_commits_on_enter_not_on_each_key() {
    // S1 "sets number value on enter"; the value doesn't change while typing.
    let mut u = user(S { max: Some(100.0), ..S::default() });
    retype(&mut u, "42");
    assert_eq!(u.state().value, Some(5.0), "not yet");
    u.key(Key::Enter);
    assert_eq!(u.state().value, Some(42.0));
    assert_eq!(u.focused().as_deref(), Some("Quantity"), "Enter keeps focus");
    assert_eq!(u.state().changes, [PointerType::Keyboard]);
}

#[test]
fn leaving_the_field_commits() {
    let mut u = user(S { max: Some(100.0), ..S::default() });
    retype(&mut u, "17");
    u.tab();
    assert_eq!(u.state().value, Some(17.0));
    assert_eq!(text(&u), "17");
}

#[test]
fn keyboard_focus_selects_the_text_so_typing_replaces_it() {
    // S1 "selects input text on focus".
    let mut u = user(S::default());
    focus(&mut u);
    u.type_text("7");
    u.key(Key::Enter);
    assert_eq!(u.state().value, Some(7.0));
}

#[test]
fn characters_that_cannot_make_a_number_are_refused() {
    // S1 "will not allow invalid characters", "cannot type random letter after a number".
    let mut u = user(S { max: Some(1000.0), ..S::default() });
    retype(&mut u, "");
    u.type_slowly("4a2!x");
    assert_eq!(text(&u), "42", "each bad key is refused");
    u.type_slowly("..");
    assert_eq!(text(&u), "42.", "a second decimal point is refused");
    retype(&mut u, "");
    u.type_text("4a2");
    assert_eq!(text(&u), "", "a paste that can't be a number is refused whole (React Spectrum)");
}

#[test]
fn a_minus_only_when_the_minimum_allows_it() {
    // S1 "will not allow typing of a number less than the min"; RA isValidPartialNumber.
    let mut u = user(S::default());
    retype(&mut u, "");
    u.type_slowly("-3");
    assert_eq!(text(&u), "3");
    let mut u = user(S { min: Some(-10.0), ..S::default() });
    retype(&mut u, "-3");
    u.key(Key::Enter);
    assert_eq!(u.state().value, Some(-3.0));
}

#[test]
fn partial_or_invalid_text_reverts_on_blur() {
    // S1 "if an invalid input is left, then revert to last good value"; "handles just typing
    // a minus sign".
    let mut u = user(S { min: None, ..S::default() });
    retype(&mut u, "-");
    u.tab();
    assert_eq!(u.state().value, Some(5.0));
    assert_eq!(text(&u), "5");
    assert!(u.state().changes.is_empty());
}

#[test]
fn clearing_the_field_empties_the_value() {
    // S1 "can be reset to blank using null"; BU "called with null when empty".
    let mut u = user(S::default());
    retype(&mut u, "");
    u.tab();
    assert_eq!(u.state().value, None);
    assert_eq!(u.state().changes.len(), 1);
}

#[test]
fn commit_snaps_to_the_step_and_clamps() {
    // S1 "rounds to step on commit" (step 5: 8 → 10), "sets invalid input value to valid step
    // on blur"; clamped to max.
    let mut u = user(S { max: Some(100.0), step: Some(5.0), ..S::default() });
    retype(&mut u, "8");
    u.key(Key::Enter);
    assert_eq!(u.state().value, Some(10.0));
    assert_eq!(text(&u), "10");
    retype(&mut u, "250");
    u.tab();
    assert_eq!(u.state().value, Some(100.0));
}

#[test]
fn a_decimal_starts_with_a_point() {
    // S1 "handles starting a number with a decimal".
    let mut u = user(S { step: Some(0.25), ..S::default() });
    retype(&mut u, ".5");
    u.key(Key::Enter);
    assert_eq!(u.state().value, Some(0.5));
    assert_eq!(text(&u), "0.50");
}

#[test]
fn locale_decimals_and_grouping() {
    // BU "typing behavior" (de-DE decimal); S1 "typing group characters works".
    let mut u = user(S { locale: "de-DE", max: None, step: Some(0.1), value: Some(1234.5), ..S::default() });
    assert_eq!(text(&u), "1.234,5");
    retype(&mut u, "2.000,3");
    u.key(Key::Enter);
    assert_eq!(u.state().value, Some(2000.3));
    retype(&mut u, "1.5");
    u.key(Key::Enter);
    assert_eq!(u.state().value, Some(1.5), "a lone dot typed on any keyboard is a decimal point");
}

#[test]
fn percent_input() {
    // BU "typing behavior" (percent).
    let mut u = user(S { percent: true, min: Some(0.0), max: Some(1.0), step: Some(0.01), value: Some(0.1), ..S::default() });
    retype(&mut u, "50%");
    u.key(Key::Enter);
    assert_eq!(u.state().value, Some(0.5));
}

#[test]
fn base_ui_a_percentage_is_written_and_typed_as_in_the_locale() {
    for (locale, shown, typed) in [("de-DE", "10\u{A0}%", "50 %"), ("tr", "%10", "%50"), ("tr", "%10", "50%"), ("en-US", "10%", "50")] {
        let mut u = user(S { locale, percent: true, min: Some(-1.0), max: Some(1.0), step: Some(0.01), value: Some(0.1), ..S::default() });
        assert_eq!(text(&u), shown, "{locale}");
        retype(&mut u, typed);
        u.key(Key::Enter);
        assert_eq!(u.state().value, Some(0.5), "{locale}: {typed}");
        assert_eq!(text(&u), shown.replace("10", "50"), "{locale}");
        u.key(Key::ArrowUp);
        assert_eq!(u.state().value, Some(0.51), "{locale}");
        // Its last digit goes, the sign stays: still a number.
        retype(&mut u, &shown.replace("10", "-5"));
        u.key(Key::Enter);
        assert_eq!(u.state().value, Some(-0.05), "{locale}");
    }
}

#[test]
fn typed_text_then_a_step_steps_from_the_typed_value() {
    // BU "steps when input is dirty but not blurred".
    let mut u = user(S { max: Some(100.0), ..S::default() });
    retype(&mut u, "40");
    u.key(Key::ArrowUp);
    assert_eq!(u.state().value, Some(41.0));
}

#[test]
fn stepping_from_empty_starts_at_the_min_or_max() {
    // S1 "starting from empty field, will start from the min / max / 0".
    let mut u = user(S { value: None, min: Some(3.0), ..S::default() });
    focus(&mut u);
    u.key(Key::ArrowUp);
    assert_eq!(u.state().value, Some(3.0));
    let mut u = user(S { value: None, ..S::default() });
    focus(&mut u);
    u.key(Key::ArrowDown);
    assert_eq!(u.state().value, Some(10.0));
    let mut u = user(S { value: None, min: None, max: None, ..S::default() });
    focus(&mut u);
    u.key(Key::ArrowUp);
    assert_eq!(u.state().value, Some(0.0));
}

#[test]
fn a_value_from_outside_shows_even_while_focused_and_is_repaired_silently() {
    let mut u = user(S { step: Some(2.0), ..S::default() });
    focus(&mut u);
    u.state_mut().value = Some(7.3);
    u.settle();
    assert_eq!(u.state().value, Some(8.0), "snapped to the grid from min");
    assert_eq!(text(&u), "8");
    u.state_mut().value = Some(f64::NAN);
    u.settle();
    assert_eq!(u.state().value, None);
    u.state_mut().value = Some(1e300);
    u.settle();
    assert_eq!(u.state().value, Some(10.0));
    assert!(u.state().changes.is_empty());
}

#[test]
fn absurd_input_is_handled() {
    let mut u = user(S { min: None, max: None, ..S::default() });
    retype(&mut u, "99999999999999999999999999");
    u.key(Key::Enter);
    assert!(u.state().value.is_some_and(f64::is_finite));
    retype(&mut u, &"9".repeat(400));
    u.key(Key::Enter);
    assert!(u.state().value.is_some_and(f64::is_finite), "{:?}", u.state().value);
}

// --- Buttons -----------------------------------------------------------------------------------

#[test]
fn dragging_over_the_text_selects_it() {
    let mut u = user(S::default());
    let r = u.rect("Quantity");
    let (from, to) = (r.left_center() + egui::vec2(1.0, 0.0), r.right_center() - egui::vec2(2.0, 0.0));
    u.press_at(from, PointerButton::Primary);
    u.harness().event(egui::Event::PointerMoved(to));
    u.frames(2);
    u.release_at(to, PointerButton::Primary);
    u.type_text("7");
    assert_eq!(text(&u), "7");
}

#[test]
fn a_button_press_steps_once_on_press_and_focuses_the_input() {
    // S1 "advances automatically if the arrows are held down" (a step at 0); RS focuses the
    // input on press.
    let mut u = user(S::default());
    let p = u.rect("Increase Quantity").center();
    u.press_at(p, PointerButton::Primary);
    assert_eq!(u.state().value, Some(6.0), "on press");
    assert_eq!(u.focused().as_deref(), Some("Quantity"));
    u.release_at(p, PointerButton::Primary);
    assert_eq!(u.state().value, Some(6.0));
    assert_eq!(u.state().changes, [PointerType::Mouse]);
}

#[test]
fn holding_a_button_repeats_after_400_ms_then_every_60() {
    // S1: a step at 0, none at 399, one at 400, then every 60 ms; BU constants 400/60.
    let mut u = user(S { max: Some(100.0), value: Some(0.0), ..S::default() });
    let p = u.rect("Increase Quantity").center();
    // The press lands on the first frame after the event; settling may run more frames.
    let t0 = now(&mut u) + 0.02;
    u.press_at(p, PointerButton::Primary);
    while now(&mut u) - t0 < 0.38 {
        u.frames(1);
    }
    assert_eq!(u.state().value, Some(1.0), "no repeat before 400 ms");
    while now(&mut u) - t0 < 0.4 + 0.06 * 5.0 + 0.001 {
        u.frames(1);
    }
    let elapsed = now(&mut u) - t0;
    let expected = 1.0 + ((elapsed - 0.4) / 0.06).floor() + 1.0;
    assert_eq!(u.state().value, Some(expected), "after {elapsed:.3} s");
    u.release_at(p, PointerButton::Primary);
    let v = u.state().value;
    u.frames(30);
    assert_eq!(u.state().value, v, "stops on release");
}

#[test]
fn holding_stops_at_the_limit() {
    // S1 "advances automatically to the limit and not beyond".
    let mut u = user(S { value: Some(8.0), ..S::default() });
    let p = u.rect("Increase Quantity").center();
    u.press_at(p, PointerButton::Primary);
    u.frames(80);
    assert_eq!(u.state().value, Some(10.0));
    assert!(u.find("Increase Quantity").accesskit_node().data().is_disabled(), "disabled at the limit (APG)");
    u.release_at(p, PointerButton::Primary);
}

#[test]
fn leaving_the_button_pauses_and_coming_back_steps_again() {
    // BU "stops stepping after mouseleave", "starts stepping again after mouseleave then
    // mouseenter".
    let mut u = user(S { max: Some(100.0), value: Some(0.0), ..S::default() });
    let p = u.rect("Increase Quantity").center();
    u.press_at(p, PointerButton::Primary);
    u.hover_at(Pos2::new(5.0, 250.0));
    u.frames(60);
    assert_eq!(u.state().value, Some(1.0));
    u.hover_at(p);
    assert_eq!(u.state().value, Some(2.0), "back in: one step at once");
    u.release_at(p, PointerButton::Primary);
}

#[test]
fn right_click_and_touch_on_the_buttons() {
    // BU "ignores non-primary pointer buttons"; RS uses a longer first delay for touch and
    // doesn't focus the input (no on-screen keyboard).
    let mut u = user(S { max: Some(100.0), value: Some(0.0), ..S::default() });
    let p = u.rect("Increase Quantity").center();
    u.press_at(p, PointerButton::Secondary);
    u.release_at(p, PointerButton::Secondary);
    assert_eq!(u.state().value, Some(0.0));
    let t0 = now(&mut u) + 0.02;
    u.touch_down(p);
    assert_eq!(u.state().value, Some(0.0), "it may be about to scroll");
    assert_ne!(u.focused().as_deref(), Some("Quantity"));
    while now(&mut u) - t0 < 0.55 {
        u.frames(1);
    }
    assert_eq!(u.state().value, Some(0.0), "touch waits 600 ms");
    u.frames(10);
    let held = u.state().value;
    assert!(held.unwrap() > 0.0);
    u.touch_up(p);
    assert_eq!(u.state().value, held, "lifting a finger that held it steps no more");
    assert!(u.state().changes.iter().all(|c| *c == PointerType::Touch));
}

#[test]
fn the_buttons_are_disabled_at_the_limits() {
    // APG spinbutton_quantity: aria-disabled at the limits.
    let u = user(S { value: Some(0.0), ..S::default() });
    assert!(u.find("Decrease Quantity").accesskit_node().data().is_disabled());
    assert!(!u.find("Increase Quantity").accesskit_node().data().is_disabled());
}

// --- Wheel ------------------------------------------------------------------------------------

#[test]
fn the_wheel_steps_only_while_focused_and_ignores_zoom() {
    // S1 "cannot scroll to step when not focused", "should not fire ... if it is a zoom event".
    let mut u = user(S::default());
    let p = u.rect("Quantity").center();
    u.wheel_at(p, egui::vec2(0.0, 50.0));
    assert_eq!(u.state().value, Some(5.0));
    focus(&mut u);
    u.wheel_at(p, egui::vec2(0.0, 50.0));
    assert_eq!(u.state().value, Some(6.0));
    u.wheel_at(p, egui::vec2(0.0, -50.0));
    u.wheel_at(p, egui::vec2(0.0, -50.0));
    assert_eq!(u.state().value, Some(4.0));
    u.harness().event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, 50.0),
        modifiers: Modifiers::CTRL,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    u.settle();
    assert_eq!(u.state().value, Some(4.0));
    u.wheel_at(Pos2::new(5.0, 250.0), egui::vec2(0.0, 50.0));
    assert_eq!(u.state().value, Some(4.0), "not over the field");
}

// --- Disabled, read-only, assistive technology ----------------------------------------------------

#[test]
fn disabled_is_inert_and_out_of_the_tab_order() {
    let mut u = user(S { disabled: true, ..S::default() });
    assert!(u.find("Quantity").accesskit_node().data().is_disabled());
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    let p = u.rect("Increase Quantity").center();
    u.click_at(p);
    u.at("Quantity", Action::Increment);
    assert_eq!(u.state().value, Some(5.0));
}

#[test]
fn read_only_is_focusable_but_unchangeable() {
    // S1 "isReadOnly cannot be stepped".
    let mut u = user(S { read_only: true, ..S::default() });
    assert!(u.find("Quantity").accesskit_node().data().is_read_only());
    focus(&mut u);
    u.key(Key::ArrowUp);
    u.type_text("9");
    u.key(Key::Enter);
    u.tab();
    u.at("Quantity", Action::Increment);
    assert_eq!(u.state().value, Some(5.0));
    assert!(u.find("Increase Quantity").accesskit_node().data().is_disabled());
}

#[test]
fn screen_reader_increment_decrement_and_set_value() {
    let mut u = user(S::default());
    u.at("Quantity", Action::Increment);
    assert_eq!(u.state().value, Some(6.0));
    u.at("Quantity", Action::Decrement);
    u.at("Quantity", Action::Decrement);
    assert_eq!(u.state().value, Some(4.0));
    u.at_with("Quantity", Action::SetValue, Some(ActionData::NumericValue(7.6)));
    assert_eq!(u.state().value, Some(8.0));
    u.at_with("Quantity", Action::SetValue, Some(ActionData::Value("3".into())));
    assert_eq!(u.state().value, Some(3.0));
    u.at_with("Quantity", Action::SetValue, Some(ActionData::Value("loud".into())));
    assert_eq!(u.state().value, Some(3.0));
    assert_eq!(text(&u), "3");
    u.at("Increase Quantity", Action::Click);
    assert_eq!(u.state().value, Some(4.0));
    assert!(u.state().changes.iter().all(|c| *c == PointerType::Virtual));
}

// --- Battle ------------------------------------------------------------------------------------

#[test]
fn a_hundred_keys_at_once_and_fast_clicks() {
    let mut u = user(S { max: Some(1000.0), value: Some(0.0), ..S::default() });
    focus(&mut u);
    for _ in 0..100 {
        u.harness().event(egui::Event::Key { key: Key::ArrowUp, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE });
    }
    u.settle();
    assert_eq!(u.state().value, Some(100.0));
    let p = u.rect("Increase Quantity").center();
    for _ in 0..20 {
        u.click_at(p);
    }
    assert_eq!(u.state().value, Some(120.0));
}

#[derive(Clone, Copy)]
struct Xs(u64);
impl Xs {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

#[test]
fn random_use_keeps_the_value_valid_and_the_text_in_sync() {
    // Random keys, typing (good and bad), Enter/Tab, buttons, wheel and AT on a field with a
    // fractional step; after every action: the value is none or on the grid inside the
    // bounds, the node matches it, and unfocused text shows it.
    use bisque_ui::core::number::Separators;
    use bisque_ui::core::numberfield::{text as shown, Bounds};
    for seed in 1..=8u64 {
        let mut rng = Xs(seed * 0x9E37_79B9_7F4A_7C15);
        let step = [1.0, 0.5, 0.25, 5.0][seed as usize % 4];
        let s = S { min: Some(-20.0), max: Some(40.0), step: Some(step), value: Some(0.0), ..S::default() };
        let b = Bounds::new(s.min, s.max, s.step);
        let mut u = user(s);
        for n in 0..40 {
            let what = rng.below(10);
            match what {
                0 => {
                    focus(&mut u);
                    u.key([Key::ArrowUp, Key::ArrowDown, Key::PageUp, Key::PageDown, Key::Home, Key::End][rng.below(6) as usize]);
                }
                1 | 2 => {
                    let t = ["12", "-3.5", "abc", "", "-", "1e9", "39.9", "7.25", "..1", "100"][rng.below(10) as usize];
                    retype(&mut u, t);
                }
                3 => u.key(Key::Enter),
                4 => u.tab(),
                5 => {
                    let name = if rng.below(2) == 0 { "Increase Quantity" } else { "Decrease Quantity" };
                    let p = u.rect(name).center();
                    u.click_at(p);
                }
                6 => {
                    let p = u.rect("Quantity").center();
                    u.wheel_at(p, egui::vec2(0.0, if rng.below(2) == 0 { 40.0 } else { -40.0 }));
                }
                7 => u.at("Quantity", if rng.below(2) == 0 { Action::Increment } else { Action::Decrement }),
                8 => u.at_with("Quantity", Action::SetValue, Some(ActionData::NumericValue(rng.below(100) as f64 - 50.0))),
                _ => u.shift_tab(),
            }
            let v = u.state().value;
            let ctx = format!("seed {seed} step {n} action {what}: {v:?}");
            if let Some(x) = v {
                assert!((-20.0..=40.0).contains(&x), "inside: {ctx}");
                assert_eq!(b.snap(x), Some(x), "on the grid: {ctx}");
            }
            assert_eq!(u.find("Quantity").accesskit_node().data().numeric_value(), v, "node: {ctx}");
            if u.focused().as_deref() != Some("Quantity") {
                assert_eq!(text(&u), shown(v, Separators::of("en-US"), &b, true, false), "text: {ctx}");
            }
        }
    }
}
