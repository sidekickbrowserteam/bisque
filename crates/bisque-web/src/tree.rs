//! Changes egui's AccessKit tree to what `egui-web-accesskit` 0.38.1 understands, and notes the attributes it doesn't write.
//!
//! | egui and Bisque write | The crate alone | Here |
//! |---|---|---|
//! | a button's text as its child | takes it out of the `<button>`, which then says "expanded" | leaves out such children |
//! | `selected` | reads only `toggled` | `toggled` as well, on options, tabs, rows, cells |
//! | the size of a set on the container | writes `aria-setsize` there, where it means nothing | on the items |
//! | `active_descendant` | moves the browser's focus to it, out of the text field | an attribute; the focus stays |
//! | `has_popup`, `controls`, `multiselectable`, `busy`, `hidden`, current, sort, language, direction | nothing | the attributes |
//! | a live region's text as its name | `aria-label`, which isn't text, and `inert` under a dialog | a text beside the mirror |
//! | a heading's or tree item's level, from 0 | writes it as it is, ARIA counts from 1 | one more |
//! | a control that can't have the focus now (the others of a toolbar) | a `<button>`, a stop for the browser's Tab | `tabindex="-1"` |
//! | a link that is off | `<a>` without an address, which is no link | `role="link"` |
//! | a value in words without a number (an empty part of a date) | nothing | `aria-valuetext` |
//! | the display's scale, on the root | leaves elements where they were when it changes | in the bounds |

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

use egui::accesskit::{Action, AriaCurrent, HasPopup, Live, Node, NodeId, Role, SortDirection, TextDirection, Toggled, TreeUpdate};

/// The ids are hashes already.
#[derive(Default)]
pub(crate) struct Ready(u64);

impl Hasher for Ready {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.write_u64(u64::from(*b));
        }
    }

    fn write_u64(&mut self, n: u64) {
        self.0 = self.0.rotate_left(5) ^ n;
    }
}

type Ids = HashSet<NodeId, BuildHasherDefault<Ready>>;
type Places = HashMap<NodeId, usize, BuildHasherDefault<Ready>>;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Text(String),
    /// The elements of these nodes.
    Nodes(Vec<NodeId>),
}

/// An attribute for an element.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Extra {
    pub node: NodeId,
    pub name: &'static str,
    pub value: Value,
}

/// What a live region says.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Message {
    pub text: String,
    pub language: String,
    pub rtl: bool,
}

/// What the changed tree doesn't say.
#[derive(Debug, Default)]
pub(crate) struct Rest {
    pub extras: Vec<Extra>,
    /// egui's focus, if something in the app has it.
    pub focus: Option<NodeId>,
    /// Polite and assertive.
    pub say: [Message; 2],
}

/// ARIA: what is in these is their name, not elements of their own. (A text field's children are the lines the crate reads
/// the selection from.)
fn is_leaf(role: Role) -> bool {
    use Role::*;
    matches!(
        role,
        Button | DefaultButton | CheckBox | Switch | RadioButton | Link | ComboBox | Tab | MenuItem | MenuItemCheckBox | MenuItemRadio | DisclosureTriangle
    )
}

pub(crate) fn rewrite(update: &mut TreeUpdate) -> Rest {
    let root = update.tree.as_ref().map(|t| t.root);
    let mut rest = Rest { focus: Some(update.focus).filter(|f| Some(*f) != root), ..Rest::default() };
    let nodes = &mut update.nodes;
    leave_out_labels(nodes, rest.focus);
    sizes_on_items(nodes);
    let there: Ids = nodes.iter().map(|n| n.0).collect();
    rest.focus = rest.focus.filter(|f| there.contains(f));
    // The scale is on the root alone. When only that changes (the browser's zoom, another screen), the crate leaves the
    // others where they were, so it goes into their bounds.
    let scale = nodes.iter_mut().find(|n| Some(n.0) == root).and_then(|(_, n)| {
        let t = n.transform().copied();
        n.clear_transform();
        t
    });
    for (id, n) in nodes {
        if let (Some(scale), Some(bounds)) = (scale, n.bounds()) {
            n.set_bounds(scale.transform_rect_bbox(bounds));
        }
        attributes(*id, n, &there, &mut rest);
    }
    rest
}

fn leave_out_labels(nodes: &mut Vec<(NodeId, Node)>, focus: Option<NodeId>) {
    let at: Places = nodes.iter().enumerate().map(|(i, n)| (n.0, i)).collect();
    // Something may point at a label.
    let named: Ids = nodes.iter().flat_map(|(_, n)| n.labelled_by().iter().chain(n.described_by()).chain(n.controls()).copied()).chain(focus).collect();
    let mut gone: Ids = HashSet::default();
    let mut inside: Vec<NodeId> = Vec::new();
    for i in 0..nodes.len() {
        if !is_leaf(nodes[i].1.role()) || nodes[i].1.children().is_empty() {
            continue;
        }
        inside.clear();
        inside.extend(nodes[i].1.children());
        let mut next = 0;
        while let Some(c) = inside.get(next).and_then(|id| at.get(id)) {
            next += 1;
            inside.extend(nodes[*c].1.children());
        }
        let plain = |id: &NodeId| {
            let text = |c: &usize| matches!(nodes[*c].1.role(), Role::Label | Role::Image | Role::TextRun | Role::GenericContainer);
            !named.contains(id) && at.get(id).is_some_and(text)
        };
        if inside.iter().all(plain) {
            gone.extend(&inside);
            nodes[i].1.clear_children();
        }
    }
    if !gone.is_empty() {
        nodes.retain(|n| !gone.contains(&n.0));
    }
}

/// AccessKit has the size on the nearest container that gives one, ARIA wants it on each item.
fn sizes_on_items(nodes: &mut [(NodeId, Node)]) {
    if !nodes.iter().any(|(_, n)| n.position_in_set().is_some()) {
        nodes.iter_mut().for_each(|(_, n)| n.clear_size_of_set());
        return;
    }
    let at: Places = nodes.iter().enumerate().map(|(i, n)| (n.0, i)).collect();
    let mut parent = vec![None; nodes.len()];
    for (i, (_, n)) in nodes.iter().enumerate() {
        for c in n.children().iter().filter_map(|c| at.get(c)) {
            parent[*c] = Some(i);
        }
    }
    let size = |i: usize| {
        nodes[i].1.position_in_set()?;
        let mut up = parent[i];
        while let Some(p) = up {
            if let Some(size) = nodes[p].1.size_of_set() {
                return Some(size);
            }
            up = parent[p];
        }
        None
    };
    let sizes: Vec<Option<usize>> = (0..nodes.len()).map(size).collect();
    for ((_, n), size) in nodes.iter_mut().zip(sizes) {
        match size {
            Some(size) => n.set_size_of_set(size),
            None => n.clear_size_of_set(),
        }
    }
}

fn attributes(id: NodeId, n: &mut Node, there: &Ids, rest: &mut Rest) {
    let extras = &mut rest.extras;
    let mut add = |name, value| extras.push(Extra { node: id, name, value });
    let word = |w: &str| Value::Text(w.to_owned());
    if let (Some(selected), Role::ListBoxOption | Role::Tab | Role::TreeItem | Role::GridCell | Role::Row) = (n.is_selected(), n.role()) {
        n.set_toggled(if selected { Toggled::True } else { Toggled::False });
    }
    if let Some(to) = n.active_descendant() {
        if there.contains(&to) {
            add("aria-activedescendant", Value::Nodes(vec![to]));
        }
        n.clear_active_descendant();
    }
    if let Some(level) = n.level() {
        n.set_level(level + 1);
    }
    if is_leaf(n.role()) && !n.is_disabled() && !n.supports_action(Action::Focus) {
        add("tabindex", word("-1"));
    }
    if n.role() == Role::Link && n.is_disabled() {
        add("role", word("link"));
    }
    if let (Role::SpinButton | Role::Slider, None, Some(value)) = (n.role(), n.numeric_value(), n.value()) {
        add("aria-valuetext", word(value));
    }
    let controls: Vec<NodeId> = n.controls().iter().filter(|c| there.contains(c)).copied().collect();
    if !controls.is_empty() {
        add("aria-controls", Value::Nodes(controls));
    }
    if let Some(p) = n.has_popup() {
        add(
            "aria-haspopup",
            word(match p {
                HasPopup::Menu => "menu",
                HasPopup::Listbox => "listbox",
                HasPopup::Tree => "tree",
                HasPopup::Grid => "grid",
                HasPopup::Dialog => "dialog",
            }),
        );
    }
    if n.is_multiselectable() {
        add("aria-multiselectable", word("true"));
    }
    if n.is_busy() {
        add("aria-busy", word("true"));
    }
    if let Some(current) = n.aria_current() {
        add(
            "aria-current",
            word(match current {
                AriaCurrent::False => "false",
                AriaCurrent::True => "true",
                AriaCurrent::Page => "page",
                AriaCurrent::Step => "step",
                AriaCurrent::Location => "location",
                AriaCurrent::Date => "date",
                AriaCurrent::Time => "time",
            }),
        );
    }
    if let Some(sort) = n.sort_direction() {
        add(
            "aria-sort",
            word(match sort {
                SortDirection::Ascending => "ascending",
                SortDirection::Descending => "descending",
                SortDirection::Other => "other",
            }),
        );
    }
    if let Some(language) = n.language() {
        add("lang", word(language));
    }
    if let Some(dir) = n.text_direction() {
        add("dir", word(if dir == TextDirection::RightToLeft { "rtl" } else { "ltr" }));
    }
    // A region that is only a text. One with controls in it, as a toast, stays an element.
    let live = match n.live() {
        Some(Live::Polite) => Some(0),
        Some(Live::Assertive) => Some(1),
        _ => None,
    };
    if let (Some(live), Role::Status | Role::Alert, []) = (live, n.role(), n.children()) {
        let say = &mut rest.say[live];
        if let Some(text) = n.label().filter(|t| !t.is_empty()) {
            if !say.text.is_empty() {
                say.text.push('\n');
            }
            say.text.push_str(text);
        }
        say.language = n.language().unwrap_or_default().to_owned();
        say.rtl = n.text_direction() == Some(TextDirection::RightToLeft);
        n.clear_live();
        n.clear_label();
        n.set_role(Role::GenericContainer);
        add("aria-hidden", word("true"));
    } else if n.is_hidden() {
        add("aria-hidden", word("true"));
    }
}
