//! Typeahead: typing letters in a list, menu, tree or select moves to the next item whose label
//! starts with them (APG "type-ahead"; React Aria `useTypeSelect` + `ListKeyboardDelegate::getKeyForSearch`).
//!
//! - Characters typed within [`TIMEOUT`] of each other build one search ("Northern Terr").
//! - Typing the *same* letter again cycles through the items starting with it ("b", "b" goes from
//!   Banana to the next "b" item, not to one starting with "bb"), as all three main browsers do.
//! - The search starts *after* the focused item and wraps to the top.
//! - Space counts as a character only while a search is running; otherwise it is left for
//!   selection or activation.
//! - Matching ignores case and common accents ("e" finds "Éclair"), like `Intl.Collator`
//!   with `sensitivity: 'base'`.
//! - When nothing matches, the key is not consumed and the search starts over.
//!
//! No clocks: the caller passes the current time in seconds (egui's `input.time`).

/// Seconds after the last character before a new search starts (React Aria: 1000 ms).
pub const TIMEOUT: f64 = 1.0;

/// Typeahead state for one collection.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Typeahead {
    search: String,
    start: Option<usize>,
    deadline: f64,
}

impl Typeahead {
    /// The current search text (empty when idle).
    pub fn search(&self) -> &str {
        &self.search
    }

    /// Is a search in progress at `now`? While it is, Space is part of the search: the egui layer
    /// must send it here instead of treating it as "select".
    pub fn is_searching(&self, now: f64) -> bool {
        !self.search.is_empty() && now < self.deadline
    }

    /// Forget the search (focus left the collection, the list changed, ...).
    pub fn reset(&mut self) {
        self.search.clear();
        self.start = None;
    }

    /// A character was typed (no Ctrl, Alt or Cmd held; the caller checks). Returns the position to
    /// move focus to, or `None` if nothing matches, in which case the key was not consumed.
    ///
    /// `focused` is the position that has focus now; `label` and `disabled` describe the
    /// positions `0..len`.
    pub fn type_char<'a>(
        &mut self,
        ch: char,
        now: f64,
        focused: Option<usize>,
        len: usize,
        label: impl Fn(usize) -> &'a str,
        disabled: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        if !self.is_searching(now) {
            self.reset();
        }
        if ch.is_control() || (ch == ' ' && self.search.is_empty()) {
            return None;
        }

        let same_letter = self.search.chars().eq(std::iter::once(ch));
        if self.search.is_empty() || same_letter {
            self.search.clear();
            self.search.push(ch);
            self.start = focused;
        } else {
            self.search.push(ch);
        }

        let needle: Vec<char> = fold(&self.search).collect();
        let matches = |i: usize| !disabled(i) && starts_with_folded(label(i), &needle);
        // After the start item to the end, then from the top (React Aria tries
        // `getKeyForSearch(search, startKey)` and then `getKeyForSearch(search)`).
        let after = self.start.map_or(0, |s| s + 1);
        let found = (after..len).find(|&i| matches(i)).or_else(|| (0..len).find(|&i| matches(i)));

        match found {
            Some(i) => {
                self.deadline = now + TIMEOUT;
                Some(i)
            }
            None => {
                self.reset();
                None
            }
        }
    }
}

fn starts_with_folded(label: &str, needle: &[char]) -> bool {
    let mut hay = fold(label);
    needle.iter().all(|&c| hay.next() == Some(c))
}

/// Lowercase and drop accents from common Latin letters: a small stand-in for a collator with
/// base sensitivity. Characters it doesn't know are compared lowercased.
pub fn fold(s: &str) -> impl Iterator<Item = char> + '_ {
    s.chars().flat_map(char::to_lowercase).map(strip_accent)
}

fn strip_accent(c: char) -> char {
    const TABLE: &[(&str, char)] = &[
        ("àáâãäåāăą", 'a'),
        ("çćĉċč", 'c'),
        ("ďđ", 'd'),
        ("èéêëēĕėęě", 'e'),
        ("ĝğġģ", 'g'),
        ("ĥħ", 'h'),
        ("ìíîïĩīĭįı", 'i'),
        ("ĵ", 'j'),
        ("ķ", 'k'),
        ("ĺļľŀł", 'l'),
        ("ñńņňŉ", 'n'),
        ("òóôõöøōŏő", 'o'),
        ("ŕŗř", 'r'),
        ("śŝşšș", 's'),
        ("ţťŧț", 't'),
        ("ùúûüũūŭůűų", 'u'),
        ("ŵ", 'w'),
        ("ýÿŷ", 'y'),
        ("źżž", 'z'),
    ];
    if c.is_ascii() {
        return c;
    }
    TABLE.iter().find(|(set, _)| set.contains(c)).map_or(c, |&(_, base)| base)
}

#[cfg(test)]
mod tests;
