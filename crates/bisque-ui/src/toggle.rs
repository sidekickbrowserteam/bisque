//! Toggle button and switch: a control that is on or off.
//!
//! - **ToggleButton:** a button with a pressed state (APG button, `aria-pressed`; React Aria
//!   `useToggleButton`, Radix Toggle). Enter and Space toggle.
//! - **Switch:** on/off (APG switch, `role=switch`; Radix and Base UI Switch). Space and Enter
//!   toggle (APG: Enter is optional; Radix and Base UI accept it).
//!
//! Both can be read-only: focusable and announced, but they don't change (React Aria
//! `isReadOnly`).

use bisque_core::press::PressConfig;
use bisque_core::PointerType;
use egui::{accesskit, Response, Ui};

use crate::control::{self, ControlState};

/// What a toggle looks like right now, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToggleState {
    /// On (pressed, checked).
    pub on: bool,
    /// Hover, press, focus, disabled.
    pub control: ControlState,
    /// Shown and focusable, but it doesn't change.
    pub read_only: bool,
}

/// What [`ToggleButton::show`] and [`Switch::show`] return.
pub struct ToggleOutput<R> {
    pub response: Response,
    /// Changed this frame, and how.
    pub toggled: Option<PointerType>,
    pub inner: R,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Button,
    Switch,
}

pub(crate) struct Toggle<'a> {
    /// Its id, when a group must find it.
    pub id: Option<egui::Id>,
    on: &'a mut bool,
    label: String,
    pub disabled: bool,
    read_only: bool,
    required: bool,
    description: String,
    kind: Kind,
}

impl<'a> Toggle<'a> {
    pub fn new(on: &'a mut bool, label: impl Into<String>, kind: Kind) -> Self {
        Self { id: None, on, label: label.into(), disabled: false, read_only: false, required: false, description: String::new(), kind }
    }

    pub(crate) fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ToggleState) -> R) -> ToggleOutput<R> {
        let Toggle { id, on, label, disabled, read_only, required, description, kind } = self;
        let salt = (if kind == Kind::Switch { "bisque::switch" } else { "bisque::toggle" }, label.clone());
        let mut toggled = None;
        let id = id.unwrap_or_else(|| control::stable_id(ui, salt));
        let shown = control::show_with_id(
            ui,
            id,
            disabled,
            true,
            PressConfig::BUTTON,
            |control, press| {
                // Two clicks in one slow frame cancel out.
                if !read_only && press.times % 2 == 1 {
                    *on = !*on;
                    toggled = press.activated;
                }
                ToggleState { on: *on, control, read_only }
            },
            content,
        );
        let response = shown.response;
        let (is_on, enabled) = (*on, !(disabled || !response.enabled()));
        crate::a11y(&response.ctx, response.id, |n| {
            n.set_role(if kind == Kind::Switch { accesskit::Role::Switch } else { accesskit::Role::Button });
            n.set_label(label.as_str());
            n.set_toggled(if is_on { accesskit::Toggled::True } else { accesskit::Toggled::False });
            if !enabled {
                n.set_disabled();
            }
            if read_only {
                n.set_read_only();
            }
            if required {
                n.set_required();
            }
            if !description.is_empty() {
                n.set_description(description.as_str());
            }
            n.add_action(accesskit::Action::Click);
            n.add_action(accesskit::Action::Focus);
        });
        ToggleOutput { response, toggled, inner: shown.inner }
    }
}

/// A button that stays pressed (`aria-pressed`), bound to a `bool`.
pub struct ToggleButton<'a>(Toggle<'a>);

impl<'a> ToggleButton<'a> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.0.label
    }

    /// A toggle button named `label`, reading and writing `pressed`.
    pub fn new(pressed: &'a mut bool, label: impl Into<String>) -> Self {
        Self(Toggle::new(pressed, label, Kind::Button))
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.0.disabled = disabled;
        self
    }
    /// Focusable and announced, but pressing it changes nothing.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.0.read_only = read_only;
        self
    }
    /// More about it for screen readers.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.0.description = text.into();
        self
    }
    /// Show it in the plain look ([`crate::plain::toggle`]).
    pub fn ui(self, ui: &mut Ui) -> ToggleOutput<egui::Rect> {
        let text = self.0.label.clone();
        crate::plain::place_button(ui, &text);
        self.show(ui, |ui, state| crate::plain::toggle(ui, state, text))
    }

    /// Lay out `content` as the button.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ToggleState) -> R) -> ToggleOutput<R> {
        self.0.show(ui, content)
    }
}

/// An on/off switch (`role=switch`), bound to a `bool`.
pub struct Switch<'a>(Toggle<'a>);

impl<'a> Switch<'a> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.0.label
    }

    /// A switch named `label`, reading and writing `on`.
    pub fn new(on: &'a mut bool, label: impl Into<String>) -> Self {
        Self(Toggle::new(on, label, Kind::Switch))
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.0.disabled = disabled;
        self
    }
    /// Focusable and announced, but pressing it changes nothing.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.0.read_only = read_only;
        self
    }
    /// It must be on (announced; validation is yours).
    pub fn required(mut self, required: bool) -> Self {
        self.0.required = required;
        self
    }
    /// Help or an error text for screen readers. Show it near the switch yourself.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.0.description = text.into();
        self
    }
    /// Show it in the plain look, with its name beside it ([`crate::plain::switch`]).
    pub fn ui(self, ui: &mut Ui) -> ToggleOutput<egui::Rect> {
        let text = self.0.label.clone();
        crate::plain::place_beside(ui, true, &text);
        self.show(ui, |ui, state| crate::plain::switch(ui, state, text))
    }

    /// Lay out `content` (track, thumb, label) as the switch.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ToggleState) -> R) -> ToggleOutput<R> {
        self.0.show(ui, content)
    }
}
