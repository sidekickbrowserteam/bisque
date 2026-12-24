//! Items addressed by stable keys, never by position (React Aria's collection model, PLAN.md §2.4).
//!
//! [`Collection`] holds the items in order, optionally grouped into titled sections, with a key
//! index so "where is this key" is O(1). Focus, selection and typeahead work on positions inside
//! one frame and store keys across frames, so reordering or filtering never moves them.

use crate::typeahead::folded;
use std::collections::HashMap;
use std::hash::Hash;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// One item of a collection: a stable key, the text that names it, and whether it can be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item<K> {
    /// Stable identity. Highlight and selection follow the key, so filtering or reordering the
    /// list never moves them to a different item.
    pub key: K,
    /// The accessible name, also used for filtering and as the text a combobox shows once chosen.
    pub label: String,
    /// Disabled items stay visible but can't be highlighted or chosen.
    pub disabled: bool,
    /// More about it than its name says, read out after it (empty: nothing).
    pub description: String,
}

impl<K> Item<K> {
    /// An enabled item.
    pub fn new(key: K, label: impl Into<String>) -> Self {
        Self { key, label: label.into(), disabled: false, description: String::new() }
    }

    /// Mark the item disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Say more about it than its name does: what else its row shows.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }
}

/// A titled group of consecutive items (a listbox `group`, a menu section).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// Accessible name of the group (may be empty for an untitled separator group).
    pub title: String,
    /// Positions of its items.
    pub range: Range<usize>,
}

/// Items in order, with a key index and optional sections.
#[derive(Clone, Debug)]
pub struct Collection<K> {
    items: Vec<Item<K>>,
    sections: Vec<Section>,
    index: HashMap<K, usize>,
    version: u64,
}

impl<K: PartialEq> PartialEq for Collection<K> {
    /// Same items and sections (the index follows from the items).
    fn eq(&self, other: &Self) -> bool {
        self.items == other.items && self.sections == other.sections
    }
}

impl<K: Clone + Eq + Hash> Collection<K> {
    /// A flat collection.
    ///
    /// # Panics
    /// If two items share a key: keys are identities, and a duplicate would make focus and
    /// selection ambiguous.
    pub fn new(items: Vec<Item<K>>) -> Self {
        Self::build(items, Vec::new())
    }

    /// A collection of titled sections, in order.
    ///
    /// # Panics
    /// As [`Collection::new`].
    pub fn with_sections(sections: impl IntoIterator<Item = (String, Vec<Item<K>>)>) -> Self {
        let mut items = Vec::new();
        let mut ranges = Vec::new();
        for (title, group) in sections {
            let start = items.len();
            items.extend(group);
            ranges.push(Section { title, range: start..items.len() });
        }
        Self::build(items, ranges)
    }

    fn build(items: Vec<Item<K>>, sections: Vec<Section>) -> Self {
        let mut index = HashMap::with_capacity(items.len());
        for (i, item) in items.iter().enumerate() {
            assert!(index.insert(item.key.clone(), i).is_none(), "duplicate key in collection at position {i}");
        }
        static LAST: AtomicU64 = AtomicU64::new(0);
        Self { items, sections, index, version: LAST.fetch_add(1, Ordering::Relaxed) }
    }

    /// The items `keep` keeps, in their sections; a section without any goes. `last`, the answer
    /// of the last frame, comes back if it still holds: that saves indexing the keys again.
    pub fn filter(&self, mut keep: impl FnMut(&Item<K>) -> bool, last: Option<Arc<Self>>) -> Arc<Self> {
        let kept: Vec<usize> = (0..self.items.len()).filter(|&i| keep(&self.items[i])).collect();
        let at = |i: usize| kept.partition_point(|&k| k < i);
        let sections = self.sections.iter().map(|s| Section { title: s.title.clone(), range: at(s.range.start)..at(s.range.end) });
        let sections: Vec<Section> = sections.filter(|s| !s.range.is_empty()).collect();
        let holds = |last: &Arc<Self>| {
            last.items.len() == kept.len() && last.sections == sections && kept.iter().zip(&last.items).all(|(&i, item)| self.items[i] == *item)
        };
        match last.filter(holds) {
            Some(last) => last,
            None => Arc::new(Self::build(kept.iter().map(|&i| self.items[i].clone()).collect(), sections)),
        }
    }

    /// Two collections with the same number hold the same items: what was worked out from one holds
    /// for the other. A clone keeps it; one built anew has another, even from equal items.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Number of items.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// No items?
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// All items, in order.
    pub fn items(&self) -> &[Item<K>] {
        &self.items
    }

    /// The item at `position`.
    pub fn get(&self, position: usize) -> Option<&Item<K>> {
        self.items.get(position)
    }

    /// The item with `key`.
    pub fn item(&self, key: &K) -> Option<&Item<K>> {
        self.index_of(key).map(|i| &self.items[i])
    }

    /// The position of `key`.
    pub fn index_of(&self, key: &K) -> Option<usize> {
        self.index.get(key).copied()
    }

    /// Is the item at `position` disabled (or missing)?
    pub fn is_disabled(&self, position: usize) -> bool {
        self.items.get(position).is_none_or(|i| i.disabled)
    }

    /// The sections (empty for a flat collection).
    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// The section holding `position`.
    pub fn section_of(&self, position: usize) -> Option<&Section> {
        self.sections.iter().find(|s| s.range.contains(&position))
    }

    /// Keys from `a` to `b` inclusive, in collection order whichever comes first.
    pub fn key_range(&self, a: &K, b: &K) -> impl Iterator<Item = &K> {
        let range = match (self.index_of(a), self.index_of(b)) {
            (Some(a), Some(b)) => a.min(b)..a.max(b) + 1,
            _ => 0..0,
        };
        self.items[range].iter().map(|i| &i.key)
    }
}

/// Results from the app: keep the chosen items as they were last seen, in the order they came up,
/// because the next results may not hold them. Later `items` win over earlier ones.
pub fn remember<'i, K: Clone + PartialEq + 'i>(seen: &mut Vec<Item<K>>, items: impl Iterator<Item = &'i Item<K>>, chosen: impl Fn(&K) -> bool) {
    seen.retain(|i| chosen(&i.key));
    for item in items.filter(|i| chosen(&i.key)) {
        match seen.iter_mut().find(|i| i.key == item.key) {
            Some(have) if have != item => have.clone_from(item),
            Some(_) => {}
            None => seen.push(item.clone()),
        }
    }
}

/// Decides whether an item's label (first argument) matches the typed text (second).
pub type Filter<'a> = &'a dyn Fn(&str, &str) -> bool;

/// Default filter: every whitespace-separated word of `query` appears in `label`, ignoring case
/// and accents.
/// An empty query matches everything.
pub fn contains_words(label: &str, query: &str) -> bool {
    if label.is_ascii() && query.is_ascii() {
        // Without a copy: this runs for every option of a long list while typing.
        let label = label.as_bytes();
        return query.split_ascii_whitespace().all(|word| label.windows(word.len()).any(|at| at.eq_ignore_ascii_case(word.as_bytes())));
    }
    let label = folded(label);
    query.split_whitespace().all(|word| label.contains(&folded(word)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtering_keeps_sections_with_items_and_the_last_answer_while_it_holds() {
        let of = |r: Range<usize>| r.map(|i| Item::new(i, format!("Item {i}"))).collect::<Vec<_>>();
        let all = Collection::with_sections([("A".to_owned(), of(0..3)), ("B".to_owned(), of(3..5)), ("C".to_owned(), of(5..8))]);
        let some = all.filter(|i| i.key < 2 || i.key == 6, None);
        assert_eq!(some.items().iter().map(|i| i.key).collect::<Vec<_>>(), [0, 1, 6]);
        assert_eq!(some.sections(), [Section { title: "A".into(), range: 0..2 }, Section { title: "C".into(), range: 2..3 }]);
        assert_eq!(some.index_of(&6), Some(2));
        let again = all.filter(|i| i.key < 2 || i.key == 6, Some(some.clone()));
        assert!(Arc::ptr_eq(&some, &again));
        // Another item, another text, or another section: not the same answer.
        assert_eq!(all.filter(|i| i.key < 2 || i.key == 7, Some(some.clone())).index_of(&7), Some(2));
        let renamed = Collection::with_sections([("A".to_owned(), of(0..3)), ("B".to_owned(), of(3..5)), ("D".to_owned(), of(5..8))]);
        assert_eq!(renamed.filter(|i| i.key < 2 || i.key == 6, Some(some.clone())).sections()[1].title, "D");
        let mut items = of(0..8);
        items[1].disabled = true;
        assert!(Collection::new(items).filter(|i| i.key < 2 || i.key == 6, Some(some)).is_disabled(1));
        assert!(all.filter(|_| false, None).is_empty());
    }

    #[test]
    fn a_version_stands_for_the_items_it_was_built_with() {
        let of = || Collection::new(vec![Item::new(1, "Apple"), Item::new(2, "Pear")]);
        let (a, b) = (of(), of());
        assert_eq!(a.version(), a.clone().version());
        assert_ne!(a.version(), b.version());
        assert!(a == b, "equality is about the items");
        let some = a.filter(|i| i.key == 1, None);
        assert_ne!(some.version(), a.version());
        assert_eq!(some.version(), a.filter(|i| i.key == 1, Some(some.clone())).version());
    }

    #[test]
    fn keys_index_and_sections() {
        let c = Collection::with_sections([
            ("Fruit".to_string(), vec![Item::new(1, "Apple"), Item::new(2, "Pear").disabled(true)]),
            ("Veg".to_string(), vec![Item::new(3, "Leek")]),
        ]);
        assert_eq!(c.len(), 3);
        assert_eq!(c.index_of(&3), Some(2));
        assert_eq!(c.item(&2).map(|i| i.label.as_str()), Some("Pear"));
        assert!(c.is_disabled(1) && !c.is_disabled(0) && c.is_disabled(9));
        assert_eq!(c.section_of(2).map(|s| s.title.as_str()), Some("Veg"));
        assert_eq!(c.key_range(&3, &1).copied().collect::<Vec<_>>(), [1, 2, 3]);
        assert_eq!(c.key_range(&1, &99).count(), 0, "unknown key: empty range");
    }

    #[test]
    #[should_panic(expected = "duplicate key")]
    fn duplicate_keys_are_rejected() {
        Collection::new(vec![Item::new("a", "A"), Item::new("a", "Again")]);
    }

    #[test]
    fn filter_is_case_insensitive_and_word_based() {
        assert!(contains_words("Red Apple", ""));
        assert!(contains_words("Red Apple", "app"));
        assert!(contains_words("Red Apple", "APPLE red"));
        assert!(!contains_words("Red Apple", "green"));
        // Accents don't matter, on either side and however they are written.
        assert!(contains_words("Crème brûlée", "brulee creme"));
        assert!(contains_words("Creme", "crème"));
        assert!(contains_words("Cre\u{300}me", "crème"));
        assert!(!contains_words("Creme", "crimé"));
    }
}
