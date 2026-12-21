//! Battle tests for Button and Checkbox through egui. Each test names the requirement it checks
//! (see `spec/test-matrix.md`): WCAG 2.2 success criteria, the APG button/checkbox patterns,
//! React Aria `usePress` / `useFocusVisible` behavior, and egui-specific hazards (multi-pass
//! frames, focus loss, id clashes, layers, DPI).

use bisque_ui::core::PointerType;
use bisque_ui::{Button, ButtonState, Checkbox, CheckboxState};
use egui::accesskit::{Action, ActionRequest, Role, Toggled};
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default, Clone, Copy, PartialEq)]
enum Scene {
    /// "Save", "Cancel" buttons and a "Subscribe" checkbox.
    #[default]
    Row,
    /// Three buttons all labelled "Save".
    SameLabels,
    /// A button with a foreground popup ("Over") on top of it.
    Covered,
}

#[derive(Default)]
struct S {
    scene: Scene,
    presses: Vec<(usize, PointerType)>,
    states: Vec<ButtonState>,
    checked: bool,
    mixed: bool,
    toggles: usize,
    cb: CheckboxState,
    first_disabled: bool,
    discard: bool,
    /// Keys still visible to the app after the widgets ran.
    app_keys: Vec<Key>,
}

fn button(ui: &mut egui::Ui, s: &mut S, i: usize, label: &str, disabled: bool) {
    let out = Button::new(label).disabled(disabled).show(ui, |ui, state| {
        egui::Frame::new().inner_margin(8).show(ui, |ui| ui.label(label));
        *state
    });
    if s.states.len() <= i {
        s.states.resize(i + 1, ButtonState::default());
    }
    s.states[i] = out.inner;
    if let Some(p) = out.pressed {
        s.presses.push((i, p));
    }
}

fn harness(scene: Scene, setup: impl FnOnce(&mut S)) -> Harness<'static, S> {
    let mut state = S { scene, ..S::default() };
    setup(&mut state);
    let mut h = Harness::new_ui_state(
        |ui, s: &mut S| {
            if s.discard {
                ui.ctx().request_discard("battle test: multi-pass");
            }
            match s.scene {
                Scene::Row => {
                    button(ui, s, 0, "Save", s.first_disabled);
                    button(ui, s, 1, "Cancel", false);
                    let mixed = s.mixed;
                    let out = Checkbox::new(&mut s.checked, "Subscribe").mixed(mixed).show(ui, |ui, state| {
                        ui.horizontal(|ui| {
                            ui.add_space(20.0);
                            ui.label("Subscribe");
                        });
                        *state
                    });
                    s.cb = out.inner;
                    if out.toggled.is_some() {
                        s.toggles += 1;
                        s.mixed = false;
                    }
                }
                Scene::SameLabels => {
                    for i in 0..3 {
                        button(ui, s, i, "Save", false);
                    }
                }
                Scene::Covered => {
                    button(ui, s, 0, "Under", false);
                    let at = ui.min_rect().min;
                    let mut over = None;
                    egui::Area::new(egui::Id::unique("battle-popup")).order(egui::Order::Foreground).fixed_pos(at).show(ui.ctx(), |ui| {
                        let out = Button::new("Over").show(ui, |ui, _| {
                            egui::Frame::new().inner_margin(8).show(ui, |ui| ui.label("Over"));
                        });
                        over = out.pressed;
                    });
                    if let Some(p) = over {
                        s.presses.push((1, p));
                    }
                }
            }
            let keys: Vec<Key> = ui.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        Event::Key { key, pressed: true, .. } => Some(*key),
                        _ => None,
                    })
                    .collect()
            });
            s.app_keys.extend(keys);
        },
        state,
    );
    h.set_size(egui::vec2(400.0, 300.0));
    run(&mut h);
    h
}

fn run(h: &mut Harness<'_, S>) {
    h.run();
    bisque_test::assert_accessible(&h.root().accesskit_node());
}

fn buttons(h: &Harness<'_, S>) -> Vec<egui::Rect> {
    h.get_all_by_role(Role::Button).map(|n| n.rect()).collect()
}

fn pointer(h: &Harness<'_, S>, pos: Pos2, button: PointerButton, pressed: bool) {
    h.event(Event::PointerMoved(pos));
    h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
}

fn click(h: &mut Harness<'_, S>, pos: Pos2) {
    pointer(h, pos, PointerButton::Primary, true);
    run(h);
    pointer(h, pos, PointerButton::Primary, false);
    run(h);
}

fn focused_label(h: &Harness<'_, S>) -> Option<String> {
    let id = h.ctx.memory(|m| m.focused())?.accesskit_id();
    h.query_by(|n| n.locate().0 == id).and_then(|n| n.accesskit_node().label())
}

fn focus_first(h: &mut Harness<'_, S>) {
    h.key_press(Key::Tab);
    run(h);
}

fn presses(h: &Harness<'_, S>) -> Vec<usize> {
    h.state().presses.iter().map(|p| p.0).collect()
}

// --- WCAG 2.5.2 Pointer Cancellation / React Aria usePress -------------------------------------

#[test]
fn wcag_2_5_2_releasing_outside_cancels() {
    let mut h = harness(Scene::Row, |_| {});
    let save = buttons(&h)[0];
    pointer(&h, save.center(), PointerButton::Primary, true);
    run(&mut h);
    assert!(h.state().states[0].pressed);
    let away = Pos2::new(390.0, 290.0);
    h.event(Event::PointerMoved(away));
    run(&mut h);
    assert!(!h.state().states[0].pressed, "pressed look ends when the pointer leaves");
    pointer(&h, away, PointerButton::Primary, false);
    run(&mut h);
    assert!(h.state().presses.is_empty());
}

#[test]
fn usepress_leaving_and_coming_back_still_activates() {
    let mut h = harness(Scene::Row, |_| {});
    let save = buttons(&h)[0];
    pointer(&h, save.center(), PointerButton::Primary, true);
    run(&mut h);
    h.event(Event::PointerMoved(Pos2::new(390.0, 290.0)));
    run(&mut h);
    h.event(Event::PointerMoved(save.center()));
    run(&mut h);
    assert!(h.state().states[0].pressed, "pressed again on re-entry");
    pointer(&h, save.center(), PointerButton::Primary, false);
    run(&mut h);
    assert_eq!(presses(&h), [0]);
}

#[test]
fn wcag_2_5_2_down_outside_then_release_inside_does_nothing() {
    let mut h = harness(Scene::Row, |_| {});
    let save = buttons(&h)[0];
    pointer(&h, Pos2::new(390.0, 290.0), PointerButton::Primary, true);
    run(&mut h);
    h.event(Event::PointerMoved(save.center()));
    run(&mut h);
    assert!(!h.state().states[0].pressed);
    pointer(&h, save.center(), PointerButton::Primary, false);
    run(&mut h);
    assert!(h.state().presses.is_empty());
}

#[test]
fn only_the_primary_button_activates() {
    let mut h = harness(Scene::Row, |_| {});
    let save = buttons(&h)[0];
    for b in [PointerButton::Secondary, PointerButton::Middle, PointerButton::Extra1] {
        pointer(&h, save.center(), b, true);
        run(&mut h);
        pointer(&h, save.center(), b, false);
        run(&mut h);
    }
    assert!(h.state().presses.is_empty());
}

#[test]
fn a_double_click_is_two_presses() {
    let mut h = harness(Scene::Row, |_| {});
    let save = buttons(&h)[0];
    click(&mut h, save.center());
    click(&mut h, save.center());
    assert_eq!(presses(&h), [0, 0]);
}

#[test]
fn pointer_leaving_the_window_cancels() {
    let mut h = harness(Scene::Row, |_| {});
    let save = buttons(&h)[0];
    pointer(&h, save.center(), PointerButton::Primary, true);
    run(&mut h);
    h.event(Event::PointerGone);
    run(&mut h);
    assert!(!h.state().states[0].pressed);
    pointer(&h, save.center(), PointerButton::Primary, false);
    run(&mut h);
    assert!(h.state().presses.is_empty());
}

// --- keyboard (APG button, React Aria usePress) -------------------------------------------------

#[test]
fn holding_space_activates_once_on_release() {
    let mut h = harness(Scene::Row, |_| {});
    focus_first(&mut h);
    h.key_down(Key::Space);
    run(&mut h);
    for _ in 0..5 {
        h.event(Event::Key { key: Key::Space, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE });
        run(&mut h);
    }
    assert!(h.state().presses.is_empty(), "nothing until release");
    assert!(h.state().states[0].pressed);
    h.key_up(Key::Space);
    run(&mut h);
    assert_eq!(h.state().presses, [(0, PointerType::Keyboard)]);
}

#[test]
fn a_modifier_pressed_during_a_key_press_does_not_leave_it_stuck() {
    let mut h = harness(Scene::Row, |_| {});
    focus_first(&mut h);
    h.key_down(Key::Space);
    run(&mut h);
    h.key_up_modifiers(Modifiers::SHIFT, Key::Space);
    run(&mut h);
    assert!(!h.state().states[0].pressed, "released even with Shift held");
    h.key_press(Key::Space);
    run(&mut h);
    assert!(!h.state().presses.is_empty(), "the next press works");
}

#[test]
fn command_shortcuts_do_not_activate() {
    let mut h = harness(Scene::Row, |_| {});
    focus_first(&mut h);
    for m in [Modifiers::CTRL, Modifiers::ALT, Modifiers::COMMAND] {
        h.key_press_modifiers(m, Key::Enter);
        run(&mut h);
        h.key_press_modifiers(m, Key::Space);
        run(&mut h);
    }
    assert!(h.state().presses.is_empty());
}

#[test]
fn moving_focus_mid_press_cancels_it_and_the_next_control_ignores_the_release() {
    let mut h = harness(Scene::Row, |_| {});
    focus_first(&mut h);
    h.key_down(Key::Space);
    run(&mut h);
    h.key_press(Key::Tab);
    run(&mut h);
    assert_eq!(focused_label(&h).as_deref(), Some("Cancel"));
    h.key_up(Key::Space);
    run(&mut h);
    assert!(h.state().presses.is_empty(), "neither Save (blurred) nor Cancel (never pressed)");
    assert!(!h.state().states[0].pressed);
}

#[test]
fn losing_window_focus_mid_key_press_cancels_it() {
    // The release happens in another window and never reaches us.
    let mut h = harness(Scene::Row, |_| {});
    focus_first(&mut h);
    h.key_down(Key::Space);
    run(&mut h);
    h.event(Event::WindowFocused(false));
    run(&mut h);
    assert!(!h.state().states[0].pressed, "not stuck pressed");
    h.event(Event::WindowFocused(true));
    run(&mut h);
    h.key_press(Key::Space);
    run(&mut h);
    assert_eq!(presses(&h), [0], "exactly one activation, from the new press");
}

#[test]
fn losing_window_focus_mid_pointer_press_cancels_it() {
    let mut h = harness(Scene::Row, |_| {});
    let save = buttons(&h)[0];
    pointer(&h, save.center(), PointerButton::Primary, true);
    run(&mut h);
    h.event(Event::WindowFocused(false));
    run(&mut h);
    assert!(!h.state().states[0].pressed);
    pointer(&h, save.center(), PointerButton::Primary, false);
    run(&mut h);
    assert!(h.state().presses.is_empty());
}

#[test]
fn keys_a_button_does_not_use_still_reach_the_app() {
    // Escape and arrows are held back from egui's focus handling, not from the app.
    let mut h = harness(Scene::Row, |_| {});
    focus_first(&mut h);
    h.state_mut().app_keys.clear();
    for k in [Key::Escape, Key::ArrowDown, Key::A] {
        h.key_press(k);
        run(&mut h);
    }
    assert_eq!(h.state().app_keys, [Key::Escape, Key::ArrowDown, Key::A]);
    assert_eq!(focused_label(&h).as_deref(), Some("Save"));
}

// --- disabled (APG, WCAG 4.1.2) ---------------------------------------------------------------------

#[test]
fn disabled_button_ignores_every_input_and_reports_disabled() {
    let mut h = harness(Scene::Row, |s| s.first_disabled = true);
    let save = buttons(&h)[0];
    click(&mut h, save.center());
    let node = h.get_by_role_and_label(Role::Button, "Save").accesskit_node().locate();
    h.event(Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_node: node.0, target_tree: node.1, data: None }));
    run(&mut h);
    assert!(h.state().presses.is_empty());
    assert!(h.get_by_role_and_label(Role::Button, "Save").accesskit_node().is_disabled());
    focus_first(&mut h);
    assert_eq!(focused_label(&h).as_deref(), Some("Cancel"), "Tab skips the disabled button");
}

// --- egui hazards ----------------------------------------------------------------------------------

#[test]
fn multi_pass_frames_do_not_double_activate() {
    // Every frame asks egui for a second pass (as a Grid's sizing pass does). The harness waits for
    // single-pass frames, so step frame by frame instead of `run`.
    let mut h = harness(Scene::Row, |_| {});
    h.state_mut().discard = true;
    let save = buttons(&h)[0];
    pointer(&h, save.center(), PointerButton::Primary, true);
    h.run_steps(2);
    pointer(&h, save.center(), PointerButton::Primary, false);
    h.run_steps(2);
    assert_eq!(presses(&h), [0], "one click, one activation");
    h.key_press(Key::Space);
    h.run_steps(2);
    assert_eq!(presses(&h), [0, 0], "one key press, one activation: {:?}", h.state().presses);
}

#[test]
fn buttons_with_the_same_label_are_independent() {
    let mut h = harness(Scene::SameLabels, |_| {});
    let rects = buttons(&h);
    assert_eq!(rects.len(), 3);
    click(&mut h, rects[1].center());
    assert_eq!(presses(&h), [1]);
    assert!(!h.state().states[0].pressed && !h.state().states[2].pressed);
    // The click focused the second Save (usePress focuses on press); Space presses it, Tab moves
    // to the third: each has its own focus identity and Tab stop.
    h.key_press(Key::Space);
    run(&mut h);
    h.key_press(Key::Tab);
    run(&mut h);
    h.key_press(Key::Space);
    run(&mut h);
    assert_eq!(presses(&h), [1, 1, 2]);
}

#[test]
fn a_popup_on_top_takes_the_press() {
    let mut h = harness(Scene::Covered, |_| {});
    let over = h.get_by_role_and_label(Role::Button, "Over").rect();
    click(&mut h, over.center());
    assert_eq!(presses(&h), [1], "only the popup's button");
    h.hover_at(over.center());
    run(&mut h);
    assert!(!h.state().states[0].hovered, "the covered button isn't hovered either");
}

#[test]
fn hit_testing_holds_at_2x_scale() {
    let mut h = harness(Scene::Row, |_| {});
    h.set_pixels_per_point(2.0);
    run(&mut h);
    let label = h.get_by(|n| n.role() == Role::Label && n.value().as_deref() == Some("Cancel")).rect();
    click(&mut h, label.center());
    assert_eq!(presses(&h), [1]);
}

// --- focus visible (WCAG 2.4.7, React Aria useFocusVisible) ------------------------------------------

#[test]
fn wcag_2_4_7_focus_ring_follows_the_input_modality() {
    let mut h = harness(Scene::Row, |_| {});
    focus_first(&mut h);
    assert!(h.state().states[0].focus_visible, "keyboard focus shows the ring");

    let cancel = buttons(&h)[1];
    click(&mut h, cancel.center());
    assert!(h.state().states[1].focused, "a click focuses the button (React Aria usePress)");
    assert!(!h.state().states[1].focus_visible, "pointer focus hides the ring");

    h.key_press_modifiers(Modifiers::CTRL, Key::C);
    run(&mut h);
    assert!(!h.state().states[1].focus_visible, "shortcuts don't switch to keyboard (egui has no modifier-only key events)");

    h.key_press(Key::Tab);
    run(&mut h);
    assert!(h.state().cb.focus_visible, "Tab does");

    let node = h.get_by_role_and_label(Role::Button, "Save").accesskit_node().locate();
    let cancel = buttons(&h)[1];
    click(&mut h, cancel.center());
    h.event(Event::AccessKitActionRequest(ActionRequest { action: Action::Focus, target_node: node.0, target_tree: node.1, data: None }));
    run(&mut h);
    assert!(h.state().states[0].focused && h.state().states[0].focus_visible, "screen-reader focus shows it");
}

// --- names (WCAG 2.5.3 Label in Name, 4.1.2) --------------------------------------------------------

#[test]
fn wcag_2_5_3_accessible_names_match_the_visible_labels() {
    let h = harness(Scene::Row, |_| {});
    for label in ["Save", "Cancel"] {
        h.get_by_role_and_label(Role::Button, label);
    }
    h.get_by_role_and_label(Role::CheckBox, "Subscribe");
}

// --- checkbox (APG checkbox) -----------------------------------------------------------------------

fn focus_checkbox(h: &mut Harness<'_, S>) {
    for _ in 0..3 {
        h.key_press(Key::Tab);
        run(h);
    }
    assert_eq!(focused_label(h).as_deref(), Some("Subscribe"));
}

#[test]
fn checkbox_space_toggles_once_and_enter_goes_to_the_app() {
    let mut h = harness(Scene::Row, |_| {});
    focus_checkbox(&mut h);
    h.key_down(Key::Space);
    run(&mut h);
    h.event(Event::Key { key: Key::Space, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE });
    run(&mut h);
    h.key_up(Key::Space);
    run(&mut h);
    assert_eq!(h.state().toggles, 1);
    h.state_mut().app_keys.clear();
    h.key_press(Key::Enter);
    run(&mut h);
    assert_eq!(h.state().toggles, 1, "Enter doesn't toggle");
    assert_eq!(h.state().app_keys, [Key::Enter], "Enter is left for form submission");
}

#[test]
fn checkbox_assistive_click_toggles_once_per_action_and_reports_state() {
    let mut h = harness(Scene::Row, |s| s.mixed = true);
    let toggled = |h: &Harness<'_, S>| h.get_by_role(Role::CheckBox).accesskit_node().toggled();
    assert_eq!(toggled(&h), Some(Toggled::Mixed));
    let node = h.get_by_role(Role::CheckBox).accesskit_node().locate();
    h.event(Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_node: node.0, target_tree: node.1, data: None }));
    run(&mut h);
    assert_eq!((h.state().toggles, toggled(&h)), (1, Some(Toggled::True)));
    h.event(Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_node: node.0, target_tree: node.1, data: None }));
    run(&mut h);
    assert_eq!((h.state().toggles, toggled(&h)), (2, Some(Toggled::False)));
}

#[test]
fn checkbox_label_click_is_cancellable_too() {
    let mut h = harness(Scene::Row, |_| {});
    let label = h.get_by(|n| n.role() == Role::Label && n.value().as_deref() == Some("Subscribe")).rect();
    pointer(&h, label.center(), PointerButton::Primary, true);
    run(&mut h);
    let away = Pos2::new(390.0, 290.0);
    h.event(Event::PointerMoved(away));
    run(&mut h);
    pointer(&h, away, PointerButton::Primary, false);
    run(&mut h);
    assert_eq!(h.state().toggles, 0);
}
