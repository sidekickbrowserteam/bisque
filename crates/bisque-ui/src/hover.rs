//! Hover intent in egui: drives [`bisque_core::hover::HoverIntent`] from egui's pointer, with
//! layer-aware hit testing (a popup covering the trigger counts), touch detection, and a repaint
//! at the machine's next deadline so delays fire with no input.

use bisque_core::geometry::{Point, Side};
use bisque_core::hover::{HoverConfig, HoverEffect, HoverFrame, HoverIntent, HoverPointer};
use bisque_core::PointerType;
use egui::{Context, Id, LayerId, Rect, Response};

/// This frame's hover result.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HoverOutput {
    /// Hover wants it open now.
    pub open: bool,
    /// It opened this frame.
    pub opened: bool,
    /// It closed this frame.
    pub closed: bool,
    /// The pointer is on its way to the popup: a menu should ignore hover on sibling items.
    pub traversing: bool,
}

/// Hover intent for one trigger.
#[derive(Clone, Copy, Debug)]
pub struct Hover {
    id: Id,
    config: HoverConfig,
}

impl Hover {
    /// Hover intent stored under `id` (one per trigger).
    pub fn new(id: Id, config: HoverConfig) -> Self {
        Self { id: id.with("bisque::hover"), config }
    }

    /// Feed this frame. `floating` is the popup's rectangle and layer while it is shown; `side`
    /// where it sits relative to the trigger; `child_open` whether a popup opened from it (a
    /// nested submenu) is open.
    pub fn update(&self, ctx: &Context, trigger: &Response, floating: Option<(Rect, LayerId)>, side: Side, child_open: bool) -> HoverOutput {
        let mut m: HoverIntent = ctx.data(|d| d.get_temp(self.id)).unwrap_or_default();
        let (now, pos, touch) = ctx.input(|i| (i.time, i.pointer.latest_pos(), i.any_touches()));
        // egui's one hovered widget, not "the pointer is inside": on the edge two items share,
        // the pointer is over the one egui says (the other then takes hover focus), so leaving
        // towards a submenu across that edge counts as leaving. While a button is held egui
        // hovers nothing else (press-drag-release through menus): then inside is what counts.
        let held = ctx.input(|i| i.pointer.any_down());
        let over_reference = trigger.hovered() || (trigger.contains_pointer() && (held || !trigger.sense.interactive()));
        let over_floating = match (floating, pos) {
            (Some((rect, layer)), Some(p)) => rect.contains(p) && ctx.layer_id_at(p) == Some(layer),
            _ => false,
        };
        let frame = HoverFrame {
            now,
            pointer: pos.map(|p| HoverPointer {
                at: Point::new(p.x, p.y),
                kind: if touch { PointerType::Touch } else { PointerType::Mouse },
                over_reference,
                over_floating,
            }),
            reference: crate::position::to_core(trigger.interact_rect),
            floating: floating.map(|(r, _)| crate::position::to_core(r)),
            side,
            child_open,
        };
        let mut out = Vec::new();
        m.update(&self.config, &frame, &mut out);
        if let Some(deadline) = m.next_deadline() {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((deadline - now).max(0.0)));
        }
        let result = HoverOutput {
            open: m.is_open(),
            opened: out.contains(&HoverEffect::Open),
            closed: out.contains(&HoverEffect::Close),
            traversing: m.is_traversing(),
        };
        ctx.data_mut(|d| d.insert_temp(self.id, m));
        result
    }

    /// Opened or closed some other way (click, keyboard, Escape): hover won't close what was
    /// opened this way, and won't reopen what was dismissed until the pointer leaves.
    pub fn set_open(&self, ctx: &Context, open: bool) {
        ctx.data_mut(|d| d.get_temp_mut_or_default::<HoverIntent>(self.id).set_open(open));
    }
}
