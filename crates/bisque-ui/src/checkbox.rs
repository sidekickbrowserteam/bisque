//! Checkbox: two states, plus a visual "mixed" state. Only Space toggles; Enter is left alone
//! (APG checkbox; React Aria `useCheckbox`).

use bisque_core::press::PressConfig;
use bisque_core::toggle::Checked;
use bisque_core::PointerType;
use egui::{accesskit, Response, Role, Sense, Ui, UiBuilder, WidgetInfo};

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
        let builder = UiBuilder::new().id_salt(("bisque::checkbox", &self.label)).sense(Sense::click());
        let disabled_now = self.disabled || !ui.is_enabled();
        // Disabled before the response is made, so egui doesn't register it for Tab focus.
        let builder = if disabled_now { builder.disabled() } else { builder };
        let disabled = self.disabled || !ui.is_enabled();
        let mut toggled = None;
        let checked = self.checked;
        let mixed = self.mixed;
        let mut response_inner = ui.scope_builder(builder, |ui| {
            if disabled {
                ui.disable();
            }
            // The whole control is one target: text inside must not be selectable or clickable.
            ui.style_mut().interaction.selectable_labels = false;
            let response = ui.response();
            crate::press::hold_focus(&response);
            let press = crate::press::drive(&response, PressConfig::TOGGLE.disabled(disabled));
            let mut state = if mixed { Checked::Mixed } else { Checked::from(*checked) };
            if let Some(how) = press.activated {
                state = state.toggled();
                *checked = state == Checked::True;
                toggled = Some(how);
            }
            let view = CheckboxState {
                checked: state,
                hovered: crate::press::is_over(&response),
                pressed: press.is_pressed,
                focused: response.has_focus(),
                focus_visible: response.has_focus() && crate::modality::focus_visible(ui.ctx()),
                disabled,
            };
            content(ui, &view)
        });
        if toggled.is_some() {
            response_inner.response.mark_changed();
        }
        let response = response_inner.response;
        let now_mixed = mixed && toggled.is_none();
        let is_checked = *checked;
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, !disabled, is_checked, &self.label));
        if now_mixed {
            crate::a11y(&response.ctx, response.id, |n| n.set_toggled(accesskit::Toggled::Mixed));
        }
        CheckboxOutput { response, toggled, inner: response_inner.inner }
    }
}
