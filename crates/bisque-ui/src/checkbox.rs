//! Checkbox: two states, plus a visual "mixed" state. Only Space toggles; Enter is left alone
//! (APG checkbox; React Aria `useCheckbox`).

use bisque_core::press::PressConfig;
use bisque_core::toggle::Checked;
use bisque_core::PointerType;
use egui::{accesskit, Response, Role, Ui, WidgetInfo};

/// What a checkbox looks like right now, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckboxState {
    /// Checked, unchecked or mixed.
    pub checked: Checked,
    /// The pointer is over it.
    pub hovered: bool,
    /// It is being pressed.
    pub pressed: bool,
    /// It has keyboard focus.
    pub focused: bool,
    /// Show a focus ring.
    pub focus_visible: bool,
    /// It can't be used.
    pub disabled: bool,
}

/// What [`Checkbox::show`] returns.
pub struct CheckboxOutput<R> {
    /// The checkbox's response.
    pub response: Response,
    /// Toggled this frame, and how.
    pub toggled: Option<PointerType>,
    /// What your content closure returned.
    pub inner: R,
}

/// A headless checkbox bound to a `bool`.
pub struct Checkbox<'a> {
    checked: &'a mut bool,
    label: String,
    mixed: bool,
    disabled: bool,
}

impl<'a> Checkbox<'a> {
    /// A checkbox named `label`, reading and writing `checked`.
    pub fn new(checked: &'a mut bool, label: impl Into<String>) -> Self {
        Self { checked, label: label.into(), mixed: false, disabled: false }
    }

    /// Show (and announce) the mixed state. Pressing it checks it; clear this flag yourself.
    pub fn mixed(mut self, mixed: bool) -> Self {
        self.mixed = mixed;
        self
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Lay out `content` as the checkbox (box and label together form one control).
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &CheckboxState) -> R) -> CheckboxOutput<R> {
        let Checkbox { checked, label, mixed, disabled } = self;
        let mut toggled = None;
        let state = |c: crate::ControlState, press: crate::press::PressResult| {
            let mut state = if mixed { Checked::Mixed } else { Checked::from(*checked) };
            let before = state;
            // Each click counts, also when a slow frame holds two.
            for _ in 0..press.times {
                state = state.toggled();
            }
            if state != before {
                *checked = state == Checked::True;
                toggled = press.activated;
            }
            CheckboxState { checked: state, hovered: c.hovered, pressed: c.pressed, focused: c.focused, focus_visible: c.focus_visible, disabled: c.disabled }
        };
        let shown = crate::control::show(ui, ("bisque::checkbox", label.clone()), disabled, true, PressConfig::TOGGLE, state, content);
        let response = shown.response;
        let enabled = !disabled && response.enabled();
        let is_checked = *checked;
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, is_checked, &label));
        if mixed && toggled.is_none() {
            crate::a11y(&response.ctx, response.id, |n| n.set_toggled(accesskit::Toggled::Mixed));
        }
        CheckboxOutput { response, toggled, inner: shown.inner }
    }
}
