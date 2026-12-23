//! Menu decisions that don't need egui: where focus goes when a menu opens, which keys open it
//! from its trigger, and whether choosing an item closes it.
//!
//! Sources: APG Menu Button and Menu patterns; React Aria `useMenuTrigger` (Enter, Space and Down
//! open on the first item, Up on the last; a mouse press opens with no item focused) and
//! `useMenuItem`; Radix `DropdownMenu`; Base UI `Menu`.

use crate::modality::PointerType;
use crate::navigation;

/// Where focus goes when a menu opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FocusStrategy {
    /// Nowhere in the menu: it opened under a mouse, and focus stays on the trigger until the
    /// pointer moves onto an item or an arrow key is pressed (React Aria, Radix).
    #[default]
    None,
    /// The first enabled item (keyboard, screen reader).
    First,
    /// The last enabled item (Up on the trigger).
    Last,
}

impl FocusStrategy {
    /// How a menu opened by this kind of activation focuses: a keyboard or an assistive
    /// technology lands on the first item; a pointer doesn't move focus into the menu.
    pub fn for_pointer(pointer: PointerType) -> Self {
        match pointer {
            PointerType::Keyboard | PointerType::Virtual => FocusStrategy::First,
            PointerType::Mouse | PointerType::Pen | PointerType::Touch => FocusStrategy::None,
        }
    }

    /// The item it lands on, of `len` items with `disabled` ones skipped.
    pub fn target(self, len: usize, disabled: impl Fn(usize) -> bool) -> Option<usize> {
        match self {
            FocusStrategy::None => None,
            FocusStrategy::First => navigation::first(len, disabled),
            FocusStrategy::Last => navigation::last(len, disabled),
        }
    }
}

/// The current item went away or was disabled: which of the items there are `now` takes its place.
/// The nearest usable one that came after it, else the nearest before it; if none of the old ones
/// is left, the one now at its place (or the last).
pub fn successor<K: PartialEq>(before: &[K], at: usize, now: &[K], disabled: impl Fn(usize) -> bool) -> Option<usize> {
    let here = |k: &K| now.iter().position(|n| n == k).filter(|&i| !disabled(i));
    let after = before.iter().skip(at + 1).find_map(here);
    let old = after.or_else(|| before.iter().take(at).rev().find_map(here));
    old.or_else(|| (at..now.len()).chain((0..at.min(now.len())).rev()).find(|&i| !disabled(i)))
}

/// The kind of a menu item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemKind {
    /// An action (`menuitem`).
    Action,
    /// A toggle (`menuitemcheckbox`).
    Checkbox,
    /// One of a set (`menuitemradio`).
    Radio,
}

/// Does choosing an item close the menu? Space on a checkbox or radio item changes it and keeps
/// the menu open, so several can be set in a row (APG Menu: "Space: (Optional) ... changes the
/// state without closing the menu"); Enter, a click or a screen reader's click closes it
/// (Radix, React Aria `closeOnSelect`), unless the menu keeps itself open.
pub fn closes_on_choose(kind: ItemKind, by_space: bool, keep_open: bool) -> bool {
    if keep_open {
        return false;
    }
    !(by_space && kind != ItemKind::Action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_item_follows_one_that_went_then_the_one_before() {
        let none = |_| false;
        assert_eq!(successor(&["a", "b", "c"], 1, &["a", "c"], none), Some(1));
        assert_eq!(successor(&["a", "b", "c"], 2, &["a", "b"], none), Some(1), "the last went");
        assert_eq!(successor(&["a", "b", "c"], 2, &["b", "x", "y"], none), Some(0), "an old one before a new one at its place");
        assert_eq!(successor(&["a", "b", "c"], 1, &["new", "a", "c"], none), Some(2), "found where it is now");
        assert_eq!(successor(&["a", "b", "c", "d"], 1, &["a", "b", "c", "d"], |i| i == 1 || i == 2), Some(3), "disabled ones are passed over");
        assert_eq!(successor(&["a", "b", "c"], 1, &["x", "y"], none), Some(1), "all new: the same place");
        assert_eq!(successor(&["a", "b", "c"], 2, &["x", "y"], none), Some(1), "all new and fewer: the last");
        assert_eq!(successor(&["a", "b"], 0, &["b"], |_| true), None);
        assert_eq!(successor(&["a"], 0, &[], none), None);
    }

    #[test]
    fn keyboard_and_screen_readers_land_on_the_first_item_pointers_on_none() {
        assert_eq!(FocusStrategy::for_pointer(PointerType::Keyboard), FocusStrategy::First);
        assert_eq!(FocusStrategy::for_pointer(PointerType::Virtual), FocusStrategy::First);
        for p in [PointerType::Mouse, PointerType::Pen, PointerType::Touch] {
            assert_eq!(FocusStrategy::for_pointer(p), FocusStrategy::None);
        }
    }

    #[test]
    fn targets_skip_disabled_items() {
        let disabled = |i: usize| i == 0 || i == 3;
        assert_eq!(FocusStrategy::First.target(4, disabled), Some(1));
        assert_eq!(FocusStrategy::Last.target(4, disabled), Some(2));
        assert_eq!(FocusStrategy::None.target(4, disabled), None);
        assert_eq!(FocusStrategy::First.target(0, |_| false), None);
        assert_eq!(FocusStrategy::Last.target(2, |_| true), None);
    }

    #[test]
    fn space_keeps_checkable_items_open_and_everything_else_closes() {
        assert!(closes_on_choose(ItemKind::Action, false, false));
        assert!(closes_on_choose(ItemKind::Action, true, false));
        assert!(closes_on_choose(ItemKind::Checkbox, false, false));
        assert!(!closes_on_choose(ItemKind::Checkbox, true, false));
        assert!(!closes_on_choose(ItemKind::Radio, true, false));
        for kind in [ItemKind::Action, ItemKind::Checkbox, ItemKind::Radio] {
            for space in [false, true] {
                assert!(!closes_on_choose(kind, space, true), "keep_open wins");
            }
        }
    }
}
