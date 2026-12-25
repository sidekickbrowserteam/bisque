//! The Combobox and the app: results the app finds itself, its own filter, its hold on the text,
//! what it is told, and the mouse gesture from the button. Cases from Base UI (`ComboboxRoot`,
//! `ComboboxTrigger`, `createItems`), Ariakit, React Aria and Zag; the ledger
//! (`spec/ported/combobox.tsv`) names them.

use bisque_test::User;
use bisque_ui::combobox::{InputState, OptionState, TriggerState};
use bisque_ui::core::combobox::{OpenReason, SelectReason};
use bisque_ui::core::Side;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Button, Collection, Combobox, ComboboxLook, Dialog, Item, Selection, Tag};
use egui::accesskit::Role;
use egui::{Event, ImeEvent, Key, Modifiers, PointerButton, Pos2, Rect, Ui};
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

const CITIES: [&str; 6] = ["Berlin", "Lisbon", "London", "Madrid", "Oslo", "Paris"];

/// Where the options come from.
#[derive(Clone, Copy, PartialEq, Debug)]
enum From {
    /// All of them, filtered by the combobox.
    Combobox,
    /// The app's answer to the query of the frame before.
    App,
    /// `S::results`, whatever the query is.
    Fixed,
}

struct S {
    from: From,
    multiple: bool,
    chips: bool,
    in_dialog: bool,
    auto: bool,
    custom: bool,
    loading: bool,
    reversed: bool,
    results: Vec<Item<usize>>,
    known: Vec<Item<usize>>,
    /// Extra words each city is found by.
    by_country: bool,
    bind: bool,
    top: f32,
    one: Option<usize>,
    many: Selection<usize>,
    text: String,
    query: String,
    open: bool,
    reason: Option<OpenReason>,
    highlighted: Option<usize>,
    in_view: std::ops::Range<usize>,
    log: Vec<String>,
    look: Spy,
    /// Enter and Escape that were left for the app.
    left: Vec<Key>,
    dialog: bool,
    after_choice: fn(&mut Option<usize>, &mut String),
}

/// The look, remembering what it was told.
#[derive(Default)]
struct Spy {
    input: InputState,
    trigger: TriggerState,
    texts: Vec<String>,
}

impl ComboboxLook<usize> for Spy {
    fn input(&mut self, ui: &Ui, rect: Rect, state: &InputState) {
        self.input = *state;
        ComboboxLook::<usize>::input(&mut Wireframe, ui, rect, state);
    }
    fn trigger(&mut self, ui: &Ui, rect: Rect, state: &TriggerState) {
        self.trigger = *state;
        ComboboxLook::<usize>::trigger(&mut Wireframe, ui, rect, state);
    }
    fn popup(&mut self, ui: &Ui, rect: Rect) {
        self.texts.clear();
        ComboboxLook::<usize>::popup(&mut Wireframe, ui, rect);
    }
    fn option(&mut self, ui: &Ui, rect: Rect, item: &Item<usize>, state: &OptionState) {
        self.texts.push(item.label.clone());
        Wireframe.option(ui, rect, item, state);
    }
    fn empty(&mut self, ui: &Ui, rect: Rect, text: &str) {
        self.texts.push(text.to_owned());
        ComboboxLook::<usize>::empty(&mut Wireframe, ui, rect, text);
    }
}

fn cities() -> Vec<Item<usize>> {
    CITIES.iter().enumerate().map(|(i, c)| Item::new(i, *c)).collect()
}

fn state() -> S {
    S {
        from: From::Combobox,
        multiple: false,
        chips: false,
        in_dialog: false,
        auto: false,
        custom: false,
        loading: false,
        reversed: false,
        results: Vec::new(),
        known: Vec::new(),
        by_country: false,
        bind: false,
        top: 0.0,
        one: None,
        many: Selection::new(),
        text: String::new(),
        query: String::new(),
        open: false,
        reason: None,
        highlighted: None,
        in_view: 0..0,
        log: Vec::new(),
        look: Spy::default(),
        left: Vec::new(),
        dialog: true,
        after_choice: |_, _| {},
    }
}

fn combobox(ui: &mut Ui, s: &mut S) {
    let mut items = match s.from {
        From::Combobox => cities(),
        From::App => cities().into_iter().filter(|i| i.label.to_lowercase().contains(&s.query.to_lowercase())).collect(),
        From::Fixed => s.results.clone(),
    };
    if s.reversed && !s.query.is_empty() {
        items.reverse();
    }
    let all = Collection::new(items);
    let country = |item: &Item<usize>, query: &str| {
        let country = ["Germany", "Portugal", "England", "Spain", "Norway", "France"][item.key];
        format!("{} {country}", item.label).to_lowercase().contains(&query.to_lowercase())
    };
    let c = if s.multiple { Combobox::multiple("City", &all, &mut s.many) } else { Combobox::new("City", &all, &mut s.one) };
    let mut c = c.filtered(s.from == From::Combobox).known(&s.known).auto_highlight(s.auto).allow_custom_value(s.custom).loading(s.loading);
    if s.by_country {
        c = c.filter_items(&country);
    }
    if s.bind {
        c = c.input_text(&mut s.text);
    }
    if s.chips {
        c = c.chips(|ui: &mut Ui, item: &Item<usize>, tag: &mut Tag| {
            ui.label(&item.label);
            tag.remove(ui, |ui, _| drop(ui.label("x")));
        });
    }
    let out = c.show(ui, &mut s.look);
    if out.query != s.query {
        ui.ctx().request_repaint();
    }
    if let Some(change) = &out.changed {
        s.log.push(format!("{:?} {:?}", change.value, change.reason));
        (s.after_choice)(&mut s.one, &mut s.text);
    }
    s.log.extend(out.toggled.map(|t| format!("toggled {}", t.value)));
    (s.query, s.open, s.reason, s.highlighted, s.in_view) = (out.query, out.open, out.open_reason, out.highlighted, out.in_view);
}

fn scene(ui: &mut Ui, s: &mut S) {
    ui.add_space(s.top);
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    if s.in_dialog {
        let mut open = s.dialog;
        Dialog::new("travel", &mut open).label("Travel").show(ui.ctx(), |ui, _| {
            combobox(ui, s);
            ui.add_space(20.0);
            Button::new("Save").show(ui, |ui, _| ui.label("Save"));
        });
        s.dialog = open;
    } else {
        combobox(ui, s);
        Button::new("After").show(ui, |ui, _| ui.label("After"));
    }
    let left = ui.input(|i| {
        let key = |e: &Event| match e {
            Event::Key { key: key @ (Key::Enter | Key::Escape), pressed: true, .. } => Some(*key),
            _ => None,
        };
        i.events.iter().filter_map(key).collect::<Vec<_>>()
    });
    s.left.extend(left);
}

fn user(set: impl FnOnce(&mut S)) -> User<'static, S> {
    let mut s = state();
    set(&mut s);
    let h = Harness::builder().with_size(egui::vec2(400.0, 420.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn s<'u>(u: &'u mut User<'static, S>) -> &'u mut S {
    u.harness().state_mut()
}

fn text(u: &User<'static, S>) -> String {
    let field = u.find("City");
    field.accesskit_node().value().unwrap_or_default()
}

fn options(u: &mut User<'static, S>) -> Vec<String> {
    if s(u).open {
        s(u).look.texts.clone()
    } else {
        Vec::new()
    }
}

fn button(u: &mut User<'static, S>) -> Pos2 {
    u.rect("Show suggestions").center()
}

/// Tab to the field.
fn enter(u: &mut User<'static, S>) {
    u.tab_to("City");
}

// --- Results from the app ------------------------------------------------------------------------

#[test]
fn base_ui_results_from_the_app_follow_the_query_and_come_back_after_a_choice() {
    let mut u = user(|s| s.from = From::App);
    enter(&mut u);
    u.type_text("lo");
    assert_eq!(s(&mut u).query, "lo");
    assert_eq!(options(&mut u), ["London", "Oslo"]);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((s(&mut u).one, text(&u)), (Some(2), "London".to_owned()));
    assert_eq!(s(&mut u).query, "", "a chosen name is no search");
    u.key(Key::ArrowDown);
    assert_eq!(options(&mut u).len(), 6);
    assert_eq!(s(&mut u).highlighted, Some(2), "it opens on the chosen one");
}

#[test]
fn base_ui_results_are_shown_as_given_even_when_their_labels_do_not_match() {
    let mut u = user(|s| (s.from, s.results) = (From::Fixed, vec![Item::new(5, "Paris"), Item::new(0, "Berlin")]));
    enter(&mut u);
    u.type_text("capital");
    assert_eq!(options(&mut u), ["Paris", "Berlin"]);
}

#[test]
fn base_ui_reordered_results_highlight_the_best_match_not_the_old_first() {
    let mut u = user(|s| (s.from, s.auto, s.reversed) = (From::App, true, true));
    enter(&mut u);
    u.type_text("o");
    assert_eq!(options(&mut u), ["Oslo", "London", "Lisbon"]);
    assert_eq!(s(&mut u).highlighted, Some(4));
    u.key(Key::Enter);
    assert_eq!(s(&mut u).one, Some(4));
}

#[test]
fn ariakit_a_long_list_opens_with_the_choice_in_the_middle() {
    let mut u = user(|s| (s.from, s.results, s.one) = (From::Fixed, (0..100).map(|i| Item::new(i, format!("Row {i}"))).collect(), Some(50)));
    enter(&mut u);
    u.key(Key::ArrowDown);
    let list = u.get_by_role(Role::ListBox).rect();
    let row = u.rect("Row 50");
    assert!((row.center().y - list.center().y).abs() <= row.height() / 2.0, "{row} in {list}");
}

#[test]
fn an_automatic_highlight_moves_to_the_new_first_result() {
    let mut u = user(|s| (s.from, s.auto, s.results) = (From::Fixed, true, cities()));
    enter(&mut u);
    u.type_text("o");
    assert_eq!(s(&mut u).highlighted, Some(0));
    s(&mut u).results.reverse();
    u.settle();
    let first = s(&mut u).results[0].key;
    assert_eq!(s(&mut u).highlighted, Some(first), "though the old first is still there");
}

#[test]
fn a_new_name_of_the_choice_leaves_what_is_being_typed_alone() {
    for typing in [false, true] {
        let mut u = user(|s| (s.from, s.results, s.one) = (From::Fixed, cities(), Some(4)));
        enter(&mut u);
        if typing {
            u.key(Key::End);
            u.key(Key::Backspace);
            u.type_text("o");
        }
        assert_eq!(text(&u), "Oslo");
        s(&mut u).results[4] = Item::new(4, "Oslo, Norway");
        u.settle();
        assert_eq!(text(&u), if typing { "Oslo" } else { "Oslo, Norway" });
    }
}

#[test]
fn base_ui_the_users_highlight_stays_on_its_option_when_results_are_reordered() {
    for multiple in [false, true] {
        let mut u = user(|s| (s.from, s.multiple, s.auto, s.results) = (From::Fixed, multiple, true, cities()));
        enter(&mut u);
        u.type_text("x");
        u.key(Key::ArrowDown);
        assert_eq!(s(&mut u).highlighted, Some(1), "{multiple}");
        s(&mut u).results.reverse();
        u.settle();
        assert_eq!(s(&mut u).highlighted, Some(1), "{multiple}");
        u.key(Key::Enter);
        assert_eq!((s(&mut u).one, s(&mut u).many.clone()), if multiple { (None, one_of(1)) } else { (Some(1), Selection::new()) });
    }
}

fn one_of(key: usize) -> Selection<usize> {
    let all = Collection::new(cities());
    let mut s = Selection::new();
    s.toggle(&all, &bisque_ui::core::SelectionConfig::MULTIPLE, &key);
    s
}

#[test]
fn base_ui_the_highlight_is_scrolled_to_when_results_move_it() {
    let many: Vec<Item<usize>> = (0..200).map(|i| Item::new(i, format!("Item {i}"))).collect();
    let mut u = user(|s| (s.from, s.results) = (From::Fixed, many));
    enter(&mut u);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    assert_eq!(s(&mut u).highlighted, Some(1));
    s(&mut u).results.reverse();
    u.settle();
    assert_eq!(s(&mut u).highlighted, Some(1));
    assert!(s(&mut u).in_view.contains(&198), "{:?}", s(&mut u).in_view);
}

#[test]
fn hovering_a_row_cut_off_at_the_edge_does_not_scroll_it() {
    let many: Vec<Item<usize>> = (0..200).map(|i| Item::new(i, format!("Item {i}"))).collect();
    let mut u = user(|s| (s.from, s.results) = (From::Fixed, many));
    enter(&mut u);
    u.key(Key::ArrowDown);
    // Ten rows fit exactly: scroll by half a row, so that the last one is cut off.
    let list = u.rect("Item 0");
    u.wheel_at(list.center(), egui::vec2(0.0, -12.0));
    u.settle();
    let first = u.rect("Item 3");
    assert!(first.top() < list.top() + 3.0 * list.height(), "scrolled");
    u.hover_at(egui::pos2(390.0, 5.0));
    u.hover_at(egui::pos2(list.center().x, list.top() + 238.0));
    let last = s(&mut u).highlighted.expect("a row there");
    let row = u.rect(&format!("Item {last}"));
    assert!(last > 5 && row.bottom() > list.top() + 240.0, "cut off: {row:?}");
    u.frames(3);
    assert_eq!(u.rect("Item 3"), first);
}

#[test]
fn old_results_are_not_highlighted_while_new_ones_load() {
    // Enter would choose something for the text before.
    let mut u = user(|s| (s.from, s.auto, s.results) = (From::Fixed, true, cities()));
    enter(&mut u);
    u.type_text("p");
    assert_eq!(s(&mut u).highlighted, Some(0));
    s(&mut u).loading = true;
    u.settle();
    assert_eq!(s(&mut u).highlighted, None);
    // What the user highlights is theirs.
    u.key(Key::ArrowDown);
    assert_eq!(s(&mut u).highlighted, Some(0));
    u.frames(3);
    assert_eq!(s(&mut u).highlighted, Some(0));
    u.key(Key::ArrowLeft);
    let st = s(&mut u);
    (st.loading, st.results) = (false, vec![Item::new(5, "Paris")]);
    u.settle();
    assert_eq!(s(&mut u).highlighted, None, "the caret was moved: no highlight until the text changes");
    u.type_text("a");
    assert_eq!(s(&mut u).highlighted, Some(5));
}

#[test]
fn a_moved_caret_keeps_the_automatic_highlight_away_when_results_change() {
    let mut u = user(|s| (s.from, s.auto, s.results) = (From::Fixed, true, cities()));
    enter(&mut u);
    u.type_text("p");
    u.key(Key::ArrowLeft);
    s(&mut u).results.reverse();
    u.settle();
    assert_eq!(s(&mut u).highlighted, None);
}

#[test]
fn base_ui_what_is_chosen_keeps_its_name_when_results_do_not_hold_it() {
    let mut u = user(|s| (s.from, s.one) = (From::App, Some(5)));
    assert_eq!(text(&u), "Paris");
    enter(&mut u);
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("os");
    assert_eq!(options(&mut u), ["Oslo"]);
    u.key(Key::Escape);
    assert_eq!((text(&u), s(&mut u).one), ("Paris".to_owned(), Some(5)));
    // Results are gone altogether.
    (s(&mut u).from, s(&mut u).results) = (From::Fixed, vec![]);
    u.settle();
    u.type_text("zz");
    u.tab();
    assert_eq!((text(&u), s(&mut u).one), ("Paris".to_owned(), Some(5)));
}

#[test]
fn base_ui_a_choice_from_before_is_named_by_the_app_or_by_later_results() {
    let mut u = user(|s| (s.from, s.one, s.known) = (From::Fixed, Some(9), vec![Item::new(9, "Tokyo")]));
    assert_eq!(text(&u), "Tokyo");
    s(&mut u).results = vec![Item::new(9, "Tokyo (HND)")];
    u.settle();
    assert_eq!(text(&u), "Tokyo (HND)", "the newer name");

    // Without a name it is empty until one arrives.
    let mut u = user(|s| (s.from, s.one) = (From::Fixed, Some(9)));
    assert_eq!(text(&u), "");
    s(&mut u).results = vec![Item::new(9, "Tokyo")];
    u.settle();
    assert_eq!(text(&u), "Tokyo");
    // Not over what the user is writing.
    enter(&mut u);
    u.type_text("To");
    s(&mut u).results = vec![Item::new(9, "Tokio")];
    u.settle();
    assert_eq!(text(&u), "TokyoTo");
    u.key(Key::Escape);
    assert_eq!(text(&u), "Tokio");
    assert_eq!(s(&mut u).log, [""; 0]);
}

#[test]
fn base_ui_several_choices_keep_their_chips_and_order_while_searching() {
    let mut u = user(|s| (s.from, s.multiple, s.chips) = (From::App, true, true));
    enter(&mut u);
    for (search, name) in [("par", "Paris"), ("ber", "Berlin"), ("os", "Oslo")] {
        u.type_text(search);
        assert_eq!(options(&mut u), [name]);
        u.key(Key::ArrowDown);
        u.key(Key::Enter);
        assert_eq!(text(&u), "");
    }
    assert_eq!(s(&mut u).log, ["toggled 5", "toggled 0", "toggled 4"]);
    u.type_text("mad");
    assert_eq!(options(&mut u), ["Madrid"]);
    let about = |u: &User<'static, S>| u.find("City").accesskit_node().description().unwrap_or_default();
    assert_eq!(about(&u), "Paris, Berlin, Oslo", "in the order they were chosen, not the results'");
    // Backspace takes the last one, which no result holds.
    for _ in 0..3 {
        u.key(Key::Backspace);
    }
    u.key(Key::Backspace);
    assert_eq!(s(&mut u).log.last().unwrap(), "toggled 4");
    assert_eq!(about(&u), "Paris, Berlin");
    assert!(u.exists("Remove Berlin") && !u.exists("Remove Oslo"));
}

#[test]
fn chips_of_known_items_are_there_from_the_first_frame() {
    let mut s = state();
    (s.from, s.multiple, s.chips, s.many) = (From::Fixed, true, true, Selection::from_keys([9]));
    s.known = vec![Item::new(9, "Tokyo")];
    let mut tops = Vec::new();
    let h = Harness::builder().with_size(egui::vec2(400.0, 420.0)).build_ui_state(
        move |ui: &mut Ui, s: &mut S| {
            scene(ui, s);
            tops.push(ui.cursor().top());
            assert!(tops.iter().all(|t| *t == tops[0]), "the page moved: {tops:?}");
        },
        s,
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    assert!(u.exists("Tokyo"));
}

#[test]
fn base_ui_the_highlight_waits_for_results() {
    let results = || vec![Item::new(3, "Madrid"), Item::new(5, "Paris"), Item::new(4, "Oslo")];
    // Opened by the button, Down and Up, with and without a choice.
    for (one, down, up, trigger) in [(Some(5), 5, 5, Some(5)), (None, 3, 4, None)] {
        for (how, expected) in [(Some(Key::ArrowDown), Some(down)), (Some(Key::ArrowUp), Some(up)), (None, trigger)] {
            let mut u = user(|s| (s.from, s.one, s.loading) = (From::Fixed, one, true));
            enter(&mut u);
            match how {
                Some(key) => u.key(key),
                None => {
                    let at = button(&mut u);
                    u.click_at(at);
                }
            }
            assert_eq!((s(&mut u).open, s(&mut u).highlighted), (true, None));
            (s(&mut u).results, s(&mut u).loading) = (results(), false);
            u.settle();
            assert_eq!(s(&mut u).highlighted, expected, "{one:?} {how:?}");
            // Only once.
            s(&mut u).results.insert(0, Item::new(0, "Berlin"));
            u.settle();
            assert_eq!(s(&mut u).highlighted, expected);
        }
    }
    // Not after the user went on to type.
    let mut u = user(|s| (s.from, s.loading) = (From::Fixed, true));
    enter(&mut u);
    u.key(Key::ArrowDown);
    u.type_text("o");
    (s(&mut u).results, s(&mut u).loading) = (results(), false);
    u.settle();
    assert_eq!(s(&mut u).highlighted, None);
}

#[test]
fn ariakit_alt_down_on_an_open_list_does_nothing() {
    let mut u = user(|_| {});
    enter(&mut u);
    for _ in 0..2 {
        u.chord(Modifiers::ALT, Key::ArrowDown);
        assert_eq!((s(&mut u).open, s(&mut u).highlighted), (true, None));
    }
}

// --- A filter of the app's own ---------------------------------------------------------------------

#[test]
fn base_ui_a_filter_can_match_more_than_the_label() {
    let mut u = user(|s| s.by_country = true);
    enter(&mut u);
    u.type_text("spa");
    assert_eq!(options(&mut u), ["Madrid"]);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((s(&mut u).one, text(&u)), (Some(3), "Madrid".to_owned()));
    u.key(Key::ArrowDown);
    assert_eq!(options(&mut u).len(), 6, "all again after a choice");
}

// --- The text and custom values --------------------------------------------------------------------

#[test]
fn react_aria_custom_text_takes_the_place_of_the_choice() {
    for leave in [Key::Tab, Key::Enter] {
        let mut u = user(|s| (s.custom, s.bind, s.one) = (true, true, Some(5)));
        assert_eq!(s(&mut u).text, "Paris");
        enter(&mut u);
        u.type_text("ville");
        assert_eq!(s(&mut u).text, "Parisville");
        assert_eq!(s(&mut u).one, Some(5), "still writing");
        u.key(leave);
        assert_eq!((s(&mut u).one, s(&mut u).text.as_str()), (None, "Parisville"), "{leave:?}");
        assert_eq!(s(&mut u).log, ["None Custom"]);
    }
}

#[test]
fn react_aria_leaving_the_text_of_the_choice_alone_changes_nothing() {
    let mut u = user(|s| (s.custom, s.one) = (true, Some(5)));
    enter(&mut u);
    u.key(Key::ArrowDown);
    u.tab();
    u.tab();
    assert_eq!((s(&mut u).one, s(&mut u).log.len()), (Some(5), 0));
}

#[test]
fn zag_enter_with_custom_text_reaches_the_app_on_the_first_press() {
    let mut u = user(|s| (s.custom, s.bind) = (true, true));
    enter(&mut u);
    u.type_text("Pari");
    assert!(s(&mut u).open);
    u.key(Key::Enter);
    assert_eq!(s(&mut u).left, [Key::Enter]);
    assert_eq!((s(&mut u).open, s(&mut u).text.as_str()), (false, "Pari"));
    // With a highlight it chooses, and nothing else.
    u.type_text("s");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((s(&mut u).left.len(), s(&mut u).one), (1, Some(5)));
}

#[test]
fn zag_enter_without_custom_text_only_closes_the_list() {
    let mut u = user(|s| s.auto = true);
    enter(&mut u);
    u.type_text("par");
    u.key(Key::Enter);
    assert_eq!((s(&mut u).one, s(&mut u).left.len()), (Some(5), 0));
    u.key(Key::Enter);
    assert_eq!(s(&mut u).left, [Key::Enter], "closed: the form's");
}

#[test]
fn react_stately_the_app_can_set_the_text() {
    let mut u = user(|s| s.bind = true);
    s(&mut u).text = "os".to_owned();
    u.settle();
    assert_eq!(text(&u), "os");
    assert!(!s(&mut u).open);
    enter(&mut u);
    u.type_text("l");
    assert_eq!((text(&u), options(&mut u)), ("osl".to_owned(), vec!["Oslo".to_owned()]));
    // While the list is open it is filtered by it.
    s(&mut u).text = "li".to_owned();
    u.settle();
    assert_eq!(options(&mut u), ["Berlin", "Lisbon"]);
    // Typing goes on at its end.
    u.type_text("s");
    assert_eq!((text(&u), options(&mut u)), ("lis".to_owned(), vec!["Lisbon".to_owned()]));
}

#[test]
fn a_text_the_app_starts_with_is_kept_beside_the_name_of_the_choice() {
    let u = user(|s| (s.bind, s.custom, s.text) = (true, true, "Atlantis".to_owned()));
    assert_eq!(text(&u), "Atlantis");
    let mut u = user(|s| (s.bind, s.one) = (true, Some(4)));
    assert_eq!((text(&u), s(&mut u).text.as_str()), ("Oslo".to_owned(), "Oslo"));
}

#[test]
fn zag_the_input_can_be_emptied_after_a_choice() {
    let mut u = user(|s| {
        s.bind = true;
        s.after_choice = |one, text| {
            *one = None;
            text.clear();
        };
    });
    enter(&mut u);
    for name in ["Paris", "Oslo"] {
        u.type_text(name);
        u.key(Key::ArrowDown);
        u.key(Key::Enter);
        assert_eq!((text(&u), s(&mut u).one, s(&mut u).query.as_str()), (String::new(), None, ""));
    }
    assert_eq!(s(&mut u).log, ["Some(5) Enter", "Some(4) Enter"]);
    assert_eq!(u.focused_role(), Some(Role::EditableComboBox));
}

#[test]
fn react_aria_long_text_scrolls_in_the_input_without_closing_the_list() {
    let mut u = user(|s| s.custom = true);
    enter(&mut u);
    u.type_text(&"o very long text ".repeat(20));
    assert!(s(&mut u).open);
    let field = u.rect("City");
    for x in [field.left() + 10.0, field.center().x] {
        u.click_at(egui::pos2(x, field.center().y));
        u.key(Key::Home);
        assert!(s(&mut u).open);
        assert_eq!(u.rect("City"), field);
    }
}

// --- What the app is told --------------------------------------------------------------------------

#[test]
fn react_stately_the_app_knows_why_the_list_is_open() {
    let mut u = user(|_| {});
    enter(&mut u);
    assert_eq!(s(&mut u).reason, None);
    u.type_text("o");
    assert_eq!(s(&mut u).reason, Some(OpenReason::Typing));
    u.key(Key::Escape);
    assert_eq!(s(&mut u).reason, None);
    u.key(Key::ArrowDown);
    assert_eq!(s(&mut u).reason, Some(OpenReason::Arrow));
    u.key(Key::Escape);
    let at = button(&mut u);
    u.click_at(at);
    assert_eq!(s(&mut u).reason, Some(OpenReason::Trigger));
}

#[test]
fn base_ui_the_app_knows_which_option_is_highlighted() {
    let mut u = user(|_| {});
    enter(&mut u);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    assert_eq!(s(&mut u).highlighted, Some(1));
    let at = u.rect("Oslo").center();
    u.hover_at(at - egui::vec2(20.0, 0.0));
    u.hover_at(at);
    assert_eq!(s(&mut u).highlighted, Some(4));
    // Ariakit: it stays when the pointer leaves.
    u.hover_at(egui::pos2(390.0, 410.0));
    assert_eq!(s(&mut u).highlighted, Some(4));
    u.type_text("o");
    assert_eq!(s(&mut u).highlighted, None, "typing clears it");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!(s(&mut u).highlighted, None, "closed");
}

#[test]
fn ariakit_a_press_on_the_input_drops_the_highlight() {
    let mut u = user(|_| {});
    enter(&mut u);
    u.type_text("o");
    u.key(Key::ArrowDown);
    assert!(s(&mut u).highlighted.is_some());
    let field = u.rect("City").left_center() + egui::vec2(12.0, 0.0);
    u.click_at(field);
    assert_eq!((s(&mut u).highlighted, s(&mut u).open), (None, true));
    u.key(Key::Enter);
    assert_eq!(s(&mut u).one, None);
}

#[test]
fn base_ui_the_look_knows_the_side_of_the_list_and_when_it_is_empty() {
    for (top, side) in [(0.0, Side::Bottom), (330.0, Side::Top)] {
        let mut u = user(|s| s.top = top);
        assert_eq!((s(&mut u).look.input.side, s(&mut u).look.trigger.side), (None, None));
        enter(&mut u);
        u.key(Key::ArrowDown);
        assert_eq!((s(&mut u).look.input.side, s(&mut u).look.trigger.side), (Some(side), Some(side)));
        assert!(!s(&mut u).look.input.empty && s(&mut u).look.trigger.open);
        u.type_text("zz");
        assert!(s(&mut u).look.input.empty);
        u.key(Key::Escape);
        assert_eq!((s(&mut u).look.input.side, s(&mut u).look.input.empty), (None, false));
    }
}

#[test]
fn spectrum_more_options_can_be_loaded_near_the_end() {
    let page = |n: std::ops::Range<usize>| n.map(|i| Item::new(i, format!("Item {i}"))).collect::<Vec<_>>();
    let mut u = user(|s| (s.from, s.results) = (From::Fixed, page(0..30)));
    enter(&mut u);
    u.key(Key::ArrowDown);
    assert!(s(&mut u).in_view.start == 0 && s(&mut u).in_view.end < 30, "{:?}", s(&mut u).in_view);
    u.key(Key::PageDown);
    u.key(Key::PageDown);
    u.key(Key::PageDown);
    assert_eq!((s(&mut u).in_view.end, s(&mut u).highlighted), (30, Some(29)));
    let row = u.rect("Item 29");
    s(&mut u).results.extend(page(30..60));
    u.settle();
    assert_eq!((u.rect("Item 29"), s(&mut u).highlighted), (row, Some(29)), "nothing moves");
    u.key(Key::ArrowDown);
    assert_eq!(s(&mut u).highlighted, Some(30));
    assert_eq!(bisque_test::set_position(&u.find("Item 30").accesskit_node()), Some((31, 60)));
    u.key(Key::Escape);
    assert_eq!(s(&mut u).in_view, 0..0);
}

// --- Press the button, drag to an option, let go ---------------------------------------------------

#[test]
fn base_ui_press_drag_and_release_chooses() {
    for multiple in [false, true] {
        let mut u = user(|s| s.multiple = multiple);
        let at = button(&mut u);
        u.press_at(at, PointerButton::Primary);
        assert!(s(&mut u).open, "on the way down");
        let option = u.rect("Lisbon").center();
        u.hover_at(option);
        assert_eq!(s(&mut u).highlighted, Some(1));
        assert_eq!(s(&mut u).log.len(), 0);
        u.release_at(option, PointerButton::Primary);
        assert_eq!(s(&mut u).log, [if multiple { "toggled 1" } else { "Some(1) Option(Mouse)" }]);
        assert_eq!(s(&mut u).open, multiple);
        assert_eq!(u.focused_role(), Some(Role::EditableComboBox));
    }
}

#[test]
fn base_ui_a_drag_keeps_what_was_typed_out_of_the_way_and_a_disabled_option_is_not_chosen() {
    let mut u = user(|s| {
        s.from = From::Fixed;
        s.results = vec![Item::new(0, "Berlin").disabled(true), Item::new(1, "Lisbon")];
    });
    let at = button(&mut u);
    u.press_at(at, PointerButton::Primary);
    let option = u.rect("Berlin").center();
    u.hover_at(option);
    u.release_at(option, PointerButton::Primary);
    assert_eq!((s(&mut u).open, s(&mut u).one), (true, None));
    // The gesture is over: this press is a new one.
    let option = u.rect("Lisbon").center();
    u.click_at(option);
    assert_eq!(s(&mut u).log, ["Some(1) Option(Mouse)"]);
}

#[test]
fn base_ui_released_near_the_button_the_list_stays_and_farther_it_closes() {
    for (off, open) in [(0.0, true), (4.0, true), (7.0, false), (60.0, false)] {
        let mut u = user(|_| {});
        let r = u.rect("Show suggestions");
        u.press_at(r.center(), PointerButton::Primary);
        let to = egui::pos2(r.right() + off, r.center().y);
        u.hover_at(to);
        u.release_at(to, PointerButton::Primary);
        assert_eq!((s(&mut u).open, s(&mut u).log.len()), (open, 0), "{off}");
        assert_eq!(u.focused_role(), Some(Role::EditableComboBox), "{off}");
    }
}

/// Quick, and let go three points beside the button: a click for egui, which takes the focus from the field.
#[test]
fn a_shaky_click_on_the_edge_of_the_button_keeps_the_focus() {
    let mut u = user(|_| {});
    let r = u.rect("Show suggestions");
    let (from, to) = (egui::pos2(r.right() - 1.0, r.center().y), egui::pos2(r.right() + 3.0, r.center().y));
    for (pos, pressed) in [(from, true), (to, false)] {
        u.harness().event(Event::PointerMoved(pos));
        u.harness().event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        u.harness().step();
    }
    u.settle();
    assert_eq!((s(&mut u).open, u.focused_role()), (true, Some(Role::EditableComboBox)));
}

#[test]
fn base_ui_a_press_that_never_ended_does_not_spoil_the_next_drag() {
    let mut u = user(|_| {});
    let at = button(&mut u);
    u.press_at(at, PointerButton::Primary);
    u.key(Key::Escape);
    assert!(!s(&mut u).open);
    let far = egui::pos2(390.0, 410.0);
    u.release_at(far, PointerButton::Primary);
    assert!(!s(&mut u).open);
    u.press_at(at, PointerButton::Primary);
    let option = u.rect("Berlin").center();
    u.hover_at(option);
    u.release_at(option, PointerButton::Primary);
    assert_eq!(s(&mut u).log, ["Some(0) Option(Mouse)"]);
}

#[test]
fn a_whole_click_on_the_button_in_one_frame_opens_and_the_next_closes() {
    let mut u = user(|_| {});
    let at = button(&mut u);
    let press = |pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    for open in [true, false, true] {
        u.one_frame([Event::PointerMoved(at), press(true), press(false)]);
        u.settle();
        assert_eq!(s(&mut u).open, open);
    }
    // And a finger opens on the way up.
    u.key(Key::Escape);
    u.touch_down(at);
    assert!(!s(&mut u).open);
    u.touch_up(at);
    assert!(s(&mut u).open);
}

// --- In a dialog ------------------------------------------------------------------------------------

#[test]
fn base_ui_in_a_dialog_a_choice_keeps_it_and_escape_closes_one_at_a_time() {
    let mut u = user(|s| s.in_dialog = true);
    enter(&mut u);
    u.type_text("par");
    let option = u.rect("Paris").center();
    u.click_at(option);
    assert_eq!((s(&mut u).one, s(&mut u).dialog), (Some(5), true));
    u.key(Key::ArrowDown);
    assert_eq!((s(&mut u).open, s(&mut u).highlighted), (true, Some(5)));
    u.key(Key::Escape);
    assert_eq!((s(&mut u).open, s(&mut u).dialog), (false, true));
    u.key(Key::Escape);
    assert!(!s(&mut u).dialog);
}

#[test]
fn base_ui_a_dialog_can_close_with_the_choice_and_starts_afresh() {
    let mut u = user(|s| s.in_dialog = true);
    enter(&mut u);
    u.type_text("os");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    s(&mut u).dialog = false;
    u.settle();
    assert_eq!(s(&mut u).one, Some(4));
    s(&mut u).dialog = true;
    u.settle();
    enter(&mut u);
    assert_eq!((text(&u), s(&mut u).open), ("Oslo".to_owned(), false));
    u.key(Key::ArrowDown);
    assert_eq!((options(&mut u).len(), s(&mut u).highlighted), (6, Some(4)));
}

#[test]
fn base_ui_escape_on_a_closed_empty_multiple_is_left_for_the_dialog() {
    let mut u = user(|s| (s.in_dialog, s.multiple) = (true, true));
    enter(&mut u);
    u.key(Key::Escape);
    assert!(!s(&mut u).dialog);
}

#[test]
fn a_press_on_the_button_dragged_out_of_a_dialog_only_closes_the_list() {
    let mut u = user(|s| s.in_dialog = true);
    let at = button(&mut u);
    u.press_at(at, PointerButton::Primary);
    u.hover_at(egui::pos2(5.0, 415.0));
    u.release_at(egui::pos2(5.0, 415.0), PointerButton::Primary);
    assert_eq!((s(&mut u).open, s(&mut u).dialog), (false, true));
}

// --- Input methods ---------------------------------------------------------------------------------

#[test]
fn ariakit_a_composition_goes_on_while_results_change() {
    let mut u = user(|s| (s.from, s.auto) = (From::App, true));
    enter(&mut u);
    let ime = |t: &str| Event::Ime(ImeEvent::Preedit { text: t.to_owned(), active_range_chars: None });
    u.one_frame([ime("o")]);
    u.settle();
    assert_eq!((text(&u), s(&mut u).open), ("o".to_owned(), true));
    u.one_frame([ime("os")]);
    u.settle();
    assert_eq!((text(&u), options(&mut u)), ("os".to_owned(), vec!["Oslo".to_owned()]));
    assert_eq!(u.focused_role(), Some(Role::EditableComboBox));
    // Enter takes the candidate, not the option.
    u.key(Key::Enter);
    assert_eq!(s(&mut u).one, None);
    u.one_frame([Event::Ime(ImeEvent::Commit("os".to_owned()))]);
    u.settle();
    assert_eq!((text(&u), s(&mut u).highlighted), ("os".to_owned(), Some(4)));
    u.key(Key::Enter);
    assert_eq!(s(&mut u).one, Some(4));
}

#[test]
fn base_ui_an_empty_composition_shows_everything_again_without_a_highlight() {
    let mut u = user(|_| {});
    enter(&mut u);
    let ime = |t: &str| Event::Ime(ImeEvent::Preedit { text: t.to_owned(), active_range_chars: None });
    u.one_frame([ime("os")]);
    u.settle();
    assert_eq!(options(&mut u), ["Oslo"]);
    u.one_frame([ime("")]);
    u.settle();
    assert_eq!((text(&u), options(&mut u).len(), s(&mut u).highlighted), (String::new(), 6, None));
}

// --- Focus -------------------------------------------------------------------------------------------

#[test]
fn base_ui_the_app_can_send_the_focus_elsewhere_after_a_choice() {
    let mut chosen = None;
    let h = Harness::builder().with_size(egui::vec2(300.0, 300.0)).build_ui(move |ui| {
        let items = cities();
        let out = Combobox::new("City", &items, &mut chosen).show(ui, &mut Wireframe);
        let next = Button::new("Next").show(ui, |ui, _| ui.label("Next"));
        if out.changed.is_some_and(|c| c.reason != SelectReason::Tab) {
            next.response.request_focus();
        }
    });
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab_to("City");
    u.key(Key::ArrowDown);
    let option = u.rect("Oslo").center();
    u.click_at(option);
    assert_eq!(u.focused().as_deref(), Some("Next"));
}

// --- Anything at all ---------------------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
    fn coin(&mut self) -> bool {
        self.next(2) == 0
    }
}

#[test]
fn random_input_with_results_from_the_app() {
    for seed in 1..=12u64 {
        let mut r = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let mut u = user(|s| {
            s.from = if r.next(5) > 0 { From::App } else { From::Combobox };
            (s.multiple, s.chips, s.auto, s.custom, s.bind, s.reversed) = (r.coin(), r.coin(), r.coin(), r.coin(), r.coin(), r.coin());
        });
        enter(&mut u);
        for step in 0..60 {
            match r.next(12) {
                0..=2 => u.type_text(["o", "li", "z", " "][r.next(4)]),
                3 => u.key(Key::Backspace),
                4 => u.key(Key::Enter),
                5 => u.key(Key::Escape),
                6 | 7 => u.key([Key::ArrowDown, Key::ArrowUp, Key::PageDown, Key::ArrowLeft][r.next(4)]),
                8 => s(&mut u).loading = r.coin(),
                9 => {
                    let to = Pos2::new(r.next(400) as f32, r.next(420) as f32);
                    let at = button(&mut u);
                    u.press_at(at, PointerButton::Primary);
                    u.hover_at(to);
                    u.release_at(to, PointerButton::Primary);
                }
                10 => {
                    let to = Pos2::new(r.next(400) as f32, r.next(420) as f32);
                    u.click_at(to);
                }
                _ => u.tab(),
            }
            u.settle();
            let bound = s(&mut u).bind;
            if bound {
                assert_eq!(s(&mut u).text.clone(), text(&u), "seed {seed} step {step}");
            }
            // Whatever is chosen has its name.
            let one = s(&mut u).one;
            if let (Some(k), false, "") = (one, s(&mut u).open, s(&mut u).query.clone().as_str()) {
                if u.focused_role() != Some(Role::EditableComboBox) {
                    assert_eq!(text(&u), CITIES[k], "seed {seed} step {step}");
                }
            }
        }
    }
}

#[test]
fn base_ui_results_in_sections_come_and_go_with_the_query() {
    let world = [("Fruit", vec!["Apple", "Banana"]), ("Vegetables", vec!["Carrot"])];
    let (mut query, mut chosen) = (String::new(), Some("Banana"));
    let h = Harness::builder().with_size(egui::vec2(300.0, 300.0)).build_ui(move |ui| {
        let found = world.iter().map(|(title, names)| {
            let names = names.iter().filter(|n| n.to_lowercase().contains(&query));
            (title.to_string(), names.map(|n| Item::new(*n, *n)).collect::<Vec<_>>())
        });
        let found = Collection::with_sections(found.filter(|(_, items)| !items.is_empty()));
        query = Combobox::new("Food", &found, &mut chosen).filtered(false).show(ui, &mut Wireframe).query;
    });
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    let groups = |u: &User<'static, ()>| ["Fruit", "Vegetables"].map(|g| u.exists(g));
    u.tab_to("Food");
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("car");
    u.settle();
    assert_eq!(groups(&u), [false, true]);
    u.type_text("zz");
    u.settle();
    assert_eq!(groups(&u), [false, false]);
    u.key(Key::Escape);
    u.key(Key::ArrowDown);
    u.settle();
    assert_eq!(groups(&u), [true, true]);
    let field = u.find("Food");
    let active = field.accesskit_node().active_descendant().and_then(|n| n.label());
    assert_eq!((field.accesskit_node().value().as_deref(), active.as_deref()), (Some("Banana"), Some("Banana")));
}
