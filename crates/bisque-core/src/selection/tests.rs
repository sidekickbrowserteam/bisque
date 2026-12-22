//! Selection tests.
//! - "SM": react-stately `test/selection/SelectionManager.test.js` (all three cases).
//! - "RAC ListBox": react-aria-components `test/ListBox.test.js` selection cases, replayed as the
//!   calls the component makes (press = `useSelectableItem.onSelect`, arrows = `navigateToKey`).
//! - Property tests for the invariants components rely on.

use super::*;
use crate::collection::Item;

fn col(keys: &[&'static str]) -> Collection<&'static str> {
    Collection::new(keys.iter().map(|&k| Item::new(k, k)).collect())
}

fn sorted(s: &Selection<&'static str>, c: &Collection<&'static str>, cfg: &SelectionConfig) -> Vec<&'static str> {
    s.keys_in_order(c, cfg).copied().collect()
}

const REPLACE: SelectionConfig = SelectionConfig { mode: SelectionMode::Multiple, behavior: SelectionBehavior::Replace, disallow_empty: false };
const MOUSE: PointerType = PointerType::Mouse;
const NONE: Modifiers = Modifiers { shift: false, toggle: false };
const SHIFT: Modifiers = Modifiers { shift: true, toggle: false };
const CTRL: Modifiers = Modifiers { shift: false, toggle: true };

// --- SM ----------------------------------------------------------------------------------------

#[test]
fn sm_returns_collection_boundaries_when_all_items_are_selected() {
    let c = col(&["first", "middle", "last"]);
    let s = Selection::all();
    let cfg = SelectionConfig::MULTIPLE;
    assert_eq!(s.first_selected(&c, &cfg), Some(&"first"));
    assert_eq!(s.last_selected(&c, &cfg), Some(&"last"));
}

#[test]
fn sm_skips_disabled_items_when_all_items_are_selected() {
    let c = Collection::new(vec![Item::new("first", "").disabled(true), Item::new("middle", ""), Item::new("last", "").disabled(true)]);
    let s = Selection::all();
    let cfg = SelectionConfig::MULTIPLE;
    assert_eq!(s.first_selected(&c, &cfg), Some(&"middle"));
    assert_eq!(s.last_selected(&c, &cfg), Some(&"middle"));
}

#[test]
fn sm_preserves_collection_order_for_explicit_selections() {
    let c = col(&["first", "middle", "last"]);
    let s = Selection::from_keys(["last", "first"]);
    let cfg = SelectionConfig::MULTIPLE;
    assert_eq!(s.first_selected(&c, &cfg), Some(&"first"));
    assert_eq!(s.last_selected(&c, &cfg), Some(&"last"));
}

// --- RAC ListBox: replace behavior ---------------------------------------------------------------

#[test]
fn rac_shift_arrow_back_deselects_the_far_end() {
    // 'should deselect item 0 when navigating back in replace selection mode'
    let c = col(&["0", "1", "2"]);
    let mut s = Selection::new();
    s.press(&c, &REPLACE, &"1", MOUSE, NONE);
    s.focus_moved(&c, &REPLACE, &"0", true, false); // Shift+Up
    assert_eq!(sorted(&s, &c, &REPLACE), ["0", "1"]);
    s.focus_moved(&c, &REPLACE, &"1", true, false); // Shift+Down
    assert_eq!(sorted(&s, &c, &REPLACE), ["1"]);
}

#[test]
fn rac_shift_arrow_extends_step_by_step() {
    // 'should correctly handle starting selection at item 0 and extending to item 2'
    let c = col(&["0", "1", "2"]);
    let mut s = Selection::new();
    s.press(&c, &REPLACE, &"0", MOUSE, NONE);
    s.focus_moved(&c, &REPLACE, &"1", true, false);
    assert_eq!(sorted(&s, &c, &REPLACE), ["0", "1"]);
    s.focus_moved(&c, &REPLACE, &"2", true, false);
    assert_eq!(sorted(&s, &c, &REPLACE), ["0", "1", "2"]);
}

#[test]
fn rac_clicking_another_item_replaces() {
    // 'should deselect item 0 when clicking another item in replace selection mode'
    // + 'should correctly handle mouse selection starting at item 0 and extending to item 2'
    let c = col(&["0", "1", "2"]);
    let mut s = Selection::new();
    s.press(&c, &REPLACE, &"1", MOUSE, NONE);
    s.press(&c, &REPLACE, &"0", MOUSE, NONE);
    assert_eq!(sorted(&s, &c, &REPLACE), ["0"]);
    s.press(&c, &REPLACE, &"2", MOUSE, NONE);
    assert_eq!(sorted(&s, &c, &REPLACE), ["2"]);
}

#[test]
fn rac_arrows_move_the_selection_alt_keeps_it_shift_extends() {
    // 'replaces selection as focus moves with arrow keys' / '... when Alt is held' /
    // 'extends selection when Shift is held' / 'replaces selection with Home and End'
    let c = col(&["cat", "dog", "kangaroo"]);
    let mut s = Selection::new();
    assert!(s.focus_moved(&c, &REPLACE, &"cat", false, false), "tabbing in selects the first");
    assert!(s.focus_moved(&c, &REPLACE, &"dog", false, false));
    assert_eq!(sorted(&s, &c, &REPLACE), ["dog"]);
    assert_eq!(s.anchor(), Some(&"dog"));
    assert!(!s.focus_moved(&c, &REPLACE, &"kangaroo", false, true), "non-contiguous modifier: focus only");
    assert_eq!(sorted(&s, &c, &REPLACE), ["dog"]);

    let mut s = Selection::new();
    s.focus_moved(&c, &REPLACE, &"cat", false, false);
    s.focus_moved(&c, &REPLACE, &"dog", true, false);
    assert_eq!(sorted(&s, &c, &REPLACE), ["cat", "dog"]);
    assert_eq!(s.anchor(), Some(&"cat"));

    s.focus_moved(&c, &REPLACE, &"kangaroo", false, false); // End
    assert_eq!(sorted(&s, &c, &REPLACE), ["kangaroo"]);
    s.focus_moved(&c, &REPLACE, &"cat", false, false); // Home
    assert_eq!(sorted(&s, &c, &REPLACE), ["cat"]);
}

#[test]
fn rac_ctrl_click_toggles_and_shift_click_selects_a_range_in_replace_mode() {
    let c = col(&["a", "b", "c", "d"]);
    let mut s = Selection::new();
    s.press(&c, &REPLACE, &"a", MOUSE, NONE);
    s.press(&c, &REPLACE, &"c", MOUSE, CTRL);
    assert_eq!(sorted(&s, &c, &REPLACE), ["a", "c"]);
    s.press(&c, &REPLACE, &"c", MOUSE, CTRL);
    assert_eq!(sorted(&s, &c, &REPLACE), ["a"]);
    // Deselecting with Ctrl leaves the anchor on "c" (React Aria keeps anchor/current when
    // removing), so the range runs c..d and "b" stays out.
    s.press(&c, &REPLACE, &"d", MOUSE, SHIFT);
    assert_eq!(sorted(&s, &c, &REPLACE), ["a", "c", "d"]);
    s.press(&c, &REPLACE, &"b", MOUSE, SHIFT);
    assert_eq!(sorted(&s, &c, &REPLACE), ["a", "b", "c"], "the c..d range is swapped for b..c");
}

#[test]
fn rac_touch_and_assistive_technology_toggle_in_replace_mode() {
    // useSelectableItem: "if touch or virtual (VO) then we just want to toggle"
    let c = col(&["a", "b"]);
    let mut s = Selection::new();
    s.press(&c, &REPLACE, &"a", PointerType::Touch, NONE);
    s.press(&c, &REPLACE, &"b", PointerType::Virtual, NONE);
    assert_eq!(sorted(&s, &c, &REPLACE), ["a", "b"]);
}

#[test]
fn rac_ctrl_space_toggles_from_the_keyboard() {
    // useSelectableItem: keyboard + non-contiguous modifier → toggle, even in single mode.
    let c = col(&["a", "b"]);
    let mut s = Selection::from_keys(["a"]);
    s.press(&c, &REPLACE, &"b", PointerType::Keyboard, CTRL);
    assert_eq!(sorted(&s, &c, &REPLACE), ["a", "b"]);
}

// --- toggle behavior and single mode ------------------------------------------------------------

#[test]
fn toggle_behavior_flips_items() {
    let c = col(&["a", "b", "c"]);
    let cfg = SelectionConfig::MULTIPLE;
    let mut s = Selection::new();
    s.press(&c, &cfg, &"a", MOUSE, NONE);
    s.press(&c, &cfg, &"c", MOUSE, NONE);
    assert_eq!(sorted(&s, &c, &cfg), ["a", "c"]);
    s.press(&c, &cfg, &"a", MOUSE, NONE);
    assert_eq!(sorted(&s, &c, &cfg), ["c"]);
    assert!(!s.focus_moved(&c, &cfg, &"b", false, false), "toggle lists don't select on focus");
}

#[test]
fn single_mode_replaces_and_deselects() {
    let c = col(&["a", "b"]);
    let cfg = SelectionConfig::SINGLE;
    let mut s = Selection::new();
    s.press(&c, &cfg, &"a", MOUSE, NONE);
    s.press(&c, &cfg, &"b", MOUSE, SHIFT);
    assert_eq!(sorted(&s, &c, &cfg), ["b"], "Shift does nothing special in single mode");
    s.press(&c, &cfg, &"b", MOUSE, NONE);
    assert!(s.is_empty(), "pressing the selected item deselects it");
}

#[test]
fn disallow_empty_keeps_the_last_item() {
    let c = col(&["a", "b"]);
    let cfg = SelectionConfig { disallow_empty: true, ..SelectionConfig::SINGLE };
    let mut s = Selection::from_keys(["a"]);
    assert!(!s.press(&c, &cfg, &"a", MOUSE, NONE));
    assert_eq!(sorted(&s, &c, &cfg), ["a"]);
    assert!(!s.escape_key(&cfg), "Escape not consumed: let a dialog close");
    let multi = SelectionConfig { disallow_empty: true, ..SelectionConfig::MULTIPLE };
    assert!(!s.toggle(&c, &multi, &"a"));
}

#[test]
fn mode_none_selects_nothing() {
    let c = col(&["a"]);
    let cfg = SelectionConfig { mode: SelectionMode::None, ..SelectionConfig::default() };
    let mut s = Selection::new();
    assert!(!s.press(&c, &cfg, &"a", MOUSE, NONE));
    assert!(!s.select_all_key(&c, &cfg));
    assert!(!s.is_selected(&c, &cfg, &"a"));
}

// --- disabled items, all, escape -------------------------------------------------------------------

#[test]
fn disabled_items_are_never_added() {
    let c = Collection::new(vec![Item::new("a", ""), Item::new("b", "").disabled(true), Item::new("c", "")]);
    let cfg = SelectionConfig::MULTIPLE;
    let mut s = Selection::new();
    s.press(&c, &cfg, &"a", MOUSE, NONE);
    s.press(&c, &cfg, &"c", MOUSE, SHIFT);
    assert_eq!(sorted(&s, &c, &cfg), ["a", "c"], "ranges skip disabled");
    assert!(!s.press(&c, &cfg, &"b", MOUSE, NONE));
    let mut all = Selection::all();
    assert!(!all.is_selected(&c, &cfg, &"b"));
    all.extend(&c, &cfg, &"b");
    assert!(all.is_empty(), "extending from all to a disabled item selects nothing (React Aria would add it)");
}

#[test]
fn select_all_and_toggle_select_all() {
    // RAC ListBox: 'selects all with Mod+A (Meta) in multiple selection mode' → 'all'
    let c = col(&["a", "b"]);
    let cfg = SelectionConfig::MULTIPLE;
    let mut s = Selection::new();
    assert!(s.select_all_key(&c, &cfg));
    assert!(s.is_all() && s.is_select_all(&c, &cfg));
    assert!(s.toggle_select_all(&c, &cfg));
    assert!(s.is_empty());
    s.set_keys(&cfg, ["a", "b"]);
    assert!(s.is_select_all(&c, &cfg), "every item listed counts as all");
    assert!(!s.select_all(&c, &cfg), "already all: no change");
}

#[test]
fn toggling_one_item_out_of_all() {
    let c = col(&["a", "b", "c"]);
    let cfg = SelectionConfig::MULTIPLE;
    let mut s = Selection::all();
    s.toggle(&c, &cfg, &"b");
    assert!(!s.is_all());
    assert_eq!(sorted(&s, &c, &cfg), ["a", "c"]);
    let mut s = Selection::all();
    s.extend(&c, &cfg, &"b");
    assert_eq!(sorted(&s, &c, &cfg), ["b"], "extending from all starts a new range");
}

#[test]
fn escape_clears_and_is_consumed_only_when_it_did() {
    // RAC ListBox: 'should clear selection on first Escape, then allow the modal to close on the second'
    let mut s = Selection::from_keys(["a"]);
    let cfg = SelectionConfig::MULTIPLE;
    assert!(s.escape_key(&cfg));
    assert!(s.is_empty());
    assert!(!s.escape_key(&cfg), "second Escape goes to the dialog");
}

#[test]
fn single_mode_set_keys_keeps_one() {
    let mut s = Selection::new();
    s.set_keys(&SelectionConfig::SINGLE, ["a", "b"]);
    assert_eq!(s, Selection::from_keys(["a"]));
}

// --- properties --------------------------------------------------------------------------------------

mod props {
    use super::*;
    use proptest::prelude::*;

    #[derive(Clone, Debug)]
    enum Op {
        Press(usize, u8, bool, bool),
        Focus(usize, bool, bool),
        Toggle(usize),
        Extend(usize),
        All,
        Escape,
    }

    fn op() -> impl Strategy<Value = Op> {
        prop_oneof![
            (0..8usize, 0..5u8, any::<bool>(), any::<bool>()).prop_map(|(i, p, s, t)| Op::Press(i, p, s, t)),
            (0..8usize, any::<bool>(), any::<bool>()).prop_map(|(i, e, k)| Op::Focus(i, e, k)),
            (0..8usize).prop_map(Op::Toggle),
            (0..8usize).prop_map(Op::Extend),
            Just(Op::All),
            Just(Op::Escape),
        ]
    }

    fn config() -> impl Strategy<Value = SelectionConfig> {
        (0..3u8, any::<bool>(), any::<bool>()).prop_map(|(m, r, d)| SelectionConfig {
            mode: [SelectionMode::None, SelectionMode::Single, SelectionMode::Multiple][m as usize],
            behavior: if r { SelectionBehavior::Replace } else { SelectionBehavior::Toggle },
            disallow_empty: d,
        })
    }

    proptest! {
        /// After any sequence of user actions: no disabled or unknown item is selected, single mode
        /// holds at most one, mode None holds nothing, and a non-empty selection never becomes
        /// empty when that is disallowed.
        #[test]
        fn invariants_hold(cfg in config(), disabled in prop::collection::vec(any::<bool>(), 8), ops in prop::collection::vec(op(), 0..40)) {
            let c = Collection::new((0..8usize).map(|i| Item::new(i, i.to_string()).disabled(disabled[i])).collect());
            let mut s: Selection<usize> = Selection::new();
            let pointers = [PointerType::Mouse, PointerType::Pen, PointerType::Touch, PointerType::Keyboard, PointerType::Virtual];
            for op in ops {
                let was_empty = s.is_empty();
                match op {
                    Op::Press(i, p, shift, toggle) => { s.press(&c, &cfg, &i, pointers[p as usize], Modifiers { shift, toggle }); }
                    Op::Focus(i, extend, keep) => { s.focus_moved(&c, &cfg, &i, extend, keep); }
                    Op::Toggle(i) => { s.toggle(&c, &cfg, &i); }
                    Op::Extend(i) => { s.extend(&c, &cfg, &i); }
                    Op::All => { s.select_all_key(&c, &cfg); }
                    Op::Escape => { s.escape_key(&cfg); }
                }
                let selected: Vec<usize> = s.keys_in_order(&c, &cfg).copied().collect();
                prop_assert!(s.all || s.keys.iter().all(|&k| k < 8 && !disabled[k]), "{:?}", s.keys);
                match cfg.mode {
                    SelectionMode::None => prop_assert!(selected.is_empty()),
                    SelectionMode::Single => prop_assert!(selected.len() <= 1 && !s.all),
                    SelectionMode::Multiple => {}
                }
                if cfg.disallow_empty && !was_empty {
                    prop_assert!(!s.is_empty(), "emptied despite disallow_empty after {op:?}");
                }
            }
        }
    }
}

#[test]
fn a_plain_move_onto_a_selected_item_selects_only_it() {
    // RA `navigateToKey`: replaceSelection whether or not the item is selected.
    let c = col(&["a", "b", "c"]);
    let mut s = Selection::from_keys(["a", "b", "c"]);
    assert!(s.focus_moved(&c, &REPLACE, &"b", false, false));
    assert_eq!(sorted(&s, &c, &REPLACE), ["b"]);
    assert!(!s.focus_moved(&c, &REPLACE, &"b", false, false), "no change to report");
}

#[test]
fn a_range_whose_anchor_is_gone_starts_anew() {
    let mut s = Selection::new();
    s.press(&col(&["a", "b", "c", "d"]), &REPLACE, &"b", MOUSE, NONE);
    let c = col(&["a", "c", "d"]);
    s.press(&c, &REPLACE, &"c", MOUSE, SHIFT);
    s.press(&c, &REPLACE, &"d", MOUSE, SHIFT);
    assert_eq!(sorted(&s, &c, &REPLACE), ["c", "d"]);
}

#[test]
fn select_all_with_nothing_to_select_selects_nothing_later_either() {
    let mut s = Selection::new();
    assert!(!s.select_all(&col(&[]), &REPLACE));
    assert_eq!(sorted(&s, &col(&["later"]), &REPLACE), Vec::<&str>::new());
}
