//! Combobox with multiple selection and with sections (Phase 2, group 6, step 3): cases ported from
//! React Aria (`ComboBox.test.js`) and Base UI (`ComboboxRoot.test.tsx`), plus battle, stress and
//! random tests. The single, flat combobox is in `combobox.rs` and `battle_combobox.rs`.

use bisque_test::{assert_snapshot, set_position, User};
use bisque_ui::core::combobox::SelectReason;
use bisque_ui::core::{Collection, Selection, SelectionConfig};
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Combobox, Item};
use egui::accesskit::{Action, Role};
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    items: Collection<usize>,
    /// `None`: single selection, into `one`.
    many: Option<Selection<usize>>,
    one: Option<usize>,
    custom: bool,
    auto: bool,
    toggled: Vec<(usize, SelectReason)>,
}

/// Fruit: Apple, Banana, Blueberry (disabled). Roots: Beet, Carrot. Nuts: Walnut.
fn food() -> Collection<usize> {
    let item = |i: usize, l: &str| Item::new(i, l).disabled(l == "Blueberry");
    Collection::with_sections([
        ("Fruit".to_owned(), vec![item(0, "Apple"), item(1, "Banana"), item(2, "Blueberry")]),
        ("Roots".to_owned(), vec![item(3, "Beet"), item(4, "Carrot")]),
        ("Nuts".to_owned(), vec![item(5, "Walnut")]),
    ])
}

impl Default for S {
    fn default() -> Self {
        S { items: food(), many: Some(Selection::new()), one: None, custom: false, auto: false, toggled: vec![] }
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    bisque_ui::Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let combobox = match &mut s.many {
        Some(many) => Combobox::multiple("Food", &s.items, many),
        None => Combobox::new("Food", &s.items, &mut s.one),
    };
    let out = combobox.allow_custom_value(s.custom).auto_highlight(s.auto).show(ui, &mut Wireframe);
    assert!(out.changed.is_none() || s.many.is_none(), "a multiple combobox reports toggles");
    s.toggled.extend(out.toggled.map(|c| (c.value, c.reason)));
    ui.add_space(260.0);
    bisque_ui::Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(400.0, 420.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    User::new(h)
}

fn on_input(s: S) -> User<'static, S> {
    let mut u = user(s);
    u.tab_to("Food");
    u
}

fn chosen(keys: &[usize]) -> S {
    S { many: Some(Selection::from_keys(keys.iter().copied())), ..S::default() }
}

fn many(u: &User<'_, S>) -> Vec<usize> {
    let s = u.state();
    s.many.as_ref().unwrap().keys_in_order(&s.items, &SelectionConfig::MULTIPLE).copied().collect()
}

fn is_open(u: &User<'_, S>) -> bool {
    u.query_by_role(Role::ListBox).is_some()
}

fn text(u: &User<'_, S>) -> String {
    u.get_by_role(Role::EditableComboBox).value().unwrap_or_default()
}

fn active(u: &User<'_, S>) -> Option<String> {
    u.get_by_role(Role::EditableComboBox).accesskit_node().active_descendant()?.label()
}

fn description(u: &User<'_, S>) -> Option<String> {
    u.get_by_role(Role::EditableComboBox).accesskit_node().description()
}

/// Each group's name with its options, as the tree has them.
fn groups(u: &User<'_, S>) -> Vec<(String, Vec<String>)> {
    let groups = u.query_all_by_role(Role::Group).map(|g| g.accesskit_node());
    groups.map(|g| (g.label().unwrap_or_default(), g.children().filter(|c| c.role() == Role::ListBoxOption).filter_map(|c| c.label()).collect())).collect()
}

fn in_view(u: &User<'_, S>, name: &str) -> bool {
    u.get_by_role(Role::ListBox).rect().expand(0.5).contains_rect(u.rect(name))
}

#[test]
fn react_aria_multiple_selection_toggles_and_stays_open() {
    let mut u = on_input(S::default());
    u.key(Key::ArrowDown);
    assert!(u.get_by_role(Role::ListBox).accesskit_node().is_multiselectable());
    assert_eq!(description(&u), None);
    u.key(Key::Enter);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((many(&u), is_open(&u), text(&u).as_str(), active(&u).as_deref()), (vec![0, 1], true, "", Some("Banana")));
    assert_eq!(description(&u).as_deref(), Some("Apple, Banana"), "the input is described by what is chosen");
    assert_eq!(u.find("Banana").accesskit_node().data().is_selected(), Some(true));
    u.key(Key::Enter);
    assert_eq!(many(&u), [0]);
    assert_eq!(u.find("Banana").accesskit_node().data().is_selected(), Some(false));
    assert_eq!(u.state().toggled, [(0, SelectReason::Enter), (1, SelectReason::Enter), (1, SelectReason::Enter)]);
}

#[test]
fn a_click_a_tap_and_a_screen_reader_toggle_and_focus_stays_in_the_input() {
    let mut u = on_input(S::default());
    u.key(Key::ArrowDown);
    u.click("Beet");
    assert_eq!((many(&u), is_open(&u), u.focused_role()), (vec![3], true, Some(Role::EditableComboBox)));
    u.tap("Walnut");
    assert_eq!((many(&u), is_open(&u), u.focused_role()), (vec![3, 5], true, Some(Role::EditableComboBox)));
    u.at("Beet", Action::Click);
    assert_eq!((many(&u), is_open(&u), u.focused_role()), (vec![5], true, Some(Role::EditableComboBox)));
    u.click("Blueberry");
    assert_eq!((many(&u), is_open(&u)), (vec![5], true), "a disabled option");
}

#[test]
fn base_ui_choosing_while_filtering_empties_the_input() {
    let mut u = on_input(S::default());
    u.type_text("wal");
    assert_eq!(groups(&u), [("Nuts".to_owned(), vec!["Walnut".to_owned()])]);
    u.click("Walnut");
    assert_eq!((many(&u), is_open(&u), text(&u).as_str()), (vec![5], true, ""));
    assert_eq!(groups(&u).len(), 3, "the whole list is back");
    u.type_text("bee");
    assert_eq!(text(&u), "bee", "and typing goes on");
}

#[test]
fn choosing_while_filtering_keeps_the_option_in_view_of_the_whole_list() {
    for by_key in [true, false] {
        let items = Collection::new((0..300).map(|i| Item::new(i, format!("Row {i}"))).collect());
        let mut u = on_input(S { items, ..S::default() });
        u.type_text("250");
        if by_key {
            u.key(Key::ArrowDown);
            u.key(Key::Enter);
        } else {
            u.click("Row 250");
        }
        u.frames(2);
        assert_eq!((many(&u), active(&u).as_deref()), (vec![250], Some("Row 250")));
        assert!(in_view(&u, "Row 250"), "by key: {by_key}");
        u.key(Key::ArrowDown);
        assert_eq!(active(&u).as_deref(), Some("Row 251"));
        // It is brought into view once: the wheel is free again.
        let list = u.get_by_role(Role::ListBox).rect().center();
        u.wheel_at(list, egui::vec2(0.0, 2000.0));
        u.frames(30);
        assert!(!u.exists("Row 251") || !in_view(&u, "Row 251"));
    }
}

#[test]
fn react_aria_tab_chooses_nothing_and_moves_on() {
    for shift in [false, true] {
        let mut u = on_input(chosen(&[3]));
        u.type_text("a");
        u.key(Key::ArrowDown);
        assert_eq!(active(&u).as_deref(), Some("Apple"));
        if shift {
            u.shift_tab();
        } else {
            u.tab();
        }
        assert_eq!((many(&u), is_open(&u), text(&u).as_str()), (vec![3], false, ""));
        assert_ne!(u.focused_role(), Some(Role::EditableComboBox));
    }
}

#[test]
fn react_aria_the_choice_survives_editing_and_every_way_of_closing() {
    let mut u = on_input(chosen(&[0, 3]));
    assert_eq!(text(&u), "", "the text is a search, not the choice");
    u.type_text("c");
    u.key(Key::Backspace);
    assert_eq!((many(&u), text(&u).as_str()), (vec![0, 3], ""));
    u.type_text("car");
    u.key(Key::Escape);
    assert_eq!((many(&u), is_open(&u), text(&u).as_str()), (vec![0, 3], false, ""));
    u.type_text("car");
    u.click("After");
    assert_eq!((many(&u), is_open(&u), text(&u).as_str()), (vec![0, 3], false, ""));
}

#[test]
fn react_aria_select_all_in_the_input_selects_text_not_options() {
    let mut u = on_input(S::default());
    u.type_text("an");
    u.chord(Modifiers::COMMAND, Key::A);
    assert_eq!(many(&u), []);
    u.type_text("wa");
    assert_eq!((text(&u).as_str(), many(&u)), ("wa", vec![]));
}

#[test]
fn react_aria_custom_text_stays_beside_the_choice() {
    for key in [Key::Escape, Key::Enter, Key::Tab] {
        let mut u = on_input(S { custom: true, ..chosen(&[0, 1]) });
        u.type_text("Den");
        u.key(key);
        assert_eq!((many(&u), is_open(&u), text(&u).as_str()), (vec![0, 1], false, "Den"), "{key:?}");
    }
}

#[test]
fn base_ui_auto_highlight_works_in_a_multiple_list() {
    let mut u = on_input(S { auto: true, ..S::default() });
    u.type_text("ba");
    assert_eq!(active(&u).as_deref(), Some("Banana"));
    u.key(Key::Enter);
    assert_eq!((many(&u), text(&u).as_str(), active(&u).as_deref()), (vec![1], "", Some("Banana")));
}

#[test]
fn a_caret_key_drops_an_automatic_highlight_so_tab_chooses_nothing() {
    for key in [Key::ArrowLeft, Key::Home] {
        let mut u = on_input(S { auto: true, many: None, ..S::default() });
        u.type_text("ba");
        assert_eq!(active(&u).as_deref(), Some("Banana"));
        u.key(key);
        u.frames(3);
        assert_eq!(active(&u), None, "{key:?}");
        u.tab();
        assert_eq!((u.state().one, text(&u).as_str()), (None, ""));
    }
}

/// A single combobox; the caret and Backspace belong to both kinds.
#[test]
fn typing_goes_on_at_the_end_after_a_choice() {
    for by_key in [true, false] {
        let mut u = on_input(S { many: None, custom: true, ..S::default() });
        u.type_text("wa");
        if by_key {
            u.key(Key::ArrowDown);
            u.key(Key::Enter);
        } else {
            u.click("Walnut");
        }
        u.type_text("s");
        assert_eq!(text(&u), "Walnuts", "by key: {by_key}");
    }
}

#[test]
fn backspace_and_delete_in_an_empty_input_do_nothing() {
    for single in [true, false] {
        for key in [Key::Backspace, Key::Delete] {
            let mut u = on_input(S { many: (!single).then(Selection::new), ..S::default() });
            u.key(key);
            assert!(!is_open(&u), "{key:?} opens nothing");
            u.key(Key::ArrowDown);
            u.key(key);
            assert_eq!(active(&u).as_deref(), Some("Apple"), "{key:?} keeps the highlight");
        }
    }
}

#[test]
fn react_aria_it_opens_on_the_first_chosen_option() {
    let mut u = on_input(chosen(&[5, 4]));
    u.key(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Carrot"));
    u.key(Key::Enter);
    assert_eq!(many(&u), [5], "Enter there drops it (React Aria)");
}

#[test]
fn sections_are_named_groups_and_options_count_over_the_whole_list() {
    for single in [false, true] {
        let mut u = on_input(S { many: (!single).then(Selection::new), ..S::default() });
        u.key(Key::ArrowDown);
        let own = |s: &[&str]| s.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let all = [
            ("Fruit".to_owned(), own(&["Apple", "Banana", "Blueberry"])),
            ("Roots".to_owned(), own(&["Beet", "Carrot"])),
            ("Nuts".to_owned(), own(&["Walnut"])),
        ];
        assert_eq!(groups(&u), all);
        assert_eq!(set_position(&u.find("Beet").accesskit_node()), Some((4, 6)));
        // Each group surrounds its options.
        for g in u.query_all_by_role(Role::Group) {
            for o in g.accesskit_node().children().filter_map(|c| c.label()) {
                assert!(g.rect().expand(0.5).contains_rect(u.rect(&o)), "{o}");
            }
        }
        // Down crosses the headings, which can't be chosen.
        for want in ["Banana", "Beet", "Carrot", "Walnut"] {
            u.key(Key::ArrowDown);
            assert_eq!(active(&u).as_deref(), Some(want));
        }
        let beet = u.rect("Beet");
        u.click_at(beet.center() - egui::vec2(0.0, beet.height()));
        assert!(is_open(&u) && u.state().toggled.is_empty() && u.state().one.is_none(), "a click on a heading does nothing");
    }
}

#[test]
fn base_ui_sections_without_a_match_disappear() {
    let mut u = on_input(S { many: None, ..S::default() });
    u.type_text("a");
    let names = |u: &User<'_, S>| groups(u).into_iter().map(|g| g.0).collect::<Vec<_>>();
    assert_eq!(names(&u), ["Fruit", "Roots", "Nuts"]);
    let id =
        |u: &User<'_, S>, g: &str| u.query_all_by_role(Role::Group).find(|n| n.accesskit_node().label().as_deref() == Some(g)).unwrap().accesskit_node().id();
    let roots = id(&u, "Roots");
    u.key(Key::Backspace);
    u.type_text("ee");
    assert_eq!(names(&u), ["Roots"]);
    assert_eq!(id(&u, "Roots"), roots, "the same group for a screen reader");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((u.state().one, text(&u).as_str()), (Some(3), "Beet"));
}

#[test]
fn the_first_option_of_a_section_brings_its_heading_into_view() {
    let part = |n: usize| (n * 10..n * 10 + 10).map(|i| Item::new(i, format!("Row {i}"))).collect::<Vec<_>>();
    let items = Collection::with_sections((0..10).map(|n| (format!("Part {n}"), part(n))));
    let mut u = on_input(S { items, ..chosen(&[90]) });
    u.key(Key::ArrowDown);
    for at in (0..90).rev() {
        u.key(Key::ArrowUp);
        let name = format!("Row {at}");
        assert_eq!(active(&u).as_deref(), Some(name.as_str()));
        assert!(in_view(&u, &name), "{name}");
        if at % 10 == 0 {
            let (list, row) = (u.get_by_role(Role::ListBox).rect(), u.rect(&name));
            assert!(row.top() - row.height() >= list.top() - 0.5, "{name}: its heading is above it");
        }
    }
}

#[test]
fn screen_reader_hears_the_choice_and_the_groups() {
    let mut u = user(chosen(&[1]));
    u.tab_to("Food");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.type_text("w");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.key(Key::Escape);
    assert_snapshot!("sr_combobox_multiple", u.spoken().join("\n"));
}

#[test]
fn the_open_tree_with_sections() {
    let mut u = on_input(chosen(&[1, 4]));
    u.key(Key::ArrowDown);
    assert_snapshot!("tree_combobox_multiple", bisque_test::tree(&u.root().accesskit_node()));
}

/// Typing, moving, choosing and shrinking the list at random: the choice only changes by a toggle
/// of an enabled option, and the tree is valid throughout (the driver lints every frame).
#[test]
fn a_storm_of_input_only_changes_the_choice_by_toggles() {
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut next = |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    let mut u = on_input(S::default());
    for step in 0..500 {
        let before = (many(&u), u.state().toggled.len());
        match next(12) {
            0 => u.type_text(["a", "b", "e", "w"][next(4) as usize]),
            1 => u.key(Key::Backspace),
            2 | 3 => u.key(Key::ArrowDown),
            4 => u.key(Key::ArrowUp),
            5 | 6 => u.key(Key::Enter),
            7 => u.key(Key::Escape),
            8 => {
                let names: Vec<String> = u.query_all_by_role(Role::ListBoxOption).filter_map(|n| n.accesskit_node().label()).collect();
                if !names.is_empty() {
                    let name = names[next(names.len() as u64) as usize].clone();
                    u.click(&name);
                }
            }
            9 => u.key(Key::PageDown),
            10 => {
                for key in [Key::ArrowDown, Key::Enter] {
                    u.harness().input_mut().events.push(Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
                }
                u.settle();
            }
            _ => u.tab_to("Food"),
        }
        let mut expected = before.0;
        for (k, _) in &u.state().toggled[before.1..] {
            assert_ne!(*k, 2, "step {step}: Blueberry is disabled");
            match expected.iter().position(|x| x == k) {
                Some(i) => drop(expected.remove(i)),
                None => expected.push(*k),
            }
        }
        expected.sort_unstable();
        assert_eq!(many(&u), expected, "step {step}");
        assert_eq!(description(&u).is_some(), !expected.is_empty(), "step {step}");
    }
    assert!(u.state().toggled.len() > 30, "the storm did choose: {}", u.state().toggled.len());
}
