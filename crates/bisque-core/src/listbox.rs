//! ListBox: a list of options with one Tab stop, a current option moved by the keyboard, and a
//! single or multiple selection (APG Listbox; React Aria `useListBox` + `useSelectableCollection`).
//!
//! - **The current option** (React Aria's focused key, APG's active descendant) is a key, so
//!   filtering or reordering never moves it to another option. When it goes away, the option now
//!   in its place becomes current.
//! - **Entering the list**: with single selection the selected option is current (APG). Otherwise
//!   the option that was current stays so; the first time it is the first selected option, else
//!   the first enabled one. Entering never changes the selection.
//! - **Keys**: arrows, Home/End and Page Up/Down move, skipping disabled options; Space selects or
//!   deselects; Enter does the same, or runs the action when the list has actions; Shift extends a
//!   range; Ctrl+A selects all; Escape clears the selection, and is left alone when there is
//!   nothing to clear. What a move or a press does to the selection is [`crate::selection`].
//!
//! Sans-IO: the caller passes keys, presses and the time in, and gets an [`Outcome`] back.

use std::hash::Hash;

use crate::collection::Collection;
use crate::modality::PointerType;
use crate::navigation::{self, Wrap};
use crate::selection::{Modifiers, Selection, SelectionConfig, SelectionMode};
use crate::typeahead::Typeahead;

/// The list as the caller shows it this frame.
#[derive(Clone, Copy, Debug)]
pub struct Props<'a, K> {
    /// The options.
    pub items: &'a Collection<K>,
    /// How they are selected.
    pub selection: SelectionConfig,
    /// Whether arrows go round at the ends.
    pub wrap: Wrap,
    /// How many options Page Up and Page Down move by.
    pub page: usize,
    /// Enter and a double click run an action instead of selecting. A list whose options can't be
    /// selected ([`SelectionMode::None`]) always runs the action, on any press.
    pub actions: bool,
}

/// A key the list handles, already turned into "next" and "previous" for its orientation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// The next option.
    Next,
    /// The previous option.
    Prev,
    /// The first option.
    Home,
    /// The last option.
    End,
    /// A page further.
    PageDown,
    /// A page back.
    PageUp,
    /// Select or deselect the current option.
    Space,
    /// Run the action, or as Space.
    Enter,
    /// Ctrl+A.
    SelectAll,
    /// Clear the selection.
    Escape,
}

/// Where a list that opens in a popup starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// On the first selected option, else the first one.
    SelectedOrFirst,
    /// On the first selected option, else the last one (Up on a closed select).
    SelectedOrLast,
    /// On the first option.
    First,
    /// On the last option.
    Last,
}

/// What a key or a press did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome<K> {
    /// The list used it. If not, leave it to whatever is around the list.
    pub handled: bool,
    /// The selection changed.
    pub changed: bool,
    /// Bring the current option into view.
    pub reveal: bool,
    /// Run this option's action.
    pub action: Option<K>,
    /// The option pressed or chosen by key, also when that changed nothing (a select closes).
    pub pressed: Option<K>,
}

impl<K> Default for Outcome<K> {
    fn default() -> Self {
        Self { handled: false, changed: false, reveal: false, action: None, pressed: None }
    }
}

/// A listbox's state between frames.
#[derive(Clone, Debug)]
pub struct ListBox<K> {
    active: Option<K>,
    /// Where the current option was, for when it goes away.
    position: usize,
    typeahead: Typeahead,
}

impl<K> Default for ListBox<K> {
    fn default() -> Self {
        Self { active: None, position: 0, typeahead: Typeahead::default() }
    }
}

impl<K: Clone + Eq + Hash> ListBox<K> {
    /// The current option.
    pub fn active(&self) -> Option<&K> {
        self.active.as_ref()
    }

    /// Follow this frame's options: if the current one is gone or disabled, the nearest enabled
    /// one from its place on (else before it) becomes current. Returns whether it changed.
    pub fn sync(&mut self, props: &Props<'_, K>) -> bool {
        let Some(active) = &self.active else { return false };
        let items = props.items;
        match items.index_of(active) {
            Some(i) if !items.is_disabled(i) => {
                self.position = i;
                false
            }
            at => {
                let from = at.unwrap_or(self.position);
                let next = (from..items.len()).find(|&i| !items.is_disabled(i)).or_else(|| (0..from.min(items.len())).rev().find(|&i| !items.is_disabled(i)));
                self.typeahead.reset();
                self.set(items, next);
                true
            }
        }
    }

    /// The list got keyboard focus: choose the current option.
    pub fn focus_in(&mut self, props: &Props<'_, K>, selection: &Selection<K>) {
        self.sync(props);
        let items = props.items;
        let selected = || selection.keys_in_order(items, &props.selection).filter_map(|k| items.index_of(k)).find(|&i| !items.is_disabled(i));
        let keep = self.active.is_some() && props.selection.mode != SelectionMode::Single;
        if keep {
            return;
        }
        let current = self.active.as_ref().and_then(|k| items.index_of(k));
        let to = selected().or(current).or_else(|| navigation::first(items.len(), |i| items.is_disabled(i)));
        self.set(items, to);
    }

    /// The list opened in a popup: start afresh at `entry`, whatever was current before.
    pub fn open(&mut self, props: &Props<'_, K>, selection: &Selection<K>, entry: Entry) {
        let items = props.items;
        let off = |i: usize| items.is_disabled(i);
        let selected = match entry {
            Entry::SelectedOrFirst | Entry::SelectedOrLast => {
                selection.keys_in_order(items, &props.selection).filter_map(|k| items.index_of(k)).find(|&i| !off(i))
            }
            Entry::First | Entry::Last => None,
        };
        let to = selected.or_else(|| match entry {
            Entry::SelectedOrFirst | Entry::First => navigation::first(items.len(), off),
            Entry::SelectedOrLast | Entry::Last => navigation::last(items.len(), off),
        });
        self.typeahead.reset();
        self.set(items, to);
    }

    /// The list lost keyboard focus.
    pub fn focus_out(&mut self) {
        self.typeahead.reset();
    }

    /// Make `key` current without touching the selection (an assistive technology's focus).
    pub fn activate(&mut self, props: &Props<'_, K>, key: &K) -> bool {
        match props.items.index_of(key).filter(|&i| !props.items.is_disabled(i)) {
            Some(i) => {
                self.typeahead.reset();
                self.set(props.items, Some(i));
                true
            }
            None => false,
        }
    }

    /// A key was pressed while the list has focus.
    pub fn key(&mut self, props: &Props<'_, K>, selection: &mut Selection<K>, key: Key, modifiers: Modifiers) -> Outcome<K> {
        let config = &props.selection;
        let mut out = Outcome { handled: true, ..Outcome::default() };
        match key {
            Key::SelectAll => {
                let before = selection.clone();
                out.handled = selection.select_all_key(props.items, config);
                out.changed = *selection != before;
                return out;
            }
            Key::Escape => {
                out.changed = selection.escape_key(config);
                out.handled = out.changed;
                return out;
            }
            Key::Space | Key::Enter => {
                self.typeahead.reset();
                let Some(active) = self.active.clone() else {
                    out.handled = false;
                    return out;
                };
                let pressed = self.press(props, selection, &active, PointerType::Keyboard, modifiers, key == Key::Enter);
                return Outcome { handled: true, ..pressed };
            }
            _ => {}
        }
        let (items, len) = (props.items, props.items.len());
        let disabled = |i: usize| items.is_disabled(i);
        let from = self.active.as_ref().and_then(|k| items.index_of(k));
        let ends = matches!(key, Key::Home | Key::End);
        let to = match key {
            Key::Next => navigation::next(len, from, props.wrap, disabled),
            Key::Prev => navigation::prev(len, from, props.wrap, disabled),
            Key::Home => navigation::first(len, disabled),
            Key::End => navigation::last(len, disabled),
            Key::PageDown => navigation::page_down(len, from, props.page, disabled),
            _ => navigation::page_up(len, from, props.page, disabled),
        };
        let Some(to) = to else {
            out.handled = false;
            return out;
        };
        // An arrow that had nowhere to go changes nothing (React Aria).
        if from == Some(to) && !ends {
            self.typeahead.reset();
            out.reveal = true;
            return out;
        }
        self.move_to(props, selection, to, modifiers.shift && (!ends || modifiers.toggle), modifiers.toggle)
    }

    /// Make the option at `to` current, as an arrow key does: the selection follows if it follows
    /// focus, unless `keep`; `extend` selects up to it.
    pub fn move_to(&mut self, props: &Props<'_, K>, selection: &mut Selection<K>, to: usize, extend: bool, keep: bool) -> Outcome<K> {
        self.typeahead.reset();
        self.set(props.items, Some(to));
        let changed = selection.focus_moved(props.items, &props.selection, &props.items.items()[to].key, extend, keep);
        Outcome { handled: true, changed, reveal: true, ..Outcome::default() }
    }

    /// Is a search in progress, so that Space is part of it?
    pub fn is_searching(&self, now: f64) -> bool {
        self.typeahead.is_searching(now)
    }

    /// A character was typed. Moves to the next option starting with the search; the selection
    /// follows if it follows focus.
    pub fn type_char(&mut self, props: &Props<'_, K>, selection: &mut Selection<K>, ch: char, now: f64) -> Outcome<K> {
        let items = props.items;
        let from = self.active.as_ref().and_then(|k| items.index_of(k));
        let found = self.typeahead.type_char(ch, now, from, items.len(), |i| items.items()[i].label.as_str(), |i| items.is_disabled(i));
        let Some(i) = found else { return Outcome::default() };
        self.set(items, Some(i));
        let changed = from != Some(i) && selection.focus_moved(items, &props.selection, &items.items()[i].key, false, false);
        Outcome { handled: true, changed, reveal: true, ..Outcome::default() }
    }

    /// An option was pressed; `action` is Enter or the second click of a double click.
    pub fn press(
        &mut self,
        props: &Props<'_, K>,
        selection: &mut Selection<K>,
        key: &K,
        pointer: PointerType,
        modifiers: Modifiers,
        action: bool,
    ) -> Outcome<K> {
        if !self.activate(props, key) {
            return Outcome::default();
        }
        let mut out = Outcome { handled: true, reveal: true, pressed: Some(key.clone()), ..Outcome::default() };
        if props.selection.mode == SelectionMode::None || (props.actions && action) {
            out.action = Some(key.clone());
        } else {
            out.changed = selection.press(props.items, &props.selection, key, pointer, modifiers);
        }
        out
    }

    fn set(&mut self, items: &Collection<K>, to: Option<usize>) {
        self.active = to.and_then(|i| items.get(i)).map(|i| i.key.clone());
        if let Some(i) = to {
            self.position = i;
        }
    }
}

#[cfg(test)]
mod tests;
