//! The overlay host: popovers, dialogs, menus and other layers above the page.
//!
//! An [`Overlay`] puts its content in an egui `Area` and takes part in Bisque's layer stack:
//! - **Dismissal** (Radix `DismissableLayer`): Escape closes the top layer only, after the
//!   content had its chance to use the key; a press outside closes every layer it isn't inside
//!   (a press in a child popup is inside its parents), never layers below a modal one; focus
//!   leaving a non-modal popup closes it. The trigger counts as inside, so clicking it toggles
//!   instead of closing and reopening.
//! - **Focus** (React Aria `FocusScope`): focus moves into the overlay when it opens, a modal
//!   overlay traps Tab and keeps focus inside (egui's modal layer; the page below is inert), Tab
//!   out of a non-modal popup goes to what follows its trigger, and on close focus returns to
//!   where it was, if it was still inside.
//! - **Presence** (Radix `Presence`, Base UI transitions): with an animation time, the content
//!   stays mounted while it animates out, but is hidden from assistive technology, can't be
//!   focused or clicked, and no longer traps focus or blocks the page.
//! - **Positioning**: anchored to a rectangle with the Floating UI port, or centered.
//! - **Room**: a dialog or popover higher than the room there is scrolls, so that whatever is in
//!   it can be reached (React Aria popovers; Page Up and Down work too). To keep a title or
//!   buttons in place, scroll the part between them within [`OverlayState::max_size`].
//!
//! Overlays shown inside an overlay's content are its children (submenus, a popover in a
//! dialog), and egui keeps them drawn above it.

use bisque_core::focus_scope::{FocusScope, FocusScopeConfig};
use bisque_core::geometry::Side;
use bisque_core::layer::{DismissReason, LayerConfig};
use bisque_core::position::{Config, Placement, POPUP_PADDING};
use egui::accesskit::Role;
use egui::{Area, Context, Id, Key, LayerId, Modifiers, Order, Pos2, Rect, Response, Sense, Ui, UiBuilder, Vec2};

use crate::a11y::A11y;
use crate::host::{self, focusables, layer_of, lock, widget_exists, Rec};

#[derive(Clone, Copy, Debug)]
enum Place {
    Centered,
    At(Pos2),
    Anchored { anchor: Rect, placement: Placement, gap: f32 },
}

/// What the content sees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverlayState {
    /// Open (not animating out).
    pub open: bool,
    /// 0 → 1 as it animates in, 1 → 0 out. Use it for opacity or scale.
    pub presence: f32,
    /// The side of the anchor it ended up on (after flipping), for anchored overlays.
    pub side: Option<Side>,
    /// The most it can be without scrolling.
    pub max_size: Vec2,
}

/// The result of [`Overlay::show`].
#[derive(Debug)]
pub struct OverlayOutput<R> {
    /// The content's return value, if it was shown.
    pub inner: Option<R>,
    /// It closed this frame because of this (the `open` flag is already false).
    pub dismissed: Option<DismissReason>,
    /// The content's rectangle, if shown.
    pub rect: Option<Rect>,
    /// The overlay's accessibility node, for the trigger's `aria-controls`: only on frames it is
    /// in the tree (not while closed, nor on the first frame, which egui spends sizing it
    /// invisibly; AccessKit panics on a `controls` that points at a missing node).
    pub node_id: Option<Id>,
    /// Its egui layer (for hit tests: is the pointer over this overlay?).
    pub layer: LayerId,
}

/// A layer above the page. See the module docs.
pub struct Overlay<'a> {
    id: Id,
    open: &'a mut bool,
    layer: LayerConfig,
    focus: FocusScopeConfig,
    role: Role,
    label: Option<String>,
    place: Place,
    /// Where its anchor puts it, already worked out from more than its size.
    placed: Option<(Pos2, Side)>,
    /// Closing leaves the focus alone.
    keeps_focus: bool,
    back_to_trigger: bool,
    tab_into: bool,
    scrolls: bool,
    dropdown: bool,
    trigger: Option<(Id, Rect)>,
    /// Where the focus came from, if nothing has it and there is no trigger.
    came_from: Option<Id>,
    /// The trigger is scrolled out of view.
    trigger_hidden: bool,
    animation: f32,
    initial_focus: Option<Id>,
    final_focus: Option<Id>,
    description: Option<String>,
    prevent: Option<Box<dyn Fn(DismissReason) -> bool + 'a>>,
}

impl<'a> Overlay<'a> {
    /// A non-modal popover: closes on Escape, outside press and focus leaving; focus moves in and
    /// comes back.
    pub fn popover(id_salt: impl std::hash::Hash + std::fmt::Debug, open: &'a mut bool) -> Self {
        Self {
            id: Id::unique(("bisque::overlay", id_salt)),
            open,
            layer: LayerConfig::POPUP,
            focus: FocusScopeConfig::POPUP,
            role: Role::Dialog,
            label: None,
            place: Place::Centered,
            placed: None,
            keeps_focus: false,
            back_to_trigger: false,
            tab_into: false,
            scrolls: false,
            dropdown: false,
            trigger: None,
            came_from: None,
            trigger_hidden: false,
            animation: 0.0,
            initial_focus: None,
            final_focus: None,
            description: None,
            prevent: None,
        }
    }

    /// A modal dialog: traps focus, the page below is inert, closes on Escape and outside press.
    pub fn dialog(id_salt: impl std::hash::Hash + std::fmt::Debug, open: &'a mut bool) -> Self {
        Self { layer: LayerConfig::DIALOG, focus: FocusScopeConfig::MODAL, ..Self::popover(id_salt, open) }
    }

    /// A modal alert dialog: like a dialog, but a press outside doesn't close it (Escape does:
    /// APG, Radix, Base UI), and its role is `alertdialog`.
    pub fn alert_dialog(id_salt: impl std::hash::Hash + std::fmt::Debug, open: &'a mut bool) -> Self {
        Self { layer: LayerConfig::ALERT_DIALOG, role: Role::AlertDialog, ..Self::dialog(id_salt, open) }
    }

    /// Its accessible name (dialogs need one).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Its role (default `dialog`; menus and listboxes set theirs).
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    /// Override the dismissal rules.
    pub fn layer(mut self, config: LayerConfig) -> Self {
        self.layer = config;
        self
    }

    /// Override the focus rules.
    pub fn focus(mut self, config: FocusScopeConfig) -> Self {
        self.focus = config;
        self
    }

    /// Anchor it to `anchor` on `placement` with a `gap` (flips and shifts to stay on screen).
    pub fn anchor(mut self, anchor: Rect, placement: Placement, gap: f32) -> Self {
        self.place = Place::Anchored { anchor, placement, gap };
        self
    }

    /// Where an anchored one goes, worked out by the caller (whose content is longer than what shows).
    pub(crate) fn placed(mut self, pos: Pos2, side: Side) -> Self {
        self.placed = Some((pos, side));
        self
    }

    /// Shift+Tab out of it stops at what opened it, instead of passing it.
    pub(crate) fn back_to_trigger(mut self, back_to_trigger: bool) -> Self {
        self.back_to_trigger = back_to_trigger;
        self
    }

    /// Where the focus goes when it closes, if nothing had it and it has no trigger.
    pub(crate) fn came_from(mut self, id: Option<Id>) -> Self {
        self.came_from = id;
        self
    }

    /// Tab from its trigger goes into it.
    pub(crate) fn tab_into(mut self, tab_into: bool) -> Self {
        self.tab_into = tab_into;
        self
    }

    /// It scrolls when it is higher than the room there is.
    pub(crate) fn scrolls(mut self, scrolls: bool) -> Self {
        self.scrolls = scrolls;
        self
    }

    /// It is a list that already is no higher than the room above or below its anchor, and stays there.
    pub(crate) fn dropdown(mut self, dropdown: bool) -> Self {
        self.dropdown = dropdown;
        self
    }

    /// The layer of a popover with this `id_salt`.
    pub(crate) fn layer_of_popover(id_salt: impl std::hash::Hash + std::fmt::Debug) -> LayerId {
        LayerId::new(Order::Foreground, Id::unique(("bisque::overlay", id_salt)))
    }

    /// Closing it gives the focus back to nobody (the caller sees to it).
    pub(crate) fn keeps_focus(mut self, keeps_focus: bool) -> Self {
        self.keeps_focus = keeps_focus;
        self
    }

    /// Put its top-left corner at `pos`.
    pub fn at(mut self, pos: Pos2) -> Self {
        self.place = Place::At(pos);
        self
    }

    /// The trigger that opens it: anchors to it (unless anchored otherwise), and a press on it
    /// or focus on it doesn't count as outside. An anchored one that isn't modal closes when its
    /// trigger is scrolled out of view.
    pub fn trigger(mut self, trigger: &Response) -> Self {
        self.trigger = Some((trigger.id, trigger.rect));
        // (egui cuts it to the part in view.)
        self.trigger_hidden = !trigger.interact_rect.is_positive();
        if matches!(self.place, Place::Centered) && !self.layer.modal {
            self.place = Place::Anchored { anchor: trigger.rect, placement: Placement::BOTTOM_START, gap: 4.0 };
        }
        self
    }

    /// In the middle of the window, also with a trigger and when it isn't modal.
    pub(crate) fn centered(mut self) -> Self {
        self.place = Place::Centered;
        self
    }

    /// Animate in and out over this many seconds (see [`OverlayState::presence`]).
    pub fn animation(mut self, seconds: f32) -> Self {
        self.animation = seconds.max(0.0);
        self
    }

    /// Focus this widget on open instead of the first focusable one.
    pub fn initial_focus(mut self, id: Id) -> Self {
        self.initial_focus = Some(id);
        self
    }

    /// Give focus to this widget when it closes, instead of back to where it came from
    /// (Base UI `finalFocus`, Floating UI `returnFocus`). Only if focus was inside when it closed.
    pub fn final_focus(mut self, id: Id) -> Self {
        self.final_focus = Some(id);
        self
    }

    /// Its accessible description (`aria-describedby`): the message of an alert dialog (APG
    /// requires one there), or what a dialog is for.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Veto dismissals: return `true` to keep it open (a form with unsaved changes asks first).
    /// Covers Escape, outside presses and focus leaving; closing it yourself always works.
    pub fn prevent_dismiss(mut self, prevent: impl Fn(DismissReason) -> bool + 'a) -> Self {
        self.prevent = Some(Box::new(prevent));
        self
    }

    /// Show it (call every frame, open or not, so it can animate out and give focus back).
    pub fn show<R>(self, ctx: &Context, content: impl FnOnce(&mut Ui, &OverlayState) -> R) -> OverlayOutput<R> {
        let Self {
            id,
            open,
            layer: config,
            focus,
            role,
            label,
            place,
            placed,
            keeps_focus,
            back_to_trigger,
            came_from,
            tab_into,
            scrolls,
            dropdown,
            trigger,
            trigger_hidden,
            animation,
            initial_focus,
            final_focus,
            description,
            prevent,
        } = self;
        let vetoed = |reason| prevent.as_ref().is_some_and(|p| p(reason));
        let host = host::host(ctx);
        let layer = LayerId::new(Order::Foreground, id);
        let focused = ctx.memory(|m| m.focused());
        let mut dismissed = None;

        // Open / close transitions and dismissals decided by the host.
        {
            let mut h = lock(&host);
            let frame = h.frame;
            let parent = h.showing.last().copied();
            if let Some(reason) = h.dismissed.remove(&id).filter(|r| *open && !vetoed(*r)) {
                *open = false;
                dismissed = Some(reason);
            }
            // It would hang in the air (React Aria closes on any scrolling, Base UI follows).
            let anchored = matches!(place, Place::Anchored { .. }) && !config.modal;
            let was_seen = h.recs.get(&id).is_some_and(|r| r.trigger_seen);
            if *open && anchored && trigger_hidden && was_seen && !vetoed(DismissReason::TriggerHidden) {
                *open = false;
                dismissed = Some(DismissReason::TriggerHidden);
            }
            let in_stack = h.stack.contains(id);
            if *open && !in_stack {
                if config.modal {
                    // A drag on the page below ends (egui's text field would keep the focus with it).
                    ctx.stop_dragging();
                }
                h.stack.push(id, parent, config);
                // Nothing focused (a screen reader's click doesn't move focus): focus came from the
                // trigger, and goes back there (Base UI `finalFocus`; on the web a screen reader's
                // click focuses the button).
                let from = focused.or(trigger.map(|(t, _)| t)).or(came_from);
                let (scope, _) = FocusScope::open(focus, from, &[]);
                h.recs.insert(
                    id,
                    Rec {
                        layer,
                        parent,
                        config,
                        rect: Rect::NOTHING,
                        trigger,
                        trigger_seen: false,
                        seen: frame,
                        scope: Some(scope),
                        contain: focus.contain,
                        back_to_trigger,
                        tab_into,
                        auto_focus_pending: focus.auto_focus,
                        initial_focus,
                        last_focus: focused,
                        self_focus: false,
                        content_id: None,
                        final_focus,
                        restore_layer: from.and_then(|f| layer_of(ctx, f)),
                    },
                );
            } else if !*open && in_stack {
                let closed = h.stack.remove(id);
                let restore = close(ctx, &mut h, &closed, id, focused);
                // Children close with it; their owners see it next time they show.
                for child in closed.into_iter().filter(|c| *c != id) {
                    h.dismissed.entry(child).or_insert(dismissed.unwrap_or(DismissReason::FocusOutside));
                }
                drop(h);
                if let Some(target) = restore.filter(|_| !keeps_focus) {
                    if dismissed == Some(DismissReason::TriggerHidden) {
                        // The user scrolled away: the focus goes back, the page stays.
                        crate::already_revealed(ctx, target);
                    }
                    restore_focus(ctx, &host, target);
                }
                h = lock(&host);
            }
            if *open && in_stack {
                // Its settings may have changed while open; it keeps its place.
                h.stack.push(id, parent, config);
            }
            if let Some(r) = h.recs.get_mut(&id) {
                r.seen = frame;
                r.trigger = trigger;
                r.trigger_seen |= !trigger_hidden;
                r.config = config;
                r.contain = focus.contain;
                if let Some(scope) = &mut r.scope {
                    scope.set_config(focus);
                }
                r.initial_focus = initial_focus;
                r.final_focus = final_focus;
            }
        }

        let presence = if animation > 0.0 {
            ctx.animate_bool_with_time(id.with("presence"), *open, animation)
        } else {
            ctx.animate_bool_with_time(id.with("presence"), *open, 0.0);
            if *open {
                1.0
            } else {
                0.0
            }
        };
        let mounted = *open || presence > 0.0;
        if !mounted {
            return OverlayOutput { inner: None, dismissed, rect: None, node_id: None, layer };
        }

        // Focus: auto focus, keep it inside a trap, close when it leaves a popup. Once a frame: when
        // a frame is laid out again, what was drawn before counts as invisible, so nothing in here
        // would seem to take the focus.
        if *open && ctx.current_pass_index() > 0 {
            ctx.request_repaint();
        } else if *open {
            let mut request = None;
            {
                let mut h = lock(&host);
                let inside = focused.is_some_and(|f| layer_of(ctx, f).is_some_and(|l| h.layer_within(id, l)));
                let trigger_id = trigger.map(|(t, _)| t);
                let rec = h.recs.get(&id).cloned();
                if let Some(rec) = rec {
                    let changed = focused != rec.last_focus;
                    let mut rec2 = rec.clone();
                    rec2.back_to_trigger = back_to_trigger;
                    if inside {
                        // Focus is in: auto focus is done, and this is where a trap pulls back to.
                        rec2.auto_focus_pending = false;
                        if let Some(scope) = rec2.scope.as_mut() {
                            scope.focus_moved(focused.as_ref(), true);
                        }
                    } else if rec.auto_focus_pending {
                        // Last frame's widgets: none on the very first frame, so this waits a frame.
                        let order = focusables(ctx, layer);
                        if !order.is_empty() {
                            rec2.auto_focus_pending = false;
                            request = rec.initial_focus.filter(|i| order.contains(i)).or(order.first().copied());
                        } else if let Some(content) = rec.content_id.filter(|_| host::layer_drawn(ctx, layer)) {
                            // Drawn, and nothing inside takes focus: the dialog itself does (APG;
                            // Radix and React Aria focus the container), so a screen reader reads it
                            // and focus isn't left on the page below.
                            rec2.auto_focus_pending = false;
                            rec2.self_focus = true;
                            request = Some(content);
                        }
                    } else if let Some(scope) = rec2.scope.as_mut() {
                        if rec.contain && (h.visit.is_some() || h.is_under_a_trap(id)) {
                            // F6 took it to the toasts, and brings it back; or the dialog above has it.
                        } else if rec.contain {
                            // Back to where it was; if that widget is gone (it was removed, or became
                            // disabled), the first focusable inside, or the dialog itself.
                            // Focus that was in a popup opened from here goes back to that popup:
                            // egui drops it on Escape, and when a press lands on plain text.
                            request = scope
                                .focus_moved(focused.as_ref(), false)
                                .filter(|w| layer_of(ctx, *w).is_some_and(|l| h.layer_within(id, l) && focusables(ctx, l).contains(w)))
                                .or_else(|| focusables(ctx, layer).first().copied())
                                .or(rec.content_id.filter(|_| rec.self_focus));
                            if request.is_none() && rec.content_id.is_some() {
                                // Nothing focusable is left: the dialog takes focus itself.
                                rec2.self_focus = true;
                                request = rec.content_id;
                            }
                        } else if changed
                            && config.focus_outside
                            && focused.is_some()
                            && focused != trigger_id
                            && !focused.and_then(|f| layer_of(ctx, f)).is_some_and(|l| h.exempt_prev.contains(&l) || h.exempt.contains(&l))
                            && !vetoed(DismissReason::FocusOutside)
                        {
                            let outside = h
                                .stack
                                .focus_moved(focused.and_then(|f| layer_of(ctx, f)).and_then(|l| h.recs.iter().find(|(_, r)| r.layer == l).map(|(id, _)| *id)));
                            if outside.contains(&id) {
                                for other in outside {
                                    if other != id {
                                        h.dismissed.entry(other).or_insert(DismissReason::FocusOutside);
                                    }
                                }
                                dismissed = Some(DismissReason::FocusOutside);
                            }
                        }
                    }
                    rec2.last_focus = focused;
                    h.recs.insert(id, rec2);
                }
            }
            if dismissed == Some(DismissReason::FocusOutside) && *open {
                *open = false;
                let mut h = lock(&host);
                let closed = h.stack.remove(id);
                // Focus already moved on: nothing to restore. Remember where it would have gone,
                // for a dialog opened from inside this popover.
                for c in &closed {
                    let back = h.recs.get(c).map(|r| (r.layer, r.back(), r.restore_layer));
                    if let Some((l, t, tl)) = back {
                        h.remember_closed(l, t, tl);
                    }
                    if let Some(r) = h.recs.get_mut(c) {
                        r.scope = None;
                    }
                }
            }
            if let Some(target) = request {
                ctx.memory_mut(|m| m.request_focus(target));
            }
        }

        // Position from last frame's size (egui sizes a new area invisibly first).
        let size = lock(&host).recs.get(&id).map(|r| r.rect.size()).filter(|s| s.x > 0.0).unwrap_or(Vec2::ZERO);
        let was = size;
        let screen = ctx.content_rect();
        let room = crate::position::room(ctx);
        // All of it, also what is scrolled out of view.
        let whole_id = id.with("bisque::whole");
        let mut whole = if scrolls { ctx.data(|d| d.get_temp::<Vec2>(whole_id)).unwrap_or(size) } else { size };
        let mut limit = room.y;
        let size = if scrolls { Vec2::new(size.x.min(room.x), whole.y.min(limit)) } else { size };
        let (pos, side) = match place {
            Place::Centered => (screen.center() - size / 2.0, None),
            Place::At(p) => (p, None),
            Place::Anchored { .. } if placed.is_some() => placed.map_or((screen.min, None), |(p, side)| (p, Some(side))),
            Place::Anchored { anchor, placement, gap } => {
                let mut config = Config::popup(placement, crate::position::boundary(ctx), gap);
                // "Start" is the right edge in right-to-left layouts.
                config.rtl = crate::locale::locale(ctx).is_rtl();
                let mut p = if dropdown {
                    crate::position::place_list(anchor, size, crate::position::dropdown(config.clone()), size.y, size.y)
                } else {
                    crate::position::place(anchor, size, &config)
                };
                let mut pos = crate::position::from_core(p.rect()).min;
                let inner = screen.shrink(POPUP_PADDING);
                let outside = |pos: Pos2| pos.y < inner.top() - 0.5 || pos.y + size.y > inner.bottom() + 0.5;
                if scrolls && (outside(pos) || crate::position::too_wide(&p, inner)) {
                    // No side has room for all of it: scroll above or below the anchor, or if there
                    // is hardly any room there either, over it.
                    let beside = (anchor.top() - inner.top()).max(inner.bottom() - anchor.bottom()) - gap;
                    if beside >= LEAST_HEIGHT {
                        limit = beside;
                        p = crate::position::place(anchor, Vec2::new(size.x, limit), &config);
                        pos = crate::position::from_core(p.rect()).min;
                    } else {
                        pos = pos.min(inner.max - size).max(inner.min);
                    }
                }
                (pos, Some(p.placement.side))
            }
        };
        // It stays without its anchor (modal, vetoed, or opened out of view): not out of the window too.
        let pos = match place {
            Place::Anchored { anchor, .. } if *open && !anchor.intersects(screen) => {
                let inner = screen.shrink(POPUP_PADDING);
                pos.min(inner.max - size).max(inner.min)
            }
            _ => pos,
        };
        let state = OverlayState { open: *open, presence, side, max_size: Vec2::new(room.x, limit) };

        // Children find their parent while this content runs.
        lock(&host).showing.push(id);
        // Its controls are its own, not items of the menu or toolbar it is shown from.
        crate::rove::suspend(ctx);
        let parent_layer = {
            let h = lock(&host);
            h.recs.get(&id).and_then(|r| r.parent).and_then(|p| h.recs.get(&p)).map(|r| r.layer)
        };
        let label_text = label.clone();
        let self_focus = lock(&host).recs.get(&id).is_some_and(|r| r.self_focus);
        let mut content_id = None;
        let mut visible = false;
        // Text wraps before the overlay is wider than the window.
        let response = Area::new(id).order(Order::Foreground).fixed_pos(pos).constrain(false).interactable(*open).show(ctx, |ui| {
            // (Menus follow their items by themselves.)
            let again = wrap_in_window(ui, id, scrolls);
            let scrolled = scrolls && (whole.y > limit + 0.5 || whole.x > room.x + 0.5);
            // (An id of its own: the same with and without a scroll area around it.)
            let mut builder = UiBuilder::new().scope_id(id.with("bisque::overlay::content")).accessibility_role(role);
            builder.sizing_pass = again.then_some(true);
            if let Some(l) = &label_text {
                builder = builder.accessibility_label(l.clone());
            }
            let description = description.clone();
            if !*open {
                // Animating out: inert.
                builder = builder.disabled();
            } else if self_focus {
                builder = builder.sense(Sense::focusable_noninteractive());
            }
            if *open && config.modal {
                // egui's modal layer keeps the keys from the page, but not the pointer: its own `Modal`
                // too has a surface below its content that takes all that isn't on it.
                let clip = ui.clip_rect();
                ui.set_clip_rect(screen);
                ui.interact(screen, id.with("bisque::backdrop"), Sense::CLICK | Sense::DRAG);
                ui.set_clip_rect(clip);
            }
            let add = |ui: &mut Ui| {
                ui.scope_builder(builder, |ui| {
                    content_id = Some(ui.unique_id());
                    visible = ui.is_visible();
                    if self_focus {
                        // Arrow keys don't take the focus out of it (egui moves it by them).
                        crate::press::hold_focus(&ui.response());
                    }
                    let inner = content(ui, &state);
                    // Bounds too: screen readers highlight and hit-test the dialog by them.
                    let mut node = A11y::new(ui.unique_id());
                    if let Some(d) = description {
                        node = node.description(d);
                    }
                    node.modal(config.modal && *open)
                        .hidden(!*open)
                        .bounds(if scrolled { ui.min_rect().intersect(ui.clip_rect()) } else { ui.min_rect() })
                        .write(ui.ctx());
                    inner
                })
                .inner
            };
            if scrolls {
                fit(ui, Vec2::new(room.x, limit), &mut whole, *open, self_focus, add)
            } else {
                add(ui)
            }
        });
        let by_size = placed.is_none() && !matches!(place, Place::At(_));
        // It has another size than it was placed with (opened, or other content): place it again before
        // it is seen. (A tenth of a point can be a whole one after rounding.)
        if visible && by_size && ctx.current_pass_index() == 0 && (response.response.rect.size() - was).abs().max_elem() > 0.01 {
            ctx.request_discard("an overlay has another size than it was placed with");
        }
        if scrolls {
            ctx.data_mut(|d| d.insert_temp(whole_id, whole));
            follow_content(ctx, id, whole.y);
        }
        crate::rove::resume(ctx);
        {
            let mut h = lock(&host);
            if h.showing.last() == Some(&id) {
                h.showing.pop();
            }
            if let Some(r) = h.recs.get_mut(&id) {
                r.rect = response.response.rect;
                r.content_id = content_id;
            }
        }
        // (Right above what it belongs to, unless it has to be above a dialog that opened over that.)
        let over_another = config.modal && lock(&host).is_over_another(id);
        let parent_layer = parent_layer.filter(|_| !over_another);
        if let Some(parent) = parent_layer {
            ctx.set_sublayer(parent, layer);
        }

        // Escape: the top layer only, and only if its content didn't use the key.
        // During an IME composition, Escape cancels the composition (Floating UI, Radix).
        // With the focus in the toasts (F6), it closes a toast.
        let elsewhere = {
            let h = lock(&host);
            h.composing || h.visit.is_some()
        };
        if *open && config.escape && !elsewhere {
            let top = lock(&host).stack.top() == Some(id);
            if top && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) && !vetoed(DismissReason::Escape) {
                *open = false;
                dismissed = Some(DismissReason::Escape);
                let mut h = lock(&host);
                let closed = h.stack.remove(id);
                let restore = close(ctx, &mut h, &closed, id, ctx.memory(|m| m.focused()).or(focused));
                drop(h);
                if let Some(target) = restore.filter(|_| !keeps_focus) {
                    restore_focus(ctx, &host, target);
                }
                ctx.request_repaint();
            }
        }

        // A modal overlay makes the page inert and traps Tab (egui's modal layer). Set last, once
        // we know it is still open: egui applies it to the *next* frame, and a modal layer left
        // over from a closing dialog would make egui drop the focus we just gave back.
        if *open && config.modal {
            ctx.memory_mut(|m| m.set_modal_layer(layer));
            // A press in a popover raises that. If the press opened this one in the same frame, egui leaves the
            // two as they were when both were open before.
            let below = lock(&host).below(id);
            if ctx.memory(|m| m.layer_ids().skip_while(|l| *l != layer).any(|l| below.contains(&l))) {
                ctx.move_to_top(layer);
                ctx.request_repaint();
            }
        }

        let node_id = content_id.filter(|_| visible && *open);
        OverlayOutput { inner: Some(response.inner), dismissed, rect: Some(response.response.rect), node_id, layer }
    }
}

/// Below this many points beside its anchor, a scrolling overlay goes over the anchor instead.
const LEAST_HEIGHT: f32 = 120.0;

/// When an area was measured last (see [`wrap_in_window`]).
#[derive(Clone, Copy, Default)]
struct Measured {
    room: f32,
    /// Its height when it was last shown; none since it was measured.
    high: Option<f32>,
    /// Measure it on the next frame.
    again: bool,
    /// It is being measured: its height now is not the one it is shown with.
    now: bool,
}

/// Text in the area `id` wraps before it is wider than the window. egui offers an area only the width
/// it had, so what once wrapped would stay narrow, and text that gets longer would wrap in the width of
/// the shorter one. True when the window got wider or narrower or the content changed
/// ([`follow_content`]): it is to be measured again, in a sizing pass that isn't shown. (Not the whole
/// area's: that hides it, and so takes the focus.)
pub(crate) fn wrap_in_window(ui: &mut Ui, id: Id, measures: bool) -> bool {
    let room = crate::position::room(ui.ctx()).x;
    let id = id.with("bisque::measured");
    let mut m = ui.data(|d| d.get_temp(id)).unwrap_or(Measured { room, ..Measured::default() });
    // (Only in the first pass of a frame: the second is the one that is seen.)
    let again = measures && ui.ctx().current_pass_index() == 0 && (m.again || (m.room - room).abs() > 0.5);
    if again || !m.again {
        (m.room, m.again) = (room, false);
    }
    // The area's own first pass measures too.
    m.now = again || ui.is_sizing_pass();
    if again {
        m.high = None;
        ui.ctx().request_discard("the content of an overlay changed");
    }
    ui.data_mut(|d| d.insert_temp(id, m));
    let width = if again { ui.spacing().default_area_size.x } else { ui.max_rect().width() };
    ui.set_max_width(width.min(room));
    again
}

/// The content of the area `id` is `high` now: another height is another content.
pub(crate) fn follow_content(ctx: &egui::Context, id: Id, high: f32) {
    let id = id.with("bisque::measured");
    let Some(mut m) = ctx.data(|d| d.get_temp::<Measured>(id)) else { return };
    if m.now {
        return;
    }
    if m.high.replace(high).is_some_and(|h| (h - high).abs() > 0.5) {
        m.again = true;
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(id, m));
}

/// Content that scrolls when it is higher or wider than `limit`, and is left alone otherwise (a scroll
/// area would cut off its shadow). Text wraps first: only what has a width of its own is wider. `size`
/// is its size, from the last frame and for the next. With `keys`, Page Up and Down scroll it if
/// nothing inside used them; `alone`, with nothing in it that takes the focus, Left and Right do too.
pub(crate) fn fit<R>(ui: &mut Ui, limit: Vec2, size: &mut Vec2, keys: bool, alone: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    let too_large = |size: Vec2| [size.x > limit.x + 0.5, size.y > limit.y + 0.5];
    let scrolls = too_large(*size);
    let started = ui.scope_id().with("bisque::fit-started");
    if !scrolls[0] {
        ui.data_mut(|d| d.remove::<bool>(started));
    }
    let inner = if scrolls != [false, false] {
        let mut area = egui::ScrollArea::new(scrolls).id_salt("bisque::fit").max_height(limit.y).min_scrolled_height(limit.y);
        if scrolls[0] {
            area = area.max_width(limit.x).min_scrolled_width(limit.x);
            if !ui.data_mut(|d| std::mem::replace(d.get_temp_mut_or_default::<bool>(started), true)) && crate::locale::locale(ui.ctx()).is_rtl() {
                // It starts at the right.
                area = area.horizontal_scroll_offset(size.x - limit.x);
            }
        }
        // (Bars that take room of their own; those that float take none.)
        let bar = ui.spacing().scroll.allocated_width();
        let out = area.show(ui, |ui| {
            let inner = add(ui);
            let press = |key| keys && ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
            let pages = f32::from(i8::from(press(Key::PageUp)) - i8::from(press(Key::PageDown)));
            if pages != 0.0 {
                ui.scroll_with_delta(Vec2::new(0.0, pages * limit.y * 0.9));
            }
            if alone && scrolls[0] {
                let steps = f32::from(i8::from(press(Key::ArrowLeft)) - i8::from(press(Key::ArrowRight)));
                if steps != 0.0 {
                    ui.scroll_with_delta(Vec2::new(steps * limit.x * 0.25, 0.0));
                }
            }
            inner
        });
        *size = out.content_size + Vec2::new(if scrolls[1] { bar } else { 0.0 }, if scrolls[0] { bar } else { 0.0 });
        out.inner
    } else {
        let start = ui.cursor().min;
        let inner = add(ui);
        *size = Vec2::new(ui.min_rect().width(), ui.min_rect().bottom() - start.y);
        inner
    };
    if too_large(*size) != scrolls {
        ui.ctx().request_repaint();
    }
    inner
}

/// Give focus back to `target` now and once more at the start of the next frame (if focus
/// went nowhere meanwhile): the trigger may be drawn after the overlay, below last frame's modal
/// layer, where egui drops focus.
fn restore_focus(ctx: &Context, host: &std::sync::Mutex<host::Host>, target: Id) {
    lock(host).pending_focus = Some((target, layer_of(ctx, target)));
    ctx.memory_mut(|m| m.request_focus(target));
    // The second try happens next frame: make sure there is one.
    ctx.request_repaint();
}

/// Close `closed` (the overlay `id` and what was opened from it): returns where focus goes.
fn close(ctx: &Context, h: &mut host::Host, closed: &[Id], id: Id, focused: Option<Id>) -> Option<Id> {
    let inside = focused.is_some_and(|f| layer_of(ctx, f).is_some_and(|l| closed.iter().any(|c| h.recs.get(c).is_some_and(|r| r.layer == l))));
    for c in closed {
        let back = h.recs.get(c).map(|r| (r.layer, r.back(), r.restore_layer));
        if let Some((l, t, tl)) = back {
            h.remember_closed(l, t, tl);
        }
    }
    let rec = h.recs.get_mut(&id);
    let (scope, final_focus, restore_layer) = match rec {
        Some(r) => (r.scope.take(), r.final_focus, r.restore_layer),
        None => (None, None, None),
    };
    for c in closed {
        if *c != id {
            h.recs.remove(c);
        }
    }
    // Escape makes egui drop focus first (focus is then "nowhere", which counts as inside).
    let scope = scope.filter(|s| s.gives_back(focused.as_ref(), inside))?;
    match final_focus {
        Some(f) if widget_exists(ctx, f) => Some(f),
        _ => h.resolve_restore(ctx, scope.close(focused.as_ref(), inside, |_| true), restore_layer),
    }
}

/// Register a popup that manages itself (a Combobox list) as a layer opened from the current
/// overlay, so presses in it aren't outside its parent and egui keeps it above. Call every
/// frame it is shown.
pub(crate) fn passive_layer(ctx: &Context, id: Id, layer: LayerId, rect: Rect) {
    let host = host::host(ctx);
    let mut h = lock(&host);
    let frame = h.frame;
    let parent = h.showing.last().copied();
    if !h.stack.contains(id) {
        let config = LayerConfig { modal: false, escape: false, outside_press: false, focus_outside: false };
        h.stack.push(id, parent, config);
    }
    let parent_layer = parent.and_then(|p| h.recs.get(&p)).map(|r| r.layer);
    h.recs.insert(
        id,
        Rec {
            layer,
            parent,
            config: LayerConfig { modal: false, escape: false, outside_press: false, focus_outside: false },
            rect,
            trigger: None,
            trigger_seen: false,
            seen: frame,
            scope: None,
            contain: false,
            back_to_trigger: false,
            tab_into: false,
            auto_focus_pending: false,
            initial_focus: None,
            last_focus: None,
            self_focus: false,
            content_id: None,
            final_focus: None,
            restore_layer: None,
        },
    );
    drop(h);
    if let Some(parent) = parent_layer {
        ctx.set_sublayer(parent, layer);
    }
}

/// Is any overlay open in `ctx`?
pub fn any_open(ctx: &Context) -> bool {
    !lock(&host::host(ctx)).stack.is_empty()
}
