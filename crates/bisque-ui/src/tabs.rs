//! Tabs: a tab list choosing one panel (APG tabs; React Aria `useTabList`, Radix, Base UI,
//! ariakit).
//!
//! - One Tab stop in the list: the focused tab, else the selected one, else the first enabled.
//!   Tab then goes to the panel, or to what is in it: the panel takes the focus only when
//!   nothing inside can (React Aria, Ariakit).
//! - Arrows along the orientation move (horizontal: Left/Right, swapped in RTL; vertical:
//!   Up/Down only), wrapping by default; Home/End: first/last. Ctrl/Alt/Cmd+arrow do nothing.
//! - Activation is automatic (focus selects: APG, Radix, React Aria, ariakit) or manual
//!   (Enter/Space select; Base UI's default). A screen reader moving focus never selects.
//! - A pointer selects on press (Radix); disabled tabs are skipped and inert (Radix, React Aria).
//! - No selection, or a selection that isn't a tab: the first enabled tab is selected. A
//!   selected tab that is disabled stays selected (Base UI) but isn't the Tab stop.
//! - When the focused tab goes (it was closed), the next one takes the focus, or the one before
//!   the last, and the selection too if it had that (Ariakit).
//! - A press on something inside a tab that takes clicks (a close mark) leaves the tab alone.

use bisque_core::navigation::Wrap;
use bisque_core::press::PressConfig;
use bisque_core::roving::{Orientation, Roving};
use bisque_core::PointerType;
use egui::{accesskit, Id, Response, Sense, Ui, UiBuilder};

use crate::control::{self, ControlState};

/// What a tab looks like right now, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TabState {
    /// It is the selected tab.
    pub selected: bool,
    /// Hover, press, focus, disabled.
    pub control: ControlState,
}

/// A headless tab list bound to the selected key.
pub struct Tabs<'a, K> {
    label: String,
    value: &'a mut Option<K>,
    orientation: Orientation,
    wrap: bool,
    manual: bool,
    panel_focusable: Option<bool>,
}

/// Adds tabs inside [`Tabs::show`].
pub struct TabList<K> {
    id: Id,
    selected: Option<K>,
    tabs: Vec<(K, Id, bool)>,
    changed: Option<(K, PointerType)>,
}

/// What [`Tabs::show`] returns. Draw the selected panel with [`TabsOutput::panel`].
pub struct TabsOutput<K> {
    /// The tab list's response.
    pub response: Response,
    /// The selected tab.
    pub selected: Option<K>,
    /// The selection changed this frame, to this tab, and how.
    pub changed: Option<(K, PointerType)>,
    id: Id,
    tab_of_selected: Option<Id>,
    panel_focusable: Option<bool>,
}

impl<'a, K: Clone + PartialEq + std::hash::Hash + std::fmt::Debug> Tabs<'a, K> {
    /// Are they in a row, for a look that lays them out?
    pub fn is_horizontal(&self) -> bool {
        self.orientation == Orientation::Horizontal
    }

    /// Tabs named `label`, reading and writing the selected key.
    pub fn new(label: impl Into<String>, value: &'a mut Option<K>) -> Self {
        Self { label: label.into(), value, orientation: Orientation::Horizontal, wrap: true, manual: false, panel_focusable: None }
    }
    /// Horizontal (Left/Right) or vertical (Up/Down).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }
    /// Go round at the ends (default on).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }
    /// Arrows only move focus; Enter or Space selects.
    pub fn manual(mut self, manual: bool) -> Self {
        self.manual = manual;
        self
    }
    /// Is the panel a Tab stop of its own? By default only when nothing inside it can take the
    /// focus. Turn it on for a long text with a control far below (APG).
    pub fn panel_focusable(mut self, focusable: bool) -> Self {
        self.panel_focusable = Some(focusable);
        self
    }

    /// Show the tabs in the plain look ([`crate::plain::tab`]), in a row or one below the other as their orientation
    /// says. Then call [`TabsOutput::panel`].
    pub fn ui(self, ui: &mut Ui, tabs: &[crate::Item<K>]) -> TabsOutput<K> {
        let row = self.orientation == Orientation::Horizontal;
        let show = |ui: &mut Ui| {
            self.show(ui, |list, ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                for t in tabs {
                    if row {
                        crate::plain::place_button(ui, &t.label);
                    }
                    list.tab(ui, t.key.clone(), t.label.as_str(), t.disabled, |ui, state| {
                        crate::plain::tab(ui, state, t.label.as_str());
                    });
                }
            })
        };
        let out = if row { ui.horizontal_wrapped(show).inner } else { ui.vertical(show).inner };
        // What is on the tab is not part of the row.
        ui.add_space(8.0);
        out
    }

    /// Lay out the tab list: call [`TabList::tab`] for each tab.
    pub fn show(self, ui: &mut Ui, add: impl FnOnce(&mut TabList<K>, &mut Ui)) -> TabsOutput<K> {
        let Tabs { label, value, orientation, wrap, manual, panel_focusable } = self;
        let ctx = ui.ctx().clone();
        // By name, not by place: what appears above must not take the focus from a tab.
        let id = control::stable_id(ui, ("bisque::tabs", &label));
        let before = crate::rove::previous(&ctx, id);
        let was_focused = ctx.memory(|m| m.focused());
        let pending: Option<(Id, PointerType)> = ctx.data(|d| d.get_temp(id.with("pending")));
        ctx.data_mut(|d| d.remove::<(Id, PointerType)>(id.with("pending")));
        let inner = ui.scope_builder(UiBuilder::new().scope_id(id).sense(Sense::hover()), |ui| {
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::TabList);
                n.set_label(label.as_str());
                if orientation == Orientation::Vertical {
                    n.set_orientation(accesskit::Orientation::Vertical);
                }
            });
            let selected_tab = value.as_ref().map(|k| id.with(("bisque::tab", k)));
            crate::rove::push(&ctx, id, orientation, |prev| selected_tab.and_then(|t| prev.iter().position(|e| e.focus == t)));
            if let Some(t) = selected_tab {
                crate::rove::prefer(&ctx, t);
            }
            let mut list = TabList { id, selected: value.clone(), tabs: Vec::new(), changed: None };
            add(&mut list, ui);
            let entries = crate::rove::pop(&ctx);
            if before.is_empty() && !entries.is_empty() {
                // Is the selected tab there, and enabled? Else another is the Tab stop next frame.
                ctx.request_repaint();
            }

            // A press on a tab while the focus is in the panel: what is being typed there counts
            // first (it is taken over when the focus leaves), so the panel stays for this frame.
            let elsewhere = was_focused.is_some_and(|f| !list.tabs.iter().any(|(_, t, _)| *t == f));
            if let Some((k, how)) = list.changed.clone().filter(|c| elsewhere && c.1 != PointerType::Virtual) {
                ctx.data_mut(|d| d.insert_temp(id.with("pending"), (id.with(("bisque::tab", &k)), how)));
                (list.selected, list.changed) = (value.clone(), None);
                ctx.request_repaint();
            } else if let Some((tab, how)) = pending {
                if let Some(k) = list.tabs.iter().find(|(_, tid, disabled)| *tid == tab && !disabled).map(|(k, _, _)| k.clone()) {
                    list.select(k, how);
                }
            }

            if let Some(t) = crate::rove::heir(&ctx, &before, &entries) {
                let (target, gone) = (entries[t].focus, was_focused);
                ctx.memory_mut(|m| m.request_focus(target));
                if selected_tab == gone {
                    list.selected = list.tabs.iter().find(|(_, tid, _)| *tid == target).map(|(k, _, _)| k.clone());
                }
            }
            crate::rove::leave_heirs(&ctx, &before, &entries);
            // The selected one is gone, and a popup opened from it has the focus: as if it had it itself.
            let gone = before.iter().position(|e| Some(e.focus) == selected_tab && !entries.iter().any(|n| n.focus == e.focus));
            if let Some(t) = gone.filter(|&g| crate::host::has_popup(&ctx, before[g].focus)).and_then(|g| crate::rove::neighbour(&before, g, &entries)) {
                list.selected = list.tabs.iter().find(|(_, tid, _)| *tid == entries[t].focus).map(|(k, _, _)| k.clone());
            }

            let rover = Roving { orientation, wrap: if wrap { Wrap::Wrap } else { Wrap::Stop }, direction: crate::locale(&ctx).dir() };
            if let Some(t) = crate::rove::navigate(&ctx, &entries, rover) {
                let target = entries[t].focus;
                ctx.memory_mut(|m| m.request_focus(target));
                if !manual {
                    if let Some((k, _, _)) = list.tabs.iter().find(|(_, tid, _)| *tid == target) {
                        list.select(k.clone(), PointerType::Keyboard);
                    }
                }
            }
            // Nothing (valid) selected: the first enabled tab.
            if !list.tabs.iter().any(|(k, _, _)| list.selected.as_ref() == Some(k)) {
                // Not a user's choice: the value is set, but not reported as a change.
                if let Some((k, _, _)) = list.tabs.iter().find(|(_, _, d)| !d) {
                    list.selected = Some(k.clone());
                } else {
                    list.selected = None;
                }
            }
            crate::a11y(&ctx, id, |n| n.set_size_of_set(list.tabs.len()));
            for (i, (k, tid, _)) in list.tabs.iter().enumerate() {
                let sel = list.selected.as_ref() == Some(k);
                crate::a11y(&ctx, *tid, |n| {
                    n.set_position_in_set(i);
                    n.set_selected(sel);
                });
            }
            list
        });
        let list = inner.inner;
        let response = inner.response;
        let rect = response.rect;
        crate::a11y(&ctx, id, |n| n.set_bounds(crate::bounds(rect)));
        if *value != list.selected {
            *value = list.selected.clone();
        }
        let tab_of_selected = list.selected.as_ref().map(|k| id.with(("bisque::tab", k)));
        TabsOutput { response, selected: list.selected, changed: list.changed, id, tab_of_selected, panel_focusable }
    }
}

impl<K: Clone + PartialEq + std::hash::Hash + std::fmt::Debug> TabList<K> {
    fn select(&mut self, key: K, how: PointerType) {
        if self.selected.as_ref() != Some(&key) {
            self.selected = Some(key.clone());
            self.changed = Some((key, how));
        }
    }

    /// One tab: `key` identifies it, `label` names it, `content` draws it.
    pub fn tab<R>(&mut self, ui: &mut Ui, key: K, label: impl Into<String>, disabled: bool, content: impl FnOnce(&mut Ui, &TabState) -> R) -> R {
        let id = self.id.with(("bisque::tab", &key));
        let selected = self.selected.as_ref() == Some(&key);
        let label = label.into();
        let shown = control::show_with_id(ui, id, disabled, true, PressConfig::BUTTON, |c, _| TabState { selected, control: c }, content);
        let response = &shown.response;
        let enabled = !disabled && response.enabled();
        // A mouse selects on press (Radix), the primary button only, without Ctrl or Cmd. A finger when it is lifted: it
        // may be about to scroll.
        let touch = response.ctx.input(|i| i.any_touches());
        let pointer_down =
            enabled && !touch && crate::press::is_over(response) && !crate::press::on_part(response) && crate::press::primary_down_plain(&response.ctx);
        if pointer_down {
            self.select(key.clone(), PointerType::Mouse);
        } else if let Some(how) = shown.activated.filter(|_| enabled) {
            self.select(key.clone(), how);
        }
        crate::a11y(&response.ctx, id, |n| {
            n.set_role(accesskit::Role::Tab);
            n.set_label(label.as_str());
            if !enabled {
                n.set_disabled();
            }
            n.add_action(accesskit::Action::Click);
            n.add_action(accesskit::Action::Focus);
        });
        self.tabs.push((key, id, disabled));
        shown.inner
    }
}

impl<K: Clone + PartialEq + std::hash::Hash + std::fmt::Debug> TabsOutput<K> {
    /// Draw the selected tab's panel (`content` gets the selected key). Nothing when no tab is
    /// selected. The tab then `controls` the panel; the panel is labelled by its tab.
    pub fn panel<R>(&self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &K) -> R) -> Option<R> {
        let key = self.selected.as_ref()?;
        let tab = self.tab_of_selected?;
        let panel_id = self.id.with(("bisque::tabpanel", key));
        // Something in it that takes the focus, last frame? It keeps a focus it has.
        let ctx = ui.ctx().clone();
        let layer = ui.layer_id();
        let count = || ctx.viewport(|v| v.this_pass.widgets.get_layer(layer).filter(|w| w.enabled && w.sense.is_focusable()).count());
        let has_stop: Option<bool> = ctx.data(|d| d.get_temp(panel_id.with("has-stop")));
        let focusable = self.panel_focusable.unwrap_or(has_stop == Some(false) || ctx.memory(|m| m.has_focus(panel_id)));
        let sense = if focusable { Sense::focusable_noninteractive() } else { Sense::hover() };
        let inner = ui.scope_builder(UiBuilder::new().scope_id(panel_id).sense(sense), |ui| {
            let pid = ui.response().id;
            crate::a11y(ui.ctx(), pid, |n| {
                n.set_role(accesskit::Role::TabPanel);
                n.push_labelled_by(tab.accesskit_id());
            });
            let before = count();
            let r = content(ui, key);
            (pid, r, count() > before)
        });
        let (pid, r, stop) = inner.inner;
        if has_stop != Some(stop) {
            ctx.data_mut(|d| d.insert_temp(panel_id.with("has-stop"), stop));
            ctx.request_repaint();
        }
        let rect = inner.response.rect;
        crate::a11y(ui.ctx(), pid, |n| n.set_bounds(crate::bounds(rect)));
        crate::reveal_focus(ui, pid, rect);
        crate::a11y(ui.ctx(), tab, |n| n.push_controlled(pid.accesskit_id()));
        Some(r)
    }
}
