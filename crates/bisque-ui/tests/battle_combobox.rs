//! Battle tests for the Combobox through egui: APG combobox, WCAG 2.2 (2.1.1, 2.1.2, 2.4.3,
//! 2.5.2, 4.1.2, 4.1.3), React Aria ComboBox behavior, and egui hazards (id clashes, keys the app
//! must still see, scroll areas inside popups, resize, IME). See `spec/test-matrix.md`.

use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Button, Combobox, Item};
use egui::accesskit::{Action, ActionData, ActionRequest, Role};
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    items: Vec<Item<usize>>,
    selected: Option<usize>,
    second: Option<usize>,
    two: bool,
    disabled: bool,
    app_keys: Vec<Key>,
    changes: usize,
}

fn fruit(n: usize) -> Vec<Item<usize>> {
    const NAMES: [&str; 8] = ["Apple", "Banana", "Cherry", "Date", "Elderberry", "Fig", "Grape", "Kiwi"];
    (0..n)
        .map(|i| {
            let base = NAMES[i % NAMES.len()];
            let label = if i < NAMES.len() { base.to_string() } else { format!("{base} {i}") };
            Item::new(i, label)
        })
        .collect()
}

fn harness(n: usize, setup: impl FnOnce(&mut S)) -> Harness<'static, S> {
    let mut state = S { items: fruit(n), ..S::default() };
    setup(&mut state);
    let mut h = Harness::new_ui_state(
        |ui, s: &mut S| {
            Button::new("Before").show(ui, |ui, _| ui.label("Before"));
            let out = Combobox::new("Fruit", &s.items, &mut s.selected).disabled(s.disabled).show(ui, &mut Wireframe);
            if out.changed.is_some() {
                s.changes += 1;
            }
            if s.two {
                Combobox::new("Fruit", &s.items, &mut s.second).show(ui, &mut Wireframe);
            }
            Button::new("After").show(ui, |ui, _| ui.label("After"));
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
    h.set_size(egui::vec2(400.0, 400.0));
    run(&mut h);
    h
}

fn run(h: &mut Harness<'_, S>) {
    h.run();
    bisque_test::assert_accessible(&h.root().accesskit_node());
}

fn inputs<'a>(h: &'a Harness<'_, S>) -> Vec<egui_kittest::Node<'a>> {
    h.get_all_by_role(Role::EditableComboBox).collect()
}

fn text(h: &Harness<'_, S>, i: usize) -> String {
    inputs(h)[i].value().unwrap_or_default()
}

fn expanded(h: &Harness<'_, S>, i: usize) -> bool {
    inputs(h)[i].accesskit_node().data().is_expanded() == Some(true)
}

fn active(h: &Harness<'_, S>) -> Option<String> {
    inputs(h)[0].accesskit_node().active_descendant().and_then(|n| n.label())
}

fn focused_label(h: &Harness<'_, S>) -> Option<String> {
    let id = h.ctx.memory(|m| m.focused())?.accesskit_id();
    h.query_by(|n| n.locate().0 == id).and_then(|n| n.accesskit_node().label())
}

fn focus(h: &mut Harness<'_, S>, i: usize) {
    inputs(h)[i].focus();
    run(h);
}

fn key(h: &mut Harness<'_, S>, k: Key) {
    h.key_press(k);
    run(h);
}

fn type_text(h: &mut Harness<'_, S>, t: &str) {
    h.event(Event::Text(t.to_string()));
    run(h);
}

fn click(h: &mut Harness<'_, S>, pos: Pos2) {
    h.event(Event::PointerMoved(pos));
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    run(h);
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    run(h);
}

fn listbox(h: &Harness<'_, S>) -> egui::Rect {
    h.get_by_role(Role::ListBox).rect()
}

fn at_action(h: &mut Harness<'_, S>, role: Role, action: Action, data: Option<ActionData>) {
    let node = h.get_by_role(role).accesskit_node().locate();
    h.event(Event::AccessKitActionRequest(ActionRequest { action, target_node: node.0, target_tree: node.1, data }));
    run(h);
}

// --- identity -----------------------------------------------------------------------------------

#[test]
fn two_comboboxes_with_the_same_label_are_independent() {
    let mut h = harness(8, |s| s.two = true);
    assert_eq!(inputs(&h).len(), 2);
    focus(&mut h, 1);
    type_text(&mut h, "Fi");
    assert_eq!((text(&h, 0), text(&h, 1)), (String::new(), "Fi".to_string()));
    assert!(!expanded(&h, 0) && expanded(&h, 1));
    key(&mut h, Key::ArrowDown);
    key(&mut h, Key::Enter);
    assert_eq!((h.state().selected, h.state().second), (None, Some(5)));
}

// --- keys the app must still see (APG: Enter submits, Escape closes dialogs) -------------------------

#[test]
fn escape_reaches_the_app_only_when_the_combobox_does_not_use_it() {
    let mut h = harness(8, |_| {});
    focus(&mut h, 0);
    h.state_mut().app_keys.clear();
    key(&mut h, Key::Escape);
    assert_eq!(h.state().app_keys, [Key::Escape], "nothing to undo: pass through");
    key(&mut h, Key::ArrowDown);
    h.state_mut().app_keys.clear();
    assert!(expanded(&h, 0), "open before Escape");
    key(&mut h, Key::Escape);
    assert!(h.state().app_keys.is_empty(), "closing the list uses it: app saw {:?}, focused {:?}", h.state().app_keys, focused_label(&h));
    assert!(!expanded(&h, 0));
}

#[test]
fn enter_reaches_the_app_only_on_a_closed_list() {
    let mut h = harness(8, |_| {});
    focus(&mut h, 0);
    h.state_mut().app_keys.clear();
    key(&mut h, Key::Enter);
    assert_eq!(h.state().app_keys, [Key::Enter]);
    key(&mut h, Key::ArrowDown);
    h.state_mut().app_keys.clear();
    key(&mut h, Key::Enter);
    assert!(h.state().app_keys.is_empty());
    assert_eq!(h.state().selected, Some(0));
}

// --- focus order (WCAG 2.1.2 No Keyboard Trap, 2.4.3 Focus Order) ------------------------------------

#[test]
fn tab_and_shift_tab_choose_and_move_on() {
    let mut h = harness(8, |_| {});
    focus(&mut h, 0);
    type_text(&mut h, "Ch");
    key(&mut h, Key::ArrowDown);
    key(&mut h, Key::Tab);
    assert_eq!(h.state().selected, Some(2));
    assert_eq!(focused_label(&h).as_deref(), Some("After"));

    focus(&mut h, 0);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A); // replace "Cherry"
    run(&mut h);
    type_text(&mut h, "Gr");
    key(&mut h, Key::ArrowDown);
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    run(&mut h);
    assert_eq!(h.state().selected, Some(6));
    assert_eq!(focused_label(&h).as_deref(), Some("Before"));
    assert!(!expanded(&h, 0));
}

// --- it's still a text field -------------------------------------------------------------------------

#[test]
fn select_all_then_typing_replaces_the_text() {
    let mut h = harness(8, |_| {});
    focus(&mut h, 0);
    type_text(&mut h, "Ban");
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    run(&mut h);
    type_text(&mut h, "K");
    assert_eq!(text(&h, 0), "K");
}

#[test]
fn home_moves_the_caret_not_the_highlight() {
    let mut h = harness(8, |_| {});
    focus(&mut h, 0);
    type_text(&mut h, "anana");
    key(&mut h, Key::Home);
    type_text(&mut h, "B");
    assert_eq!(text(&h, 0), "Banana");
}

#[test]
fn many_characters_in_one_frame_filter_correctly() {
    let mut h = harness(8, |_| {});
    focus(&mut h, 0);
    // Not queued with `event`: the harness gives each queued event a frame of its own.
    h.input_mut().events.extend(["E", "l", "d"].map(|c| Event::Text(c.into())));
    h.step();
    run(&mut h);
    assert_eq!(text(&h, 0), "Eld");
    let options: Vec<String> = h.get_all_by_role(Role::ListBoxOption).map(|n| n.accesskit_node().label().unwrap_or_default()).collect();
    assert_eq!(options, ["Elderberry"]);
}

// --- pointer ------------------------------------------------------------------------------------------

#[test]
fn clicking_outside_closes_and_restores_the_text() {
    let mut h = harness(8, |s| s.selected = Some(1));
    focus(&mut h, 0);
    type_text(&mut h, "zz");
    click(&mut h, Pos2::new(390.0, 390.0));
    assert!(!expanded(&h, 0));
    assert_eq!(text(&h, 0), "Banana");
    assert_eq!(h.state().selected, Some(1));
}

#[test]
fn scrolling_the_list_with_wheel_or_scrollbar_keeps_it_open() {
    let mut h = harness(60, |_| {});
    focus(&mut h, 0);
    key(&mut h, Key::ArrowDown);
    let list = listbox(&h);
    h.event(Event::PointerMoved(list.center()));
    h.event(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, -3.0),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    run(&mut h);
    assert!(expanded(&h, 0), "wheel");
    click(&mut h, Pos2::new(list.max.x - 3.0, list.center().y));
    assert!(expanded(&h, 0), "scrollbar click");
    assert_eq!(h.state().selected, None, "a scrollbar click isn't a choice");
}

#[test]
fn wcag_2_5_2_option_press_released_outside_chooses_nothing() {
    let mut h = harness(8, |_| {});
    focus(&mut h, 0);
    key(&mut h, Key::ArrowDown);
    let cherry = h.get_by_role_and_label(Role::ListBoxOption, "Cherry").rect();
    h.event(Event::PointerMoved(cherry.center()));
    h.event(Event::PointerButton { pos: cherry.center(), button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    run(&mut h);
    let away = Pos2::new(390.0, 390.0);
    h.event(Event::PointerMoved(away));
    h.event(Event::PointerButton { pos: away, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    run(&mut h);
    assert_eq!(h.state().selected, None);
}

#[test]
fn keyboard_highlight_is_scrolled_into_view() {
    let mut h = harness(60, |_| {});
    focus(&mut h, 0);
    key(&mut h, Key::ArrowDown);
    for _ in 0..4 {
        key(&mut h, Key::PageDown);
    }
    let name = active(&h).expect("highlight");
    let option = h.get_by_role_and_label(Role::ListBoxOption, &name).rect();
    let list = listbox(&h);
    assert!(option.min.y >= list.min.y - 0.5 && option.max.y <= list.max.y + 0.5, "{name}: {option:?} in {list:?}");
}

#[test]
fn the_list_stays_in_the_window_when_it_shrinks() {
    let mut h = harness(60, |_| {});
    focus(&mut h, 0);
    key(&mut h, Key::ArrowDown);
    h.set_size(egui::vec2(300.0, 160.0));
    run(&mut h);
    let list = listbox(&h);
    assert!(list.min.y >= -0.5 && list.max.y <= 160.5 && list.max.x <= 300.5, "{list:?}");
}

// --- disabled (WCAG 4.1.2) -----------------------------------------------------------------------------

#[test]
fn disabled_combobox_is_skipped_and_ignores_assistive_actions() {
    let mut h = harness(8, |s| s.disabled = true);
    assert!(inputs(&h)[0].accesskit_node().is_disabled());
    h.get_by_role_and_label(Role::Button, "Before").focus();
    run(&mut h);
    key(&mut h, Key::Tab);
    assert_eq!(focused_label(&h).as_deref(), Some("After"));
    at_action(&mut h, Role::EditableComboBox, Action::Expand, None);
    assert!(!expanded(&h, 0));
}

// --- assistive technology (WCAG 4.1.2) -----------------------------------------------------------------

#[test]
fn voice_control_set_value_types_into_the_input() {
    // Windows Voice Access / Dragon set the value through UIA ValuePattern → AccessKit SetValue.
    let mut h = harness(8, |_| {});
    focus(&mut h, 0);
    at_action(&mut h, Role::EditableComboBox, Action::SetValue, Some(ActionData::Value("Ch".into())));
    assert_eq!(text(&h, 0), "Ch");
    assert!(expanded(&h, 0), "behaves like typing: opens");
    let options: Vec<String> = h.get_all_by_role(Role::ListBoxOption).map(|n| n.accesskit_node().label().unwrap_or_default()).collect();
    assert_eq!(options, ["Cherry"]);
}

#[test]
fn the_listbox_is_named_after_the_combobox() {
    // APG: the listbox popup needs an accessible name.
    let mut h = harness(8, |_| {});
    focus(&mut h, 0);
    key(&mut h, Key::ArrowDown);
    assert!(h.get_by_role(Role::ListBox).accesskit_node().label().is_some_and(|l| !l.is_empty()));
}

// --- IME (CJK input) ---------------------------------------------------------------------------------

#[test]
fn enter_that_confirms_an_ime_composition_does_not_choose_an_option() {
    let mut h = harness(8, |_| {});
    focus(&mut h, 0);
    key(&mut h, Key::ArrowDown);
    assert_eq!(active(&h).as_deref(), Some("Apple"));
    h.event(Event::Ime(egui::ImeEvent::Preedit { text: "ba".into(), active_range_chars: None }));
    run(&mut h);
    key(&mut h, Key::Enter);
    assert_eq!(h.state().selected, None, "the Enter belonged to the input method");
    h.event(Event::Ime(egui::ImeEvent::Commit("ba".into())));
    run(&mut h);
    key(&mut h, Key::ArrowDown);
    key(&mut h, Key::Escape);
    h.state_mut().app_keys.clear();
    key(&mut h, Key::Enter);
    assert_eq!(h.state().app_keys, [Key::Enter], "after the composition, keys work normally again");
}
