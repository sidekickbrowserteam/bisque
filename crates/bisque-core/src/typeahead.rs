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

use std::sync::LazyLock;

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
/// base sensitivity. Accents written as marks of their own go too. Characters it doesn't know are
/// compared lowercased.
pub fn fold(s: &str) -> impl Iterator<Item = char> + '_ {
    s.chars().flat_map(char::to_lowercase).filter(|c| !('\u{300}'..='\u{36f}').contains(c)).map(strip_accent)
}

/// [`fold`] into a string, quickly: a filter does this for every option of a long list.
pub(crate) fn folded(s: &str) -> String {
    /// The Latin letters with accents (U+00C0 to U+017F), folded: each is one letter.
    static LATIN: LazyLock<[char; 192]> =
        LazyLock::new(|| std::array::from_fn(|i| char::from_u32(0xc0 + i as u32).and_then(|c| fold(c.encode_utf8(&mut [0; 4])).next()).unwrap_or_default()));
    let latin = &*LATIN;
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            _ if c.is_ascii() => out.push(c.to_ascii_lowercase()),
            '\u{c0}'..='\u{17f}' => out.push(latin[c as usize - 0xc0]),
            _ => out.extend(fold(c.encode_utf8(&mut [0; 4]))),
        }
    }
    out
}

fn strip_accent(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'ď' | 'đ' => 'd',
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
        'ĥ' | 'ħ' => 'h',
        'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
        'ĵ' => 'j',
        'ķ' => 'k',
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' | 'ŉ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => 'o',
        'ŕ' | 'ŗ' | 'ř' => 'r',
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => 's',
        'ţ' | 'ť' | 'ŧ' | 'ț' => 't',
        'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
        'ŵ' => 'w',
        'ý' | 'ÿ' | 'ŷ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        _ => c,
    }
}

#[cfg(test)]
mod tests;
