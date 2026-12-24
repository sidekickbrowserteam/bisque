//! SearchList: cases ported from React Aria's `Autocomplete`, cmdk and Ariakit's command menus, plus
//! results that come from the app, layout, battle and stress tests.

use std::cell::Cell;
use std::collections::BTreeMap;

use bisque_test::{assert_snapshot, User};
use bisque_ui::core::locale::Direction;
use bisque_ui::core::Collection;
use bisque_ui::{Item, ListOptionState, Locale, PointerType, SearchList};
use egui::accesskit::{Action, Role};
use egui::{Event, ImeEvent, Key, Modifiers, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

const FRUIT: [&str; 6] = ["Apple", "Banana", "Blueberry", "Cherry", "Crème", "Kiwi"];

struct S {
    items: Collection<usize>,
    text: String,
    /// The items are the app's answer. With `service` the app finds them right after the frame.
    given: bool,
    service: bool,
    /// It is loading from the frame after a new text on, until the test says otherwise.
    slow: bool,
    loading: bool,
    second: bool,
    wrap: bool,
    clear: bool,
    disabled: bool,
    rtl: bool,
    /// Finds by description.
    by_description: bool,
    asked: Cell<usize>,
    /// In a dialog.
    dialog: Option<bool>,
    /// Room above it.
    top: f32,
    height: f32,
    log: Vec<String>,
    looks: BTreeMap<String, ListOptionState>,
    /// The field, the list's first row and what comes after, on every frame.
    places: Vec<(Rect, Rect)>,
    /// First option drawn and the one drawn as current, on every frame.
    drawn: Vec<(Option<String>, Option<String>)>,
    nothing: Option<String>,
    active: Option<usize>,
    changed: usize,
    /// Keys the app still saw after it.
    left: Vec<Key>,
    /// Where the page is scrolled.
    scrolled: f32,
}

fn fruit() -> Collection<usize> {
    Collection::new(FRUIT.iter().enumerate().map(|(i, f)| Item::new(i, *f).disabled(*f == "Blueberry")).collect())
}

fn state() -> S {
    S {
        items: fruit(),
        text: String::new(),
        given: false,
        service: false,
        slow: false,
        loading: false,
        second: false,
        wrap: false,
        clear: false,
        disabled: false,
        rtl: false,
        by_description: false,
        asked: Cell::new(0),
        dialog: None,
        top: 0.0,
        height: 100.0,
        log: vec![],
        looks: BTreeMap::new(),
        places: vec![],
        drawn: vec![],
        nothing: None,
        active: None,
        changed: 0,
        left: vec![],
        scrolled: 0.0,
    }
}

fn search_list(ui: &mut egui::Ui, s: &mut S) {
    if s.disabled {
        ui.disable();
    }
    let S { items, text, given, service, loading, second, wrap, by_description, asked, looks, nothing, .. } = s;
    looks.clear();
    *nothing = None;
    let matches = |i: &Item<usize>, t: &str| {
        asked.set(asked.get() + 1);
        i.description.contains(t)
    };
    let (mut first, mut current, mut field) = (None, None, Rect::NOTHING);
    let mut list = SearchList::new("Fruit", items, text).rows(20.0, s.height).filtered(!*given && !*service).loading(*loading);
    list = list.second_action(*second).wrap(*wrap);
    if *by_description {
        list = list.filter(&matches);
    }
    let out = list
        .no_match(|ui, text| {
            *nothing = Some(text.to_owned());
            ui.label(text);
        })
        .show(
            ui,
            |ui, edit| {
                let r = ui.add(edit.hint_text("Find"));
                field = r.rect;
                r
            },
            |ui, item, st| {
                first = first.take().or_else(|| Some(item.label.clone()));
                if st.active {
                    current = Some(item.label.clone());
                }
                looks.insert(item.label.clone(), *st);
                ui.label(&item.label);
            },
        );
    s.log.extend(out.chosen.iter().map(|(k, how)| format!("{k} {how:?}")));
    s.log.extend(out.second.iter().map(|(k, how)| format!("second {k} {how:?}")));
    s.active = out.active;
    s.changed += usize::from(out.response.changed());
    if out.chosen.is_some() && s.clear {
        s.text.clear();
    }
    if s.service && out.response.changed() {
        s.items = found(&s.text);
    }
    s.loading |= s.slow && out.response.changed();
    let after = ui.label("under it").rect;
    if ui.is_visible() {
        s.places.push((field, after));
        s.drawn.push((first, current));
    }
}

/// What the app's own search finds: the best match first.
fn found(text: &str) -> Collection<usize> {
    let all = fruit();
    let mut hits: Vec<_> = all.items().iter().filter(|i| i.label.to_lowercase().contains(&text.to_lowercase())).cloned().collect();
    hits.sort_by_key(|i| i.label.to_lowercase().find(&text.to_lowercase()));
    Collection::new(hits)
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(if s.rtl { Direction::Rtl } else { Direction::Ltr }));
    let page = egui::ScrollArea::vertical().show(ui, |ui| {
        bisque_ui::Button::new("Before").show(ui, |ui, _| ui.label("Before"));
        ui.add_space(s.top);
        if let Some(mut open) = s.dialog {
            let ctx = ui.ctx().clone();
            let out = bisque_ui::Dialog::new("palette", &mut open).label("Palette").show(&ctx, |ui, _| {
                ui.set_width(240.0);
                search_list(ui, s);
            });
            s.log.extend(out.dismissed.map(|why| format!("dismissed {why:?}")));
            s.dialog = Some(open);
        } else {
            search_list(ui, s);
        }
        bisque_ui::Button::new("After").show(ui, |ui, _| ui.label("After"));
        if s.top > 0.0 {
            ui.add_space(500.0);
        }
    });
    s.scrolled = page.state.clamped_offset().y;
    let keys = |e: &Event| if let Event::Key { key, pressed: true, .. } = e { Some(*key) } else { None };
    s.left.extend(ui.input(|i| i.events.iter().filter_map(keys).collect::<Vec<_>>()));
}

type U = User<'static, S>;

fn user(change: impl FnOnce(&mut S)) -> U {
    let mut s = state();
    change(&mut s);
    let h = Harness::builder().with_size(egui::vec2(400.0, 300.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    User::new(h)
}

/// With the focus in the field.
fn inside(change: impl FnOnce(&mut S)) -> U {
    let mut u = user(change);
    if !in_field(&u) {
        u.tab_to("Fruit");
    }
    u.state_mut().left.clear();
    u
}

fn numbered(n: usize) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, format!("Row {i}"))).collect())
}

fn in_field(u: &U) -> bool {
    u.focused_role() == Some(Role::SearchInput)
}

fn active(u: &U) -> Option<String> {
    u.get_by_role(Role::SearchInput).accesskit_node().active_descendant()?.label()
}

fn options(u: &U) -> Vec<String> {
    u.query_all_by_role(Role::ListBoxOption).filter_map(|n| n.accesskit_node().label()).collect()
}

fn at(u: &U, name: &str) -> egui::Pos2 {
    u.get_by_role_and_label(Role::ListBoxOption, name).rect().center()
}

fn caret(u: &U) -> usize {
    let id = u.ctx.memory(|m| m.focused()).unwrap();
    let state = egui::text_edit::TextEditState::load(&u.ctx, id).unwrap();
    state.cursor.char_range().unwrap().primary.index.into()
}

fn log(u: &mut U) -> Vec<String> {
    std::mem::take(&mut u.state_mut().log)
}

fn left(u: &mut U) -> Vec<Key> {
    std::mem::take(&mut u.state_mut().left)
}

fn text(t: &str) -> Event {
    Event::Text(t.into())
}

fn with(modifiers: Modifiers, key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

fn press(key: Key) -> Event {
    with(Modifiers::NONE, key)
}

fn let_go(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE }
}

// --- semantics and focus --------------------------------------------------------------------

#[test]
fn react_aria_the_field_controls_the_list_and_names_the_current_option() {
    let u = inside(|_| {});
    let field = u.get_by_role(Role::SearchInput).accesskit_node();
    let list = u.get_by_role(Role::ListBox).accesskit_node();
    assert_eq!((field.label().as_deref(), list.label().as_deref()), (Some("Fruit"), Some("Fruit")));
    assert_eq!(field.data().controls(), [list.locate().0]);
    assert!(in_field(&u));
    assert_snapshot!("tree_search_list", bisque_test::tree(&u.root().accesskit_node()));
}

#[test]
fn cmdk_the_first_option_is_current_from_the_start() {
    let u = inside(|_| {});
    assert_eq!((active(&u).as_deref(), u.state().active), (Some("Apple"), Some(0)));
    // A disabled one can't be.
    let u = inside(|s| s.items = Collection::new(vec![Item::new(0, "Off").disabled(true), Item::new(1, "On")]));
    assert_eq!(active(&u).as_deref(), Some("On"));
}

#[test]
fn react_aria_no_option_looks_current_without_the_focus_and_it_is_back_with_it() {
    let mut u = inside(|_| {});
    u.key(Key::ArrowDown);
    assert!(u.state().looks["Banana"].active && u.state().looks["Banana"].focus_visible);
    u.tab();
    assert_eq!((u.focused().as_deref(), active(&u)), (Some("After"), None));
    assert!(u.state().looks.values().all(|l| !l.active && !l.focus_visible));
    u.shift_tab();
    assert!(in_field(&u));
    assert_eq!(active(&u).as_deref(), Some("Banana"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Before"), "the list is no Tab stop");
    assert!(u.state().log.is_empty(), "Tab chooses nothing");
}

#[test]
fn a_disabled_ui_disables_it() {
    let mut u = user(|s| s.disabled = true);
    u.tab();
    u.tab();
    assert!(!in_field(&u));
    let p = at(&u, "Apple");
    u.click_at(p);
    assert!(u.state().log.is_empty() && !in_field(&u));
    assert!(u.get_by_role(Role::ListBox).accesskit_node().is_disabled());
}

// --- searching ------------------------------------------------------------------------------

#[test]
fn cmdk_typing_filters_and_the_first_match_is_current() {
    let mut u = inside(|_| {});
    u.key(Key::End);
    assert_eq!(active(&u).as_deref(), Some("Kiwi"));
    u.type_text("b");
    assert_eq!((options(&u), active(&u).as_deref()), (vec!["Banana".to_owned(), "Blueberry".to_owned()], Some("Banana")));
    u.key(Key::Backspace);
    assert_eq!((options(&u).len(), active(&u).as_deref()), (6, Some("Apple")));
    u.type_text("CREME");
    assert_eq!((options(&u), active(&u).as_deref()), (vec!["Crème".to_owned()], Some("Crème")));
}

#[test]
fn react_aria_a_text_there_from_the_start_filters() {
    let mut u = inside(|s| s.text = "an".into());
    assert_eq!(options(&u), ["Banana"]);
    // One the app sets later, too.
    u.key(Key::End);
    u.state_mut().text = "e".into();
    u.settle();
    assert_eq!((options(&u).len(), active(&u).as_deref()), (4, Some("Apple")));
}

#[test]
fn react_aria_only_disabled_matches_leave_none_current() {
    let mut u = inside(|_| {});
    u.type_text("blue");
    assert_eq!((options(&u), active(&u)), (vec!["Blueberry".to_owned()], None));
    u.key(Key::Enter);
    let p = at(&u, "Blueberry");
    u.click_at(p);
    assert!(u.state().log.is_empty());
    for _ in 0..4 {
        u.key(Key::Backspace);
    }
    assert_eq!(active(&u).as_deref(), Some("Apple"));
}

#[test]
fn cmdk_without_a_match_it_says_so_and_enter_is_the_apps() {
    let mut u = inside(|_| {});
    u.type_text("zzz");
    assert_eq!((options(&u).len(), u.state().nothing.as_deref()), (0, Some("No results.")));
    assert!(u.query_by_role(Role::ListBox).is_none());
    left(&mut u);
    u.key(Key::Enter);
    assert_eq!((left(&mut u), log(&mut u)), (vec![Key::Enter], vec![]), "to search elsewhere, for example");
    u.key(Key::Escape);
    assert_eq!((options(&u).len(), active(&u).as_deref()), (6, Some("Apple")));
    u.key(Key::Enter);
    assert_eq!((left(&mut u), log(&mut u)), (vec![], vec!["0 Keyboard".to_owned()]));
}

#[test]
fn react_aria_the_filter_can_look_at_the_whole_item_and_is_asked_only_when_something_changed() {
    let items = || Collection::new(vec![Item::new(0, "Sleep").description("power off night"), Item::new(1, "Lock").description("screen")]);
    let mut u = inside(|s| (s.by_description, s.items) = (true, items()));
    assert_eq!(u.state().asked.get(), 0, "without a text there is nothing to ask");
    u.type_text("night");
    assert_eq!((options(&u), u.state().asked.get()), (vec!["Sleep".to_owned()], 2));
    u.key(Key::ArrowDown);
    u.frames(5);
    assert_eq!(u.state().asked.get(), 2, "not on every frame");
    u.state_mut().items = items();
    u.settle();
    assert_eq!((options(&u).len(), u.state().asked.get()), (1, 4), "another collection may have other items");
}

#[test]
fn react_aria_sections_without_a_match_go() {
    let of = |r: std::ops::Range<usize>| r.map(|i| Item::new(i, FRUIT[i])).collect::<Vec<_>>();
    let mut u = inside(|s| (s.height, s.items) = (200.0, Collection::with_sections([("First".to_owned(), of(0..3)), ("Last".to_owned(), of(3..6))])));
    let groups = |u: &U| u.query_all_by_role(Role::Group).filter_map(|n| n.accesskit_node().label()).collect::<Vec<_>>();
    assert_eq!(groups(&u), ["First", "Last"]);
    for name in &FRUIT[1..] {
        u.key(Key::ArrowDown);
        assert_eq!(active(&u).as_deref(), Some(*name), "over the headings");
    }
    u.type_text("kiwi");
    assert_eq!((groups(&u), options(&u)), (vec!["Last".to_owned()], vec!["Kiwi".to_owned()]));
}

// --- keys -----------------------------------------------------------------------------------

#[test]
fn react_aria_up_down_home_end_and_pages_move_in_the_list_not_in_the_text() {
    let mut u = inside(|s| s.items = numbered(50));
    u.type_text("row");
    u.key(Key::ArrowLeft);
    assert_eq!((caret(&u), active(&u).as_deref()), (2, Some("Row 0")), "Left is the text's, and the option stays current");
    for (key, name) in [
        (Key::ArrowDown, "Row 1"),
        (Key::PageDown, "Row 6"),
        (Key::End, "Row 49"),
        (Key::ArrowDown, "Row 49"),
        (Key::PageUp, "Row 44"),
        (Key::Home, "Row 0"),
        (Key::ArrowUp, "Row 0"),
    ] {
        u.key(key);
        assert_eq!((active(&u).as_deref(), caret(&u)), (Some(name), 2), "{key:?}");
        let list = u.get_by_role(Role::ListBox).rect();
        assert!(list.expand(0.5).contains(at(&u, name)), "{key:?}: in view");
    }
    assert!(in_field(&u) && u.state().text == "row");
}

#[test]
fn react_aria_disabled_options_are_skipped_and_the_ends_are_ends() {
    let mut u = inside(|_| {});
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Cherry"));
    let mut u = inside(|s| s.wrap = true);
    u.key(Key::ArrowUp);
    assert_eq!(active(&u).as_deref(), Some("Kiwi"));
    u.key(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Apple"));
}

#[test]
fn react_aria_enter_runs_the_action_and_a_space_is_text() {
    let mut u = inside(|_| {});
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!(log(&mut u), ["1 Keyboard"]);
    u.one_frame([press(Key::Space), text(" "), let_go(Key::Space)]);
    assert_eq!((log(&mut u), u.state().text.as_str()), (vec![], " "));
    // Held down it acts once.
    u.hold(Key::Enter, 5);
    u.let_go(Key::Enter);
    assert_eq!(log(&mut u).len(), 1);
}

#[test]
fn keys_with_modifiers_are_the_texts_or_the_apps() {
    let mut u = inside(|_| {});
    u.type_text("er");
    u.key(Key::ArrowDown);
    let (current, _) = (active(&u), left(&mut u));
    u.chord(Modifiers::SHIFT, Key::Home);
    u.type_text("ch");
    assert_eq!((u.state().text.as_str(), options(&u)), ("ch", vec!["Cherry".to_owned()]), "Shift+Home selected the text");
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("er");
    u.key(Key::ArrowDown);
    assert_eq!(active(&u), current);
    left(&mut u);
    for (m, key) in [
        (Modifiers::ALT, Key::ArrowUp),
        (Modifiers::ALT, Key::ArrowDown),
        (Modifiers::SHIFT, Key::Enter),
        (Modifiers::ALT, Key::Enter),
        (Modifiers::COMMAND, Key::Enter),
        (Modifiers::COMMAND, Key::K),
        (Modifiers::SHIFT, Key::Escape),
        (Modifiers::NONE, Key::F1),
    ] {
        u.chord(m, key);
        assert_eq!((left(&mut u), log(&mut u), active(&u)), (vec![key], vec![], current.clone()), "{m:?} {key:?}");
    }
    // What the list used doesn't get out.
    for key in [Key::ArrowUp, Key::Home, Key::PageDown, Key::Enter] {
        u.key(key);
        assert_eq!(left(&mut u), [], "{key:?}");
    }
}

#[test]
fn react_aria_escape_clears_the_text_first_and_then_is_the_apps() {
    let mut u = inside(|_| {});
    u.type_text("ki");
    let changed = u.state().changed;
    u.key(Key::Escape);
    assert_eq!((left(&mut u), u.state().text.as_str(), options(&u).len()), (vec![], "", 6));
    assert_eq!(u.state().changed, changed + 1, "reported as a change");
    assert!(in_field(&u));
    u.key(Key::Escape);
    assert_eq!(left(&mut u), [Key::Escape]);
    assert!(in_field(&u));
    // Held, it clears and does no more.
    u.type_text("ki");
    u.hold(Key::Escape, 5);
    assert_eq!((left(&mut u), u.state().text.as_str()), (vec![], ""));
    u.let_go(Key::Escape);
    u.key(Key::Escape);
    assert_eq!(left(&mut u), [Key::Escape]);
}

#[test]
fn react_aria_the_second_escape_closes_the_dialog_it_is_in() {
    let mut u = user(|s| s.dialog = Some(true));
    assert!(in_field(&u), "a dialog that opens gives it the focus");
    u.type_text("ki");
    u.hold(Key::Escape, 3);
    u.let_go(Key::Escape);
    assert_eq!((u.state().dialog, u.state().text.as_str()), (Some(true), ""));
    // Typed and called off in one frame.
    u.one_frame([text("k"), press(Key::Escape), let_go(Key::Escape)]);
    assert_eq!((u.state().dialog, u.state().text.as_str()), (Some(true), ""));
    u.key(Key::Escape);
    assert_eq!((u.state().dialog, log(&mut u)), (Some(false), vec!["dismissed Escape".to_owned()]));
}

#[test]
fn keys_that_come_faster_than_frames_all_count_and_in_order() {
    for service in [false, true] {
        let mut u = inside(|s| s.service = service);
        u.one_frame([text("c"), press(Key::ArrowDown), press(Key::Enter), let_go(Key::Enter), text("r"), press(Key::Enter), let_go(Key::Enter)]);
        u.settle();
        assert_eq!((log(&mut u), u.state().text.as_str()), (vec!["4 Keyboard".to_owned(), "4 Keyboard".to_owned()], "cr"), "service {service}");
        u.one_frame([press(Key::Escape), let_go(Key::Escape), text("k"), press(Key::Enter), let_go(Key::Enter)]);
        u.settle();
        assert_eq!((log(&mut u), u.state().text.as_str()), (vec!["5 Keyboard".to_owned()], "k"), "service {service}");
        assert!(left(&mut u).is_empty(), "service {service}");
        // The app's shortcut isn't held up by them.
        u.harness().input_mut().events.extend([press(Key::ArrowUp), text("x"), with(Modifiers::COMMAND, Key::K)]);
        u.harness().step();
        assert_eq!(left(&mut u), [Key::K], "service {service}");
    }
}

#[test]
fn an_input_method_keeps_its_keys() {
    let mut u = inside(|s| s.items = Collection::new(["k", "ka", "i"].iter().enumerate().map(|(i, l)| Item::new(i, *l)).collect()));
    let ime = |text: &str| Event::Ime(ImeEvent::Preedit { text: text.into(), active_range_chars: None });
    u.harness().input_mut().events.push(ime("k"));
    u.settle();
    let before = active(&u);
    for key in [Key::ArrowDown, Key::End, Key::Enter, Key::Escape] {
        u.key(key);
    }
    assert_eq!((active(&u), log(&mut u), left(&mut u)), (before, vec![], vec![]));
    u.harness().input_mut().events.extend([Event::Ime(ImeEvent::Commit("ka".into())), press(Key::Enter), let_go(Key::Enter)]);
    u.settle();
    assert_eq!((log(&mut u), u.state().text.as_str(), options(&u)), (vec![], "ka", vec!["ka".to_owned()]));
    u.key(Key::Enter);
    assert_eq!(log(&mut u), ["1 Keyboard"]);
}

// --- pointer and assistive technology -------------------------------------------------------

#[test]
fn react_aria_a_click_runs_the_action_with_the_focus_in_the_field_a_tap_without() {
    let mut u = user(|_| {});
    let p = at(&u, "Cherry");
    u.tap_at(p);
    assert_eq!((log(&mut u), in_field(&u)), (vec!["3 Touch".to_owned()], false), "no on-screen keyboard");
    u.click_at(p);
    assert_eq!((log(&mut u), in_field(&u), active(&u).as_deref()), (vec!["3 Mouse".to_owned()], true, Some("Cherry")));
    // With the focus there it stays, also for a finger.
    let p = at(&u, "Banana");
    u.tap_at(p);
    assert_eq!((log(&mut u), in_field(&u)), (vec!["1 Touch".to_owned()], true));
}

#[test]
fn a_press_beside_the_options_leaves_the_focus_in_the_field() {
    for query in ["ki", "zzz"] {
        let mut u = inside(|_| {});
        u.type_text(query);
        let (field, after) = *u.state().places.last().unwrap();
        u.click_at(egui::pos2(field.center().x, after.top() - 15.0));
        assert!(in_field(&u), "{query}");
        u.type_text("w");
        assert_eq!(u.state().text, format!("{query}w"));
        assert!(u.state().log.is_empty());
    }
}

#[test]
fn ariakit_hovering_makes_an_option_current_and_it_stays_so() {
    let mut u = inside(|_| {});
    u.hover_at(egui::pos2(300.0, 5.0));
    let p = at(&u, "Cherry");
    u.hover_at(p);
    assert_eq!((active(&u).as_deref(), in_field(&u)), (Some("Cherry"), true));
    let p = at(&u, "Blueberry");
    u.hover_at(p);
    assert_eq!(active(&u).as_deref(), Some("Cherry"), "a disabled one can't be");
    u.pointer_gone();
    assert_eq!(active(&u).as_deref(), Some("Cherry"));
    // Options that come under a pointer at rest don't become current.
    let p = at(&u, "Banana");
    u.hover_at(p);
    u.type_text("e");
    assert_eq!(active(&u).as_deref(), Some("Apple"));
}

#[test]
fn a_second_action_with_ctrl_by_key_and_by_mouse() {
    let mut u = inside(|s| s.second = true);
    u.chord(Modifiers::COMMAND, Key::Enter);
    u.key(Key::Enter);
    assert_eq!((log(&mut u), left(&mut u)), (vec!["second 0 Keyboard".to_owned(), "0 Keyboard".to_owned()], vec![]));
    let p = at(&u, "Banana");
    let click = |u: &mut U, modifiers| {
        for pressed in [true, false] {
            u.one_frame([Event::PointerMoved(p), Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers }]);
        }
    };
    click(&mut u, Modifiers::COMMAND);
    click(&mut u, Modifiers::NONE);
    assert_eq!(log(&mut u), ["second 1 Mouse", "1 Mouse"]);
    u.state_mut().second = false;
    click(&mut u, Modifiers::COMMAND);
    assert_eq!(log(&mut u), ["1 Mouse"], "without one it is a click");
}

#[test]
fn an_assistive_technology_can_do_all_of_it() {
    let mut u = user(|_| {});
    u.at("Cherry", Action::Focus);
    assert_eq!((active(&u).as_deref(), in_field(&u)), (Some("Cherry"), true));
    u.at("Kiwi", Action::Click);
    assert_eq!(log(&mut u), ["5 Virtual"]);
    assert_eq!((active(&u).as_deref(), in_field(&u)), (Some("Kiwi"), true));
}

// --- the text after a choice ----------------------------------------------------------------

#[test]
fn the_app_keeps_or_clears_the_text_after_a_choice() {
    let mut u = inside(|_| {});
    u.type_text("er");
    u.key(Key::ArrowDown);
    let kept = active(&u);
    u.key(Key::Enter);
    assert_eq!((u.state().text.as_str(), active(&u)), ("er", kept), "kept: the option stays current");
    let mut u = inside(|s| s.clear = true);
    u.type_text("ki");
    u.key(Key::Enter);
    assert_eq!((log(&mut u), u.state().text.as_str()), (vec!["5 Keyboard".to_owned()], ""));
    assert_eq!((options(&u).len(), active(&u).as_deref(), in_field(&u)), (6, Some("Apple"), true));
    u.type_text("ch");
    assert_eq!((u.state().text.as_str(), active(&u).as_deref()), ("ch", Some("Cherry")));
}

// --- results of the app ---------------------------------------------------------------------

fn named(names: &[&str]) -> Collection<usize> {
    let key = |n: &str| FRUIT.iter().position(|f| *f == n).unwrap();
    Collection::new(names.iter().map(|n| Item::new(key(n), *n)).collect())
}

#[test]
fn cmdk_results_of_the_app_are_shown_as_they_are() {
    let mut u = inside(|s| s.given = true);
    u.type_text("z");
    assert_eq!(options(&u).len(), 6);
    let mut u = inside(|s| s.service = true);
    u.type_text("e");
    assert_eq!((options(&u), active(&u).as_deref()), (vec!["Cherry".to_owned(), "Blueberry".into(), "Apple".into(), "Crème".into()], Some("Cherry")));
}

#[test]
fn the_best_match_stays_current_until_the_user_moves() {
    let mut u = inside(|s| s.given = true);
    u.type_text("x");
    for names in [&["Kiwi", "Apple"][..], &["Banana", "Kiwi", "Apple"], &["Apple"]] {
        u.state_mut().items = named(names);
        u.settle();
        assert_eq!(active(&u).as_deref(), Some(names[0]));
    }
}

#[test]
fn cmdk_the_users_option_stays_current_wherever_it_goes() {
    let mut u = inside(|s| s.given = true);
    u.key(Key::ArrowDown);
    u.state_mut().items = named(&["Cherry", "Kiwi", "Banana"]);
    u.settle();
    assert_eq!(active(&u).as_deref(), Some("Banana"));
    // Gone: the one in its place, else the one before (React Aria; cmdk goes to the first).
    u.state_mut().items = named(&["Cherry", "Kiwi", "Apple"]);
    u.settle();
    assert_eq!(active(&u).as_deref(), Some("Apple"));
    u.state_mut().items = named(&["Cherry", "Kiwi"]);
    u.settle();
    assert_eq!(active(&u).as_deref(), Some("Kiwi"));
    // All gone, and back.
    u.state_mut().items = named(&[]);
    u.settle();
    assert_eq!((active(&u), u.state().active), (None, None));
    u.state_mut().items = named(&["Cherry", "Kiwi"]);
    u.settle();
    assert_eq!(active(&u).as_deref(), Some("Kiwi"));
    // A new text starts at the top again.
    u.type_text("x");
    assert_eq!(active(&u).as_deref(), Some("Cherry"));
}

#[test]
fn an_option_that_moves_in_the_results_stays_in_view_unless_it_was_scrolled_away() {
    let shifted = |by: usize| {
        Collection::new((0..by).map(|i| Item::new(1000 + i, format!("New {i}"))).chain((0..40).map(|i| Item::new(i, format!("Row {i}")))).collect())
    };
    let seen = |u: &U| u.get_by_role(Role::ListBox).rect().expand(0.5).contains(at(u, "Row 2"));
    let mut u = inside(|s| (s.given, s.items) = (true, shifted(0)));
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.state_mut().items = shifted(20);
    u.settle();
    assert!(active(&u).as_deref() == Some("Row 2") && seen(&u));
    let p = u.get_by_role(Role::ListBox).rect().center();
    u.wheel_at(p, egui::vec2(0.0, -300.0));
    u.frames(30);
    assert!(!seen(&u));
    let first = options(&u)[0].clone();
    u.state_mut().items = shifted(21);
    u.settle();
    assert!(!seen(&u), "who looks elsewhere stays there: {first}");
}

#[test]
fn while_loading_the_old_results_stay_and_enter_waits_for_the_answer() {
    let answer = |u: &mut U, names: &[&str]| {
        (u.state_mut().items, u.state_mut().loading) = (named(names), false);
        u.settle();
    };
    let mut u = inside(|s| (s.given, s.slow) = (true, true));
    u.key(Key::ArrowDown);
    u.type_text("k");
    assert_eq!((options(&u).len(), active(&u).as_deref()), (6, Some("Banana")), "nothing moves yet");
    assert!(u.get_by_role(Role::ListBox).accesskit_node().data().is_busy());
    u.key(Key::Enter);
    assert_eq!((log(&mut u), left(&mut u)), (vec![], vec![]));
    answer(&mut u, &["Kiwi", "Apple"]);
    assert_eq!((log(&mut u), active(&u).as_deref()), (vec!["5 Keyboard".to_owned()], Some("Kiwi")));
    // Anything else calls it off.
    u.type_text("i");
    u.key(Key::Enter);
    u.type_text("w");
    answer(&mut u, &["Kiwi"]);
    assert_eq!(log(&mut u), [""; 0]);
    u.type_text("i");
    u.key(Key::Enter);
    u.tab();
    answer(&mut u, &["Kiwi"]);
    assert_eq!(log(&mut u), [""; 0]);
    u.shift_tab();
    // Too late: it would surprise.
    u.type_text("x");
    u.key(Key::Enter);
    u.frames(70);
    answer(&mut u, &["Apple"]);
    assert_eq!(log(&mut u), [""; 0]);
    // An option the user went to is meant as it is.
    answer(&mut u, &["Apple", "Banana"]);
    u.type_text("x");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!(log(&mut u), ["1 Keyboard"]);
}

// --- what is said ---------------------------------------------------------------------------

#[test]
fn the_number_of_results_is_said_once_after_typing() {
    let mut u = inside(|_| {});
    u.frames(60);
    u.spoken();
    let counts = |u: &mut U| u.spoken().into_iter().filter(|s| s.contains("available") || s.contains("No results") || s.contains("oading")).collect::<Vec<_>>();
    for t in ["b", "l", "u"] {
        u.type_text(t);
        u.frames(5);
    }
    assert_eq!(counts(&mut u), [""; 0], "not while typing");
    u.frames(40);
    let said = counts(&mut u);
    assert!(said.len() == 1 && said[0].contains('1'), "{said:?}");
    u.type_text("zz");
    u.frames(40);
    let said = counts(&mut u);
    assert!(said.len() == 1 && said[0].contains("No results"), "{said:?}");
    u.state_mut().loading = true;
    u.frames(10);
    assert_eq!(counts(&mut u), [""; 0], "a quick answer needs no words");
    u.frames(40);
    let said = counts(&mut u);
    assert!(said.len() == 1 && said[0].contains("Loading"), "{said:?}");
    u.state_mut().loading = false;
    u.state_mut().text = "e".into();
    u.frames(40);
    let said = counts(&mut u);
    assert!(said.len() == 1 && said[0].contains('4'), "{said:?}");
    // Nobody is there to hear it.
    u.tab();
    u.spoken();
    u.state_mut().text = "k".into();
    u.frames(60);
    assert_eq!(counts(&mut u), [""; 0]);
    u.shift_tab();
    u.frames(60);
    assert_eq!(counts(&mut u), [""; 0]);
}

#[test]
fn an_empty_or_loading_list_says_so_to_who_comes() {
    for (loading, say) in [(false, "No results"), (true, "Loading")] {
        let mut u = inside(|s| (s.items, s.loading) = (named(&[]), loading));
        u.frames(60);
        assert!(u.spoken().iter().any(|s| s.contains(say)), "{say}");
        assert!(u.state().nothing.as_deref().unwrap().contains(say));
    }
}

#[test]
fn screen_reader_hears_a_search_list() {
    let mut u = user(|s| {
        s.items = Collection::with_sections([
            ("Fruit".to_owned(), vec![Item::new(0, "Apple"), Item::new(1, "Kiwi")]),
            ("Roots".to_owned(), vec![Item::new(2, "Beet")]),
        ])
    });
    u.spoken();
    u.tab_to("Fruit");
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.type_text("ap");
    u.frames(60);
    u.type_text("zz");
    u.frames(60);
    u.key(Key::Escape);
    u.frames(60);
    assert_snapshot!("sr_search_list", u.spoken().join("\n"));
}

// --- layout ---------------------------------------------------------------------------------

#[test]
fn field_and_list_keep_their_place_whatever_is_found() {
    for (rtl, dialog) in [(false, None), (true, None), (false, Some(true)), (true, Some(true))] {
        let mut u = inside(|s| (s.rtl, s.dialog, s.items) = (rtl, dialog, numbered(40)));
        let start = *u.state().places.last().unwrap();
        u.state_mut().places.clear();
        for t in ["row 3", "9", "zzz"] {
            u.type_text(t);
        }
        u.key(Key::Escape);
        u.state_mut().loading = true;
        u.settle();
        for n in [0, 1, 4000] {
            u.state_mut().items = numbered(n);
            u.settle();
        }
        let moved = u.state().places.iter().find(|p| **p != start);
        assert_eq!(moved, None, "rtl {rtl}, dialog {dialog:?}, was {start:?}");
    }
}

#[test]
fn ariakit_no_frame_shows_new_results_with_the_old_current_option() {
    for service in [false, true] {
        let mut u = inside(|s| s.service = service);
        u.key(Key::ArrowDown);
        u.state_mut().drawn.clear();
        for _ in 0..3 {
            u.type_text("k");
            u.key(Key::Backspace);
        }
        let drawn = &u.state().drawn;
        assert!(drawn.iter().any(|d| d.0.as_deref() == Some("Kiwi")) && drawn.iter().any(|d| d.0.as_deref() == Some("Apple")));
        // The app's answer comes a frame after the text: until then all is as it was.
        let wrong: Vec<_> = drawn.iter().filter(|d| d.0 != d.1 && !(d.0.as_deref() == Some("Apple") && d.1.as_deref() == Some("Banana"))).collect();
        assert!(wrong.is_empty(), "service {service}: {wrong:?}");
        let last = drawn.last().unwrap();
        assert_eq!(last.0, last.1);
    }
}

#[test]
fn it_does_not_scroll_the_page_until_the_user_comes() {
    let mut u = user(|s| (s.given, s.top) = (true, 600.0));
    assert_eq!(u.state().scrolled, 0.0);
    u.state_mut().items = named(&["Kiwi", "Apple"]);
    u.settle();
    u.state_mut().text = "x".into();
    u.settle();
    assert_eq!(u.state().scrolled, 0.0, "results are no reason to go there");
    u.tab_to("Fruit");
    u.frames(30);
    let window = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let field = u.get_by_role(Role::SearchInput).rect();
    assert!(window.contains_rect(field) && window.contains(at(&u, "Kiwi")), "{field:?}");
}

#[test]
fn right_to_left_left_and_right_are_still_the_texts() {
    let mut u = inside(|s| s.rtl = true);
    u.type_text("er");
    let before = active(&u);
    u.key(Key::ArrowRight);
    u.key(Key::ArrowLeft);
    assert_eq!((active(&u), in_field(&u)), (before, true));
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!(log(&mut u), ["3 Keyboard"]);
}

#[test]
fn nothing_repaints_for_ever() {
    let mut u = inside(|s| s.second = true);
    let calm = |u: &U| {
        let out = u.output();
        out.viewport_output[&egui::ViewportId::ROOT].repaint_delay > std::time::Duration::from_secs(1) && out.platform_output.num_completed_passes == 1
    };
    for (t, loading, n) in [("", false, 40), ("row", false, 40), ("zzz", false, 40), ("", true, 40), ("", true, 0)] {
        (u.state_mut().text, u.state_mut().loading, u.state_mut().items) = (t.into(), loading, numbered(n));
        u.settle();
        u.key(Key::Enter);
        // Without the blinking caret, and past the words, which go after seven seconds.
        u.ctx.all_styles_mut(|s| s.visuals.text_cursor.blink = false);
        u.frames(9 * 60);
        assert!(calm(&u), "{t:?}, loading {loading}, {n}: {:?}", u.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay);
    }
}

// --- stress ---------------------------------------------------------------------------------

#[test]
fn speed_ten_thousand_options_cost_no_more_than_those_in_view() {
    let time = |u: &mut U, frames: u32, mut events: Box<dyn FnMut(u32) -> Vec<Event>>| {
        let start = std::time::Instant::now();
        for n in 0..frames {
            u.harness().input_mut().events.extend(events(n));
            u.harness().step();
        }
        start.elapsed().as_secs_f64() * 1000.0 / f64::from(frames)
    };
    let mut costs = vec![];
    for n in [20, 10_000, 100_000] {
        let mut u = inside(|s| s.items = numbered(n));
        let idle = time(&mut u, 120, Box::new(|_| vec![]));
        let arrow = time(
            &mut u,
            120,
            Box::new(|_| vec![Event::Key { key: Key::ArrowDown, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE }]),
        );
        u.type_text("row 1");
        let found = time(&mut u, 120, Box::new(|_| vec![]));
        u.key(Key::Escape);
        let typing = time(&mut u, 60, Box::new(|n| if n % 6 < 5 { vec![text(["r", "o", "w", " ", "9"][n as usize % 6])] } else { vec![press(Key::Escape)] }));
        println!("{n} options: {idle:.2} ms idle, {arrow:.2} arrow held, {found:.2} idle with a text, {typing:.2} typing");
        costs.push([idle, arrow, found, typing]);
    }
    if !cfg!(debug_assertions) {
        assert!(costs[1][..3].iter().all(|c| *c < 4.0) && costs[1][3] < 16.0, "{costs:?}");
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

/// The driver checks the accessibility tree after every step.
#[test]
fn a_storm_of_input_keeps_what_is_shown_and_current_right() {
    let keys = [Key::ArrowDown, Key::ArrowUp, Key::Home, Key::End, Key::PageDown, Key::Space, Key::Enter, Key::Escape, Key::A, Key::Tab, Key::Backspace];
    let mods = [Modifiers::NONE, Modifiers::NONE, Modifiers::NONE, Modifiers::SHIFT, Modifiers::COMMAND, Modifiers::ALT];
    let (mut chosen, mut searched) = (0, 0);
    for seed in 1..=16u64 {
        let mut r = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let mut u = inside(|s| (s.given, s.second, s.clear) = (seed % 2 == 0, seed % 3 == 0, seed % 4 < 2));
        let place = *u.state().places.last().unwrap();
        for step in 0..150 {
            let what = format!("seed {seed} step {step}");
            let p = egui::pos2(r.next(200) as f32, r.next(200) as f32);
            u.state_mut().log.clear();
            match r.next(12) {
                0..=4 => u.chord(mods[r.next(mods.len())], keys[r.next(keys.len())]),
                5 => u.click_at(p),
                6 => u.tap_at(p),
                7..=8 => u.type_text(["a", "b", "ch", " ", "zz", "e"][r.next(6)]),
                9 => u.wheel_at(p, egui::vec2(0.0, r.next(200) as f32 - 100.0)),
                10 => {
                    let events: Vec<_> = (0..5).flat_map(|_| [press(keys[r.next(keys.len())]), text(["a", "e"][r.next(2)])]).collect();
                    u.one_frame(events);
                }
                _ => {
                    let (n, odd) = (r.next(30), r.next(5) + 2);
                    u.state_mut().loading = r.next(3) == 0;
                    u.state_mut().items = Collection::new((0..n).map(|i| Item::new(i, format!("{} {i}", FRUIT[i % 6])).disabled(i % odd == 0)).collect());
                    u.settle();
                }
            }
            u.settle();
            let s = u.state();
            chosen += s.log.len();
            let fits = |label: &str| s.given || bisque_ui::core::collection::contains_words(label, &s.text);
            assert!(options(&u).iter().all(|o| fits(o)), "{what}: {:?} shows {:?}", s.text, options(&u));
            let usable: Vec<_> = s.items.items().iter().filter(|i| !i.disabled && fits(&i.label)).map(|i| i.key).collect();
            assert_eq!(s.active.is_none(), usable.is_empty(), "{what}: {:?} of {usable:?}", s.active);
            assert!(s.active.is_none_or(|a| usable.contains(&a)), "{what}: {:?} of {usable:?}", s.active);
            assert_eq!(active(&u).is_some(), in_field(&u) && s.active.is_some(), "{what}");
            assert_eq!(*s.places.last().unwrap(), place, "{what}");
            searched += usize::from(!s.text.is_empty());
            if !in_field(&u) && r.next(3) == 0 {
                let p = place.0.center();
                u.click_at(p);
                assert!(in_field(&u), "{what}");
            }
        }
    }
    assert!(chosen > 50 && searched > 300, "{chosen} choices, {searched} steps with a text");
}

#[test]
fn how_an_option_was_chosen_is_reported() {
    let mut u = inside(|_| {});
    for name in ["Apple", "Banana", "Kiwi"] {
        u.at(name, Action::Click);
    }
    u.key(Key::Enter);
    assert_eq!(log(&mut u), [format!("0 {:?}", PointerType::Virtual), "1 Virtual".into(), "5 Virtual".into(), "5 Keyboard".into()]);
}
