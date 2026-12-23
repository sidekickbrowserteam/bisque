//! Typeahead tests. Cases marked "RAC Select" are ported from react-aria-components
//! `test/Select.test.js` (typeahead block); APG cases from the listbox pattern's keyboard table.

use super::*;

struct List {
    labels: Vec<&'static str>,
    disabled: Vec<usize>,
    t: Typeahead,
    focused: Option<usize>,
    now: f64,
}

impl List {
    fn new(labels: &[&'static str]) -> Self {
        Self { labels: labels.to_vec(), disabled: vec![], t: Typeahead::default(), focused: None, now: 0.0 }
    }

    /// Type `text` quickly (50 ms apart, like user-event); return what has focus.
    fn type_text(&mut self, text: &str) -> Option<&'static str> {
        for ch in text.chars() {
            self.now += 0.05;
            let labels = &self.labels;
            let disabled = &self.disabled;
            if let Some(i) = self.t.type_char(ch, self.now, self.focused, labels.len(), |i| labels[i], |i| disabled.contains(&i)) {
                self.focused = Some(i);
            }
        }
        self.focused.map(|i| self.labels[i])
    }

    fn wait(&mut self, seconds: f64) {
        self.now += seconds;
    }
}

const STATES: &[&str] =
    &["Australian Capital Territory", "New South Wales", "Northern Territory", "Queensland", "South Australia", "Tasmania", "Victoria", "Western Australia"];

#[test]
fn selects_by_typing_a_prefix_with_spaces() {
    // RAC Select: 'can select an option via typeahead'
    let mut l = List::new(STATES);
    assert_eq!(l.type_text("Northern Terr"), Some("Northern Territory"));
}

#[test]
fn same_letter_after_timeout_moves_to_the_next_match() {
    // RAC Select: 'should move to the next matching item when the same letter is typed again after timeout'
    let mut l = List::new(&["Banana", "Blackberry", "Blueberry"]);
    assert_eq!(l.type_text("B"), Some("Banana"));
    l.wait(1.001);
    assert_eq!(l.type_text("B"), Some("Blackberry"));
}

#[test]
fn same_letter_twice_quickly_cycles() {
    // RAC Select: 'should cycle to the next matching item when the same letter is typed twice quickly'
    let mut l = List::new(&["Banana", "Blackberry", "Blueberry"]);
    assert_eq!(l.type_text("bb"), Some("Blackberry"));
    assert_eq!(l.type_text("b"), Some("Blueberry"));
    assert_eq!(l.type_text("b"), Some("Banana"), "wraps round");
}

#[test]
fn wraps_when_nothing_matches_after_the_focused_item() {
    // RAC Select: 'should wrap if typeahead is not found after the current key'
    let mut l = List::new(&["Banana", "Blackberry", "Blueberry"]);
    l.focused = Some(2);
    assert_eq!(l.type_text("b"), Some("Banana"));
}

#[test]
fn repeated_letter_cycles_rather_than_matching_the_double_letter() {
    // RAC Select: 'searches the next item that starts with the same letter, not ... twice'
    let mut l = List::new(&["Banana", "Boisenberry", "Bblackberry", "Blueberry"]);
    assert_eq!(l.type_text("bb"), Some("Boisenberry"));
}

#[test]
fn more_letters_narrow_the_search() {
    let mut l = List::new(&["Banana", "Blackberry", "Blueberry"]);
    assert_eq!(l.type_text("bl"), Some("Blackberry"));
    assert_eq!(l.type_text("u"), Some("Blueberry"));
    assert_eq!(l.t.search(), "blu");
}

#[test]
fn the_focused_item_still_matches_when_the_search_grows() {
    // A growing search keeps scanning from where it started, so Blackberry stays while it matches.
    let mut l = List::new(&["Banana", "Blackberry", "Blueberry"]);
    l.type_text("b");
    assert_eq!(l.type_text("la"), Some("Blackberry"));
}

#[test]
fn no_match_is_not_consumed_and_restarts_the_search() {
    let mut l = List::new(&["Apple", "Banana"]);
    l.focused = Some(0);
    let labels = l.labels.clone();
    assert_eq!(l.t.type_char('z', 0.0, Some(0), 2, |i| labels[i], |_| false), None);
    assert_eq!(l.t.search(), "");
    assert_eq!(l.type_text("b"), Some("Banana"), "the next letter starts fresh");
}

#[test]
fn space_is_left_alone_unless_a_search_is_running() {
    let mut l = List::new(&["New York", "Newark", "Nome"]);
    let labels = l.labels.clone();
    assert_eq!(l.t.type_char(' ', 0.0, None, 3, |i| labels[i], |_| false), None, "Space selects instead");
    assert!(!l.t.is_searching(0.0));
    assert_eq!(l.type_text("new "), Some("New York"));
    assert!(l.t.is_searching(l.now));
    assert!(!l.t.is_searching(l.now + 1.0), "ends after the timeout");
}

#[test]
fn disabled_items_are_skipped() {
    let mut l = List::new(&["Banana", "Blackberry", "Blueberry"]);
    l.disabled = vec![1];
    assert_eq!(l.type_text("bb"), Some("Blueberry"));
}

#[test]
fn ignores_case_and_accents() {
    let mut l = List::new(&["Apple", "Éclair", "Ñandú", "Øl"]);
    assert_eq!(l.type_text("e"), Some("Éclair"));
    l.wait(2.0);
    assert_eq!(l.type_text("na"), Some("Ñandú"));
    l.wait(2.0);
    assert_eq!(l.type_text("ÉCL"), Some("Éclair"));
    l.wait(2.0);
    assert_eq!(l.type_text("ol"), Some("Øl"));
}

#[test]
fn empty_list_and_control_characters() {
    let mut t = Typeahead::default();
    assert_eq!(t.type_char('a', 0.0, None, 0, |_| "", |_| false), None);
    assert_eq!(t.type_char('\u{8}', 0.0, None, 1, |_| "a", |_| false), None);
}

mod props {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        /// Whatever is typed, focus only ever lands on an enabled item whose label starts with
        /// the current search, ignoring case and accents.
        #[test]
        fn lands_only_on_enabled_matches(
            labels in prop::collection::vec("[a-cA-Cé ]{0,6}", 0..12),
            disabled in prop::collection::vec(any::<bool>(), 12),
            typed in prop::collection::vec((prop::sample::select(vec!['a', 'b', 'c', 'é', ' ', 'B']), 0.0f64..1.5), 0..20),
        ) {
            let mut t = Typeahead::default();
            let mut focused = None;
            let mut now = 0.0;
            for (ch, dt) in typed {
                now += dt;
                if let Some(i) = t.type_char(ch, now, focused, labels.len(), |i| labels[i].as_str(), |i| disabled[i]) {
                    prop_assert!(!disabled[i]);
                    let needle: Vec<char> = fold(t.search()).collect();
                    prop_assert!(starts_with_folded(&labels[i], &needle), "{:?} vs {:?}", labels[i], t.search());
                    focused = Some(i);
                }
            }
        }
    }
}

#[test]
fn the_quick_fold_is_the_same_for_every_character() {
    let all: String = (0..=char::MAX as u32).filter_map(char::from_u32).collect();
    assert!(folded(&all).chars().eq(fold(&all)));
}
