//! # bisque-test
//!
//! The test kit for Bisque and for apps built on it (PLAN.md §6.2):
//!
//! - [`User`]: the user-event driver. Click, type, Tab, tap, wheel, screen-reader actions, by
//!   accessible name; every call settles the frames, lints the tree and listens.
//! - [`sr`]: a virtual screen reader. What NVDA would say, phrase by phrase, so tests assert
//!   speech: [`sr::phrase`], [`sr::read_all`], [`sr::VirtualSr`].
//! - [`lint()`]: accessibility rules over the whole tree (our "axe"), each with an id, and
//!   configurable through [`Lint`], including WCAG 2.5.8 target size.
//! - [`tree`]: a stable text dump of the AccessKit tree, and [`assert_snapshot!`] to keep it
//!   (or a speech log) in a reviewed file.
//!
//! Everything works on any `egui_kittest` harness: pass `harness.root().accesskit_node()`.

#![forbid(unsafe_code)]

use std::fmt::Write as _;

use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::AccessKitNode;

pub mod driver;
pub mod lint;
pub mod snapshot;
pub mod sr;

pub use driver::User;
pub use lint::{assert_accessible, lint, Lint, Problem, Rule};
pub use sr::VirtualSr;

/// Roles that only group things; the dump skips them and shows their children in their place.
pub(crate) fn is_structural(role: Role) -> bool {
    matches!(role, Role::GenericContainer | Role::Unknown | Role::ScrollView | Role::Pane)
}

/// Where an item is in its set, as "N of M" from 1, or `None` if a screen reader isn't told both.
/// Read as AccessKit's adapters read it: the item's position counts from 0, and the size is that of
/// the nearest ancestor that has one, never the item's own.
pub fn set_position(node: &AccessKitNode<'_>) -> Option<(usize, usize)> {
    let position = node.position_in_set()? + 1;
    let mut parent = node.parent();
    while let Some(p) = parent {
        if let Some(size) = p.size_of_set() {
            return Some((position, size));
        }
        parent = p.parent();
    }
    None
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
    if let Some((p, n)) = set_position(node) {
        let _ = write!(s, " ({p} of {n})");
    }
    if let Some(active) = node.active_descendant() {
        let _ = write!(s, " active={:?}", active.label().unwrap_or_default());
    }
    if data.live().is_some() {
        s.push_str(" [live]");
    }
    if data.is_modal() {
        s.push_str(" [modal]");
    }
    if data.is_hidden() {
        s.push_str(" [hidden]");
    }
    if let Some(d) = node.description().filter(|d| !d.is_empty()) {
        let _ = write!(s, " description={d:?}");
    }
    s
}

/// The tree as indented lines, structural containers left out.
pub fn tree(root: &AccessKitNode<'_>) -> String {
    fn walk(node: &AccessKitNode<'_>, depth: usize, out: &mut String) {
        // What is hidden from assistive technologies is hidden with everything in it.
        if node.data().is_hidden() {
            return;
        }
        let skip = is_structural(node.role()) || node.role() == Role::Window;
        let depth_here = if skip {
            depth
        } else {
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
