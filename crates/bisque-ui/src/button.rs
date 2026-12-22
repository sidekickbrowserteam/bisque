//! Button: anything you lay out inside becomes one pressable, focusable control.

use bisque_core::press::PressConfig;
use bisque_core::PointerType;
use egui::{Response, Role, Ui, WidgetInfo};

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
    /// How many times this frame: more than one only when a slow frame holds several clicks. For
    /// a button where each one counts (a stepper).
    pub presses: usize,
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
        let Button { label, disabled } = self;
        let state = |c: crate::ControlState, _| ButtonState {
            hovered: c.hovered,
            pressed: c.pressed,
            focused: c.focused,
            focus_visible: c.focus_visible,
            disabled: c.disabled,
        };
        let shown = crate::control::show(ui, ("bisque::button", label.clone()), disabled, true, PressConfig::BUTTON, state, content);
        let enabled = !disabled && shown.response.enabled();
        shown.response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &label));
        ButtonOutput { response: shown.response, pressed: shown.activated, presses: shown.times, inner: shown.inner }
    }
}
