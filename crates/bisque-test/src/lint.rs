//! Accessibility rules checked over the whole tree: our "axe".
//!
//! Every rule has an id ([`Rule`]) so a test or an app can allow one where it knowingly
//! deviates. [`lint`] runs the default rules; [`Lint`] configures them, including the opt-in
//! WCAG 2.5.8 target-size rule.

use std::fmt;

use egui::accesskit::{Action, Live, Role};
use egui_kittest::kittest::AccessKitNode;

use crate::{describe, is_structural};

/// One accessibility rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Rule {
    /// Every focusable or clickable node has a name (WCAG 4.1.2).
    Name,
    /// `controls` points at nodes that exist (ARIA 1.2).
    Controls,
    /// `active_descendant` points at an existing, enabled node (ARIA 1.2).
    ActiveDescendant,
    /// Comboboxes say whether they are expanded (ARIA 1.2: required state).
    ComboboxExpanded,
    /// Options live inside a listbox (ARIA 1.2: required context role).
    OptionParent,
    /// Dialogs and alert dialogs have a name (ARIA 1.2, APG).
    DialogName,
    /// An alert dialog has its message as description (APG alertdialog).
    AlertDialogDescription,
    /// `modal` only on dialogs (ARIA 1.2).
    ModalRole,
    /// Live regions are not hidden: their announcements would be silent (WCAG 4.1.3).
    LiveHidden,
    /// An item with a position is within its container's `size_of_set` (ARIA 1.2, AccessKit).
    PositionInSet,
    /// An enabled node that says it is expanded or collapsed offers the action that changes it:
    /// Windows gives such a node no Invoke, so without Expand a screen reader can't open it.
    ExpandAction,
    /// Targets are at least the minimum size, or spaced so a circle of that diameter around
    /// each touches no other target (WCAG 2.5.8). Off unless [`Lint::target_size`] is set.
    TargetSize,
}

impl Rule {
    /// The rule's short id, printed with each problem.
    pub fn id(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Controls => "controls",
            Self::ActiveDescendant => "active-descendant",
            Self::ComboboxExpanded => "combobox-expanded",
            Self::OptionParent => "option-parent",
            Self::DialogName => "dialog-name",
            Self::AlertDialogDescription => "alertdialog-description",
            Self::ModalRole => "modal-role",
            Self::LiveHidden => "live-hidden",
            Self::PositionInSet => "posinset",
            Self::ExpandAction => "expand-action",
            Self::TargetSize => "target-size",
        }
    }
}

/// A rule broken by one node.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub rule: Rule,
    pub message: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.rule.id(), self.message)
    }
}

/// A configured lint. `Lint::default()` runs every rule except target size.
#[derive(Clone, Debug, Default)]
pub struct Lint {
    allowed: Vec<Rule>,
    target_size: Option<f32>,
}

impl Lint {
    pub fn new() -> Self {
        Self::default()
    }

    /// Don't report `rule` (a known, documented deviation).
    pub fn allow(mut self, rule: Rule) -> Self {
        self.allowed.push(rule);
        self
    }

    /// Check WCAG 2.5.8 with this minimum, in egui points (24 for the AA criterion).
    pub fn target_size(mut self, min: f32) -> Self {
        self.target_size = Some(min);
        self
    }

    /// The problems in the tree under `root`.
    pub fn check(&self, root: &AccessKitNode<'_>) -> Vec<Problem> {
        let mut problems = Vec::new();
        // Every node id in the tree, hidden ones included: relations may point at them. Read
        // relations against this set, never through `NodeRef::controls()`, which panics on a
        // missing target (and so would crash a screen reader's adapter, see 0014).
        let mut ids = std::collections::HashSet::new();
        let mut all = vec![*root];
        while let Some(n) = all.pop() {
            ids.insert(n.locate().0);
            all.extend(n.children());
        }
        let mut targets = Vec::new();
        // With the modal dialog that each node is in: what is behind one can't be pressed.
        let mut stack = vec![(*root, None)];
        while let Some((node, modal)) = stack.pop() {
            let data = node.data();
            // Hidden subtrees aren't exposed: nothing in them can be wrong for a screen reader.
            // (Live regions are the exception: hiding one is itself the problem.)
            if data.is_hidden() {
                if data.live().is_some_and(|l| l != Live::Off) {
                    problems.push(Problem { rule: Rule::LiveHidden, message: format!("hidden live region: {}", describe(&node)) });
                }
                continue;
            }
            let modal = if data.is_modal() { Some(node.locate().0) } else { modal };
            stack.extend(node.children().map(|n| (n, modal)));
            self.check_node(&node, &ids, &mut problems);
            if self.target_size.is_some() && is_target(&node) {
                if let Some(b) = node.bounding_box() {
                    targets.push(Target { rect: b, what: describe(&node), modal });
                }
            }
        }
        if let Some(min) = self.target_size {
            target_size(min as f64, &targets, &mut problems);
        }
        problems.retain(|p| !self.allowed.contains(&p.rule));
        problems
    }

    /// Panic with every problem, and the tree, if there are any.
    #[track_caller]
    pub fn assert(&self, root: &AccessKitNode<'_>) {
        let problems = self.check(root);
        if !problems.is_empty() {
            let list: Vec<String> = problems.iter().map(ToString::to_string).collect();
            panic!("accessibility problems:\n  {}\n\ntree:\n{}", list.join("\n  "), crate::tree(root));
        }
    }

    fn check_node(&self, node: &AccessKitNode<'_>, ids: &std::collections::HashSet<egui::accesskit::NodeId>, problems: &mut Vec<Problem>) {
        let data = node.data();
        let role = node.role();
        let what = || describe(node);
        let mut report = |rule, message: String| problems.push(Problem { rule, message });
        let named = node.label().is_some_and(|l| !l.trim().is_empty());
        let interactive = data.supports_action(Action::Focus) || data.supports_action(Action::Click);
        // ARIA 1.2 doesn't require a name for these (egui's ScrollArea scrollbars are unnamed, and
        // a cell may be empty).
        let name_optional = matches!(role, Role::Label | Role::ScrollBar | Role::GridCell);
        if interactive && !named && !name_optional {
            report(Rule::Name, format!("no accessible name: {}", what()));
        }
        for id in data.controls() {
            if !ids.contains(id) {
                report(Rule::Controls, format!("`controls` points at a missing node {id:?} (AccessKit panics on this): {}", what()));
            }
        }
        for (relation, targets) in [("labelled_by", data.labelled_by()), ("described_by", data.described_by())] {
            for id in targets {
                if !ids.contains(id) {
                    report(Rule::Controls, format!("`{relation}` points at a missing node {id:?}: {}", what()));
                }
            }
        }
        if let Some(id) = data.active_descendant() {
            match node.active_descendant() {
                None => report(Rule::ActiveDescendant, format!("`active_descendant` {id:?} does not exist: {}", what())),
                Some(active) if active.is_disabled() => report(Rule::ActiveDescendant, format!("active descendant is disabled: {}", what())),
                Some(_) => {}
            }
        }
        if matches!(role, Role::ComboBox | Role::EditableComboBox) && data.is_expanded().is_none() {
            report(Rule::ComboboxExpanded, format!("combobox without expanded state: {}", what()));
        }
        if let Some(open) = data.is_expanded().filter(|_| !node.is_disabled()) {
            let action = if open { Action::Collapse } else { Action::Expand };
            if !data.supports_action(action) {
                report(Rule::ExpandAction, format!("no {action:?} action: {}", what()));
            }
        }
        if role == Role::ListBoxOption {
            let mut parent = node.parent();
            // A named `group` of options may sit in between (ARIA 1.2).
            while let Some(p) = parent.filter(|p| is_structural(p.role()) || p.role() == Role::Group) {
                parent = p.parent();
            }
            if parent.is_none_or(|p| p.role() != Role::ListBox) {
                report(Rule::OptionParent, format!("option outside a listbox: {}", what()));
            }
        }
        if matches!(role, Role::Dialog | Role::AlertDialog) && !named {
            report(Rule::DialogName, format!("dialog without a name: {}", what()));
        }
        if role == Role::AlertDialog && data.description().is_none_or(|d| d.trim().is_empty()) && data.described_by().is_empty() {
            report(Rule::AlertDialogDescription, format!("alert dialog without a description (its message): {}", what()));
        }
        if data.is_modal() && !matches!(role, Role::Dialog | Role::AlertDialog) {
            report(Rule::ModalRole, format!("modal on a role that isn't a dialog: {}", what()));
        }
        if node.position_in_set().is_some() {
            match crate::set_position(node) {
                Some((p, n)) if p > n => report(Rule::PositionInSet, format!("position {p} of {n}: {}", what())),
                Some(_) => {}
                None => report(Rule::PositionInSet, format!("a position, but no container with a set size: {}", what())),
            }
        }
    }
}

/// A pointer target for WCAG 2.5.8: something you can click or focus, enabled. Scroll bars are
/// exempt (the criterion's "user agent control" exception: egui draws them, not the app).
fn is_target(node: &AccessKitNode<'_>) -> bool {
    let data = node.data();
    (data.supports_action(Action::Click) || data.supports_action(Action::Focus)) && !node.is_disabled() && node.role() != Role::ScrollBar
}

struct Target {
    rect: egui::accesskit::Rect,
    what: String,
    modal: Option<egui::accesskit::NodeId>,
}

/// WCAG 2.5.8: an undersized target passes if a circle of diameter `min` centred on it
/// intersects no other target and no other undersized target's circle. Only targets of the same
/// modal dialog, or of the page, are compared: the others can't be pressed then.
fn target_size(min: f64, targets: &[Target], problems: &mut Vec<Problem>) {
    let r = min / 2.0;
    let center = |b: &egui::accesskit::Rect| ((b.x0 + b.x1) / 2.0, (b.y0 + b.y1) / 2.0);
    let small = |b: &egui::accesskit::Rect| b.width() < min || b.height() < min;
    for (i, Target { rect: b, what, modal }) in targets.iter().enumerate() {
        if !small(b) || b.width() <= 0.0 || b.height() <= 0.0 {
            continue;
        }
        let (cx, cy) = center(b);
        let beside = targets.iter().enumerate().find(|(j, Target { rect: o, modal: its, .. })| {
            if i == *j || modal != its || o.width() <= 0.0 || o.height() <= 0.0 {
                return false;
            }
            // A target nested inside this one (or around it) is the same target to a finger.
            let nested = (o.x0 >= b.x0 && o.x1 <= b.x1 && o.y0 >= b.y0 && o.y1 <= b.y1) || (b.x0 >= o.x0 && b.x1 <= o.x1 && b.y0 >= o.y0 && b.y1 <= o.y1);
            if nested {
                return false;
            }
            // Distance from our centre to the nearest point of the other target.
            let dx = (o.x0 - cx).max(0.0).max(cx - o.x1);
            let dy = (o.y0 - cy).max(0.0).max(cy - o.y1);
            if dx * dx + dy * dy < r * r {
                return true;
            }
            if small(o) {
                let (ox, oy) = center(o);
                return (ox - cx).powi(2) + (oy - cy).powi(2) < min * min;
            }
            false
        });
        if let Some((_, Target { what: other, .. })) = beside {
            problems.push(Problem {
                rule: Rule::TargetSize,
                message: format!("{:.0}×{:.0} target closer than {min:.0} to another: {what} (beside {other})", b.width(), b.height()),
            });
        }
    }
}

/// The default rules' problems, as text (`[rule-id] message`).
pub fn lint(root: &AccessKitNode<'_>) -> Vec<String> {
    Lint::default().check(root).iter().map(ToString::to_string).collect()
}

/// Panic with every problem if [`lint`] finds any.
#[track_caller]
pub fn assert_accessible(root: &AccessKitNode<'_>) {
    Lint::default().assert(root);
}
