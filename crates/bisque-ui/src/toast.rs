//! Toasts: short messages that appear above the page and leave on their own (React Aria
//! `useToastRegion`/`useToast`, Base UI Toast, Radix Toast). The queue and its timers are
//! [`bisque_core::toast::ToastQueue`]; this adds the region, focus, keys and speech.
//!
//! - **Speech:** each toast is announced when added, politely, or assertively for
//!   [`Priority::High`] (Base UI priority; errors), through the shared live regions.
//! - **Region:** a `region` landmark named "Notifications" (Base UI), shown while there are
//!   toasts. **F6** moves focus to it and, from inside, back where it was (React Aria, Base UI).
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
    /// The region's rectangle last frame.
    rect: Option<Rect>,
    /// Where focus was before it entered the region.
    before: Option<Id>,
    /// A focused toast closed at this index: focus goes to its replacement.
    refocus: Option<usize>,
    blurred: bool,
    /// Focus at the end of last frame (egui drops focus on Escape before widgets run).
    last_focus: Option<Id>,
}

/// The app's toasts. See the module docs.
pub struct Toasts<T> {
    id: Id,
    queue: ToastQueue<Entry<T>>,
    added: Vec<(String, Politeness)>,
}

impl<T> Toasts<T> {
    /// Toasts showing at most `max_visible` at once (Base UI: 3); the rest wait.
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, max_visible: usize) -> Self {
        Self { id: Id::unique(("bisque::toasts", id_salt)), queue: ToastQueue::new(max_visible), added: Vec::new() }
    }

    /// Add a toast saying `text` (announced, and its accessible name); paint it from `content`.
    pub fn add(&mut self, ctx: &Context, text: impl Into<String>, content: T, options: ToastOptions) -> u64 {
        let text = text.into();
        let politeness = match options.priority {
            Priority::Normal => Politeness::Polite,
            Priority::High => Politeness::Assertive,
        };
        self.added.push((text.clone(), politeness));
        let now = ctx.input(|i| i.time);
        ctx.request_repaint();
        self.queue.add(Entry { text, priority: options.priority, content }, options.timeout, now)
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
        LayerId::new(Order::Foreground, self.id)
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
        if !focus_inside {
            mem.before = focused;
        }
        let window_focused = ctx.input(|i| {
            for e in &i.events {
                if let egui::Event::WindowFocused(f) = e {
                    mem.blurred = !*f;
                }
            }
            i.focused && !mem.blurred
        });

        // F6: into the region, and back.
        if !self.queue.is_empty() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F6)) {
            if focus_inside {
                if let Some(back) = mem.before.filter(|b| crate::host::widget_exists(ctx, *b)) {
                    ctx.memory_mut(|m| m.request_focus(back));
                } else {
                    ctx.memory_mut(|m| m.surrender_focus(focused.unwrap_or(Id::NULL)));
                }
            } else {
                ctx.memory_mut(|m| m.request_focus(self.id.with("region")));
            }
        }

        // Escape closes the focused toast (or the newest, with focus on the region itself).
        let focused_toast = focused.filter(|_| focus_inside).and_then(|f| self.toast_of(ctx, f));
        if focus_inside && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            let target = focused_toast.or_else(|| self.queue.visible().first().map(|t| t.key));
            if let Some(key) = target {
                self.close_focused(ctx, key, focused_toast, &mut mem, &mut closed, now);
            }
        }

        // Pause: pointer over the region, focus in it, window in the background.
        let hovered = ctx.input(|i| i.pointer.latest_pos()).is_some_and(|p| mem.rect.is_some_and(|r| r.contains(p)) && ctx.layer_id_at(p) == Some(layer));
        self.queue.set_paused(hovered || focus_inside || !window_focused, now);
        for key in self.queue.tick(now) {
            closed.push(key);
        }

        if self.queue.is_empty() {
            mem.rect = None;
            if let Some(back) = mem.refocus.take().and(mem.before).filter(|b| crate::host::widget_exists(ctx, *b)) {
                ctx.memory_mut(|m| m.request_focus(back));
            }
            ctx.data_mut(|d| d.insert_temp(mem_id, mem));
            return closed;
        }

        // Focus to the toast that took a closed one's place.
        if let Some(index) = mem.refocus.take() {
            let visible = self.queue.visible();
            let i = index.min(visible.len() - 1);
            ctx.memory_mut(|m| m.request_focus(self.toast_id(visible[i].key)));
        }

        crate::host::keep_overlays_open_on(ctx, layer);
        let close_label = strings.text().close().into_owned();
        let region_label = strings.text().notifications().into_owned();
        let region_id = self.id.with("region");
        let mut requests = Vec::new();
        let toast_ids: Vec<(u64, Id)> = self.queue.visible().iter().map(|t| (t.key, self.toast_id(t.key))).collect();
        let shown = Area::new(self.id).order(Order::Foreground).anchor(anchor, offset).show(ctx, |ui| {
            let builder = UiBuilder::new()
                .scope_id(region_id)
                .sense(Sense::focusable_noninteractive())
                .accessibility_role(Role::Region)
                .accessibility_label(region_label);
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
            });
        });
        mem.rect = Some(shown.response.rect);
        for key in requests {
            let focused_toast = focused_toast.or_else(|| focused.and_then(|f| self.toast_of(ctx, f)));
            self.close_focused(ctx, key, focused_toast, &mut mem, &mut closed, now);
        }
        mem.last_focus = ctx.memory(|m| m.focused());
        if let Some(deadline) = self.queue.next_deadline() {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((deadline - now).max(0.0)));
        }
        ctx.data_mut(|d| d.insert_temp(mem_id, mem));
        closed
    }

    fn toast_id(&self, key: u64) -> Id {
        self.id.with(("toast", key))
    }

    /// The toast whose rectangle (last frame) holds widget `id`.
    fn toast_of(&self, ctx: &Context, id: Id) -> Option<u64> {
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

fn remaining<T>(toast: &Toast<T>, now: f64) -> Option<f64> {
    toast.remaining(now).or(toast.timeout)
}
