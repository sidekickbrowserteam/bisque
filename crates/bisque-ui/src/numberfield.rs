//! Number field: a spinbutton you can type in, with optional increment and decrement buttons
//! (APG spinbutton; React Aria `useNumberField`; Base UI `NumberField`). Headless: you lay out
//! the input and the buttons where you like through [`Parts`], and paint them.
//!
//! - Typing is checked as you go: characters that can't become a number in this locale are
//!   refused (a minus only when the minimum allows one).
//! - The value changes on commit: Enter, leaving the field, a step, or assistive technology.
//!   Commit snaps to the step (counted from the minimum) and clamps; text that isn't a number
//!   reverts to the last value; an empty field means no value.
//! - Keys: Up/Down ± step, Shift+Up/Down and Page Up/Down ± a page, Home/End the minimum/maximum
//!   when there is one (otherwise they move the caret).
//! - The buttons step on press (a finger: when it is lifted, unless it scrolled) and repeat while held (after 400 ms, 600 ms for touch, then
//!   every 60 ms); they are not Tab stops and are disabled at the limits (APG).
//! - The wheel steps only while the field has focus and the pointer is over it; Ctrl+wheel
//!   (zoom) is left alone.

use bisque_core::number::{self, Separators};
use bisque_core::numberfield::{self as core, Bounds, Commit};
use bisque_core::PointerType;
use egui::{accesskit, Event, Frame, Id, Key, Response, Sense, TextEdit, Ui, UiBuilder};

/// The field, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NumberFieldState {
    /// The input has keyboard focus.
    pub focused: bool,
    /// It has focus and the user is on the keyboard: show a ring.
    pub focus_visible: bool,
    /// It can't be used.
    pub disabled: bool,
    /// It can be read and focused but not changed.
    pub read_only: bool,
}

/// One stepper button, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StepperState {
    /// The increment button (else decrement).
    pub increment: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// It is held down.
    pub pressed: bool,
    /// It can't be used (also at the limit).
    pub disabled: bool,
}

/// What happened this frame.
#[derive(Clone, Debug)]
pub struct NumberFieldOutput {
    /// The input's response.
    pub response: Option<Response>,
    /// The value changed, and how.
    pub changed: Option<PointerType>,
}

/// A number field named `label` over `value` (`None`: empty).
pub struct NumberField<'a> {
    label: String,
    value: &'a mut Option<f64>,
    bounds: Bounds,
    disabled: bool,
    read_only: bool,
    percent: bool,
    grouping: bool,
    wheel: bool,
    any: bool,
    decimals: Option<u32>,
}

/// A finger that moves this far before it stepped is scrolling (egui's limit for a click).
const SCROLLS: f32 = 6.0;

#[derive(Clone, Debug, Default)]
struct Mem {
    text: String,
    /// The value the text was last made from (to notice changes from outside).
    shown: Option<Option<f64>>,
    hold: Option<Hold>,
}

#[derive(Clone, Copy, Debug)]
struct Hold {
    up: bool,
    start: f64,
    done: u32,
    touch: bool,
    inside: bool,
}

impl<'a> NumberField<'a> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// A field named `label`.
    pub fn new(label: impl Into<String>, value: &'a mut Option<f64>) -> Self {
        Self {
            label: label.into(),
            value,
            bounds: Bounds::default(),
            disabled: false,
            read_only: false,
            percent: false,
            grouping: true,
            wheel: true,
            any: false,
            decimals: None,
        }
    }

    /// Bounds and step (default: none, none, 1).
    pub fn range(mut self, min: Option<f64>, max: Option<f64>, step: Option<f64>) -> Self {
        self.bounds = Bounds::new(min, max, step);
        self
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Focusable and readable, but not changeable.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Keep any number within the range, also between the steps (12.5 with a step of 1): the step
    /// is only for the arrows, the buttons and the wheel.
    pub fn any_number(mut self, any: bool) -> Self {
        self.any = any;
        self
    }

    /// Show at least this many decimals ("12.50"). With [`Self::any_number`] exactly this many,
    /// and what is typed is rounded to them; without it the step says how fine values are.
    pub fn decimals(mut self, decimals: u32) -> Self {
        self.decimals = Some(decimals);
        self
    }

    /// Show and read hundredths: the value 0.5 is "50%", typed with or without the sign.
    pub fn percent(mut self, percent: bool) -> Self {
        self.percent = percent;
        self
    }

    /// Thousands separators in the shown text (default on).
    pub fn grouping(mut self, grouping: bool) -> Self {
        self.grouping = grouping;
        self
    }

    /// Step with the wheel while focused (default on).
    pub fn wheel(mut self, wheel: bool) -> Self {
        self.wheel = wheel;
        self
    }

    /// Show it in the plain look, with its name above it ([`crate::plain::number_field`]).
    pub fn ui(self, ui: &mut Ui) -> NumberFieldOutput {
        let (label, width) = (self.label.clone(), crate::plain::field_width(ui));
        crate::plain::labelled(ui, &label, "", false, width, |ui| {
            self.show(ui, |ui, field| {
                crate::plain::number_field(ui, field, width);
            })
        })
    }

    /// Lay out the field: call [`Parts::input`] once, and the buttons if you want them.
    pub fn show(mut self, ui: &mut Ui, layout: impl FnOnce(&mut Ui, &mut Parts<'_>)) -> NumberFieldOutput {
        let ctx = ui.ctx().clone();
        let disabled = self.disabled || !ui.is_enabled();
        let id = crate::control::stable_id(ui, ("bisque::numberfield", &self.label));
        self.bounds.any = self.any;
        self.bounds.digits = self.decimals.map(|d| if self.percent { d + 2 } else { d });
        let seps = Separators::of(crate::locale(&ctx).tag());
        let mut mem: Mem = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let input_id = id.with("input");
        let focused = ctx.memory(|m| m.has_focus(input_id));
        // Repair a value from outside (out of range, off the grid, NaN) without reporting it.
        if let Some(v) = *self.value {
            *self.value = self.bounds.snap(v);
        }
        // Show the value unless the user is typing; a change from outside shows even then.
        if mem.shown != Some(*self.value) && (!focused || mem.shown.is_some()) {
            mem.text = core::text(*self.value, seps, &self.bounds, self.grouping, self.percent);
            mem.shown = Some(*self.value);
        }
        let by_mouse = mem.hold.is_some_and(|h| !h.touch);
        let mut parts = Parts { field: self, id, input_id, seps, disabled, mem, changed: None, response: None };
        layout(ui, &mut parts);
        let Parts { mem, changed, response, .. } = parts;
        // egui takes the focus from a text field when a click elsewhere ends, also on its buttons.
        if focused && !disabled && by_mouse && mem.hold.is_none() {
            ctx.memory_mut(|m| m.request_focus(input_id));
        }
        ctx.data_mut(|d| d.insert_temp(id, mem));
        if let (Some(r), Some(_)) = (&response, changed) {
            let mut r = r.clone();
            r.mark_changed();
            return NumberFieldOutput { response: Some(r), changed };
        }
        NumberFieldOutput { response, changed }
    }
}

/// The pieces of a [`NumberField`], laid out by you.
pub struct Parts<'p> {
    field: NumberField<'p>,
    id: Id,
    input_id: Id,
    seps: Separators,
    disabled: bool,
    mem: Mem,
    changed: Option<PointerType>,
    response: Option<Response>,
}

impl Parts<'_> {
    /// The field's state, for painting a frame around the input.
    pub fn state(&self, ui: &Ui) -> NumberFieldState {
        let focused = ui.ctx().memory(|m| m.has_focus(self.input_id));
        NumberFieldState {
            focused,
            focus_visible: focused && crate::modality::focus_visible(ui.ctx()),
            disabled: self.disabled,
            read_only: self.field.read_only,
        }
    }

    fn can_change(&self) -> bool {
        !self.disabled && !self.field.read_only
    }

    fn set(&mut self, v: Option<f64>, how: PointerType) {
        let v = v.and_then(|v| self.field.bounds.snap(v));
        if *self.field.value != v {
            *self.field.value = v;
            self.changed = Some(how);
        }
        self.mem.text = self.text_of(v);
        self.mem.shown = Some(v);
    }

    fn text_of(&self, v: Option<f64>) -> String {
        core::text(v, self.seps, &self.field.bounds, self.field.grouping, self.field.percent)
    }

    /// Something was typed that isn't the value yet.
    fn is_dirty(&self) -> bool {
        self.mem.shown != Some(*self.field.value) || self.mem.text != self.text_of(*self.field.value)
    }

    fn typed(&self) -> Commit {
        core::commit(&self.mem.text, self.seps, &self.field.bounds, self.field.percent)
    }

    /// The value as it would be if the typed text were committed.
    fn current(&self) -> Option<f64> {
        match self.typed() {
            _ if !self.is_dirty() => *self.field.value,
            Commit::Empty => None,
            Commit::Revert => *self.field.value,
            Commit::Value(v) => Some(v),
        }
    }

    /// Commit the typed text (Enter, blur, or before a step). Untouched text may show fewer
    /// decimals than the value has: it changes nothing.
    fn commit_text(&mut self, how: PointerType) {
        if !self.is_dirty() {
            return;
        }
        match self.typed() {
            Commit::Empty => self.set(None, how),
            Commit::Revert => self.set(*self.field.value, how),
            Commit::Value(v) => self.set(Some(v), how),
        }
    }

    fn step(&mut self, n: f64, how: PointerType) {
        if !self.can_change() || n == 0.0 {
            return;
        }
        // Typed but not committed text counts (Base UI "steps when input is dirty").
        self.commit_text(how);
        let to = self.field.bounds.step_by(*self.field.value, n);
        self.set(to, how);
    }

    /// The text input, `width` points wide (no frame: paint your own around it).
    pub fn input(&mut self, ui: &mut Ui, width: f32) -> Response {
        let ctx = ui.ctx().clone();
        let (id, input_id) = (self.id, self.input_id);
        let bounds = self.field.bounds;
        let had_focus = ctx.memory(|m| m.has_focus(input_id));

        // Keys we use, taken before the TextEdit sees them (with repeats).
        if had_focus && !self.disabled {
            let mut moves: Vec<f64> = Vec::new();
            let mut enter = false;
            let page = bounds.page() / bounds.step;
            ctx.input_mut(|i| {
                i.events.retain(|e| {
                    let Event::Key { key, pressed: true, modifiers, .. } = e else { return true };
                    if modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd {
                        return true;
                    }
                    let m = match key {
                        Key::ArrowUp if modifiers.shift => page,
                        Key::ArrowDown if modifiers.shift => -page,
                        Key::ArrowUp => 1.0,
                        Key::ArrowDown => -1.0,
                        Key::PageUp => page,
                        Key::PageDown => -page,
                        Key::Home if bounds.min.is_some() => f64::NEG_INFINITY,
                        Key::End if bounds.max.is_some() => f64::INFINITY,
                        Key::Enter => {
                            enter = true;
                            return false;
                        }
                        _ => return true,
                    };
                    moves.push(m);
                    false
                });
            });
            if enter && !self.field.read_only {
                self.commit_text(PointerType::Keyboard);
            }
            for m in moves {
                if m.is_infinite() {
                    if self.can_change() {
                        let to = if m > 0.0 { bounds.max } else { bounds.min };
                        self.commit_text(PointerType::Keyboard);
                        self.set(to, PointerType::Keyboard);
                    }
                } else {
                    self.step(m, PointerType::Keyboard);
                }
            }
        }

        // The wheel, only while focused and over the field.
        let rect_guess = ctx.data(|d| d.get_temp::<egui::Rect>(id.with("rect")));
        if had_focus && self.field.wheel && self.can_change() && rect_guess.is_some_and(|r| ui.rect_contains_pointer(r)) {
            let mut n = 0.0;
            ctx.input_mut(|i| {
                for e in &i.events {
                    if let Event::MouseWheel { delta, modifiers, .. } = e {
                        if !(modifiers.ctrl || modifiers.command) && delta.y != 0.0 {
                            n += delta.y.signum() as f64;
                        }
                    }
                }
                if n != 0.0 {
                    // The field took the wheel: nothing around it scrolls.
                    i.smooth_scroll_delta = egui::Vec2::ZERO;
                    i.events.retain(|e| !matches!(e, Event::MouseWheel { .. }));
                }
            });
            self.step(n, PointerType::Mouse);
        }

        // Assistive technology: Increment, Decrement, a numeric SetValue (a text one goes
        // through the TextEdit and is committed below).
        let at = crate::AtActions::read(&ctx, input_id);
        if self.can_change() {
            let n = f64::from(at.increment) - f64::from(at.decrement);
            self.step(n, PointerType::Virtual);
            if let Some(crate::SetValue::Number(v)) = at.set_value {
                self.set(Some(v), PointerType::Virtual);
            }
        }

        // The text field.
        if !self.disabled {
            // As egui's text field has it by itself.
            let keys = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
            crate::host::keep_keys(&ctx, input_id, keys);
        }
        crate::press::let_go_disabled(&ctx, input_id, self.disabled);
        let before = (self.mem.text.clone(), TextEdit::load_state(&ctx, input_id));
        let response = if self.field.read_only || self.disabled {
            let mut shown = self.mem.text.as_str();
            ui.add_enabled(
                !self.disabled,
                TextEdit::singleline(&mut shown).align(egui::Align2::LEFT_CENTER).id(input_id).frame(Frame::NONE).desired_width(width),
            )
        } else {
            ui.add(
                TextEdit::singleline(&mut self.mem.text)
                    .align(egui::Align2::LEFT_CENTER)
                    .id(input_id)
                    .frame(Frame::NONE)
                    .desired_width(width)
                    .return_key(None::<egui::KeyboardShortcut>),
            )
        };
        ctx.data_mut(|d| d.insert_temp(id.with("rect"), response.rect));
        crate::reveal_focus(ui, input_id, response.rect);
        if response.changed() && !self.field.read_only {
            let ok = number::is_partial(&self.mem.text, self.seps, bounds.allows_negative()) && (self.field.percent || !number::has_percent(&self.mem.text));
            if !ok {
                // Refuse the keystroke; the caret and the selection stay too.
                self.mem.text = before.0;
                if let Some(state) = before.1 {
                    state.store(&ctx, input_id);
                }
            }
        }
        if matches!(at.set_value, Some(crate::SetValue::Text(_))) && self.can_change() {
            self.commit_text(PointerType::Virtual);
        }
        if response.lost_focus() && !self.field.read_only {
            self.commit_text(PointerType::Keyboard);
        }
        // Keyboard focus selects the text (React Spectrum), so typing replaces it.
        if response.gained_focus() && !ctx.input(|i| i.pointer.any_pressed()) {
            if let Some(mut state) = TextEdit::load_state(&ctx, input_id) {
                let len = self.mem.text.chars().count();
                state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(len))));
                state.store(&ctx, input_id);
            }
        }

        // Accessibility: a spinbutton.
        let value = *self.field.value;
        let (label, disabled, read_only) = (self.field.label.clone(), self.disabled, self.field.read_only);
        let can_change = self.can_change();
        crate::a11y(&ctx, input_id, |n| {
            n.set_role(accesskit::Role::SpinButton);
            n.set_label(label);
            match value {
                Some(v) => n.set_numeric_value(v),
                None => n.clear_numeric_value(),
            }
            if let Some(m) = bounds.min {
                n.set_min_numeric_value(m);
            }
            if let Some(m) = bounds.max {
                n.set_max_numeric_value(m);
            }
            n.set_numeric_value_step(bounds.step);
            n.set_numeric_value_jump(bounds.page());
            if disabled {
                n.set_disabled();
            }
            if read_only {
                n.set_read_only();
            }
            if can_change {
                n.add_action(accesskit::Action::Increment);
                n.add_action(accesskit::Action::Decrement);
            }
        });
        self.response = Some(response.clone());
        response
    }

    /// The increment button, holding whatever `content` lays out.
    pub fn increment<R>(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &StepperState) -> R) -> R {
        self.stepper(ui, true, content)
    }

    /// The decrement button.
    pub fn decrement<R>(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &StepperState) -> R) -> R {
        self.stepper(ui, false, content)
    }

    fn stepper<R>(&mut self, ui: &mut Ui, up: bool, content: impl FnOnce(&mut Ui, &StepperState) -> R) -> R {
        let ctx = ui.ctx().clone();
        let sid = self.id.with(if up { "increment" } else { "decrement" });
        let enabled = self.can_change() && self.field.bounds.can_step(self.current(), up);
        let sense = if enabled { Sense::CLICK } else { Sense::hover() };
        let pressed_before = self.mem.hold.is_some_and(|h| h.up == up && h.inside);
        let inner = ui.scope_builder(UiBuilder::new().scope_id(sid).sense(sense), |ui| {
            // The whole button is the target: a label in it would take the drag.
            ui.style_mut().interaction.selectable_labels = false;
            let r = ui.response();
            let state = StepperState { increment: up, hovered: enabled && crate::press::is_over(&r), pressed: enabled && pressed_before, disabled: !enabled };
            (content(ui, &state), r)
        });
        let (out, r) = inner.inner;
        let over = crate::press::is_over(&r);
        let now = ctx.input(|i| i.time);
        let n = if up { 1.0 } else { -1.0 };

        if enabled && over && crate::press::primary_down_plain(&ctx) {
            let touch = ctx.input(|i| i.any_touches());
            let how = if touch { PointerType::Touch } else { PointerType::Mouse };
            self.mem.hold = Some(Hold { up, start: now, done: 0, touch, inside: true });
            ctx.request_repaint();
            // A finger may be about to scroll: it steps when it is lifted, or once it is held.
            if !touch {
                self.step(n, how);
                // Keep typing where you were (React Spectrum focuses the input on press).
                ctx.memory_mut(|m| m.request_focus(self.input_id));
            }
        } else if let Some(mut h) = self.mem.hold.filter(|h| h.up == up) {
            let how = if h.touch { PointerType::Touch } else { PointerType::Mouse };
            let (down, gone, moved) = ctx.input(|i| {
                let p = &i.pointer;
                (p.primary_down(), p.latest_pos().is_none(), p.press_origin().zip(p.latest_pos()).is_some_and(|(a, b)| a.distance(b) > SCROLLS))
            });
            // (egui has the button of a finger that was cancelled as down until the next press.)
            if !self.can_change() || (h.touch && ((h.done == 0 && moved) || (down && gone))) {
                self.mem.hold = None;
            } else if !down {
                if h.touch && h.done == 0 && h.inside {
                    self.step(n, how);
                }
                self.mem.hold = None;
            } else {
                if over && !h.inside {
                    // Back in: step again and start over (Base UI).
                    self.step(n, how);
                    h = Hold { start: now, done: 0, inside: true, ..h };
                } else if !over {
                    h.inside = false;
                } else {
                    let due = core::repeats_due(now - h.start, h.touch);
                    while h.done < due {
                        self.step(n, how);
                        h.done += 1;
                    }
                }
                self.mem.hold = Some(h);
                ctx.request_repaint_after(std::time::Duration::from_millis(16));
            }
        }
        if enabled && crate::AtActions::read(&ctx, sid).click {
            self.step(n, PointerType::Virtual);
        }

        let label = format!("{} {}", if up { "Increase" } else { "Decrease" }, self.field.label);
        // (`r` still is where it was in the last frame.)
        let rect = inner.response.rect;
        crate::a11y(&ctx, sid, |node| {
            node.set_role(accesskit::Role::Button);
            node.set_label(label);
            node.set_bounds(crate::bounds(rect));
            if enabled {
                node.add_action(accesskit::Action::Click);
            } else {
                node.set_disabled();
            }
        });
        out
    }
}
