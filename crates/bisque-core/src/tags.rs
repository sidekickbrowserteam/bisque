//! TagGroup: a row of tags that wraps, with one Tab stop; tags can be removed, and selected (React
//! Aria `useTagGroup` + `useTag`; no APG pattern).
//!
//! Everything a list does is [`crate::listbox`]'s: the current tag, moving (round at the ends),
//! typeahead and selection. This adds removal:
//!
//! - **Delete or Backspace** removes the current tag, or every selected one if it is selected.
//! - **The tag now in its place becomes current**, else the one before it; that is
//!   [`Tags::sync`], once the caller has taken the tags out.
//!
//! Sans-IO: the caller passes keys and presses in and gets an [`Outcome`] back.

use std::hash::Hash;

use crate::collection::Collection;
use crate::listbox::{self, ListBox};
use crate::modality::PointerType;
use crate::navigation::Wrap;
use crate::selection::{Modifiers, Selection, SelectionConfig, SelectionMode};

/// The tags as the caller shows them this frame.
#[derive(Clone, Copy, Debug)]
pub struct Props<'a, K> {
    /// The tags.
    pub tags: &'a Collection<K>,
    /// How they are selected.
    pub selection: SelectionConfig,
    /// Tags have an action, for Enter and a double click; any press without selection.
    pub actions: bool,
    /// Tags can be removed.
    pub removable: bool,
    /// Whether arrows go round at the ends.
    pub wrap: Wrap,
}

impl<'a, K> Props<'a, K> {
    fn list(&self) -> listbox::Props<'a, K> {
        listbox::Props { items: self.tags, selection: self.selection, wrap: self.wrap, page: 1, actions: self.actions }
    }

    /// Pressing a tag does something.
    pub fn interactive(&self) -> bool {
        self.actions || self.selection.mode != SelectionMode::None
    }
}

/// A key the tags handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Moves or selects.
    List(listbox::Key),
    /// Delete or Backspace.
    Remove,
}

/// What a key or a press did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome<K> {
    /// The tags used it.
    pub handled: bool,
    /// The selection changed.
    pub changed: bool,
    /// Run this tag's action.
    pub action: Option<K>,
    /// Take these out, in their order.
    pub removed: Vec<K>,
}

impl<K> Default for Outcome<K> {
    fn default() -> Self {
        Self { handled: false, changed: false, action: None, removed: Vec::new() }
    }
}

impl<K> From<listbox::Outcome<K>> for Outcome<K> {
    fn from(o: listbox::Outcome<K>) -> Self {
        Self { handled: o.handled, changed: o.changed, action: o.action, removed: Vec::new() }
    }
}

/// A tag group's state between frames. Call [`Tags::sync`] first in every frame.
#[derive(Clone, Debug)]
pub struct Tags<K> {
    list: ListBox<K>,
    /// Removed since the last [`Tags::sync`]: the caller still shows them.
    gone: Vec<K>,
}

impl<K> Default for Tags<K> {
    fn default() -> Self {
        Self { list: ListBox::default(), gone: Vec::new() }
    }
}

impl<K: Clone + Eq + Hash> Tags<K> {
    /// The current tag.
    pub fn active(&self) -> Option<&K> {
        self.list.active()
    }

    /// Follow this frame's tags: if the current one is gone, the one in its place becomes current.
    pub fn sync(&mut self, props: &Props<'_, K>) -> bool {
        self.gone.clear();
        self.list.sync(&props.list())
    }

    /// The group got keyboard focus: choose the current tag as a list does.
    pub fn focus_in(&mut self, props: &Props<'_, K>, selection: &Selection<K>) {
        self.list.focus_in(&props.list(), selection);
    }

    /// The group lost keyboard focus.
    pub fn focus_out(&mut self) {
        self.list.focus_out();
    }

    /// Make a tag current without touching the selection.
    pub fn activate(&mut self, props: &Props<'_, K>, key: &K) -> bool {
        self.list.activate(&props.list(), key)
    }

    /// Several keys can come before the caller takes a removed tag out: go on from the tag that
    /// will be in its place. Returns whether there is a current tag.
    fn settle(&mut self, props: &Props<'_, K>) -> bool {
        let Some(at) = self.list.active().and_then(|k| props.tags.index_of(k)) else { return false };
        let usable = |i: &usize| !props.tags.is_disabled(*i) && !self.gone.contains(&props.tags.items()[*i].key);
        if usable(&at) {
            return true;
        }
        let Some(to) = (at..props.tags.len()).find(usable).or_else(|| (0..at).rev().find(usable)) else { return false };
        self.list.activate(&props.list(), &props.tags.items()[to].key)
    }

    /// Is there a tag to go to after the current one?
    pub fn is_last(&self, props: &Props<'_, K>) -> bool {
        let at = self.list.active().and_then(|k| props.tags.index_of(k)).map_or(0, |i| i + 1);
        (at..props.tags.len()).all(|i| props.tags.is_disabled(i) || self.gone.contains(&props.tags.items()[i].key))
    }

    /// Have all usable tags been removed?
    pub fn is_empty(&self, props: &Props<'_, K>) -> bool {
        props.tags.items().iter().all(|t| t.disabled || self.gone.contains(&t.key))
    }

    /// A key was pressed while the group has focus.
    pub fn key(&mut self, props: &Props<'_, K>, selection: &mut Selection<K>, key: Key, modifiers: Modifiers) -> Outcome<K> {
        if !self.settle(props) {
            return Outcome::default();
        }
        match key {
            Key::Remove => {
                let Some(active) = self.list.active().cloned().filter(|_| props.removable) else { return Outcome::default() };
                let all = selection.is_selected(props.tags, &props.selection, &active);
                let removed: Vec<K> = if all {
                    selection.keys_in_order(props.tags, &props.selection).filter(|k| !self.gone.contains(k)).cloned().collect()
                } else {
                    vec![active]
                };
                self.gone.extend(removed.iter().cloned());
                Outcome { handled: true, removed, ..Outcome::default() }
            }
            Key::List(listbox::Key::Space | listbox::Key::Enter) if !props.interactive() => Outcome::default(),
            Key::List(key) => self.list.key(&props.list(), selection, key, modifiers).into(),
        }
    }

    /// The remove button of a tag was pressed: only that one goes, also when it is selected.
    pub fn remove(&mut self, props: &Props<'_, K>, key: &K) -> Outcome<K> {
        if !props.removable || self.gone.contains(key) || !self.activate(props, key) {
            return Outcome::default();
        }
        self.gone.push(key.clone());
        Outcome { handled: true, removed: vec![key.clone()], ..Outcome::default() }
    }

    /// Is a search in progress, so that Space is part of it?
    pub fn is_searching(&self, now: f64) -> bool {
        self.list.is_searching(now)
    }

    /// A character was typed: go to the next tag starting with the search.
    pub fn type_char(&mut self, props: &Props<'_, K>, selection: &mut Selection<K>, ch: char, now: f64) -> Outcome<K> {
        self.list.type_char(&props.list(), selection, ch, now).into()
    }

    /// A tag was pressed; `action` is Enter or the second click of a double click.
    pub fn press(
        &mut self,
        props: &Props<'_, K>,
        selection: &mut Selection<K>,
        key: &K,
        pointer: PointerType,
        modifiers: Modifiers,
        action: bool,
    ) -> Outcome<K> {
        if !props.interactive() {
            return Outcome { handled: self.activate(props, key), ..Outcome::default() };
        }
        self.list.press(&props.list(), selection, key, pointer, modifiers, action).into()
    }
}

#[cfg(test)]
mod tests;
