//! Dialog, AlertDialog and Popover: the [`Overlay`] host with the parts around it (APG dialog
//! and alertdialog; Radix Dialog/AlertDialog/Popover; Base UI; React Aria `useDialog`,
//! `useOverlayTrigger`).
//!
//! - **Trigger:** `aria-haspopup="dialog"`, `aria-expanded`, and `aria-controls` only while
//!   open. Pressing it is up to you (`open = !open` for a popover); the overlay counts it as
//!   inside, so a second press closes instead of closing and reopening.
//! - **Name and description:** a title part names the dialog (`aria-labelledby`), description
//!   parts describe it (`aria-describedby`). Without a title or label, the trigger names it
//!   (React Aria). An alert dialog needs a description: its message.
//! - **Close parts:** buttons that close it; focus goes back to where it was (the trigger).
//! - **Initial focus:** the first focusable part (Radix, Base UI); for an alert dialog, its
//!   cancel part, the least destructive choice (APG, Radix AlertDialog, Ariakit); the dialog
//!   itself when nothing inside can take focus.
//! - **Dismissal:** a dialog closes on Escape and a press outside; an alert dialog on Escape
//!   only (APG, Radix, Base UI); a popover also when focus leaves it.

use bisque_core::layer::DismissReason;
use bisque_core::position::Placement;
use egui::accesskit::{self, Role};
use egui::{Context, Id, Response, Sense, Ui, UiBuilder};

use crate::button::{Button, ButtonOutput, ButtonState};
use crate::overlay::{Overlay, OverlayState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Dialog,
    Alert,
    Popover,
}

/// What [`Dialog::show`] returns.
#[derive(Debug)]
pub struct DialogOutput<R> {
    /// The content's return value, if it was shown.
    pub inner: Option<R>,
    /// Dismissed this frame (Escape, a press outside, focus leaving); `open` is already false.
    pub dismissed: Option<DismissReason>,
    /// A close or cancel part was pressed this frame; `open` is already false.
    pub closed: bool,
}

/// The parts of an open dialog, for the content closure.
pub struct DialogParts {
    /// Open, presence, side (see [`OverlayState`]).
    pub state: OverlayState,
    content: Id,
    title: Option<(Id, String)>,
    descriptions: Vec<(Id, String)>,
    close: bool,
    cancel: Option<Id>,
}

impl DialogParts {
    /// The title: names the dialog. `text` is its accessible text; lay it out in `add`.
    pub fn title<R>(&mut self, ui: &mut Ui, text: impl Into<String>, add: impl FnOnce(&mut Ui) -> R) -> R {
        let text = text.into();
        let (id, r) = self.text_part(ui, "bisque::dialog::title", Role::Heading, &text, add);
        self.title = Some((id, text));
        r
    }

    /// A description (the message of an alert dialog). Several are all read.
    pub fn description<R>(&mut self, ui: &mut Ui, text: impl Into<String>, add: impl FnOnce(&mut Ui) -> R) -> R {
        let text = text.into();
        let salt = ("bisque::dialog::description", self.descriptions.len());
        let (id, r) = self.text_part(ui, salt, Role::Paragraph, &text, add);
        self.descriptions.push((id, text));
        r
    }

    /// A button that closes it ("Close", "Done", an icon with `label`).
    pub fn close<R>(&mut self, ui: &mut Ui, label: impl Into<String>, content: impl FnOnce(&mut Ui, &ButtonState) -> R) -> ButtonOutput<R> {
        let out = Button::new(label).show(ui, content);
        if out.pressed.is_some() {
            self.close = true;
        }
        out
    }

    /// The least destructive choice ("Cancel"): closes it, and takes focus when it opens.
    pub fn cancel<R>(&mut self, ui: &mut Ui, label: impl Into<String>, content: impl FnOnce(&mut Ui, &ButtonState) -> R) -> ButtonOutput<R> {
        let out = self.close(ui, label, content);
        self.cancel = Some(out.response.id);
        out
    }

    /// [`DialogParts::description`] in the plain look.
    pub fn text(&mut self, ui: &mut Ui, text: &str) {
        self.description(ui, text, |ui| _ = ui.label(text));
    }

    /// [`DialogParts::close`] in the plain look. True when it is pressed.
    pub fn close_button(&mut self, ui: &mut Ui, label: &str) -> bool {
        self.close(ui, label, |ui, state| crate::plain::button(ui, state, label)).pressed.is_some()
    }

    /// [`DialogParts::cancel`] in the plain look. True when it is pressed.
    pub fn cancel_button(&mut self, ui: &mut Ui, label: &str) -> bool {
        self.cancel(ui, label, |ui, state| crate::plain::button(ui, state, label)).pressed.is_some()
    }

    /// Close it from your own code (after a confirm action, a submitted form).
    pub fn request_close(&mut self) {
        self.close = true;
    }

    fn text_part<R>(&self, ui: &mut Ui, salt: impl std::hash::Hash + std::fmt::Debug, role: Role, text: &str, add: impl FnOnce(&mut Ui) -> R) -> (Id, R) {
        let id = self.content.with(salt);
        let inner = ui.scope_builder(UiBuilder::new().scope_id(id).sense(Sense::hover()), add);
        let rect = inner.response.rect;
        crate::a11y(ui.ctx(), id, |n| {
            n.set_role(role);
            n.set_label(text);
            n.set_bounds(crate::bounds(rect));
        });
        (id, inner.inner)
    }
}

/// A dialog, alert dialog or popover. See the module docs.
pub struct Dialog<'a> {
    kind: Kind,
    key: Id,
    open: &'a mut bool,
    label: Option<String>,
    trigger: Option<Response>,
    anchor: Option<(Placement, f32)>,
    modal: Option<bool>,
    animation: f32,
    initial_focus: Option<Id>,
    final_focus: Option<Id>,
    prevent: Option<Box<dyn Fn(DismissReason) -> bool + 'a>>,
}

impl<'a> Dialog<'a> {
    /// Is it a popover, for a look that makes those smaller?
    pub fn is_popover(&self) -> bool {
        self.kind == Kind::Popover
    }

    fn of(kind: Kind, id_salt: impl std::hash::Hash + std::fmt::Debug, open: &'a mut bool) -> Self {
        Self {
            kind,
            key: Id::unique(("bisque::dialog", id_salt)),
            open,
            label: None,
            trigger: None,
            anchor: None,
            modal: None,
            animation: 0.0,
            initial_focus: None,
            final_focus: None,
            prevent: None,
        }
    }

    /// A modal dialog.
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, open: &'a mut bool) -> Self {
        Self::of(Kind::Dialog, id_salt, open)
    }

    /// A modal alert dialog: a press outside doesn't close it, its cancel part takes focus.
    pub fn alert(id_salt: impl std::hash::Hash + std::fmt::Debug, open: &'a mut bool) -> Self {
        Self::of(Kind::Alert, id_salt, open)
    }

    /// A non-modal popover anchored to its trigger (below it, start-aligned, by default).
    pub fn popover(id_salt: impl std::hash::Hash + std::fmt::Debug, open: &'a mut bool) -> Self {
        Self::of(Kind::Popover, id_salt, open)
    }

    /// Its accessible name, when it has no title part.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The button that opens it: gets `haspopup`, `expanded` and `controls`; focus returns to
    /// it; a press on it isn't outside.
    pub fn trigger(mut self, trigger: &Response) -> Self {
        self.trigger = Some(trigger.clone());
        self
    }

    /// Where a popover sits against its trigger.
    pub fn placement(mut self, placement: Placement, gap: f32) -> Self {
        self.anchor = Some((placement, gap));
        self
    }

    /// Make a popover modal (traps focus, the page is inert), or a dialog non-modal.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = Some(modal);
        self
    }

    /// Animate in and out over this many seconds.
    pub fn animation(mut self, seconds: f32) -> Self {
        self.animation = seconds;
        self
    }

    /// Focus this widget when it opens (instead of the first part, or the cancel part).
    pub fn initial_focus(mut self, id: Id) -> Self {
        self.initial_focus = Some(id);
        self
    }

    /// Focus this widget when it closes (instead of the trigger).
    pub fn final_focus(mut self, id: Id) -> Self {
        self.final_focus = Some(id);
        self
    }

    /// Veto dismissals (return `true` to stay open). Close parts always close.
    pub fn prevent_dismiss(mut self, prevent: impl Fn(DismissReason) -> bool + 'a) -> Self {
        self.prevent = Some(Box::new(prevent));
        self
    }

    /// Show it in the plain look, under `title` (every frame, open or not): [`crate::plain::dialog`], or
    /// [`crate::plain::card`] for a popover. Without a title give it a [`Dialog::label`].
    pub fn ui<R>(self, ctx: &Context, title: &str, content: impl FnOnce(&mut Ui, &mut DialogParts) -> R) -> DialogOutput<R> {
        let small = self.kind == Kind::Popover;
        self.show(ctx, |ui, parts| {
            let inside = |ui: &mut Ui| {
                if !title.is_empty() {
                    parts.title(ui, title, |ui| crate::plain::title(ui, title));
                }
                content(ui, parts)
            };
            if small {
                crate::plain::card(ui, inside)
            } else {
                crate::plain::dialog(ui, inside)
            }
        })
    }

    /// Show it (every frame, open or not).
    pub fn show<R>(self, ctx: &Context, content: impl FnOnce(&mut Ui, &mut DialogParts) -> R) -> DialogOutput<R> {
        let Self { kind, key, open, label, trigger, anchor, modal, animation, initial_focus, final_focus, prevent } = self;
        // A screen reader's Expand or Collapse on the trigger (Windows offers no Invoke on
        // something that expands, so the button's own press never sees it).
        let trigger_enabled = trigger.as_ref().is_some_and(|t| t.enabled());
        if trigger.as_ref().is_some_and(|t| trigger_enabled && crate::expand_requested(ctx, t.id, *open)) {
            *open = !*open;
        }
        let cancel_key = key.with("cancel");
        let remembered_cancel: Option<Id> = ctx.data(|d| d.get_temp(cancel_key));
        let mut overlay = match kind {
            Kind::Dialog => Overlay::dialog(key, &mut *open),
            Kind::Alert => Overlay::alert_dialog(key, &mut *open),
            Kind::Popover => Overlay::popover(key, &mut *open),
        };
        match modal {
            Some(true) if kind == Kind::Popover => {
                overlay = overlay
                    .layer(bisque_core::layer::LayerConfig { modal: true, focus_outside: false, ..bisque_core::layer::LayerConfig::POPUP })
                    .focus(bisque_core::focus_scope::FocusScopeConfig::MODAL);
            }
            Some(false) if kind != Kind::Popover => {
                overlay = overlay
                    .layer(bisque_core::layer::LayerConfig { modal: false, ..bisque_core::layer::LayerConfig::DIALOG })
                    .focus(bisque_core::focus_scope::FocusScopeConfig::POPUP);
            }
            _ => {}
        }
        if let Some(l) = &label {
            overlay = overlay.label(l.clone());
        }
        if let Some(t) = &trigger {
            overlay = overlay.trigger(t);
            // By what it is, not by whether it is modal now: that may change while it is open.
            let anchor = anchor.or((kind == Kind::Popover).then_some((Placement::BOTTOM_START, 4.0)));
            overlay = match anchor {
                Some((placement, gap)) => overlay.anchor(t.rect, placement, gap),
                None => overlay.centered(),
            };
        }
        if let Some(f) = initial_focus.or(remembered_cancel) {
            overlay = overlay.initial_focus(f);
        }
        if let Some(f) = final_focus {
            overlay = overlay.final_focus(f);
        }
        if let Some(p) = prevent {
            overlay = overlay.prevent_dismiss(p);
        }
        let out = overlay.scrolls(true).animation(animation).show(ctx, |ui, state| {
            let mut parts = DialogParts { state: *state, content: ui.unique_id(), title: None, descriptions: Vec::new(), close: false, cancel: None };
            let r = content(ui, &mut parts);
            (r, parts)
        });

        let mut closed = false;
        let inner = out.inner.map(|(r, parts)| {
            let named = parts.title.is_some() || label.is_some();
            crate::a11y(ctx, parts.content, |n| {
                if let Some((id, text)) = &parts.title {
                    n.push_labelled_by(id.accesskit_id());
                    if label.is_none() {
                        n.set_label(text.as_str());
                    }
                }
                if !named {
                    if let Some(t) = &trigger {
                        n.push_labelled_by(t.id.accesskit_id());
                    }
                }
                for (id, _) in &parts.descriptions {
                    n.push_described_by(id.accesskit_id());
                }
                if !parts.descriptions.is_empty() {
                    n.set_description(parts.descriptions.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(" "));
                }
            });
            ctx.data_mut(|d| match parts.cancel {
                Some(c) => {
                    d.insert_temp(cancel_key, c);
                }
                None => d.remove::<Id>(cancel_key),
            });
            if parts.close && *open {
                *open = false;
                closed = true;
                ctx.request_repaint();
            }
            r
        });

        if let Some(t) = &trigger {
            let is_open = *open;
            let controls = out.node_id.filter(|_| is_open);
            crate::a11y(ctx, t.id, |n| {
                n.set_has_popup(accesskit::HasPopup::Dialog);
                crate::write_expanded(n, is_open, trigger_enabled);
                if let Some(c) = controls {
                    n.push_controlled(c.accesskit_id());
                }
            });
        }
        DialogOutput { inner, dismissed: out.dismissed, closed }
    }
}
