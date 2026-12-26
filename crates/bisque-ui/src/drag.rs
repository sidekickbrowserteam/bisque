//! Drag and drop (React Aria `useDrag` and `useDrop`): a [`Draggable`] carries a value of any type to a
//! [`DropTarget`] that takes that type, by mouse, finger, keyboard and screen reader.
//!
//! - **Mouse:** press and move. The innermost target under the pointer gets it on release; Escape or letting go
//!   elsewhere calls it off.
//! - **Finger:** hold still for half a second, then move. Moving at once scrolls.
//! - **Keyboard:** Enter or Space picks it up and goes to the target around it, or the nearest. Tab and Shift+Tab go on
//!   through the targets that take it and back to where it came from, as do Down and Up; Home and End go to the first and the last. Enter drops it; Escape, or Enter where it
//!   came from, calls it off. No other key does anything meanwhile.
//! - **Screen reader:** click to pick up, click a target to drop, click the source to call it off.
//! - The value stays the app's until it is dropped: [`DropOutput::dropped`] has it, once.
//! - Near the edge of a scroll area a drag scrolls it: call [`scroll_while_dragging`] inside.

use std::any::Any;
use std::sync::{Arc, Mutex, MutexGuard};

use bisque_core::announce::Politeness;
use bisque_core::drag::{self as core, Target};
use bisque_core::press::PressConfig;
use bisque_core::PointerType;
use egui::{accesskit, Context, CursorIcon, Event, Id, Key, LayerId, PointerButton, Pos2, RawInput, Rect, Response, Sense, Ui, UiBuilder, Vec2, ViewportId};

/// How far the mouse moves before it is a drag and not a click, in points.
const FAR: f32 = 6.0;
/// How long a finger holds still, in seconds.
const LONG: f64 = 0.5;
/// How long something is held over a target until [`DropOutput::held`], in seconds.
const HELD: f64 = 0.8;
/// How near the edge a drag scrolls, in points.
const EDGE: f32 = 32.0;

type Payload = Arc<dyn Any + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    On,
    /// The target has this pass to take it.
    Dropped(Id),
    /// The source hears about it.
    Ended,
}

struct Session {
    source: Id,
    source_rect: Rect,
    /// The pass the source was drawn in last.
    source_seen: u64,
    payload: Payload,
    /// By mouse or finger; else by keyboard or a screen reader.
    pointer: bool,
    touch: bool,
    phase: Phase,
    over: Option<Id>,
    over_since: f64,
    held: bool,
    /// It has gone to its first target.
    placed: bool,
    taken: bool,
    /// The app disabled the source, or opened a modal dialog over it.
    stopped: bool,
    /// Enter or Space went down since it began: coming up it drops.
    armed: bool,
    viewport: ViewportId,
    /// The pass it began in. Only the one after that has all targets.
    pass: u64,
    /// What happened before the targets were known.
    waiting: Vec<Event>,
    /// The targets that take it, of the pass before and of this one.
    targets: Vec<(Target<Id>, LayerId)>,
    coming: Vec<(Target<Id>, LayerId)>,
}

#[derive(Default)]
struct Drags {
    session: Option<Session>,
    /// The Escape that ended one is still down: it is not for the dialog around it.
    escape: bool,
}

type Shared = Arc<Mutex<Drags>>;

fn shared(ctx: &Context) -> Shared {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Shared>(Id::unique("bisque::drag")).clone())
}

fn lock(shared: &Shared) -> MutexGuard<'_, Drags> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

fn core_rect(r: Rect) -> bisque_core::Rect {
    bisque_core::Rect { x: r.min.x, y: r.min.y, width: r.width(), height: r.height() }
}

impl Session {
    fn there(&self, ctx: &Context) -> bool {
        self.source_seen + 1 >= ctx.cumulative_pass_nr_for(self.viewport)
    }

    fn go(&mut self, over: Option<Id>, now: f64) {
        if self.over != over {
            (self.over, self.over_since, self.held) = (over, now, false);
        }
    }

    fn end(&mut self, ctx: &Context, target: Option<Id>) {
        self.phase = target.map_or(Phase::Ended, Phase::Dropped);
        if target.is_none() {
            self.over = None;
            self.say(ctx, |t| t.drop_canceled().into_owned());
        }
        // (Stopped, the focus is the dialog's, or nobody's.)
        if !self.pointer && !self.stopped {
            if let Some(id) = target.or(self.there(ctx).then_some(self.source)) {
                ctx.memory_mut(|m| m.request_focus(id));
            }
        }
        ctx.request_repaint();
    }

    fn say(&self, ctx: &Context, text: impl FnOnce(&dyn bisque_core::Strings) -> String) {
        if !self.pointer {
            crate::host::announce(ctx, text(crate::locale(ctx).text()), Politeness::Assertive);
        }
    }

    /// What it goes by. Some of it nobody else gets: see [`Self::takes`].
    fn hears(&self, e: &Event) -> bool {
        match e {
            Event::Key { key: Key::Escape, pressed: true, .. } => true,
            Event::PointerButton { pressed, button, .. } => {
                if self.pointer {
                    !pressed && *button == PointerButton::Primary
                } else {
                    *pressed
                }
            }
            Event::PointerMoved(_) | Event::PointerGone | Event::WindowFocused(false) => self.pointer,
            Event::Key { .. } | Event::AccessKitActionRequest(_) => !self.pointer,
            _ => false,
        }
    }

    /// By the keyboard, no key does anything else meanwhile.
    fn takes(&self, e: &Event) -> bool {
        match e {
            Event::Key { pressed: true, .. } | Event::Text(_) | Event::Paste(_) | Event::Copy | Event::Cut | Event::Ime(_) => !self.pointer,
            Event::AccessKitActionRequest(r) => !self.pointer && r.action != accesskit::Action::ScrollIntoView,
            _ => false,
        }
    }

    fn by_pointer(&mut self, ctx: &Context, events: Vec<Event>, now: f64) {
        let (mut at, down) = ctx.input_for(self.viewport, |i| (i.pointer.latest_pos(), i.pointer.primary_down()));
        let mut end = None;
        for e in events {
            match e {
                Event::PointerMoved(pos) => at = Some(pos),
                Event::PointerButton { pos, .. } => (at, end) = (Some(pos), Some(true)),
                // The mouse is outside of the window, or the system took the finger.
                Event::PointerGone => {
                    at = None;
                    end = self.touch.then_some(false);
                }
                _ => end = Some(false),
            }
            if end.is_some() {
                break;
            }
        }
        let over = at.and_then(|pos| {
            let top = ctx.layer_id_at(pos);
            let reached = self.targets.iter().filter(|(_, layer)| top.is_none_or(|l| l == *layer));
            core::under(&reached.map(|(t, _)| *t).collect::<Vec<_>>(), pos.x, pos.y)
        });
        self.go(over, now);
        match end {
            Some(dropped) => self.end(ctx, over.filter(|_| dropped)),
            // The button went up where we didn't hear it.
            None if !down => self.end(ctx, None),
            None => {}
        }
    }

    fn by_keys(&mut self, ctx: &Context, events: Vec<Event>, now: f64) {
        let order: Vec<Id> = self.targets.iter().map(|(t, _)| t.id).collect();
        let mut over = self.over.filter(|o| order.contains(o));
        if !self.placed || self.over != over {
            self.placed = true;
            over = core::first(&self.targets.iter().map(|(t, _)| *t).collect::<Vec<_>>(), core_rect(self.source_rect));
        }
        let (source, there) = (self.source, self.there(ctx));
        // The end of it: over which target.
        let mut end: Option<Option<Id>> = None;
        for e in events {
            match e {
                Event::Key { key: Key::Enter | Key::Space, pressed: false, .. } => {
                    if self.armed {
                        end = Some(over);
                    }
                }
                Event::Key { key, pressed: true, modifiers, .. } if !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd) => match key {
                    Key::Escape => end = Some(None),
                    Key::Tab => over = core::next(&order, over, modifiers.shift, there),
                    Key::ArrowDown => over = core::next(&order, over, false, there),
                    Key::ArrowUp => over = core::next(&order, over, true, there),
                    Key::Home => over = order.first().copied(),
                    Key::End => over = order.last().copied(),
                    Key::Enter | Key::Space => self.armed = true,
                    _ => {}
                },
                Event::AccessKitActionRequest(r) => {
                    let target = order.iter().find(|id| id.accesskit_id() == r.target_node).copied();
                    let known = target.is_some() || source.accesskit_id() == r.target_node;
                    match r.action {
                        accesskit::Action::Click if known => (over, end) = (target, Some(target)),
                        accesskit::Action::Focus if known => over = target,
                        _ => {}
                    }
                }
                // Whoever takes the mouse goes on with that.
                Event::PointerButton { .. } => end = Some(None),
                _ => {}
            }
            if end.is_some() {
                break;
            }
        }
        if order.is_empty() && !there {
            // Nothing is left of it.
            end = Some(None);
        }
        self.go(over, now);
        if let Some(target) = end {
            self.end(ctx, target);
        } else if let Some(id) = over.or(there.then_some(source)) {
            ctx.memory_mut(|m| m.request_focus(id));
        }
    }
}

/// Before anything else sees the input of the pass.
pub(crate) fn input_hook(ctx: &Context, input: &mut RawInput) {
    let shared = shared(ctx);
    let mut guard = lock(&shared);
    let Drags { session, escape } = &mut *guard;
    let mut s = session.as_mut().filter(|s| s.viewport == input.viewport_id);
    if let Some(s) = s.as_mut().filter(|s| s.phase == Phase::On) {
        let heard: Vec<Event> = input.events.iter().filter(|e| s.hears(e)).cloned().collect();
        s.waiting.extend(heard);
    }
    let on = s.as_ref().filter(|s| s.phase == Phase::On);
    if on.is_some() || *escape {
        input.events.retain(|e| match e {
            Event::Key { key: Key::Escape, pressed: true, .. } => {
                let ours = on.is_some() || *escape;
                *escape = ours;
                !ours
            }
            Event::Key { key: Key::Escape, .. } | Event::WindowFocused(false) => {
                *escape = false;
                true
            }
            e => !on.is_some_and(|s| s.takes(e)),
        });
    }
    let Some(s) = s else { return };
    s.targets = std::mem::take(&mut s.coming);
    match s.phase {
        Phase::On if ctx.cumulative_pass_nr_for(s.viewport) <= s.pass + 1 => ctx.request_repaint(),
        Phase::On => {
            let now = input.time.unwrap_or_else(|| ctx.input(|i| i.time));
            let events = std::mem::take(&mut s.waiting);
            if s.stopped {
                s.end(ctx, None);
            } else if s.pointer {
                s.by_pointer(ctx, events, now);
            } else {
                s.by_keys(ctx, events, now);
            }
        }
        Phase::Dropped(_) => {
            // (Not taken: the target went in the very pass it was dropped.)
            s.phase = Phase::Ended;
            let taken = s.taken;
            s.say(ctx, |t| if taken { t.drop_complete() } else { t.drop_canceled() }.into_owned());
            ctx.request_repaint();
        }
        Phase::Ended => *session = None,
    }
}

/// What is over a place that went, or was stopped by the app, goes on in the next pass, also without input.
pub(crate) fn end_pass(ctx: &Context) {
    if let Some(s) = lock(&shared(ctx)).session.as_ref().filter(|s| s.viewport == ctx.viewport_id() && s.phase == Phase::On) {
        if s.stopped || s.over.is_some_and(|o| s.coming.iter().all(|(t, _)| t.id != o)) {
            ctx.request_repaint();
        }
    }
}

/// Is something being dragged?
pub fn is_dragging(ctx: &Context) -> bool {
    lock(&shared(ctx)).session.as_ref().is_some_and(|s| s.phase == Phase::On)
}

/// Is something dragged, or dropped this very pass?
pub(crate) fn is_dropping(ctx: &Context) -> bool {
    lock(&shared(ctx)).session.is_some()
}

// --- Source -------------------------------------------------------------------------------------

/// Something to drag, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DragState {
    /// It is being dragged.
    pub dragging: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// It has the focus.
    pub focused: bool,
    /// It has the focus and the user is on the keyboard: show a ring.
    pub focus_visible: bool,
    /// It can't be dragged.
    pub disabled: bool,
}

/// What happened this frame.
#[derive(Clone, Debug)]
pub struct DragOutput<R> {
    /// Its response.
    pub response: Response,
    /// It was picked up.
    pub started: bool,
    /// The drag is over: was it dropped?
    pub ended: Option<bool>,
    /// It was clicked, not dragged.
    pub clicked: bool,
    /// What your content closure returned.
    pub inner: R,
}

/// Something named `label` that carries a value to a [`DropTarget`].
pub struct Draggable<T> {
    label: String,
    payload: T,
    disabled: bool,
}

#[derive(Clone, Copy)]
struct Pressed {
    at: Pos2,
    since: f64,
    /// It moved too early: it is a scroll.
    off: bool,
}

impl<T: Any + Send + Sync> Draggable<T> {
    /// `payload` is what is dropped.
    pub fn new(label: impl Into<String>, payload: T) -> Self {
        Self { label: label.into(), payload, disabled: false }
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Lay it out with `content`. While it is dragged it stays where it is; show what follows the pointer with
    /// [`drag_preview`].
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &DragState) -> R) -> DragOutput<R> {
        let Self { label, payload, disabled } = self;
        let ctx = ui.ctx().clone();
        let disabled = disabled || !ui.is_enabled();
        let id = crate::control::stable_id(ui, ("bisque::draggable", &label));
        let shared = shared(&ctx);
        // (One at a time: the mouse may be down on one while the keyboard picks up another.)
        let free = !is_dropping(&ctx);
        let (dragging, by_keys, ended) = match lock(&shared).session.as_ref().filter(|s| s.source == id) {
            Some(s) => (s.phase == Phase::On, s.phase == Phase::On && !s.pointer, (s.phase == Phase::Ended).then_some(s.taken)),
            None => (false, false, None),
        };
        let state =
            |c: crate::ControlState, _| DragState { dragging, hovered: c.hovered, focused: c.focused, focus_visible: c.focus_visible, disabled: c.disabled };
        let shown = crate::control::show_with_id(ui, id, disabled, true, PressConfig::BUTTON, state, content);
        let response = shown.response;
        let locale = crate::locale(&ctx);
        crate::a11y(&ctx, id, |n| {
            n.set_role(accesskit::Role::Button);
            n.set_label(label);
            if !disabled {
                n.set_description(if by_keys { locale.text().drag_to_cancel() } else { locale.text().drag_to_start() });
                n.add_action(accesskit::Action::Click);
            }
        });

        let (now, pass) = (ctx.input(|i| i.time), ctx.cumulative_pass_nr());
        let mut started = None;
        let key = id.with("pressed");
        if !disabled {
            if free && matches!(shown.activated, Some(PointerType::Keyboard | PointerType::Virtual)) {
                started = Some((false, false));
            }
            let touch = ctx.input(|i| i.any_touches());
            if crate::press::primary_down_plain(&ctx) && response.is_pointer_button_down_on() && !crate::press::on_part(&response) {
                if let Some(at) = ctx.input(|i| i.pointer.press_origin()) {
                    ctx.data_mut(|d| d.insert_temp(key, Pressed { at, since: now, off: false }));
                }
            }
            if let Some(mut p) = ctx.data(|d| d.get_temp::<Pressed>(key)) {
                let far = ctx.input(|i| i.pointer.interact_pos()).is_some_and(|to| to.distance(p.at) > FAR);
                if !crate::press::primary_held(&ctx, ui.layer_id()) {
                    ctx.data_mut(|d| d.remove::<Pressed>(key));
                } else if !p.off {
                    p.off = far || !free;
                    if touch {
                        ctx.request_repaint_after(std::time::Duration::from_secs_f64((LONG - (now - p.since)).max(0.0)));
                    }
                    ctx.data_mut(|d| d.insert_temp(key, p));
                    let begins = if touch { !far && now - p.since >= LONG } else { far };
                    if begins && free {
                        started = Some((true, touch));
                    }
                }
            }
        }
        if let Some((pointer, touch)) = started {
            ctx.data_mut(|d| d.remove::<Pressed>(key));
            if pointer {
                // Nothing else is dragged with it, such as the page by a finger.
                ctx.set_dragged_id(id);
            }
            let session = Session {
                source: id,
                source_rect: response.rect,
                source_seen: pass,
                payload: Arc::new(payload),
                pointer,
                touch,
                phase: Phase::On,
                over: None,
                over_since: now,
                held: false,
                placed: false,
                taken: false,
                stopped: false,
                armed: false,
                viewport: ctx.viewport_id(),
                pass,
                waiting: vec![],
                targets: vec![],
                coming: vec![],
            };
            session.say(&ctx, |t| t.drag_started().into_owned());
            lock(&shared).session = Some(session);
            ctx.request_repaint();
        } else if let Some(s) = lock(&shared).session.as_mut().filter(|s| s.source == id) {
            let under = !crate::host::at_actions_allowed(&ctx, ui.layer_id());
            (s.source_rect, s.source_seen, s.stopped) = (response.rect, pass, disabled || under);
        }
        if dragging && !by_keys {
            ctx.set_cursor_icon(CursorIcon::Grabbing);
        } else if response.hovered() && !disabled && !is_dragging(&ctx) {
            ctx.set_cursor_icon(CursorIcon::Grab);
        }
        let mouse = matches!(shown.activated, Some(PointerType::Mouse | PointerType::Touch | PointerType::Pen));
        DragOutput { response, started: started.is_some(), ended, clicked: mouse && free, inner: shown.inner }
    }
}

// --- Target -------------------------------------------------------------------------------------

/// A place to drop something, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DropState {
    /// Something is being dragged that it takes.
    pub possible: bool,
    /// It is over this place: letting go drops it here.
    pub over: bool,
    /// It is there by the keyboard, or has the focus after that: show a ring.
    pub focus_visible: bool,
}

/// What happened this frame.
#[derive(Debug)]
pub struct DropOutput<T, R> {
    /// Its response.
    pub response: Response,
    /// What was dropped here, once.
    pub dropped: Option<Arc<T>>,
    /// Something is held over it for a while, once: to open a folder, or to show a tab.
    pub held: bool,
    /// What your content closure returned.
    pub inner: R,
}

type Accepts<'a, T> = Box<dyn Fn(&T) -> bool + 'a>;

/// A place named `label` for a value of the type `T`.
pub struct DropTarget<'a, T> {
    label: String,
    accepts: Option<Accepts<'a, T>>,
    disabled: bool,
}

impl<'a, T: Any + Send + Sync> DropTarget<'a, T> {
    /// A place that takes every `T`.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), accepts: None, disabled: false }
    }

    /// Only some of them.
    pub fn accepts(mut self, accepts: impl Fn(&T) -> bool + 'a) -> Self {
        self.accepts = Some(Box::new(accepts));
        self
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Lay it out with `content`, which may have other controls and places to drop.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &DropState) -> R) -> DropOutput<T, R> {
        let Self { label, accepts, disabled } = self;
        let ctx = ui.ctx().clone();
        let disabled = disabled || !ui.is_enabled();
        let id = crate::control::stable_id(ui, ("bisque::drop_target", &label));
        let mut place = Place::<T>::begin(ui, id, disabled, |p| accepts.as_ref().is_none_or(|a| a(p)));
        // Afterwards it keeps the focus until that goes on, to what is in it.
        let focused = !disabled && ctx.memory(|m| m.has_focus(id));
        place.state.focus_visible |= focused && crate::modality::focus_visible(&ctx);
        let state = place.state;
        let inner = ui.scope_builder(UiBuilder::new().scope_id(id).sense(place.sense(focused)), |ui| content(ui, &state));
        let response = inner.response;
        let (dropped, held) = place.end(ui, id, label, response.rect);
        crate::a11y(&ctx, id, |n| {
            if disabled {
                n.set_disabled();
            }
        });
        DropOutput { response, dropped, held, inner: inner.inner }
    }
}

/// One place, before and after it is laid out.
pub(crate) struct Place<T> {
    pub state: DropState,
    /// By mouse or finger.
    pointer: bool,
    dropped: Option<Arc<T>>,
    /// How many places came before it: those in it come after.
    at: usize,
}

impl<T: Any + Send + Sync> Place<T> {
    pub(crate) fn begin(ui: &Ui, id: Id, disabled: bool, accepts: impl FnOnce(&T) -> bool) -> Self {
        let (ctx, shared) = (ui.ctx(), shared(ui.ctx()));
        let mut place = Self { state: DropState::default(), pointer: true, dropped: None, at: 0 };
        // (What is below a modal dialog is out of reach.)
        if disabled || !crate::host::at_actions_allowed(ctx, ui.layer_id()) {
            return place;
        }
        let payload = lock(&shared).session.as_ref().filter(|s| s.viewport == ctx.viewport_id()).map(|s| s.payload.clone());
        // (The app's own `accepts` may ask whether something is dragged: not while it is locked.)
        let Some(payload) = payload.and_then(|p| p.downcast::<T>().ok()).filter(|p| accepts(p)) else { return place };
        if let Some(s) = lock(&shared).session.as_mut() {
            (place.pointer, place.at) = (s.pointer, s.coming.len());
            let possible = s.phase == Phase::On;
            let over = possible && s.over == Some(id);
            place.state = DropState { possible, over, focus_visible: over && !s.pointer };
            if s.phase == Phase::Dropped(id) && !s.taken {
                s.taken = true;
                place.dropped = Some(payload);
            }
        }
        place
    }

    pub(crate) fn dropped(&self) -> Option<&T> {
        self.dropped.as_deref()
    }

    /// By the keyboard the focus goes there.
    pub(crate) fn sense(&self, focused: bool) -> Sense {
        if self.state.possible && !self.pointer || focused {
            Sense::focusable_noninteractive()
        } else {
            Sense::hover()
        }
    }

    /// It is at `rect`. What was dropped on it, and whether something is held over it for long.
    pub(crate) fn end(self, ui: &Ui, id: Id, label: String, rect: Rect) -> (Option<Arc<T>>, bool) {
        let Self { state, pointer, dropped, at } = self;
        let ctx = ui.ctx();
        let by_keys = state.possible && !pointer;
        let locale = crate::locale(ctx);
        crate::a11y(ctx, id, |n| {
            n.set_role(if by_keys { accesskit::Role::Button } else { accesskit::Role::Group });
            n.set_label(label);
            n.set_bounds(crate::bounds(rect));
            if by_keys {
                n.set_description(locale.text().drop_here());
                n.add_action(accesskit::Action::Click);
                n.add_action(accesskit::Action::Focus);
            }
        });
        let mut held = false;
        // By the keyboard also what is scrolled away.
        let reached = if pointer { rect.intersect(ui.clip_rect()) } else { rect };
        if state.possible && reached.is_positive() {
            let now = ctx.input(|i| i.time);
            if let Some(s) = lock(&shared(ctx)).session.as_mut() {
                s.coming.insert(at.min(s.coming.len()), (Target { id, rect: core_rect(reached) }, ui.layer_id()));
                if state.over && pointer && !s.held {
                    let left = HELD - (now - s.over_since);
                    held = left <= 0.0;
                    s.held = held;
                    if !held {
                        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
                    }
                }
            }
        }
        if state.over && !pointer {
            crate::reveal_focus(ui, id, rect);
        }
        (dropped, held)
    }
}

// --- Around them ---------------------------------------------------------------------------------

/// What follows the pointer while a `T` is dragged with it. Call it once per frame, anywhere.
pub fn drag_preview<T: Any + Send + Sync, R>(ctx: &Context, content: impl FnOnce(&mut Ui, &T) -> R) -> Option<R> {
    let payload = match lock(&shared(ctx)).session.as_ref() {
        Some(s) if s.pointer && s.phase == Phase::On => s.payload.clone().downcast::<T>().ok()?,
        _ => return None,
    };
    let at = ctx.input(|i| i.pointer.latest_pos())?;
    let area = egui::Area::new(Id::unique("bisque::drag_preview")).order(egui::Order::Tooltip).interactable(false).constrain(false);
    Some(area.fixed_pos(at + Vec2::splat(10.0)).show(ctx, |ui| content(ui, &payload)).inner)
}

/// Inside a scroll area: near its edge, a drag scrolls it, the faster the nearer.
pub fn scroll_while_dragging(ui: &Ui) {
    let ctx = ui.ctx();
    if !lock(&shared(ctx)).session.as_ref().is_some_and(|s| s.pointer && s.phase == Phase::On) {
        return;
    }
    let view = ui.clip_rect();
    let Some(at) = ctx.input(|i| i.pointer.latest_pos()).filter(|p| view.contains(*p)) else { return };
    let by = Vec2::new(push(at.x, view.x_range()), push(at.y, view.y_range()));
    if by != Vec2::ZERO {
        ui.scroll_with_delta_animation(by * ctx.input(|i| i.stable_dt).min(0.1), egui::style::ScrollAnimation::none());
        ctx.request_repaint();
    }
}

/// How fast to scroll for a pointer at `at`, in points per second: up to 600.
fn push(at: f32, view: egui::Rangef) -> f32 {
    let edge = EDGE.min(view.span() / 4.0).max(1.0);
    let (start, end) = (view.min + edge - at, at - (view.max - edge));
    600.0 * (start.max(0.0) - end.max(0.0)) / edge
}
