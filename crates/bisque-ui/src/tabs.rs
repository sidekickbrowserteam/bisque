//! Tabs: a tab list choosing one panel (APG tabs; React Aria `useTabList`, Radix, Base UI,
//! ariakit).
//!
//! - One Tab stop in the list: the focused tab, else the selected one, else the first enabled.
//!   Tab then goes to the panel, which is focusable by default (APG, Radix).
//! - Arrows along the orientation move (horizontal: Left/Right, swapped in RTL; vertical:
//!   Up/Down only), wrapping by default; Home/End: first/last. Ctrl/Alt/Cmd+arrow do nothing.
//! - Activation is automatic (focus selects: APG, Radix, React Aria, ariakit) or manual
//!   (Enter/Space select; Base UI's default). A screen reader moving focus never selects.
//! - A pointer selects on press (Radix); disabled tabs are skipped and inert (Radix, React Aria).
//! - No selection, or a selection that isn't a tab: the first enabled tab is selected. A
//!   selected tab that is disabled stays selected (Base UI) but isn't the Tab stop.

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
    panel_focusable: bool,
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
    panel_focusable: bool,
}

impl<'a, K: Clone + PartialEq + std::hash::Hash + std::fmt::Debug> Tabs<'a, K> {
    /// Tabs named `label`, reading and writing the selected key.
    pub fn new(label: impl Into<String>, value: &'a mut Option<K>) -> Self {
        Self { label: label.into(), value, orientation: Orientation::Horizontal, wrap: true, manual: false, panel_focusable: true }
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
    /// The panel is a Tab stop of its own (default on, APG). Turn off when its content starts
    /// with something focusable.
    pub fn panel_focusable(mut self, focusable: bool) -> Self {
        self.panel_focusable = focusable;
        self
    }

    /// Lay out the tab list: call [`TabList::tab`] for each tab.
    pub fn show(self, ui: &mut Ui, add: impl FnOnce(&mut TabList<K>, &mut Ui)) -> TabsOutput<K> {
        let Tabs { label, value, orientation, wrap, manual, panel_focusable } = self;
        let ctx = ui.ctx().clone();
        let inner = ui.scope_builder(UiBuilder::new().id_salt(("bisque::tabs", &label)).sense(Sense::hover()), |ui| {
            let id = ui.response().id;
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::TabList);
                n.set_label(label.as_str());
                if orientation == Orientation::Vertical {
                    n.set_orientation(accesskit::Orientation::Vertical);
                }
            });
            let selected_tab = value.as_ref().map(|k| id.with(("bisque::tab", k)));
            crate::rove::push(&ctx, id, orientation, |prev| selected_tab.and_then(|t| prev.iter().position(|e| e.focus == t)));
            let mut list = TabList { id, selected: value.clone(), tabs: Vec::new(), changed: None };
            add(&mut list, ui);
            let entries = crate::rove::pop(&ctx);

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
            (id, list)
        });
        let (id, list) = inner.inner;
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
        // A pointer selects on press (Radix), the primary button only, without Ctrl or Cmd.
        let pointer_down = enabled && crate::press::is_over(response) && crate::press::primary_down_plain(&response.ctx);
        if pointer_down {
            let touch = response.ctx.input(|i| i.any_touches());
            self.select(key.clone(), if touch { PointerType::Touch } else { PointerType::Mouse });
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
        let sense = if self.panel_focusable { Sense::focusable_noninteractive() } else { Sense::hover() };
        let inner = ui.scope_builder(UiBuilder::new().scope_id(panel_id).sense(sense), |ui| {
            let pid = ui.response().id;
            crate::a11y(ui.ctx(), pid, |n| {
                n.set_role(accesskit::Role::TabPanel);
                n.push_labelled_by(tab.accesskit_id());
            });
            (pid, content(ui, key))
        });
        let (pid, r) = inner.inner;
        let rect = inner.response.rect;
        crate::a11y(ui.ctx(), pid, |n| n.set_bounds(crate::bounds(rect)));
        crate::reveal_focus(ui, pid, rect);
        crate::a11y(ui.ctx(), tab, |n| n.push_controlled(pid.accesskit_id()));
        Some(r)
    }
}
