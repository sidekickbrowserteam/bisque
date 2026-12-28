//! The field that is written in stays in sight when the keyboard comes up over it.

use egui::accesskit::{Action, ActionRequest, TreeId};
use egui::{Context, Event, Id, Rect};

#[derive(Default)]
pub(crate) struct Sight {
    /// The field, and the room there was, when it was last looked at.
    last: Option<(Id, Rect)>,
}

impl Sight {
    /// After a frame with a field in focus. What comes back belongs into the next frame's events: the scroll areas around
    /// the field bring it in sight, as they do for a screen reader. Only when the field or the room is another one than
    /// before: whoever scrolls away from the field may.
    pub fn after(&mut self, ctx: &Context) -> Option<Event> {
        let id = ctx.memory(|m| m.focused())?;
        let room = ctx.content_rect();
        if self.last == Some((id, room)) {
            return None;
        }
        let place = ctx.read_response(id)?.rect;
        self.last = Some((id, room));
        if place.top() >= room.top() && place.bottom() <= room.bottom() {
            return None;
        }
        ctx.request_repaint();
        let request = ActionRequest { action: Action::ScrollIntoView, target_tree: TreeId::ROOT, target_node: id.accesskit_id(), data: None };
        Some(Event::AccessKitActionRequest(request))
    }
}
