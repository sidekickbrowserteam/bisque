//! Does Tab leave the app? The page around it must be in reach by keyboard (WCAG 2.1.2), and egui only goes round and round.

use std::collections::HashSet;

use egui::{Context, Id, LayerId};

/// For so many frames after a Tab the focus may still move: egui goes back one frame later.
const SETTLED: u8 = 3;

#[derive(Debug, Default)]
pub(crate) struct Tab {
    /// Never leave.
    pub keep: bool,
    /// Where Tab was pressed since it last left.
    seen: HashSet<Id>,
    /// egui got a Tab here, so many frames ago.
    sent: Option<(Id, u8)>,
    /// Tab is known to leave this one, and not to write a tab.
    free: Option<Id>,
}

impl Tab {
    /// Tab was pressed, `back` with Shift: is it for the page? If not, egui must get it. `lines`: in a text of several
    /// lines, which may want it for itself.
    ///
    /// egui has the order of the controls of a layer, but not in which order the layers are: a window that is shown first
    /// comes first. With one layer it leaves at the end. With more it leaves when it has been everywhere, so nothing is
    /// ever left out.
    pub fn leaves(&mut self, ctx: &Context, back: bool, lines: bool) -> bool {
        let (focus, modal) = ctx.memory(|m| (m.focused(), m.top_modal_layer().is_some()));
        let Some(focus) = focus.filter(|_| !self.keep && !modal) else { return false };
        self.seen.insert(focus);
        let layers = stops(ctx);
        let end = match &*layers {
            [(_, one)] => (if back { one.first() } else { one.last() }) == Some(&focus),
            more => more.iter().flat_map(|(_, ids)| ids).all(|id| self.seen.contains(id)),
        };
        let go = end && (!lines || self.free == Some(focus));
        if go {
            self.seen.clear();
        } else {
            self.sent = Some((focus, 0));
        }
        go
    }

    /// After each frame.
    pub fn after(&mut self, ctx: &Context) {
        let Some((from, frames)) = self.sent else { return };
        let now = ctx.memory(|m| m.focused());
        if now.is_some_and(|now| now != from) {
            self.free = Some(from);
            self.sent = None;
        } else {
            self.sent = (frames < SETTLED).then_some((from, frames + 1));
        }
    }
}

/// The controls that can have the focus, layer by layer.
fn stops(ctx: &Context) -> Vec<(LayerId, Vec<Id>)> {
    ctx.viewport(|v| {
        let ids = |rects: &[egui::WidgetRect]| rects.iter().filter(|w| w.enabled && w.sense.is_focusable()).map(|w| w.id).collect::<Vec<_>>();
        v.prev_pass.widgets.layers().map(|(layer, rects)| (*layer, ids(rects))).filter(|(_, ids)| !ids.is_empty()).collect()
    })
}
