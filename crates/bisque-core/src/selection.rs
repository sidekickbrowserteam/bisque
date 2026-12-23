//! Which items of a collection are selected: single or multiple, toggle or replace behavior,
//! ranges with Shift, select all, and "select follows focus".
//!
//! A port of React Aria's `SelectionManager` (`react-stately/src/selection/SelectionManager.ts`),
//! plus the input rules from `useSelectableItem` (pointer) and `useSelectableCollection`
//! (keyboard):
//!
//! - **Toggle behavior** (checkbox-style lists): pressing an item toggles it.
//! - **Replace behavior** (file-manager-style lists): pressing an item selects only it; Ctrl
//!   (Cmd on Apple) toggles it; Shift selects the range from the anchor. Touch and assistive
//!   technology always toggle, because they have no modifier keys. Moving focus with the keyboard
//!   moves the selection too, unless Ctrl/Alt is held.
//! - Shift+arrows extend the range; Ctrl+Shift+Home/End extend to the ends; Ctrl+A selects all.
//! - Escape clears the selection, but is *not consumed* when there is nothing to clear or
//!   clearing isn't allowed, so a surrounding dialog can close.
//! - Disabled items are never added (also not by ranges or "select all").
//!
//! The value belongs to the caller (PLAN.md D4): every method changes the [`Selection`] it is
//! called on and returns whether it changed. A component calls it on a copy and reports the
//! copy through `Change` when it did.

use crate::collection::Collection;
use crate::modality::PointerType;
use std::collections::HashSet;
use std::hash::Hash;

/// How many items can be selected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectionMode {
    /// Nothing is selectable (an action list or plain menu).
    None,
    /// At most one.
    #[default]
    Single,
    /// Any number.
    Multiple,
}

/// What pressing an item does in multiple selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectionBehavior {
    /// Toggle the item (checkbox lists).
    #[default]
    Toggle,
    /// Select only the item; modifiers toggle or extend (file managers, tables).
    Replace,
}

/// Selection settings for a collection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectionConfig {
    /// How many.
    pub mode: SelectionMode,
    /// Toggle or replace.
    pub behavior: SelectionBehavior,
    /// Never let the last selected item be deselected.
    pub disallow_empty: bool,
}

impl SelectionConfig {
    /// Single selection, toggle behavior.
    pub const SINGLE: Self = Self { mode: SelectionMode::Single, behavior: SelectionBehavior::Toggle, disallow_empty: false };
    /// Multiple selection, toggle behavior.
    pub const MULTIPLE: Self = Self { mode: SelectionMode::Multiple, behavior: SelectionBehavior::Toggle, disallow_empty: false };

    /// Should keyboard focus moves select (React Aria `selectOnFocus` default)?
    pub fn select_on_focus(&self) -> bool {
        self.behavior == SelectionBehavior::Replace
    }
}

/// Modifier keys held during a press or key, already mapped for the platform:
/// `toggle` is Ctrl on Windows/Linux and Cmd on Apple platforms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// Shift.
    pub shift: bool,
    /// Ctrl (Cmd on Apple).
    pub toggle: bool,
}

/// The selected keys. `all` stands for "every selectable item", including ones added later
/// (React Aria's `'all'`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection<K: Eq + Hash> {
    keys: HashSet<K>,
    all: bool,
    anchor: Option<K>,
    current: Option<K>,
}

impl<K: Eq + Hash> Default for Selection<K> {
    fn default() -> Self {
        Self { keys: HashSet::new(), all: false, anchor: None, current: None }
    }
}

impl<K: Clone + Eq + Hash> Selection<K> {
    /// Nothing selected.
    pub fn new() -> Self {
        Self::default()
    }

    /// Exactly these keys.
    pub fn from_keys(keys: impl IntoIterator<Item = K>) -> Self {
        Self { keys: keys.into_iter().collect(), ..Self::default() }
    }

    /// "Everything selectable."
    pub fn all() -> Self {
        Self { all: true, ..Self::default() }
    }

    /// Is this the "all" value?
    pub fn is_all(&self) -> bool {
        self.all
    }

    /// The range anchor (where Shift ranges start).
    pub fn anchor(&self) -> Option<&K> {
        self.anchor.as_ref()
    }

    /// Nothing selected?
    pub fn is_empty(&self) -> bool {
        !self.all && self.keys.is_empty()
    }

    /// More than one key, or "all"?
    pub fn is_several(&self) -> bool {
        self.all || self.keys.len() > 1
    }

    /// Can `key` be selected at all?
    pub fn can_select(collection: &Collection<K>, config: &SelectionConfig, key: &K) -> bool {
        config.mode != SelectionMode::None && collection.item(key).is_some_and(|i| !i.disabled)
    }

    /// Is `key` selected?
    pub fn is_selected(&self, collection: &Collection<K>, config: &SelectionConfig, key: &K) -> bool {
        match config.mode {
            SelectionMode::None => false,
            _ if self.all => Self::can_select(collection, config, key),
            _ => self.keys.contains(key),
        }
    }

    /// The selected keys, in collection order. Keys not in the collection are left out.
    pub fn keys_in_order<'a>(&'a self, collection: &'a Collection<K>, config: &'a SelectionConfig) -> impl Iterator<Item = &'a K> + 'a {
        collection.items().iter().map(|i| &i.key).filter(move |k| self.is_selected(collection, config, k))
    }

    /// The first selected key in collection order.
    pub fn first_selected<'a>(&'a self, collection: &'a Collection<K>, config: &'a SelectionConfig) -> Option<&'a K> {
        self.keys_in_order(collection, config).next()
    }

    /// The last selected key in collection order.
    pub fn last_selected<'a>(&'a self, collection: &'a Collection<K>, config: &'a SelectionConfig) -> Option<&'a K> {
        self.keys_in_order(collection, config).last()
    }

    /// Is every selectable item selected (and at least one)?
    pub fn is_select_all(&self, collection: &Collection<K>, config: &SelectionConfig) -> bool {
        if self.is_empty() {
            return false;
        }
        self.all || selectable(collection, config).all(|k| self.keys.contains(k))
    }

    // --- changes (React Aria SelectionManager) -------------------------------------------------

    /// Select from the anchor to `to`, deselecting the previous range.
    pub fn extend(&mut self, collection: &Collection<K>, config: &SelectionConfig, to: &K) -> bool {
        match config.mode {
            SelectionMode::None => false,
            SelectionMode::Single => self.replace(collection, config, to),
            SelectionMode::Multiple => {
                let next = if self.all {
                    // React Aria adds `to` unchecked here, so a disabled item could end up
                    // selected (found by the property test); only add it if selectable.
                    let keys = if Self::can_select(collection, config, to) { HashSet::from([to.clone()]) } else { HashSet::new() };
                    Self { keys, all: false, anchor: Some(to.clone()), current: Some(to.clone()) }
                } else {
                    // An anchor that isn't in the collection any more starts a new range here
                    // (React Aria would select nothing).
                    let anchor = self.anchor.clone().filter(|a| collection.index_of(a).is_some()).unwrap_or_else(|| to.clone());
                    let current = self.current.clone().unwrap_or_else(|| to.clone());
                    let mut keys = self.keys.clone();
                    for k in collection.key_range(&anchor, &current) {
                        keys.remove(k);
                    }
                    for k in collection.key_range(to, &anchor) {
                        if Self::can_select(collection, config, k) {
                            keys.insert(k.clone());
                        }
                    }
                    Self { keys, all: false, anchor: Some(anchor), current: Some(to.clone()) }
                };
                self.commit(config, next)
            }
        }
    }

    /// Flip `key`.
    pub fn toggle(&mut self, collection: &Collection<K>, config: &SelectionConfig, key: &K) -> bool {
        match config.mode {
            SelectionMode::None => return false,
            SelectionMode::Single if !self.is_selected(collection, config, key) => return self.replace(collection, config, key),
            _ => {}
        }
        let mut next = if self.all { Self::from_keys(selectable(collection, config).cloned()) } else { self.clone() };
        if next.keys.contains(key) {
            next.keys.remove(key);
        } else if Self::can_select(collection, config, key) {
            next.keys.insert(key.clone());
            next.anchor = Some(key.clone());
            next.current = Some(key.clone());
        }
        if config.disallow_empty && next.keys.is_empty() {
            return false;
        }
        self.set(next)
    }

    /// Select only `key` (or nothing, if it can't be selected).
    pub fn replace(&mut self, collection: &Collection<K>, config: &SelectionConfig, key: &K) -> bool {
        if config.mode == SelectionMode::None {
            return false;
        }
        let next = if Self::can_select(collection, config, key) {
            Self { keys: HashSet::from([key.clone()]), all: false, anchor: Some(key.clone()), current: Some(key.clone()) }
        } else {
            Self::new()
        };
        self.commit(config, next)
    }

    /// Select exactly `keys` (only the first in single mode).
    pub fn set_keys(&mut self, config: &SelectionConfig, keys: impl IntoIterator<Item = K>) -> bool {
        let take = match config.mode {
            SelectionMode::None => return false,
            SelectionMode::Single => 1,
            SelectionMode::Multiple => usize::MAX,
        };
        self.commit(config, Self::from_keys(keys.into_iter().take(take)))
    }

    /// Select everything selectable (multiple mode only).
    pub fn select_all(&mut self, collection: &Collection<K>, config: &SelectionConfig) -> bool {
        // With nothing to select, "all" would silently select whatever is added later.
        if config.mode == SelectionMode::Multiple && !self.is_select_all(collection, config) && selectable(collection, config).next().is_some() {
            return self.set(Self::all());
        }
        false
    }

    /// Deselect everything, unless empty selection is disallowed.
    pub fn clear(&mut self, config: &SelectionConfig) -> bool {
        if !config.disallow_empty && !self.is_empty() {
            return self.set(Self::new());
        }
        false
    }

    /// Select all, or clear if everything is selected.
    pub fn toggle_select_all(&mut self, collection: &Collection<K>, config: &SelectionConfig) -> bool {
        if self.is_select_all(collection, config) {
            self.clear(config)
        } else {
            self.select_all(collection, config)
        }
    }

    /// Store `next`, refusing to empty a non-empty selection when that is disallowed. (React Aria
    /// enforces that in `toggleSelection`/`clearSelection` only and relies on disabled items not
    /// being pressable; here the model guards it for every change.)
    fn commit(&mut self, config: &SelectionConfig, next: Self) -> bool {
        if config.disallow_empty && next.is_empty() && !self.is_empty() {
            return false;
        }
        self.set(next)
    }

    fn set(&mut self, next: Self) -> bool {
        let changed = next.keys != self.keys || next.all != self.all;
        *self = next;
        changed
    }

    // --- input rules ---------------------------------------------------------------------------

    /// An item was pressed (React Aria `useSelectableItem` `onSelect`).
    pub fn press(&mut self, collection: &Collection<K>, config: &SelectionConfig, key: &K, pointer: PointerType, modifiers: Modifiers) -> bool {
        if pointer == PointerType::Keyboard && modifiers.toggle {
            return self.toggle(collection, config, key);
        }
        match config.mode {
            SelectionMode::None => false,
            SelectionMode::Single => {
                if self.is_selected(collection, config, key) && !config.disallow_empty {
                    self.toggle(collection, config, key)
                } else {
                    self.replace(collection, config, key)
                }
            }
            SelectionMode::Multiple if modifiers.shift => self.extend(collection, config, key),
            SelectionMode::Multiple
                if config.behavior == SelectionBehavior::Toggle || modifiers.toggle || matches!(pointer, PointerType::Touch | PointerType::Virtual) =>
            {
                self.toggle(collection, config, key)
            }
            SelectionMode::Multiple => self.replace(collection, config, key),
        }
    }

    /// Keyboard focus moved to `key` (React Aria `navigateToKey`). `extend` is Shift for arrows
    /// and Page Up/Down, Ctrl+Shift for Home/End; `keep` is the non-contiguous modifier (Ctrl, or
    /// Alt on Apple), which moves focus without touching the selection.
    pub fn focus_moved(&mut self, collection: &Collection<K>, config: &SelectionConfig, key: &K, extend: bool, keep: bool) -> bool {
        if extend && config.mode == SelectionMode::Multiple {
            self.extend(collection, config, key)
        } else if config.select_on_focus() && !keep {
            self.replace(collection, config, key)
        } else {
            false
        }
    }

    /// Ctrl+A (Cmd+A). Returns whether the key was handled.
    pub fn select_all_key(&mut self, collection: &Collection<K>, config: &SelectionConfig) -> bool {
        if config.mode == SelectionMode::Multiple {
            self.select_all(collection, config);
            return true;
        }
        false
    }

    /// Escape. Returns whether the key was handled; when it wasn't, let it through (a dialog
    /// may close on it).
    pub fn escape_key(&mut self, config: &SelectionConfig) -> bool {
        self.clear(config)
    }
}

fn selectable<'a, K: Clone + Eq + Hash>(collection: &'a Collection<K>, config: &'a SelectionConfig) -> impl Iterator<Item = &'a K> + 'a {
    collection.items().iter().filter(move |i| config.mode != SelectionMode::None && !i.disabled).map(|i| &i.key)
}

#[cfg(test)]
mod tests;
