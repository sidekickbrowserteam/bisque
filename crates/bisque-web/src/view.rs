//! What is in view stays where it is when it gets the focus.

use egui::accesskit::Action;
use egui::{Context, Event};

/// The browser's focus goes to the element of what egui focused, and `egui-web-accesskit` then asks to scroll that into view,
/// as for a screen reader that went there. egui puts it in the middle of the page, wherever it was: a click or a Tab made the
/// page jump, and a finger that had scrolled it found it back at its old place.
#[derive(Default)]
pub(crate) struct View {
    /// The last thing that was pressed was a mouse button or the screen, no key.
    by_pointer: bool,
}

impl View {
    /// Take the requests out that are only an echo of egui's own focus.
    pub(crate) fn before(&mut self, ctx: &Context, events: &mut Vec<Event>) {
        for e in &*events {
            match e {
                Event::PointerButton { pressed: true, .. } => self.by_pointer = true,
                Event::Key { pressed: true, .. } => self.by_pointer = false,
                _ => {}
            }
        }
        let Some(focused) = ctx.memory(|m| m.focused()) else { return };
        // Out of view: egui doesn't scroll to what Tab focuses, so for the keyboard this has to stay.
        let seen = || ctx.read_response(focused).is_some_and(|r| r.interact_rect.is_positive());
        if self.by_pointer || seen() {
            let node = focused.accesskit_id();
            events.retain(|e| !matches!(e, Event::AccessKitActionRequest(r) if r.action == Action::ScrollIntoView && r.target_node == node));
        }
    }
}
