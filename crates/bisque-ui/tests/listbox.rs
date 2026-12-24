//! ListBox (Phase 2, group 6, step 1): APG Listbox (scrollable, grouped and rearrangeable
//! examples), cases ported from React Aria (`ListBox.test.js`) and Base UI
//! (`ListboxRoot.test.tsx`), plus battle, stress and model tests.

use bisque_test::{assert_snapshot, User};
use bisque_ui::core::locale::Direction;
use bisque_ui::core::{Collection, Selection, SelectionConfig};
use bisque_ui::{Dialog, Item, ListBox, ListOptionState, Locale, Orientation, PointerType, Toolbar};
use egui::accesskit::{Action, Role};
use egui::{Event, Key, Modifiers, PointerButton};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use std::collections::HashMap;

const FRUIT: [&str; 6] = ["Apple", "Banana", "Blueberry", "Cherry", "Grape", "Kiwi"];

struct S {
    items: Collection<usize>,
    multiple: bool,
    follow: bool,
    keep_one: bool,
    actions: bool,
    action_list: bool,
    wrap: bool,
    disabled: bool,
    horizontal: bool,
    rtl: bool,
    /// Rows in a scroll area this high.
    rows: Option<f32>,
    one: Option<usize>,
    many: Selection<usize>,
    log: Vec<String>,
    /// Keys still there for the app after the list.
    left: Vec<Key>,
    looks: HashMap<usize, ListOptionState>,
}

fn fruit() -> Collection<usize> {
    Collection::new(FRUIT.iter().enumerate().map(|(i, f)| Item::new(i, *f).disabled(*f == "Blueberry")).collect())
}

impl Default for S {
    fn default() -> Self {
        S {
            items: fruit(),
            multiple: false,
            follow: false,
            keep_one: false,
            actions: false,
            action_list: false,
            wrap: false,
            disabled: false,
            horizontal: false,
            rtl: false,
            rows: None,
            one: None,
            many: Selection::new(),
            log: Vec::new(),
            left: Vec::new(),
            looks: HashMap::new(),
        }
    }
}

fn list(ui: &mut egui::Ui, s: &mut S) {
    s.looks.clear();
    let S { items, multiple, follow, keep_one, actions, action_list, wrap, disabled, horizontal, rows, one, many, log, looks, .. } = s;
    let l = match (*action_list, *multiple) {
        (true, _) => ListBox::action("Fruit", items),
        (_, true) => ListBox::multiple("Fruit", items, many),
        _ => ListBox::single("Fruit", items, one),
    };
    let l = l.follow_focus(*follow).disallow_empty(*keep_one).actions(*actions).wrap(*wrap).disabled(*disabled);
    let mut draw = |ui: &mut egui::Ui, item: &Item<usize>, st: &ListOptionState| {
        looks.insert(item.key, *st);
        ui.add_space(2.0);
        ui.label(&item.label);
    };
    let out = match (*rows, *horizontal) {
        (Some(h), _) => l.show_rows(ui, 20.0, h, draw),
        (_, true) => l.orientation(Orientation::Horizontal).show(ui, draw),
        _ => l.show(ui, &mut draw),
    };
    if let Some(how) = out.changed {
        log.push(format!("changed {how:?}"));
    }
    if let Some((k, how)) = out.action {
        log.push(format!("action {k} {how:?}"));
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    bisque_ui::Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    if s.horizontal {
        let layout = if s.rtl { egui::Layout::right_to_left(egui::Align::Min) } else { egui::Layout::left_to_right(egui::Align::Min) };
        ui.with_layout(layout, |ui| list(ui, s));
    } else {
        list(ui, s);
    }
    let keys = ui.input(|i| i.events.iter().filter_map(|e| if let Event::Key { key, pressed: true, .. } = e { Some(*key) } else { None }).collect::<Vec<_>>());
    s.left.extend(keys);
    bisque_ui::Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn harness(s: S) -> Harness<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(500.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    h
}

fn user(s: S) -> User<'static, S> {
    User::new(harness(s))
}

/// The current option as a screen reader gets it: the focused list's active descendant.
fn active(u: &User<'_, S>) -> Option<String> {
    let list = u.get_by_role(Role::ListBox);
    list.accesskit_node().active_descendant().and_then(|n| n.label())
}

fn many(u: &User<'_, S>) -> Vec<usize> {
    let s = u.state();
    s.many.keys_in_order(&s.items, &SelectionConfig::MULTIPLE).copied().collect()
}

fn on_list(s: S) -> User<'static, S> {
    let mut u = user(s);
    u.tab_to("Fruit");
    u
}

fn numbered(n: usize) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, format!("Row {i}"))).collect())
}

fn grouped() -> Collection<usize> {
    let item = |i: usize, l: &str| Item::new(i, l);
    Collection::with_sections([
        ("Fruit".to_owned(), vec![item(0, "Apple"), item(1, "Pear")]),
        ("Vegetables".to_owned(), vec![item(2, "Leek"), item(3, "Kale")]),
        (String::new(), vec![item(4, "Bread")]),
    ])
}

// --- semantics ------------------------------------------------------------------------------

#[test]
fn apg_the_list_and_its_options_say_what_they_are() {
    let mut u = user(S { one: Some(1), ..S::default() });
    let l = u.get_by_role(Role::ListBox).accesskit_node();
    assert_eq!(l.label().as_deref(), Some("Fruit"));
    assert!(!l.is_multiselectable());
    let options: Vec<_> = u.query_all_by_role(Role::ListBoxOption).map(|n| n.accesskit_node()).collect();
    assert_eq!(options.len(), 6);
    for (i, o) in options.iter().enumerate() {
        assert_eq!(o.data().is_selected(), Some(i == 1), "aria-selected on every option");
        assert_eq!(bisque_test::set_position(o), Some((i + 1, 6)));
        assert_eq!(o.is_disabled(), i == 2);
    }
    u.state_mut().multiple = true;
    u.settle();
    assert!(u.get_by_role(Role::ListBox).accesskit_node().is_multiselectable());
    u.state_mut().action_list = true;
    u.settle();
    assert!(u.query_all_by_role(Role::ListBoxOption).all(|n| n.accesskit_node().data().is_selected().is_none()), "nothing to select");
}

#[test]
fn apg_grouped_options_sit_in_named_groups_and_count_over_the_whole_list() {
    let u = on_list(S { items: grouped(), ..S::default() });
    assert_snapshot!("tree_listbox_grouped", bisque_test::tree(&u.root().accesskit_node()));
}

#[test]
fn a_disabled_list_is_no_tab_stop_and_ignores_everything() {
    let mut u = user(S { disabled: true, one: Some(1), ..S::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.click("Apple");
    u.at("Apple", Action::Click);
    u.at("Apple", Action::Focus);
    assert_eq!(u.state().one, Some(1));
    assert!(u.state().log.is_empty());
    assert_eq!(u.focused().as_deref(), None, "a press on it focuses nothing");
    assert!(u.get_by_role(Role::ListBox).accesskit_node().is_disabled());
}

// --- keyboard -------------------------------------------------------------------------------

#[test]
fn apg_one_tab_stop_that_enters_on_the_selection_or_the_first_option() {
    let mut u = user(S::default());
    u.tab_to("Before");
    u.tab();
    assert_eq!((u.focused().as_deref(), active(&u).as_deref()), (Some("Fruit"), Some("Apple")));
    assert_eq!(u.state().one, None, "entering selects nothing");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    assert_eq!(active(&u), None, "no active descendant without focus");
    u.state_mut().one = Some(3);
    u.shift_tab();
    assert_eq!(active(&u).as_deref(), Some("Cherry"));
}

#[test]
fn apg_arrows_home_and_end_move_skip_disabled_and_stop_at_the_ends() {
    let mut u = on_list(S::default());
    for (key, expected) in [
        (Key::ArrowDown, "Banana"),
        (Key::ArrowDown, "Cherry"),
        (Key::ArrowUp, "Banana"),
        (Key::End, "Kiwi"),
        (Key::ArrowDown, "Kiwi"),
        (Key::Home, "Apple"),
        (Key::ArrowUp, "Apple"),
        (Key::ArrowRight, "Apple"),
    ] {
        u.key(key);
        assert_eq!(active(&u).as_deref(), Some(expected), "{key:?}");
    }
    assert_eq!(u.state().one, None);
    assert_eq!(u.focused().as_deref(), Some("Fruit"), "Right doesn't move focus off the list");
    u.state_mut().wrap = true;
    u.key(Key::ArrowUp);
    assert_eq!(active(&u).as_deref(), Some("Kiwi"));
    u.key(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Apple"));
}

#[test]
fn space_and_enter_select_and_deselect_in_a_single_list() {
    let mut u = on_list(S::default());
    u.key(Key::Space);
    assert_eq!(u.state().one, Some(0));
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!(u.state().one, Some(1), "one at a time");
    u.key(Key::Space);
    assert_eq!(u.state().one, None, "again: deselected (React Aria)");
    u.state_mut().keep_one = true;
    u.key(Key::Space);
    u.key(Key::Space);
    assert_eq!(u.state().one, Some(1), "disallow_empty");
    assert_eq!(u.state().log.len(), 4, "changes only: {:?}", u.state().log);
}

#[test]
fn selection_follows_focus_when_asked_but_not_on_entering() {
    let mut u = on_list(S { follow: true, ..S::default() });
    assert_eq!(u.state().one, None);
    u.key(Key::ArrowDown);
    assert_eq!(u.state().one, Some(1));
    u.key(Key::End);
    assert_eq!(u.state().one, Some(5));
    u.type_text("c");
    assert_eq!(u.state().one, Some(3), "typing too");
}

#[test]
fn apg_multiple_selection_with_the_recommended_model() {
    let mut u = on_list(S { multiple: true, ..S::default() });
    u.key(Key::Space);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    assert_eq!(many(&u), [0, 3], "Space toggles, arrows keep the selection");
    u.key(Key::Space);
    assert_eq!(many(&u), [0]);
    u.key(Key::Space);
    u.chord(Modifiers::SHIFT, Key::ArrowDown);
    assert_eq!(many(&u), [0, 3, 4], "Shift+Down extends");
    u.chord(Modifiers::SHIFT, Key::ArrowUp);
    assert_eq!(many(&u), [0, 3], "and back");
    u.chord(Modifiers::COMMAND | Modifiers::SHIFT, Key::End);
    assert_eq!(many(&u), [0, 3, 4, 5]);
    u.chord(Modifiers::COMMAND | Modifiers::SHIFT, Key::Home);
    assert_eq!(many(&u), [0, 1, 3], "the range turns round; disabled Blueberry is left out");
    u.chord(Modifiers::COMMAND, Key::A);
    assert_eq!(many(&u), [0, 1, 3, 4, 5]);
    u.key(Key::Escape);
    assert_eq!(many(&u), Vec::<usize>::new());
}

#[test]
fn apg_shift_space_selects_from_the_last_selected_option() {
    let mut u = on_list(S { multiple: true, ..S::default() });
    u.key(Key::Space);
    u.key(Key::End);
    u.chord(Modifiers::SHIFT, Key::Space);
    assert_eq!(many(&u), [0, 1, 3, 4, 5]);
}

#[test]
fn apg_the_alternative_model_moves_the_selection_and_ctrl_keeps_it() {
    let mut u = on_list(S { multiple: true, follow: true, ..S::default() });
    u.key(Key::ArrowDown);
    assert_eq!(many(&u), [1]);
    u.chord(Modifiers::COMMAND, Key::ArrowDown);
    assert_eq!((active(&u).as_deref(), many(&u)), (Some("Cherry"), vec![1]));
    u.chord(Modifiers::COMMAND, Key::Space);
    assert_eq!(many(&u), [1, 3]);
    u.key(Key::ArrowUp);
    assert_eq!(many(&u), [1], "a plain arrow onto a selected option selects only it");
}

#[test]
fn a_range_goes_on_after_its_anchor_was_removed() {
    // Base UI 'extends a Shift+press range ... after earlier items are removed'.
    let mut u = on_list(S { multiple: true, items: numbered(6), ..S::default() });
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.state_mut().items = Collection::new([0usize, 2, 3, 4, 5].map(|i| Item::new(i, format!("Row {i}"))).to_vec());
    u.settle();
    u.chord(Modifiers::SHIFT, Key::ArrowDown);
    assert_eq!(many(&u), [4], "starts anew where it is, instead of selecting nothing");
}

#[test]
fn page_keys_move_by_what_is_in_view() {
    let mut u = on_list(S { items: numbered(100), rows: Some(100.0), ..S::default() });
    u.key(Key::PageDown);
    assert_eq!(active(&u).as_deref(), Some("Row 5"));
    u.key(Key::PageDown);
    u.key(Key::PageUp);
    assert_eq!(active(&u).as_deref(), Some("Row 5"));
    u.key(Key::End);
    u.key(Key::PageDown);
    assert_eq!(active(&u).as_deref(), Some("Row 99"));
}

#[test]
fn typeahead_finds_cycles_and_takes_space_into_the_search() {
    let items = Collection::new(["New York", "New Zealand", "Norway", "Oman"].iter().enumerate().map(|(i, l)| Item::new(i, *l)).collect());
    let mut u = on_list(S { items, ..S::default() });
    u.type_text("n");
    assert_eq!(active(&u).as_deref(), Some("New Zealand"));
    u.type_text("n");
    assert_eq!(active(&u).as_deref(), Some("Norway"), "the same letter cycles");
    u.frames(70);
    u.type_slowly("new");
    u.harness().key_press(Key::Space);
    u.type_text(" ");
    assert_eq!(u.state().one, None, "Space is part of the search");
    u.type_text("z");
    assert_eq!(active(&u).as_deref(), Some("New Zealand"));
    u.frames(70);
    u.key(Key::Space);
    assert_eq!(u.state().one, Some(1), "after the search has timed out Space selects");
    // A shortcut isn't typing.
    u.harness()
        .event_modifiers(Event::Key { key: Key::O, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND }, Modifiers::COMMAND);
    u.settle();
    assert_eq!(active(&u).as_deref(), Some("New Zealand"));
}

#[test]
fn a_horizontal_list_also_takes_left_and_right_swapped_in_rtl() {
    for rtl in [false, true] {
        let mut u = on_list(S { horizontal: true, rtl, ..S::default() });
        let (on, back) = if rtl { (Key::ArrowLeft, Key::ArrowRight) } else { (Key::ArrowRight, Key::ArrowLeft) };
        u.key(on);
        assert_eq!(active(&u).as_deref(), Some("Banana"), "rtl {rtl}");
        u.key(back);
        assert_eq!(active(&u).as_deref(), Some("Apple"), "rtl {rtl}");
        u.key(Key::ArrowDown);
        assert_eq!(active(&u).as_deref(), Some("Banana"), "Down never swaps");
        let step = u.rect("Banana").center().x - u.rect("Apple").center().x;
        assert_eq!(step < 0.0, rtl, "laid out in the reading direction");
    }
}

#[test]
fn enter_and_a_double_click_run_the_action_and_a_click_selects() {
    let mut u = on_list(S { actions: true, follow: true, ..S::default() });
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!(u.state().log, ["changed Keyboard", "action 1 Keyboard"]);
    u.state_mut().log.clear();
    u.click("Cherry");
    assert_eq!(u.state().log, ["changed Mouse"]);
    u.click("Cherry");
    assert_eq!(u.state().log, ["changed Mouse", "action 3 Mouse"]);
    assert_eq!(u.state().one, Some(3));
}

#[test]
fn an_action_list_acts_on_every_kind_of_press() {
    let mut u = on_list(S { action_list: true, ..S::default() });
    u.key(Key::Enter);
    u.key(Key::Space);
    u.click("Banana");
    u.at("Cherry", Action::Click);
    u.tap("Kiwi");
    u.click("Blueberry");
    assert_eq!(u.state().log, ["action 0 Keyboard", "action 0 Keyboard", "action 1 Mouse", "action 3 Virtual", "action 5 Touch"]);
}

#[test]
fn keys_the_list_does_not_use_reach_the_app() {
    let mut u = on_list(S::default());
    let left = |u: &mut User<'_, S>, mods: Modifiers, key: Key| {
        u.state_mut().left.clear();
        u.chord(mods, key);
        u.state().left.contains(&key)
    };
    assert!(left(&mut u, Modifiers::COMMAND, Key::A), "single selection");
    assert!(left(&mut u, Modifiers::NONE, Key::Escape), "nothing to clear");
    assert!(left(&mut u, Modifiers::ALT, Key::ArrowDown));
    assert!(left(&mut u, Modifiers::NONE, Key::F2));
    assert!(!left(&mut u, Modifiers::NONE, Key::ArrowDown), "used");
    u.state_mut().one = Some(1);
    assert!(!left(&mut u, Modifiers::NONE, Key::Escape), "clears the selection");
}

// --- pointer and touch ----------------------------------------------------------------------

#[test]
fn a_click_selects_on_release_and_focuses_the_list() {
    let mut u = user(S::default());
    let at = u.rect("Cherry").center();
    u.press_at(at, PointerButton::Primary);
    assert_eq!((u.state().one, u.focused().as_deref()), (None, Some("Fruit")));
    u.release_at(at, PointerButton::Primary);
    assert_eq!((u.state().one, active(&u).as_deref()), (Some(3), Some("Cherry")));
    assert!(!u.state().looks[&3].focus_visible, "no ring after a click");
    u.key(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Grape"), "the keyboard goes on from there");
    assert!(u.state().looks[&4].focus_visible);
    // Released elsewhere: cancelled (WCAG 2.5.2).
    u.press_at(at, PointerButton::Primary);
    let away = u.rect("Apple").center();
    u.release_at(away, PointerButton::Primary);
    assert_eq!(u.state().one, Some(3));
    u.click("Blueberry");
    assert_eq!(u.state().one, Some(3), "disabled");
}

#[test]
fn react_aria_ctrl_click_toggles_and_shift_click_selects_a_range() {
    let mut u = user(S { multiple: true, follow: true, ..S::default() });
    let click = |u: &mut User<'_, S>, name: &str, modifiers: Modifiers| {
        let pos = u.rect(name).center();
        for pressed in [true, false] {
            u.harness().event_modifiers(Event::PointerMoved(pos), modifiers);
            u.harness().event_modifiers(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers }, modifiers);
            u.settle();
        }
    };
    click(&mut u, "Banana", Modifiers::NONE);
    click(&mut u, "Grape", Modifiers::COMMAND);
    assert_eq!(many(&u), [1, 4]);
    click(&mut u, "Kiwi", Modifiers::SHIFT);
    assert_eq!(many(&u), [1, 4, 5]);
    click(&mut u, "Cherry", Modifiers::SHIFT);
    assert_eq!(many(&u), [1, 3, 4], "the range turns around its anchor");
    click(&mut u, "Apple", Modifiers::NONE);
    assert_eq!(many(&u), [0]);
}

#[test]
fn a_tap_selects_and_a_finger_that_scrolls_does_not() {
    let mut u = user(S { items: numbered(100), rows: Some(100.0), ..S::default() });
    u.tap("Row 2");
    assert_eq!((u.state().one, u.state().log.clone()), (Some(2), vec!["changed Touch".to_owned()]));
    // The option under the finger moves along with it.
    let from = u.rect("Row 3").center();
    u.touch_down(from);
    for i in 1..=6 {
        u.harness().event(Event::PointerMoved(from - egui::vec2(0.0, 8.0 * i as f32)));
        u.harness().step();
    }
    u.touch_up(from - egui::vec2(0.0, 48.0));
    assert!(u.query_by_label("Row 0").is_none(), "it scrolled");
    assert_eq!(u.state().one, Some(2), "and selected nothing");
    let row = u.rect("Row 5").center();
    u.frames(40);
    u.tap_at(row);
    assert_ne!(u.state().one, Some(2), "the next tap works");
}

#[test]
fn hovering_changes_nothing() {
    let mut u = on_list(S { follow: true, ..S::default() });
    u.hover("Grape");
    assert!(u.state().looks[&4].hovered);
    assert_eq!((active(&u).as_deref(), u.state().one), (Some("Apple"), None));
}

// --- screen readers -------------------------------------------------------------------------

#[test]
fn a_screen_reader_can_focus_and_choose_any_option() {
    let mut u = user(S { multiple: true, ..S::default() });
    u.at("Cherry", Action::Focus);
    u.settle();
    assert_eq!((u.focused().as_deref(), active(&u).as_deref()), (Some("Fruit"), Some("Cherry")));
    assert_eq!(many(&u), Vec::<usize>::new());
    // UIA's Select, AddToSelection and RemoveFromSelection all arrive as a click.
    u.at("Kiwi", Action::Click);
    u.at("Apple", Action::Click);
    assert_eq!(many(&u), [0, 5]);
    u.at("Kiwi", Action::Click);
    assert_eq!(many(&u), [0]);
    u.at("Blueberry", Action::Click);
    u.at("Blueberry", Action::Focus);
    assert_eq!((many(&u), active(&u).as_deref()), (vec![0], Some("Kiwi")), "disabled");
}

#[test]
fn apg_listbox_session() {
    let mut u = user(S { one: Some(1), ..S::default() });
    u.tab_to("Fruit");
    assert_eq!(u.sr().last(), Some("Banana, option, selected, 2 of 6"));
    u.spoken();
    u.key(Key::ArrowDown);
    assert_eq!(u.spoken(), ["Cherry, option, 4 of 6"]);
    u.key(Key::Space);
    assert_eq!(u.spoken(), ["selected"], "the change on the current option is heard");
    u.key(Key::Space);
    assert_eq!(u.spoken(), ["not selected"]);
    u.type_text("k");
    u.key(Key::Home);
    assert_snapshot!("sr_listbox", u.sr().log().join("\n"));
}

#[test]
fn a_grouped_list_says_each_group_once() {
    let mut u = on_list(S { items: grouped(), ..S::default() });
    for _ in 0..4 {
        u.key(Key::ArrowDown);
    }
    let log = u.sr().log().join("\n");
    assert_eq!(log.matches("Vegetables, grouping").count(), 1, "{log}");
    assert_snapshot!("sr_listbox_grouped", log);
}

// --- items that change, scrolling, containers -----------------------------------------------

#[test]
fn react_aria_a_removed_current_option_hands_over_to_the_next() {
    let mut u = on_list(S::default());
    u.key(Key::ArrowDown);
    u.state_mut().items = Collection::new([0usize, 2, 3].map(|i| Item::new(i, FRUIT[i]).disabled(i == 2)).to_vec());
    u.settle();
    assert_eq!((u.focused().as_deref(), active(&u).as_deref()), (Some("Fruit"), Some("Cherry")));
    u.state_mut().items = Collection::new(vec![]);
    u.settle();
    assert_eq!((u.focused().as_deref(), active(&u)), (Some("Fruit"), None), "empty: the list keeps focus");
    u.key(Key::ArrowDown);
    u.state_mut().items = fruit();
    u.settle();
    u.key(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Apple"), "filled again");
}

#[test]
fn reordering_keeps_the_current_option_and_the_selection() {
    let mut u = on_list(S { multiple: true, ..S::default() });
    u.key(Key::Space);
    u.state_mut().items = Collection::new((0..6).rev().map(|i| Item::new(i, FRUIT[i])).collect());
    u.settle();
    assert_eq!((active(&u).as_deref(), many(&u)), (Some("Apple"), vec![0]));
    u.key(Key::ArrowUp);
    assert_eq!(active(&u).as_deref(), Some("Banana"));
}

#[test]
fn a_long_list_shows_only_its_rows_and_follows_the_keyboard() {
    let mut u = on_list(S { items: numbered(10_000), rows: Some(100.0), ..S::default() });
    let laid_out = u.query_all_by_role(Role::ListBoxOption).count();
    assert!(laid_out <= 8, "{laid_out} options for 5 rows");
    let list = u.get_by_role(Role::ListBox).rect();
    for key in [Key::End, Key::ArrowUp, Key::Home, Key::PageDown, Key::PageDown] {
        u.key(key);
        let name = active(&u).unwrap();
        assert!(list.expand(0.5).contains_rect(u.rect(&name)), "{key:?}: {name} is in view");
    }
    let last = u.query_all_by_role(Role::ListBoxOption).last().unwrap().accesskit_node();
    assert_eq!(bisque_test::set_position(&last).map(|p| p.1), Some(10_000));
    // Scrolled away with the wheel, the current option stays in the tree and keys go on from it.
    u.key(Key::Home);
    for _ in 0..10 {
        u.wheel_at(list.center(), egui::vec2(0.0, -300.0));
    }
    assert!(u.query_by_label("Row 1").is_none(), "scrolled away");
    assert_eq!(active(&u).as_deref(), Some("Row 0"));
    u.key(Key::ArrowDown);
    assert!(list.expand(0.5).contains_rect(u.rect("Row 1")), "and back in view, though the wheel still turns");
}

#[test]
fn a_long_grouped_list_scrolls_a_sections_heading_in_with_its_first_option() {
    let sections = (0..50).map(|s| (format!("Section {s}"), (0..10).map(|i| Item::new(s * 10 + i, format!("Row {}", s * 10 + i))).collect()));
    let mut u = on_list(S { items: Collection::with_sections(sections), rows: Some(100.0), ..S::default() });
    u.key(Key::End);
    assert_eq!(active(&u).as_deref(), Some("Row 499"));
    for _ in 0..9 {
        u.key(Key::ArrowUp);
    }
    assert_eq!(active(&u).as_deref(), Some("Row 490"));
    let list = u.get_by_role(Role::ListBox).rect();
    let row = u.rect("Row 490");
    assert!(row.top() - list.top() >= 19.0, "room for its heading: {row:?} in {list:?}");
    u.key(Key::Home);
    assert!(u.rect("Row 0").top() - list.top() >= 19.0);
}

#[derive(Default)]
struct Two {
    open: bool,
    a: Selection<usize>,
    b: Option<usize>,
    colour: Option<usize>,
}

#[test]
fn react_aria_escape_clears_first_and_closes_the_dialog_next() {
    let items = fruit();
    let h = Harness::builder().build_ui_state(
        move |ui, s: &mut Two| {
            let ctx = ui.ctx().clone();
            Dialog::new("d", &mut s.open).label("Pick").show(&ctx, |ui, _| {
                ListBox::multiple("Fruit", &items, &mut s.a).show(ui, |ui, i, _| drop(ui.label(&i.label)));
            });
        },
        Two { open: true, ..Two::default() },
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Fruit"), "the dialog's first control");
    u.key(Key::Space);
    assert!(!u.state().a.is_empty());
    u.key(Key::Escape);
    assert!(u.state().a.is_empty() && u.state().open);
    u.key(Key::Escape);
    assert!(!u.state().open);
}

#[test]
fn two_lists_with_one_name_and_a_list_in_a_toolbar_stay_apart() {
    let items = fruit();
    let h = Harness::builder().with_size(egui::vec2(500.0, 600.0)).build_ui_state(
        move |ui, s: &mut Two| {
            ListBox::multiple("Fruit", &items, &mut s.a).show(ui, |ui, i, _| drop(ui.label(&i.label)));
            ui.push_id("second", |ui| ListBox::single("Fruit", &items, &mut s.b).show(ui, |ui, i, _| drop(ui.label(&i.label))));
            Toolbar::new("Tools").show(ui, |ui| {
                ui.horizontal(|ui| {
                    bisque_ui::Button::new("Cut").show(ui, |ui, _| ui.label("Cut"));
                    ListBox::single("Colour", &items, &mut s.colour).show(ui, |ui, i, _| drop(ui.label(&i.label)));
                    bisque_ui::Button::new("Paste").show(ui, |ui, _| ui.label("Paste"));
                });
            });
        },
        Two::default(),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab();
    u.key(Key::Space);
    u.tab();
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    assert_eq!((u.state().a.is_empty(), u.state().b), (false, Some(1)));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Colour"), "one item of the toolbar");
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    assert_eq!(u.state().colour, Some(1), "Up and Down are the list's");
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Paste"), "Left and Right the toolbar's");
}

// --- battle ---------------------------------------------------------------------------------

#[test]
fn many_keys_in_one_frame_all_count_in_order() {
    let mut u = on_list(S { multiple: true, ..S::default() });
    let key = |key, pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
    let keys = [Key::ArrowDown, Key::Space, Key::ArrowDown, Key::Space, Key::ArrowDown];
    u.one_frame(keys.into_iter().flat_map(|k| [key(k, true), key(k, false)]));
    assert_eq!((many(&u), active(&u).as_deref()), (vec![1, 3], Some("Grape")));
}

#[test]
fn held_keys_move_on_but_select_once() {
    let mut u = on_list(S { multiple: true, items: numbered(200), rows: Some(100.0), ..S::default() });
    u.hold(Key::Space, 20);
    u.let_go(Key::Space);
    assert_eq!((many(&u), u.state().log.len()), (vec![0], 1));
    u.hold(Key::ArrowDown, 50);
    u.let_go(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Row 51"));
}

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// The widget against a model a few lines long: moves, Space, Escape, on random lists.
#[test]
fn keys_on_random_lists_match_the_model() {
    for seed in 1..=30u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let n = 1 + r.next(12);
        let off: Vec<bool> = (0..n).map(|_| r.next(4) == 0).collect();
        let on: Vec<usize> = (0..n).filter(|&i| !off[i]).collect();
        let items = Collection::new((0..n).map(|i| Item::new(i, format!("Row {i}")).disabled(off[i])).collect());
        let rows = (r.next(2) == 0).then_some(60.0);
        let mut u = on_list(S { items, multiple: true, rows, ..S::default() });
        if on.is_empty() {
            assert_eq!(active(&u), None);
            continue;
        }
        let (mut at, mut chosen) = (0usize, std::collections::BTreeSet::new());
        for step in 0..40 {
            match r.next(6) {
                0 => (u.key(Key::ArrowUp), at = at.saturating_sub(1)).1,
                1 | 2 => (u.key(Key::ArrowDown), at = (at + 1).min(on.len() - 1)).1,
                3 => (u.key(Key::Home), at = 0).1,
                4 => (u.key(Key::End), at = on.len() - 1).1,
                _ => {
                    u.key(Key::Space);
                    if !chosen.remove(&on[at]) {
                        chosen.insert(on[at]);
                    }
                }
            }
            assert_eq!(active(&u), Some(format!("Row {}", on[at])), "seed {seed} step {step}");
            assert_eq!(many(&u), chosen.iter().copied().collect::<Vec<_>>(), "seed {seed} step {step}");
        }
    }
}

/// Keys, clicks, wheel, taps, screen-reader actions and changing items: every frame is linted by
/// the driver, nothing disabled is ever selected, and focus never gets stuck.
#[test]
fn a_storm_of_input_keeps_the_tree_valid_and_the_selection_legal() {
    let keys = [Key::ArrowDown, Key::ArrowUp, Key::Home, Key::End, Key::PageDown, Key::PageUp, Key::Space, Key::Enter, Key::Escape, Key::A, Key::Tab];
    let mods = [Modifiers::NONE, Modifiers::NONE, Modifiers::SHIFT, Modifiers::COMMAND, Modifiers::COMMAND | Modifiers::SHIFT];
    for seed in 1..=10u64 {
        let mut r = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let mut u = user(S { multiple: true, follow: seed % 2 == 0, rows: (seed % 3 != 0).then_some(80.0), rtl: seed % 4 == 0, ..S::default() });
        for step in 0..100 {
            let at = egui::pos2(r.next(200) as f32, r.next(260) as f32);
            match r.next(9) {
                0..=3 => u.chord(mods[r.next(mods.len())], keys[r.next(keys.len())]),
                4 => u.click_at(at),
                5 => u.wheel_at(at, egui::vec2(0.0, r.next(200) as f32 - 100.0)),
                6 => u.tap_at(at),
                7 => u.type_text(["a", "b", "g", " ", "zz"][r.next(5)]),
                _ => {
                    let n = r.next(40);
                    let odd = r.next(5) + 2;
                    u.state_mut().many = Selection::new();
                    u.state_mut().items = if r.next(3) == 0 {
                        grouped()
                    } else {
                        Collection::new((0..n).map(|i| Item::new(i, format!("{} {i}", FRUIT[i % 6])).disabled(i % odd == 0)).collect())
                    };
                    u.settle();
                }
            }
            let s = u.state();
            assert!(many(&u).iter().all(|k| !s.items.item(k).unwrap().disabled), "seed {seed} step {step}");
        }
        u.tab_to("Before");
        u.tab_to("After");
        assert!(u.state().looks.values().all(|l| !l.pressed && !l.active), "seed {seed}: nothing stuck");
    }
}

#[test]
fn speed_a_ten_thousand_row_list_stays_fast() {
    let mut h = harness(S { items: numbered(10_000), rows: Some(200.0), multiple: true, many: Selection::from_keys(0..10_000), ..S::default() });
    h.key_press(Key::Tab);
    h.key_press(Key::Tab);
    h.run_steps(3);
    let start = std::time::Instant::now();
    for _ in 0..60 {
        h.event(Event::Key { key: Key::ArrowDown, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE });
        h.step();
    }
    let per = start.elapsed() / 60;
    eprintln!("10k rows, all selected, arrow held: {per:?} per frame");
    assert!(per < std::time::Duration::from_millis(8), "{per:?} per frame");
}

#[test]
fn how_it_was_pressed_is_reported() {
    let mut u = user(S::default());
    u.at("Apple", Action::Click);
    u.tap("Banana");
    u.click("Cherry");
    u.key(Key::Home);
    u.key(Key::Space);
    let how = [PointerType::Virtual, PointerType::Touch, PointerType::Mouse, PointerType::Keyboard].map(|p| format!("changed {p:?}"));
    assert_eq!(u.state().log, how);
}

/// Without [`ListBox::heading`] a heading that has a whole row stands at the end of it, next to its
/// own options and not to those before.
#[test]
fn a_default_heading_stands_next_to_its_own_options() {
    fn ink(shape: &egui::Shape) -> Option<egui::Rect> {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == "Roots" => Some(t.visual_bounding_rect()),
            egui::Shape::Vec(v) => v.iter().find_map(ink),
            _ => None,
        }
    }
    let items = Collection::with_sections([("Fruit".to_owned(), vec![Item::new(0, "Apple")]), ("Roots".to_owned(), vec![Item::new(1, "Beet")])]);
    let scene = move |ui: &mut egui::Ui, seen: &mut Option<(egui::Rect, egui::Rect)>| {
        let area = ui.max_rect();
        ListBox::single("Food", &items, &mut None).show_rows(ui, 40.0, 400.0, |ui, item, _| drop(ui.label(&item.label)));
        let layer = ui.layer_id();
        *seen = ui.ctx().graphics(|g| g.get(layer).and_then(|l| l.all_entries().find_map(|s| ink(&s.shape)))).map(|i| (i, area));
    };
    let mut h = Harness::builder().with_size(egui::vec2(300.0, 300.0)).build_ui_state(scene, None);
    h.run();
    let (ink, area) = h.state().expect("the heading is drawn");
    // Its row is the third: heading, option, heading, option.
    let row = egui::Rangef::new(area.top() + 80.0, area.top() + 120.0);
    assert!(row.max - ink.bottom() < 6.0 && ink.top() - row.min > 12.0, "{ink:?} in {row:?}");
    assert!(ink.left() < area.left() + 10.0, "at the start of the line");
}
