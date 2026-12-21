//! The per-context host: an egui plugin plus shared state for everything that spans widgets:
//! the overlay stack, focus scopes, and the announcer's live regions.
//!
//! The plugin's input hook runs before egui starts a pass (and before egui's own focus logic
//! reads Tab and Escape), so it can:
//! - decide outside presses against the previous frame's overlay rectangles, once per frame;
//! - send Tab out of a non-trapping popup as if the popup followed its trigger;
//! - drop overlays whose owner stopped showing them (and give focus back).
//!
//! It is installed on first use; [`install`] does it up front.

use std::sync::{Arc, Mutex, MutexGuard};

use bisque_core::announce::{Announcer, Politeness};
use bisque_core::focus_scope::FocusScope;
use bisque_core::layer::{DismissReason, LayerConfig, LayerStack};
use egui::accesskit::{Live, Role};
use egui::{Context, Event, Id, IdMap, Key, LayerId, RawInput, Rect};

use crate::a11y::A11y;

/// One open overlay (or a passive popup layer such as a Combobox list).
#[derive(Clone, Debug)]
pub(crate) struct Rec {
    pub layer: LayerId,
    pub parent: Option<Id>,
    pub config: LayerConfig,
    pub rect: Rect,
    /// The trigger: a press on it isn't "outside", focus on it isn't "leaving".
    pub trigger: Option<(Id, Rect)>,
    pub seen: u64,
    pub scope: Option<FocusScope<Id>>,
    pub contain: bool,
    pub auto_focus_pending: bool,
    pub initial_focus: Option<Id>,
    /// Focus as last seen, to notice when it moves.
    pub last_focus: Option<Id>,
}

#[derive(Default)]
pub(crate) struct Host {
    /// Counts passes (the input hook runs once per pass).
    pub frame: u64,
    pub stack: LayerStack<Id>,
    pub recs: IdMap<Rec>,
    /// Dismissals decided by the input hook for this pass.
    pub dismissed: IdMap<DismissReason>,
    /// Overlays shown during this pass, innermost last (to find a new overlay's parent).
    pub showing: Vec<Id>,
    pub announcer: Announcer,
    /// Focus given back by a closing overlay, re-applied next frame if it got lost.
    pub pending_focus: Option<Id>,
    /// The live regions have been in the tree for at least one frame.
    pub regions_ready: bool,
}

impl Host {
    /// The top-most overlay containing `pos` (its content, or for a non-modal overlay its
    /// trigger), by stack order.
    pub fn hit(&self, pos: egui::Pos2) -> Option<Id> {
        let ids: Vec<Id> = self.stack.ids().collect();
        ids.into_iter().rev().find(|id| {
            self.recs.get(id).is_some_and(|r| {
                r.rect.contains(pos) || (!r.config.modal && r.trigger.is_some_and(|(_, t)| t.contains(pos)))
            })
        })
    }

    /// Is `layer` the layer of `id` or of one of the overlays opened from it?
    pub fn layer_within(&self, id: Id, layer: LayerId) -> bool {
        self.recs.iter().any(|(rid, r)| r.layer == layer && self.descends(*rid, id))
    }

    /// Is `id` the same as `ancestor` or opened from it?
    pub fn descends(&self, mut id: Id, ancestor: Id) -> bool {
        for _ in 0..64 {
            if id == ancestor {
                return true;
            }
            match self.recs.get(&id).and_then(|r| r.parent) {
                Some(p) => id = p,
                None => return false,
            }
        }
        false
    }
}

fn host_id() -> Id {
    Id::unique("bisque::host")
}

/// The shared host state of `ctx`, installing the plugin if needed.
pub(crate) fn host(ctx: &Context) -> Arc<Mutex<Host>> {
    let host = ctx.data_mut(|d| d.get_temp_mut_or_insert_with(host_id(), || Arc::new(Mutex::new(Host::default()))).clone());
    if ctx.plugin_opt::<BisquePlugin>().is_none() {
        ctx.add_plugin(BisquePlugin);
    }
    host
}

pub(crate) fn lock(host: &Mutex<Host>) -> MutexGuard<'_, Host> {
    host.lock().unwrap_or_else(|e| e.into_inner())
}

/// Install Bisque's plugin now (it is otherwise installed on first use, which means the very
/// first frame runs without the input hook).
pub fn install(ctx: &Context) {
    host(ctx);
}

/// Announce `message` to screen-reader users through a live region (React Aria's
/// `announce`). Polite waits for the screen reader to be idle; assertive interrupts. Cleared after
/// 7 s. Works with no visible UI; costs nothing without a screen reader.
pub fn announce(ctx: &Context, message: impl Into<String>, politeness: Politeness) {
    let now = ctx.input(|i| i.time);
    let host = host(ctx);
    lock(&host).announcer.announce(message, politeness, now);
    ctx.request_repaint();
}

/// The widgets of `layer` that can take keyboard focus, in order (previous pass).
pub(crate) fn focusables(ctx: &Context, layer: LayerId) -> Vec<Id> {
    ctx.viewport(|v| {
        v.prev_pass
            .widgets
            .get_layer(layer)
            .filter(|w| w.enabled && w.visible && w.sense.is_focusable())
            .map(|w| w.id)
            .collect()
    })
}

/// The layer a widget was in (previous pass).
pub(crate) fn layer_of(ctx: &Context, id: Id) -> Option<LayerId> {
    ctx.viewport(|v| v.prev_pass.widgets.order(id).map(|(layer, _)| layer))
}

pub(crate) fn widget_exists(ctx: &Context, id: Id) -> bool {
    ctx.viewport(|v| v.prev_pass.widgets.contains(id))
}

pub(crate) fn polite_id() -> Id {
    Id::unique("bisque::live::polite")
}

pub(crate) fn assertive_id() -> Id {
    Id::unique("bisque::live::assertive")
}

/// The plugin. Holds no state itself (it lives in [`Host`], reachable from widgets).
#[derive(Default)]
pub struct BisquePlugin;

impl egui::Plugin for BisquePlugin {
    fn debug_name(&self) -> &'static str {
        "bisque"
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        let host = host(ctx);
        let focused = ctx.memory(|m| m.focused());
        let mut h = lock(&host);
        h.frame += 1;
        h.dismissed.clear();
        h.showing.clear();

        // Overlays not shown last pass are gone: close them (and what was opened from them).
        // Focus given back last frame and then dropped by egui (the trigger was below the closing
        // modal layer when it was drawn): give it again.
        let mut restore = h.pending_focus.take().filter(|t| focused.is_none() && widget_exists(ctx, *t));

        let frame = h.frame;
        let stale: Vec<Id> = h.recs.iter().filter(|(_, r)| r.seen + 1 < frame).map(|(id, _)| *id).collect();
        for id in stale {
            for closed in h.stack.remove(id) {
                if let Some(rec) = h.recs.remove(&closed) {
                    let inside = focused.is_some_and(|f| layer_of(ctx, f) == Some(rec.layer));
                    if let Some(scope) = rec.scope {
                        restore = scope.close(focused.as_ref(), inside, |w| widget_exists(ctx, *w)).or(restore);
                    }
                }
            }
            h.recs.remove(&id);
        }

        // Outside presses, decided once for every overlay against last frame's rectangles.
        for event in &input.events {
            if let Event::PointerButton { pos, pressed: true, .. } = event {
                let hit = h.hit(*pos);
                for id in h.stack.press(hit).dismiss {
                    h.dismissed.entry(id).or_insert(DismissReason::OutsidePress);
                }
            }
        }

        // Tab out of a non-trapping popup: as if it followed its trigger (React Aria FocusScope).
        // Put focus on the trigger and let egui's own Tab move on from there; the popup closes
        // this pass (focus left it), so its widgets don't take part.
        let tab = input.events.iter().find_map(|e| match e {
            Event::Key { key: Key::Tab, pressed: true, modifiers, .. } if !modifiers.ctrl && !modifiers.alt && !modifiers.command && !modifiers.mac_cmd => {
                Some(modifiers.shift)
            }
            _ => None,
        });
        if let (Some(backwards), Some(f)) = (tab, focused) {
            let in_layer = layer_of(ctx, f);
            let owner = h
                .recs
                .iter()
                .filter(|(_, r)| Some(r.layer) == in_layer && !r.contain && r.scope.is_some())
                .map(|(id, r)| (*id, r.clone()))
                .next();
            if let Some((id, rec)) = owner {
                let order = focusables(ctx, rec.layer);
                let leaving = if backwards { order.first() == Some(&f) } else { order.last() == Some(&f) };
                let target = rec.scope.as_ref().and_then(|s| s.restore_to().copied()).filter(|t| widget_exists(ctx, *t));
                if let Some(target) = target.filter(|_| leaving) {
                    restore = Some(target);
                    for closed in h.stack.ids().filter(|l| h.descends(*l, id)).collect::<Vec<_>>() {
                        h.dismissed.insert(closed, DismissReason::FocusOutside);
                    }
                    // The overlay must not restore focus again when it closes.
                    if let Some(r) = h.recs.get_mut(&id) {
                        r.scope = None;
                    }
                }
            }
        }
        drop(h);
        if let Some(target) = restore {
            ctx.memory_mut(|m| m.request_focus(target));
        }
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let host = host(&ctx);
        let (polite, assertive, deadline) = {
            let mut h = lock(&host);
            h.announcer.tick(now);
            if h.regions_ready {
                (h.announcer.text(Politeness::Polite), h.announcer.text(Politeness::Assertive), h.announcer.next_deadline())
            } else {
                // First frame with the regions: publish them empty, the text follows next frame.
                h.regions_ready = true;
                ctx.request_repaint();
                (String::new(), String::new(), h.announcer.next_deadline())
            }
        };
        // Both regions always exist, empty when idle: a screen reader only announces changes to
        // a live region it already knows (Safari and NVDA ignore a region born with text).
        // In the strings' language and the locale's direction, so the screen reader speaks them
        // with the right voice.
        let zero = Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::ZERO);
        let locale = crate::locale::locale(&ctx);
        let lang = locale.text().language().into_owned();
        let region = |id, role, live, text| {
            A11y::new(id).role(role).live(live).label(text).bounds(zero).language(lang.clone()).text_direction(locale.dir()).write(&ctx)
        };
        region(polite_id(), Role::Status, Live::Polite, polite);
        region(assertive_id(), Role::Alert, Live::Assertive, assertive);
        if let Some(d) = deadline {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((d - now).max(0.0)));
        }
    }
}
