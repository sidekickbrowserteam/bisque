//! Button: anything you lay out inside becomes one pressable, focusable control.
//!
//! A button that can't be used has two forms. [`Button::disabled`]: out of the Tab order, as
//! everywhere. [`Button::unavailable`] and [`Button::busy`]: it does nothing, but takes the focus
//! and keeps it, so a tooltip or a description can say why, and the keyboard isn't lost when
//! pressing it is what made it so (Base UI `focusableWhenDisabled`, Ariakit
//! `accessibleWhenDisabled`, React Aria `isPending`).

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
    /// It can't be used (disabled, unavailable or busy).
    pub disabled: bool,
    /// What it started isn't finished: show a spinner.
    pub busy: bool,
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
    unavailable: bool,
    busy: bool,
    description: String,
}

impl Button {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// A button named `label` for assistive technology.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), disabled: false, unavailable: false, busy: false, description: String::new() }
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// It can't be used now, but takes the focus: say why in a [`crate::Tooltip`] or the
    /// description.
    pub fn unavailable(mut self, unavailable: bool) -> Self {
        self.unavailable = unavailable;
        self
    }

    /// What it started isn't finished: it can't be pressed again, keeps the focus, and screen
    /// readers are told when this begins.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// More about it for screen readers (what it does, why it can't be used).
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = text.into();
        self
    }

    /// Show it in the plain look, with its name as its text ([`crate::plain::button`]).
    pub fn ui(self, ui: &mut Ui) -> ButtonOutput<egui::Rect> {
        let text = self.label.clone();
        crate::plain::place_button(ui, &text);
        self.show(ui, |ui, state| crate::plain::button(ui, state, text))
    }

    /// Lay out `content` as the button. The closure gets this frame's state.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ButtonState) -> R) -> ButtonOutput<R> {
        let Button { label, disabled, unavailable, busy, description } = self;
        let off = unavailable || busy;
        let state = |c: crate::ControlState, _| ButtonState {
            hovered: c.hovered,
            pressed: c.pressed,
            focused: c.focused,
            focus_visible: c.focus_visible,
            disabled: c.disabled,
            busy,
        };
        let shown = crate::control::show(ui, ("bisque::button", label.clone()), disabled, true, PressConfig::BUTTON.disabled(off), state, content);
        let response = shown.response;
        let enabled = !disabled && response.enabled();
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &label));
        if off || !description.is_empty() {
            crate::a11y(&response.ctx, response.id, |n| {
                if off {
                    n.set_disabled();
                }
                if busy {
                    n.set_busy();
                }
                if !description.is_empty() {
                    n.set_description(description.as_str());
                }
            });
        }
        // Said once, when it begins, and only to someone who is on it (React Aria).
        let key = response.id.with("bisque::busy");
        if busy != response.ctx.data(|d| d.get_temp::<bool>(key)).unwrap_or(false) {
            response.ctx.data_mut(|d| d.insert_temp(key, busy));
            if busy && response.has_focus() {
                let text = crate::locale(&response.ctx).text().busy(&label).into_owned();
                crate::host::announce(&response.ctx, text, bisque_core::announce::Politeness::Polite);
            }
        }
        ButtonOutput { response, pressed: shown.activated, presses: shown.times, inner: shown.inner }
    }
}
