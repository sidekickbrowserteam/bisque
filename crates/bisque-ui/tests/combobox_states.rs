//! The Combobox's states and extra buttons: read-only, required, invalid, loading, the clear
//! button and opening on a click. Cases from Base UI (`ComboboxInput`, `ComboboxClear`,
//! `ComboboxRoot`), React Aria and Zag; the ledger (`spec/ported/combobox.tsv`) names them.

use bisque_test::User;
use bisque_ui::core::combobox::SelectReason;
use bisque_ui::core::locale::Direction;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Autocomplete, Button, Collection, Combobox, Item, Locale, Selection};
use egui::accesskit::{Action, ActionData, Role};
use egui::{Event, Key, Modifiers, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Single,
    Several,
    Text,
    Inline,
}

struct S {
    kind: Kind,
    items: Collection<usize>,
    one: Option<usize>,
    many: Selection<usize>,
    text: String,
    read_only: bool,
    required: bool,
    invalid: bool,
    loading: bool,
    clearable: bool,
    on_click: bool,
    disabled: bool,
    rtl: bool,
    about: String,
    /// How often the value changed, and how.
    log: Vec<String>,
}

fn fruit(n: usize) -> Collection<usize> {
    Collection::new(["Apple", "Banana", "Cherry", "Damson"].iter().take(n).enumerate().map(|(i, l)| Item::new(i, *l)).collect())
}

macro_rules! set {
    ($c:expr, $s:expr) => {
        $c.read_only($s.read_only)
            .required($s.required)
            .invalid($s.invalid)
            .loading($s.loading)
            .clearable($s.clearable)
            .open_on_click($s.on_click)
            .disabled($s.disabled)
            .description($s.about.as_str())
    };
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    match s.kind {
        Kind::Single => {
            let out = set!(Combobox::new("Fruit", &s.items, &mut s.one), s).show(ui, &mut Wireframe);
            s.log.extend(out.changed.map(|c| format!("{:?} {:?}", c.value, c.reason)));
        }
        Kind::Several => {
            let chips = |ui: &mut egui::Ui, item: &Item<usize>, tag: &mut bisque_ui::Tag| {
                ui.label(&item.label);
                tag.remove(ui, |ui, _| drop(ui.label("x")));
            };
            let out = set!(Combobox::multiple("Fruit", &s.items, &mut s.many), s).chips(chips).show(ui, &mut Wireframe);
            s.log.extend(out.toggled.map(|c| format!("toggled {}", c.value)));
            s.log.extend(out.cleared.then(|| "cleared".to_owned()));
        }
        Kind::Text | Kind::Inline => {
            let out = set!(Autocomplete::new("Fruit", &s.items, &mut s.text), s).inline(s.kind == Kind::Inline).show(ui, &mut Wireframe);
            s.log.extend(out.response.changed().then(|| s.text.clone()));
        }
    }
    ui.add_space(150.0);
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn user(kind: Kind, set: impl FnOnce(&mut S)) -> User<'static, S> {
    let mut s = S {
        kind,
        items: fruit(4),
        one: None,
        many: Selection::new(),
        text: String::new(),
        read_only: false,
        required: false,
        invalid: false,
        loading: false,
        clearable: false,
        on_click: false,
        disabled: false,
        rtl: false,
        about: String::new(),
        log: Vec::new(),
    };
    set(&mut s);
    let h = Harness::builder().with_size(egui::vec2(400.0, 420.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

/// A user with a value in it: Banana, or Banana and Cherry.
fn filled(kind: Kind, set: impl FnOnce(&mut S)) -> User<'static, S> {
    user(kind, |s| {
        s.one = Some(1);
        s.many = Selection::from_keys([1, 2]);
        s.text = "Banana".to_owned();
        set(s);
    })
}

const KINDS: [Kind; 4] = [Kind::Single, Kind::Several, Kind::Text, Kind::Inline];

fn field<'a>(u: &'a User<'_, S>) -> egui_kittest::Node<'a> {
    u.get_by_role_and_label(Role::EditableComboBox, "Fruit")
}

fn text(u: &User<'_, S>) -> String {
    field(u).value().unwrap_or_default()
}

fn is_open(u: &User<'_, S>) -> bool {
    u.query_all_by_role(Role::ListBox).next().is_some()
}

fn highlighted(u: &User<'_, S>) -> Option<String> {
    field(u).accesskit_node().active_descendant().and_then(|n| n.label())
}

fn button(u: &User<'_, S>, name: &str) -> Option<Rect> {
    u.query_by_role_and_label(Role::Button, name).map(|n| n.rect())
}

fn value(u: &User<'_, S>) -> (Option<usize>, Vec<usize>, String) {
    let s = u.state();
    (s.one, s.many.keys_in_order(&s.items, &bisque_ui::core::SelectionConfig::MULTIPLE).copied().collect(), s.text.clone())
}

#[test]
fn base_ui_read_only_opens_and_changes_nothing() {
    for kind in KINDS {
        let mut u = filled(kind, |s| s.read_only = true);
        let before = (value(&u), text(&u));
        u.tab_to("Fruit");
        let same = |u: &User<'_, S>, by: &str| {
            assert_eq!((value(u), text(u)), before, "{kind:?}, {by}");
            assert!(u.state().log.is_empty(), "{kind:?}, {by}: {:?}", u.state().log);
        };
        u.type_text("x");
        same(&u, "typing");
        assert!(!is_open(&u), "{kind:?}: typing opens nothing");
        u.key(Key::Backspace);
        u.key(Key::Delete);
        u.one_frame([Event::Paste("Cherry".into())]);
        u.one_frame([Event::Cut]);
        u.at_with("Fruit", Action::SetValue, Some(ActionData::Value("Cherry".into())));
        same(&u, "editing");

        u.key(Key::ArrowDown);
        assert!(is_open(&u), "{kind:?}: opens");
        assert_eq!(highlighted(&u).as_deref(), Some("Banana"), "{kind:?}");
        u.key(Key::ArrowDown);
        assert_eq!(highlighted(&u).as_deref(), Some("Cherry"), "{kind:?}: can be looked through");
        same(&u, "arrows");
        u.key(Key::Enter);
        same(&u, "Enter");
        if !is_open(&u) {
            u.key(Key::ArrowDown);
        }
        let at = u.get_by_role_and_label(Role::ListBoxOption, "Damson").rect().center();
        u.click_at(at);
        same(&u, "a click");
        assert_eq!(u.focused().as_deref(), Some("Fruit"));
        u.key(Key::Escape);
        same(&u, "Escape");
        assert!(!is_open(&u));
        u.key(Key::ArrowDown);
        u.key(Key::ArrowDown);
        u.tab();
        same(&u, "Tab");
        assert!(!is_open(&u));
        assert_eq!(u.focused().as_deref(), Some("After"));
    }
}

#[test]
fn base_ui_read_only_chips_stay() {
    let mut u = filled(Kind::Several, |s| s.read_only = true);
    let x = button(&u, "Remove Banana").expect("the buttons show, so nothing moves");
    let free = filled(Kind::Several, |_| {});
    assert_eq!(Some(x), button(&free, "Remove Banana"));
    assert!(u.get_by_role_and_label(Role::Button, "Remove Banana").accesskit_node().is_disabled());
    u.click_at(x.center());
    assert_eq!(u.focused().as_deref(), Some("Fruit"));
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Fruit"), "nothing to do among the chips");
    u.at("Remove Banana", Action::Click);
    u.key(Key::Backspace);
    assert_eq!(value(&u).1, [1, 2]);
    assert!(u.state().log.is_empty());
}

/// Text that can't be changed can still be copied.
#[test]
fn read_only_text_can_be_copied() {
    let mut u = filled(Kind::Single, |s| s.read_only = true);
    u.tab_to("Fruit");
    u.chord(Modifiers::COMMAND, Key::A);
    u.harness().input_mut().events.push(Event::Copy);
    u.harness().step();
    let copied = u.harness().output().platform_output.commands.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(t) if t == "Banana"));
    assert!(copied);
}

#[test]
fn base_ui_states_are_said() {
    let mut u = filled(Kind::Several, |s| s.about = "Two at most".to_owned());
    let node = |u: &User<'_, S>| {
        let n = field(u);
        let n = n.accesskit_node();
        (n.is_read_only(), n.is_required(), n.data().invalid().is_some(), n.data().auto_complete().is_some())
    };
    assert_eq!(node(&u), (false, false, false, true));
    assert_eq!(field(&u).accesskit_node().description().as_deref(), Some("Banana, Cherry. Two at most"));
    let s = u.state_mut();
    (s.read_only, s.required, s.invalid) = (true, true, true);
    u.settle();
    // Nothing can be typed, so nothing is completed.
    assert_eq!(node(&u), (true, true, true, false));
    u.key(Key::Tab);
    u.tab_to("Fruit");
    let said = u.spoken().join(" ");
    for word in ["read only", "required", "invalid entry", "Two at most"] {
        assert!(said.contains(word), "{word}: {said}");
    }
    u.key(Key::ArrowDown);
    assert!(u.get_by_role(Role::ListBox).accesskit_node().is_read_only());
}

#[test]
fn base_ui_the_clear_button_empties_it_and_focuses_the_input() {
    for kind in KINDS {
        for by_screen_reader in [false, true] {
            let mut u = filled(kind, |s| s.clearable = true);
            let at = button(&u, "Clear").expect("there is something to clear");
            if by_screen_reader {
                u.at("Clear", Action::Click);
            } else {
                u.click_at(at.center());
            }
            let left = match kind {
                Kind::Single => value(&u).0.is_none(),
                Kind::Several => value(&u).1.is_empty(),
                _ => value(&u).2.is_empty(),
            };
            assert!(left, "{kind:?}");
            assert_eq!(text(&u), "");
            assert_eq!(u.focused().as_deref(), Some("Fruit"), "{kind:?}");
            assert!(!is_open(&u), "{kind:?}: it doesn't open it");
            assert_eq!(button(&u, "Clear"), None, "nothing left to clear");
            let said = match kind {
                Kind::Single => format!("None {:?}", SelectReason::Cleared),
                Kind::Several => "cleared".to_owned(),
                _ => String::new(),
            };
            assert_eq!(u.state().log, [said], "{kind:?}: reported once");
        }
    }
}

#[test]
fn base_ui_clearing_keeps_an_open_list_and_shows_all_of_it() {
    let mut u = filled(Kind::Several, |s| s.clearable = true);
    u.tab_to("Fruit");
    u.type_text("ch");
    assert_eq!(u.query_all_by_role(Role::ListBoxOption).count(), 1);
    let at = button(&u, "Clear").unwrap().center();
    u.click_at(at);
    assert!(is_open(&u));
    assert_eq!((text(&u).as_str(), u.query_all_by_role(Role::ListBoxOption).count()), ("", 4));
    assert_eq!(highlighted(&u), None);
}

#[test]
fn base_ui_a_locked_combobox_is_not_cleared() {
    for kind in KINDS {
        for read_only in [false, true] {
            let mut u = filled(kind, |s| {
                s.clearable = true;
                (s.read_only, s.disabled) = (read_only, !read_only);
            });
            let before = value(&u);
            let node = u.get_by_role_and_label(Role::Button, "Clear");
            assert!(node.accesskit_node().is_disabled());
            let at = node.rect().center();
            u.click_at(at);
            u.at("Clear", Action::Click);
            assert_eq!(value(&u), before, "{kind:?}");
        }
    }
}

#[test]
fn the_clear_button_moves_nothing_and_is_no_tab_stop() {
    for rtl in [false, true] {
        let mut u = user(Kind::Single, |s| (s.clearable, s.rtl) = (true, rtl));
        let (input, show) = (field(&u).rect(), button(&u, "Show suggestions").unwrap());
        u.state_mut().one = Some(1);
        u.settle();
        assert_eq!((field(&u).rect(), button(&u, "Show suggestions").unwrap()), (input, show));
        let clear = button(&u, "Clear").unwrap();
        assert!(!clear.shrink(0.5).intersects(input) && !clear.shrink(0.5).intersects(show), "{clear:?} {input:?} {show:?}");
        assert_eq!(clear.center().x > input.center().x, !rtl, "at the end of the text");
        u.tab_to("Fruit");
        u.tab();
        assert_eq!(u.focused().as_deref(), Some("After"));
    }
}

#[test]
fn base_ui_a_click_in_the_input_opens_it_when_asked() {
    for kind in KINDS {
        for (on, tap) in [(true, false), (true, true), (false, false)] {
            let mut u = filled(kind, |s| s.on_click = on);
            let at = field(&u).rect().center();
            for n in 0..2 {
                if tap {
                    u.tap_at(at);
                } else {
                    u.click_at(at);
                }
                assert_eq!(is_open(&u), on, "{kind:?}, tap {tap}: a second one doesn't close it");
                // The second is for the text, as a caret key is (Ariakit).
                assert_eq!(highlighted(&u).as_deref(), (on && n == 0).then_some("Banana"), "{kind:?}");
            }
            assert_eq!(u.focused().as_deref(), Some("Fruit"));
            if on {
                assert_eq!(u.query_all_by_role(Role::ListBoxOption).count(), 4, "{kind:?}: all of them");
            }
        }
    }
    let mut u = filled(Kind::Single, |s| (s.on_click, s.disabled) = (true, true));
    let at = field(&u).rect().center();
    u.click_at(at);
    assert!(!is_open(&u));
}

#[test]
fn react_aria_loading_is_said_and_shown_until_the_options_are_there() {
    for kind in [Kind::Single, Kind::Several, Kind::Text] {
        let mut u = user(kind, |s| (s.items, s.loading) = (fruit(0), true));
        u.tab_to("Fruit");
        u.spoken();
        u.type_text("a");
        assert!(is_open(&u), "{kind:?}");
        assert!(u.get_by_role(Role::ListBox).accesskit_node().is_busy());
        let said = u.spoken().join(" ");
        assert_eq!(said.matches("Loading").count(), 1, "{kind:?}: {said}");
        assert!(!said.contains("No results"), "{said}");
        // A first part of them: the count isn't final.
        u.state_mut().items = fruit(2);
        u.settle();
        assert!(!u.spoken().join(" ").contains("available"));
        (u.state_mut().items, u.state_mut().loading) = (fruit(4), false);
        u.settle();
        assert!(!u.get_by_role(Role::ListBox).accesskit_node().is_busy());
        let said = u.spoken().join(" ");
        assert!(said.contains("3 options available"), "{kind:?}: {said}");
    }
    // Nothing came: said for a choice; free text needs no list.
    for (kind, open) in [(Kind::Single, true), (Kind::Text, false)] {
        let mut u = user(kind, |s| (s.items, s.loading) = (fruit(0), true));
        u.tab_to("Fruit");
        u.type_text("a");
        u.spoken();
        u.state_mut().loading = false;
        u.settle();
        assert_eq!(is_open(&u), open, "{kind:?}");
        assert_eq!(u.spoken().join(" ").contains("No results"), open, "{kind:?}");
    }
}
