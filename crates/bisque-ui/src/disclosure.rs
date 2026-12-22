//! Disclosure and Accordion: a button that shows and hides a panel (APG disclosure and
//! accordion; React Aria `useDisclosure`, Radix Collapsible/Accordion, Base UI).
//!
//! Draw the trigger, then the panel through the handle it returns: the panel exists only while
//! open (Radix, Base UI), and the trigger `controls` it only then, so the relation never points
//! at nothing (0014). Enter and Space toggle on release; holding them toggles once.
//!
//! The accordion has no arrow keys between headers: APG removed them, Base UI deprecated
//! them, React Aria never had them. Tab moves between headers and open panels.

use bisque_core::press::PressConfig;
use bisque_core::PointerType;
use egui::{accesskit, Id, Response, Sense, Ui, UiBuilder};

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
    panel_role: accesskit::Role,
}

impl Trigger {
    /// Draw the panel if open (nothing otherwise). It's labelled by the trigger, and the
    /// trigger then `controls` it.
    pub fn panel<R>(&self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        if !self.open {
            return None;
        }
        let (trigger, role) = (self.trigger, self.panel_role);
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
        Some(r)
    }
}

/// Draw a trigger, optionally inside a heading of `level`. `can_close`: pressing an open
/// trigger closes it (false for the open item of a non-collapsible accordion, which is then
/// announced as disabled while staying focusable, APG).
#[allow(clippy::too_many_arguments)]
fn trigger(
    ui: &mut Ui,
    id: Id,
    label: &str,
    open: &mut bool,
    disabled: bool,
    can_close: bool,
    heading: Option<usize>,
    panel_role: accesskit::Role,
    content: impl FnOnce(&mut Ui, &DisclosureState),
) -> Trigger {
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
    Trigger { response, open: *open, toggled, trigger: id, panel_role }
}

/// A headless disclosure bound to a `bool`.
pub struct Disclosure<'a> {
    label: String,
    open: &'a mut bool,
    disabled: bool,
    heading: Option<usize>,
}

impl<'a> Disclosure<'a> {
    /// A disclosure whose trigger is named `label`, reading and writing `open`.
    pub fn new(label: impl Into<String>, open: &'a mut bool) -> Self {
        Self { label: label.into(), open, disabled: false, heading: None }
    }
    /// Disable the trigger (an open panel stays shown, React Aria).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Put the trigger in a heading of this level (1–6).
    pub fn heading(mut self, level: usize) -> Self {
        self.heading = Some(level.clamp(1, 6));
        self
    }
    /// Draw the trigger; then call [`Trigger::panel`].
    pub fn trigger(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &DisclosureState)) -> Trigger {
        let id = ui.make_persistent_id(("bisque::disclosure", &self.label));
        trigger(ui, id, &self.label, self.open, self.disabled, true, self.heading, accesskit::Role::Group, content)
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
    /// Lay out the items with [`AccordionItems::item`].
    pub fn show<R>(self, ui: &mut Ui, add: impl FnOnce(&mut AccordionItems<'_, K>, &mut Ui) -> R) -> (R, Option<(K, bool, PointerType)>) {
        let id = ui.make_persistent_id(("bisque::accordion", &self.label));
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
            changed: None,
        };
        let r = add(&mut items, ui);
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
        let t = trigger(ui, id, &label, &mut open, self.disabled || disabled, can_close, Some(self.level), accesskit::Role::Region, content);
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
