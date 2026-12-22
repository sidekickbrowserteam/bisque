//! A virtual screen reader over the AccessKit tree (research R5 §1.2, after
//! `@guidepup/virtual-screen-reader`).
//!
//! It produces what NVDA would say, in a stable form, so tests can assert speech instead of
//! node properties:
//!
//! - [`phrase`]: one node as spoken: `"Fruit, combo box, expanded, Cherry"`,
//!   `"Banana, option, 2 of 6"`. The order is name, role, states, value, position,
//!   description, which is NVDA's order for a focused control.
//! - [`read_all`]: every exposed node in reading order, as object navigation would visit it.
//! - [`VirtualSr`]: watches the tree frame after frame and speaks what changes the way a
//!   screen reader does: focus moves (with the dialogs, menus and groups entered on the way),
//!   the active descendant (a combobox's highlighted option), state changes on the focused
//!   control ("expanded", "checked"), and live-region updates. A region present from its
//!   first frame isn't read (NVDA and Safari ignore a region born with text), and a repeat is
//!   read only when the text changes, which is why the announcer alternates a trailing space.
//!
//! It augments real screen-reader testing, it doesn't replace it: the platform adapters
//! (UIA, AT-SPI, NSAccessibility) and each reader's own verbosity rules are outside it.

use std::collections::HashMap;

use egui::accesskit::{Live, NodeId, Role, SortDirection, Toggled};
use egui_kittest::kittest::AccessKitNode;

use crate::is_structural;

/// What a screen reader says for `role` (NVDA's words), or `None` when it says nothing.
pub fn role_name(role: Role) -> Option<&'static str> {
    Some(match role {
        Role::Button | Role::DefaultButton => "button",
        Role::CheckBox => "check box",
        Role::Switch => "switch",
        Role::RadioButton => "radio button",
        Role::RadioGroup => "grouping",
        Role::ComboBox | Role::EditableComboBox => "combo box",
        Role::ListBox => "list",
        Role::ListBoxOption => "option",
        Role::TextInput
        | Role::MultilineTextInput
        | Role::SearchInput
        | Role::PasswordInput
        | Role::EmailInput
        | Role::NumberInput
        | Role::PhoneNumberInput
        | Role::UrlInput => "edit",
        Role::Slider => "slider",
        Role::SpinButton => "spin button",
        Role::Dialog => "dialog",
        Role::AlertDialog => "alert dialog",
        Role::Alert => "alert",
        Role::Menu => "menu",
        Role::MenuBar => "menu bar",
        Role::MenuItem => "menu item",
        Role::MenuItemCheckBox => "check menu item",
        Role::MenuItemRadio => "radio menu item",
        Role::Tab => "tab",
        Role::TabList => "tab control",
        Role::TabPanel => "property page",
        Role::Link => "link",
        Role::Heading => "heading",
        Role::Tooltip => "tool tip",
        Role::ProgressIndicator => "progress bar",
        Role::Meter => "meter",
        Role::Group => "grouping",
        Role::Toolbar => "tool bar",
        Role::Tree => "tree view",
        Role::TreeItem => "tree view item",
        Role::Grid | Role::Table => "table",
        Role::ColumnHeader => "column header",
        Role::ScrollBar => "scroll bar",
        Role::Image => "graphic",
        Role::Splitter => "separator",
        Role::Navigation => "navigation landmark",
        Role::Main => "main landmark",
        Role::Region => "region",
        _ => return None,
    })
}

/// Containers announced when focus enters them (NVDA's focus ancestry).
fn announced_container(node: &AccessKitNode<'_>) -> bool {
    match node.role() {
        Role::Dialog
        | Role::AlertDialog
        | Role::Menu
        | Role::MenuBar
        | Role::Toolbar
        | Role::TabList
        | Role::RadioGroup
        | Role::Tree
        | Role::Grid
        | Role::Table => true,
        // A grouping is read only when it is named (NVDA skips anonymous groupings).
        Role::Group | Role::Region => named(node),
        _ => false,
    }
}

fn named(node: &AccessKitNode<'_>) -> bool {
    node.label().is_some_and(|l| !l.trim().is_empty())
}

fn is_text_input(role: Role) -> bool {
    matches!(
        role,
        Role::TextInput
            | Role::MultilineTextInput
            | Role::SearchInput
            | Role::PasswordInput
            | Role::EmailInput
            | Role::NumberInput
            | Role::PhoneNumberInput
            | Role::UrlInput
            | Role::EditableComboBox
    )
}

/// Collapse whitespace (the announcer's alternating trailing space included).
fn clean(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c == '\u{a0}').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The states a reader mentions, in NVDA's order.
fn states(node: &AccessKitNode<'_>) -> Vec<&'static str> {
    let data = node.data();
    let role = node.role();
    let mut out = Vec::new();
    match data.is_expanded() {
        Some(true) => out.push("expanded"),
        Some(false) => out.push("collapsed"),
        None => {}
    }
    match (role, node.toggled()) {
        (Role::Switch, Some(Toggled::True)) => out.push("on"),
        (Role::Switch, Some(_)) => out.push("off"),
        (Role::Button, Some(Toggled::True)) => out.push("pressed"),
        (Role::Button, Some(_)) => out.push("not pressed"),
        (_, Some(Toggled::True)) => out.push("checked"),
        (_, Some(Toggled::Mixed)) => out.push("half checked"),
        (_, Some(Toggled::False)) => out.push("not checked"),
        (_, None) => {}
    }
    if data.is_selected() == Some(true) && matches!(role, Role::ListBoxOption | Role::Tab | Role::TreeItem | Role::Row | Role::Cell | Role::GridCell) {
        out.push("selected");
    }
    match data.sort_direction() {
        Some(SortDirection::Ascending) => out.push("sorted ascending"),
        Some(SortDirection::Descending) => out.push("sorted descending"),
        _ => {}
    }
    if node.is_disabled() {
        out.push("unavailable");
    }
    if data.is_read_only() && is_text_input(role) {
        out.push("read only");
    }
    if data.is_required() {
        out.push("required");
    }
    if data.invalid().is_some() {
        out.push("invalid entry");
    }
    out
}

fn value(node: &AccessKitNode<'_>) -> Option<String> {
    let role = node.role();
    if let Some(v) = node.value().map(|v| clean(&v)) {
        if !v.is_empty() {
            return Some(v);
        }
    }
    if let Some(n) = node.numeric_value().filter(|n| n.is_finite()) {
        return Some(if n.fract() == 0.0 { format!("{n:.0}") } else { format!("{n}") });
    }
    // An empty edit field: NVDA says "blank".
    is_text_input(role).then(|| "blank".to_owned())
}

/// One node as a screen reader speaks it when it gets focus.
pub fn phrase(node: &AccessKitNode<'_>) -> String {
    let mut parts: Vec<String> = Vec::new();
    let label = node.label().map(|l| clean(&l)).filter(|l| !l.is_empty());
    if let Some(l) = &label {
        parts.push(l.clone());
    }
    if node.role() == Role::Button && node.toggled().is_some() {
        // NVDA: a button with aria-pressed is a "toggle button".
        parts.push("toggle button".to_owned());
    } else if let Some(r) = role_name(node.role()) {
        parts.push(r.to_owned());
    }
    let level = || node.level().map(|l| format!("level {}", l + 1)); // AccessKit counts from 0
    if node.role() == Role::Heading {
        parts.extend(level());
    }
    parts.extend(states(node).into_iter().map(str::to_owned));
    if let Some(v) = value(node) {
        // A label that is the value (static text) isn't read twice.
        if label.as_deref() != Some(v.as_str()) {
            parts.push(v);
        }
    }
    if let Some((p, n)) = crate::set_position(node) {
        parts.push(format!("{p} of {n}"));
    }
    if node.role() == Role::TreeItem {
        parts.extend(level());
    }
    if let Some(d) = node.description().map(|d| clean(&d)).filter(|d| !d.is_empty()) {
        parts.push(d);
    }
    parts.join(", ")
}

fn exposed_children<'a>(node: &AccessKitNode<'a>) -> impl Iterator<Item = AccessKitNode<'a>> + 'a {
    node.children().filter(|c| !c.data().is_hidden())
}

/// Roles whose content is part of them (ARIA 1.2 "Children Presentational"): a button's text
/// is its name, not a separate item.
fn children_presentational(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::DefaultButton
            | Role::CheckBox
            | Role::Switch
            | Role::RadioButton
            | Role::ListBoxOption
            | Role::MenuItem
            | Role::MenuItemCheckBox
            | Role::MenuItemRadio
            | Role::Tab
            | Role::Slider
            | Role::ProgressIndicator
            | Role::Meter
            | Role::Image
            | Role::ScrollBar
            | Role::Splitter
    )
}

/// Containers that say nothing when empty and unnamed (an idle live region, a bare grouping).
fn silent_when_empty(role: Role) -> bool {
    matches!(role, Role::Alert | Role::Status | Role::Log | Role::Group | Role::Region | Role::Tooltip)
}

/// Every exposed node in reading order (object navigation), structural containers left out.
pub fn read_all(root: &AccessKitNode<'_>) -> Vec<String> {
    fn walk(node: &AccessKitNode<'_>, out: &mut Vec<String>) {
        let role = node.role();
        let empty = silent_when_empty(role) && !named(node) && node.value().is_none_or(|v| v.trim().is_empty()) && exposed_children(node).next().is_none();
        let silent = is_structural(role) || role == Role::Window || empty;
        if !silent {
            let p = phrase(node);
            if !p.is_empty() {
                out.push(p);
            }
        }
        if children_presentational(role) {
            return;
        }
        for child in exposed_children(node) {
            walk(&child, out);
        }
    }
    let mut out = Vec::new();
    if !root.data().is_hidden() {
        walk(root, &mut out);
    }
    out
}

/// The text a live region reads: its name, else its value, else its descendants' text. Raw:
/// a change of whitespace alone is still a change (that is how repeats get read).
fn live_text(node: &AccessKitNode<'_>) -> String {
    if let Some(l) = node.label().filter(|l| !l.trim().is_empty()) {
        return l;
    }
    if let Some(v) = node.value().filter(|v| !v.trim().is_empty()) {
        return v;
    }
    let mut parts = Vec::new();
    for c in exposed_children(node) {
        let t = live_text(&c);
        if !t.is_empty() {
            parts.push(t);
        }
    }
    parts.join(" ")
}

/// A screen reader that listens to the tree frame by frame. Call [`observe`](Self::observe)
/// after every frame (the [`User`](crate::User) driver does).
#[derive(Default, Debug)]
pub struct VirtualSr {
    log: Vec<String>,
    unread: usize,
    focus: Option<NodeId>,
    containers: Vec<NodeId>,
    active: Option<NodeId>,
    /// What was last said of the active descendant's states, and the option group it is in.
    active_states: Vec<&'static str>,
    active_group: Option<NodeId>,
    focus_states: Vec<&'static str>,
    focus_value: Option<String>,
    regions: HashMap<NodeId, String>,
    started: bool,
}

impl VirtualSr {
    pub fn new() -> Self {
        Self::default()
    }

    /// Everything spoken since the start.
    pub fn log(&self) -> &[String] {
        &self.log
    }

    /// What was spoken since the last call (the log keeps it).
    pub fn take(&mut self) -> Vec<String> {
        let new = self.log[self.unread..].to_vec();
        self.unread = self.log.len();
        new
    }

    /// The last thing spoken.
    pub fn last(&self) -> Option<&str> {
        self.log.last().map(String::as_str)
    }

    fn say(&mut self, text: String) {
        if !text.is_empty() {
            self.log.push(text);
        }
    }

    /// Read the tree after a frame and speak what changed.
    pub fn observe(&mut self, root: &AccessKitNode<'_>) {
        // One walk: the focused node (the real one, not the active descendant), and the live
        // regions in tree order, assertive ones read first.
        let mut focused = None;
        let mut live: Vec<(Live, NodeId, String)> = Vec::new();
        let mut stack = vec![*root];
        while let Some(node) = stack.pop() {
            if node.data().is_hidden() {
                continue;
            }
            if node.is_focused_in_tree() && !matches!(node.role(), Role::Window) && node.parent().is_some() {
                focused = Some(node);
            }
            if let Some(l) = node.data().live().filter(|l| *l != Live::Off) {
                live.push((l, node.locate().0, live_text(&node)));
            }
            let mut children: Vec<_> = exposed_children(&node).collect();
            children.reverse();
            stack.extend(children);
        }

        // Focus.
        let focus_id = focused.map(|n| n.locate().0);
        if focus_id != self.focus {
            self.focus = focus_id;
            self.active = None;
            match focused {
                Some(node) => {
                    // Containers entered on the way (outermost first), as NVDA reads them.
                    let mut chain = Vec::new();
                    let mut p = node.parent();
                    while let Some(n) = p {
                        if announced_container(&n) {
                            chain.push(n);
                        }
                        p = n.parent();
                    }
                    chain.reverse();
                    let ids: Vec<NodeId> = chain.iter().map(|n| n.locate().0).collect();
                    for c in &chain {
                        if !self.containers.contains(&c.locate().0) {
                            let p = phrase(c);
                            self.say(p);
                        }
                    }
                    self.containers = ids;
                    let p = phrase(&node);
                    self.say(p);
                    self.focus_states = states(&node);
                    self.focus_value = value(&node);
                }
                None => {
                    self.containers.clear();
                    self.focus_states.clear();
                    self.focus_value = None;
                }
            }
        } else if let Some(node) = focused {
            // Same control: speak what changed on it. Typing echo isn't modelled: a text
            // field's value isn't re-read.
            let now = states(&node);
            for s in &now {
                if !self.focus_states.contains(s) {
                    self.say((*s).to_owned());
                }
            }
            // A state that went away without a counterpart ("selected" -> nothing).
            for s in &self.focus_states.clone() {
                let paired = matches!(*s, "expanded" | "collapsed" | "checked" | "not checked" | "half checked" | "on" | "off" | "pressed" | "not pressed");
                if !now.contains(s) && !paired {
                    self.say(format!("not {s}"));
                }
            }
            self.focus_states = now;
            let v = value(&node);
            if v != self.focus_value && !is_text_input(node.role()) {
                if let Some(v) = &v {
                    self.say(v.clone());
                }
            }
            self.focus_value = v;
        }

        // The active descendant (a combobox's highlighted option).
        let active = focused.and_then(|n| n.active_descendant());
        let active_id = active.map(|n| n.locate().0);
        if active_id != self.active {
            self.active = active_id;
            self.active_states = active.map(|a| states(&a)).unwrap_or_default();
            if let Some(a) = active {
                // The group it is in, when it is another one than before.
                let mut group = a.parent().filter(|_| a.role() == Role::ListBoxOption);
                while let Some(g) = group.filter(|g| is_structural(g.role())) {
                    group = g.parent();
                }
                let group = group.filter(|g| g.role() == Role::Group && g.label().is_some_and(|l| !l.is_empty()));
                let group_id = group.map(|g| g.locate().0);
                if group_id != self.active_group {
                    self.active_group = group_id;
                    if let Some(g) = group {
                        let p = phrase(&g);
                        self.say(p);
                    }
                }
                let p = phrase(&a);
                self.say(p);
            } else {
                self.active_group = None;
            }
        } else if let Some(a) = active {
            // The same item: its selection changed under the reader ("selected").
            let now = states(&a);
            for state in ["selected", "checked"] {
                let (had, has) = (self.active_states.contains(&state), now.contains(&state));
                if has && !had {
                    self.say(state.to_owned());
                } else if had && !has {
                    self.say(format!("not {state}"));
                }
            }
            // A tree item that opens or closes ("expanded").
            for state in ["expanded", "collapsed"] {
                if now.contains(&state) && !self.active_states.contains(&state) {
                    self.say(state.to_owned());
                }
            }
            self.active_states = now;
        }

        // Live regions.
        live.sort_by_key(|(l, _, _)| if *l == Live::Assertive { 0 } else { 1 });
        let mut seen = HashMap::with_capacity(live.len());
        for (_, id, text) in live {
            let changed = match self.regions.get(&id) {
                Some(old) => *old != text,
                // Born with text: not read (and before the first frame, nothing is).
                None => false,
            };
            if changed && self.started {
                self.say(clean(&text));
            }
            seen.insert(id, text);
        }
        self.regions = seen;
        self.started = true;
    }
}
