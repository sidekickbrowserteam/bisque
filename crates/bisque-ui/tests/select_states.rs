//! Select: what an app can tell it (read-only, required, invalid, loading, its own search results,
//! whether it is open) and what it tells the app; ported from Base UI (`SelectRoot`,
//! `SelectFilterRoot`, `SelectTrigger`), React Aria (`Select`), React Spectrum (`Picker`) and Zag
//! (`select.e2e.ts`).

use bisque_test::User;
use bisque_ui::core::layer::DismissReason;
use bisque_ui::core::{Collection, Selection, SelectionConfig, Side};
use bisque_ui::{Item, Overlay, PointerType, Select, SelectState, Toolbar};
use egui::accesskit::{Action, Invalid, Role};
use egui::{Event, Key, Modifiers, PointerButton, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

const FRUIT: [&str; 7] = ["Apple", "Banana", "Blueberry", "Cherry", "Blackberry", "Grape", "Kiwi"];

struct S {
    items: Collection<usize>,
    known: Vec<Item<usize>>,
    multiple: bool,
    search: bool,
    /// The app finds the options.
    given: bool,
    read_only: bool,
    required: bool,
    invalid: bool,
    loading: bool,
    disabled: bool,
    clearable: bool,
    toolbar: bool,
    bind: bool,
    popover: bool,
    wrap: bool,
    /// The app's own list is this many rows high.
    rows: f32,
    top: f32,
    open: bool,
    ask_focus: bool,
    one: Option<usize>,
    many: Selection<usize>,
    log: Vec<String>,
    look: SelectState,
    selected_seen: Vec<usize>,
    highlighted: Option<usize>,
    query: String,
    empty: Option<String>,
    outside: usize,
    /// A frame drew a closed select with a side.
    slipped: bool,
    left: Vec<Key>,
}

fn fruit() -> Collection<usize> {
    Collection::new(FRUIT.iter().enumerate().map(|(i, f)| Item::new(i, *f).disabled(*f == "Blueberry")).collect())
}

fn state() -> S {
    S {
        items: fruit(),
        known: vec![],
        multiple: false,
        search: false,
        given: false,
        read_only: false,
        required: false,
        invalid: false,
        loading: false,
        disabled: false,
        clearable: false,
        toolbar: false,
        bind: false,
        popover: false,
        wrap: false,
        rows: 10.0,
        top: 0.0,
        open: false,
        ask_focus: false,
        one: None,
        many: Selection::new(),
        log: vec![],
        look: SelectState::default(),
        selected_seen: vec![],
        highlighted: None,
        query: String::new(),
        empty: None,
        outside: 0,
        slipped: false,
        left: vec![],
    }
}

fn select(ui: &mut egui::Ui, s: &mut S) {
    let S { items, known, multiple, search, given, one, many, look, selected_seen, open, bind, empty, .. } = s;
    *empty = None;
    let mut select = if *multiple { Select::multiple("Fruit", items, many) } else { Select::single("Fruit", items, one) };
    select = select
        .placeholder("Pick one")
        .rows(20.0, 20.0 * s.rows)
        .read_only(s.read_only)
        .required(s.required)
        .invalid(s.invalid)
        .loading(s.loading)
        .disabled(s.disabled)
        .wrap(s.wrap)
        .description("What to eat")
        .no_match(|ui, text| {
            *empty = Some(text.to_owned());
            ui.label(text);
        });
    if *search {
        select = select.search(|ui, edit| ui.add(edit)).filtered(!*given).known(known);
    }
    if s.clearable {
        select = select.clear_button(
            |r| Rect::from_min_max(egui::pos2(r.right() - 20.0, r.top()), r.max),
            |ui, r, _| {
                ui.painter().rect_filled(r, 0.0, egui::Color32::RED);
            },
        );
    }
    if *bind {
        select = select.open(open);
    }
    selected_seen.clear();
    let out = select.show(
        ui,
        |ui, st| {
            *look = st.clone();
            ui.set_min_size(egui::vec2(140.0, 24.0));
            ui.label(&st.text);
        },
        |ui, item, st| {
            if st.selected {
                selected_seen.push(item.key);
            }
            ui.label(&item.label);
        },
    );
    if !s.bind {
        s.open = out.open;
    }
    s.slipped |= !s.look.open && s.look.side.is_some();
    if std::mem::take(&mut s.ask_focus) {
        out.response.request_focus();
    }
    s.log.extend(out.changed.map(|how| format!("changed {how:?}{}", if out.cleared { " cleared" } else { "" })));
    s.log.extend(out.dismissed.map(|why| format!("dismissed {why:?}")));
    (s.highlighted, s.query) = (out.highlighted, out.query);
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    ui.add_space(s.top);
    let before = bisque_ui::Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    if s.popover {
        let mut open = s.outside == 0;
        let out = Overlay::popover(egui::Id::unique("around"), &mut open)
            .label("Around")
            .anchor(before.response.rect, bisque_ui::core::position::Placement::BOTTOM_START, 4.0)
            .show(ui.ctx(), |ui, _| {
                select(ui, s);
            });
        if !open {
            s.outside = 1;
        }
        s.log.extend(out.dismissed.map(|why| format!("popover {why:?}")));
    } else if s.toolbar {
        Toolbar::new("Bar").show(ui, |ui| {
            select(ui, s);
            bisque_ui::Button::new("Next").show(ui, |ui, _| ui.label("Next"));
        });
    } else {
        select(ui, s);
    }
    s.left.extend(
        ui.input(|i| i.events.iter().filter_map(|e| if let Event::Key { key, pressed: true, .. } = e { Some(*key) } else { None }).collect::<Vec<_>>()),
    );
    ui.add_space(260.0);
    bisque_ui::Button::new("After").show(ui, |ui, _| ui.label("After"));
}

type U = User<'static, S>;

fn user(change: impl FnOnce(&mut S)) -> U {
    let mut s = state();
    change(&mut s);
    let h = Harness::builder().with_size(egui::vec2(500.0, 420.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    User::new(h)
}

fn on_trigger(change: impl FnOnce(&mut S)) -> U {
    let mut u = user(change);
    u.tab_to("Fruit");
    u
}

fn opened(change: impl FnOnce(&mut S)) -> U {
    let mut u = on_trigger(change);
    u.key(Key::Enter);
    assert!(u.state().open);
    u
}

fn trigger(u: &U) -> Rect {
    u.get_by_role(Role::ComboBox).rect()
}

fn on_the_trigger(u: &U) -> bool {
    u.focused_role() == Some(Role::ComboBox)
}

fn option(u: &U, name: &str) -> egui::Pos2 {
    u.get_by_role_and_label(Role::ListBoxOption, name).rect().center()
}

fn many(u: &U) -> Vec<usize> {
    u.state().many.keys_in_order(&u.state().items, &SelectionConfig::MULTIPLE).copied().collect()
}

fn clear(u: &U) -> Option<Rect> {
    u.query_by_role_and_label(Role::Button, "Clear").map(|n| n.rect())
}

fn cities(range: std::ops::Range<usize>) -> Collection<usize> {
    Collection::new(range.map(|i| Item::new(i, format!("City {i}"))).collect())
}

fn press(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

// --- Read-only, required, invalid -------------------------------------------------------------

#[test]
fn base_ui_what_the_app_says_about_it_is_exposed() {
    let u = user(|_| ());
    let t = u.get_by_role(Role::ComboBox).accesskit_node();
    assert!(!t.data().is_required() && !t.data().is_read_only() && t.data().invalid().is_none());
    assert_eq!(t.data().description(), Some("What to eat"));
    let mut u = opened(|s| (s.required, s.invalid, s.read_only) = (true, true, true));
    let t = u.get_by_role(Role::ComboBox).accesskit_node();
    assert!(t.data().is_required() && t.data().is_read_only());
    assert_eq!(t.data().invalid(), Some(Invalid::True));
    assert!(u.get_by_role(Role::ListBox).accesskit_node().data().is_read_only(), "the list says so too");
    assert!(u.state().look.read_only && u.state().look.invalid);
    u.key(Key::Escape);
    u.state_mut().read_only = false;
    u.key(Key::Enter);
    assert!(!u.get_by_role(Role::ListBox).accesskit_node().data().is_read_only());
}

#[test]
fn base_ui_a_read_only_select_opens_but_chooses_nothing() {
    for search in [false, true] {
        for key in [Key::Enter, Key::Space, Key::ArrowDown] {
            let mut u = on_trigger(|s| (s.read_only, s.one, s.search) = (true, Some(1), search));
            u.key(key);
            assert!(u.state().open, "{key:?}");
            u.key(Key::ArrowDown);
            assert_eq!(u.state().highlighted, Some(3), "the current option moves");
            u.key(Key::Enter);
            let at = option(&u, "Grape");
            u.click_at(at);
            u.at("Kiwi", Action::Click);
            assert_eq!(u.state().one, Some(1));
            u.tab();
            assert_eq!((u.state().one, u.state().open), (Some(1), false), "Tab doesn't choose either");
            assert!(!u.state().log.iter().any(|l| l.contains("changed")), "{:?}", u.state().log);
        }
    }
}

#[test]
fn base_ui_a_read_only_select_ignores_typing_and_arrows_while_closed() {
    let mut u = on_trigger(|s| (s.read_only, s.one, s.clearable) = (true, Some(1), true));
    u.type_text("k");
    u.key(Key::ArrowRight);
    u.key(Key::ArrowLeft);
    u.key(Key::Delete);
    let at = clear(&u).unwrap().center();
    u.click_at(at);
    assert_eq!(u.state().one, Some(1));
    assert!(u.state().log.is_empty());
    // Typing in the open list still finds.
    let mut u = opened(|s| s.read_only = true);
    u.type_text("k");
    assert_eq!((u.state().highlighted, u.state().one), (Some(6), None));
}

#[test]
fn a_read_only_choice_never_shows_as_changed_not_even_for_a_frame() {
    let mut u = opened(|s| (s.read_only, s.multiple, s.many) = (true, true, Selection::from_keys([1])));
    let at = option(&u, "Kiwi");
    for events in [
        vec![press(Key::Space)],
        vec![Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND }],
        vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }],
        vec![Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }],
        vec![],
    ] {
        u.harness().input_mut().events.extend(events);
        for _ in 0..3 {
            u.harness().step();
            assert_eq!(u.state().selected_seen, [1]);
        }
    }
    assert_eq!(many(&u), [1]);
}

// --- The clear button -------------------------------------------------------------------------

#[test]
fn zag_the_clear_button_empties_it_and_keeps_the_focus() {
    for how in ["mouse", "touch", "screen reader"] {
        for multiple in [false, true] {
            let mut u = user(|s| (s.clearable, s.multiple) = (true, multiple));
            assert!(clear(&u).is_none(), "nothing to clear");
            (u.state_mut().one, u.state_mut().many) = (Some(1), Selection::from_keys([1, 3]));
            u.settle();
            let at = clear(&u).expect("something to clear").center();
            match how {
                "mouse" => u.click_at(at),
                "touch" => u.tap_at(at),
                _ => u.at("Clear", Action::Click),
            }
            let empty = if multiple { u.state().many.is_empty() } else { u.state().one.is_none() };
            assert!(empty && !u.state().open, "{how} {multiple}: {:?}", u.state().log);
            assert!(on_the_trigger(&u), "{how} {multiple}");
            assert_eq!(u.state().log.len(), 1);
            assert!(u.state().log[0].ends_with("cleared"));
            assert!(clear(&u).is_none());
        }
    }
}

#[test]
fn delete_and_backspace_clear_the_closed_trigger() {
    for key in [Key::Delete, Key::Backspace] {
        let mut u = on_trigger(|s| (s.clearable, s.one) = (true, Some(1)));
        u.state_mut().left.clear();
        u.key(key);
        assert_eq!((u.state().one, u.state().open), (None, false));
        assert_eq!(u.state().log, ["changed Keyboard cleared"]);
        assert!(!u.state().left.contains(&key), "it was the select's");
        // Nothing left to clear, or no clear button: the key is the app's.
        u.key(key);
        assert!(u.state().left.contains(&key));
        let mut u = on_trigger(|s| s.one = Some(1));
        u.key(key);
        assert_eq!(u.state().one, Some(1));
        assert!(u.state().left.contains(&key));
    }
}

#[test]
fn base_ui_clearing_keeps_an_open_list_open() {
    let mut u = opened(|s| (s.clearable, s.multiple, s.many) = (true, true, Selection::from_keys([1, 3])));
    let at = clear(&u).unwrap().center();
    u.click_at(at);
    assert!(u.state().open && u.state().many.is_empty());
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!(many(&u), [3], "the keys are still the list's");
}

#[test]
fn a_disabled_select_can_not_be_cleared() {
    let mut u = user(|s| (s.clearable, s.one, s.disabled) = (true, Some(1), true));
    let at = clear(&u).unwrap().center();
    u.click_at(at);
    u.at("Clear", Action::Click);
    assert_eq!(u.state().one, Some(1));
    assert!(u.get_by_role_and_label(Role::Button, "Clear").accesskit_node().is_disabled());
}

// --- Closed trigger ---------------------------------------------------------------------------

#[test]
fn react_aria_left_and_right_choose_on_the_closed_trigger() {
    let mut u = on_trigger(|_| ());
    u.key(Key::ArrowRight);
    assert_eq!(u.state().one, Some(0), "nothing chosen: the first");
    u.key(Key::ArrowRight);
    u.key(Key::ArrowRight);
    assert_eq!(u.state().one, Some(3), "past the disabled one");
    u.key(Key::ArrowLeft);
    assert_eq!(u.state().one, Some(1));
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowLeft);
    assert_eq!((u.state().one, u.state().open), (Some(0), false), "no way round");
    assert_eq!(u.state().log.len(), 5, "the end changes nothing: {:?}", u.state().log);
    let mut u = on_trigger(|s| s.multiple = true);
    u.key(Key::ArrowRight);
    assert!(u.state().many.is_empty() && !u.state().open);
}

#[test]
fn left_and_right_in_a_toolbar_are_the_toolbars() {
    let mut u = user(|s| (s.toolbar, s.one) = (true, Some(1)));
    u.tab_to("Fruit");
    u.key(Key::ArrowRight);
    assert_eq!((u.focused().as_deref(), u.state().one), (Some("Next"), Some(1)));
}

#[test]
fn react_aria_the_same_letter_cycles_and_passes_disabled_options() {
    let mut u = on_trigger(|_| ());
    let mut seen = vec![];
    for _ in 0..4 {
        u.type_text("b");
        seen.push(u.state().one);
    }
    assert_eq!(seen, [Some(1), Some(4), Some(1), Some(4)]);
    // The only match is disabled: nothing.
    let mut u = on_trigger(|s| s.one = Some(0));
    u.type_text("blu");
    assert_ne!(u.state().one, Some(2));
}

#[test]
fn base_ui_a_reset_or_a_return_starts_a_new_search() {
    let mut u = on_trigger(|_| ());
    u.type_text("b");
    u.state_mut().one = None;
    u.type_text("b");
    assert_eq!(u.state().one, Some(1), "from the first match");
    u.tab();
    u.shift_tab();
    u.type_text("k");
    assert_eq!(u.state().one, Some(6), "not \"bbk\"");
}

#[test]
fn zag_typing_cycles_in_the_order_of_the_groups() {
    let mut u = on_trigger(|s| {
        s.items = Collection::with_sections([
            ("Red".to_owned(), vec![Item::new(0, "Cherry"), Item::new(1, "Currant")]),
            ("Green".to_owned(), vec![Item::new(2, "Kiwi"), Item::new(3, "Cucumber")]),
        ]);
    });
    let mut seen = vec![];
    for _ in 0..4 {
        u.type_text("c");
        seen.push(u.state().one.unwrap());
    }
    assert_eq!(seen, [0, 1, 3, 0]);
    u.key(Key::Enter);
    let mut walked = vec![];
    for _ in 0..4 {
        walked.push(u.state().highlighted.unwrap());
        u.key(Key::ArrowDown);
    }
    assert_eq!(walked, [0, 1, 2, 3], "headings are no stops");
}

// --- Loading ----------------------------------------------------------------------------------

#[test]
fn ariakit_it_opens_while_loading_and_presents_what_arrives() {
    for search in [false, true] {
        let mut u = on_trigger(|s| (s.items, s.loading, s.one, s.search) = (Collection::new(vec![]), true, Some(3), search));
        u.spoken();
        u.key(Key::Enter);
        assert!(u.state().open);
        assert_eq!(u.state().empty.as_deref(), Some("Loading…"));
        assert!(u.spoken().iter().any(|l| l.contains("Loading…")));
        u.key(Key::Enter);
        assert_eq!((u.state().one, u.state().open), (Some(3), true), "nothing to choose yet");
        (u.state_mut().items, u.state_mut().loading) = (fruit(), false);
        u.settle();
        assert_eq!((u.state().empty.as_deref(), u.state().highlighted), (None, Some(3)), "on the chosen one");
        assert!(u.spoken().iter().any(|l| l.contains("7 options")), "how many there are");
        u.key(Key::ArrowDown);
        u.key(Key::Enter);
        assert_eq!((u.state().one, u.state().open), (Some(4), false));
        assert!(on_the_trigger(&u));
    }
}

#[test]
fn a_loading_list_can_be_left() {
    for (key, focus) in [(Key::Escape, "Fruit"), (Key::Tab, "After")] {
        let mut u = opened(|s| (s.items, s.loading) = (Collection::new(vec![]), true));
        u.key(key);
        assert_eq!((u.state().open, u.focused().as_deref()), (false, Some(focus)));
    }
    // More is loading, and the list has options: they can be chosen.
    let mut u = opened(|s| s.loading = true);
    assert!(u.get_by_role(Role::ListBox).accesskit_node().data().is_busy());
    u.key(Key::Enter);
    assert_eq!((u.state().one, u.state().open), (Some(0), false));
    // Loading ended with nothing: it closes, as there is nothing to choose from.
    let mut u = opened(|s| (s.items, s.loading) = (Collection::new(vec![]), true));
    u.state_mut().loading = false;
    u.settle();
    assert!(!u.state().open);
}

// --- The app's own search ---------------------------------------------------------------------

#[test]
fn base_ui_the_app_answers_the_search_and_the_choice_keeps_its_name() {
    let mut u = opened(|s| (s.search, s.given, s.items) = (true, true, cities(0..5)));
    u.type_text("2");
    assert_eq!(u.state().query, "2");
    assert_eq!(u.query_all_by_role(Role::ListBoxOption).count(), 5, "it doesn't filter itself");
    u.state_mut().items = cities(20..25);
    u.settle();
    assert_eq!(u.state().highlighted, Some(20), "the first of the answer");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((u.state().one, u.state().open), (Some(21), false));
    u.state_mut().items = cities(0..5);
    u.settle();
    assert_eq!((u.state().look.text.as_str(), u.state().look.placeholder), ("City 21", false));
    assert_eq!(u.get_by_role(Role::ComboBox).accesskit_node().value().as_deref(), Some("City 21"));
    assert_eq!(u.state().query, "", "closing empties the search");
}

#[test]
fn an_answer_in_another_order_starts_at_its_own_first() {
    let mut u = opened(|s| (s.search, s.given, s.items) = (true, true, cities(0..5)));
    u.type_text("c");
    assert_eq!(u.state().highlighted, Some(0));
    u.state_mut().items = Collection::new([7, 0, 3].map(|i| Item::new(i, format!("City {i}"))).to_vec());
    u.settle();
    assert_eq!(u.state().highlighted, Some(7), "though the old first is still there");
    // One the user went to stays.
    u.key(Key::ArrowDown);
    u.state_mut().items = Collection::new([3, 9, 0].map(|i| Item::new(i, format!("City {i}"))).to_vec());
    u.settle();
    assert_eq!(u.state().highlighted, Some(0));
}

#[test]
fn names_of_what_was_chosen_before_come_from_the_app() {
    let mut u = user(|s| (s.search, s.given, s.multiple, s.many) = (true, true, true, Selection::from_keys([90, 1])));
    assert_eq!(u.state().look.text, "Banana");
    u.state_mut().known = vec![Item::new(90, "Melon")];
    u.settle();
    assert!(u.state().look.text.contains("Melon") && u.state().look.text.contains("Banana"), "{}", u.state().look.text);
    assert_eq!(u.state().look.count, 2);
    u.state_mut().many = Selection::from_keys([1]);
    u.settle();
    assert_eq!(u.state().look.text, "Banana");
}

#[test]
fn an_answer_that_is_late_is_never_chosen_from_unseen() {
    // Typed and Enter in one frame: the options still answer the text before.
    let mut u = opened(|s| (s.search, s.given) = (true, true));
    u.harness().input_mut().events.extend([Event::Text("c".into()), press(Key::Enter)]);
    u.harness().step();
    assert_eq!((u.state().one, u.state().query.as_str()), (None, "c"));
    u.state_mut().items = Collection::new(vec![Item::new(3, "Cherry")]);
    u.settle();
    assert_eq!((u.state().one, u.state().open), (Some(3), false), "Enter took the answer");
    // The app says it is loading: Enter, Alt+Up and Tab don't choose from the old ones.
    for (mods, key) in [(Modifiers::NONE, Key::Enter), (Modifiers::ALT, Key::ArrowUp), (Modifiers::NONE, Key::Tab)] {
        let mut u = opened(|s| (s.search, s.given) = (true, true));
        u.type_text("k");
        u.state_mut().loading = true;
        u.settle();
        u.chord(mods, key);
        assert_eq!(u.state().one, None, "{key:?}");
    }
}

#[test]
fn an_empty_answer_says_so_and_the_next_one_starts_at_its_first() {
    let mut u = opened(|s| (s.search, s.given) = (true, true));
    u.type_text("x");
    u.spoken();
    u.state_mut().items = Collection::new(vec![]);
    u.settle();
    assert_eq!((u.state().open, u.state().empty.as_deref()), (true, Some("No results.")));
    assert!(!u.spoken().is_empty());
    u.state_mut().items = cities(3..9);
    u.settle();
    assert_eq!(u.state().highlighted, Some(3));
}

#[test]
fn choosing_several_from_answers_stays_at_the_option_when_the_whole_list_is_back() {
    let mut u = opened(|s| (s.search, s.given, s.multiple, s.items, s.rows) = (true, true, true, cities(0..60), 5.0));
    u.type_text("4");
    u.state_mut().items = cities(40..45);
    u.settle();
    u.key(Key::Enter);
    assert_eq!((u.state().query.as_str(), u.state().open), ("", true));
    u.state_mut().items = cities(0..60);
    u.settle();
    assert_eq!(u.state().highlighted, Some(40));
    let list = u.get_by_role(Role::ListBox).rect();
    assert!(list.expand(0.5).contains_rect(u.get_by_role_and_label(Role::ListBoxOption, "City 40").rect()), "in view");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!(many(&u), [40, 41]);
}

// --- What the app is told, and open -----------------------------------------------------------

#[test]
fn base_ui_the_app_can_open_and_close_it() {
    let mut u = user(|s| (s.bind, s.one) = (true, Some(3)));
    u.state_mut().open = true;
    u.settle();
    assert_eq!(u.state().highlighted, Some(3));
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((u.state().one, u.state().open), (Some(4), false), "it writes that it closed");
    u.key(Key::Enter);
    assert!(u.state().open);
    u.state_mut().open = false;
    u.settle();
    assert!(u.query_by_role(Role::ListBox).is_none() && on_the_trigger(&u));
    // From elsewhere: the keys are its own at once.
    let mut u = user(|s| (s.bind, s.one) = (true, Some(3)));
    u.tab_to("After");
    u.state_mut().open = true;
    u.settle();
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((u.state().one, u.state().open), (Some(4), false));
    // Open from the start; and not without options.
    let mut u = user(|s| (s.bind, s.open) = (true, true));
    assert!(u.query_by_role(Role::ListBox).is_some());
    u.key(Key::Escape);
    assert!(!u.state().open);
    let u = user(|s| (s.bind, s.open, s.items) = (true, true, Collection::new(vec![])));
    assert!(!u.state().open);
}

#[test]
fn base_ui_the_app_knows_the_current_option_and_the_side() {
    let mut u = on_trigger(|_| ());
    assert_eq!((u.state().highlighted, u.state().look.side), (None, None));
    u.key(Key::ArrowDown);
    assert_eq!((u.state().highlighted, u.state().look.side), (Some(0), Some(Side::Bottom)));
    u.type_text("k");
    assert_eq!(u.state().highlighted, Some(6));
    for (name, key) in [("Cherry", None), ("Grape", Some(5))] {
        // The first move has nothing to have moved from.
        let at = option(&u, name);
        u.hover_at(at);
        assert!(key.is_none() || u.state().highlighted == key);
    }
    u.key(Key::Escape);
    assert_eq!((u.state().highlighted, u.state().look.side), (None, None));
    u.key(Key::Enter);
    u.key(Key::Enter);
    assert!(!u.state().open && !u.state().slipped, "not on any frame after closing");
    let u = opened(|s| s.top = 300.0);
    assert_eq!(u.state().look.side, Some(Side::Top));
}

#[test]
fn react_spectrum_focus_can_be_asked_for() {
    let mut u = user(|s| s.ask_focus = true);
    u.settle();
    assert!(on_the_trigger(&u) && !u.state().open);
    u.key(Key::ArrowDown);
    assert!(u.state().open);
}

// --- Opening in view --------------------------------------------------------------------------

#[test]
fn ariakit_the_chosen_option_opens_in_the_middle() {
    for search in [false, true] {
        let mut u = opened(|s| (s.items, s.one, s.rows, s.search) = (cities(0..100), Some(50), 5.0, search));
        let list = u.get_by_role(Role::ListBox).rect();
        let row = u.get_by_role_and_label(Role::ListBoxOption, "City 50").rect();
        assert!((row.center().y - list.center().y).abs() < 1.0, "{row} in {list}");
        // From there it moves only as far as it must.
        u.key(Key::ArrowDown);
        assert_eq!(u.get_by_role_and_label(Role::ListBoxOption, "City 50").rect(), row);
    }
    for (one, first) in [(1, "City 0"), (99, "City 95")] {
        let u = opened(|s| (s.items, s.one, s.rows) = (cities(0..100), Some(one), 5.0));
        let list = u.get_by_role(Role::ListBox).rect();
        let row = u.get_by_role_and_label(Role::ListBoxOption, first).rect();
        assert!((row.top() - list.top()).abs() < 1.0, "{first}: no empty space at the ends");
    }
}

// --- Several ----------------------------------------------------------------------------------

#[test]
fn react_aria_shift_extends_a_range() {
    let mut u = opened(|s| (s.multiple, s.items) = (true, cities(0..8)));
    let (a, b) = (option(&u, "City 1"), option(&u, "City 4"));
    u.click_at(a);
    u.harness().event_modifiers(Event::PointerMoved(b), Modifiers::SHIFT);
    for pressed in [true, false] {
        u.harness().event_modifiers(Event::PointerButton { pos: b, button: PointerButton::Primary, pressed, modifiers: Modifiers::SHIFT }, Modifiers::SHIFT);
        u.settle();
    }
    assert_eq!(many(&u), [1, 2, 3, 4]);
    let mut u = opened(|s| (s.multiple, s.items) = (true, cities(0..8)));
    u.key(Key::Space);
    u.chord(Modifiers::SHIFT, Key::ArrowDown);
    u.chord(Modifiers::SHIFT, Key::ArrowDown);
    assert_eq!(many(&u), [0, 1, 2]);
    assert!(u.state().open);
}

// --- Inside other layers, windows and presses -------------------------------------------------

#[test]
fn base_ui_in_a_popover_escape_closes_the_list_first_and_a_press_outside_closes_both() {
    let outside = egui::pos2(450.0, 400.0);
    let mut u = user(|s| s.popover = true);
    let at = trigger(&u).center();
    u.click_at(at);
    u.key(Key::Escape);
    assert_eq!(u.state().log, [format!("dismissed {:?}", DismissReason::Escape)]);
    assert_eq!((u.state().open, u.state().outside), (false, 0));
    u.key(Key::Escape);
    assert_eq!(u.state().outside, 1, "then the popover");
    let mut u = user(|s| s.popover = true);
    let at = trigger(&u).center();
    u.click_at(at);
    u.click_at(outside);
    assert_eq!(u.state().outside, 1);
    // Choosing leaves the popover alone.
    let mut u = user(|s| s.popover = true);
    let at = trigger(&u).center();
    u.click_at(at);
    let at = option(&u, "Kiwi");
    u.click_at(at);
    assert_eq!((u.state().one, u.state().outside), (Some(6), 0));
    u.click_at(outside);
    assert_eq!(u.state().outside, 1, "one press is enough");
}

#[test]
fn react_spectrum_another_window_does_not_close_it() {
    let mut u = opened(|_| ());
    u.blur_window();
    assert!(u.state().open);
    u.focus_window();
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!(u.state().one, Some(1));
}

#[test]
fn base_ui_a_press_that_slips_a_little_keeps_it_open() {
    for (off, open) in [(4.0, true), (30.0, false)] {
        let mut u = user(|_| ());
        let r = trigger(&u);
        u.press_at(r.center(), PointerButton::Primary);
        let at = egui::pos2(r.right() + off, r.center().y);
        u.hover_at(at);
        u.release_at(at, PointerButton::Primary);
        assert_eq!(u.state().open, open, "{off} pt off");
    }
}

#[test]
fn how_an_option_was_chosen_is_told_for_the_clear_button_too() {
    let mut u = user(|s| (s.clearable, s.one) = (true, Some(1)));
    let at = clear(&u).unwrap().center();
    u.click_at(at);
    assert_eq!(u.state().log, [format!("changed {:?} cleared", PointerType::Mouse)]);
}

#[test]
fn base_ui_a_release_belongs_to_the_press_that_opened_it() {
    let mut u = user(|_| ());
    let at = trigger(&u).center();
    u.press_at(at, PointerButton::Primary);
    u.key(Key::Escape);
    u.key(Key::ArrowDown);
    assert!(u.state().open, "opened again by key, the button still down");
    let far = egui::pos2(450.0, 400.0);
    u.hover_at(far);
    u.release_at(far, PointerButton::Primary);
    assert!(u.state().open, "the old press has no say any more");
}

#[test]
fn base_ui_a_press_in_the_popup_beside_the_list_closes_nothing() {
    let mut u = opened(|s| (s.search, s.given, s.items) = (true, true, Collection::new(vec![])));
    let field = u.get_by_role(Role::SearchInput).rect();
    u.click_at(field.center());
    u.click_at(field.center() + egui::vec2(0.0, field.height()));
    assert!(u.state().open);
}

#[test]
fn base_ui_several_start_at_the_first_chosen_and_an_unchosen_one_stays_current() {
    let mut u = opened(|s| (s.multiple, s.many) = (true, Selection::from_keys([5, 1, 3])));
    assert_eq!(u.state().highlighted, Some(1), "in the order of the list, not of choosing");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((many(&u), u.state().highlighted), (vec![1, 5], Some(3)));
    u.key(Key::ArrowDown);
    assert_eq!(u.state().highlighted, Some(4), "on from there");
}

#[test]
fn base_ui_a_value_set_by_the_app_shows_at_once() {
    let mut u = opened(|_| ());
    u.state_mut().one = Some(3);
    u.settle();
    assert_eq!((u.state().look.text.as_str(), u.state().selected_seen.as_slice()), ("Cherry", &[3][..]));
    assert!(u.state().open && u.state().log.is_empty(), "no change to tell of");
    // The options in another order: the same one is chosen.
    let mut turned: Vec<_> = fruit().items().to_vec();
    turned.reverse();
    u.state_mut().items = Collection::new(turned);
    u.settle();
    assert_eq!((u.state().look.text.as_str(), u.state().one), ("Cherry", Some(3)));
    u.key(Key::Escape);
    u.key(Key::Enter);
    assert_eq!(u.state().highlighted, Some(3));
}

#[test]
fn ariakit_it_stays_open_when_the_window_changes_size() {
    let mut u = opened(|_| ());
    u.harness().set_size(egui::vec2(420.0, 360.0));
    u.settle();
    assert!(u.state().open);
    u.key(Key::ArrowDown);
    assert_eq!(u.state().highlighted, Some(1));
}

#[test]
fn base_ui_focus_on_the_trigger_of_an_open_list_keeps_it_open() {
    let mut u = opened(|_| ());
    u.at("Fruit", Action::Focus);
    assert!(u.state().open);
    u.key(Key::ArrowDown);
    assert_eq!(u.state().highlighted, Some(1));
}

#[test]
fn base_ui_a_click_after_a_search_that_ends_in_a_space_chooses() {
    let mut u = opened(|s| s.items = cities(0..8));
    u.type_text("city ");
    let at = option(&u, "City 5");
    u.click_at(at);
    assert_eq!((u.state().one, u.state().open), (Some(5), false));
}

#[test]
fn zag_the_open_list_can_go_round() {
    for (wrap, to) in [(false, 6), (true, 0)] {
        let mut u = opened(|s| (s.wrap, s.one) = (wrap, Some(6)));
        u.key(Key::ArrowDown);
        assert_eq!(u.state().highlighted, Some(to));
    }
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

#[test]
fn random_input_keeps_every_promise() {
    let keys = [
        Key::ArrowDown,
        Key::ArrowUp,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::Home,
        Key::End,
        Key::Space,
        Key::Enter,
        Key::Escape,
        Key::Tab,
        Key::Delete,
        Key::Backspace,
        Key::A,
    ];
    let mods = [Modifiers::NONE, Modifiers::NONE, Modifiers::SHIFT, Modifiers::COMMAND, Modifiers::ALT];
    let (mut opened, mut changed, mut locked) = (0, 0, 0);
    for seed in 1..=32u64 {
        let mut r = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let bit = |n: u64| (seed >> n) & 1 == 1;
        let mut u = user(|s| {
            (s.multiple, s.search, s.clearable, s.bind) = (bit(0), bit(1), bit(2), bit(3));
            s.given = bit(1) && bit(4);
            s.items = cities(0..12);
        });
        for step in 0..80 {
            let what = format!("seed {seed} step {step}");
            let at = egui::pos2(r.next(200) as f32, r.next(260) as f32);
            u.state_mut().log.clear();
            let was = (u.state().one, many_all(&u));
            let read_only = u.state().read_only;
            match r.next(14) {
                0..=4 => u.chord(mods[r.next(mods.len())], keys[r.next(keys.len())]),
                5 => u.click_at(at),
                6 => u.tap_at(at),
                7..=8 => u.type_text(["c", "city 1", "2", " ", "zz"][r.next(5)]),
                9 => u.click_at(trigger(&u).center()),
                10 => u.tab_to("Fruit"),
                11 => u.state_mut().read_only = r.next(4) == 0,
                12 => u.state_mut().loading ^= true,
                _ => {
                    if bit(3) {
                        u.state_mut().open ^= true;
                    }
                }
            }
            if u.state().given {
                let from = u.state().query.len() * 10;
                u.state_mut().items = if from > 40 { cities(0..0) } else { cities(from..from + 12) };
            }
            u.settle();
            let s = u.state();
            let now = (s.one, many_all(&u));
            let told = s.log.iter().any(|l| l.starts_with("changed"));
            if read_only {
                assert!(now == was && !told, "{what}: read-only changed: {:?}", s.log);
                locked += 1;
            }
            assert!(told || now == was, "{what}: a change nobody was told of");
            let shown = u.query_by_role(if s.search { Role::Dialog } else { Role::ListBox }).is_some();
            assert!(!shown || s.open, "{what}: shown but said to be closed");
            if !s.open {
                assert!(s.highlighted.is_none() && s.query.is_empty() && s.look.side.is_none(), "{what}");
            }
            opened += usize::from(s.open);
            changed += usize::from(told);
        }
        u.state_mut().loading = false;
        u.settle();
        u.key(Key::Escape);
        assert!(!u.state().open, "seed {seed}");
    }
    assert!(opened > 300 && changed > 100 && locked > 300, "too little happened: {opened} {changed} {locked}");
}

/// Every chosen key, also of options that aren't there now.
fn many_all(u: &U) -> Vec<usize> {
    (0..60).filter(|k| u.state().many.is_selected(&u.state().items, &SelectionConfig::MULTIPLE, k)).collect()
}
