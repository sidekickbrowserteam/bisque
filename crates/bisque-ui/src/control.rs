//! The shared core of every single-target control (button, toggle button, switch, checkbox,
//! link, radio): one focusable, pressable region holding whatever the caller lays out, with
//! the press machine, focus holding and the painting state. Each component adds its role,
//! keys and semantics.

use bisque_core::press::PressConfig;
use bisque_core::PointerType;
use egui::{Response, Sense, Ui, UiBuilder};

/// What a control looks like right now, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ControlState {
    /// The pointer is over it.
    pub hovered: bool,
    /// It is being pressed (pointer down over it, or its key held).
    pub pressed: bool,
    /// It has keyboard focus.
    pub focused: bool,
    /// It has focus and the user is on the keyboard or an assistive technology: show a ring.
    pub focus_visible: bool,
    /// It can't be used.
    pub disabled: bool,
}

pub(crate) struct Shown<R> {
    pub response: Response,
    pub activated: Option<PointerType>,
    pub inner: R,
}

/// Lay out `content` as one control. `state` turns this frame's [`ControlState`] (and whether
/// it was activated) into the component's own painting state.
pub(crate) fn show<S, R>(
    ui: &mut Ui,
    salt: impl std::hash::Hash + std::fmt::Debug,
    disabled: bool,
    focusable: bool,
    config: PressConfig,
    state: impl FnOnce(ControlState, Option<PointerType>) -> S,
    content: impl FnOnce(&mut Ui, &S) -> R,
) -> Shown<R> {
    show_inner(ui, UiBuilder::new().id_salt(salt), disabled, focusable, config, state, content)
}

/// [`show`] with an exact id (radios: the group finds them by id).
pub(crate) fn show_with_id<S, R>(
    ui: &mut Ui,
    id: egui::Id,
    disabled: bool,
    focusable: bool,
    config: PressConfig,
    state: impl FnOnce(ControlState, Option<PointerType>) -> S,
    content: impl FnOnce(&mut Ui, &S) -> R,
) -> Shown<R> {
    show_inner(ui, UiBuilder::new().scope_id(id), disabled, focusable, config, state, content)
}

fn show_inner<S, R>(
    ui: &mut Ui,
    builder: UiBuilder,
    disabled: bool,
    focusable: bool,
    config: PressConfig,
    state: impl FnOnce(ControlState, Option<PointerType>) -> S,
    content: impl FnOnce(&mut Ui, &S) -> R,
) -> Shown<R> {
    let disabled = disabled || !ui.is_enabled();
    let sense = if focusable { Sense::click() } else { Sense::CLICK };
    let mut builder = builder.sense(sense);
    // Disabled before the response is made, so egui doesn't register it for Tab focus.
    if disabled {
        builder = builder.disabled();
    }
    let mut activated = None;
    let inner = ui.scope_builder(builder, |ui| {
        if disabled {
            ui.disable();
        }
        // The whole control is one target: text inside must not be selectable or clickable.
        ui.style_mut().interaction.selectable_labels = false;
        let response = ui.response();
        crate::press::hold_focus(&response);
        let press = crate::press::drive(&response, config.disabled(disabled));
        activated = press.activated;
        let base = ControlState {
            hovered: crate::press::is_over(&response),
            pressed: press.is_pressed,
            focused: response.has_focus(),
            focus_visible: response.has_focus() && crate::modality::focus_visible(ui.ctx()),
            disabled,
        };
        let s = state(base, activated);
        content(ui, &s)
    });
    let mut response = inner.response;
    let rect = response.rect;
    crate::a11y(&response.ctx, response.id, |n| n.set_bounds(crate::bounds(rect)));
    if activated.is_some() {
        response.mark_changed();
    }
    Shown { response, activated, inner: inner.inner }
}
