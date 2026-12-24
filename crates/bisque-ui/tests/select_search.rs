//! Select with a search field in its popup: cases ported from Base UI's Combobox with its input in
//! the popup (`ComboboxRoot`, `ComboboxPopup`, `ComboboxTrigger` tests), plus battle, stress and
//! layout tests.

use bisque_test::{assert_snapshot, User};
use bisque_ui::core::{Collection, Selection, SelectionConfig};
use bisque_ui::{Item, Select, SelectState};
use egui::accesskit::{Action, HasPopup, Role};
use egui::{Event, ImeEvent, Key, Modifiers, PointerButton, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

const FRUIT: [&str; 6] = ["Apple", "Banana", "Blueberry", "Cherry", "Crème", "Kiwi"];

struct S {
    items: Collection<usize>,
    multiple: bool,
    keep_open: Option<bool>,
    starts_with: bool,
    one: Option<usize>,
    many: Selection<usize>,
    log: Vec<String>,
    look: SelectState,
    /// Space above the trigger.
    top: f32,
    field: Option<Rect>,
    empty: Option<String>,
    /// Keys that reached the app.
    left: Vec<Key>,
}

fn state() -> S {
    S {
        items: Collection::new(FRUIT.iter().enumerate().map(|(i, f)| Item::new(i, *f).disabled(*f == "Blueberry")).collect()),
        multiple: false,
        keep_open: None,
        starts_with: false,
        one: None,
        many: Selection::new(),
        log: vec![],
        look: SelectState::default(),
        top: 0.0,
        field: None,
        empty: None,
        left: vec![],
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    ui.add_space(s.top);
    bisque_ui::Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let S { items, multiple, keep_open, starts_with, one, many, log, look, field, empty, .. } = s;
    (*field, *empty) = (None, None);
    let mut select = if *multiple { Select::multiple("Fruit", items, many) } else { Select::single("Fruit", items, one) };
    select = select.placeholder("Pick one").rows(20.0, 200.0);
    if let Some(k) = *keep_open {
        select = select.keep_open(k);
    }
    if *starts_with {
        select = select.filter(&|label, query| label.to_lowercase().starts_with(&query.to_lowercase()));
    }
    let out = select
        .search(|ui, edit| {
            let r = ui.add(edit.hint_text("Find"));
            *field = Some(r.rect);
            r
        })
        .no_match(|ui, text| {
            *empty = Some(text.to_owned());
            ui.label(text);
        })
        .show(
            ui,
            |ui, st| {
                *look = st.clone();
                ui.set_min_size(egui::vec2(140.0, 24.0));
                ui.label(&st.text);
            },
            |ui, item, _| {
                ui.label(&item.label);
            },
        );
    log.extend(out.changed.map(|how| format!("changed {how:?}")));
    log.extend(out.dismissed.map(|why| format!("dismissed {why:?}")));
    s.left.extend(
        ui.input(|i| i.events.iter().filter_map(|e| if let Event::Key { key, pressed: true, .. } = e { Some(*key) } else { None }).collect::<Vec<_>>()),
    );
    ui.add_space(300.0);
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

/// Open, with the focus in the field.
fn opened(change: impl FnOnce(&mut S)) -> U {
    let mut u = on_trigger(change);
    u.key(Key::Enter);
    assert!(in_field(&u));
    u
}

fn numbered(n: usize) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, format!("Row {i}"))).collect())
}

fn is_open(u: &U) -> bool {
    u.query_by_role(Role::Dialog).is_some()
}

fn in_field(u: &U) -> bool {
    u.focused_role() == Some(Role::SearchInput)
}

fn on_the_trigger(u: &U) -> bool {
    u.focused_role() == Some(Role::ComboBox)
}

fn query(u: &U) -> String {
    u.get_by_role(Role::SearchInput).accesskit_node().value().unwrap_or_default()
}

fn active(u: &U) -> Option<String> {
    u.get_by_role(Role::SearchInput).accesskit_node().active_descendant()?.label()
}

fn options(u: &U) -> Vec<String> {
    u.query_all_by_role(Role::ListBoxOption).filter_map(|n| n.accesskit_node().label()).collect()
}

fn option(u: &U, name: &str) -> egui::Pos2 {
    u.get_by_role_and_label(Role::ListBoxOption, name).rect().center()
}

fn trigger(u: &U) -> Rect {
    u.get_by_role(Role::ComboBox).rect()
}

fn many(u: &U) -> Vec<usize> {
    u.state().many.keys_in_order(&u.state().items, &SelectionConfig::MULTIPLE).copied().collect()
}

fn press(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

fn let_go(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE }
}

// --- semantics and focus --------------------------------------------------------------------

#[test]
fn base_ui_the_popup_is_a_dialog_the_trigger_controls() {
    let mut u = on_trigger(|s| s.one = Some(1));
    let t = u.get_by_role(Role::ComboBox).accesskit_node();
    assert_eq!((t.data().has_popup(), t.value().as_deref()), (Some(HasPopup::Dialog), Some("Banana")));
    assert!(t.data().controls().is_empty());
    u.key(Key::Enter);
    let dialog = u.get_by_role(Role::Dialog).accesskit_node();
    assert_eq!(dialog.label().as_deref(), Some("Fruit"));
    let t = u.get_by_role(Role::ComboBox).accesskit_node();
    assert_eq!(t.data().controls(), [dialog.locate().0]);
    let f = u.get_by_role(Role::SearchInput).accesskit_node();
    assert_eq!((f.label().as_deref(), f.value().as_deref()), (Some("Search"), Some("")));
    assert_eq!(f.data().controls(), [u.get_by_role(Role::ListBox).accesskit_node().locate().0]);
    assert_snapshot!("tree_select_search_open", bisque_test::tree(&u.root().accesskit_node()));
}

#[test]
fn base_ui_it_opens_with_an_empty_field_on_the_first_chosen_option() {
    let mut u = opened(|s| s.one = Some(3));
    assert_eq!((query(&u).as_str(), active(&u).as_deref()), ("", Some("Cherry")));
    assert_eq!(options(&u).len(), 6);
    u.key(Key::Escape);
    let u = opened(|s| (s.multiple, s.many) = (true, Selection::from_keys([1, 4])));
    assert_eq!((query(&u).as_str(), active(&u).as_deref()), ("", Some("Banana")));
}

#[test]
fn base_ui_a_mouse_opens_it_with_the_field_focused_and_closes_it_onto_the_trigger() {
    let mut u = user(|_| {});
    let at = trigger(&u).center();
    u.click_at(at);
    assert!(is_open(&u) && in_field(&u));
    u.click_at(at);
    assert!(!is_open(&u) && on_the_trigger(&u));
}

#[test]
fn base_ui_a_finger_opens_it_without_the_on_screen_keyboard() {
    let mut u = user(|s| s.multiple = true);
    let at = trigger(&u).center();
    u.tap_at(at);
    assert!(is_open(&u) && !in_field(&u));
    let at = option(&u, "Cherry");
    u.tap_at(at);
    assert_eq!(many(&u), [3]);
    assert!(is_open(&u) && !in_field(&u), "choosing brings none up either");
    // A key says that there is a keyboard, and isn't lost.
    u.type_text("ki");
    assert!(in_field(&u));
    assert_eq!((query(&u).as_str(), options(&u)), ("ki", vec!["Kiwi".to_owned()]));
    // Tapping the field focuses it.
    let mut u = user(|_| {});
    let at = trigger(&u).center();
    u.tap_at(at);
    let at = u.state().field.unwrap().center();
    u.tap_at(at);
    assert!(is_open(&u) && in_field(&u));
}

// --- searching ------------------------------------------------------------------------------

#[test]
fn typing_leaves_the_matching_options_the_first_of_them_current() {
    let mut u = opened(|s| s.one = Some(5));
    u.type_text("b");
    assert_eq!((options(&u), active(&u).as_deref()), (vec!["Banana".to_owned(), "Blueberry".to_owned()], Some("Banana")));
    assert_eq!(u.state().one, Some(5), "searching chooses nothing");
    u.key(Key::Backspace);
    assert_eq!((options(&u).len(), active(&u).as_deref()), (6, Some("Kiwi")), "back on the chosen one");
    u.type_text("CREME");
    assert_eq!((options(&u), active(&u).as_deref()), (vec!["Crème".to_owned()], Some("Crème")));
    u.key(Key::Enter);
    assert_eq!((u.state().one, is_open(&u), on_the_trigger(&u)), (Some(4), false, true));
}

#[test]
fn base_ui_choosing_closes_and_the_next_search_starts_empty() {
    let mut u = opened(|_| {});
    u.type_text("che");
    u.key(Key::Enter);
    assert_eq!((u.state().one, is_open(&u), on_the_trigger(&u)), (Some(3), false, true));
    assert_eq!((u.state().look.text.as_str(), u.state().log.as_slice()), ("Cherry", &["changed Keyboard".to_owned()][..]));
    u.key(Key::Enter);
    assert_eq!((query(&u).as_str(), options(&u).len(), active(&u).as_deref()), ("", 6, Some("Cherry")));
}

#[test]
fn base_ui_escape_drops_the_search_and_keeps_the_choice() {
    let mut u = opened(|s| s.one = Some(1));
    u.type_text("che");
    u.key(Key::Escape);
    assert_eq!((u.state().one, is_open(&u), on_the_trigger(&u)), (Some(1), false, true));
    assert_eq!(u.state().log, ["dismissed Escape"]);
    u.key(Key::Enter);
    assert_eq!((query(&u).as_str(), active(&u).as_deref()), ("", Some("Banana")));
}

#[test]
fn base_ui_several_choosing_empties_the_search_and_stays() {
    for mouse in [false, true] {
        let mut u = opened(|s| (s.multiple, s.many) = (true, Selection::from_keys([0])));
        u.type_text("che");
        if mouse {
            let at = option(&u, "Cherry");
            u.click_at(at);
        } else {
            u.key(Key::Enter);
        }
        assert_eq!(many(&u), [0, 3], "the hidden choice stays");
        assert!(is_open(&u) && in_field(&u));
        assert_eq!((query(&u).as_str(), options(&u).len(), active(&u).as_deref()), ("", 6, Some("Cherry")));
        // Typing goes on, and dropping one works the same.
        u.type_text("app");
        u.key(Key::Enter);
        assert_eq!(many(&u), [3]);
        u.key(Key::Escape);
        assert!(on_the_trigger(&u));
        u.key(Key::Enter);
        assert_eq!(active(&u).as_deref(), Some("Cherry"));
    }
}

#[test]
fn select_all_is_kept_apart_from_the_options_the_search_hides() {
    let mut u = opened(|s| (s.multiple, s.many) = (true, Selection::all()));
    u.type_text("che");
    u.key(Key::Enter);
    assert_eq!(many(&u), [0, 1, 4, 5], "all but the one dropped");
}

#[test]
fn an_open_single_select_goes_on_with_the_whole_list() {
    let mut u = opened(|s| s.keep_open = Some(true));
    u.type_text("ki");
    u.key(Key::Enter);
    assert_eq!((u.state().one, is_open(&u), query(&u).as_str(), options(&u).len()), (Some(5), true, "", 6));
}

#[test]
fn the_chosen_option_is_brought_into_view_when_the_whole_list_is_back() {
    let mut u = opened(|s| (s.multiple, s.items) = (true, numbered(500)));
    u.type_text("row 432");
    u.key(Key::Enter);
    let list = u.get_by_role(Role::ListBox).rect();
    let row = u.get_by_role_and_label(Role::ListBoxOption, "Row 432").rect();
    assert!(list.expand(0.5).contains_rect(row), "{row:?} in {list:?}");
    // The same when the search is deleted.
    u.type_text("7");
    u.key(Key::Backspace);
    let row = u.get_by_role_and_label(Role::ListBoxOption, "Row 432").rect();
    assert!(list.expand(0.5).contains_rect(row), "{row:?} in {list:?}");
}

#[test]
fn no_match_says_so_and_nothing_can_be_chosen() {
    let mut u = opened(|s| s.one = Some(1));
    u.spoken();
    u.type_text("zzz");
    assert_eq!((options(&u).len(), u.state().empty.as_deref()), (0, Some("No results.")));
    assert!(u.spoken().iter().any(|s| s.contains("No results")), "said too");
    for key in [Key::ArrowDown, Key::Enter, Key::PageUp] {
        u.key(key);
    }
    assert!(is_open(&u) && in_field(&u));
    assert_eq!(active(&u), None);
    u.tab();
    assert_eq!((u.state().one, is_open(&u), u.focused().as_deref()), (Some(1), false, Some("After")));
}

#[test]
fn the_number_of_matches_is_said() {
    let mut u = opened(|_| {});
    u.spoken();
    u.type_text("b");
    assert!(u.spoken().iter().any(|s| s.contains('2')));
}

#[test]
fn the_app_can_replace_the_filter() {
    let mut u = opened(|s| s.starts_with = true);
    u.type_text("erry");
    assert_eq!(options(&u).len(), 0);
    u.harness().key_press_modifiers(Modifiers::COMMAND, Key::A);
    u.type_text("k");
    assert_eq!(options(&u), ["Kiwi"]);
}

#[test]
fn sections_without_a_match_go() {
    let of = |r: std::ops::Range<usize>| r.map(|i| Item::new(i, FRUIT[i])).collect::<Vec<_>>();
    let mut u = opened(|s| s.items = Collection::with_sections([("First".to_owned(), of(0..3)), ("Last".to_owned(), of(3..6))]));
    assert_eq!(u.query_all_by_role(Role::Group).count(), 2);
    u.type_text("kiwi");
    let groups: Vec<_> = u.query_all_by_role(Role::Group).filter_map(|n| n.accesskit_node().label()).collect();
    assert_eq!((groups, options(&u)), (vec!["Last".to_owned()], vec!["Kiwi".to_owned()]));
}

// --- keys -----------------------------------------------------------------------------------

#[test]
fn the_field_keeps_the_keys_of_text_and_the_list_the_others() {
    let mut u = opened(|_| {});
    u.type_text("er");
    assert_eq!(options(&u), ["Blueberry", "Cherry"]);
    u.key(Key::Home);
    u.type_text("h");
    assert_eq!((query(&u).as_str(), active(&u).as_deref()), ("her", Some("Cherry")), "Home moves in the text");
    u.key(Key::End);
    u.type_text("r y");
    assert_eq!(query(&u), "herr y", "a space is text, and chooses nothing");
    assert_eq!((u.state().one, is_open(&u)), (None, true));
    let mut u = opened(|_| {});
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Cherry"), "the disabled one is skipped");
    u.key(Key::PageDown);
    assert_eq!(active(&u).as_deref(), Some("Kiwi"));
    u.key(Key::ArrowUp);
    u.chord(Modifiers::ALT, Key::ArrowUp);
    assert_eq!((u.state().one, is_open(&u)), (Some(4), false), "Alt+Up chooses");
    let reached = u.state().left.clone();
    assert!(!reached.iter().any(|k| [Key::ArrowDown, Key::ArrowUp, Key::PageDown].contains(k)), "{reached:?}");
}

#[test]
fn tab_chooses_the_current_option_and_moves_on() {
    let mut u = opened(|_| {});
    u.type_text("che");
    u.tab();
    assert_eq!((u.state().one, is_open(&u), u.focused().as_deref()), (Some(3), false, Some("After")));
    u.shift_tab();
    u.key(Key::Enter);
    u.type_text("ki");
    u.shift_tab();
    assert_eq!((u.state().one, is_open(&u), u.focused().as_deref()), (Some(5), false, Some("Before")));
}

#[test]
fn keys_that_come_faster_than_frames_all_count_and_in_order() {
    // Opening, searching, choosing: all in one frame.
    let mut u = on_trigger(|_| {});
    let text = |t: &str| Event::Text(t.into());
    u.harness().input_mut().events.extend([press(Key::ArrowDown), text("c"), text("h"), press(Key::Enter)]);
    u.settle();
    assert_eq!((u.state().one, is_open(&u)), (Some(3), false));
    // Text, a move and the choice in a frame of the open list; then text after a choice.
    let mut u = opened(|s| s.multiple = true);
    u.harness().input_mut().events.extend([
        text("e"),
        press(Key::ArrowDown),
        press(Key::Enter),
        let_go(Key::Enter),
        text("k"),
        press(Key::Enter),
        let_go(Key::Enter),
    ]);
    u.settle();
    assert_eq!(many(&u), [3, 5], "apple, then down past blueberry to cherry; then kiwi");
    assert_eq!(query(&u), "");
}

#[test]
fn base_ui_typing_on_the_closed_trigger_chooses() {
    let mut u = on_trigger(|_| {});
    u.type_text("ch");
    assert_eq!((u.state().one, is_open(&u)), (Some(3), false));
    u.key(Key::Enter);
    u.key(Key::Escape);
    u.frames(70);
    u.type_text("k");
    assert_eq!((u.state().one, is_open(&u)), (Some(5), false), "also after it was open");
}

#[test]
fn an_input_method_keeps_its_keys() {
    let mut u = opened(|s| s.items = Collection::new(["k", "ka", "i"].iter().enumerate().map(|(i, l)| Item::new(i, *l)).collect()));
    let ime = |text: &str| Event::Ime(ImeEvent::Preedit { text: text.into(), active_range_chars: None });
    u.harness().input_mut().events.push(ime("k"));
    u.settle();
    let before = active(&u);
    u.key(Key::ArrowDown);
    assert_eq!(active(&u), before, "the arrow is for the candidates");
    u.key(Key::Enter);
    assert_eq!((u.state().one, is_open(&u)), (None, true));
    u.key(Key::Escape);
    assert!(is_open(&u), "Escape ends the composition only");
    u.harness().input_mut().events.extend([Event::Ime(ImeEvent::Commit("ka".into())), press(Key::Enter), let_go(Key::Enter)]);
    u.settle();
    assert_eq!((u.state().one, query(&u).as_str(), options(&u)), (None, "ka", vec!["ka".to_owned()]));
    u.key(Key::Enter);
    assert_eq!(u.state().one, Some(1));
}

// --- pointer --------------------------------------------------------------------------------

#[test]
fn base_ui_press_drag_and_release_on_an_option_chooses_it() {
    let mut u = user(|_| {});
    let at = trigger(&u).center();
    u.press_at(at, PointerButton::Primary);
    assert!(is_open(&u));
    let to = option(&u, "Cherry");
    u.hover_at(to);
    u.release_at(to, PointerButton::Primary);
    assert_eq!((u.state().one, is_open(&u), on_the_trigger(&u)), (Some(3), false, true));
    // Let go on the field: it stays open.
    let mut u = user(|_| {});
    u.press_at(at, PointerButton::Primary);
    let to = u.state().field.unwrap().center();
    u.hover_at(to);
    u.release_at(to, PointerButton::Primary);
    assert!(is_open(&u) && in_field(&u));
}

#[test]
fn an_assistive_technology_can_do_all_of_it() {
    let mut u = user(|s| s.multiple = true);
    u.at("Fruit", Action::Expand);
    assert!(in_field(&u));
    u.at("Cherry", Action::Focus);
    assert_eq!(active(&u).as_deref(), Some("Cherry"));
    assert!(in_field(&u), "the focus stays in the field");
    u.at("Kiwi", Action::Click);
    assert_eq!(many(&u), [5]);
    u.at("Fruit", Action::Collapse);
    assert!(!is_open(&u));
}

// --- layout ---------------------------------------------------------------------------------

#[test]
fn the_field_does_not_move_while_the_list_gets_shorter() {
    // Below the trigger, and above it where there is no room below.
    for top in [0.0, 330.0] {
        let mut u = opened(|s| (s.top, s.items) = (top, numbered(40)));
        let field = u.state().field.unwrap();
        assert_eq!(field.top() > trigger(&u).top(), top == 0.0);
        for text in ["row 3", "9", "zzz"] {
            u.type_text(text);
            assert_eq!(u.state().field, Some(field), "top {top}, after {text:?}");
        }
        u.harness().key_press_modifiers(Modifiers::COMMAND, Key::A);
        u.key(Key::Backspace);
        assert_eq!((u.state().field, options(&u).len() > 5), (Some(field), true));
    }
}

#[test]
fn the_field_and_the_list_both_fit_in_a_low_window() {
    let u = {
        let mut s = state();
        s.items = numbered(100);
        let h = Harness::builder().with_size(egui::vec2(300.0, 160.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        u.tab_to("Fruit");
        u.key(Key::Enter);
        u
    };
    let window = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 160.0));
    let (field, list) = (u.state().field.unwrap(), u.get_by_role(Role::ListBox).rect());
    assert!(window.contains_rect(field) && window.contains_rect(list), "{field:?} {list:?}");
    assert!(field.bottom() <= list.top() + 0.5);
    assert!(field.top() >= trigger(&u).bottom(), "not over its own trigger: {field:?}");
}

// --- stress ---------------------------------------------------------------------------------

#[test]
fn speed_ten_thousand_options_are_searched_within_a_frame() {
    let mut u = opened(|s| s.items = numbered(10_000));
    let start = std::time::Instant::now();
    let mut frames = 0;
    for _ in 0..5 {
        for c in ["r", "o", "w", " ", "9"] {
            u.one_frame([Event::Text(c.into())]);
            frames += 1;
        }
        for _ in 0..5 {
            u.one_frame([press(Key::Backspace)]);
            frames += 1;
        }
    }
    let each = start.elapsed().as_secs_f64() * 1000.0 / f64::from(frames);
    println!("{each:.2} ms a frame");
    assert!(each < if cfg!(debug_assertions) { 200.0 } else { 16.0 }, "{each:.1} ms a frame");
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

/// The driver checks the accessibility tree after every step.
#[test]
fn a_storm_of_input_keeps_what_is_shown_and_chosen_right() {
    let keys = [Key::ArrowDown, Key::ArrowUp, Key::Home, Key::End, Key::PageDown, Key::Space, Key::Enter, Key::Escape, Key::A, Key::Tab, Key::Backspace];
    let mods = [Modifiers::NONE, Modifiers::NONE, Modifiers::SHIFT, Modifiers::COMMAND, Modifiers::ALT];
    let mut searched = 0;
    for seed in 1..=12u64 {
        let mut r = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let mut u = user(|s| s.multiple = seed % 2 == 0);
        for step in 0..120 {
            let what = format!("seed {seed} step {step}");
            let at = egui::pos2(r.next(200) as f32, r.next(260) as f32);
            let (before, was) = (u.state().log.len(), (u.state().one, many(&u)));
            let mut replaced = false;
            match r.next(12) {
                0..=3 => u.chord(mods[r.next(mods.len())], keys[r.next(keys.len())]),
                4 => u.click_at(at),
                5 => {
                    u.press_at(at, PointerButton::Primary);
                    u.release_at(egui::pos2(r.next(200) as f32, r.next(260) as f32), PointerButton::Primary);
                }
                6 => u.tap_at(at),
                7..=8 => u.type_text(["a", "b", "ch", " ", "zz", "e"][r.next(6)]),
                9 => u.wheel_at(at, egui::vec2(0.0, r.next(200) as f32 - 100.0)),
                10 => u.click_at(trigger(&u).center()),
                _ => {
                    let (n, odd) = (r.next(30), r.next(5) + 2);
                    replaced = true;
                    u.state_mut().one = None;
                    u.state_mut().many = Selection::new();
                    u.state_mut().items = Collection::new((0..n).map(|i| Item::new(i, format!("{} {i}", FRUIT[i % 6])).disabled(i % odd == 0)).collect());
                    u.settle();
                }
            }
            let s = u.state();
            assert!(many(&u).iter().chain(&s.one).all(|k| !s.items.item(k).unwrap().disabled), "{what}: a disabled option is chosen");
            let said = s.log[before..].iter().any(|l| l.starts_with("changed"));
            assert!(replaced || said || was == (s.one, many(&u)), "{what}: a change is reported");
            if !is_open(&u) {
                assert!(!in_field(&u), "{what}");
                continue;
            }
            let q = query(&u);
            let matching = |label: &str| bisque_ui::core::collection::contains_words(label, &q);
            assert!(options(&u).iter().all(|o| matching(o)), "{what}: {q:?} shows {:?}", options(&u));
            let any = s.items.items().iter().any(|i| q.is_empty() || matching(&i.label));
            assert_eq!((options(&u).is_empty(), s.empty.is_some()), (!any, !any), "{what}: {q:?}");
            searched += usize::from(!q.is_empty());
        }
        if is_open(&u) {
            u.key(Key::Escape);
        }
        assert!(!is_open(&u), "seed {seed}");
    }
    assert!(searched > 50, "only {searched} steps with a search");
}
