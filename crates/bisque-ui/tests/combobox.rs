//! Combobox through egui, checked the way a screen reader sees it: by role and name in the
//! AccessKit tree. Every step also runs the accessibility lint.
//! Cases follow the APG combobox pattern and React Aria's ComboBox tests (see PORTED.md).

use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Combobox, Item};
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct State {
    selected: Option<&'static str>,
    changes: usize,
    allow_custom: bool,
    /// Space above the combobox (to push it towards the bottom of the window).
    space_above: f32,
}

fn fruits() -> Vec<Item<&'static str>> {
    vec![
        Item::new("apple", "Apple"),
        Item::new("banana", "Banana"),
        Item::new("blueberry", "Blueberry").disabled(true),
        Item::new("cherry", "Cherry"),
        Item::new("grape", "Grape"),
        Item::new("kiwi", "Kiwi"),
    ]
}

fn harness(state: State) -> Harness<'static, State> {
    let items = fruits();
    let mut h = Harness::new_ui_state(
        move |ui, s: &mut State| {
            ui.add_space(s.space_above);
            ui.label("Pick a fruit");
            let out = Combobox::new("Fruit", &items, &mut s.selected).allow_custom_value(s.allow_custom).show(ui, &mut Wireframe);
            if out.changed.is_some() {
                s.changes += 1;
            }
            ui.add_space(200.0);
        },
        state,
    );
    h.set_size(egui::vec2(400.0, 400.0));
    step(&mut h);
    h
}

/// Run until idle, then lint the whole tree.
fn step(h: &mut Harness<'_, State>) {
    h.run();
    bisque_test::assert_accessible(&h.root().accesskit_node());
}

fn expanded(h: &Harness<'_, State>) -> Option<bool> {
    h.get_by_role(Role::EditableComboBox).accesskit_node().data().is_expanded()
}

fn active(h: &Harness<'_, State>) -> Option<String> {
    h.get_by_role(Role::EditableComboBox).accesskit_node().active_descendant().and_then(|n| n.label())
}

fn text(h: &Harness<'_, State>) -> String {
    h.get_by_role(Role::EditableComboBox).value().unwrap_or_default()
}

/// egui's real keyboard focus is on the input. (AccessKit's `is_focused` is not the right check:
/// AccessKit moves the reported focus to the active descendant, which is exactly what a screen
/// reader should hear while arrowing through options.)
fn input_focused(h: &Harness<'_, State>) -> bool {
    let input = h.get_by_role(Role::EditableComboBox).accesskit_node().locate().0;
    h.ctx.memory(|m| m.focused()).map(|id| id.accesskit_id()) == Some(input)
}

fn options(h: &Harness<'_, State>) -> Vec<String> {
    h.get_all_by_role(Role::ListBoxOption).map(|n| n.accesskit_node().label().unwrap_or_default()).collect()
}

fn type_text(h: &mut Harness<'_, State>, s: &str) {
    h.get_by_role(Role::EditableComboBox).type_text(s);
    step(h);
}

fn press(h: &mut Harness<'_, State>, key: Key) {
    h.key_press(key);
    step(h);
}

fn focus(h: &mut Harness<'_, State>) {
    h.get_by_role(Role::EditableComboBox).focus();
    step(h);
}

#[test]
fn exposes_a_named_collapsed_editable_combobox() {
    let h = harness(State::default());
    let cb = h.get_by_role_and_label(Role::EditableComboBox, "Fruit");
    let data = cb.accesskit_node().data().clone();
    assert_eq!(data.is_expanded(), Some(false));
    assert_eq!(data.has_popup(), Some(egui::accesskit::HasPopup::Listbox));
    assert!(h.query_by_role(Role::ListBox).is_none(), "no listbox while collapsed");
}

#[test]
fn typing_opens_a_filtered_listbox() {
    let mut h = harness(State::default());
    focus(&mut h);
    type_text(&mut h, "b");
    assert_eq!(expanded(&h), Some(true));
    assert_eq!(options(&h), ["Banana", "Blueberry"]);
    let listbox = h.get_by_role(Role::ListBox);
    let controls: Vec<_> = h.get_by_role(Role::EditableComboBox).accesskit_node().controls().map(|n| n.id()).collect();
    assert_eq!(controls, [listbox.accesskit_node().id()], "the input controls the listbox");
    assert!(input_focused(&h));
}

#[test]
fn options_carry_position_selection_and_disabled_state() {
    let mut h = harness(State { selected: Some("cherry"), ..Default::default() });
    focus(&mut h);
    press(&mut h, Key::ArrowDown);
    let blueberry = h.get_by_role_and_label(Role::ListBoxOption, "Blueberry");
    assert!(blueberry.accesskit_node().is_disabled());
    assert_eq!(blueberry.accesskit_node().position_in_set(), Some(3));
    assert_eq!(blueberry.accesskit_node().size_of_set(), Some(6));
    let cherry = h.get_by_role_and_label(Role::ListBoxOption, "Cherry");
    assert_eq!(cherry.accesskit_node().data().is_selected(), Some(true));
}

#[test]
fn arrow_keys_move_virtual_focus_and_keep_real_focus_in_the_input() {
    let mut h = harness(State::default());
    focus(&mut h);
    press(&mut h, Key::ArrowDown);
    assert_eq!(active(&h).as_deref(), Some("Apple"));
    press(&mut h, Key::ArrowDown);
    press(&mut h, Key::ArrowDown); // skips disabled Blueberry
    assert_eq!(active(&h).as_deref(), Some("Cherry"));
    assert!(input_focused(&h), "egui's spatial arrow focus must not steal focus");
}

#[test]
fn enter_chooses_the_highlighted_option() {
    let mut h = harness(State::default());
    focus(&mut h);
    type_text(&mut h, "gr");
    press(&mut h, Key::ArrowDown);
    press(&mut h, Key::Enter);
    assert_eq!(h.state().selected, Some("grape"));
    assert_eq!(h.state().changes, 1);
    assert_eq!(expanded(&h), Some(false));
    assert_eq!(text(&h), "Grape");
    assert!(input_focused(&h));
}

#[test]
fn clicking_an_option_chooses_it_and_keeps_focus_in_the_input() {
    let mut h = harness(State::default());
    focus(&mut h);
    type_text(&mut h, "k");
    h.get_by_role_and_label(Role::ListBoxOption, "Kiwi").click();
    step(&mut h);
    assert_eq!(h.state().selected, Some("kiwi"));
    assert_eq!(expanded(&h), Some(false));
    assert_eq!(text(&h), "Kiwi");
    assert!(input_focused(&h));
}

#[test]
fn screen_reader_click_on_an_option_chooses_it() {
    let mut h = harness(State::default());
    focus(&mut h);
    press(&mut h, Key::ArrowDown);
    h.get_by_role_and_label(Role::ListBoxOption, "Banana").click_accesskit();
    step(&mut h);
    assert_eq!(h.state().selected, Some("banana"));
}

#[test]
fn disabled_option_cannot_be_chosen() {
    let mut h = harness(State::default());
    focus(&mut h);
    press(&mut h, Key::ArrowDown);
    h.get_by_role_and_label(Role::ListBoxOption, "Blueberry").click();
    step(&mut h);
    h.get_by_role_and_label(Role::ListBoxOption, "Blueberry").click_accesskit();
    step(&mut h);
    assert_eq!(h.state().selected, None);
    assert_eq!(expanded(&h), Some(true));
}

#[test]
fn escape_closes_and_restores_the_selected_text() {
    let mut h = harness(State { selected: Some("apple"), ..Default::default() });
    focus(&mut h);
    type_text(&mut h, "x");
    assert_eq!(expanded(&h), Some(true));
    press(&mut h, Key::Escape);
    assert_eq!(expanded(&h), Some(false));
    assert_eq!(text(&h), "Apple");
    assert!(input_focused(&h), "Escape that closes the list must not also drop focus");
}

#[test]
fn trigger_opens_the_full_list_and_focuses_the_input() {
    let mut h = harness(State::default());
    h.get_by_role_and_label(Role::Button, "Show suggestions").click();
    step(&mut h);
    assert_eq!(expanded(&h), Some(true));
    assert_eq!(options(&h).len(), 6);
    assert!(input_focused(&h));
    h.get_by_role_and_label(Role::Button, "Show suggestions").click();
    step(&mut h);
    assert_eq!(expanded(&h), Some(false));
}

#[test]
fn screen_reader_expand_and_collapse() {
    let mut h = harness(State::default());
    let target = h.get_by_role(Role::EditableComboBox).accesskit_node().locate();
    h.event(egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Expand,
        target_node: target.0,
        target_tree: target.1,
        data: None,
    }));
    step(&mut h);
    assert_eq!(expanded(&h), Some(true));
}

#[test]
fn tab_chooses_the_highlighted_option() {
    // React Aria: Tab commits the focused option; focus still moves on.
    let mut h = harness(State::default());
    focus(&mut h);
    type_text(&mut h, "ch");
    press(&mut h, Key::ArrowDown);
    press(&mut h, Key::Tab);
    assert_eq!(h.state().selected, Some("cherry"));
    assert_eq!(expanded(&h), Some(false));
    assert_eq!(text(&h), "Cherry");
}

#[test]
fn left_and_right_return_to_editing_text() {
    let mut h = harness(State::default());
    focus(&mut h);
    press(&mut h, Key::ArrowDown);
    assert_eq!(active(&h).as_deref(), Some("Apple"));
    press(&mut h, Key::ArrowLeft);
    assert_eq!(active(&h), None, "no active option while editing text");
    assert_eq!(expanded(&h), Some(true));
    assert!(input_focused(&h));
}

#[test]
fn escape_on_a_closed_list_restores_the_text_and_keeps_the_selection() {
    let mut h = harness(State { selected: Some("grape"), ..Default::default() });
    focus(&mut h);
    type_text(&mut h, "Gr");
    h.key_press_modifiers(egui::Modifiers::ALT, Key::ArrowUp); // close, keep "Gr"
    step(&mut h);
    assert_eq!(expanded(&h), Some(false));
    press(&mut h, Key::Escape);
    assert_eq!(text(&h), "Grape");
    assert_eq!(h.state().selected, Some("grape"));
    assert!(input_focused(&h));
}

#[test]
fn tabbing_away_closes_and_restores_text() {
    let mut h = harness(State { selected: Some("kiwi"), ..Default::default() });
    focus(&mut h);
    type_text(&mut h, "zz");
    press(&mut h, Key::Tab);
    assert_eq!(expanded(&h), Some(false));
    assert_eq!(text(&h), "Kiwi");
}

#[test]
fn custom_values_survive_blur_when_allowed() {
    let mut h = harness(State { allow_custom: true, ..Default::default() });
    focus(&mut h);
    type_text(&mut h, "Dragonfruit");
    press(&mut h, Key::Tab);
    assert_eq!(text(&h), "Dragonfruit");
    assert_eq!(h.state().selected, None);
}

#[test]
fn option_count_is_announced_politely() {
    let mut h = harness(State::default());
    focus(&mut h);
    type_text(&mut h, "b");
    let status = h.get_by_role(Role::Status);
    assert_eq!(status.accesskit_node().label().as_deref(), Some("2 options available."));
    assert!(status.accesskit_node().data().live().is_some());
}

#[test]
fn tree_snapshot_while_open() {
    let mut h = harness(State { selected: Some("cherry"), ..Default::default() });
    focus(&mut h);
    press(&mut h, Key::ArrowDown);
    let tree = bisque_test::tree(&h.root().accesskit_node());
    for line in [
        r#"EditableComboBox "Fruit" value="Cherry" [expanded] active="Cherry""#,
        r#"ListBox "Fruit""#,
        r#"ListBoxOption "Blueberry" [disabled] (3 of 6)"#,
        // AccessKit reports the active descendant as the focus: what a screen reader announces.
        r#"ListBoxOption "Cherry" [focused] [selected] (4 of 6)"#,
        r#"Status "6 options available." [live]"#,
    ] {
        assert!(tree.contains(line), "missing line\n  {line}\nin tree:\n{tree}");
    }
    bisque_test::assert_snapshot!("tree_combobox_open", tree);
}

// --- positioning (Floating UI port, Base UI defaults) ----------------------------------------

#[test]
fn list_opens_below_when_there_is_room() {
    let mut h = harness(State::default());
    focus(&mut h);
    press(&mut h, Key::ArrowDown);
    let input = h.get_by_role(Role::EditableComboBox).rect();
    let list = h.get_by_role(Role::ListBox).rect();
    assert!(list.min.y >= input.max.y, "{list:?} below {input:?}");
    // The list lines up with the whole combobox frame; the input's text area sits inside it.
    assert!(list.min.x <= input.min.x && list.max.x >= input.max.x, "{list:?} spans {input:?}");
}

#[test]
fn list_flips_above_near_the_bottom_and_stays_in_the_window() {
    let mut h = harness(State { space_above: 330.0, ..Default::default() });
    focus(&mut h);
    press(&mut h, Key::ArrowDown);
    let input = h.get_by_role(Role::EditableComboBox).rect();
    let list = h.get_by_role(Role::ListBox).rect();
    assert!(list.max.y <= input.min.y, "{list:?} above {input:?}");
    assert!(list.min.y >= 0.0 && list.max.y <= 400.0, "{list:?} inside the 400 pt window");
}

/// egui spreads a wheel turn over some frames: what is left of one must not scroll away the
/// option an arrow key just brought into view (found with ListBox, 0027).
#[test]
fn an_arrow_key_right_after_the_wheel_keeps_the_option_in_view() {
    let items: Vec<Item<usize>> = (0..1000).map(|i| Item::new(i, format!("Row {i}"))).collect();
    let mut h = Harness::builder().with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, v: &mut Option<usize>| {
            Combobox::new("Row", &items, v).show(ui, &mut Wireframe);
        },
        None,
    );
    bisque_ui::install(&h.ctx);
    h.key_press(Key::Tab);
    h.run_steps(2);
    h.key_press(Key::ArrowDown);
    h.run_steps(4);
    let list = h.get_by_role(Role::ListBox).rect();
    h.event(egui::Event::PointerMoved(list.center()));
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -3000.0),
        modifiers: egui::Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    h.run_steps(4);
    h.key_press(Key::ArrowDown);
    h.run_steps(60);
    let name = h.get_by_role(Role::EditableComboBox).accesskit_node().active_descendant().and_then(|n| n.label()).unwrap();
    let row = h.get_by_role_and_label(Role::ListBoxOption, &name).rect();
    assert!(list.expand(0.5).contains_rect(row), "{name}: {row:?} in {list:?}");
}
