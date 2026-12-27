//! CodeField: a short code, one box for each character (Base UI `OTPField`, Radix `OneTimePasswordField`,
//! Zag `pin-input`).
//!
//! - It is one text input, not one for each box: one Tab stop, and a screen reader reads the code and not
//!   "edit, edit, edit". The app paints the boxes with [`CodeFieldParts::slot`].
//! - Typing goes into the box marked and on to the next one; a character that is there is replaced. Pasting
//!   does the same with several, without their spaces and dashes; a whole code replaces what is there.
//! - Left/Right, Home/End (Up/Down): the box marked, no further than the first empty one. Backspace takes
//!   the character away and goes back, or takes the one before an empty box; Delete stays. What follows
//!   moves up: a code has no holes. Ctrl+A marks all, Ctrl+Backspace empties it. Enter submits.
//! - The boxes go from left to right in every language, as digits do.

use egui::{accesskit, Event, EventFilter, FontId, Frame, Id, Key, Margin, Rect, Response, TextEdit, Ui, UiBuilder, Vec2};

/// The field, for painting around the boxes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodeFieldState {
    /// It has the focus.
    pub focused: bool,
    /// It has the focus and the user is on the keyboard: show a ring.
    pub focus_visible: bool,
    /// It can't be used.
    pub disabled: bool,
    /// It can be read and focused but not changed.
    pub read_only: bool,
    /// The code is wrong.
    pub invalid: bool,
    /// Every box has its character.
    pub complete: bool,
}

/// One box, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodeSlot {
    /// Its character, or a dot in a masked field.
    pub character: Option<char>,
    /// The next character goes here (the field has the focus).
    pub active: bool,
    /// The field.
    pub field: CodeFieldState,
}

/// What happened this frame.
#[derive(Clone, Debug)]
pub struct CodeFieldOutput {
    /// The input's response, if a box was laid out.
    pub response: Option<Response>,
    /// The user changed the code.
    pub changed: bool,
    /// The user's change filled the last box, or replaced a whole code by another: check it now.
    pub completed: bool,
    /// Enter was pressed. The code may still be too short.
    pub submitted: bool,
    /// A character was typed or pasted that the code can't have (not for spaces and dashes).
    pub refused: bool,
}

/// Which characters a code has, and how each is written: `None` leaves one out.
type Accept<'a> = Box<dyn Fn(char) -> Option<char> + 'a>;

/// A field for a code of a fixed length, named `label`.
pub struct CodeField<'a> {
    label: String,
    code: &'a mut String,
    length: usize,
    accept: Accept<'a>,
    masked: bool,
    description: String,
    disabled: bool,
    read_only: bool,
    required: bool,
    invalid: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct Mem {
    /// The box marked.
    at: usize,
    /// All are marked.
    all: bool,
    composing: bool,
}

impl<'a> CodeField<'a> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }
    /// Its description, for a look that shows it.
    pub fn about(&self) -> &str {
        &self.description
    }
    /// Is it marked as wrong, for a look that shows it?
    pub fn is_invalid(&self) -> bool {
        self.invalid
    }

    /// A code of `length` digits. Digits of other scripts become 0 to 9.
    pub fn new(label: impl Into<String>, code: &'a mut String, length: usize) -> Self {
        let digit = |c| bisque_core::number::digit(c).map(|d| char::from(b'0' + d));
        Self {
            label: label.into(),
            code,
            length: length.max(1),
            accept: Box::new(digit),
            masked: false,
            description: String::new(),
            disabled: false,
            read_only: false,
            required: false,
            invalid: false,
        }
    }

    /// Which characters it takes, and how each is written (such as in capitals). `None` leaves one out.
    pub fn accept(mut self, accept: impl Fn(char) -> Option<char> + 'a) -> Self {
        self.accept = Box::new(accept);
        self
    }

    /// Show dots in place of the characters, also to assistive technologies. It isn't copied then.
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// Help or an error text for screen readers. Show it near the field yourself.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = text.into();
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

    /// It must be filled in (announced).
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// The code is wrong (announced). Say what is wrong in the description.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Show it in the plain look, with its name above it and its description below ([`crate::plain::code_field`]).
    pub fn ui(self, ui: &mut Ui) -> CodeFieldOutput {
        let (label, says, invalid) = (self.label.clone(), self.description.clone(), self.invalid);
        let width = crate::plain::field_width(ui);
        crate::plain::labelled(ui, &label, &says, invalid, width, |ui| self.show(ui, crate::plain::code_field))
    }

    /// Lay out the boxes: call [`CodeFieldParts::slot`] for each from 0 to its length, in a row, with
    /// whatever you like between them.
    pub fn show(self, ui: &mut Ui, layout: impl FnOnce(&mut Ui, &mut CodeFieldParts)) -> CodeFieldOutput {
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::codefield", &self.label));
        let disabled = self.disabled || !ui.is_enabled();
        let focused = !disabled && ctx.memory(|m| m.has_focus(id));
        let can_change = !disabled && !self.read_only;
        let mut mem: Mem = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let mut edit = Edit { chars: self.code.chars().take(self.length).collect(), length: self.length, at: mem.at, all: mem.all };
        edit.settle();
        let before = edit.chars.clone();
        let mut out = CodeFieldOutput { response: None, changed: false, completed: false, submitted: false, refused: false };
        // Always with Escape: egui would drop the focus on it. The key itself still reaches the app.
        let keys = EventFilter { horizontal_arrows: true, vertical_arrows: true, escape: true, tab: false };
        if !disabled {
            crate::host::keep_keys(&ctx, id, keys);
        }
        crate::press::let_go_disabled(&ctx, id, disabled);
        let composing = crate::composing(&ctx, &mut mem.composing);
        if focused {
            let mut events = Vec::new();
            ctx.input_mut(|i| {
                i.events.retain(|e| {
                    !is_ours(e, composing) || {
                        events.push(e.clone());
                        false
                    }
                })
            });
            let its = |e: &&Event| composing && matches!(e, Event::Key { .. });
            for event in events.iter().filter(|e| !its(e)) {
                self.take(event, &mut edit, can_change, &mut out, &ctx);
            }
            let enter = |e: &Event| matches!(e, Event::Key { key: Key::Enter, pressed: true, repeat: false, modifiers, .. } if modifiers.is_none());
            out.submitted = !composing && ctx.input(|i| i.events.iter().any(enter));
        }

        let state = CodeFieldState {
            focused,
            focus_visible: focused && crate::modality::focus_visible(&ctx),
            disabled,
            read_only: self.read_only,
            invalid: self.invalid,
            complete: edit.chars.len() == self.length,
        };
        let shown = edit.chars.iter().map(|&c| if self.masked { '•' } else { c }).collect();
        let mut parts = CodeFieldParts { state, shown, marked: focused.then_some((edit.at, edit.all)), slots: vec![Rect::NOTHING; self.length] };
        // In a toolbar the arrows are the code's.
        crate::rove::suspend(&ctx);
        layout(ui, &mut parts);
        let row = parts.slots.iter().fold(Rect::NOTHING, |all, r| all.union(*r));
        if row.is_positive() {
            let response = self.input(ui, id, row, disabled, keys, &mut edit, &mut out);
            let pressed = !disabled && ctx.input(|i| i.pointer.any_pressed()) && response.is_pointer_button_down_on();
            if let Some(at) = response.interact_pointer_pos().filter(|_| pressed) {
                let near = |i: &usize| parts.slots[*i].distance_sq_to_pos(at);
                edit.go((0..self.length).min_by(|a, b| near(a).total_cmp(&near(b))).unwrap_or(0));
            }
            // (Coming back by the keyboard, egui goes to the end of the text: on where it is not filled yet.)
            if (edit.at, edit.all) != (mem.at, mem.all) || edit.chars != before {
                ctx.request_repaint();
            }
            select(&ctx, id, edit.range());
            crate::reveal_focus(ui, id, row);
            out.response = Some(response);
        }
        crate::rove::resume(&ctx);

        (mem.at, mem.all) = (edit.at, edit.all);
        ctx.data_mut(|d| d.insert_temp(id, mem));
        out.changed = edit.chars != before;
        out.completed = out.changed && edit.chars.len() == self.length;
        if out.changed {
            *self.code = edit.chars.iter().collect();
        }
        if let Some(r) = &mut out.response {
            r.flags.set(egui::response::Flags::CHANGED, out.changed);
        }
        out
    }

    /// The characters of `text` the code can have.
    fn accepted(&self, text: &str, out: &mut CodeFieldOutput) -> Vec<char> {
        let mut chars = Vec::new();
        for c in text.chars() {
            match (self.accept)(c) {
                Some(c) => chars.push(c),
                None if c.is_whitespace() || c.is_control() || matches!(c, '-' | '‐'..='―') => {}
                None => out.refused = true,
            }
        }
        chars
    }

    /// One event of the input.
    fn take(&self, event: &Event, edit: &mut Edit, can_change: bool, out: &mut CodeFieldOutput, ctx: &egui::Context) {
        match event {
            Event::Text(t) | Event::Ime(egui::ImeEvent::Commit(t)) if can_change => edit.put(&self.accepted(t, out)),
            Event::Paste(t) if can_change => {
                let chars = self.accepted(t, out);
                if chars.len() >= self.length {
                    edit.go(0);
                }
                edit.put(&chars);
            }
            Event::Copy | Event::Cut if !self.masked && !edit.chars.is_empty() => {
                ctx.copy_text(edit.chars.iter().collect());
                if can_change && matches!(event, Event::Cut) {
                    edit.empty();
                }
            }
            Event::Key { key, pressed: true, modifiers, .. } => {
                let far = modifiers.ctrl || modifiers.command;
                match key {
                    Key::A => edit.all = !edit.chars.is_empty(),
                    Key::ArrowUp | Key::Home => edit.go(0),
                    Key::ArrowDown | Key::End => edit.go(usize::MAX),
                    Key::ArrowLeft => edit.go(if far || edit.all { 0 } else { edit.at.saturating_sub(1) }),
                    Key::ArrowRight => edit.go(if far || edit.all { usize::MAX } else { edit.at + 1 }),
                    Key::Backspace | Key::Delete if !can_change => {}
                    Key::Backspace | Key::Delete if far || edit.all => edit.empty(),
                    Key::Backspace => edit.back(),
                    Key::Delete => edit.delete(),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// The input itself, over the boxes and not to be seen: it brings the keyboard of a phone, the input
    /// method, and what assistive technologies ask of a text.
    #[allow(clippy::too_many_arguments)]
    fn input(&self, ui: &mut Ui, id: Id, row: Rect, disabled: bool, keys: EventFilter, edit: &mut Edit, out: &mut CodeFieldOutput) -> Response {
        let ctx = ui.ctx().clone();
        // What is marked otherwise after this, a screen reader marked.
        let ours = edit.range();
        select(&ctx, id, ours);
        let before: String = edit.chars.iter().collect();
        let (mut text, mut fixed) = (before.clone(), before.as_str());
        let buffer: &mut dyn egui::TextBuffer = if disabled || self.read_only { &mut fixed } else { &mut text };
        let mut child = ui.new_child(UiBuilder::new().id_salt(id).max_rect(row));
        child.set_opacity(0.0);
        let font = FontId::proportional((row.height() * 0.6).max(1.0));
        let input = TextEdit::singleline(buffer).id(id).frame(Frame::NONE).margin(Margin::ZERO).font(font).password(self.masked);
        let input = input.min_size(Vec2::new(0.0, row.height())).desired_width(row.width()).event_filter(keys).return_key(None::<egui::KeyboardShortcut>);
        let response = child.add_enabled(!disabled, input);
        if text != before {
            // An assistive technology set it, or it was undone.
            let mut chars = self.accepted(&text, out);
            chars.truncate(self.length);
            edit.chars = chars;
            edit.go(usize::MAX);
        } else if !ctx.input(|i| i.pointer.any_down() || i.pointer.any_released()) {
            if let Some(range) = selection(&ctx, id).filter(|r| *r != ours) {
                edit.go(range.0);
            }
        }
        crate::a11y(&ctx, id, |n| {
            n.set_label(self.label.as_str());
            if !self.description.is_empty() {
                n.set_description(self.description.as_str());
            }
            if self.read_only {
                n.set_read_only();
            }
            if self.required {
                n.set_required();
            }
            if self.invalid {
                n.set_invalid(accesskit::Invalid::True);
            }
            if disabled {
                n.set_disabled();
            }
        });
        response
    }
}

/// The boxes of a [`CodeField`], laid out by you.
pub struct CodeFieldParts {
    state: CodeFieldState,
    shown: Vec<char>,
    /// The box marked, and whether all are.
    marked: Option<(usize, bool)>,
    slots: Vec<Rect>,
}

impl CodeFieldParts {
    /// The field's state.
    pub fn state(&self) -> CodeFieldState {
        self.state
    }

    /// How many boxes there are.
    pub fn length(&self) -> usize {
        self.slots.len()
    }

    /// The box at `index`, counted from 0. One past the end is not laid out.
    pub fn slot<R>(&mut self, ui: &mut Ui, index: usize, content: impl FnOnce(&mut Ui, &CodeSlot) -> R) -> Option<R> {
        let slot = self.slots.get_mut(index)?;
        let active = self.marked.is_some_and(|(at, all)| if all && !self.shown.is_empty() { index < self.shown.len() } else { at == index });
        let state = CodeSlot { character: self.shown.get(index).copied(), active, field: self.state };
        let shown = ui.scope(|ui| content(ui, &state));
        *slot = shown.response.rect;
        Some(shown.inner)
    }
}

/// The code while it is edited. The box marked is never past the first empty one.
struct Edit {
    chars: Vec<char>,
    length: usize,
    at: usize,
    all: bool,
}

impl Edit {
    fn settle(&mut self) {
        self.at = self.at.min(self.chars.len()).min(self.length - 1);
        self.all &= !self.chars.is_empty();
    }
    fn go(&mut self, at: usize) {
        (self.at, self.all) = (at, false);
        self.settle();
    }
    fn empty(&mut self) {
        self.chars.clear();
        self.go(0);
    }
    fn put(&mut self, chars: &[char]) {
        if chars.is_empty() {
            return;
        }
        if self.all {
            self.empty();
        }
        let mut at = self.at;
        for &c in chars.iter().take(self.length - at) {
            match self.chars.get_mut(at) {
                Some(there) => *there = c,
                None => self.chars.push(c),
            }
            at += 1;
        }
        self.go(at);
    }
    fn back(&mut self) {
        let empty = self.at >= self.chars.len();
        let before = self.at.saturating_sub(1);
        if !empty {
            self.chars.remove(self.at);
        } else if self.at > 0 {
            self.chars.remove(before);
        }
        self.go(before);
    }
    fn delete(&mut self) {
        if self.at < self.chars.len() {
            self.chars.remove(self.at);
        }
        self.go(self.at);
    }
    /// What is marked, as the input's selection.
    fn range(&self) -> (usize, usize) {
        let len = self.chars.len();
        if self.all {
            (0, len)
        } else {
            (self.at, (self.at + 1).min(len))
        }
    }
}

/// Is `event` for the code, and not for the input under it or for the app? While an input method is
/// writing, the keys are its own.
fn is_ours(event: &Event, composing: bool) -> bool {
    match event {
        Event::Text(_) | Event::Paste(_) | Event::Copy | Event::Cut | Event::Ime(_) => true,
        Event::Key { key, modifiers, .. } => match key {
            Key::A => modifiers.command && !modifiers.alt && !modifiers.shift,
            Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight | Key::Home | Key::End => composing || !modifiers.alt,
            Key::Backspace | Key::Delete => true,
            _ => false,
        },
        _ => false,
    }
}

fn selection(ctx: &egui::Context, id: Id) -> Option<(usize, usize)> {
    let range = TextEdit::load_state(ctx, id)?.cursor.char_range()?;
    let (a, b) = (range.primary.index.0, range.secondary.index.0);
    Some((a.min(b), a.max(b)))
}

fn select(ctx: &egui::Context, id: Id, (from, to): (usize, usize)) {
    if let Some(mut state) = TextEdit::load_state(ctx, id) {
        let at = egui::text::CCursor::new;
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(at(from), at(to))));
        state.store(ctx, id);
    }
}
