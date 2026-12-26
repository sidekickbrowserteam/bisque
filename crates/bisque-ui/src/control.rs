//! The shared core of every single-target control (button, toggle button, switch, checkbox,
//! link, radio): one focusable, pressable region holding whatever the caller lays out, with
//! the press machine, focus holding and the painting state. Each component adds its role,
//! keys and semantics.

use bisque_core::press::PressConfig;
use bisque_core::PointerType;
use egui::{Response, Sense, Ui, UiBuilder};

use crate::press::PressResult;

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
    /// How many times this frame.
    pub times: usize,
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
    state: impl FnOnce(ControlState, PressResult) -> S,
    content: impl FnOnce(&mut Ui, &S) -> R,
) -> Shown<R> {
    let id = stable_id(ui, salt);
    show_with_id(ui, id, disabled, focusable, config, state, content)
}

/// A control's id: from its salt (label) in the parent's scope, so it doesn't change when
/// controls before it come or go (egui's `id_salt` mixes in a position counter, and a changed
/// id drops focus). A second control with the same salt in the same scope this pass gets a
/// position-based id instead, so the two never clash.
pub(crate) fn stable_id(ui: &Ui, salt: impl std::hash::Hash + std::fmt::Debug) -> egui::Id {
    let id = ui.make_persistent_id(&salt);
    let pass = ui.ctx().cumulative_pass_nr();
    let key = egui::Id::NULL.with("bisque::claimed-ids");
    let fresh = ui.ctx().data_mut(|d| {
        let (at, set) = d.get_temp_mut_or_default::<(u64, egui::IdSet)>(key);
        if *at != pass {
            *at = pass;
            set.clear();
        }
        set.insert(id)
    });
    if fresh {
        id
    } else {
        id.with(ui.next_auto_id())
    }
}

/// [`show`] with an exact id (radios: the group finds them by id).
pub(crate) fn show_with_id<S, R>(
    ui: &mut Ui,
    id: egui::Id,
    disabled: bool,
    focusable: bool,
    config: PressConfig,
    state: impl FnOnce(ControlState, PressResult) -> S,
    content: impl FnOnce(&mut Ui, &S) -> R,
) -> Shown<R> {
    let disabled = disabled || !ui.is_enabled();
    // Off, but it takes the focus: the press machine alone is disabled.
    let off = disabled || config.disabled;
    // Inside a roving scope (tabs, toolbar) only the scope's stop is in the Tab order.
    let slot = crate::rove::begin(ui.ctx(), Some(id), disabled);
    let focusable = focusable && slot.is_none_or(|s| s.stop);
    let sense = if focusable { Sense::click() } else { Sense::CLICK };
    let mut builder = UiBuilder::new().scope_id(id).sense(sense);
    // Disabled before the response is made, so egui doesn't register it for Tab focus. Inside something that is disabled
    // it is so already: egui would fade it once more.
    if disabled && ui.is_enabled() {
        builder = builder.disabled();
    }
    let mut result = PressResult::default();
    let inner = ui.scope_builder(builder, |ui| {
        // The whole control is one target: text inside must not be selectable or clickable.
        ui.style_mut().interaction.selectable_labels = false;
        let response = ui.response();
        crate::press::hold_focus(&response);
        let press = crate::press::drive(&response, config.disabled(off));
        result = press;
        let base = ControlState {
            hovered: crate::press::is_over(&response),
            pressed: press.is_pressed,
            focused: response.has_focus(),
            focus_visible: response.has_focus() && crate::modality::focus_visible(ui.ctx()),
            disabled: off,
        };
        let s = state(base, press);
        // What is inside an item of a roving scope is no item itself.
        if slot.is_some() {
            crate::rove::suspend(ui.ctx());
        }
        let r = content(ui, &s);
        if slot.is_some() {
            crate::rove::resume(ui.ctx());
        }
        r
    });
    let mut response = inner.response;
    // A screen reader may focus any item, also one that isn't the Tab stop (egui only honors
    // Focus requests for widgets registered for Tab focus).
    // (Not under a modal: `AtActions` drops requests to inert widgets.)
    if !disabled && crate::AtActions::read(&response.ctx, response.id).focus {
        response.request_focus();
    }
    // A pointer press focuses its target (React Aria usePress); the press machine only does so
    // for focusable widgets that can be pressed: not a roving item that isn't the stop, nor one
    // that is off but takes the focus.
    if (slot.is_some_and(|s| !s.stop) || config.disabled)
        && !disabled
        && crate::press::is_over(&response)
        && !crate::press::on_part(&response)
        && crate::press::primary_down_plain(&response.ctx)
    {
        response.request_focus();
    }
    if slot.is_some() {
        crate::rove::end_item(&response.ctx, crate::rove::Entry { focus: response.id, ids: vec![response.id], disabled });
    }
    let rect = response.rect;
    crate::a11y(&response.ctx, response.id, |n| {
        n.set_bounds(crate::bounds(rect));
        // egui says it only of what can take the focus: not of the items of a toolbar.
        if disabled {
            n.set_disabled();
        }
    });
    crate::reveal_focus(ui, response.id, rect);
    if result.activated.is_some() {
        response.mark_changed();
    }
    Shown { response, activated: result.activated, times: result.times, inner: inner.inner }
}
