//! # bisque-test
//!
//! Test helpers for Bisque and for apps built on it (PLAN.md §6.2). Spike scope:
//!
//! - [`tree`]: a stable text dump of the AccessKit tree, for asserting and snapshotting what a
//!   screen reader can see.
//! - [`lint`]: accessibility rules checked over the whole tree (our "axe"): names, broken
//!   references, role nesting.
//!
//! Both work on any `egui_kittest` harness: pass `harness.root().accesskit_node()`.

#![forbid(unsafe_code)]

use std::fmt::Write as _;

use egui_kittest::kittest::AccessKitNode;
use egui::accesskit::{Action, Role, Toggled};

/// Roles that only group things; the dump skips them and shows their children in their place.
fn is_structural(role: Role) -> bool {
    matches!(role, Role::GenericContainer | Role::Unknown | Role::ScrollView | Role::Pane)
}

/// One line describing a node: role, name and the states a screen reader would mention.
pub fn describe(node: &AccessKitNode<'_>) -> String {
    let mut s = format!("{:?}", node.role());
    if let Some(label) = node.label().filter(|l| !l.is_empty()) {
        let _ = write!(s, " {label:?}");
    }
    let data = node.data();
    if let Some(value) = node.value().filter(|v| !v.is_empty()) {
        let _ = write!(s, " value={value:?}");
    }
    if node.is_focused() {
        s.push_str(" [focused]");
    }
    match data.is_expanded() {
        Some(true) => s.push_str(" [expanded]"),
        Some(false) => s.push_str(" [collapsed]"),
        None => {}
    }
    if data.is_selected() == Some(true) {
        s.push_str(" [selected]");
    }
    match node.toggled() {
        Some(Toggled::True) => s.push_str(" [checked]"),
        Some(Toggled::False) => s.push_str(" [unchecked]"),
        Some(Toggled::Mixed) => s.push_str(" [mixed]"),
        None => {}
    }
    if node.is_disabled() {
        s.push_str(" [disabled]");
    }
    if let (Some(p), Some(n)) = (node.position_in_set(), node.size_of_set()) {
        let _ = write!(s, " ({p} of {n})");
    }
    if let Some(active) = node.active_descendant() {
        let _ = write!(s, " active={:?}", active.label().unwrap_or_default());
    }
    if data.live().is_some() {
        s.push_str(" [live]");
    }
    s
}

/// The tree as indented lines, structural containers left out.
pub fn tree(root: &AccessKitNode<'_>) -> String {
    fn walk(node: &AccessKitNode<'_>, depth: usize, out: &mut String) {
        let skip = is_structural(node.role()) || node.role() == Role::Window;
        let depth_here = if skip { depth } else {
            let _ = writeln!(out, "{}{}", "  ".repeat(depth), describe(node));
            depth + 1
        };
        for child in node.children() {
            walk(&child, depth_here, out);
        }
    }
    let mut out = String::new();
    walk(root, 0, &mut out);
    out
}

/// Accessibility rules every frame of every test should pass. Returns the violations.
///
/// - Every focusable or clickable node has a name.
/// - `controls` and `active_descendant` point at nodes that exist.
/// - The active descendant is not disabled.
/// - Combobox roles say whether they are expanded.
/// - Options live inside a listbox; position-in-set never exceeds the set size.
/// - Dialogs and alert dialogs have a name; an alert dialog has a description, its message
///   (APG). Only dialogs are modal.
/// - Live regions are never hidden (their announcements would be silent).
pub fn lint(root: &AccessKitNode<'_>) -> Vec<String> {
    let mut problems = Vec::new();
    let mut stack = vec![*root];
    while let Some(node) = stack.pop() {
        stack.extend(node.children());
        let data = node.data();
        let role = node.role();
        let what = describe(&node);
        let named = node.label().is_some_and(|l| !l.trim().is_empty());
        let interactive = data.supports_action(Action::Focus) || data.supports_action(Action::Click);
        // ARIA 1.2 doesn't require a name for these (egui's ScrollArea scrollbars are unnamed).
        let name_optional = matches!(role, Role::Label | Role::ScrollBar);
        if interactive && !named && !name_optional {
            problems.push(format!("no accessible name: {what}"));
        }
        if node.controls().count() != data.controls().len() {
            problems.push(format!("`controls` points at a missing node: {what}"));
        }
        if let Some(id) = data.active_descendant() {
            match node.active_descendant() {
                None => problems.push(format!("`active_descendant` {id:?} does not exist: {what}")),
                Some(active) if active.is_disabled() => problems.push(format!("active descendant is disabled: {what}")),
                Some(_) => {}
            }
        }
        if matches!(role, Role::ComboBox | Role::EditableComboBox) && data.is_expanded().is_none() {
            problems.push(format!("combobox without expanded state: {what}"));
        }
        if role == Role::ListBoxOption {
            let mut parent = node.parent();
            while let Some(p) = parent.filter(|p| is_structural(p.role())) {
                parent = p.parent();
            }
            if parent.is_none_or(|p| p.role() != Role::ListBox) {
                problems.push(format!("option outside a listbox: {what}"));
            }
        }
        if matches!(role, Role::Dialog | Role::AlertDialog) && !named && !data.is_hidden() {
            problems.push(format!("dialog without a name: {what}"));
        }
        if role == Role::AlertDialog && !data.is_hidden() && data.description().is_none_or(|d| d.trim().is_empty()) && data.described_by().is_empty() {
            problems.push(format!("alert dialog without a description (its message): {what}"));
        }
        if data.is_modal() && !matches!(role, Role::Dialog | Role::AlertDialog) {
            problems.push(format!("modal on a role that isn't a dialog: {what}"));
        }
        if data.live().is_some_and(|l| l != egui::accesskit::Live::Off) && data.is_hidden() {
            problems.push(format!("hidden live region: {what}"));
        }
        if let (Some(p), Some(n)) = (node.position_in_set(), node.size_of_set()) {
            if p == 0 || p > n {
                problems.push(format!("position {p} of {n}: {what}"));
            }
        }
    }
    problems
}

/// Panic with every violation if [`lint`] finds any.
#[track_caller]
pub fn assert_accessible(root: &AccessKitNode<'_>) {
    let problems = lint(root);
    assert!(problems.is_empty(), "accessibility problems:\n  {}\n\ntree:\n{}", problems.join("\n  "), tree(root));
}
