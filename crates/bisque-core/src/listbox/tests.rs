//! The listbox machine: APG Listbox, cases from React Aria (`ListBox.test.js`,
//! `useSelectableCollection`) and Base UI (`ListboxRoot.test.tsx`), and a model.

use super::*;
use crate::collection::Item;
use crate::selection::SelectionBehavior;
use proptest::prelude::*;

const NONE: Modifiers = Modifiers { shift: false, toggle: false };
const SHIFT: Modifiers = Modifiers { shift: true, toggle: false };
const CTRL: Modifiers = Modifiers { shift: false, toggle: true };
const BOTH: Modifiers = Modifiers { shift: true, toggle: true };
const REPLACE: SelectionConfig = SelectionConfig { mode: SelectionMode::Multiple, behavior: SelectionBehavior::Replace, disallow_empty: false };

/// Options 0..n; `off` are disabled.
fn col(n: u8, off: &[u8]) -> Collection<u8> {
    Collection::new((0..n).map(|i| Item::new(i, format!("{}{i}", (b'a' + i % 26) as char)).disabled(off.contains(&i))).collect())
}

fn props(items: &Collection<u8>, selection: SelectionConfig) -> Props<'_, u8> {
    Props { items, selection, wrap: Wrap::Stop, page: 3, actions: false }
}

fn keys(s: &Selection<u8>, p: &Props<'_, u8>) -> Vec<u8> {
    s.keys_in_order(p.items, &p.selection).copied().collect()
}

#[test]
fn apg_entering_goes_to_the_selected_option_or_the_first_enabled_one() {
    let c = col(5, &[0]);
    let p = props(&c, SelectionConfig::SINGLE);
    let mut l = ListBox::default();
    l.focus_in(&p, &Selection::new());
    assert_eq!(l.active(), Some(&1));
    let mut l = ListBox::default();
    l.focus_in(&p, &Selection::from_keys([3]));
    assert_eq!(l.active(), Some(&3));
    let p = props(&c, SelectionConfig::MULTIPLE);
    let mut l = ListBox::default();
    l.focus_in(&p, &Selection::from_keys([4, 2]));
    assert_eq!(l.active(), Some(&2), "the first selected in list order");
    let mut l = ListBox::default();
    l.focus_in(&p, &Selection::from_keys([0]));
    assert_eq!(l.active(), Some(&1), "a selected but disabled option can't be current");
}

#[test]
fn coming_back_goes_to_the_selection_in_a_single_list_and_the_last_place_in_a_multiple_one() {
    let c = col(5, &[]);
    for (config, expected) in [(SelectionConfig::SINGLE, 1), (SelectionConfig::MULTIPLE, 3)] {
        let p = props(&c, config);
        let mut s = Selection::from_keys([1]);
        let mut l = ListBox::default();
        l.focus_in(&p, &s);
        l.key(&p, &mut s, Key::Next, NONE);
        l.key(&p, &mut s, Key::Next, NONE);
        assert_eq!(l.active(), Some(&3));
        l.focus_out();
        l.focus_in(&p, &s);
        assert_eq!(l.active(), Some(&expected), "{config:?}");
    }
    // Nothing selected in a single list: where it was.
    let p = props(&c, SelectionConfig::SINGLE);
    let mut l = ListBox::default();
    l.activate(&p, &3);
    l.focus_in(&p, &Selection::new());
    assert_eq!(l.active(), Some(&3));
}

#[test]
fn an_option_that_goes_away_hands_over_to_the_one_in_its_place() {
    // RS 'should move focus to the next item that is not disabled'.
    let mut l = ListBox::default();
    let c = col(5, &[]);
    l.activate(&props(&c, SelectionConfig::SINGLE), &2);
    let without = Collection::new([0u8, 1, 3, 4].map(|i| Item::new(i, "x").disabled(i == 3)).to_vec());
    assert!(l.sync(&props(&without, SelectionConfig::SINGLE)));
    assert_eq!(l.active(), Some(&4), "3 took its place but is disabled");
    let short = col(2, &[]);
    assert!(l.sync(&props(&short, SelectionConfig::SINGLE)));
    assert_eq!(l.active(), Some(&1), "past the end: the last one");
    let none = col(2, &[0, 1]);
    assert!(l.sync(&props(&none, SelectionConfig::SINGLE)));
    assert_eq!(l.active(), None);
    assert!(!l.sync(&props(&none, SelectionConfig::SINGLE)), "settled");
}

#[test]
fn reordering_keeps_the_current_option() {
    let mut l = ListBox::default();
    l.activate(&props(&col(3, &[]), SelectionConfig::SINGLE), &0);
    let c = Collection::new(vec![Item::new(2u8, "c"), Item::new(1, "b"), Item::new(0, "a")]);
    let p = props(&c, SelectionConfig::SINGLE);
    assert!(!l.sync(&p));
    let mut s = Selection::new();
    l.key(&p, &mut s, Key::Prev, NONE);
    assert_eq!(l.active(), Some(&1));
}

#[test]
fn enter_runs_the_action_and_space_selects_when_the_list_has_actions() {
    let c = col(3, &[]);
    let mut p = props(&c, SelectionConfig::MULTIPLE);
    let mut s = Selection::new();
    let mut l = ListBox::default();
    l.focus_in(&p, &s);
    assert!(l.key(&p, &mut s, Key::Enter, NONE).changed, "without actions Enter selects");
    p.actions = true;
    let out = l.key(&p, &mut s, Key::Enter, NONE);
    assert_eq!((out.action, out.changed), (Some(0), false));
    let out = l.key(&p, &mut s, Key::Space, NONE);
    assert_eq!((out.action, out.changed), (None, true));
    // An action list: every press is the action.
    p.selection.mode = SelectionMode::None;
    p.actions = false;
    for k in [Key::Enter, Key::Space] {
        assert_eq!(l.key(&p, &mut s, k, NONE).action, Some(0));
    }
    assert_eq!(l.press(&p, &mut s, &2, PointerType::Mouse, NONE, false).action, Some(2));
}

#[test]
fn escape_and_ctrl_a_pass_through_when_they_do_nothing() {
    let c = col(3, &[]);
    let p = props(&c, SelectionConfig::SINGLE);
    let mut s = Selection::from_keys([1]);
    let mut l = ListBox::default();
    l.focus_in(&p, &s);
    assert!(!l.key(&p, &mut s, Key::SelectAll, CTRL).handled, "single selection");
    assert!(l.key(&p, &mut s, Key::Escape, NONE).changed);
    assert!(!l.key(&p, &mut s, Key::Escape, NONE).handled, "a dialog around the list may close");
    let p = props(&c, SelectionConfig::MULTIPLE);
    let out = l.key(&p, &mut s, Key::SelectAll, CTRL);
    assert!(out.handled && out.changed && keys(&s, &p) == [0, 1, 2]);
    let out = l.key(&p, &mut s, Key::SelectAll, CTRL);
    assert!(out.handled && !out.changed, "again: used, nothing to do");
}

#[test]
fn an_arrow_with_nowhere_to_go_keeps_the_selection() {
    let c = col(3, &[]);
    let p = props(&c, REPLACE);
    let mut s = Selection::from_keys([0, 1, 2]);
    let mut l = ListBox::default();
    l.activate(&p, &2);
    let out = l.key(&p, &mut s, Key::Next, NONE);
    assert!(out.handled && !out.changed);
    assert_eq!(keys(&s, &p), [0, 1, 2]);
    assert!(l.key(&p, &mut s, Key::Prev, NONE).changed);
    assert_eq!(keys(&s, &p), [1], "a plain move onto a selected option selects only it");
}

#[test]
fn shift_home_only_moves_and_ctrl_shift_home_selects_up_to_it() {
    let c = col(5, &[1]);
    let p = props(&c, SelectionConfig::MULTIPLE);
    let mut s = Selection::new();
    let mut l = ListBox::default();
    l.press(&p, &mut s, &3, PointerType::Mouse, NONE, false);
    l.key(&p, &mut s, Key::Home, SHIFT);
    assert_eq!((l.active(), keys(&s, &p)), (Some(&0), vec![3]));
    l.activate(&p, &3);
    l.key(&p, &mut s, Key::Home, BOTH);
    assert_eq!((l.active(), keys(&s, &p)), (Some(&0), vec![0, 2, 3]), "disabled options are left out");
    l.key(&p, &mut s, Key::End, BOTH);
    assert_eq!(keys(&s, &p), [3, 4], "the range turns around its anchor");
}

#[test]
fn an_empty_list_uses_no_key() {
    let c = col(0, &[]);
    let p = props(&c, SelectionConfig::MULTIPLE);
    let (mut l, mut s) = (ListBox::default(), Selection::new());
    l.focus_in(&p, &s);
    for k in [Key::Next, Key::Prev, Key::Home, Key::End, Key::PageDown, Key::PageUp, Key::Space, Key::Enter, Key::Escape] {
        assert_eq!(l.key(&p, &mut s, k, NONE), Outcome::default(), "{k:?}");
    }
    assert_eq!(l.type_char(&p, &mut s, 'a', 0.0), Outcome::default());
}

#[test]
fn typing_moves_and_selects_only_when_selection_follows_focus() {
    let c = col(5, &[]);
    for (config, selected) in
        [(SelectionConfig::SINGLE, vec![]), (SelectionConfig { behavior: SelectionBehavior::Replace, ..SelectionConfig::SINGLE }, vec![3])]
    {
        let p = props(&c, config);
        let (mut l, mut s) = (ListBox::default(), Selection::new());
        l.focus_in(&p, &s);
        assert!(l.type_char(&p, &mut s, 'd', 0.0).handled);
        assert!(l.is_searching(0.5));
        assert_eq!((l.active(), keys(&s, &p)), (Some(&3), selected));
        l.key(&p, &mut s, Key::Prev, NONE);
        assert!(!l.is_searching(0.5), "a move ends the search");
    }
}

#[test]
fn opening_starts_at_the_selection_or_the_asked_end() {
    let c = col(5, &[0, 4]);
    let p = props(&c, SelectionConfig::SINGLE);
    let mut l = ListBox::default();
    for (selected, entry, expected) in [
        (None, Entry::SelectedOrFirst, 1),
        (None, Entry::SelectedOrLast, 3),
        (Some(2), Entry::SelectedOrFirst, 2),
        (Some(2), Entry::SelectedOrLast, 2),
        (Some(2), Entry::First, 1),
        (Some(2), Entry::Last, 3),
        (Some(4), Entry::SelectedOrFirst, 1),
    ] {
        l.open(&p, &Selection::from_keys(selected), entry);
        assert_eq!(l.active(), Some(&expected), "{selected:?} {entry:?}");
    }
}

#[test]
fn choosing_the_selected_option_again_is_reported_though_nothing_changed() {
    let c = col(3, &[]);
    let p = props(&c, SelectionConfig { disallow_empty: true, ..SelectionConfig::SINGLE });
    let (mut l, mut s) = (ListBox::default(), Selection::from_keys([1]));
    l.focus_in(&p, &s);
    let out = l.key(&p, &mut s, Key::Enter, NONE);
    assert_eq!((out.changed, out.pressed), (false, Some(1)));
    assert_eq!(l.key(&p, &mut s, Key::Next, NONE).pressed, None);
}

fn a_key() -> impl Strategy<Value = Key> {
    prop::sample::select(vec![Key::Next, Key::Prev, Key::Home, Key::End, Key::PageDown, Key::PageUp, Key::Space, Key::Enter, Key::SelectAll, Key::Escape])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    /// Whatever happens: the current option exists and is enabled (or no option is), no disabled
    /// option gets selected, single lists select at most one, `disallow_empty` never empties, and
    /// `changed` is the truth.
    #[test]
    fn the_current_option_is_always_usable_and_the_selection_always_legal(
        n in 0u8..12,
        off in prop::collection::vec(0u8..12, 0..6),
        (single, replace, disallow_empty, wrap, actions) in any::<(bool, bool, bool, bool, bool)>(),
        steps in prop::collection::vec((a_key(), any::<(bool, bool)>(), 0u8..12, 0u8..4, prop::collection::vec(0u8..12, 0..6)), 1..40),
    ) {
        let config = SelectionConfig {
            mode: if single { SelectionMode::Single } else { SelectionMode::Multiple },
            behavior: if replace { SelectionBehavior::Replace } else { SelectionBehavior::Toggle },
            disallow_empty,
        };
        let mut c = col(n, &off);
        let (mut l, mut s) = (ListBox::default(), Selection::new());
        for (key, (shift, toggle), target, what, off) in steps {
            if what == 3 {
                // The app disables other options. (What is already selected stays selected.)
                c = col(n, &off);
                s = Selection::new();
            }
            let p = Props { items: &c, selection: config, wrap: if wrap { Wrap::Wrap } else { Wrap::Stop }, page: 3, actions };
            l.sync(&p);
            if l.active().is_none() {
                l.focus_in(&p, &s);
            }
            let (before, was_all) = (keys(&s, &p), s.is_all());
            let m = Modifiers { shift, toggle };
            let out = match what {
                0 | 1 => l.key(&p, &mut s, key, m),
                _ => l.press(&p, &mut s, &target, PointerType::Mouse, m, false),
            };
            let after = keys(&s, &p);
            // ("All" and the same options one by one are different values.)
            prop_assert_eq!(out.changed, before != after || was_all != s.is_all());
            prop_assert!(after.iter().all(|k| !c.item(k).unwrap().disabled));
            prop_assert!(!single || after.len() <= 1);
            prop_assert!(!disallow_empty || before.is_empty() || !after.is_empty());
            match l.active() {
                Some(k) => prop_assert!(c.item(k).is_some_and(|i| !i.disabled)),
                None => prop_assert!(c.items().iter().all(|i| i.disabled)),
            }
        }
    }
}
