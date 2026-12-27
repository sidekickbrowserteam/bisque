//! Toasts: short messages that appear above the page and leave on their own (React Aria
//! `useToastRegion`/`useToast`, Base UI Toast, Radix Toast). The queue and its timers are
//! [`bisque_core::toast::ToastQueue`]; this adds the region, focus, keys and speech.
//!
//! - **Speech:** each toast is announced when added, politely, or assertively for
//!   [`Priority::High`] (Base UI priority; errors), through the shared live regions.
//! - **Region:** a `region` landmark named "Notifications" (Base UI), shown while there are
//!   toasts. **F6** moves focus to it and, from inside, back where it was (React Aria, Base UI);
//!   with several groups of toasts, through them in the order they are shown, then back.
//!   **Shift+F6** goes the other way round (React Aria).
//!   Each toast is a non-modal `dialog` (`alertdialog` for high priority) that can take focus
//!   (React Aria).
//! - **Timers** pause while the pointer is over the region, focus is in it, or the window is in
//!   the background (WCAG 2.2.1); a timed toast stays at least 5 s.
//! - **Escape** closes the focused toast. When a focused toast closes, focus moves to the toast
//!   now in its place, or back to where it was before the region if none is left (React Aria).
//! - A press on a toast never closes a popover or menu.

use bisque_core::announce::Politeness;
use bisque_core::toast::{Toast, ToastQueue, DEFAULT_TIMEOUT};
use egui::accesskit::Role;
use egui::{Align2, Area, Context, Id, Key, LayerId, Modifiers, Order, Rect, Sense, Ui, UiBuilder, Vec2};

use crate::button::{Button, ButtonOutput, ButtonState};

/// How urgent a toast is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Priority {
    /// Announced politely; a `dialog`.
    #[default]
    Normal,
    /// Announced at once, interrupting (errors); an `alertdialog`.
    High,
}

/// Options for [`Toasts::add`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToastOptions {
    /// Seconds it stays once shown (at least 5); `None`: until closed (use it for toasts with
    /// actions).
    pub timeout: Option<f64>,
    /// How urgent it is.
    pub priority: Priority,
}

impl Default for ToastOptions {
    fn default() -> Self {
        Self { timeout: Some(DEFAULT_TIMEOUT), priority: Priority::Normal }
    }
}

#[derive(Clone, Debug)]
struct Entry<T> {
    text: String,
    priority: Priority,
    content: T,
}

/// One toast's parts, for the paint closure.
pub struct ToastParts<'a, T> {
    /// Its key.
    pub key: u64,
    /// What you added.
    pub content: &'a T,
    /// Its accessible text.
    pub text: &'a str,
    /// Its priority.
    pub priority: Priority,
    /// Seconds left (`None`: until closed).
    pub remaining: Option<f64>,
    close: bool,
    close_label: String,
}

impl<T> ToastParts<'_, T> {
    /// Its close button, named "Close" (translated by the locale's strings).
    pub fn close<R>(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ButtonState) -> R) -> ButtonOutput<R> {
        let label = self.close_label.clone();
        self.action(ui, label, content)
    }

    /// An action button ("Undo"): closes the toast when pressed (React Spectrum).
    pub fn action<R>(&mut self, ui: &mut Ui, label: impl Into<String>, content: impl FnOnce(&mut Ui, &ButtonState) -> R) -> ButtonOutput<R> {
        let out = Button::new(label).show(ui, content);
        if out.pressed.is_some() {
            self.close = true;
        }
        out
    }

    /// Close it from your own code.
    pub fn request_close(&mut self) {
        self.close = true;
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Mem {
    /// How high all of them are together, also what is scrolled out of view.
    high: f32,
    /// The region's rectangle last frame.
    rect: Option<Rect>,
    /// Where focus was before it entered the region.
    before: Option<Id>,
    /// And that widget's layer: a dialog it is in may close meanwhile.
    before_layer: Option<LayerId>,
    /// The focus was here last time.
    here: bool,
    /// `before` and its layer, while a dialog that opened over the toasts has the focus.
    earlier: Option<(Option<Id>, Option<LayerId>)>,
    /// A focused toast closed at this index: focus goes to its replacement.
    refocus: Option<usize>,
    /// Focus goes back to where it was before.
    back: bool,
    /// Focus was in the region last frame.
    inside: bool,
    /// The toast it was in, and its index.
    at: Option<(u64, usize)>,
    blurred: bool,
    /// Focus at the end of last frame (egui drops focus on Escape before widgets run).
    last_focus: Option<Id>,
}

/// The app's toasts. See the module docs.
pub struct Toasts<T> {
    id: Id,
    queue: ToastQueue<Entry<T>>,
    added: Vec<(String, Politeness)>,
    label: Option<String>,
}

impl<T> Toasts<T> {
    /// Toasts showing at most `max_visible` at once (Base UI: 3); the rest wait.
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, max_visible: usize) -> Self {
        Self { id: Id::unique(("bisque::toasts", id_salt)), queue: ToastQueue::new(max_visible), added: Vec::new(), label: None }
    }

    /// Add a toast saying `text` (announced, and its accessible name); paint it from `content`.
    pub fn add(&mut self, ctx: &Context, text: impl Into<String>, content: T, options: ToastOptions) -> u64 {
        let text = text.into();
        self.added.push((text.clone(), politeness(options.priority)));
        let now = ctx.input(|i| i.time);
        ctx.request_repaint();
        self.queue.add(Entry { text, priority: options.priority, content }, options.timeout, now)
    }

    /// Change a toast ("Saving…" becomes "Saved"): it keeps its place, the new `text` is
    /// announced, its time starts again. `false` if it has closed meanwhile: it doesn't come back.
    pub fn update(&mut self, ctx: &Context, key: u64, text: impl Into<String>, content: T, options: ToastOptions) -> bool {
        let text = text.into();
        let now = ctx.input(|i| i.time);
        let there = self.queue.update(key, Entry { text: text.clone(), priority: options.priority, content }, options.timeout, now);
        if there {
            self.added.push((text, politeness(options.priority)));
            ctx.request_repaint();
        }
        there
    }

    /// Close every toast, shown and waiting.
    pub fn close_all(&mut self, ctx: &Context) {
        self.queue.clear();
        ctx.request_repaint();
    }

    /// Show at most `max_visible` at once from now on.
    pub fn set_max_visible(&mut self, ctx: &Context, max_visible: usize) {
        self.queue.set_max_visible(max_visible, ctx.input(|i| i.time));
        ctx.request_repaint();
    }

    /// The region's name (default: "Notifications", translated by the locale's strings).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Close a toast.
    pub fn close(&mut self, ctx: &Context, key: u64) -> bool {
        ctx.request_repaint();
        self.queue.close(key, ctx.input(|i| i.time))
    }

    /// Keys of every toast, shown and waiting, newest first.
    pub fn keys(&self) -> Vec<u64> {
        self.queue.all().iter().map(|t| t.key).collect()
    }

    /// Keys of the toasts shown, newest first.
    pub fn visible(&self) -> Vec<u64> {
        self.queue.visible().iter().map(|t| t.key).collect()
    }

    /// Are the timers paused now?
    pub fn is_paused(&self) -> bool {
        self.queue.is_paused()
    }

    /// The region's layer (for your own hit tests).
    pub fn layer(&self) -> LayerId {
        // Above dialogs, also when a press raises one: they work while a modal one is open.
        LayerId::new(Order::Tooltip, self.id)
    }

    /// Show them in the plain look ([`crate::plain::toast`]), at the bottom right (every frame). See [`Toasts::show`].
    pub fn ui(&mut self, ctx: &Context) -> Vec<u64> {
        self.show(ctx, Align2::RIGHT_BOTTOM, Vec2::splat(-16.0), crate::plain::toast)
    }

    /// Show them at `anchor` of the screen, `offset` inside it (every frame). Each toast is laid
    /// out by `paint`. Returns the keys closed this frame (timed out, Escape, close or action).
    pub fn show(&mut self, ctx: &Context, anchor: Align2, offset: Vec2, mut paint: impl FnMut(&mut Ui, &mut ToastParts<'_, T>)) -> Vec<u64> {
        let mem_id = self.id.with("mem");
        let mut mem: Mem = ctx.data(|d| d.get_temp(mem_id)).unwrap_or_default();
        let layer = self.layer();
        let strings = crate::locale::locale(ctx);
        let now = ctx.input(|i| i.time);
        let mut closed = Vec::new();

        for (text, politeness) in self.added.drain(..) {
            crate::host::announce(ctx, text, politeness);
        }

        // Where focus is: in the region (on it or a toast), or outside.
        let escape = ctx.input(|i| i.key_pressed(Key::Escape));
        let focused = ctx.memory(|m| m.focused()).or(mem.last_focus.filter(|_| escape));
        let focus_inside = focused.is_some_and(|f| crate::host::layer_of(ctx, f) == Some(layer));
        let hovered = ctx.input(|i| i.pointer.latest_pos()).is_some_and(|p| mem.rect.is_some_and(|r| r.contains(p)) && ctx.layer_id_at(p) == Some(layer));
        if let Some(f) = focused.filter(|_| focus_inside) {
            // Back from a dialog that opened meanwhile: where it was before that still counts.
            let back = !mem.here && crate::host::lock(&crate::host::host(ctx)).closed.iter().any(|(_, to, _)| *to == Some(f));
            if let Some((before, layer)) = mem.earlier.take().filter(|_| back) {
                (mem.before, mem.before_layer) = (before, layer);
            }
            mem.here = true;
        }
        // (A press on a toast first takes the focus from a text field.)
        if !focus_inside && (focused.is_some() || !hovered) {
            // (With Tab it is on its way from there to here, and egui says it is nowhere.)
            let tab = ctx.input(|i| i.key_pressed(Key::Tab));
            if std::mem::take(&mut mem.here) {
                mem.earlier = Some((mem.before, mem.before_layer));
            }
            let from = crate::host::lock(&crate::host::host(ctx)).had_focus.filter(|f| tab && crate::host::layer_of(ctx, *f) != Some(layer));
            mem.before = focused.or(from);
            mem.before_layer = mem.before.and_then(|f| crate::host::layer_of(ctx, f));
            if mem.before_layer.is_some_and(|l| l.order == Order::Background) {
                mem.earlier = None;
            }
        }
        // The focused toast is gone, or waits (closed or limited by the app).
        if let Some((_, index)) = mem.at.take().filter(|(key, _)| !focus_inside && focused.is_none() || self.queue.visible().iter().all(|t| t.key != *key)) {
            mem.refocus = Some(index);
        }
        let window_focused = ctx.input(|i| {
            for e in &i.events {
                if let egui::Event::WindowFocused(f) = e {
                    mem.blurred = !*f;
                }
            }
            i.focused && !mem.blurred
        });

        // F6: into the region, on to the next group of toasts, and back.
        let groups = crate::host::lock(&crate::host::host(ctx)).toasts_prev.clone();
        let in_another = !focus_inside && focused.and_then(|f| crate::host::layer_of(ctx, f)).is_some_and(|l| groups.contains(&l));
        let backwards = ctx.input(|i| i.modifiers.shift);
        // Backwards from the page, the last group answers.
        let mine = focus_inside || !backwards || groups.last().is_none_or(|l| *l == layer);
        if !self.queue.is_empty() && !in_another && mine && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F6)) {
            let at = groups.iter().position(|l| *l == layer).filter(|_| focus_inside);
            let next = at.and_then(|i| if backwards { i.checked_sub(1) } else { Some(i + 1) }).and_then(|i| groups.get(i));
            if let Some(next) = next {
                // It gives the focus back to where it was before the first group.
                let (before, layer) = (mem.before, mem.before_layer);
                visit(ctx, before.map(|f| (*next, f)));
                ctx.data_mut(|d| {
                    let theirs = d.get_temp_mut_or_default::<Mem>(next.id.with("mem"));
                    (theirs.before, theirs.before_layer, theirs.inside) = (before, layer, true);
                });
                ctx.memory_mut(|m| m.request_focus(next.id.with("region")));
            } else if focus_inside {
                give_back(ctx, &mem);
            } else {
                visit(ctx, focused.map(|f| (layer, f)));
                ctx.memory_mut(|m| m.request_focus(self.id.with("region")));
            }
        }

        // Escape closes the focused toast (or the newest, with focus on the region itself).
        let focused_toast = focused.filter(|_| focus_inside).and_then(|f| self.toast_of(ctx, f));
        if focus_inside && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            let target = focused_toast.or_else(|| self.queue.visible().first().map(|t| t.key));
            if focused_toast.is_none() {
                // Stay on the region: egui drops the focus on Escape.
                ctx.memory_mut(|m| m.request_focus(self.id.with("region")));
            }
            if let Some(key) = target {
                self.close_focused(ctx, key, focused_toast, &mut mem, &mut closed, now);
            }
        }

        // Pause: pointer over the region, focus in it, window in the background.
        self.queue.set_paused(hovered || focus_inside || !window_focused, now);
        for key in self.queue.tick(now) {
            closed.push(key);
        }

        if self.queue.is_empty() {
            mem.rect = None;
            if mem.refocus.take().is_some() || std::mem::take(&mut mem.back) || mem.inside {
                give_back(ctx, &mem);
            }
            mem.inside = false;
            ctx.data_mut(|d| d.insert_temp(mem_id, mem));
            return closed;
        }

        if std::mem::take(&mut mem.back) {
            give_back(ctx, &mem);
        }
        // Focus to the toast that took a closed one's place.
        if let Some(index) = mem.refocus.take() {
            let visible = self.queue.visible();
            let i = index.min(visible.len() - 1);
            ctx.memory_mut(|m| m.request_focus(self.toast_id(visible[i].key)));
        }

        crate::host::keep_overlays_open_on(ctx, layer);
        crate::host::lock(&crate::host::host(ctx)).toasts.push(layer);
        let close_label = strings.text().close().into_owned();
        let region_label = self.label.clone().unwrap_or_else(|| strings.text().notifications().into_owned());
        let region_id = self.id.with("region");
        let mut requests = Vec::new();
        let toast_ids: Vec<(u64, Id)> = self.queue.visible().iter().map(|t| (t.key, self.toast_id(t.key))).collect();
        let room = (ctx.content_rect().height() - 2.0 * offset.y.abs()).max(1.0);
        let mut size = Vec2::new(0.0, mem.high);
        let shown = Area::new(self.id).order(layer.order).anchor(anchor, offset).show(ctx, |ui| {
            let again = crate::overlay::wrap_in_window(ui, self.id, true);
            let mut builder = UiBuilder::new()
                .scope_id(region_id)
                .sense(Sense::focusable_noninteractive())
                .accessibility_role(Role::Region)
                .accessibility_label(region_label);
            builder.sizing_pass = again.then_some(true);
            // More than the window holds (long ones in a low window): they scroll, the newest in view.
            crate::overlay::fit(ui, Vec2::new(f32::INFINITY, room), &mut size, focus_inside, false, |ui| {
                ui.scope_builder(builder, |ui| {
                    for (toast, (key, tid)) in self.queue.visible().iter().zip(&toast_ids) {
                        let entry = &toast.content;
                        let role = match entry.priority {
                            Priority::Normal => Role::Dialog,
                            Priority::High => Role::AlertDialog,
                        };
                        let mut parts = ToastParts {
                            key: *key,
                            content: &entry.content,
                            text: &entry.text,
                            priority: entry.priority,
                            remaining: remaining(toast, now),
                            close: false,
                            close_label: close_label.clone(),
                        };
                        let b = UiBuilder::new()
                            .scope_id(*tid)
                            .sense(Sense::focusable_noninteractive())
                            .accessibility_role(role)
                            .accessibility_label(entry.text.clone());
                        let inner = ui.scope_builder(b, |ui| paint(ui, &mut parts));
                        let rect = inner.response.rect;
                        let text = entry.text.clone();
                        let alert = entry.priority == Priority::High;
                        crate::a11y(ui.ctx(), inner.response.id, |n| {
                            n.set_bounds(crate::bounds(rect));
                            if alert {
                                n.set_description(text);
                            }
                        });
                        if parts.close {
                            requests.push(*key);
                        }
                    }
                    crate::place_of(ui);
                })
            });
        });
        mem.high = size.y;
        crate::overlay::follow_content(ctx, self.id, size.y);
        mem.rect = Some(shown.response.rect);
        let focused_now = ctx.memory(|m| m.focused());
        for key in requests {
            let focused_toast = focused_toast.or_else(|| focused_now.and_then(|f| self.toast_of(ctx, f)));
            if focused_toast == Some(key) && !crate::modality::focus_visible(ctx) {
                // With the mouse: nobody is in the toasts, whose timers would stand still (Base UI).
                self.queue.close(key, now);
                closed.push(key);
                mem.back = true;
                ctx.request_repaint();
                continue;
            }
            self.close_focused(ctx, key, focused_toast, &mut mem, &mut closed, now);
        }
        mem.last_focus = ctx.memory(|m| m.focused());
        mem.inside = mem.last_focus.is_some_and(|f| crate::host::layer_of(ctx, f) == Some(layer) || self.region_or_toast(f));
        mem.at = mem.last_focus.filter(|_| mem.inside).and_then(|f| self.toast_of(ctx, f)).and_then(|key| {
            let index = self.queue.visible().iter().position(|t| t.key == key)?;
            Some((key, index))
        });
        if let Some(deadline) = self.queue.next_deadline() {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((deadline - now).max(0.0)));
        }
        ctx.data_mut(|d| d.insert_temp(mem_id, mem));
        closed
    }

    fn region_or_toast(&self, id: Id) -> bool {
        id == self.id.with("region") || self.queue.visible().iter().any(|t| self.toast_id(t.key) == id)
    }

    fn toast_id(&self, key: u64) -> Id {
        self.id.with(("toast", key))
    }

    /// The toast whose rectangle (last frame) holds widget `id`.
    fn toast_of(&self, ctx: &Context, id: Id) -> Option<u64> {
        // The region is in none of them, though its middle is.
        if id == self.id.with("region") {
            return None;
        }
        let rect = ctx.viewport(|v| v.prev_pass.widgets.get(id).map(|w| w.rect))?;
        self.queue.visible().iter().map(|t| t.key).find(|k| {
            let tid = self.toast_id(*k);
            tid == id || ctx.viewport(|v| v.prev_pass.widgets.get(tid).map(|w| w.rect)).is_some_and(|r| r.contains(rect.center()))
        })
    }

    fn close_focused(&mut self, ctx: &Context, key: u64, focused_toast: Option<u64>, mem: &mut Mem, closed: &mut Vec<u64>, now: f64) {
        let index = self.queue.visible().iter().position(|t| t.key == key);
        if self.queue.close(key, now) {
            closed.push(key);
            if focused_toast == Some(key) {
                mem.refocus = index;
            }
            ctx.request_repaint();
        }
    }
}

/// F6 went into the toasts from there (see `Host::visit`).
fn visit(ctx: &Context, from: Option<(LayerId, Id)>) {
    let host = crate::host::host(ctx);
    crate::host::lock(&host).visit = from;
}

/// The focus goes back to where it was; if the dialog it was in is gone, or goes in this frame, to what
/// opened that.
fn give_back(ctx: &Context, mem: &Mem) {
    let host = crate::host::host(ctx);
    let mut h = crate::host::lock(&host);
    let back = h.resolve_restore(ctx, mem.before, mem.before_layer);
    h.pending_focus = back.map(|b| (b, crate::host::layer_of(ctx, b)));
    drop(h);
    match back {
        Some(b) => ctx.memory_mut(|m| m.request_focus(b)),
        None => ctx.memory_mut(|m| {
            if let Some(f) = m.focused() {
                m.surrender_focus(f);
            }
        }),
    }
    ctx.request_repaint();
}

fn politeness(priority: Priority) -> Politeness {
    match priority {
        Priority::Normal => Politeness::Polite,
        Priority::High => Politeness::Assertive,
    }
}

fn remaining<T>(toast: &Toast<T>, now: f64) -> Option<f64> {
    toast.remaining(now).or(toast.timeout)
}
