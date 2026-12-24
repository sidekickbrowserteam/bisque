//! Combobox machine tests. Each case cites its source: the APG combobox keyboard table
//! (https://www.w3.org/WAI/ARIA/apg/patterns/combobox/) or React Aria's ComboBox tests
//! (adobe/react-spectrum, Apache-2.0; see PORTED.md).

use super::*;
use crate::navigation::Wrap;

type K = &'static str;

#[derive(Default)]
struct Cfg {
    allow_custom_value: bool,
    auto_highlight: bool,
    wrap: Wrap,
}

struct H {
    m: Combobox<K>,
    items: Vec<Item<K>>,
    selected: Option<K>,
    cfg: Cfg,
    announced: Vec<String>,
    scrolled: Vec<K>,
    focus_requests: usize,
    changes: Vec<Change<Option<K>, SelectReason>>,
}

fn props<'a>(items: &'a [Item<K>], selected: Option<&'a K>, cfg: &Cfg) -> Props<'a, K> {
    Props { allow_custom_value: cfg.allow_custom_value, auto_highlight: cfg.auto_highlight, wrap: cfg.wrap, page_size: 3, ..Props::new(items, selected) }
}

impl H {
    fn new() -> Self {
        let items = vec![
            Item::new("apple", "Apple"),
            Item::new("banana", "Banana"),
            Item::new("blueberry", "Blueberry").disabled(true),
            Item::new("cherry", "Cherry"),
            Item::new("grape", "Grape"),
            Item::new("kiwi", "Kiwi"),
        ];
        let mut h = Self {
            m: Combobox::default(),
            items,
            selected: None,
            cfg: Cfg::default(),
            announced: vec![],
            scrolled: vec![],
            focus_requests: 0,
            changes: vec![],
        };
        h.frame();
        h
    }

    fn with(mut self, f: impl FnOnce(&mut Cfg)) -> Self {
        f(&mut self.cfg);
        self.frame();
        self
    }

    fn apply(&mut self, out: Vec<Effect<K>>) {
        for e in out {
            match e {
                Effect::Select(c) => {
                    self.selected = c.value;
                    self.changes.push(c);
                }
                Effect::Toggle(_) | Effect::Clear => panic!("single selection: {e:?}"),
                Effect::FocusInput => self.focus_requests += 1,
                Effect::ScrollIntoView(k) => self.scrolled.push(k),
                Effect::Announce(m) => self.announced.push(m.text(&crate::locale::English)),
            }
        }
    }

    /// One egui frame with no input: sync, apply, sync again (as bisque-ui does).
    fn frame(&mut self) {
        let mut out = vec![];
        self.m.sync(&props(&self.items, self.selected.as_ref(), &self.cfg), &mut out);
        self.apply(out);
        let mut out = vec![];
        self.m.sync(&props(&self.items, self.selected.as_ref(), &self.cfg), &mut out);
        self.apply(out);
    }

    fn send(&mut self, event: Event<K>) {
        let mut out = vec![];
        let p = props(&self.items, self.selected.as_ref(), &self.cfg);
        self.m.sync(&p, &mut out);
        self.m.send(&p, event, &mut out);
        self.apply(out);
        self.frame();
    }

    fn key(&mut self, key: Key) {
        let wants = self.m.wants_key(&props(&self.items, self.selected.as_ref(), &self.cfg), key);
        assert!(wants, "the combobox should take {key:?} here");
        self.send(Event::Key(key));
    }

    fn type_text(&mut self, text: &str) {
        self.m.text = text.to_owned();
        self.send(Event::TextEdited);
    }

    fn visible(&self) -> Vec<&'static str> {
        self.m.visible().iter().map(|&i| self.items[i].key).collect()
    }

    fn highlighted(&self) -> Option<K> {
        self.m.highlighted().copied()
    }

    fn wants(&self, key: Key) -> bool {
        self.m.wants_key(&props(&self.items, self.selected.as_ref(), &self.cfg), key)
    }
}

// ---- opening and filtering ----

#[test]
fn only_what_is_chosen_is_remembered_in_the_order_it_came_up() {
    let mut m = Combobox::<K>::default();
    let items = [Item::new("a", "A"), Item::new("b", "B"), Item::new("c", "C")];
    let names = |m: &Combobox<K>| m.chosen().iter().map(|i| i.key).collect::<Vec<_>>();
    m.remember(items.iter(), |k| *k != "b");
    m.remember([].iter(), |_| true);
    assert_eq!(names(&m), ["a", "c"], "results without them");
    m.remember(items.iter(), |_| true);
    assert_eq!(names(&m), ["a", "c", "b"]);
    m.remember([].iter(), |k| *k == "c");
    assert_eq!(names(&m), ["c"]);
    m.remember([Item::new("c", "See")].iter(), |_| true);
    assert_eq!(m.chosen()[0].label, "See");
}

#[test]
fn starts_closed_with_empty_text() {
    let h = H::new();
    assert!(!h.m.is_open());
    assert_eq!(h.m.text, "");
    assert_eq!(h.highlighted(), None);
}

#[test]
fn typing_opens_and_filters() {
    // React Aria: "opens the menu when the user types" / filters with contains.
    let mut h = H::new();
    h.type_text("b");
    assert!(h.m.is_open());
    assert_eq!(h.m.open_reason(), Some(OpenReason::Typing));
    assert_eq!(h.visible(), ["banana", "blueberry"]);
    assert_eq!(h.highlighted(), None, "manual selection: typing does not highlight");
}

#[test]
fn auto_highlight_highlights_first_enabled_match() {
    // APG "list autocomplete with automatic selection".
    let mut h = H::new().with(|c| c.auto_highlight = true);
    h.type_text("berr");
    assert_eq!(h.visible(), ["blueberry"]);
    assert_eq!(h.highlighted(), None, "the only match is disabled");
    h.type_text("an");
    assert_eq!(h.highlighted(), Some("banana"));
}

#[test]
fn arrow_down_opens_full_list_and_highlights_first() {
    // APG: Down Arrow opens the listbox and moves focus to the first option.
    let mut h = H::new();
    h.key(Key::Down);
    assert!(h.m.is_open());
    assert_eq!(h.visible().len(), 6);
    assert_eq!(h.highlighted(), Some("apple"));
}

#[test]
fn arrow_up_opens_and_highlights_last() {
    // APG (optional): Up Arrow opens the listbox and moves focus to the last option.
    let mut h = H::new();
    h.key(Key::Up);
    assert_eq!(h.highlighted(), Some("kiwi"));
}

#[test]
fn opening_highlights_the_selected_option() {
    // React Aria: "focuses the selected key when opening".
    let mut h = H::new();
    h.selected = Some("cherry");
    h.frame();
    h.key(Key::Down);
    assert_eq!(h.highlighted(), Some("cherry"));
}

#[test]
fn alt_down_opens_without_highlight_and_alt_up_closes() {
    // APG: Alt+Down shows the listbox without moving focus; Alt+Up hides it.
    let mut h = H::new();
    h.key(Key::AltDown);
    assert!(h.m.is_open());
    assert_eq!(h.highlighted(), None);
    h.key(Key::AltUp);
    assert!(!h.m.is_open());
}

#[test]
fn trigger_toggles_and_shows_everything_after_typing() {
    // React Aria: opening via the button shows all items, not the filtered ones.
    let mut h = H::new();
    h.type_text("zz");
    assert_eq!(h.visible(), Vec::<&str>::new());
    h.send(Event::Collapse);
    h.send(Event::TriggerPressed);
    assert_eq!(h.m.open_reason(), Some(OpenReason::Trigger));
    assert_eq!(h.visible().len(), 6);
    assert_eq!(h.focus_requests, 1, "the trigger keeps focus in the input");
    h.send(Event::TriggerPressed);
    assert!(!h.m.is_open());
}

#[test]
fn assistive_expand_and_collapse() {
    let mut h = H::new();
    h.send(Event::Expand);
    assert_eq!(h.m.open_reason(), Some(OpenReason::Assistive));
    h.send(Event::Collapse);
    assert!(!h.m.is_open());
}

// ---- moving the highlight ----

#[test]
fn arrows_skip_disabled_options() {
    let mut h = H::new();
    h.key(Key::Down); // apple
    h.key(Key::Down); // banana
    h.key(Key::Down); // blueberry is disabled -> cherry
    assert_eq!(h.highlighted(), Some("cherry"));
    h.key(Key::Up);
    assert_eq!(h.highlighted(), Some("banana"));
}

#[test]
fn arrows_stop_at_the_ends_by_default() {
    // React Aria ComboBox: shouldFocusWrap defaults to false.
    let mut h = H::new();
    h.key(Key::Up); // kiwi
    h.key(Key::Down);
    assert_eq!(h.highlighted(), Some("kiwi"));
}

#[test]
fn arrows_wrap_when_asked() {
    let mut h = H::new().with(|c| c.wrap = Wrap::Wrap);
    h.key(Key::Up); // kiwi
    h.key(Key::Down);
    assert_eq!(h.highlighted(), Some("apple"));
}

#[test]
fn page_keys_move_by_a_page() {
    let mut h = H::new();
    h.key(Key::Down); // apple (0)
    h.key(Key::PageDown); // +3 = grape (4)? 0+3 = cherry (3)
    assert_eq!(h.highlighted(), Some("cherry"));
    h.key(Key::PageDown);
    assert_eq!(h.highlighted(), Some("kiwi"));
    h.key(Key::PageUp); // 5-3 = 2 is disabled -> 1 banana
    assert_eq!(h.highlighted(), Some("banana"));
}

#[test]
fn highlight_scrolls_into_view() {
    let mut h = H::new();
    h.key(Key::Down);
    h.key(Key::Down);
    assert_eq!(h.scrolled, ["apple", "banana"]);
}

#[test]
fn hover_moves_highlight_but_not_onto_disabled() {
    let mut h = H::new();
    h.key(Key::Down);
    h.send(Event::OptionHovered("grape"));
    assert_eq!(h.highlighted(), Some("grape"));
    h.send(Event::OptionHovered("blueberry"));
    assert_eq!(h.highlighted(), Some("grape"));
}

#[test]
fn assistive_focus_on_option_becomes_the_highlight() {
    let mut h = H::new();
    h.send(Event::Expand);
    h.send(Event::OptionFocusRequested("cherry"));
    assert_eq!(h.highlighted(), Some("cherry"));
}

#[test]
fn highlight_is_dropped_when_filtered_out() {
    let mut h = H::new();
    h.key(Key::Down); // apple
    h.type_text("cher");
    assert_eq!(h.highlighted(), None);
    assert_eq!(h.visible(), ["cherry"]);
}

// ---- choosing ----

#[test]
fn enter_selects_highlighted_closes_and_shows_its_text() {
    // APG: Enter accepts the focused option, closes the listbox, sets the input value.
    let mut h = H::new();
    h.type_text("gr");
    h.key(Key::Down);
    h.key(Key::Enter);
    assert_eq!(h.selected, Some("grape"));
    assert_eq!(h.changes.last().unwrap().reason, SelectReason::Enter);
    assert!(!h.m.is_open());
    assert_eq!(h.m.text, "Grape");
}

#[test]
fn enter_on_a_closed_list_is_left_alone() {
    // Not taking Enter lets it submit a surrounding form.
    let h = H::new();
    assert!(!h.wants(Key::Enter));
}

#[test]
fn option_press_selects_and_returns_focus_to_input() {
    let mut h = H::new();
    h.send(Event::TriggerPressed);
    h.send(Event::OptionPressed("kiwi", PointerType::Touch));
    assert_eq!(h.selected, Some("kiwi"));
    assert_eq!(h.changes.last().unwrap().reason, SelectReason::Option(PointerType::Touch));
    assert_eq!(h.m.text, "Kiwi");
    assert!(!h.m.is_open());
    assert_eq!(h.focus_requests, 2);
}

#[test]
fn disabled_option_press_does_nothing() {
    let mut h = H::new();
    h.send(Event::TriggerPressed);
    h.send(Event::OptionPressed("blueberry", PointerType::Mouse));
    assert_eq!(h.selected, None);
    assert!(h.m.is_open());
}

#[test]
fn choosing_the_selected_option_again_reports_no_change() {
    // React Aria only calls onSelectionChange when the key changes.
    let mut h = H::new();
    h.selected = Some("apple");
    h.frame();
    h.key(Key::Down);
    h.key(Key::Enter);
    assert!(h.changes.is_empty());
    assert!(!h.m.is_open());
}

#[test]
fn caller_changing_the_selection_updates_the_text() {
    // Controlled value: the input follows it.
    let mut h = H::new();
    h.selected = Some("banana");
    h.frame();
    assert_eq!(h.m.text, "Banana");
    h.selected = None;
    h.frame();
    assert_eq!(h.m.text, "");
}

// ---- undoing and leaving ----

#[test]
fn escape_closes_and_puts_back_the_selected_text() {
    // React Aria: Escape reverts the input to the selected item.
    let mut h = H::new();
    h.selected = Some("apple");
    h.frame();
    h.type_text("Ki");
    assert!(h.m.is_open());
    h.key(Key::Escape);
    assert!(!h.m.is_open());
    assert_eq!(h.m.text, "Apple");
    assert_eq!(h.selected, Some("apple"));
}

#[test]
fn escape_on_a_closed_list_only_restores_the_text() {
    // React Aria `revert()`: the selection survives a stray Escape.
    let mut h = H::new();
    h.selected = Some("apple");
    h.frame();
    h.type_text("Ap");
    h.key(Key::AltUp); // close, keep the edited text
    assert_eq!(h.m.text, "Ap");
    h.key(Key::Escape);
    assert_eq!(h.m.text, "Apple");
    assert_eq!(h.selected, Some("apple"));
    assert!(h.changes.is_empty());
}

#[test]
fn escape_passes_through_when_the_text_already_matches() {
    // Nothing to undo: let a surrounding dialog close on this Escape.
    let mut h = H::new();
    h.selected = Some("apple");
    h.frame();
    assert!(!h.wants(Key::Escape));
}

#[test]
fn escape_keeps_custom_text_when_custom_values_are_allowed() {
    let mut h = H::new().with(|c| c.allow_custom_value = true);
    h.type_text("Dragonfruit");
    h.key(Key::Escape);
    assert!(!h.m.is_open());
    assert_eq!(h.m.text, "Dragonfruit");
}

#[test]
fn tab_chooses_the_highlighted_option_without_taking_the_key() {
    // React Aria: Tab commits the focused item, and focus still moves on.
    let mut h = H::new();
    h.type_text("ch");
    h.key(Key::Down);
    assert!(!h.wants(Key::Tab), "Tab must still move focus");
    h.send(Event::Key(Key::Tab));
    assert_eq!(h.selected, Some("cherry"));
    assert_eq!(h.changes.last().unwrap().reason, SelectReason::Tab);
    assert!(!h.m.is_open());
}

#[test]
fn tab_without_a_highlight_closes_and_restores() {
    let mut h = H::new();
    h.selected = Some("kiwi");
    h.frame();
    h.type_text("zz");
    h.send(Event::Key(Key::Tab));
    assert!(!h.m.is_open());
    assert_eq!(h.m.text, "Kiwi");
    assert!(h.changes.is_empty());
}

#[test]
fn caret_keys_drop_the_highlight_but_keep_the_list_open() {
    // React Aria: ArrowLeft/ArrowRight set the focused key to null.
    let mut h = H::new();
    h.key(Key::Down);
    assert!(!h.wants(Key::Caret));
    h.send(Event::Key(Key::Caret));
    assert_eq!(h.highlighted(), None);
    assert!(h.m.is_open());
    h.key(Key::Down);
    assert_eq!(h.highlighted(), Some("apple"), "Down starts again from the top");
}

#[test]
fn escape_with_nothing_to_undo_is_left_alone() {
    // So a dialog around the combobox can close on the same Escape.
    let h = H::new();
    assert!(!h.wants(Key::Escape));
}

#[test]
fn emptying_the_input_clears_the_selection() {
    let mut h = H::new();
    h.selected = Some("cherry");
    h.frame();
    h.type_text("");
    assert_eq!(h.selected, None);
}

#[test]
fn blur_puts_back_the_selected_text() {
    // React Aria: "resets input text if allowsCustomValue is false on blur".
    let mut h = H::new();
    h.selected = Some("grape");
    h.frame();
    h.type_text("xyz");
    h.send(Event::Blur);
    assert!(!h.m.is_open());
    assert_eq!(h.m.text, "Grape");
}

#[test]
fn blur_keeps_custom_text_when_allowed() {
    let mut h = H::new().with(|c| c.allow_custom_value = true);
    h.type_text("Dragonfruit");
    h.send(Event::Blur);
    assert_eq!(h.m.text, "Dragonfruit");
    assert_eq!(h.selected, None);
}

// ---- announcements ----

#[test]
fn option_count_is_announced_on_open_and_when_it_changes() {
    let mut h = H::new();
    h.key(Key::Down);
    h.type_text("b");
    h.type_text("bl");
    h.type_text("blx");
    assert_eq!(h.announced, ["6 options available.", "2 options available.", "1 option available.", "No results."]);
}

#[test]
fn nothing_is_announced_while_closed() {
    let mut h = H::new();
    h.selected = Some("apple");
    h.frame();
    assert!(h.announced.is_empty());
}

#[test]
fn caret_keys_drop_an_automatic_highlight_until_the_text_changes() {
    let mut h = H::new().with(|c| c.auto_highlight = true);
    h.type_text("a");
    assert_eq!(h.highlighted(), Some("apple"));
    h.send(Event::Key(Key::Caret));
    h.frame();
    assert_eq!(h.highlighted(), None, "it stays dropped on later frames");
    h.send(Event::Key(Key::Tab));
    assert_eq!((h.selected, h.m.text.as_str()), (None, ""), "Tab doesn't choose what was dropped");
    h.type_text("a");
    h.send(Event::Key(Key::Caret));
    h.type_text("ap");
    assert_eq!(h.highlighted(), Some("apple"), "typing highlights again");
}

// ---- multiple selection and sections ----

/// Fruit: Apple, Banana, Blueberry (disabled). Roots: Beet, Carrot. Nuts: Walnut.
struct Multi {
    m: Combobox<K>,
    items: crate::Collection<K>,
    chosen: Vec<K>,
    cfg: Cfg,
    scrolled: Vec<K>,
    toggles: Vec<Change<K, SelectReason>>,
}

impl Multi {
    fn new(chosen: &[K]) -> Self {
        let items = crate::Collection::with_sections([
            ("Fruit".to_owned(), vec![Item::new("apple", "Apple"), Item::new("banana", "Banana"), Item::new("blueberry", "Blueberry").disabled(true)]),
            ("Roots".to_owned(), vec![Item::new("beet", "Beet"), Item::new("carrot", "Carrot")]),
            ("Nuts".to_owned(), vec![Item::new("walnut", "Walnut")]),
        ]);
        let mut h = Self { m: Combobox::default(), items, chosen: chosen.to_vec(), cfg: Cfg::default(), scrolled: vec![], toggles: vec![] };
        h.run(None);
        h
    }

    fn with_props<R>(&mut self, f: impl FnOnce(&mut Combobox<K>, &Props<'_, K>) -> R) -> R {
        let chosen = &self.chosen;
        let is_chosen = |k: &K| chosen.contains(k);
        let p = Props { sections: self.items.sections(), multiple: Some(&is_chosen), ..props(self.items.items(), None, &self.cfg) };
        f(&mut self.m, &p)
    }

    fn run(&mut self, event: Option<Event<K>>) {
        let out = self.with_props(|m, p| {
            let mut out = vec![];
            m.sync(p, &mut out);
            if let Some(e) = event {
                m.send(p, e, &mut out);
            }
            out
        });
        for e in out {
            match e {
                Effect::Toggle(c) => {
                    match self.chosen.iter().position(|k| *k == c.value) {
                        Some(i) => drop(self.chosen.remove(i)),
                        None => self.chosen.push(c.value),
                    }
                    self.toggles.push(c);
                }
                Effect::Select(c) => panic!("multiple selection selected {c:?}"),
                Effect::Clear => self.chosen.clear(),
                Effect::ScrollIntoView(k) => self.scrolled.push(k),
                Effect::FocusInput | Effect::Announce(_) => {}
            }
        }
        self.with_props(|m, p| m.sync(p, &mut vec![]));
    }

    fn key(&mut self, key: Key) {
        self.run(Some(Event::Key(key)));
    }

    fn type_text(&mut self, text: &str) {
        self.m.text = text.to_owned();
        self.run(Some(Event::TextEdited));
    }

    fn sections(&mut self) -> Vec<(String, std::ops::Range<usize>)> {
        self.with_props(|m, p| m.visible_sections(p)).into_iter().map(|s| (s.title, s.range)).collect()
    }

    fn state(&self) -> (bool, &str, Option<K>, Vec<K>) {
        (self.m.is_open(), self.m.text.as_str(), self.m.highlighted().copied(), self.chosen.clone())
    }
}

#[test]
fn react_aria_multiple_enter_toggles_and_the_list_stays_open() {
    let mut h = Multi::new(&[]);
    h.key(Key::Down);
    h.key(Key::Enter);
    assert_eq!(h.state(), (true, "", Some("apple"), vec!["apple"]));
    h.key(Key::Down);
    h.key(Key::Enter);
    assert_eq!(h.state(), (true, "", Some("banana"), vec!["apple", "banana"]), "arrows go on from the chosen option (Base UI)");
    h.key(Key::Enter);
    assert_eq!(h.state(), (true, "", Some("banana"), vec!["apple"]), "again drops it");
    assert!(h.toggles.iter().all(|c| c.reason == SelectReason::Enter));
}

#[test]
fn base_ui_multiple_choosing_while_filtering_empties_the_text_and_shows_the_whole_list() {
    for by_key in [true, false] {
        let mut h = Multi::new(&[]);
        h.type_text("wal");
        assert_eq!(h.m.visible().len(), 1);
        h.scrolled.clear();
        if by_key {
            h.key(Key::Down);
            h.scrolled.clear();
            h.key(Key::Enter);
        } else {
            h.run(Some(Event::OptionPressed("walnut", PointerType::Mouse)));
        }
        assert_eq!(h.state(), (true, "", Some("walnut"), vec!["walnut"]));
        assert_eq!(h.m.visible().len(), 6);
        assert_eq!(h.scrolled, ["walnut"], "it moved from the first row to the last: bring it into view");
    }
}

#[test]
fn react_aria_multiple_tab_closes_and_chooses_nothing() {
    let mut h = Multi::new(&["beet"]);
    h.type_text("a");
    h.key(Key::Down);
    assert_eq!(h.m.highlighted(), Some(&"apple"));
    h.key(Key::Tab);
    assert_eq!(h.state(), (false, "", None, vec!["beet"]));
}

#[test]
fn multiple_the_text_is_only_a_search() {
    // Emptying it keeps the choice (React Aria), and every way of closing empties it (Base UI).
    let mut h = Multi::new(&["beet"]);
    h.type_text("a");
    h.type_text("");
    assert_eq!(h.chosen, ["beet"]);
    for close in [Event::Key(Key::Escape), Event::Key(Key::AltUp), Event::Key(Key::Enter), Event::TriggerPressed, Event::Collapse, Event::Blur] {
        h.type_text("car");
        h.run(Some(close.clone()));
        assert_eq!(h.state(), (false, "", None, vec!["beet"]), "{close:?}");
    }
}

#[test]
fn react_aria_multiple_custom_text_and_the_choice_are_independent() {
    for close in [Event::Key(Key::Escape), Event::Key(Key::Enter), Event::Key(Key::Tab), Event::Key(Key::AltUp), Event::TriggerPressed] {
        let mut h = Multi::new(&["apple", "beet"]);
        h.cfg.allow_custom_value = true;
        h.type_text("Den");
        h.run(Some(close.clone()));
        assert_eq!(h.state(), (false, "Den", None, vec!["apple", "beet"]), "{close:?}");
    }
}

#[test]
fn multiple_opens_on_the_first_chosen_option() {
    let mut h = Multi::new(&["walnut", "carrot"]);
    for open in [Event::Key(Key::Down), Event::Key(Key::Up), Event::TriggerPressed] {
        h.run(Some(open.clone()));
        assert_eq!(h.m.highlighted(), Some(&"carrot"), "{open:?}: the first in the list, not the first chosen");
        h.key(Key::Escape);
    }
    // A disabled one can't be highlighted: the next chosen one, or the usual end.
    let mut h = Multi::new(&["blueberry", "walnut"]);
    h.key(Key::Down);
    assert_eq!(h.m.highlighted(), Some(&"walnut"));
    let mut h = Multi::new(&["blueberry"]);
    h.key(Key::Up);
    assert_eq!(h.m.highlighted(), Some(&"walnut"));
}

#[test]
fn multiple_disabled_options_are_not_toggled() {
    let mut h = Multi::new(&["blueberry"]);
    h.key(Key::AltDown);
    h.run(Some(Event::OptionPressed("blueberry", PointerType::Mouse)));
    assert_eq!(h.chosen, ["blueberry"]);
    assert!(h.toggles.is_empty());
}

#[test]
fn base_ui_sections_without_a_match_disappear() {
    let mut h = Multi::new(&[]);
    let s = |t: &str, r| (t.to_owned(), r);
    h.key(Key::AltDown);
    assert_eq!(h.sections(), [s("Fruit", 0..3), s("Roots", 3..5), s("Nuts", 5..6)]);
    h.type_text("a");
    assert_eq!(h.m.visible(), [0, 1, 4, 5]);
    assert_eq!(h.sections(), [s("Fruit", 0..2), s("Roots", 2..3), s("Nuts", 3..4)]);
    h.type_text("ee");
    assert_eq!(h.sections(), [s("Roots", 0..1)]);
    h.type_text("zzz");
    assert_eq!(h.sections(), []);
    // The arrows cross sections.
    h.type_text("a");
    for want in ["apple", "banana", "carrot", "walnut", "walnut"] {
        h.key(Key::Down);
        assert_eq!(h.m.highlighted(), Some(&want));
    }
}

// ---- free text (Autocomplete) ----

/// A free-text combobox: the value is text; `chosen` is what was picked.
struct Free {
    m: Combobox<&'static str>,
    items: Vec<Item<&'static str>>,
    value: String,
    inline: bool,
    auto: bool,
    chosen: Vec<(&'static str, SelectReason)>,
    said: Vec<Message>,
}

impl Free {
    fn new(inline: bool) -> Self {
        let items =
            vec![Item::new("apple", "Apple"), Item::new("apricot", "Apricot"), Item::new("avocado", "Avocado").disabled(true), Item::new("banana", "Banana")];
        Self { m: Combobox::default(), items, value: String::new(), inline, auto: false, chosen: vec![], said: vec![] }
    }

    /// One frame, as the egui layer does it.
    fn step(&mut self, event: Option<Event<&'static str>>) {
        self.frame(None, event);
    }

    fn frame(&mut self, edit: Option<&str>, event: Option<Event<&'static str>>) {
        let items = self.items.clone();
        let props = Props { free_text: true, inline: self.inline, auto_highlight: self.auto, ..Props::new(&items, None) };
        let mut fx = Vec::new();
        if self.value != self.m.value() {
            self.m.set_value(&self.value);
        }
        self.m.sync(&props, &mut fx);
        if let Some(text) = edit {
            self.m.text = text.to_owned();
        }
        if let Some(e) = event {
            self.m.send(&props, e, &mut fx);
        }
        self.m.sync(&props, &mut fx);
        self.value = self.m.value().to_owned();
        for e in fx {
            match e {
                Effect::Select(c) => self.chosen.push((c.value.expect("free text is never cleared by a choice"), c.reason)),
                Effect::Announce(m) => self.said.push(m),
                Effect::Toggle(_) => panic!("not multiple"),
                _ => {}
            }
        }
    }

    fn key(&mut self, key: Key) {
        self.step(Some(Event::Key(key)));
    }

    fn type_text(&mut self, text: &str) {
        self.frame(Some(text), Some(Event::TextEdited));
    }

    fn shown(&self) -> Vec<&'static str> {
        self.m.visible().iter().map(|&i| self.items[i].key).collect()
    }

    /// (text in the input, value, open, highlighted)
    fn state(&self) -> (&str, &str, bool, Option<&'static str>) {
        (&self.m.text, &self.value, self.m.is_open(), self.m.highlighted().copied())
    }
}

#[test]
fn free_text_is_the_value_and_a_suggestion_fills_it_in() {
    let mut f = Free::new(false);
    f.type_text("ap");
    assert_eq!((f.state(), f.shown()), (("ap", "ap", true, None), vec!["apple", "apricot"]));
    f.key(Key::Down);
    assert_eq!(f.state(), ("ap", "ap", true, Some("apple")), "moving doesn't change the text");
    f.key(Key::Enter);
    assert_eq!(f.state(), ("Apple", "Apple", false, None));
    f.step(None);
    assert_eq!((f.state(), f.chosen.as_slice()), (("Apple", "Apple", false, None), &[("apple", SelectReason::Enter)][..]));
}

#[test]
fn free_text_no_list_shows_without_suggestions_and_none_for_no_text() {
    let mut f = Free::new(false);
    f.type_text("zz");
    assert!(!f.m.is_open() && f.m.open_reason().is_none());
    assert_eq!(f.said, [], "a list that isn't there isn't counted");
    f.items.push(Item::new("pizza", "Pizzza"));
    f.step(None);
    assert!(f.m.is_open(), "suggestions that come later show (Base UI, asynchronous items)");
    assert_eq!(f.said, [Message::OptionCount(1)]);
    f.type_text("");
    assert_eq!(f.state(), ("", "", false, None));
    f.step(None);
    assert!(!f.m.is_open());
}

#[test]
fn free_text_enter_escape_tab_and_blur_call_off_a_waiting_list() {
    for e in [Event::Key(Key::Enter), Event::Key(Key::Escape), Event::Key(Key::Tab), Event::Blur] {
        let mut f = Free::new(false);
        f.type_text("zz");
        f.step(Some(e.clone()));
        f.items.push(Item::new("pizza", "Pizzza"));
        f.step(None);
        assert_eq!(f.state(), ("zz", "zz", false, None), "{e:?}");
    }
}

#[test]
fn free_text_tab_and_leaving_keep_what_was_typed() {
    for e in [Event::Key(Key::Tab), Event::Blur, Event::Key(Key::AltUp), Event::Collapse, Event::Key(Key::Escape)] {
        let mut f = Free::new(false);
        f.type_text("ap");
        f.key(Key::Down);
        f.step(Some(e.clone()));
        assert_eq!((f.state(), f.chosen.len()), (("ap", "ap", false, None), 0), "{e:?}");
    }
}

#[test]
fn free_text_takes_enter_only_with_a_highlight_and_escape_only_while_open() {
    let mut f = Free::new(false);
    let wants = |f: &Free, key| f.m.wants_key(&Props { free_text: true, ..Props::new(&f.items, None) }, key);
    f.type_text("ap");
    assert!(!wants(&f, Key::Enter) && wants(&f, Key::Escape));
    f.key(Key::Down);
    assert!(wants(&f, Key::Enter));
    f.key(Key::Escape);
    assert!(!wants(&f, Key::Enter) && !wants(&f, Key::Escape), "a dialog around it gets the next Escape");
    f.type_text("zz");
    assert!(!wants(&f, Key::Escape), "nothing shows");
}

#[test]
fn base_ui_inline_the_text_follows_the_keyboard_and_filtering_the_typed_text() {
    let mut f = Free::new(true);
    f.type_text("ap");
    f.key(Key::Down);
    assert_eq!((f.state(), f.shown()), (("Apple", "ap", true, Some("apple")), vec!["apple", "apricot"]));
    f.key(Key::Down);
    assert_eq!((f.state(), f.shown()), (("Apricot", "ap", true, Some("apricot")), vec!["apple", "apricot"]));
    f.step(Some(Event::OptionHovered("apple")));
    assert_eq!(f.state(), ("Apricot", "ap", true, Some("apple")), "hovering doesn't touch the text");
    f.key(Key::Escape);
    assert_eq!(f.state(), ("ap", "ap", false, None));
}

/// In the very frame of the key: the next one would drop it, but after it had been drawn.
#[test]
fn inline_read_only_the_arrows_move_and_the_text_stays() {
    let items = vec![Item::new("apple", "Apple"), Item::new("apricot", "Apricot")];
    let props = Props { free_text: true, inline: true, read_only: true, ..Props::new(&items, None) };
    let (mut m, mut fx) = (Combobox::default(), Vec::new());
    m.sync(&props, &mut fx);
    for _ in 0..3 {
        m.send(&props, Event::Key(Key::Down), &mut fx);
        assert_eq!(m.text, "");
        m.sync(&props, &mut fx);
    }
    assert!(m.is_open());
}

#[test]
fn inline_a_completion_is_accepted_by_tab_leaving_a_caret_key_and_editing() {
    for e in [Event::Key(Key::Tab), Event::Blur, Event::Key(Key::AltUp), Event::Collapse, Event::Key(Key::Caret), Event::Key(Key::Enter)] {
        let mut f = Free::new(true);
        f.type_text("ap");
        f.key(Key::Down);
        f.step(Some(e.clone()));
        assert_eq!((f.m.text.as_str(), f.value.as_str(), f.m.highlighted()), ("Apple", "Apple", None), "{e:?}");
        assert_eq!(f.chosen.len(), usize::from(e == Event::Key(Key::Enter)), "{e:?}");
    }
    let mut f = Free::new(true);
    f.type_text("ap");
    f.key(Key::Down);
    f.type_text("Appleb");
    assert_eq!(f.state(), ("Appleb", "Appleb", false, None));
    f.type_text("Ap");
    f.key(Key::Escape);
    assert_eq!(f.state(), ("Ap", "Ap", false, None), "the first typed text is long gone");
}

#[test]
fn inline_a_completion_goes_when_its_option_does_or_the_caller_sets_the_value() {
    let mut f = Free::new(true);
    f.type_text("ap");
    f.key(Key::Down);
    f.items.remove(0);
    f.step(None);
    assert_eq!(f.state(), ("ap", "ap", true, None));
    f.key(Key::Down);
    f.value = "ba".to_owned();
    f.step(None);
    assert_eq!((f.state(), f.shown()), (("ba", "ba", true, None), vec!["banana"]));
}

#[test]
fn inline_page_keys_complete_and_opening_completes_too() {
    let mut f = Free::new(true);
    f.key(Key::Down);
    assert_eq!(f.state(), ("Apple", "", true, Some("apple")));
    f.key(Key::PageDown);
    assert_eq!(f.state(), ("Banana", "", true, Some("banana")));
    f.key(Key::PageUp);
    f.key(Key::Escape);
    assert_eq!(f.state(), ("", "", false, None));
}

#[test]
fn an_automatic_highlight_takes_suggestions_that_arrive_after_a_caret_key_and_typing() {
    let mut f = Free::new(false);
    f.auto = true;
    f.type_text("ap");
    f.key(Key::Caret);
    f.type_text("piz");
    f.items.push(Item::new("pizza", "Pizza"));
    f.step(None);
    assert_eq!(f.state(), ("piz", "piz", true, Some("pizza")));
}

#[test]
fn inline_an_automatic_highlight_does_not_overwrite_the_typing() {
    let mut f = Free::new(true);
    f.auto = true;
    f.type_text("ap");
    assert_eq!(f.state(), ("ap", "ap", true, Some("apple")));
    f.key(Key::Enter);
    assert_eq!(f.state(), ("Apple", "Apple", false, None));
}

#[test]
fn free_text_opens_on_the_suggestion_it_names() {
    let mut f = Free::new(false);
    f.value = "Banana".to_owned();
    f.key(Key::Down);
    assert_eq!((f.state(), f.shown().len()), (("Banana", "Banana", true, Some("banana")), 4));
    let mut f = Free::new(false);
    f.value = "Avocado".to_owned();
    f.key(Key::Down);
    assert_eq!(f.m.highlighted(), Some(&"apple"), "a disabled one can't be highlighted");
}
