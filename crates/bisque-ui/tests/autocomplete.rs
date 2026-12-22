//! Autocomplete (Phase 2, group 6, step 4): cases ported from Base UI (`AutocompleteRoot.test.tsx`),
//! React Aria (`SearchAutocomplete.test.js`) and the APG tests (`combobox_autocomplete-both.js`),
//! plus egui hazards and random input.

use bisque_test::{assert_snapshot, set_position, User};
use bisque_ui::core::combobox::SelectReason;
use bisque_ui::core::{Collection, PointerType};
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Autocomplete, Item};
use egui::accesskit::{Action, AutoComplete, Role};
use egui::{Event, ImeEvent, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    items: Vec<Item<usize>>,
    value: String,
    inline: bool,
    filtered: bool,
    auto: bool,
    disabled: bool,
    changes: Vec<String>,
    chosen: Vec<(usize, SelectReason)>,
    submitted: Vec<String>,
    /// The app sets the value to this on submit.
    clear_on_submit: bool,
    escapes: usize,
}

const FRUIT: [&str; 6] = ["Apple", "Apricot", "Avocado", "Banana", "Cherry", "Pineapple"];

impl Default for S {
    fn default() -> Self {
        S {
            // Avocado is disabled.
            items: FRUIT.iter().enumerate().map(|(i, l)| Item::new(i, *l).disabled(i == 2)).collect(),
            value: String::new(),
            inline: false,
            filtered: true,
            auto: false,
            disabled: false,
            changes: vec![],
            chosen: vec![],
            submitted: vec![],
            clear_on_submit: false,
            escapes: 0,
        }
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    bisque_ui::Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let field = Autocomplete::new("Search", &s.items, &mut s.value).placeholder("Search fruit");
    let out = field.inline(s.inline).filtered(s.filtered).auto_highlight(s.auto).disabled(s.disabled).show(ui, &mut Wireframe);
    if out.response.changed() {
        s.changes.push(s.value.clone());
    }
    s.chosen.extend(out.chosen.map(|c| (c.value, c.reason)));
    if out.submitted {
        s.submitted.push(s.value.clone());
        if s.clear_on_submit {
            s.value.clear();
        }
    }
    s.escapes += usize::from(ui.input(|i| i.key_pressed(Key::Escape)));
    ui.add_space(200.0);
    bisque_ui::Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn on_input(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab_to("Search");
    u
}

fn inline() -> S {
    S { inline: true, ..S::default() }
}

/// The text in the input, as a screen reader reads it.
fn text(u: &User<'_, S>) -> String {
    u.get_by_role(Role::EditableComboBox).value().unwrap_or_default()
}

fn value<'a>(u: &'a User<'_, S>) -> &'a str {
    &u.state().value
}

fn options(u: &User<'_, S>) -> Vec<String> {
    u.query_all_by_role(Role::ListBoxOption).filter_map(|n| n.accesskit_node().label()).collect()
}

fn is_open(u: &User<'_, S>) -> bool {
    u.query_by_role(Role::ListBox).is_some()
}

fn active(u: &User<'_, S>) -> Option<String> {
    u.get_by_role(Role::EditableComboBox).accesskit_node().active_descendant()?.label()
}

#[test]
fn it_is_an_editable_combobox_without_a_trigger() {
    let mut u = on_input(S::default());
    {
        let input = u.get_by_role(Role::EditableComboBox).accesskit_node();
        assert_eq!(
            (input.label().as_deref(), input.data().is_expanded(), input.data().auto_complete()),
            (Some("Search"), Some(false), Some(AutoComplete::List))
        );
        assert_eq!(u.query_all_by_role(Role::Button).count(), 2, "only Before and After");
    }
    u.type_text("ap");
    let apple = u.find("Apple").accesskit_node();
    assert_eq!((set_position(&apple), apple.data().is_selected()), (Some((1, 3)), None), "a suggestion isn't selected or unselected");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
}

#[test]
fn aria_autocomplete_says_what_it_does() {
    for (inline, filtered, want) in
        [(false, true, Some(AutoComplete::List)), (true, true, Some(AutoComplete::Both)), (true, false, Some(AutoComplete::Inline)), (false, false, None)]
    {
        let u = on_input(S { inline, filtered, ..S::default() });
        assert_eq!(u.get_by_role(Role::EditableComboBox).accesskit_node().data().auto_complete(), want);
    }
}

#[test]
fn react_aria_typing_opens_the_matches_and_choosing_fills_the_input() {
    let mut u = on_input(S::default());
    assert!(!is_open(&u), "focus alone opens nothing");
    u.type_text("ap");
    assert_eq!((options(&u), active(&u)), (vec!["Apple".to_owned(), "Apricot".to_owned(), "Pineapple".to_owned()], None));
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    assert_eq!((text(&u).as_str(), active(&u).as_deref()), ("ap", Some("Apricot")), "base_ui mode=list: the text stays");
    u.key(Key::Enter);
    assert_eq!((text(&u).as_str(), value(&u), is_open(&u), u.focused_role()), ("Apricot", "Apricot", false, Some(Role::EditableComboBox)));
    assert_eq!((u.state().chosen.as_slice(), u.state().submitted.len()), (&[(1, SelectReason::Enter)][..], 0));
    assert_eq!(u.state().changes, ["ap", "Apricot"], "changed() for typing and for a choice");
}

#[test]
fn react_aria_a_press_a_tap_and_a_screen_reader_choose() {
    for how in ["click", "tap", "at"] {
        let mut u = on_input(S::default());
        u.type_text("an");
        match how {
            "click" => u.click("Banana"),
            "tap" => u.tap("Banana"),
            _ => u.at("Banana", Action::Click),
        }
        assert_eq!((text(&u).as_str(), value(&u), is_open(&u), u.focused_role()), ("Banana", "Banana", false, Some(Role::EditableComboBox)), "{how}");
        assert!(
            matches!(u.state().chosen[..], [(3, SelectReason::Option(p))] if (p == PointerType::Mouse) == (how == "click")),
            "{how}: {:?}",
            u.state().chosen
        );
    }
}

#[test]
fn typing_goes_on_at_the_end_of_a_suggestion() {
    for by_key in [true, false] {
        let mut u = on_input(S::default());
        u.type_text("ap");
        if by_key {
            u.key(Key::ArrowDown);
            u.key(Key::Enter);
        } else {
            u.click("Apple");
        }
        u.type_text(" pie");
        assert_eq!((text(&u).as_str(), value(&u)), ("Apple pie", "Apple pie"));
    }
}

#[test]
fn react_aria_no_list_without_a_match_or_without_text() {
    let mut u = on_input(S::default());
    u.type_text("zz");
    assert!(!is_open(&u));
    assert_eq!(u.get_by_role(Role::EditableComboBox).accesskit_node().data().is_expanded(), Some(false));
    u.key(Key::Backspace);
    u.key(Key::Backspace);
    assert_eq!((is_open(&u), value(&u)), (false, ""), "emptied: nothing to suggest");
    u.type_text("ch");
    assert!(is_open(&u));
    u.type_text("x");
    assert!(!is_open(&u), "the last match is gone");
    u.key(Key::Backspace);
    assert!(is_open(&u), "and back");
}

#[test]
fn react_aria_arrows_open_the_whole_list() {
    for (key, want) in [(Key::ArrowDown, "Apple"), (Key::ArrowUp, "Pineapple")] {
        let mut u = on_input(S::default());
        u.key(key);
        assert_eq!((options(&u).len(), active(&u).as_deref()), (6, Some(want)));
        u.key(Key::Escape);
        assert_eq!((is_open(&u), value(&u)), (false, ""));
    }
    let mut u = on_input(S { value: "Cherry".to_owned(), ..S::default() });
    u.key(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Cherry"), "it opens on the one the text names");
}

#[test]
fn base_ui_enter_without_a_highlight_submits_the_text() {
    let mut u = on_input(S::default());
    u.type_text("ap");
    u.key(Key::Enter);
    assert_eq!((u.state().submitted.as_slice(), is_open(&u), u.focused_role()), (&["ap".to_owned()][..], false, Some(Role::EditableComboBox)));
    u.key(Key::Enter);
    assert_eq!(u.state().submitted.len(), 2, "a closed list too");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((u.state().submitted.len(), value(&u)), (2, "Apple"), "choosing doesn't submit");
    u.chord(Modifiers::COMMAND, Key::Enter);
    assert_eq!(u.state().submitted.len(), 2, "Ctrl+Enter is the app's");
}

#[test]
fn holding_enter_submits_once() {
    let mut u = on_input(S::default());
    u.type_text("ap");
    for repeat in [false, true, true, true] {
        u.harness().event(Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat, modifiers: Modifiers::NONE });
        u.harness().step();
    }
    assert_eq!(u.state().submitted.len(), 1);
}

#[test]
fn the_app_can_clear_the_text_when_it_is_submitted() {
    let mut u = on_input(S { clear_on_submit: true, ..S::default() });
    for text_typed in ["kiwi", "ap"] {
        u.type_text(text_typed);
        u.key(Key::Enter);
        assert_eq!((text(&u).as_str(), is_open(&u)), ("", false));
    }
    assert_eq!(u.state().submitted, ["kiwi", "ap"]);
}

#[test]
fn escape_closes_the_list_keeps_the_text_and_then_belongs_to_the_app() {
    let mut u = on_input(S::default());
    u.type_text("ap");
    u.key(Key::Escape);
    assert_eq!((is_open(&u), value(&u), u.state().escapes), (false, "ap", 0), "base_ui: the typed value stays");
    u.key(Key::Escape);
    assert_eq!((value(&u), u.state().escapes, u.state().submitted.len()), ("ap", 1, 0), "nor does Escape submit");
}

#[test]
fn base_ui_tab_and_leaving_keep_the_typed_text() {
    let mut u = on_input(S::default());
    u.type_text("ap");
    u.key(Key::ArrowDown);
    u.tab();
    assert_eq!((value(&u), is_open(&u), u.focused().as_deref(), u.state().chosen.len()), ("ap", false, Some("After"), 0));
    u.tab_to("Search");
    u.type_text("r");
    let apricot = u.rect("Apricot");
    u.click("Before");
    assert_eq!((value(&u), is_open(&u)), ("apr", false), "the list was at {apricot}");
}

#[test]
fn base_ui_inline_shows_the_highlight_and_the_value_stays_what_was_typed() {
    let mut u = on_input(inline());
    u.type_text("ap");
    let before = u.state().changes.len();
    u.key(Key::ArrowDown);
    assert_eq!((text(&u).as_str(), value(&u), options(&u).len()), ("Apple", "ap", 3));
    u.key(Key::ArrowDown);
    assert_eq!((text(&u).as_str(), value(&u), options(&u).len()), ("Apricot", "ap", 3));
    u.hover("Apple");
    u.hover("Pineapple");
    assert_eq!((text(&u).as_str(), active(&u).as_deref()), ("Apricot", Some("Pineapple")), "hovering leaves the text");
    assert_eq!(u.state().changes.len(), before, "no change yet: a search isn't started again");
    u.key(Key::Escape);
    assert_eq!((text(&u).as_str(), value(&u), is_open(&u)), ("ap", "ap", false));
    assert_eq!(u.state().changes.len(), before);
}

#[test]
fn inline_a_suggestion_is_accepted_by_enter_tab_a_click_elsewhere_and_a_caret_key() {
    for how in ["enter", "tab", "click", "left", "home"] {
        let mut u = on_input(inline());
        u.type_text("ap");
        u.key(Key::ArrowDown);
        match how {
            "enter" => u.key(Key::Enter),
            "tab" => u.tab(),
            "click" => u.click("After"),
            "left" => u.key(Key::ArrowLeft),
            _ => u.key(Key::Home),
        }
        assert_eq!((text(&u).as_str(), value(&u), active(&u)), ("Apple", "Apple", None), "{how}");
        assert_eq!(u.state().changes.last().map(String::as_str), Some("Apple"), "{how}");
        assert_eq!(u.state().chosen.len(), usize::from(how == "enter"), "{how}");
    }
}

#[test]
fn base_ui_inline_typing_goes_on_after_the_suggestion() {
    let mut u = on_input(S { filtered: false, ..inline() });
    u.key(Key::ArrowDown);
    assert_eq!(text(&u), "Apple");
    u.type_text("b");
    assert_eq!((text(&u).as_str(), value(&u), options(&u).len()), ("Appleb", "Appleb", 6), "the list isn't filtered");
}

#[test]
fn apg_backspace_after_a_suggestion_edits_it() {
    let mut u = on_input(inline());
    u.type_text("ap");
    u.key(Key::ArrowDown);
    u.key(Key::Backspace);
    assert_eq!((text(&u).as_str(), value(&u), options(&u)), ("Appl", "Appl", vec!["Apple".to_owned(), "Pineapple".to_owned()]));
}

#[test]
fn base_ui_a_value_set_by_the_app_replaces_the_suggestion() {
    let mut u = on_input(inline());
    u.type_text("ap");
    u.key(Key::ArrowDown);
    u.state_mut().value = "ba".to_owned();
    u.settle();
    assert_eq!((text(&u).as_str(), value(&u), options(&u)), ("ba", "ba", vec!["Banana".to_owned()]));
    u.type_text("n");
    assert_eq!(value(&u), "ban", "the caret is at the end");
}

#[test]
fn base_ui_suggestions_that_arrive_later_open_the_list() {
    let mut u = on_input(S { items: vec![], filtered: false, ..S::default() });
    u.type_text("pie");
    assert!(!is_open(&u));
    u.state_mut().items = vec![Item::new(1, "Apple pie"), Item::new(2, "Tart")];
    u.settle();
    assert_eq!(options(&u), ["Apple pie", "Tart"]);
    u.key(Key::Escape);
    u.type_text("s");
    u.state_mut().items.clear();
    u.settle();
    u.key(Key::Escape);
    u.state_mut().items = vec![Item::new(1, "Pies")];
    u.settle();
    assert!(!is_open(&u), "Escape called it off");
    assert_eq!(u.state().escapes, 1, "nothing was open, so the app got that Escape");
}

#[test]
fn base_ui_auto_highlight_makes_enter_choose_the_first() {
    let mut u = on_input(S { auto: true, ..inline() });
    u.type_text("ap");
    assert_eq!((active(&u).as_deref(), text(&u).as_str()), (Some("Apple"), "ap"), "the typing isn't overwritten");
    u.key(Key::Enter);
    assert_eq!((value(&u), u.state().submitted.len()), ("Apple", 0));
}

#[test]
fn base_ui_enter_that_commits_ime_text_neither_chooses_nor_submits() {
    let mut u = on_input(S { auto: true, ..S::default() });
    u.type_text("ap");
    let enter = Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
    let h = u.harness();
    h.event(Event::Ime(ImeEvent::Preedit { text: "r".to_owned(), active_range_chars: None }));
    h.step();
    h.event(enter);
    h.event(Event::Ime(ImeEvent::Commit("r".to_owned())));
    h.step();
    assert_eq!((u.state().chosen.len(), u.state().submitted.len()), (0, 0));
}

#[test]
fn react_aria_disabled_takes_nothing() {
    let h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).build_ui_state(scene, S { disabled: true, ..S::default() });
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    let at = u.get_by_role(Role::EditableComboBox).rect().center();
    u.click_at(at);
    u.type_text("ap");
    u.key(Key::ArrowDown);
    assert_eq!((value(&u), is_open(&u)), ("", false));
    assert!(u.get_by_role(Role::EditableComboBox).accesskit_node().is_disabled());
}

#[test]
fn sections_group_the_suggestions() {
    struct L(Collection<u32>, String);
    let items = Collection::with_sections([("Fruit".to_owned(), vec![Item::new(1, "Apple")]), ("Pages".to_owned(), vec![Item::new(2, "Apple care")])]);
    let h = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .build_ui_state(|ui, l: &mut L| drop(Autocomplete::new("Search", &l.0, &mut l.1).show(ui, &mut Wireframe)), L(items, String::new()));
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab_to("Search");
    u.type_text("ap");
    let groups: Vec<_> = u.query_all_by_role(Role::Group).filter_map(|g| g.accesskit_node().label()).collect();
    assert_eq!(groups, ["Fruit", "Pages"]);
    assert_eq!(set_position(&u.find("Apple care").accesskit_node()), Some((2, 2)));
}

#[test]
fn screen_reader_hears_an_autocomplete() {
    let mut u = on_input(inline());
    u.type_text("ap");
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.key(Key::Backspace);
    u.type_text("zz");
    u.tab();
    assert_snapshot!("sr_autocomplete", u.spoken().join("\n"));
}

/// Whatever happens: the value is only what was typed or a suggestion that was accepted, a change
/// is always reported, and the tree is valid (the driver lints every frame).
#[test]
fn a_storm_of_input_reports_every_change() {
    for (inline, seed) in [(false, 0x9e37_79b9_7f4a_7c15u64), (true, 0x2545_f491_4f6c_dd1d)] {
        let mut seed = seed;
        let mut next = |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % n
        };
        let mut u = on_input(S { inline, ..S::default() });
        for step in 0..400 {
            let (before, changes) = (value(&u).to_owned(), u.state().changes.len());
            let what = next(13);
            match what {
                0..=2 => u.type_text(["a", "p", "e"][next(3) as usize]),
                3 => u.key(Key::Backspace),
                4 | 5 => u.key(Key::ArrowDown),
                6 => u.key(Key::ArrowUp),
                7 => u.key(Key::Enter),
                8 => u.key(Key::Escape),
                9 => u.key(Key::ArrowLeft),
                10 => {
                    let names = options(&u);
                    if !names.is_empty() {
                        let name = names[next(names.len() as u64) as usize].clone();
                        u.click(&name);
                    }
                }
                11 => {
                    u.tab();
                    u.shift_tab();
                }
                _ => {
                    u.chord(Modifiers::COMMAND, Key::A);
                    u.key(Key::Backspace);
                }
            }
            let now = value(&u).to_owned();
            assert_eq!(now != before, u.state().changes.len() > changes, "step {step} ({what}): {before:?} -> {now:?}");
            assert_eq!(u.state().changes.last().map_or("", String::as_str), now, "step {step}: the last change reported is the value");
            if !is_open(&u) {
                assert_eq!(text(&u), now, "step {step} ({what}): a closed field shows its value");
            }
            if what == 8 && !is_open(&u) {
                assert_eq!(now, before, "step {step}: Escape never changes the value");
            }
            assert_ne!(u.state().chosen.last().map(|c| c.0), Some(2), "Avocado is disabled");
        }
        assert!(u.state().chosen.len() > 10, "{}", u.state().chosen.len());
    }
}
