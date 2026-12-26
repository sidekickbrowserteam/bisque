//! The per-context host: an egui plugin plus shared state for everything that spans widgets:
//! the overlay stack, focus scopes, and the announcer's live regions.
//!
//! The plugin's input hook runs before egui starts a pass (and before egui's own focus logic
//! reads Tab and Escape), so it can:
//! - decide outside presses against the previous frame's overlay rectangles, once per frame;
//! - send Tab out of a non-trapping popup as if the popup followed its trigger;
//! - drop overlays whose owner stopped showing them (and give focus back).
//!
//! egui's focus logic doesn't know in the first pass with the focus which keys a component wants
//! (`keep_keys`). The plugin puts that right after egui has read the keys, before anything is drawn.
//!
//! It is installed on first use; [`install`] does it up front.

use std::sync::{Arc, Mutex, MutexGuard};

use bisque_core::announce::{Announcer, Politeness};
use bisque_core::focus_scope::FocusScope;
use bisque_core::layer::{DismissReason, LayerConfig, LayerStack};
use egui::accesskit::{Live, Role};
use egui::{Context, Event, EventFilter, FocusDirection, Id, IdMap, Key, LayerId, RawInput, Rect, ViewportId};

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
    /// The trigger has been in view since it opened.
    pub trigger_seen: bool,
    pub seen: u64,
    pub scope: Option<FocusScope<Id>>,
    pub contain: bool,
    /// Shift+Tab out of it stops at what had the focus before, instead of passing it.
    pub back_to_trigger: bool,
    /// Tab from the trigger goes into it: it opened without taking the focus.
    pub tab_into: bool,
    pub auto_focus_pending: bool,
    pub initial_focus: Option<Id>,
    /// Focus as last seen, to notice when it moves.
    pub last_focus: Option<Id>,
    /// Nothing inside can take focus: the container itself is focusable and takes it (APG).
    pub self_focus: bool,
    /// The content `Ui`'s id (the dialog node), once drawn.
    pub content_id: Option<Id>,
    /// Where focus goes on close instead of where it came from (`Overlay::final_focus`).
    pub final_focus: Option<Id>,
    /// The layer focus came from when it opened (to follow the chain if that widget is gone).
    pub restore_layer: Option<LayerId>,
}

impl Rec {
    /// A popover or hover card that doesn't hold the focus.
    fn takes_loss(&self) -> bool {
        !self.contain && self.scope.as_ref().is_some_and(|s| s.config().auto_focus || self.tab_into)
    }

    /// Where the focus goes when this closes: what had it before, or the trigger of one that doesn't see
    /// to that itself (the list of a select that Tab left).
    pub fn back(&self) -> Option<Id> {
        self.scope.as_ref().and_then(|s| s.restore_to().copied()).or(self.trigger.map(|(id, _)| id))
    }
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
    /// With that widget's layer: it may close in the same frame, and then what opened it takes the focus.
    pub pending_focus: Option<(Id, Option<LayerId>)>,
    /// What had the focus at the end of the last pass.
    pub had_focus: Option<Id>,
    /// The focused control of this open popover went or was disabled: the popover takes the focus.
    pub lost: Option<(Id, Id)>,
    /// The live regions have been in the tree for at least one frame.
    pub regions_ready: bool,
    /// Overlays that closed recently: their layer, and where their focus went back to (with that
    /// widget's own layer). Lets a dialog opened from a menu item that is now gone give focus to
    /// the menu's trigger instead (React Aria FocusScope "node to restore was removed").
    pub closed: Vec<(LayerId, Option<Id>, Option<LayerId>)>,
    /// Controls that went, and what takes the focus meant for them: the grid or tree that had their
    /// row, or their neighbour in a toolbar or another list.
    pub heirs: Vec<(Id, Id)>,
    /// Outside presses waiting for their release: touch (Radix: dismiss on the tap, not the touch
    /// down) and presses outside a modal layer (Radix/Base UI: the backdrop closes on click).
    pub pending_outside: Vec<Id>,
    /// An IME composition is in progress: Escape and Tab belong to the input method.
    pub composing: bool,
    /// The widget it is in: one that never ends (its field went away, or the platform didn't
    /// say) must not keep the keys.
    pub composing_in: Option<Id>,
    /// A finger is down (from its touch-start until its end): the pointer press it makes is a
    /// touch. Kept across frames, as the platform may deliver the touch and the press apart.
    pub touching: bool,
    /// Layers where presses are never "outside" any overlay (toasts, a status bar), this frame
    /// and last frame.
    pub exempt: Vec<LayerId>,
    /// F6 took the focus to the toasts' layer, from this widget: Tab out of it goes on from
    /// there, and a modal dialog doesn't pull the focus back.
    pub visit: Option<(LayerId, Id)>,
    pub exempt_prev: Vec<LayerId>,
    /// The groups of toasts, in the order they are shown: this frame and last frame.
    pub toasts: Vec<LayerId>,
    pub toasts_prev: Vec<LayerId>,
}

impl Host {
    /// An overlay closed: remember where its focus went back to.
    pub fn remember_closed(&mut self, layer: LayerId, restore: Option<Id>, restore_layer: Option<LayerId>) {
        self.closed.retain(|(l, _, _)| *l != layer);
        self.closed.push((layer, restore, restore_layer));
        if self.closed.len() > 32 {
            self.closed.remove(0);
        }
    }

    /// Is another overlay that keeps the focus inside open above `id`? The app may open two, neither
    /// from the other: the one that opened last has the focus.
    pub fn is_under_a_trap(&self, id: Id) -> bool {
        self.stack.ids().skip_while(|i| *i != id).skip(1).any(|i| self.recs.get(&i).is_some_and(|r| r.contain))
    }

    /// Did one that keeps the focus inside open between `id` and what `id` belongs to?
    pub fn is_over_another(&self, id: Id) -> bool {
        let Some(parent) = self.recs.get(&id).and_then(|r| r.parent) else { return false };
        let between = self.stack.ids().skip_while(|i| *i != parent).skip(1).take_while(|i| *i != id);
        between.filter_map(|i| self.recs.get(&i)).any(|r| r.contain)
    }

    /// The layers of the overlays that opened before `id`, if none that keeps the focus inside is above it.
    pub fn below(&self, id: Id) -> Vec<LayerId> {
        if self.is_under_a_trap(id) {
            return Vec::new();
        }
        self.stack.ids().take_while(|i| *i != id).filter_map(|i| self.recs.get(&i)).map(|r| r.layer).collect()
    }

    /// Where focus should go for `target` (from `layer`): `target` if it still exists, else
    /// where the overlay that held it gave focus back to, and so on.
    /// An open popover that held it takes the focus itself.
    pub fn resolve_restore(&mut self, ctx: &Context, mut target: Option<Id>, mut layer: Option<LayerId>) -> Option<Id> {
        for _ in 0..8 {
            let t = target?;
            if widget_exists(ctx, t) {
                return Some(t);
            }
            // (An heir may have gone too, and left one of its own.)
            let mut gone = t;
            for _ in 0..8 {
                let Some((_, heir)) = self.heirs.iter().rev().find(|(g, _)| *g == gone) else { break };
                if widget_exists(ctx, *heir) {
                    return Some(*heir);
                }
                gone = *heir;
            }
            if let Some((id, _)) = self.recs.iter().find(|(id, r)| Some(r.layer) == layer && self.stack.contains(**id)) {
                let id = *id;
                return self.focus_itself(id);
            }
            let (_, next, next_layer) = self.closed.iter().rev().find(|(l, _, _)| Some(*l) == layer)?;
            target = *next;
            layer = *next_layer;
        }
        None
    }

    /// The focused control in the open popover `id` is gone: the popover takes the focus, to go on from
    /// there (Base UI `restoreFocus="popup"`). Not a modal one, which sees to its focus, nor a menu or a
    /// list, whose items do.
    fn focus_itself(&mut self, id: Id) -> Option<Id> {
        let open = self.stack.contains(id);
        let rec = self.recs.get_mut(&id).filter(|r| open && r.takes_loss())?;
        rec.self_focus = rec.content_id.is_some();
        rec.content_id
    }

    /// The top-most overlay containing `pos` (its content, or for a non-modal overlay its
    /// trigger), by stack order.
    pub fn hit(&self, pos: egui::Pos2) -> Option<Id> {
        let ids: Vec<Id> = self.stack.ids().collect();
        ids.into_iter()
            .rev()
            .find(|id| self.recs.get(id).is_some_and(|r| r.rect.contains(pos) || (!r.config.modal && r.trigger.is_some_and(|(_, t)| t.contains(pos)))))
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

/// `gone` was a control in the grid, tree or tag group `heir`, or next to `heir` in a list: a popup opened from
/// it gives the focus back to that (React Aria `useSelectableCollection`, on
/// `react-aria-focus-scope-restore`).
pub(crate) fn inherit_focus(ctx: &Context, gone: impl Iterator<Item = Id>, heir: Id) {
    let mut gone = gone.peekable();
    if gone.peek().is_none() {
        return;
    }
    let host = host(ctx);
    let mut h = lock(&host);
    // Only what an open popup, or one that just closed, came from.
    let mut from: Vec<Id> = h.recs.values().filter_map(|r| r.scope.as_ref()?.restore_to().copied()).collect();
    from.extend(h.closed.iter().filter_map(|(_, to, _)| *to));
    from.extend(h.heirs.iter().map(|(_, heir)| *heir));
    h.heirs.extend(gone.filter(|g| from.contains(g)).map(|g| (g, heir)));
    let extra = h.heirs.len().saturating_sub(32);
    h.heirs.drain(..extra);
}

/// Is a popup open that was opened from `id`, or from a popup that was?
pub(crate) fn has_popup(ctx: &Context, id: Id) -> bool {
    let host = host(ctx);
    let h = lock(&host);
    let back = |r: &Rec| (r.scope.as_ref().and_then(|s| s.restore_to().copied()), r.restore_layer);
    h.recs.values().any(|r| {
        let (mut to, mut layer) = back(r);
        for _ in 0..8 {
            if to == Some(id) {
                return true;
            }
            let open = h.recs.values().find(|r| Some(r.layer) == layer).map(back);
            let Some(next) = open.or_else(|| h.closed.iter().rev().find(|(l, _, _)| Some(*l) == layer).map(|(_, to, l)| (*to, *l))) else { return false };
            (to, layer) = next;
        }
        false
    })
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
    ctx.viewport(|v| v.prev_pass.widgets.get_layer(layer).filter(|w| w.enabled && w.visible && w.sense.is_focusable()).map(|w| w.id).collect())
}

/// Was anything in `layer` drawn visibly last pass? (A new `Area` spends its first frame in an
/// invisible sizing pass.)
pub(crate) fn layer_drawn(ctx: &Context, layer: LayerId) -> bool {
    ctx.viewport(|v| v.prev_pass.widgets.get_layer(layer).any(|w| w.visible))
}

/// The layer a widget was in (previous pass).
pub(crate) fn layer_of(ctx: &Context, id: Id) -> Option<LayerId> {
    ctx.viewport(|v| v.prev_pass.widgets.order(id).map(|(layer, _)| layer))
}

/// May something in `layer` act? Not below a modal layer: the page under a modal dialog is inert
/// (`aria-modal`, `inert`).
pub fn at_actions_allowed(ctx: &Context, layer: LayerId) -> bool {
    ctx.memory(|m| m.allows_interaction(layer))
}

/// Presses on `layer` this frame are never outside an overlay: call every frame for areas that
/// float above everything and must not close popups when used (toasts, a status bar). Without it
/// a press on any egui `Area` that isn't an overlay counts as outside (Floating UI "third party
/// elements", Ariakit persistent elements).
pub fn keep_overlays_open_on(ctx: &Context, layer: LayerId) {
    let host = host(ctx);
    let mut h = lock(&host);
    if !h.exempt.contains(&layer) {
        h.exempt.push(layer);
    }
}

/// The nodes of what was drawn below the modal layer.
fn inert_nodes(ctx: &Context) -> Vec<egui::accesskit::NodeId> {
    let layers: Vec<LayerId> = ctx.viewport(|v| v.prev_pass.widgets.layer_ids().collect());
    let below: Vec<LayerId> = ctx.memory(|m| layers.into_iter().filter(|l| !m.is_above_modal_layer(*l)).collect());
    ctx.viewport(|v| below.iter().flat_map(|l| v.prev_pass.widgets.get_layer(*l)).map(|w| w.id.accesskit_id()).collect())
}

pub(crate) fn widget_exists(ctx: &Context, id: Id) -> bool {
    ctx.viewport(|v| v.prev_pass.widgets.contains(id))
}

/// Has something on the page the focus, or in a popup, below the modal layer? (`ours` says whether that is of one of our dialogs.)
fn is_under_modal(ctx: &Context, ours: impl Fn(LayerId) -> bool) -> bool {
    let (focused, modal) = ctx.memory(|m| (m.focused(), m.top_modal_layer()));
    let layer = focused.and_then(|f| ctx.viewport(|v| v.this_pass.widgets.order(f).map(|(l, _)| l)));
    let below = layer.is_some_and(|l| l.order != egui::Order::Tooltip && ctx.memory(|m| !m.allows_interaction(l)));
    below && modal.is_some_and(ours)
}

/// The control that lost the focus in this pass, by going or by being disabled, and its layer. (A press on
/// text also leaves the focus nowhere, and there it stays.)
fn went(ctx: &Context, had: Option<Id>) -> Option<(Id, LayerId)> {
    // (One that was given the focus just now, but was not drawn any more.)
    let id = ctx.memory(|m| m.focused()).or(had)?;
    let usable = ctx.viewport(|v| v.this_pass.widgets.get(id).is_some_and(|w| w.enabled));
    layer_of(ctx, id).filter(|_| !usable).map(|layer| (id, layer))
}

/// `id` had the focus when this pass began, and it goes nowhere: `id` isn't drawn any more, or is
/// disabled. Only once, as it has to have been there in the pass before.
fn lost(ctx: &Context, id: Id) -> bool {
    let there = ctx.viewport(|v| v.this_pass.widgets.contains(id));
    widget_exists(ctx, id) && ctx.memory(|m| m.focused()).is_none_or(|f| f == id && !there)
}

/// Which keys are whose, in one viewport.
#[derive(Clone, Default)]
struct Keys {
    /// What each component wanted in pass `pass`.
    pass: u64,
    by: IdMap<EventFilter>,
    /// What had the focus just before egui read the keys.
    before: Option<Id>,
    /// Shift+Tab was pressed on this one: egui moves the focus when the next pass begins.
    going_back: Option<Id>,
    /// Escape took the focus from this one. It gets it back if it turns out to want that key: it is new.
    dropped: Option<Id>,
    /// Where an arrow key moves the focus at the end of this pass.
    arrow: Option<FocusDirection>,
}

impl Keys {
    /// What `id` wanted in pass `pass`, if that was the last one anything was drawn in.
    fn of(&self, id: Id, pass: u64) -> Option<EventFilter> {
        self.by.get(&id).copied().filter(|_| self.pass == pass)
    }
}

/// The [`Keys`] of `viewport`. (Not `ctx` in `f`: it is locked.)
fn keys<R>(ctx: &Context, viewport: ViewportId, f: impl FnOnce(&mut Keys) -> R) -> R {
    let id = Id::unique("bisque::keys").with(viewport);
    ctx.data_mut(|d| f(d.get_temp_mut_or_default::<Keys>(id)))
}

/// While `id` has the focus the keys of `filter` are its own: egui doesn't move the focus with them, nor
/// drop it. Call in every pass, whatever has the focus. egui's `set_focus_lock_filter` alone does nothing in the
/// first pass with the focus, and the next pass reads its keys before anything is drawn (0103).
pub(crate) fn keep_keys(ctx: &Context, id: Id, filter: EventFilter) {
    let pass = ctx.cumulative_pass_nr();
    let first = keys(ctx, ctx.viewport_id(), |k| {
        let first = k.pass != pass || k.by.is_empty();
        if first {
            k.pass = pass;
            k.by.clear();
        }
        k.by.insert(id, filter);
        first
    });
    if first {
        // The plugin does the rest.
        host(ctx);
    }
}

/// Where egui moves the focus for the keys of this pass, if `filter` keeps some of them (as egui's
/// `Focus::begin_pass`). `None`: there is no such key.
fn direction(ctx: &Context, filter: Option<EventFilter>) -> Option<FocusDirection> {
    ctx.input(|i| {
        let mut to = None;
        for event in &i.events {
            let Event::Key { key, pressed: true, modifiers, .. } = event else { continue };
            let direction = match key {
                Key::Tab if modifiers.shift_only() => FocusDirection::Previous,
                _ if modifiers.any() => continue,
                Key::ArrowUp => FocusDirection::Up,
                Key::ArrowRight => FocusDirection::Right,
                Key::ArrowDown => FocusDirection::Down,
                Key::ArrowLeft => FocusDirection::Left,
                Key::Tab => FocusDirection::Next,
                Key::Escape => FocusDirection::None,
                _ => continue,
            };
            let kept = filter.is_some_and(|f| f.matches(event));
            to = if kept { to.or(Some(FocusDirection::None)) } else { Some(direction) };
        }
        to
    })
}

/// egui has read the keys. What had the focus only since the last pass keeps those it wants.
fn before_drawing(ctx: &Context) {
    let viewport = ctx.viewport_id();
    let last = ctx.cumulative_pass_nr().wrapping_sub(1);
    let (before, going_back) = keys(ctx, viewport, |k| {
        (k.dropped, k.arrow) = (None, None);
        (k.before, k.going_back.take())
    });
    if direction(ctx, None).is_none() {
        return;
    }
    let mut now = ctx.memory(|m| m.focused());
    if let (None, Some(before)) = (now, before) {
        // Only Escape does that.
        let from = going_back.and_then(|f| before_in_order(ctx, f)).unwrap_or(before);
        if keys(ctx, viewport, |k| k.of(from, last)).is_some_and(|f| f.escape) {
            ctx.memory_mut(|m| m.request_focus(from));
            now = Some(from);
        } else {
            keys(ctx, viewport, |k| k.dropped = Some(from));
        }
    }
    // A screen reader gave it the focus in this pass: egui forgets the keys then.
    if now.is_some_and(|id| ctx.input(|i| i.has_accesskit_action_request(id, egui::accesskit::Action::Focus))) {
        return;
    }
    let filter = now.and_then(|id| keys(ctx, viewport, |k| k.of(id, last)));
    let to = direction(ctx, filter).unwrap_or_default();
    if filter.is_some() {
        ctx.memory_mut(|m| m.move_focus(to));
    }
    keys(ctx, viewport, |k| match to {
        FocusDirection::Previous => k.going_back = now,
        FocusDirection::Next | FocusDirection::None => {}
        // Also with the focus nowhere: a dialog that opens is about to take it.
        arrow => k.arrow = Some(arrow),
    });
}

/// `id`, which has the focus and keeps Tab to itself, lets a Shift+Tab go: egui moves the focus when the next pass
/// begins, and an Escape in that pass is for the control it goes to.
pub(crate) fn goes_back_from(ctx: &Context, id: Id) {
    keys(ctx, ctx.viewport_id(), |k| k.going_back = Some(id));
}

/// The control that Shift+Tab goes to from `id`.
fn before_in_order(ctx: &Context, id: Id) -> Option<Id> {
    let order = focusables(ctx, layer_of(ctx, id)?);
    let at = order.iter().position(|i| *i == id)?;
    at.checked_sub(1).map_or(order.last(), |i| order.get(i)).copied()
}

/// egui moves the focus with an arrow after everything is drawn: not from a component that got it
/// while that was going on.
fn after_drawing(ctx: &Context) {
    let (viewport, pass) = (ctx.viewport_id(), ctx.cumulative_pass_nr());
    let now = ctx.memory(|m| m.focused());
    let (arrow, back) = keys(ctx, viewport, |k| {
        let filter = now.and_then(|id| k.of(id, pass));
        let arrow = k.arrow.take().filter(|a| match a {
            FocusDirection::Up | FocusDirection::Down => filter.is_some_and(|f| f.vertical_arrows),
            _ => filter.is_some_and(|f| f.horizontal_arrows),
        });
        let dropped = k.dropped.take().filter(|_| now.is_none());
        let back = dropped.filter(|id| k.of(*id, pass).is_some_and(|f| f.escape));
        k.before = now.or(back);
        (arrow, back)
    });
    if arrow.is_some() {
        ctx.memory_mut(|m| m.move_focus(FocusDirection::None));
    }
    if let Some(id) = back {
        ctx.memory_mut(|m| m.request_focus(id));
        ctx.request_repaint();
    }
}

pub(crate) fn polite_id() -> Id {
    Id::unique("bisque::live::polite")
}

pub(crate) fn assertive_id() -> Id {
    Id::unique("bisque::live::assertive")
}

/// The plugin. Holds no state itself (it lives in `Host`, reachable from widgets).
#[derive(Default)]
pub struct BisquePlugin;

impl egui::Plugin for BisquePlugin {
    fn debug_name(&self) -> &'static str {
        "bisque"
    }

    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        before_drawing(ui.ctx());
        // Before any component uses up the keys it tells a keyboard user by.
        crate::modality::current(ui.ctx());
        crate::forget_revealed(ui.ctx());
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        crate::drag::input_hook(ctx, input);
        let host = host(ctx);
        let focused = ctx.memory(|m| m.focused());
        let mut h = lock(&host);
        h.frame += 1;
        h.dismissed.clear();
        h.showing.clear();
        let exempt = std::mem::take(&mut h.exempt);
        h.exempt_prev = exempt;
        h.toasts_prev = std::mem::take(&mut h.toasts);

        // The page under a modal dialog is inert for screen readers too, also what isn't ours on it: egui
        // carries out what it is asked wherever that is.
        if input.events.iter().any(|e| matches!(e, Event::AccessKitActionRequest(_))) {
            let inert = inert_nodes(ctx);
            input.events.retain(|e| !matches!(e, Event::AccessKitActionRequest(r) if inert.contains(&r.target_node)));
        }

        // Overlays not shown last pass are gone: close them (and what was opened from them).
        // Focus given back last frame and then dropped by egui (the trigger was below the closing
        // modal layer when it was drawn): give it again.
        // If it went away meanwhile, what had its row takes it.
        let pending = h.pending_focus.take().filter(|(t, _)| focused.is_none_or(|f| f == *t && !widget_exists(ctx, f)));
        let mut restore = pending.and_then(|(t, layer)| h.resolve_restore(ctx, Some(t), layer));

        let frame = h.frame;
        let stale: Vec<Id> = h.recs.iter().filter(|(_, r)| r.seen + 1 < frame).map(|(id, _)| *id).collect();
        for id in stale {
            for closed in h.stack.remove(id) {
                if let Some(rec) = h.recs.remove(&closed) {
                    let inside = focused.is_some_and(|f| layer_of(ctx, f) == Some(rec.layer));
                    // (One that closed before it went has said where its focus goes.)
                    if rec.scope.is_some() || !h.closed.iter().any(|(l, _, _)| *l == rec.layer) {
                        h.remember_closed(rec.layer, rec.back(), rec.restore_layer);
                    }
                    if let Some(scope) = rec.scope {
                        if scope.gives_back(focused.as_ref(), inside) {
                            let target = scope.close(focused.as_ref(), inside, |_| true);
                            restore = h.resolve_restore(ctx, rec.final_focus.or(target), rec.restore_layer).or(restore);
                        }
                    }
                }
            }
            h.recs.remove(&id);
        }

        let lost = h.lost.take().filter(|(_, gone)| restore.is_none() && focused.is_none_or(|f| f == *gone && !widget_exists(ctx, f)));
        if let Some((id, _)) = lost {
            restore = h.focus_itself(id);
        }
        // It is something to focus only as long as it has the focus.
        for r in h.recs.values_mut().filter(|r| r.self_focus && !r.contain) {
            r.self_focus = r.content_id.is_some() && r.content_id == restore.or(focused);
        }
        // From here on, as if it had been there all the time.
        let focused = lost.and(restore).or(focused);

        // The visit to the toasts ends when the focus is elsewhere.
        h.visit = h.visit.filter(|(l, _)| focused.is_some_and(|f| layer_of(ctx, f) == Some(*l)));

        // IME composition: Escape cancels the composition, Tab may pick a candidate.
        for event in &input.events {
            if let Event::Ime(ime) = event {
                h.composing = match ime {
                    egui::ImeEvent::Preedit { text, .. } => !text.is_empty(),
                    _ => false,
                };
                h.composing_in = focused;
            }
        }
        h.composing &= h.composing_in == focused;
        if h.composing {
            // egui moves the focus on every Tab it sees.
            input.events.retain(|e| !matches!(e, Event::Key { key: Key::Tab, pressed: true, .. }));
        }

        // Outside presses, decided once for every overlay against last frame's rectangles.
        // Mouse and pen dismiss non-modal overlays on press (Radix DismissableLayer). Touch waits
        // for the tap to end (a scroll starting outside must not close anything), and so does a
        // press outside a modal layer (the backdrop closes on click: a drag that starts on it
        // and ends inside doesn't). A press that starts inside and ends outside never closes.
        for event in &input.events {
            match event {
                Event::Touch { phase: egui::TouchPhase::Start, .. } => h.touching = true,
                Event::Touch { phase: egui::TouchPhase::End | egui::TouchPhase::Cancel, .. } => h.touching = false,
                Event::PointerButton { pos, pressed: true, button, modifiers } => {
                    h.pending_outside.clear();
                    // A right click (or Ctrl+click on a Mac: Ctrl without Command) opens a context
                    // menu; it doesn't close a modal layer (Radix `isRightClick`, Base UI).
                    let secondary = *button != egui::PointerButton::Primary || (modifiers.ctrl && !modifiers.command);
                    if ctx.layer_id_at(*pos).is_some_and(|l| h.exempt_prev.contains(&l)) {
                        continue;
                    }
                    let hit = h.hit(*pos);
                    for id in h.stack.press(hit).dismiss {
                        let modal = h.recs.get(&id).is_some_and(|r| r.config.modal);
                        if modal && secondary {
                            continue;
                        }
                        if h.touching || modal {
                            h.pending_outside.push(id);
                        } else {
                            h.dismissed.entry(id).or_insert(DismissReason::OutsidePress);
                        }
                    }
                }
                Event::PointerButton { pos, pressed: false, .. } => {
                    let pending = std::mem::take(&mut h.pending_outside);
                    if pending.is_empty() {
                        continue;
                    }
                    let hit = h.hit(*pos);
                    let still_outside = h.stack.press(hit).dismiss;
                    for id in pending.into_iter().filter(|id| still_outside.contains(id)) {
                        h.dismissed.entry(id).or_insert(DismissReason::OutsidePress);
                    }
                }
                Event::PointerGone | Event::WindowFocused(false) => h.pending_outside.clear(),
                _ => {}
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
        let mut stop = false;
        if let (Some(backwards), Some(f), false) = (tab, focused, h.composing) {
            let in_layer = layer_of(ctx, f);
            let into = h.recs.values_mut().find(|r| !backwards && r.tab_into && r.trigger.is_some_and(|(t, _)| t == f));
            if let Some((first, scope)) = into.and_then(|r| Some((*focusables(ctx, r.layer).first()?, r.scope.as_mut()?))) {
                scope.set_restore_to(Some(f));
                restore = Some(first);
                stop = true;
            }
            // Round and round in a modal layer: what floats above it (toasts) is not in the way.
            if let Some(layer) = in_layer.filter(|l| !stop && h.recs.values().any(|r| r.layer == *l && r.contain)) {
                let order = focusables(ctx, layer);
                let (end, start) = if backwards { (order.first(), order.last()) } else { (order.last(), order.first()) };
                if end == Some(&f) {
                    restore = start.copied();
                    stop = true;
                }
            }
            if let Some((_, from)) = h.visit.filter(|(l, from)| !stop && Some(*l) == in_layer && widget_exists(ctx, *from)) {
                let order = focusables(ctx, in_layer.unwrap_or(LayerId::background()));
                if if backwards { order.first() == Some(&f) } else { order.last() == Some(&f) } {
                    restore = Some(from);
                    stop = backwards;
                }
            }
            let owner =
                h.recs.iter().filter(|(_, r)| !stop && Some(r.layer) == in_layer && !r.contain && r.scope.is_some()).map(|(id, r)| (*id, r.clone())).next();
            if let Some((id, rec)) = owner {
                let order = focusables(ctx, rec.layer);
                // (None: the last of them just went, and the popover has the focus.)
                let leaving = order.is_empty() || if backwards { order.first() == Some(&f) } else { order.last() == Some(&f) };
                let target = rec.scope.as_ref().and_then(|s| s.restore_to().copied()).filter(|t| widget_exists(ctx, *t));
                if let Some(target) = target.filter(|_| leaving) {
                    restore = Some(target);
                    stop = backwards && rec.back_to_trigger;
                    // egui goes back from the first control to the last one it saw, which is in the popup that closes.
                    if backwards && !stop {
                        let order = layer_of(ctx, target).map(|l| focusables(ctx, l)).unwrap_or_default();
                        if order.first() == Some(&target) {
                            restore = order.last().copied();
                            stop = true;
                        }
                    }
                    h.remember_closed(rec.layer, Some(target), rec.restore_layer);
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
            if stop {
                crate::modality::tab_taken(ctx);
                // egui, which reads the key after this, would move on from there.
                input.events.retain(|e| !matches!(e, Event::Key { key: Key::Tab, pressed: true, .. }));
            }
        }
        // (`ctx` is still in the viewport around it, if there is one: there `before` is from the last pass.)
        if input.viewport_id == ctx.viewport_id() {
            let focused = ctx.memory(|m| m.focused());
            keys(ctx, input.viewport_id, |k| k.before = focused);
        }
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        after_drawing(&ctx);
        crate::drag::end_pass(&ctx);
        let now = ctx.input(|i| i.time);
        let host = host(&ctx);
        let (polite, assertive, deadline) = {
            let mut h = lock(&host);
            h.announcer.tick(now);
            if h.recs.values().any(|r| r.seen < h.frame) {
                // One that wasn't shown is gone: the next pass gives its focus back, also without input.
                ctx.request_repaint();
            }
            if h.recs.iter().any(|(id, r)| r.contain && h.stack.contains(*id) && r.last_focus.is_some_and(|f| lost(&ctx, f))) {
                // The dialog takes the focus back in the next pass, also without input.
                ctx.request_repaint();
            }
            if h.visit.is_none() && is_under_modal(&ctx, |l| h.recs.values().any(|r| r.contain && r.layer == l)) {
                // So it does from a control below that a press gave the focus just as the dialog opened.
                ctx.request_repaint();
            }
            if let Some((gone, layer)) = went(&ctx, h.had_focus) {
                let open = h.recs.iter().find(|(id, r)| r.layer == layer && r.takes_loss() && h.stack.contains(**id)).map(|(id, _)| *id);
                h.lost = open.map(|id| (id, gone)).or(h.lost);
            }
            if h.lost.is_some() {
                ctx.request_repaint();
            }
            h.had_focus = ctx.memory(|m| m.focused());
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
        let region =
            |id, role, live, text| A11y::new(id).role(role).live(live).label(text).bounds(zero).language(lang.clone()).text_direction(locale.dir()).write(&ctx);
        region(polite_id(), Role::Status, Live::Polite, polite);
        region(assertive_id(), Role::Alert, Live::Assertive, assertive);
        if let Some(d) = deadline {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((d - now).max(0.0)));
        }
    }
}
