//! Disclosure and Accordion: a button that shows and hides a panel (APG disclosure and
//! accordion; React Aria `useDisclosure`, Radix Collapsible/Accordion, Base UI).
//!
//! Draw the trigger, then the panel through the handle it returns: the panel exists only while
//! open (Radix, Base UI), and the trigger `controls` it only then, so the relation never points
//! at nothing (0014). Enter and Space toggle on release; holding them toggles once.
//!
//! When a panel closes while the focus is in it, the header takes the focus; closed by a press, the
//! panel stays for one more frame, so what was being typed in it counts (fields take it over when
//! the focus leaves).
//!
//! The accordion has no arrow keys between headers: APG removed them, Base UI deprecated
//! them, React Aria never had them. Tab moves between headers and open panels.

use bisque_core::press::PressConfig;
use bisque_core::PointerType;
use egui::{accesskit, Context, Id, Response, Sense, Ui, UiBuilder};

use crate::control::{self, ControlState};

/// What a disclosure trigger looks like right now, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DisclosureState {
    /// The panel is shown.
    pub open: bool,
    /// Hover, press, focus, disabled.
    pub control: ControlState,
}

/// A trigger that was drawn; draw its panel with [`Trigger::panel`].
pub struct Trigger {
    /// The trigger's response.
    pub response: Response,
    /// Open now.
    pub open: bool,
    /// Toggled this frame, and how.
    pub toggled: Option<PointerType>,
    trigger: Id,
    scope: Id,
    panel_role: accesskit::Role,
}

/// The focus is in a panel: of which trigger.
#[derive(Clone, Copy)]
struct Held {
    focus: Id,
    trigger: Id,
}

impl Held {
    fn key(scope: Id) -> Id {
        scope.with("bisque::panel-focus")
    }
    /// The focus is still where the last frame of the panels of `scope` had it.
    fn read(ctx: &Context, scope: Id) -> Option<Self> {
        let held: Self = ctx.data(|d| d.get_temp(Self::key(scope)))?;
        ctx.memory(|m| m.has_focus(held.focus)).then_some(held)
    }
}

impl Trigger {
    /// Draw the panel if open (nothing otherwise). It's labelled by the trigger, and the
    /// trigger then `controls` it.
    pub fn panel<R>(&self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        if !self.open {
            return None;
        }
        let (trigger, role) = (self.trigger, self.panel_role);
        let ctx = ui.ctx().clone();
        // Drawn this frame already, so not something in the panel?
        let drawn = |id: Id| ctx.viewport(|v| v.this_pass.widgets.contains(id));
        let outside = ctx.memory(|m| m.focused()).filter(|f| drawn(*f));
        let inner = ui.scope_builder(UiBuilder::new().scope_id(trigger.with("bisque::panel")).sense(Sense::hover()), |ui| {
            let pid = ui.response().id;
            crate::a11y(ui.ctx(), pid, |n| {
                n.set_role(role);
                n.push_labelled_by(trigger.accesskit_id());
            });
            (pid, content(ui))
        });
        let (pid, r) = inner.inner;
        let rect = inner.response.rect;
        crate::a11y(ui.ctx(), pid, |n| n.set_bounds(crate::bounds(rect)));
        crate::a11y(ui.ctx(), trigger, |n| n.push_controlled(pid.accesskit_id()));
        let focus = ctx.memory(|m| m.focused()).filter(|f| Some(*f) != outside && drawn(*f));
        ctx.data_mut(|d| {
            let key = Held::key(self.scope);
            if let Some(focus) = focus {
                d.insert_temp(key, Held { focus, trigger });
            } else if d.get_temp::<Held>(key).is_some_and(|h| h.trigger == trigger) {
                d.remove::<Held>(key);
            }
        });
        Some(r)
    }
}

/// Draw a trigger, optionally inside a heading of `level`. `can_close`: pressing an open
/// trigger closes it (false for the open item of a non-collapsible accordion, which is then
/// announced as disabled while staying focusable, APG).
#[allow(clippy::too_many_arguments)]
fn trigger(
    ui: &mut Ui,
    scope: Id,
    id: Id,
    label: &str,
    open: &mut bool,
    disabled: bool,
    can_close: bool,
    heading: Option<usize>,
    panel_role: accesskit::Role,
    content: impl FnOnce(&mut Ui, &DisclosureState),
) -> Trigger {
    let ctx = ui.ctx().clone();
    let held = Held::read(&ctx, scope);
    let enabled = !disabled && ui.is_enabled();
    if enabled && !*open && held.is_some_and(|h| h.trigger == id) {
        // The app closed it, or opened another one.
        ctx.memory_mut(|m| m.request_focus(id));
    }
    let pending_key = id.with("bisque::pending");
    let pending: Option<(bool, PointerType)> = ctx.data_mut(|d| d.remove_temp(pending_key));
    let mut toggled = None;
    let draw = |ui: &mut Ui| {
        let shown = control::show_with_id(
            ui,
            id,
            disabled,
            true,
            PressConfig::BUTTON,
            |c, press| {
                let before = *open;
                for _ in 0..press.times {
                    *open = !*open || !can_close;
                }
                toggled = press.activated.filter(|_| *open != before);
                DisclosureState { open: *open, control: c }
            },
            content,
        );
        let enabled = !disabled && shown.response.enabled();
        // A screen reader's Expand/Collapse (UIA ExpandCollapse pattern, AT-SPI) toggles too.
        let at = crate::AtActions::read(ui.ctx(), id);
        if enabled && toggled.is_none() && ((at.expand && !*open) || (at.collapse && *open && can_close)) {
            *open = !*open;
            toggled = Some(PointerType::Virtual);
        }
        if let Some(how) = toggled.filter(|_| held.is_some()) {
            // First the focus leaves the panel, then it closes.
            ctx.data_mut(|d| d.insert_temp(pending_key, (*open, how)));
            (*open, toggled) = (!*open, None);
            ctx.memory_mut(|m| m.request_focus(id));
            ctx.request_repaint();
        } else if let Some((to, how)) = pending.filter(|p| enabled && toggled.is_none() && p.0 != *open) {
            (*open, toggled) = (to, Some(how));
        }
        let (is_open, locked) = (*open, *open && !can_close);
        crate::a11y(ui.ctx(), id, |n| {
            n.set_role(accesskit::Role::Button);
            n.set_label(label);
            n.set_expanded(is_open);
            if !enabled || locked {
                n.set_disabled();
            }
            n.add_action(accesskit::Action::Click);
            n.add_action(accesskit::Action::Focus);
            if enabled && !is_open {
                n.add_action(accesskit::Action::Expand);
            }
            if enabled && is_open && !locked {
                n.add_action(accesskit::Action::Collapse);
            }
        });
        shown.response
    };
    let response = match heading {
        Some(level) => {
            let inner = ui.scope_builder(UiBuilder::new().scope_id(id.with("bisque::heading")).sense(Sense::hover()), |ui| {
                let hid = ui.response().id;
                crate::a11y(ui.ctx(), hid, |n| {
                    n.set_role(accesskit::Role::Heading);
                    // AccessKit counts from 0, headings from 1.
                    n.set_level(level.saturating_sub(1));
                });
                (hid, draw(ui))
            });
            let rect = inner.response.rect;
            crate::a11y(ui.ctx(), inner.inner.0, |n| n.set_bounds(crate::bounds(rect)));
            inner.inner.1
        }
        None => draw(ui),
    };
    Trigger { response, open: *open, toggled, trigger: id, scope, panel_role }
}

/// A headless disclosure bound to a `bool`.
pub struct Disclosure<'a> {
    label: String,
    open: &'a mut bool,
    disabled: bool,
    heading: Option<usize>,
    description: String,
}

impl<'a> Disclosure<'a> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// A disclosure whose trigger is named `label`, reading and writing `open`.
    pub fn new(label: impl Into<String>, open: &'a mut bool) -> Self {
        Self { label: label.into(), open, disabled: false, heading: None, description: String::new() }
    }
    /// Disable the trigger (an open panel stays shown, React Aria).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Say more about it than its name does.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }
    /// Put the trigger in a heading of this level (1–6).
    pub fn heading(mut self, level: usize) -> Self {
        self.heading = Some(level.clamp(1, 6));
        self
    }
    /// Show it in the plain look ([`crate::plain::disclosure`]), and `panel` below it while it is open.
    pub fn ui<R>(self, ui: &mut Ui, panel: impl FnOnce(&mut Ui) -> R) -> (Trigger, Option<R>) {
        let text = self.label.clone();
        let trigger = self.trigger(ui, |ui, state| _ = crate::plain::disclosure(ui, state, text));
        let inner = trigger.panel(ui, |ui| crate::plain::below(ui, panel));
        (trigger, inner)
    }
    /// Draw the trigger; then call [`Trigger::panel`].
    pub fn trigger(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &DisclosureState)) -> Trigger {
        let id = control::stable_id(ui, ("bisque::disclosure", &self.label));
        let t = trigger(ui, id, id, &self.label, self.open, self.disabled, true, self.heading, accesskit::Role::Group, content);
        if !self.description.is_empty() {
            crate::a11y(ui.ctx(), id, |n| n.set_description(self.description));
        }
        t
    }
}

/// A headless accordion: headers in headings, each showing a region. The value is the open
/// keys.
pub struct Accordion<'a, K> {
    label: String,
    open: &'a mut Vec<K>,
    multiple: bool,
    collapsible: bool,
    disabled: bool,
    level: usize,
}

/// Adds items inside [`Accordion::show`].
pub struct AccordionItems<'a, K> {
    id: Id,
    open: &'a mut Vec<K>,
    multiple: bool,
    collapsible: bool,
    disabled: bool,
    level: usize,
    headers: Vec<crate::rove::Entry>,
    /// Changed this frame: the item and whether it opened.
    pub changed: Option<(K, bool, PointerType)>,
}

impl<'a, K: Clone + PartialEq + std::hash::Hash + std::fmt::Debug> Accordion<'a, K> {
    /// An accordion named `label` (for your reference; it isn't a landmark), reading and
    /// writing the open keys.
    pub fn new(label: impl Into<String>, open: &'a mut Vec<K>) -> Self {
        Self { label: label.into(), open, multiple: false, collapsible: true, disabled: false, level: 3 }
    }
    /// Several items may be open (default: one at a time).
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }
    /// In single mode, the open item can be closed (default on, React Aria; Radix's default
    /// is off). Off: the open header is announced as disabled and pressing it does nothing.
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }
    /// Disable every item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// The heading level of the headers (default 3, APG).
    pub fn heading_level(mut self, level: usize) -> Self {
        self.level = level.clamp(1, 6);
        self
    }
    /// Show `items` in the plain look ([`crate::plain::disclosure`]), and `panel` below each that is open. The item that
    /// was opened or closed this frame, and how.
    pub fn ui(self, ui: &mut Ui, items: &[crate::Item<K>], mut panel: impl FnMut(&mut Ui, &K)) -> Option<(K, bool, PointerType)> {
        let show = |all: &mut AccordionItems<'_, K>, ui: &mut Ui| {
            for (i, it) in items.iter().enumerate() {
                if i > 0 {
                    crate::Separator::new().decorative(true).ui(ui);
                }
                let trigger = all.item(ui, it.key.clone(), it.label.as_str(), it.disabled, |ui, state| {
                    crate::plain::disclosure(ui, state, it.label.as_str());
                });
                trigger.panel(ui, |ui| crate::plain::below(ui, |ui| panel(ui, &it.key)));
            }
        };
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            self.show(ui, show).1
        })
        .inner
    }
    /// Lay out the items with [`AccordionItems::item`].
    pub fn show<R>(self, ui: &mut Ui, add: impl FnOnce(&mut AccordionItems<'_, K>, &mut Ui) -> R) -> (R, Option<(K, bool, PointerType)>) {
        let id = control::stable_id(ui, ("bisque::accordion", &self.label));
        if !self.multiple && self.open.len() > 1 {
            self.open.truncate(1);
        }
        let mut items = AccordionItems {
            id,
            open: self.open,
            multiple: self.multiple,
            collapsible: self.collapsible,
            disabled: self.disabled,
            level: self.level,
            headers: Vec::new(),
            changed: None,
        };
        let r = add(&mut items, ui);
        // A header that goes leaves the focus to the next one, or the one before.
        crate::rove::follow(ui.ctx(), id, items.headers);
        (r, items.changed)
    }
}

impl<K: Clone + PartialEq + std::hash::Hash + std::fmt::Debug> AccordionItems<'_, K> {
    /// One item's header; then call [`Trigger::panel`] on what it returns.
    pub fn item(&mut self, ui: &mut Ui, key: K, label: impl Into<String>, disabled: bool, content: impl FnOnce(&mut Ui, &DisclosureState)) -> Trigger {
        let id = self.id.with(("bisque::accordion-item", &key));
        let label = label.into();
        let mut open = self.open.contains(&key);
        let can_close = self.multiple || self.collapsible;
        let t = trigger(ui, self.id, id, &label, &mut open, self.disabled || disabled, can_close, Some(self.level), accesskit::Role::Region, content);
        self.headers.push(crate::rove::Entry { focus: id, ids: vec![id], disabled: !t.response.enabled() });
        if let Some(how) = t.toggled {
            if open {
                if !self.multiple {
                    self.open.clear();
                }
                self.open.push(key.clone());
            } else {
                self.open.retain(|k| k != &key);
            }
            self.changed = Some((key, open, how));
        }
        t
    }
}
