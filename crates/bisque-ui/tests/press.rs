//! Button and Checkbox through egui: press semantics per input type (React Aria usePress /
//! useCheckbox, APG button and checkbox).

use bisque_ui::core::PointerType;
use bisque_ui::{Button, ButtonState, Checkbox, CheckboxState};
use egui::accesskit::{Role, Toggled};
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    presses: Vec<PointerType>,
    last: ButtonState,
    last_checkbox: CheckboxState,
    checked: bool,
    mixed: bool,
    toggles: usize,
}

fn harness() -> Harness<'static, S> {
    let mut h = Harness::new_ui_state(
        |ui, s: &mut S| {
            // Real text inside both controls: the text must not steal hover or clicks.
            let out = Button::new("Save").show(ui, |ui, state| {
                egui::Frame::new().inner_margin(8).show(ui, |ui| ui.label("Save"));
                *state
            });
            s.last = out.inner;
            s.presses.extend(out.pressed);
            let out = Checkbox::new(&mut s.checked, "Subscribe").mixed(s.mixed).show(ui, |ui, state| {
                ui.horizontal(|ui| {
                    ui.add_space(20.0); // where the box would be painted
                    ui.label("Subscribe to updates");
                });
                *state
            });
            s.last_checkbox = out.inner;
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

/// The text node a control's content closure laid out.
fn text_rect(h: &Harness<'_, S>, text: &str) -> egui::Rect {
    h.get_by(|n| n.role() == Role::Label && n.value().as_deref() == Some(text)).rect()
}

#[test]
fn pointer_over_the_text_inside_a_button_still_hovers_the_button() {
    // Regression: moving from the button's padding onto its label dropped the hover look.
    let mut h = harness();
    let button = h.get_by_role(Role::Button).rect();
    h.hover_at(button.left_top() + egui::vec2(2.0, 2.0)); // padding
    run(&mut h);
    assert!(h.state().last.hovered);
    h.hover_at(text_rect(&h, "Save").center()); // the text itself
    run(&mut h);
    assert!(h.state().last.hovered, "hover must stay on when the pointer is over the text");
}

#[test]
fn clicking_the_text_inside_a_button_presses_it() {
    let mut h = harness();
    let at = text_rect(&h, "Save").center();
    h.hover_at(at);
    run(&mut h);
    h.event(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() });
    run(&mut h);
    assert!(h.state().last.pressed);
    h.event(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() });
    run(&mut h);
    assert_eq!(h.state().presses, [PointerType::Mouse]);
}

#[test]
fn pointer_over_and_click_on_the_checkbox_label() {
    // Regression: the checkbox's label text stole hover; it must count as part of the control.
    let mut h = harness();
    let label = text_rect(&h, "Subscribe to updates");
    h.hover_at(label.center());
    run(&mut h);
    assert!(h.state().last_checkbox.hovered);
    h.event(egui::Event::PointerButton { pos: label.center(), button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() });
    h.event(egui::Event::PointerButton { pos: label.center(), button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() });
    run(&mut h);
    assert!(h.state().checked, "clicking the label toggles the checkbox");
}

#[test]
fn hover_ends_when_the_pointer_leaves() {
    let mut h = harness();
    h.hover_at(text_rect(&h, "Save").center());
    run(&mut h);
    h.hover_at(egui::pos2(500.0, 500.0));
    run(&mut h);
    assert!(!h.state().last.hovered);
}

fn focused_role(h: &Harness<'_, S>) -> Option<Role> {
    let id = h.ctx.memory(|m| m.focused())?.accesskit_id();
    h.query_by(|n| n.locate().0 == id).map(|n| n.accesskit_node().role())
}

#[test]
fn tab_and_shift_tab_move_between_controls() {
    let mut h = harness();
    h.key_press(Key::Tab);
    run(&mut h);
    assert_eq!(focused_role(&h), Some(Role::Button));
    h.key_press(Key::Tab);
    run(&mut h);
    assert_eq!(focused_role(&h), Some(Role::CheckBox));
    h.key_press_modifiers(egui::Modifiers::SHIFT, Key::Tab);
    run(&mut h);
    assert_eq!(focused_role(&h), Some(Role::Button));
}

#[test]
fn arrow_keys_do_not_move_focus_off_a_standalone_control() {
    // APG: one Tab stop per control; arrows do nothing on a lone button or checkbox.
    // (egui would otherwise jump to the nearest widget in that direction.)
    let mut h = harness();
    h.get_by_role(Role::Button).focus();
    run(&mut h);
    for key in [Key::ArrowDown, Key::ArrowRight, Key::ArrowUp, Key::ArrowLeft] {
        h.key_press(key);
        run(&mut h);
        assert_eq!(focused_role(&h), Some(Role::Button), "{key:?} moved focus");
    }
    assert!(h.state().presses.is_empty());
}

#[test]
fn escape_keeps_focus_on_a_button() {
    let mut h = harness();
    h.get_by_role(Role::Button).focus();
    run(&mut h);
    h.key_press(Key::Escape);
    run(&mut h);
    assert_eq!(focused_role(&h), Some(Role::Button));
}
