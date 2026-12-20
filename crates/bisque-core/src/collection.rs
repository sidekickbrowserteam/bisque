//! Items addressed by stable keys, never by position (React Aria's collection model, PLAN.md §2.4).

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
}

impl<K> Item<K> {
    /// An enabled item.
    pub fn new(key: K, label: impl Into<String>) -> Self {
        Self { key, label: label.into(), disabled: false }
    }

    /// Mark the item disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Decides whether an item's label (first argument) matches the typed text (second).
pub type Filter<'a> = &'a dyn Fn(&str, &str) -> bool;

/// Default filter: every whitespace-separated word of `query` appears in `label`, ignoring case.
/// An empty query matches everything.
pub fn contains_words(label: &str, query: &str) -> bool {
    let label = label.to_lowercase();
    query.split_whitespace().all(|word| label.contains(&word.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_is_case_insensitive_and_word_based() {
        assert!(contains_words("Red Apple", ""));
        assert!(contains_words("Red Apple", "app"));
        assert!(contains_words("Red Apple", "APPLE red"));
        assert!(!contains_words("Red Apple", "green"));
    }
}
