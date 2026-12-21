//! Button: anything you lay out inside becomes one pressable, focusable control.

use bisque_core::press::PressConfig;
use bisque_core::PointerType;
use egui::{Response, Role, Sense, Ui, UiBuilder, WidgetInfo};

/// What a button looks like right now, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonState {
    /// The pointer is over it.
    pub hovered: bool,
    /// It is being pressed (pointer down over it, or Enter/Space held).
    pub pressed: bool,
    /// It has keyboard focus.
    pub focused: bool,
    /// It has focus and the user is on the keyboard or an assistive technology: show a ring.
    pub focus_visible: bool,
    /// It can't be used.
    pub disabled: bool,
}

/// What [`Button::show`] returns.
pub struct ButtonOutput<R> {
    /// The button's response (id, rect, focus).
    pub response: Response,
    /// Activated this frame, and how. Use this, not `response.clicked()`.
    pub pressed: Option<PointerType>,
    /// What your content closure returned.
    pub inner: R,
}

/// A headless button. Its accessible name is the label you give it; what it shows is up to you.
///
/// ```no_run
/// # egui::__run_test_ui(|ui| {
/// let out = bisque_ui::Button::new("Save").show(ui, |ui, state| {
///     // paint a background from `state`, then the content
///     ui.label("Save");
/// });
/// if out.pressed.is_some() { /* save */ }
/// # });
/// ```
pub struct Button {
    label: String,
    disabled: bool,
}

impl Button {
    /// A button named `label` for assistive technology.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), disabled: false }
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Lay out `content` as the button. The closure gets this frame's state.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ButtonState) -> R) -> ButtonOutput<R> {
        let builder = UiBuilder::new().id_salt(("bisque::button", &self.label)).sense(Sense::click());
        let disabled_now = self.disabled || !ui.is_enabled();
        // Disabled before the response is made, so egui doesn't register it for Tab focus.
        let builder = if disabled_now { builder.disabled() } else { builder };
        let disabled = self.disabled || !ui.is_enabled();
        let mut pressed = None;
        let inner = ui.scope_builder(builder, |ui| {
            if disabled {
                ui.disable();
            }
            // The whole control is one target: text inside must not be selectable or clickable.
            ui.style_mut().interaction.selectable_labels = false;
            let response = ui.response();
            crate::press::hold_focus(&response);
            let press = crate::press::drive(&response, PressConfig::BUTTON.disabled(disabled));
            pressed = press.activated;
            let state = ButtonState {
                hovered: crate::press::is_over(&response),
                pressed: press.is_pressed,
                focused: response.has_focus(),
                focus_visible: response.has_focus() && crate::modality::focus_visible(ui.ctx()),
                disabled,
            };
            content(ui, &state)
        });
        let response = inner.response;
        response.widget_info(|| WidgetInfo::labeled(Role::Button, !disabled, &self.label));
        ButtonOutput { response, pressed, inner: inner.inner }
    }
}
