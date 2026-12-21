//! Focus scope tests, ported from react-aria `test/focus/FocusScope.test.js` (named after the
//! original `it(...)`). The DOM pieces (tree walkers, shadow DOM, iframes, contenteditable,
//! radio-group tab stops) become the caller's job of listing tabbable elements in order.

use super::*;

type S = FocusScope<&'static str>;

const CONTAIN: FocusScopeConfig = FocusScopeConfig { contain: true, restore: false, auto_focus: false };
const RESTORE: FocusScopeConfig = FocusScopeConfig { contain: false, restore: true, auto_focus: false };
const RESTORE_AUTO: FocusScopeConfig = FocusScopeConfig { contain: false, restore: true, auto_focus: true };
const INPUTS: &[&str] = &["input1", "input2", "input3"];

// --- focus containment ---------------------------------------------------------------------

#[test]
fn should_contain_focus_within_the_scope() {
    let (s, _) = S::open(CONTAIN, Some("input1"), INPUTS);
    let page = &["before", "input1", "input2", "input3", "after"];
    assert_eq!(s.tab(&"input1", false, false, INPUTS, page), Some("input2"));
    assert_eq!(s.tab(&"input3", false, false, INPUTS, page), Some("input1"), "wraps");
    assert_eq!(s.tab(&"input1", true, false, INPUTS, page), Some("input3"), "Shift+Tab wraps");
}

#[test]
fn should_do_nothing_if_a_modifier_key_is_pressed() {
    let (s, _) = S::open(CONTAIN, Some("input1"), INPUTS);
    assert_eq!(s.tab(&"input3", false, true, INPUTS, INPUTS), None);
}

#[test]
fn should_work_with_multiple_focus_scopes() {
    let group2 = &["input4", "input5"];
    let (a, _) = S::open(CONTAIN, Some("input1"), INPUTS);
    let (b, _) = S::open(CONTAIN, Some("input4"), group2);
    assert_eq!(a.tab(&"input3", false, false, INPUTS, &[]), Some("input1"));
    assert_eq!(b.tab(&"input5", false, false, group2, &[]), Some("input4"));
    assert_eq!(a.tab(&"input4", false, false, INPUTS, &[]), None, "not in scope a");
}

#[test]
fn should_restore_focus_to_the_last_focused_element_in_the_scope_on_focus_out() {
    let (mut s, _) = S::open(CONTAIN, Some("input1"), INPUTS);
    s.focus_moved(Some(&"input2"), true);
    assert_eq!(s.focus_moved(Some(&"outside"), false), Some("input2"));
    assert_eq!(s.focus_moved(None, false), Some("input2"), "also when focus is dropped");
}

#[test]
fn a_scope_without_contain_lets_focus_leave() {
    let (mut s, _) = S::open(RESTORE, Some("trigger"), INPUTS);
    assert_eq!(s.focus_moved(Some(&"outside"), false), None);
}

// --- focus restoration -------------------------------------------------------------------------

#[test]
fn should_restore_focus_to_the_previously_focused_node_on_unmount() {
    let (s, _) = S::open(RESTORE, Some("outside"), INPUTS);
    assert_eq!(s.restore_to(), Some(&"outside"));
    assert_eq!(s.close(Some(&"input2"), true, |_| true), Some("outside"));
}

#[test]
fn should_restore_focus_to_the_previously_focused_node_after_a_child_with_auto_focus_unmounts() {
    let (s, auto) = S::open(RESTORE_AUTO, Some("outside"), INPUTS);
    assert_eq!(auto, Some("input1"));
    assert_eq!(s.close(Some(&"input1"), true, |_| true), Some("outside"));
}

#[test]
fn should_move_focus_after_the_previously_focused_node_when_tabbing_away() {
    // '... when tabbing away from a scope with autoFocus': the scope is rendered after "after".
    let page = &["before", "outside", "after", "input1", "input2", "input3"];
    let (s, _) = S::open(RESTORE_AUTO, Some("outside"), INPUTS);
    assert_eq!(s.tab(&"input3", false, false, INPUTS, page), Some("after"));
}

#[test]
fn should_move_focus_before_the_previously_focused_node_with_shift_tab() {
    let page = &["before", "outside", "after", "input1", "input2", "input3"];
    let (s, _) = S::open(RESTORE_AUTO, Some("outside"), INPUTS);
    assert_eq!(s.tab(&"input1", true, false, INPUTS, page), Some("before"));
}

#[test]
fn tabbing_inside_a_restoring_scope_is_left_to_the_usual_order() {
    let page = &["before", "outside", "after", "input1", "input2", "input3"];
    let (s, _) = S::open(RESTORE, Some("outside"), INPUTS);
    assert_eq!(s.tab(&"input1", false, false, INPUTS, page), None);
}

#[test]
fn should_skip_over_elements_within_the_scope_when_moving_focus_to_the_next_element() {
    let page = &["before", "trigger", "input1", "input2", "input3", "after"];
    let (s, _) = S::open(RESTORE_AUTO, Some("trigger"), INPUTS);
    assert_eq!(s.tab(&"input3", false, false, INPUTS, page), Some("after"));
}

#[test]
fn should_not_handle_tabbing_if_the_focus_scope_does_not_restore_focus() {
    let page = &["before", "trigger", "after-trigger", "input1", "input2", "input3", "after"];
    let cfg = FocusScopeConfig { auto_focus: true, ..FocusScopeConfig::default() };
    let (s, _) = S::open(cfg, Some("trigger"), INPUTS);
    assert_eq!(s.tab(&"input3", false, false, INPUTS, page), None, "plain Tab order: 'after'");
}

#[test]
fn should_not_restore_focus_when_active_element_is_outside_the_scope() {
    let (s, _) = S::open(RESTORE, Some("outside"), INPUTS);
    assert_eq!(s.close(Some(&"somewhere-else"), false, |_| true), None);
}

#[test]
fn restores_when_focus_was_dropped_inside_the_scope() {
    // Focus on the body (nothing) counts as "not moved elsewhere".
    let (s, _) = S::open(RESTORE, Some("outside"), INPUTS);
    assert_eq!(s.close(None, false, |_| true), Some("outside"));
}

#[test]
fn loses_focus_to_the_body_when_the_element_focused_at_mount_was_removed() {
    let (s, _) = S::open(RESTORE, Some("outside"), INPUTS);
    assert_eq!(s.close(Some(&"input1"), true, |w| *w != "outside"), None);
}

#[test]
fn does_not_throw_when_there_is_no_focusable_element_to_restore_focus_to() {
    let (s, auto) = S::open(FocusScopeConfig::MODAL, None, &[]);
    assert_eq!(auto, None);
    assert_eq!(s.tab(&"x", false, false, &[], &[]), None);
    assert_eq!(s.close(None, false, |_| true), None);
}

#[test]
fn a_moved_restore_target_can_be_replaced() {
    let (mut s, _) = S::open(RESTORE, Some("old"), INPUTS);
    s.set_restore_to(Some("new"));
    assert_eq!(s.close(None, false, |_| true), Some("new"));
}

// --- auto focus ----------------------------------------------------------------------------------

#[test]
fn should_auto_focus_the_first_tabbable_element_in_the_scope_on_mount() {
    let (_, auto) = S::open(FocusScopeConfig { auto_focus: true, ..Default::default() }, Some("outside"), INPUTS);
    assert_eq!(auto, Some("input1"));
}

#[test]
fn should_do_nothing_if_something_is_already_focused_in_the_scope() {
    let (s, auto) = S::open(FocusScopeConfig::MODAL, Some("input2"), INPUTS);
    assert_eq!(auto, None);
    assert_eq!(s.restore_to(), None, "nothing outside to go back to");
}

// --- nested scopes -------------------------------------------------------------------------------

/// What the egui layer does: ask scopes from the innermost out.
fn tab_nested(scopes: &[(&S, &[&'static str])], focused: &'static str, backwards: bool, page: &[&'static str]) -> Option<&'static str> {
    scopes.iter().rev().filter(|(_, list)| list.contains(&focused)).find_map(|(s, list)| s.tab(&focused, backwards, false, list, page))
}

#[test]
fn should_lock_tab_navigation_inside_direct_child_focus_scope() {
    let parent_list: &[&str] = &["p1", "c1", "c2", "p2"];
    let child_list: &[&str] = &["c1", "c2"];
    let (parent, _) = S::open(CONTAIN, Some("p1"), parent_list);
    let (child, _) = S::open(CONTAIN, Some("c1"), child_list);
    assert_eq!(tab_nested(&[(&parent, parent_list), (&child, child_list)], "c2", false, parent_list), Some("c1"));
}

#[test]
fn should_not_lock_tab_navigation_inside_a_nested_focus_scope_without_contain() {
    let parent_list: &[&str] = &["p1", "c1", "c2", "p2"];
    let child_list: &[&str] = &["c1", "c2"];
    let (parent, _) = S::open(CONTAIN, Some("p1"), parent_list);
    let (child, _) = S::open(FocusScopeConfig::default(), Some("c1"), child_list);
    assert_eq!(tab_nested(&[(&parent, parent_list), (&child, child_list)], "c2", false, parent_list), Some("p2"));
    assert_eq!(tab_nested(&[(&parent, parent_list), (&child, child_list)], "p2", false, parent_list), Some("p1"), "parent wraps");
}

#[test]
fn should_restore_to_the_correct_scope_on_unmount() {
    let (_parent, _) = S::open(FocusScopeConfig::MODAL, Some("trigger"), &["p1", "p2"]);
    let (child, _) = S::open(FocusScopeConfig::MODAL, Some("p2"), &["c1"]);
    assert_eq!(child.close(Some(&"c1"), true, |_| true), Some("p2"), "back into the parent, not the page");
}

// --- focus manager ---------------------------------------------------------------------------------

#[test]
fn focus_manager_moves_forward_backward_and_wraps() {
    let order = ["a", "b", "c"];
    assert_eq!(focus_next(&order, Some(&"a"), false, false, |_| true), Some(&"b"));
    assert_eq!(focus_next(&order, Some(&"c"), false, false, |_| true), None);
    assert_eq!(focus_next(&order, Some(&"c"), false, true, |_| true), Some(&"a"));
    assert_eq!(focus_next(&order, Some(&"a"), true, false, |_| true), None);
    assert_eq!(focus_next(&order, Some(&"a"), true, true, |_| true), Some(&"c"));
    assert_eq!(focus_next(&order, None, false, false, |_| true), Some(&"a"));
    assert_eq!(focus_next(&order, None, true, false, |_| true), Some(&"c"));
}

#[test]
fn focus_manager_skips_what_accept_rejects() {
    // 'should move focus forward and allow users to skip certain elements'
    let order = ["a", "b", "c", "d"];
    assert_eq!(focus_next(&order, Some(&"a"), false, false, |w| *w != "b"), Some(&"c"));
    assert_eq!(focus_next(&order, Some(&"d"), true, false, |w| *w != "c"), Some(&"b"));
    assert_eq!(focus_next(&order, Some(&"d"), false, true, |w| *w == "d"), None, "only itself: nowhere to go");
}
