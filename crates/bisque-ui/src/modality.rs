//! The app-wide input modality (keyboard / pointer / assistive technology), read from egui input.
//!
//! One tracker per `egui::Context`, updated once per pass from that pass's events.
//! Components ask [`focus_visible`] whether a focused part should show its focus ring.

use bisque_core::{Modality, ModalityTracker};
use egui::{Context, Event, Id};

#[derive(Clone, Copy, Default)]
struct Stored {
    pass: Option<u64>,
    tracker: ModalityTracker,
}

fn key() -> Id {
    Id::unique("bisque::modality")
}

fn tracker(ctx: &Context) -> ModalityTracker {
    let pass = ctx.cumulative_pass_nr();
    let mut stored = ctx.data(|d| d.get_temp::<Stored>(key())).unwrap_or_default();
    if stored.pass != Some(pass) {
        ctx.input(|i| {
            for event in &i.events {
                match event {
                    Event::Key { pressed: true, modifiers, .. } => stored.tracker.key(false, modifiers.command || modifiers.ctrl || modifiers.mac_cmd),
                    Event::PointerButton { pressed: true, .. } | Event::Touch { .. } => stored.tracker.pointer(),
                    Event::AccessKitActionRequest(_) => stored.tracker.assistive(),
                    _ => {}
                }
            }
        });
        stored.pass = Some(pass);
        ctx.data_mut(|d| d.insert_temp(key(), stored));
    }
    stored.tracker
}

/// Tab was pressed, and is taken out of the input before anything else hears of it.
pub(crate) fn tab_taken(ctx: &Context) {
    let mut stored = ctx.data(|d| d.get_temp::<Stored>(key())).unwrap_or_default();
    stored.tracker.key(false, false);
    ctx.data_mut(|d| d.insert_temp(key(), stored));
}

/// The modality the user last used, if any.
pub fn current(ctx: &Context) -> Option<Modality> {
    tracker(ctx).current()
}

/// Should a focused element show its focus ring right now?
pub fn focus_visible(ctx: &Context) -> bool {
    tracker(ctx).focus_visible()
}
