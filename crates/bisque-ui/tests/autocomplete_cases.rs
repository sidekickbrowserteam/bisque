//! Autocomplete: the reference tests that `autocomplete.rs` didn't have. Ledger:
//! `spec/ported/autocomplete.tsv`.

use bisque_test::User;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Autocomplete, Item};
use egui::accesskit::Role;
use egui::{Event, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    items: Vec<Item<usize>>,
    value: String,
    inline: bool,
    auto: bool,
    filtered: bool,
    read_only: bool,
    clearable: bool,
    on_click: bool,
}

fn items(names: &[&str]) -> Vec<Item<usize>> {
    names.iter().enumerate().map(|(i, n)| Item::new(i, *n)).collect()
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    bisque_ui::Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let field = Autocomplete::new("Search", &s.items, &mut s.value).inline(s.inline).auto_highlight(s.auto).filtered(s.filtered);
    field.read_only(s.read_only).clearable(s.clearable).open_on_click(s.on_click).show(ui, &mut Wireframe);
    ui.add_space(250.0);
    bisque_ui::Button::new("After").show(ui, |ui, _| ui.label("After"));
}

type U = User<'static, S>;

fn start(f: impl FnOnce(&mut S)) -> U {
    let mut s = S {
        items: items(&["Apple", "Apricot", "Banana", "Cherry"]),
        value: String::new(),
        inline: false,
        auto: false,
        filtered: true,
        read_only: false,
        clearable: false,
        on_click: false,
    };
    f(&mut s);
    let h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u.tab_to("Search");
    u
}

fn text(u: &U) -> String {
    u.get_by_role(Role::EditableComboBox).value().unwrap_or_default()
}

fn active(u: &U) -> Option<String> {
    u.get_by_role(Role::EditableComboBox).accesskit_node().active_descendant()?.label()
}

fn options(u: &U) -> Vec<String> {
    u.query_all_by_role(Role::ListBoxOption).filter_map(|n| n.accesskit_node().label()).collect()
}

fn is_open(u: &U) -> bool {
    u.query_by_role(Role::ListBox).is_some()
}

#[test]
fn react_aria_a_caret_key_leaves_the_list_and_editing_starts_it_afresh() {
    for how in [Event::Paste("ap".into()), Event::Key { key: Key::Backspace, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]
    {
        let mut u = start(|_| {});
        u.type_text("ap");
        u.key(Key::ArrowDown);
        u.key(Key::ArrowDown);
        assert_eq!(active(&u).as_deref(), Some("Apricot"));
        u.one_frame([how.clone()]);
        u.settle();
        assert_eq!(active(&u), None, "{how:?}");
    }
}

#[test]
fn react_aria_only_disabled_matches_highlight_nothing() {
    let mut u = start(|s| {
        s.auto = true;
        s.items = vec![Item::new(0, "Apple").disabled(true), Item::new(1, "Apricot").disabled(true), Item::new(2, "Banana")];
    });
    u.type_text("ap");
    assert_eq!((options(&u).len(), active(&u)), (2, None));
    u.key(Key::ArrowDown);
    assert_eq!(active(&u), None);
    u.key(Key::Enter);
    assert_eq!(text(&u), "ap");
    // Back over it, and to something that can be chosen.
    u.key(Key::Backspace);
    u.key(Key::Backspace);
    u.type_text("b");
    assert_eq!(active(&u).as_deref(), Some("Banana"));
}

#[test]
fn base_ui_the_highlight_stays_when_the_pointer_leaves() {
    let mut u = start(|_| {});
    u.type_text("a");
    let at = u.rect("Apricot").center();
    u.hover_at(at - egui::vec2(10.0, 0.0));
    u.hover_at(at);
    assert_eq!(active(&u).as_deref(), Some("Apricot"));
    u.hover("After");
    assert_eq!(active(&u).as_deref(), Some("Apricot"));
    u.key(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Banana"), "the keys go on from it");
    assert_eq!(text(&u), "a");
}

#[test]
fn base_ui_typing_scrolls_the_list_to_its_top() {
    let many: Vec<String> = (0..200).map(|i| format!("Item {i}")).collect();
    let names: Vec<&str> = many.iter().map(String::as_str).collect();
    let mut u = start(|s| s.items = items(&names));
    u.type_text("item");
    u.key(Key::ArrowUp);
    u.settle();
    assert_eq!(active(&u).as_deref(), Some("Item 199"));
    assert!(!options(&u).contains(&"Item 0".to_owned()));
    u.type_text(" ");
    u.settle();
    assert_eq!(options(&u)[0], "Item 0");
    let list = u.get_by_role(Role::ListBox).rect();
    assert!(list.contains_rect(u.rect("Item 0")), "{list:?} {:?}", u.rect("Item 0"));
}

#[test]
fn base_ui_read_only_takes_nothing() {
    for inline in [false, true] {
        let mut u = start(|s| (s.read_only, s.inline, s.value) = (true, inline, "ap".into()));
        assert_eq!(u.get_by_role(Role::EditableComboBox).accesskit_node().data().auto_complete(), None);
        u.type_text("x");
        u.key(Key::ArrowDown);
        u.key(Key::ArrowDown);
        u.key(Key::Enter);
        assert_eq!((u.state().value.as_str(), text(&u).as_str()), ("ap", "ap"), "inline {inline}");
        if !is_open(&u) {
            u.key(Key::ArrowDown);
        }
        if options(&u).contains(&"Apricot".to_owned()) {
            u.click("Apricot");
        }
        assert_eq!(u.state().value, "ap", "inline {inline}");
    }
    // Turned on while a suggestion is shown but not taken.
    let mut u = start(|s| s.inline = true);
    u.type_text("ap");
    u.key(Key::ArrowDown);
    assert_eq!((text(&u).as_str(), u.state().value.as_str()), ("Apple", "ap"));
    u.state_mut().read_only = true;
    u.settle();
    assert_eq!((text(&u).as_str(), u.state().value.as_str()), ("ap", "ap"));
    u.state_mut().read_only = false;
    u.settle();
    u.tab();
    assert_eq!((text(&u).as_str(), u.state().value.as_str()), ("ap", "ap"), "it doesn't come back");
}

#[test]
fn base_ui_the_clear_button_clears_the_text() {
    let mut u = start(|s| s.clearable = true);
    assert!(!u.exists("Clear"));
    u.type_text("ap");
    u.click("Clear");
    u.settle();
    assert_eq!((u.state().value.as_str(), is_open(&u), u.exists("Clear")), ("", false, false));
    assert_eq!(u.focused().as_deref(), Some("Search"));
    u.type_text("b");
    assert_eq!(options(&u), ["Banana"]);
}

#[test]
fn base_ui_choosing_and_typing_again() {
    let mut u = start(|_| {});
    u.type_text("ap");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((u.state().value.as_str(), is_open(&u)), ("Apple", false));
    // Open again: what was chosen isn't marked, the text is the value.
    u.key(Key::ArrowDown);
    assert!(is_open(&u));
    assert_eq!(u.query_all_by_role(Role::ListBoxOption).filter(|n| n.accesskit_node().data().is_selected() == Some(true)).count(), 0);
    u.key(Key::Escape);
    u.type_text("s");
    u.tab();
    assert_eq!((is_open(&u), u.state().value.as_str(), u.focused().as_deref()), (false, "Apples", Some("After")));
}

#[test]
fn base_ui_a_highlight_goes_with_its_item() {
    // The pointer's or the keyboard's, when other suggestions arrive.
    for inline in [false, true] {
        let mut u = start(|s| (s.filtered, s.inline) = (false, inline));
        u.type_text("a");
        u.key(Key::ArrowDown);
        u.key(Key::ArrowDown);
        assert_eq!(active(&u).as_deref(), Some("Apricot"));
        u.state_mut().items = vec![Item::new(1, "Apricot"), Item::new(0, "Apple")];
        u.settle();
        assert_eq!(active(&u).as_deref(), Some("Apricot"), "inline {inline}");
        u.key(Key::Enter);
        assert_eq!(u.state().value, "Apricot");
    }
    // What was highlighted by itself is the first, whichever that is now.
    let mut u = start(|s| (s.filtered, s.auto) = (false, true));
    u.type_text("ap");
    assert_eq!(active(&u).as_deref(), Some("Apple"));
    u.state_mut().items = vec![Item::new(1, "Apricot"), Item::new(0, "Apple")];
    u.settle();
    assert_eq!(active(&u).as_deref(), Some("Apricot"));
    // Typing starts from the first again.
    u.key(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Apple"));
    u.type_text(" ");
    assert_eq!(active(&u).as_deref(), Some("Apricot"));
}

#[test]
fn base_ui_auto_highlight_with_nothing_typed() {
    let mut u = start(|s| (s.auto, s.on_click) = (true, true));
    u.type_text("ban");
    assert_eq!(active(&u).as_deref(), Some("Banana"));
    for _ in 0..3 {
        u.key(Key::Backspace);
    }
    // With no text there is no list; opened by an arrow, the first is highlighted.
    if !is_open(&u) {
        u.key(Key::ArrowDown);
    }
    assert_eq!((is_open(&u), active(&u).as_deref()), (true, Some("Apple")));
}
