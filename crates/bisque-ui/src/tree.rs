//! Tree: nodes that open to show their children (APG Tree View; React Aria `Tree`).
//!
//! Behavior is [`bisque_core::tree`]; this module wires it to egui, the way [`crate::ListBox`]
//! does for a list:
//!
//! - The **tree** is the one Tab stop; the current node is its `active_descendant`.
//! - You draw each node, indented by [`TreeRow::level`]; [`TreeRow::toggle`] is where a pointer
//!   opens and closes it. It takes no focus and isn't in the accessibility tree: the node itself
//!   says it is expanded or collapsed and can be told to change (APG).
//! - To a screen reader the nodes are nested as they are in the tree, each group with its size,
//!   also when only the rows in view are laid out ([`Tree::show_rows`]).
//!
//! - Controls in a node (a button, a field to rename it) are Tab stops while the node is current:
//!   Tab goes from the tree into them, Shift+Tab, Escape and Enter in a field go back.
//!
//! Children can be loaded when their node opens: mark it with [`TreeNode::parent`], watch
//! [`TreeOutput::toggled`], and pass a [`TreeData`] with the children once they are there.
//!
//! [`TreeNode::parent`]: bisque_core::tree::TreeNode::parent

use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::sync::Arc;

use bisque_core::listbox::Key as LKey;
use bisque_core::press::PressConfig;
use bisque_core::tree::{self as machine, Expanded, Key as TKey, Outcome, Place, Props, TreeData, Visible};
use bisque_core::{Item, PointerType, Selection, SelectionBehavior, SelectionConfig, SelectionMode};
use egui::{accesskit, Context, Event, Id, Key, Rect, Response, ScrollArea, Sense, Ui, UiBuilder, Vec2};

use crate::listbox::{modifiers, note_drag, pointer_focus, release, Value};

/// One node while you draw it: what it looks like, and its toggle.
#[derive(Debug)]
pub struct TreeRow<'r> {
    /// How deep it is, from 0 for a root: indent by this.
    pub level: usize,
    /// Open or closed; `None` for a node without children.
    pub expanded: Option<bool>,
    /// It is the current node and the tree has keyboard focus.
    pub active: bool,
    /// Show a focus ring on it.
    pub focus_visible: bool,
    /// The focus is on a control in it.
    pub entered: bool,
    /// It is selected.
    pub selected: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// It is being pressed.
    pub pressed: bool,
    /// It can't be used.
    pub disabled: bool,
    id: Id,
    toggle: &'r mut Toggle,
}

/// What a node's toggle reports.
#[derive(Clone, Copy, Debug, Default)]
struct Toggle {
    presses: Option<(PointerType, usize)>,
}

impl TreeRow<'_> {
    /// Where the pointer opens and closes the node (a chevron); a press there doesn't select it.
    /// `content` also runs for a node without children, so that labels line up. The `bool` says
    /// that the pointer is over it.
    pub fn toggle<R>(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui, bool) -> R) -> R {
        // A disabled node's `ui` is disabled, and this with it.
        let works = self.expanded.is_some();
        let id = self.id.with("bisque::toggle");
        let sense = if works { Sense::CLICK } else { Sense::hover() };
        let ctx = ui.ctx().clone();
        ui.scope_builder(UiBuilder::new().scope_id(id).sense(sense), |ui| {
            crate::a11y(&ctx, id, |n| n.set_hidden());
            let response = ui.response();
            let over = works && crate::press::is_over(&response);
            if works {
                let press = crate::press::drive(&response, PressConfig::BUTTON);
                self.toggle.presses = press.activated.map(|how| (how, press.times));
            }
            content(ui, over)
        })
        .inner
    }
}

/// What [`Tree::show`] returns.
#[derive(Debug)]
pub struct TreeOutput<K> {
    /// The tree's response (it holds the keyboard focus).
    pub response: Response,
    /// The selection changed this frame (already written to your value), and how.
    pub changed: Option<PointerType>,
    /// Run this node's action.
    pub action: Option<(K, PointerType)>,
    /// Nodes that opened (`true`) and closed (already written to your [`Expanded`]).
    pub toggled: Vec<(K, bool)>,
    /// The current node.
    pub active: Option<K>,
}

/// A headless tree. See the module docs.
pub struct Tree<'a, K: Eq + Hash> {
    label: String,
    data: &'a TreeData<K>,
    expanded: &'a mut Expanded<K>,
    value: Value<'a, K>,
    behavior: SelectionBehavior,
    disallow_empty: bool,
    actions: bool,
    disabled: bool,
    keep_on_escape: bool,
}

#[derive(Clone)]
struct Mem<K: Clone + Eq + Hash> {
    tree: machine::Tree<K>,
    focused: bool,
    page: usize,
    scroll: f32,
    hold: bool,
    dragged: bool,
    /// The node that has the focus on one of its controls.
    inside: Option<K>,
    /// The controls in the nodes, last frame.
    controls: Vec<Id>,
}

/// What the nodes report while they are laid out.
struct Pass<K> {
    pressed: Option<(K, PointerType)>,
    at_focus: Option<K>,
    /// Open or close this node.
    set_open: Option<(K, bool)>,
    active_rect: Option<Rect>,
    in_view: usize,
    /// Nodes that are in this frame's accessibility tree, and groups of children with their bounds.
    nodes: HashSet<usize>,
    groups: HashMap<usize, Rect>,
    inside: Option<K>,
    controls: Vec<Id>,
}

struct Env<'e, K: Clone + Eq + Hash> {
    ctx: Context,
    /// The app's, for what it draws in a row; rows themselves have none between them.
    spacing: Vec2,
    id: Id,
    data: &'e TreeData<K>,
    visible: Arc<Visible<K>>,
    expanded: &'e Expanded<K>,
    config: SelectionConfig,
    selection: &'e Selection<K>,
    active: Option<K>,
    focused: bool,
    ring: bool,
    /// The focus is on a control in a node.
    inside: bool,
    /// The tree or a control in it has the focus, or had it a frame ago.
    near: bool,
    /// The pointer is over a control in a node.
    on_control: bool,
    disabled: bool,
}

impl<'a, K> Tree<'a, K>
where
    K: Clone + Eq + Hash + std::fmt::Debug + Send + Sync + 'static,
{
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    fn of(label: impl Into<String>, data: &'a TreeData<K>, expanded: &'a mut Expanded<K>, value: Value<'a, K>) -> Self {
        Self {
            label: label.into(),
            data,
            expanded,
            value,
            behavior: SelectionBehavior::Toggle,
            disallow_empty: false,
            actions: false,
            disabled: false,
            keep_on_escape: false,
        }
    }

    /// A tree named `label` choosing at most one node.
    pub fn single(label: impl Into<String>, data: &'a TreeData<K>, expanded: &'a mut Expanded<K>, value: &'a mut Option<K>) -> Self {
        Self::of(label, data, expanded, Value::Single(value))
    }

    /// A tree named `label` choosing any number of nodes. Go through them with
    /// [`TreeData::items`]: closed nodes can be selected too.
    pub fn multiple(label: impl Into<String>, data: &'a TreeData<K>, expanded: &'a mut Expanded<K>, value: &'a mut Selection<K>) -> Self {
        Self::of(label, data, expanded, Value::Multiple(value))
    }

    /// A tree without selection: pressing a parent opens or closes it, pressing any other node is
    /// reported in [`TreeOutput::action`].
    pub fn action(label: impl Into<String>, data: &'a TreeData<K>, expanded: &'a mut Expanded<K>) -> Self {
        Self::of(label, data, expanded, Value::None)
    }

    /// Moving with the keyboard selects, and a plain press selects only the pressed node (file
    /// managers). Off by default, as [`crate::ListBox::follow_focus`].
    pub fn follow_focus(mut self, follow: bool) -> Self {
        self.behavior = if follow { SelectionBehavior::Replace } else { SelectionBehavior::Toggle };
        self
    }

    /// Never let the last selected node be deselected.
    pub fn disallow_empty(mut self, disallow: bool) -> Self {
        self.disallow_empty = disallow;
        self
    }

    /// Nodes have an action, parents too: Enter and a double click report it in
    /// [`TreeOutput::action`] (in a tree without selection, any press).
    pub fn actions(mut self, actions: bool) -> Self {
        self.actions = actions;
        self
    }

    /// Escape doesn't clear the selection, and is left for what is around the tree (default off).
    pub fn keep_on_escape(mut self, keep: bool) -> Self {
        self.keep_on_escape = keep;
        self
    }

    /// Disable the whole tree.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Show it in the plain look, with its name above it ([`crate::plain::list`], [`crate::plain::tree_row`]). It scrolls when
    /// there are more than eight rows.
    pub fn ui(self, ui: &mut Ui) -> TreeOutput<K> {
        let (label, width) = (self.label.clone(), crate::plain::field_width(ui));
        let node = |ui: &mut Ui, item: &Item<K>, row: &mut TreeRow<'_>| _ = crate::plain::tree_row(ui, row, &item.label);
        crate::plain::labelled(ui, &label, "", false, width, |ui| {
            crate::plain::list(ui, width, |ui| self.show_rows(ui, crate::plain::ROW, crate::plain::LIST, node))
        })
    }

    /// Lay out every node that shows with `content`.
    pub fn show(self, ui: &mut Ui, mut content: impl FnMut(&mut Ui, &Item<K>, &mut TreeRow<'_>)) -> TreeOutput<K> {
        self.run(ui, false, |ui, env, pass, mem, reveal| {
            for row in 0..env.visible.nodes.len() {
                node(ui, env, pass, row, None, &mut content);
            }
            mem.page = pass.in_view.max(1);
            if let Some(rect) = pass.active_rect.filter(|_| reveal) {
                crate::show_rect(ui, rect);
            }
        })
    }

    /// Lay out rows `row_height` high in a scroll area at most `max_height` high, only those in
    /// view, for large trees.
    pub fn show_rows(self, ui: &mut Ui, row_height: f32, max_height: f32, mut content: impl FnMut(&mut Ui, &Item<K>, &mut TreeRow<'_>)) -> TreeOutput<K> {
        self.run(ui, true, |ui, env, pass, mem, reveal| {
            let count = env.visible.nodes.len();
            let row_height = row_height.max(1.0);
            let height = max_height.min(count as f32 * row_height).max(row_height);
            // A bar that takes room takes it from the rows.
            let bar = if count as f32 * row_height > height + 0.5 { ui.spacing().scroll.allocated_width() } else { 0.0 };
            let width = (ui.available_width() - bar).max(1.0);
            mem.page = ((height / row_height) as usize).max(1);
            ui.spacing_mut().item_spacing.y = 0.0;
            // Its own height: egui would shrink it to what is left of the window or line here.
            let mut area = ScrollArea::vertical().id_salt("bisque::rows").max_height(height).auto_shrink([false, true]).min_scrolled_height(height);
            let active = env.active.as_ref().and_then(|k| env.visible.items.index_of(k));
            if let Some(row) = active.filter(|_| reveal) {
                let top = row as f32 * row_height;
                let target = if top < mem.scroll { top } else { mem.scroll.max(top + row_height - height) };
                if target != mem.scroll {
                    area = area.vertical_scroll_offset(target);
                    crate::no_bounce(ui);
                }
            }
            let out = area.show_rows(ui, row_height, count, |ui, range| {
                let place = ui.max_rect();
                let top = place.min.y - range.start as f32 * row_height;
                let rect_of = move |row: usize| {
                    Rect::from_min_size(egui::pos2(place.min.x, top + row as f32 * row_height), Vec2::new(width.min(place.width()), row_height))
                };
                // The current node stays in the tree when it is scrolled out of view.
                let before = active.filter(|&a| a < range.start);
                let after = active.filter(|&a| a >= range.end);
                for row in before.into_iter().chain(range).chain(after) {
                    node(ui, env, pass, row, Some(&rect_of), &mut content);
                }
            });
            mem.scroll = out.state.clamped_offset().y;
            if let Some(row) = active.filter(|_| reveal) {
                let top = out.inner_rect.top() + row as f32 * row_height - mem.scroll;
                let row = Rect::from_min_size(egui::pos2(out.inner_rect.left(), top), Vec2::new(width, row_height));
                crate::reveal_outside(ui, row, out.inner_rect);
            }
        })
    }

    fn run(self, ui: &mut Ui, stacked: bool, layout: impl FnOnce(&mut Ui, &Env<'_, K>, &mut Pass<K>, &mut Mem<K>, bool)) -> TreeOutput<K> {
        let Tree { label, data, expanded, mut value, behavior, disallow_empty, actions, disabled, keep_on_escape } = self;
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::tree", &label));
        let mem_id = id.with("memory");
        let disabled = disabled || !ui.is_enabled();
        let mut mem: Mem<K> = ctx.data(|d| d.get_temp(mem_id)).unwrap_or(Mem {
            tree: machine::Tree::default(),
            focused: false,
            page: 10,
            scroll: 0.0,
            hold: false,
            dragged: false,
            inside: None,
            controls: Vec::new(),
        });
        let config = SelectionConfig { mode: value.mode(), behavior, disallow_empty };
        let mut selection = value.take();
        let props = Props { data, selection: config, page: mem.page, actions };

        let slot = crate::rove::begin_item(&ctx, disabled);
        let focusable = !disabled && slot.is_none_or(|s| s.stop);
        let sense = if focusable { Sense::focusable_noninteractive() } else { Sense::hover() };
        crate::rove::suspend(&ctx);

        let mut sum = Outcome::default();
        let mut how = PointerType::Keyboard;
        let mut keep_focus = false;
        let mut builder = UiBuilder::new().scope_id(id).sense(sense);
        if stacked {
            builder = builder.layout(crate::column(&ctx));
        }
        if disabled && ui.is_enabled() {
            builder = builder.disabled();
        }
        let inner = ui.scope_builder(builder, |ui| {
            let response = ui.response();
            crate::press::hold_focus(&response);
            if !disabled && crate::AtActions::read(&ctx, id).focus {
                response.request_focus();
            }
            // The tree's node before the items': AccessKit parents them to it.
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::Tree);
                n.set_label(label.as_str());
                n.set_size_of_set(if data.items().is_empty() { 0 } else { data.place(0).siblings });
                if config.mode == SelectionMode::Multiple {
                    n.set_multiselectable();
                }
                if disabled {
                    n.set_disabled();
                }
            });
            // A press on a control in a node is that control's.
            let on_control = mem.controls.iter().any(|c| ctx.read_response(*c).is_some_and(|r| r.contains_pointer()));
            if !on_control {
                keep_focus = pointer_focus(&response, disabled, mem.focused, &mut mem.dragged);
            }
            let focused = !disabled && ctx.memory(|m| m.has_focus(id));
            let mut reveal = mem.tree.sync(&props, expanded) && focused;
            if focused && (!mem.focused || mem.tree.active().is_none()) {
                // Back from a control in a node: at that node, whatever is selected.
                if !mem.inside.as_ref().is_some_and(|k| mem.tree.activate(&props, k)) {
                    mem.tree.focus_in(&props, &selection);
                }
                // Not for a press: the node under the pointer must not move away.
                reveal = !ctx.input(|i| i.pointer.any_down() || i.pointer.any_released());
            } else if !focused && mem.focused {
                mem.tree.focus_out();
            }
            // Tab has already moved the focus on from the tree when this runs, so ask where it was.
            let near = focused || mem.focused || mem.inside.is_some();
            mem.focused = focused;
            if focused {
                keys(&ctx, &mut mem.tree, &props, &mut selection, expanded, !keep_on_escape, &mut sum);
                reveal |= sum.reveal;
            }

            let env = Env {
                ctx: ctx.clone(),
                spacing: ui.spacing().item_spacing,
                id,
                data,
                visible: mem.tree.visible().clone(),
                expanded,
                config,
                selection: &selection,
                active: mem.tree.active().cloned(),
                focused,
                ring: focused && crate::modality::focus_visible(&ctx),
                inside: mem.inside.is_some(),
                near,
                on_control,
                disabled,
            };
            crate::hold_scroll(&ctx, &mut mem.hold, reveal);
            let mut pass = Pass {
                pressed: None,
                at_focus: None,
                set_open: None,
                active_rect: None,
                in_view: 0,
                nodes: HashSet::new(),
                groups: HashMap::new(),
                inside: None,
                controls: Vec::new(),
            };
            layout(ui, &env, &mut pass, &mut mem, reveal);
            for (parent, rect) in &pass.groups {
                crate::a11y(&ctx, group_id(id, &data.items().items()[*parent].key), |n| n.set_bounds(crate::bounds(*rect)));
            }
            let shown_active = env.active;

            note_drag(&ctx, &mut mem.dragged);
            let active_exposed = pass.active_rect.is_some() && ui.is_visible() && !ui.is_sizing_pass();
            let scrolled = |how: PointerType| how == PointerType::Touch && mem.dragged;
            let mut to_tree = false;
            if let Some(key) = pass.at_focus {
                to_tree = mem.tree.activate(&props, &key);
            }
            if let Some((key, open)) = pass.set_open.filter(|_| !mem.dragged) {
                let out = mem.tree.set_open(&props, expanded, &key, open);
                sum.toggled.extend(out.toggled);
            }
            let by_pointer = |how: PointerType| how != PointerType::Virtual;
            if let Some((key, by)) = pass.pressed.filter(|(_, by)| !scrolled(*by)) {
                let (m, double) = release(&ctx);
                let out = mem.tree.press(&props, &mut selection, expanded, &key, by, m, double && by_pointer(by));
                if out.changed || out.action.is_some() {
                    how = by;
                }
                sum.changed |= out.changed;
                sum.action = out.action.or(sum.action.take());
                sum.toggled.extend(out.toggled);
                to_tree |= !by_pointer(by);
            }
            // A control that had the focus is gone, with its node or by itself: back to the tree.
            let focus = ctx.memory(|m| m.focused());
            to_tree |= mem.inside.is_some() && focus.is_some_and(|f| mem.controls.contains(&f) && !pass.controls.contains(&f));
            crate::host::inherit_focus(&ctx, mem.controls.iter().copied().filter(|c| !pass.controls.contains(c)), id);
            mem.controls = pass.controls;
            let was = std::mem::replace(&mut mem.inside, pass.inside);
            if let Some(key) = &mem.inside {
                mem.tree.activate(&props, key);
            }
            // Escape goes back too, unless the control used it; so does Enter that ends a field.
            // egui drops the focus of a field by itself.
            if mem.inside.is_some() || (was.is_some() && focus.is_none()) {
                let enter = mem.inside.is_none() && ctx.input(|i| i.key_pressed(Key::Enter));
                if enter || ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
                    to_tree = true;
                }
            }
            if was != mem.inside {
                ctx.request_repaint();
            }
            if to_tree {
                mem.inside = mem.inside.take().or(was);
                ctx.memory_mut(|m| m.request_focus(id));
                ctx.request_repaint();
            }
            // Only a node in this frame's accessibility tree: AccessKit panics on a missing one.
            if let Some(key) = shown_active.as_ref().filter(|_| focused && active_exposed) {
                let node = node_id(id, key).accesskit_id();
                crate::a11y(&ctx, id, |n| n.set_active_descendant(node));
            }
        });

        // The scope's end checks for clicks elsewhere once more.
        if keep_focus && ctx.memory(|m| m.focused().is_none()) {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        crate::rove::resume(&ctx);
        if slot.is_some() {
            crate::rove::end_item(&ctx, crate::rove::Entry { focus: id, ids: vec![id], disabled });
        }
        let mut response = inner.response;
        let rect = response.rect;
        crate::a11y(&ctx, id, |n| n.set_bounds(crate::bounds(rect)));
        value.store(selection, sum.changed, data.items(), &config);
        if sum.changed {
            response.mark_changed();
        }
        if sum.changed || !sum.toggled.is_empty() {
            ctx.request_repaint();
        }
        let active = mem.tree.active().cloned();
        ctx.data_mut(|d| d.insert_temp(mem_id, mem));
        TreeOutput { response, changed: sum.changed.then_some(how), action: sum.action.map(|k| (k, how)), toggled: sum.toggled, active }
    }
}

fn node_id<K: Hash + std::fmt::Debug>(tree: Id, key: &K) -> Id {
    tree.with(("bisque::node", key))
}

fn group_id<K: Hash + std::fmt::Debug>(tree: Id, key: &K) -> Id {
    tree.with(("bisque::children", key))
}

/// This frame's keys, in the order they came; what the tree uses is taken out of the input.
fn keys<K>(
    ctx: &Context,
    tree: &mut machine::Tree<K>,
    props: &Props<'_, K>,
    selection: &mut Selection<K>,
    expanded: &mut Expanded<K>,
    escape: bool,
    sum: &mut Outcome<K>,
) where
    K: Clone + Eq + Hash,
{
    let rtl = crate::locale(ctx).is_rtl();
    let (mut events, now, mut held) = ctx.input(|i| (i.events.clone(), i.time, i.modifiers));
    let before = events.len();
    let mut add = |out: Outcome<K>| {
        sum.changed |= out.changed;
        sum.reveal |= out.reveal;
        sum.action = out.action.or(sum.action.take());
        sum.toggled.extend(out.toggled);
        !out.handled
    };
    events.retain(|event| match event {
        // Alt belongs to the window and the app (and AltGr types characters).
        Event::Key { key, pressed: true, repeat, modifiers: m, .. } => {
            held = *m;
            if m.alt {
                return true;
            }
            let k = match key {
                Key::Space if tree.is_searching(now) && !m.command => {
                    add(tree.type_char(props, selection, ' ', now));
                    return false;
                }
                Key::ArrowDown => TKey::List(LKey::Next),
                Key::ArrowUp => TKey::List(LKey::Prev),
                Key::ArrowRight => [TKey::Open, TKey::Close][usize::from(rtl)],
                Key::ArrowLeft => [TKey::Close, TKey::Open][usize::from(rtl)],
                Key::Home => TKey::List(LKey::Home),
                Key::End => TKey::List(LKey::End),
                Key::PageDown => TKey::List(LKey::PageDown),
                Key::PageUp => TKey::List(LKey::PageUp),
                Key::Space => TKey::List(LKey::Space),
                Key::Enter => TKey::List(LKey::Enter),
                Key::A if m.command && !m.shift => TKey::List(LKey::SelectAll),
                Key::Escape if escape => TKey::List(LKey::Escape),
                _ => return true,
            };
            if *repeat && matches!(k, TKey::List(LKey::Space | LKey::Enter | LKey::SelectAll | LKey::Escape)) {
                // Holding a key acts once; the repeats go nowhere else either.
                return false;
            }
            add(tree.key(props, selection, expanded, k, modifiers(*m)))
        }
        Event::Text(text) if !(held.ctrl || held.alt || held.command || held.mac_cmd) => {
            let mut keep = true;
            for ch in text.chars().filter(|c| *c != ' ') {
                let out = if ch == '*' && !tree.is_searching(now) {
                    tree.key(props, selection, expanded, TKey::OpenSiblings, modifiers(held))
                } else {
                    tree.type_char(props, selection, ch, now)
                };
                keep &= add(out);
            }
            keep
        }
        _ => true,
    });
    if events.len() != before {
        ctx.input_mut(|i| i.events = events);
    }
}

/// What a node says about itself. Also for a parent whose row isn't laid out.
fn describe<K>(env: &Env<'_, K>, pass: &mut Pass<K>, at: usize) -> Id
where
    K: Clone + Eq + Hash + std::fmt::Debug,
{
    let item = &env.data.items().items()[at];
    let Place { level, position, is_parent, .. } = env.data.place(at);
    let id = node_id(env.id, &item.key);
    let disabled = env.disabled || item.disabled;
    let open = is_parent.then(|| env.expanded.contains(&item.key));
    if !disabled {
        let request = crate::AtActions::read(&env.ctx, id);
        if request.focus {
            pass.at_focus = Some(item.key.clone());
        }
        if open.is_some_and(|open| if open { request.collapse } else { request.expand }) {
            pass.set_open = Some((item.key.clone(), open == Some(false)));
        }
    }
    let selected = env.selection.is_selected(env.data.items(), &env.config, &item.key);
    crate::a11y(&env.ctx, id, |n| {
        n.set_role(accesskit::Role::TreeItem);
        n.set_label(item.label.as_str());
        if !item.description.is_empty() {
            n.set_description(item.description.as_str());
        }
        n.set_level(level);
        n.set_position_in_set(position);
        if env.config.mode != SelectionMode::None {
            n.set_selected(selected);
        }
        if let Some(open) = open {
            n.set_expanded(open);
        }
        if disabled {
            n.set_disabled();
            return;
        }
        n.add_action(accesskit::Action::Click);
        n.add_action(accesskit::Action::Focus);
        match open {
            Some(true) => n.add_action(accesskit::Action::Collapse),
            Some(false) => n.add_action(accesskit::Action::Expand),
            None => {}
        }
    });
    pass.nodes.insert(at);
    id
}

/// The accessibility node the node at `at` goes in: its parent's group of children. A parent
/// scrolled out of view is put in the tree for it, so that levels and set sizes stay right.
fn group<K>(ui: &mut Ui, env: &Env<'_, K>, pass: &mut Pass<K>, at: usize, rect_of: Option<&dyn Fn(usize) -> Rect>) -> Id
where
    K: Clone + Eq + Hash + std::fmt::Debug,
{
    let items = env.data.items().items();
    let missing: Vec<usize> = env.data.ancestors(at).take_while(|a| !pass.groups.contains_key(a)).collect();
    for &a in missing.iter().rev() {
        let id = node_id(env.id, &items[a].key);
        if !pass.nodes.contains(&a) {
            let parent = env.data.place(a).parent.map_or(env.id, |p| group_id(env.id, &items[p].key));
            ui.new_child(UiBuilder::new().scope_id(id).accessibility_parent(parent));
            describe(env, pass, a);
            if !env.disabled && !items[a].disabled && crate::AtActions::read(&env.ctx, id).click {
                pass.pressed = Some((items[a].key.clone(), PointerType::Virtual));
            }
            if let Some((rect_of, row)) = rect_of.zip(env.visible.items.index_of(&items[a].key)) {
                crate::a11y(&env.ctx, id, |n| n.set_bounds(crate::bounds(rect_of(row))));
            }
        }
        let group = group_id(env.id, &items[a].key);
        ui.new_child(UiBuilder::new().scope_id(group).accessibility_parent(id));
        let size = env.data.place(at_child(env.data, a)).siblings;
        crate::a11y(&env.ctx, group, |n| {
            n.set_role(accesskit::Role::Group);
            n.set_size_of_set(size);
        });
        pass.groups.insert(a, Rect::NOTHING);
    }
    env.data.place(at).parent.map_or(env.id, |p| group_id(env.id, &items[p].key))
}

/// The first child of a node that has some.
fn at_child<K: Clone + Eq + Hash>(data: &TreeData<K>, parent: usize) -> usize {
    debug_assert!(data.place(parent).end > parent + 1);
    parent + 1
}

/// One node that shows.
fn node<K>(
    ui: &mut Ui,
    env: &Env<'_, K>,
    pass: &mut Pass<K>,
    row: usize,
    rect_of: Option<&dyn Fn(usize) -> Rect>,
    content: &mut impl FnMut(&mut Ui, &Item<K>, &mut TreeRow<'_>),
) where
    K: Clone + Eq + Hash + std::fmt::Debug,
{
    let at = env.visible.nodes[row];
    let item = &env.data.items().items()[at];
    let place = env.data.place(at);
    let id = node_id(env.id, &item.key);
    let disabled = env.disabled || item.disabled;
    let is_active = env.active.as_ref() == Some(&item.key);
    let parent = group(ui, env, pass, at, rect_of);
    let mut builder = UiBuilder::new().scope_id(id).sense(Sense::CLICK).accessibility_parent(parent);
    let rect = rect_of.map(|f| f(row));
    if let Some(rect) = rect {
        builder = builder.max_rect(rect);
    }
    if disabled && ui.is_enabled() {
        builder = builder.disabled();
    }
    let shown = ui.scope_builder(builder, |ui| {
        ui.style_mut().interaction.selectable_labels = false;
        ui.spacing_mut().item_spacing = env.spacing;
        if let Some(rect) = rect {
            ui.set_min_size(rect.size());
        }
        let response = ui.response();
        // A press on a control in it is the control's, but not a screen reader's click.
        let at_click = env.ctx.input(|i| i.has_accesskit_action_request(id, accesskit::Action::Click));
        let press = crate::press::drive(&response, PressConfig::BUTTON.disabled(disabled || (env.on_control && !at_click)));
        if let Some(how) = press.activated {
            pass.pressed = Some((item.key.clone(), how));
        }
        describe(env, pass, at);
        let mut toggle = Toggle::default();
        let open = place.is_parent.then(|| env.expanded.contains(&item.key));
        let mut look = TreeRow {
            level: place.level,
            expanded: open,
            active: is_active && env.focused,
            focus_visible: is_active && env.ring,
            entered: is_active && env.inside && !env.focused,
            selected: env.selection.is_selected(env.data.items(), &env.config, &item.key),
            hovered: crate::press::is_over(&response),
            pressed: press.is_pressed,
            disabled,
            id,
            toggle: &mut toggle,
        };
        let layer = ui.layer_id();
        let before = env.ctx.viewport(|v| v.this_pass.widgets.get_layer(layer).count());
        crate::rove::push_cell(&env.ctx, id.with("bisque::controls"), is_active && env.near);
        match rect {
            Some(rect) => crate::in_place(ui, rect, |ui| content(ui, item, &mut look)),
            None => content(ui, item, &mut look),
        }
        let entries = crate::rove::pop(&env.ctx);
        // A field isn't one of the entries, so ask egui which widgets the node has added.
        if let Some(f) = env.ctx.memory(|m| m.focused()).filter(|f| *f != env.id) {
            if env.ctx.viewport(|v| v.this_pass.widgets.get_layer(layer).skip(before).any(|w| w.id == f)) {
                pass.inside = Some(item.key.clone());
                pass.controls.push(f);
            }
        }
        pass.controls.extend(entries.into_iter().flat_map(|e| e.ids));
        // Two presses in one slow frame cancel out.
        if toggle.presses.is_some_and(|(_, times)| times % 2 == 1) {
            pass.set_open = Some((item.key.clone(), open == Some(false)));
        }
    });
    let drawn = shown.response.rect;
    crate::a11y(&env.ctx, id, |n| n.set_bounds(crate::bounds(drawn)));
    for a in env.data.ancestors(at) {
        match pass.groups.get_mut(&a) {
            Some(bounds) if !bounds.contains_rect(drawn) => *bounds = bounds.union(drawn),
            // What holds it holds it all the way up.
            _ => break,
        }
    }
    if is_active {
        pass.active_rect = Some(drawn);
    }
    if ui.clip_rect().intersects(drawn) {
        pass.in_view += 1;
    }
}
