//! The Back button, and the finger.

use egui::{Context, Event, Key, Pos2, TouchDeviceId, TouchId, TouchPhase};

/// Back is Escape for everything that can be closed.
pub(crate) fn back_is_escape(events: &mut [Event]) {
    for event in events {
        if let Event::Key { key, physical_key, .. } = event {
            if *key == Key::BrowserBack {
                *key = Key::Escape;
                *physical_key = None;
            }
        }
    }
}

/// After a frame: was Back pressed, and nothing wanted it? What closes on Escape takes it out of the input.
pub(crate) fn nobody_took_back(ctx: &Context) -> bool {
    ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Key { key: Key::Escape, pressed: true, repeat: false, .. })))
}

/// For the first frame. egui only lets a page be dragged by a finger once it has seen one, and that is too late for the
/// finger it sees: the first swipe after the start would do nothing. This one was never there.
pub(crate) fn there_is_a_touch_screen() -> Event {
    Event::Touch { device_id: TouchDeviceId(0), id: TouchId(0), phase: TouchPhase::Cancel, pos: Pos2::ZERO, force: None }
}
