//! Tree: nodes that open to show their children (APG Tree View; React Aria `Tree`).
//!
//! - [`TreeData`] holds every node flat, in reading order, with its level and its place among its
//!   siblings. Build it once and keep it: building indexes every key.
//! - [`Expanded`] is the set of open nodes. It belongs to the app.
//! - [`Tree`] shows the nodes whose ancestors are all open as one list, so moving, typeahead,
//!   ranges and selection are [`crate::listbox`]'s; this module adds what a tree has on top.
//!
//! What is particular to a tree:
//! - **Right** opens a closed parent, then goes to its first child; **Left** closes an open
//!   parent, then goes to the parent. `*` opens the current node and all its siblings.
//! - **Closing a parent around the current node** makes the parent current, whoever closes it.
//! - **Selection covers closed nodes too**: Ctrl+A selects the whole tree (APG), closing a node
//!   deselects nothing, and a range runs over the nodes that show.
//! - **In a tree without selection** a press or Enter opens and closes a parent, and runs the
//!   action of any other node. With selection or actions, that is what a press does instead, and
//!   opening is left to the arrow keys and the toggle beside the node (React Aria).

use std::collections::HashSet;
use std::hash::Hash;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use crate::collection::{Collection, Item};
use crate::listbox::{self, ListBox};
use crate::modality::PointerType;
use crate::navigation::Wrap;
use crate::selection::{Modifiers, Selection, SelectionConfig, SelectionMode};

/// A number no other call returned: says whether something is still the same without comparing it.
fn stamp() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// A node with its children, for building a [`TreeData`].
#[derive(Clone, Debug)]
pub struct TreeNode<K> {
    item: Item<K>,
    children: Vec<TreeNode<K>>,
    parent: bool,
}

impl<K> TreeNode<K> {
    /// A node without children.
    pub fn new(key: K, label: impl Into<String>) -> Self {
        Self { item: Item::new(key, label), children: Vec::new(), parent: false }
    }

    /// Give it children (after those it has).
    pub fn children(mut self, children: impl IntoIterator<Item = TreeNode<K>>) -> Self {
        self.children.extend(children);
        self
    }

    /// It can be opened although it has no children (yet): they are loaded when it is.
    pub fn parent(mut self, parent: bool) -> Self {
        self.parent = parent;
        self
    }

    /// More about it than its label, for screen readers: a second line, a count.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.item = self.item.description(text);
        self
    }

    /// It can't be current, selected, opened or closed. Its children aren't affected.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.item.disabled = disabled;
        self
    }
}

/// Where a node is in the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// How deep, from 0 for a root.
    pub level: usize,
    /// The node it is in.
    pub parent: Option<usize>,
    /// One past its last descendant.
    pub end: usize,
    /// Its place among its siblings, from 0.
    pub position: usize,
    /// How many siblings there are, itself included.
    pub siblings: usize,
    /// It can be opened.
    pub is_parent: bool,
}

/// Every node of a tree, in reading order.
#[derive(Clone, Debug)]
pub struct TreeData<K> {
    all: Collection<K>,
    places: Vec<Place>,
    stamp: u64,
}

impl<K: Clone + Eq + Hash> TreeData<K> {
    /// The tree with these roots.
    ///
    /// # Panics
    /// If two nodes share a key.
    pub fn new(roots: impl IntoIterator<Item = TreeNode<K>>) -> Self {
        let (mut items, mut places) = (Vec::new(), Vec::<Place>::new());
        // A stack of its own: a deep tree must not overflow the thread's.
        let roots: Vec<_> = roots.into_iter().collect();
        let mut open = vec![(None::<usize>, roots.len(), roots.into_iter())];
        while let Some((parent, siblings, rest)) = open.last_mut() {
            let (parent, siblings) = (*parent, *siblings);
            let position = siblings - rest.len();
            match rest.next() {
                Some(node) => {
                    let at = items.len();
                    let level = open.len() - 1;
                    places.push(Place { level, parent, end: at + 1, position, siblings, is_parent: node.parent || !node.children.is_empty() });
                    items.push(node.item);
                    if !node.children.is_empty() {
                        open.push((Some(at), node.children.len(), node.children.into_iter()));
                    }
                }
                None => {
                    open.pop();
                    if let Some(p) = parent {
                        places[p].end = items.len();
                    }
                }
            }
        }
        Self { all: Collection::new(items), places, stamp: stamp() }
    }

    /// Every node in reading order, closed or not: use it to go through a [`Selection`].
    pub fn items(&self) -> &Collection<K> {
        &self.all
    }

    /// Where the node at `position` in [`TreeData::items`] is.
    pub fn place(&self, position: usize) -> Place {
        self.places[position]
    }

    /// Where the node with `key` is.
    pub fn place_of(&self, key: &K) -> Option<Place> {
        self.all.index_of(key).map(|i| self.places[i])
    }

    /// The nodes around the one at `position`, nearest first.
    pub fn ancestors(&self, position: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(self.places[position].parent, |&p| self.places[p].parent)
    }

    fn toggles(&self, position: usize) -> bool {
        self.places[position].is_parent && !self.all.is_disabled(position)
    }
}

/// The open nodes of a tree.
#[derive(Clone, Debug)]
pub struct Expanded<K> {
    keys: HashSet<K>,
    stamp: u64,
}

impl<K> Default for Expanded<K> {
    fn default() -> Self {
        Self { keys: HashSet::new(), stamp: 0 }
    }
}

impl<K: Eq + Hash> PartialEq for Expanded<K> {
    fn eq(&self, other: &Self) -> bool {
        self.keys == other.keys
    }
}

impl<K: Clone + Eq + Hash> Expanded<K> {
    /// None open.
    pub fn new() -> Self {
        Self::default()
    }

    /// These open.
    pub fn from_keys(keys: impl IntoIterator<Item = K>) -> Self {
        Self { keys: keys.into_iter().collect(), stamp: stamp() }
    }

    /// Is it open?
    pub fn contains(&self, key: &K) -> bool {
        self.keys.contains(key)
    }

    /// Open or close a node. Returns whether that changed anything.
    pub fn set(&mut self, key: &K, open: bool) -> bool {
        let changed = if open { self.keys.insert(key.clone()) } else { self.keys.remove(key) };
        if changed {
            self.stamp = stamp();
        }
        changed
    }

    /// Open whatever `key` is in, so that it shows.
    pub fn reveal(&mut self, data: &TreeData<K>, key: &K) {
        if let Some(at) = data.all.index_of(key) {
            for a in data.ancestors(at) {
                self.set(&data.all.items()[a].key, true);
            }
        }
    }

    /// The open nodes, in no particular order.
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.keys.iter()
    }
}

/// The nodes that show, as one list.
#[derive(Clone, Debug)]
pub struct Visible<K> {
    /// The nodes.
    pub items: Collection<K>,
    /// Where each is in [`TreeData::items`].
    pub nodes: Vec<usize>,
}

/// The tree as the caller shows it this frame.
#[derive(Clone, Copy, Debug)]
pub struct Props<'a, K> {
    /// The nodes.
    pub data: &'a TreeData<K>,
    /// How they are selected.
    pub selection: SelectionConfig,
    /// How many nodes Page Up and Page Down move by.
    pub page: usize,
    /// Enter and a double click run an action instead of selecting.
    pub actions: bool,
}

/// A key the tree handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// A key every list has.
    List(listbox::Key),
    /// Open, or go to the first child (Right; Left in right-to-left layouts).
    Open,
    /// Close, or go to the parent.
    Close,
    /// Open the current node and its siblings (`*`).
    OpenSiblings,
}

/// What a key or a press did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome<K> {
    /// The tree used it.
    pub handled: bool,
    /// The selection changed.
    pub changed: bool,
    /// Bring the current node into view.
    pub reveal: bool,
    /// Run this node's action.
    pub action: Option<K>,
    /// The nodes opened (`true`) and closed.
    pub toggled: Vec<(K, bool)>,
}

impl<K> Default for Outcome<K> {
    fn default() -> Self {
        Self { handled: false, changed: false, reveal: false, action: None, toggled: Vec::new() }
    }
}

impl<K> From<listbox::Outcome<K>> for Outcome<K> {
    fn from(o: listbox::Outcome<K>) -> Self {
        Self { handled: o.handled, changed: o.changed, reveal: o.reveal, action: o.action, toggled: Vec::new() }
    }
}

/// A tree's state between frames. Call [`Tree::sync`] first in every frame.
#[derive(Clone, Debug)]
pub struct Tree<K> {
    list: ListBox<K>,
    visible: Arc<Visible<K>>,
    /// What `visible` was made from.
    of: Option<(u64, u64)>,
}

impl<K: Clone + Eq + Hash> Default for Tree<K> {
    fn default() -> Self {
        Self { list: ListBox::default(), visible: Arc::new(Visible { items: Collection::new(Vec::new()), nodes: Vec::new() }), of: None }
    }
}

impl<K: Clone + Eq + Hash> Tree<K> {
    /// The current node.
    pub fn active(&self) -> Option<&K> {
        self.list.active()
    }

    /// The nodes that show.
    pub fn visible(&self) -> &Arc<Visible<K>> {
        &self.visible
    }

    /// Follow this frame's nodes. If the current one no longer shows, the closed node around it
    /// becomes current; if it is gone, the one now in its place. Returns whether it changed.
    pub fn sync(&mut self, props: &Props<'_, K>, expanded: &Expanded<K>) -> bool {
        let of = (props.data.stamp, expanded.stamp);
        if self.of != Some(of) {
            self.of = Some(of);
            let data = props.data;
            let (mut items, mut nodes) = (Vec::new(), Vec::new());
            let mut at = 0;
            while let Some(item) = data.all.get(at) {
                items.push(item.clone());
                nodes.push(at);
                let closed = data.places[at].is_parent && !expanded.contains(&item.key);
                at = if closed { data.places[at].end } else { at + 1 };
            }
            self.visible = Arc::new(Visible { items: Collection::new(items), nodes });
        }
        if let Some(around) = self.list.active().and_then(|k| self.showing(props.data, k)) {
            return self.with(props, |list, p| list.activate(p, &around));
        }
        self.with(props, |list, p| list.sync(p))
    }

    /// For a node that is hidden: the nearest enabled one around it that shows.
    fn showing(&self, data: &TreeData<K>, key: &K) -> Option<K> {
        if self.visible.items.index_of(key).is_some() {
            return None;
        }
        let at = data.all.index_of(key)?;
        data.ancestors(at).map(|a| &data.all.items()[a]).find(|i| !i.disabled && self.visible.items.index_of(&i.key).is_some()).map(|i| i.key.clone())
    }

    fn with<R>(&mut self, props: &Props<'_, K>, f: impl FnOnce(&mut ListBox<K>, &listbox::Props<'_, K>) -> R) -> R {
        let visible = self.visible.clone();
        let p = listbox::Props { items: &visible.items, selection: props.selection, wrap: Wrap::Stop, page: props.page, actions: props.actions };
        f(&mut self.list, &p)
    }

    /// The tree got keyboard focus: choose the current node. The selected one, or the closed node
    /// around it, in a single-select tree.
    pub fn focus_in(&mut self, props: &Props<'_, K>, selection: &Selection<K>) {
        if props.selection.mode == SelectionMode::Single {
            let around = selection.first_selected(&props.data.all, &props.selection).and_then(|k| self.showing(props.data, k));
            if let Some(around) = around {
                self.with(props, |list, p| list.activate(p, &around));
                return;
            }
        }
        self.with(props, |list, p| list.focus_in(p, selection));
    }

    /// The tree lost keyboard focus.
    pub fn focus_out(&mut self) {
        self.list.focus_out();
    }

    /// Make `key` current without touching the selection.
    pub fn activate(&mut self, props: &Props<'_, K>, key: &K) -> bool {
        self.with(props, |list, p| list.activate(p, key))
    }

    /// Open or close a node, from its toggle or an assistive technology. It becomes current.
    pub fn set_open(&mut self, props: &Props<'_, K>, expanded: &mut Expanded<K>, key: &K, open: bool) -> Outcome<K> {
        let mut out = Outcome { handled: true, ..Outcome::default() };
        self.activate(props, key);
        self.toggle(props, expanded, key, open, &mut out);
        out
    }

    fn toggle(&mut self, props: &Props<'_, K>, expanded: &mut Expanded<K>, key: &K, open: bool, out: &mut Outcome<K>) {
        if props.data.all.index_of(key).is_some_and(|at| props.data.toggles(at)) && expanded.set(key, open) {
            out.toggled.push((key.clone(), open));
            self.sync(props, expanded);
        }
    }

    /// A key was pressed while the tree has focus.
    pub fn key(&mut self, props: &Props<'_, K>, selection: &mut Selection<K>, expanded: &mut Expanded<K>, key: Key, modifiers: Modifiers) -> Outcome<K> {
        let data = props.data;
        if let Key::List(key) = key {
            return match (key, self.list.active().cloned()) {
                // The whole tree, also what is closed.
                (listbox::Key::SelectAll, _) => {
                    let before = selection.clone();
                    let handled = selection.select_all_key(&data.all, &props.selection);
                    Outcome { handled, changed: *selection != before, ..Outcome::default() }
                }
                (listbox::Key::Space | listbox::Key::Enter, Some(active)) => {
                    self.press(props, selection, expanded, &active, PointerType::Keyboard, modifiers, key == listbox::Key::Enter)
                }
                _ => self.changing(props, selection, |list, p, s| list.key(p, s, key, modifiers)),
            };
        }
        let Some(active) = self.list.active().cloned() else { return Outcome::default() };
        let Some(at) = data.all.index_of(&active) else { return Outcome::default() };
        let open = data.places[at].is_parent && expanded.contains(&active);
        let mut out = Outcome::default();
        let to = match key {
            Key::Open if data.toggles(at) && !open => {
                self.toggle(props, expanded, &active, true, &mut out);
                None
            }
            // The first child that can be current.
            Key::Open => children(data, at).find(|&c| open && !data.all.is_disabled(c)),
            Key::Close if open && data.toggles(at) => {
                self.toggle(props, expanded, &active, false, &mut out);
                None
            }
            Key::Close => data.ancestors(at).find(|&a| !data.all.is_disabled(a)),
            _ => {
                let siblings: Vec<usize> = match data.places[at].parent {
                    Some(p) => children(data, p).collect(),
                    None => roots(data).collect(),
                };
                for s in siblings.into_iter().filter(|&s| data.toggles(s)) {
                    let key = &data.all.items()[s].key;
                    if expanded.set(key, true) {
                        out.toggled.push((key.clone(), true));
                    }
                }
                self.sync(props, expanded);
                None
            }
        };
        if let Some(to) = to.and_then(|n| self.visible.items.index_of(&data.all.items()[n].key)) {
            return self.changing(props, selection, |list, p, s| list.move_to(p, s, to, modifiers.shift, modifiers.toggle));
        }
        out.handled = !out.toggled.is_empty();
        out.reveal = out.handled;
        out
    }

    /// Is a search in progress, so that Space is part of it?
    pub fn is_searching(&self, now: f64) -> bool {
        self.list.is_searching(now)
    }

    /// A character was typed: go to the next node that shows and starts with the search.
    pub fn type_char(&mut self, props: &Props<'_, K>, selection: &mut Selection<K>, ch: char, now: f64) -> Outcome<K> {
        self.changing(props, selection, |list, p, s| list.type_char(p, s, ch, now))
    }

    /// A node was pressed; `action` is Enter or the second click of a double click.
    #[allow(clippy::too_many_arguments)]
    pub fn press(
        &mut self,
        props: &Props<'_, K>,
        selection: &mut Selection<K>,
        expanded: &mut Expanded<K>,
        key: &K,
        pointer: PointerType,
        modifiers: Modifiers,
        action: bool,
    ) -> Outcome<K> {
        if props.selection.mode == SelectionMode::None && !props.actions && props.data.place_of(key).is_some_and(|p| p.is_parent) {
            if !self.activate(props, key) {
                return Outcome::default();
            }
            let mut out = Outcome { handled: true, reveal: true, ..Outcome::default() };
            let open = !expanded.contains(key);
            self.toggle(props, expanded, key, open, &mut out);
            return out;
        }
        self.changing(props, selection, |list, p, s| list.press(p, s, key, pointer, modifiers, action))
    }

    /// Run something that may change the selection. The list only knows the nodes that show, so
    /// when everything is selected it gets all keys spelled out: deselecting one node then keeps
    /// the closed ones.
    fn changing(
        &mut self,
        props: &Props<'_, K>,
        selection: &mut Selection<K>,
        f: impl FnOnce(&mut ListBox<K>, &listbox::Props<'_, K>, &mut Selection<K>) -> listbox::Outcome<K>,
    ) -> Outcome<K> {
        if !selection.is_all() {
            return self.with(props, |list, p| f(list, p, selection)).into();
        }
        let every = selection.keys_in_order(&props.data.all, &props.selection).cloned();
        let mut spelled = Selection::from_keys(every);
        let out = self.with(props, |list, p| f(list, p, &mut spelled));
        if out.changed {
            *selection = spelled;
        }
        out.into()
    }
}

fn roots<K>(data: &TreeData<K>) -> impl Iterator<Item = usize> + '_ {
    siblings(data, 0, data.places.len())
}

fn children<K>(data: &TreeData<K>, at: usize) -> impl Iterator<Item = usize> + '_ {
    siblings(data, at + 1, data.places[at].end)
}

fn siblings<K>(data: &TreeData<K>, from: usize, end: usize) -> impl Iterator<Item = usize> + '_ {
    std::iter::successors((from < end).then_some(from), move |&s| Some(data.places[s].end).filter(|&n| n < end))
}

#[cfg(test)]
mod tests;
