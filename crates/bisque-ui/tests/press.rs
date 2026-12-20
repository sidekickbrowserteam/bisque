//! Button and Checkbox through egui: press semantics per input type (React Aria usePress /
//! useCheckbox, APG button and checkbox).

use bisque_ui::core::PointerType;
use bisque_ui::{Button, ButtonState, Checkbox};
use egui::accesskit::{Role, Toggled};
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    presses: Vec<PointerType>,
    last: ButtonState,
    checked: bool,
    mixed: bool,
    toggles: usize,
}

fn harness() -> Harness<'static, S> {
    let mut h = Harness::new_ui_state(
        |ui, s: &mut S| {
            let out = Button::new("Save").show(ui, |ui, state| {
                ui.add_space(4.0);
                ui.horizontal(|ui| ui.add_space(60.0));
                *state
            });
            s.last = out.inner;
            s.presses.extend(out.pressed);
            let out = Checkbox::new(&mut s.checked, "Subscribe").mixed(s.mixed).show(ui, |ui, _| {
                ui.horizontal(|ui| ui.add_space(80.0));
            });
            if out.toggled.is_some() {
                s.toggles += 1;
                s.mixed = false;
            }
        },
        S::default(),
    );
    h.run();
    h
}

fn run(h: &mut Harness<'_, S>) {
    h.run();
    bisque_test::assert_accessible(&h.root().accesskit_node());
}

#[test]
fn button_is_a_named_button() {
    let h = harness();
    h.get_by_role_and_label(Role::Button, "Save");
}

#[test]
fn pointer_click_presses_once_as_mouse() {
    let mut h = harness();
    h.get_by_role(Role::Button).click();
    run(&mut h);
    assert_eq!(h.state().presses, [PointerType::Mouse]);
}

#[test]
fn space_presses_on_release_not_on_key_down() {
    let mut h = harness();
    h.get_by_role(Role::Button).focus();
    run(&mut h);
    h.key_down(Key::Space);
    run(&mut h);
    assert!(h.state().presses.is_empty(), "no activation while Space is held");
    assert!(h.state().last.pressed, "but it looks pressed");
    h.key_up(Key::Space);
    run(&mut h);
    assert_eq!(h.state().presses, [PointerType::Keyboard]);
}

#[test]
fn enter_presses_the_button() {
    let mut h = harness();
    h.get_by_role(Role::Button).focus();
    run(&mut h);
    h.key_press(Key::Enter);
    run(&mut h);
    assert_eq!(h.state().presses, [PointerType::Keyboard]);
}

#[test]
fn screen_reader_click_is_a_virtual_press() {
    let mut h = harness();
    h.get_by_role(Role::Button).click_accesskit();
    run(&mut h);
    assert_eq!(h.state().presses, [PointerType::Virtual]);
}

#[test]
fn focus_ring_shows_for_keyboard_not_for_pointer() {
    let mut h = harness();
    h.key_press(Key::Tab);
    run(&mut h);
    assert!(h.state().last.focused);
    assert!(h.state().last.focus_visible, "Tab shows the ring");
    h.get_by_role(Role::Button).click();
    run(&mut h);
    assert!(!h.state().last.focus_visible, "a click hides it");
}

#[test]
fn checkbox_space_toggles_enter_does_not() {
    let mut h = harness();
    h.get_by_role(Role::CheckBox).focus();
    run(&mut h);
    h.key_press(Key::Enter);
    run(&mut h);
    assert!(!h.state().checked, "Enter is for submitting forms, not toggling");
    h.key_press(Key::Space);
    run(&mut h);
    assert!(h.state().checked);
    assert_eq!(h.get_by_role(Role::CheckBox).accesskit_node().toggled(), Some(Toggled::True));
}

#[test]
fn checkbox_click_and_screen_reader_click_toggle() {
    let mut h = harness();
    h.get_by_role(Role::CheckBox).click();
    run(&mut h);
    assert!(h.state().checked);
    h.get_by_role(Role::CheckBox).click_accesskit();
    run(&mut h);
    assert!(!h.state().checked);
    assert_eq!(h.state().toggles, 2);
}

#[test]
fn mixed_checkbox_reports_mixed_and_becomes_checked() {
    let mut h = harness();
    h.state_mut().mixed = true;
    run(&mut h);
    assert_eq!(h.get_by_role(Role::CheckBox).accesskit_node().toggled(), Some(Toggled::Mixed));
    h.get_by_role(Role::CheckBox).click();
    run(&mut h);
    assert!(h.state().checked);
    assert_eq!(h.get_by_role(Role::CheckBox).accesskit_node().toggled(), Some(Toggled::True));
}
