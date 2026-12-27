//! TextField: a line or several lines of text, a password, or a search (React Aria `useTextField` and
//! `useSearchField`, Base UI `PasswordField`, Radix `PasswordToggleField`).
//!
//! - The text is edited by egui's `TextEdit`: its keys, selection, undo and input methods.
//! - **Tab** into a line selects its text, as browsers do. **Enter** submits a line and starts a new one in
//!   a field of several. **Escape** empties a search; without text, and in the other fields, it is for what
//!   is around it. The field keeps the focus.
//! - A **password** is shown as dots, also to assistive technologies, and isn't copied, until
//!   [`TextFieldParts::reveal`] shows it. Submitting hides it again (Base UI, Radix).
//! - Pressing the buttons with the pointer leaves the focus and the caret in the field.

use bisque_core::press::PressConfig;
use egui::{accesskit, EventFilter, Frame, Id, Key, Modifiers, Response, TextEdit, Ui};

use crate::ButtonState;

/// The field, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextFieldState {
    /// It has the focus.
    pub focused: bool,
    /// It has the focus and the user is on the keyboard: show a ring.
    pub focus_visible: bool,
    /// It can't be used.
    pub disabled: bool,
    /// It can be read and focused but not changed.
    pub read_only: bool,
    /// The text is wrong.
    pub invalid: bool,
    /// There is no text.
    pub empty: bool,
    /// A password that can be read now.
    pub revealed: bool,
}

/// What happened this frame.
#[derive(Clone, Debug)]
pub struct TextFieldOutput {
    /// The input's response, if [`TextFieldParts::input`] was called.
    pub response: Option<Response>,
    /// The user changed the text.
    pub changed: bool,
    /// Enter was pressed in a field of one line.
    pub submitted: bool,
}

enum Kind<'a> {
    Text,
    Lines(usize),
    Search,
    Password(&'a mut bool),
}

/// The button a field has, by its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextFieldButton {
    /// None: a text.
    None,
    /// One that empties a search ([`TextFieldParts::clear`]).
    Clear,
    /// One that shows a password ([`TextFieldParts::reveal`]).
    Reveal,
}

/// A text field named `label`.
pub struct TextField<'a> {
    label: String,
    text: &'a mut String,
    kind: Kind<'a>,
    placeholder: String,
    description: String,
    disabled: bool,
    read_only: bool,
    required: bool,
    invalid: bool,
    max_length: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct Mem {
    /// The pointer went down on a button of the field while the input had the focus.
    held: bool,
    /// Where a finger went down on the box, beside the text.
    finger: Option<egui::Pos2>,
    composing: bool,
}

impl<'a> TextField<'a> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// Its description, for a look that shows it.
    pub fn about(&self) -> &str {
        &self.description
    }

    /// Its value is wrong ([`Self::invalid`]).
    pub fn is_invalid(&self) -> bool {
        self.invalid
    }

    /// One line of text.
    pub fn new(label: impl Into<String>, text: &'a mut String) -> Self {
        Self {
            label: label.into(),
            text,
            kind: Kind::Text,
            placeholder: String::new(),
            description: String::new(),
            disabled: false,
            read_only: false,
            required: false,
            invalid: false,
            max_length: usize::MAX,
        }
    }

    /// Several lines, with room for `rows` of them; it grows with the text.
    pub fn lines(mut self, rows: usize) -> Self {
        self.kind = Kind::Lines(rows);
        self
    }

    /// A search: Escape empties it.
    pub fn search(mut self) -> Self {
        self.kind = Kind::Search;
        self
    }

    /// A password, shown as dots until `revealed`.
    pub fn password(mut self, revealed: &'a mut bool) -> Self {
        self.kind = Kind::Password(revealed);
        self
    }

    /// Text shown while it is empty.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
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

    /// The text is wrong (announced). Say what is wrong in the description.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// No more than this many characters can be typed. What is there already stays.
    pub fn max_length(mut self, characters: usize) -> Self {
        self.max_length = characters;
        self
    }

    /// Show it in the plain look: its name above it, its description below, and the button to empty a search or to show
    /// a password ([`crate::plain::text_field`]).
    pub fn ui(self, ui: &mut Ui) -> TextFieldOutput {
        let (label, says, invalid) = (self.label.clone(), self.description.clone(), self.invalid);
        let width = crate::plain::field_width(ui);
        crate::plain::labelled(ui, &label, &says, invalid, width, |ui| {
            self.show(ui, |ui, field| {
                crate::plain::text_field(ui, field, width);
            })
        })
    }

    /// Lay out the field: call [`TextFieldParts::input`] once, and the buttons if you want them.
    pub fn show(self, ui: &mut Ui, layout: impl FnOnce(&mut Ui, &mut TextFieldParts<'_>)) -> TextFieldOutput {
        let ctx = ui.ctx().clone();
        let disabled = self.disabled || !ui.is_enabled();
        let id = crate::control::stable_id(ui, ("bisque::textfield", &self.label));
        let input_id = id.with("input");
        let had_focus = ctx.memory(|m| m.has_focus(input_id));
        let mem = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let mut parts = TextFieldParts {
            field: self,
            id,
            input_id,
            disabled,
            had_focus,
            mem,
            changed: false,
            submitted: false,
            to_input: false,
            toggle: None,
            response: None,
        };
        // In a toolbar the arrows are the text's, and the buttons no items of it.
        crate::rove::suspend(&ctx);
        layout(ui, &mut parts);
        crate::rove::resume(&ctx);
        let TextFieldParts { field, mut mem, changed, submitted, mut to_input, toggle, response, .. } = parts;
        // egui takes the focus from a text when a press or a click elsewhere ends, also on its buttons.
        if mem.held {
            to_input = true;
            mem.held = ctx.input(|i| i.pointer.any_down());
        }
        if to_input && !disabled {
            ctx.memory_mut(|m| m.request_focus(input_id));
        }
        if let (Kind::Password(revealed), true) = (field.kind, submitted) {
            *revealed = false;
        }
        // Only an input that is in this frame's tree.
        if let (Some(toggle), Some(_)) = (toggle, &response) {
            crate::a11y(&ctx, toggle, |n| n.push_controlled(input_id.accesskit_id()));
        }
        ctx.data_mut(|d| d.insert_temp(id, mem));
        TextFieldOutput { response, changed, submitted }
    }
}

/// The pieces of a [`TextField`], laid out by you.
pub struct TextFieldParts<'p> {
    field: TextField<'p>,
    id: Id,
    input_id: Id,
    disabled: bool,
    had_focus: bool,
    mem: Mem,
    changed: bool,
    submitted: bool,
    to_input: bool,
    toggle: Option<Id>,
    response: Option<Response>,
}

impl TextFieldParts<'_> {
    /// The field's state, for painting a frame around the input.
    pub fn state(&self, ui: &Ui) -> TextFieldState {
        let focused = ui.ctx().memory(|m| m.has_focus(self.input_id));
        TextFieldState {
            focused,
            focus_visible: focused && crate::modality::focus_visible(ui.ctx()),
            disabled: self.disabled,
            read_only: self.field.read_only,
            invalid: self.field.invalid,
            empty: self.field.text.is_empty(),
            revealed: matches!(&self.field.kind, Kind::Password(revealed) if **revealed),
        }
    }

    /// `around`: the box the input is in, already laid out. A press on it, beside the text, goes to the input. The box
    /// itself takes no clicks: a screen reader would find something to press there.
    pub fn press_around(&mut self, around: &Response) {
        let ctx = &around.ctx;
        let on_other = || {
            let hits: Vec<_> = ctx.viewport(|v| [v.hits.click, v.hits.drag].into_iter().flatten().collect());
            let mut hits = hits.into_iter().filter(|w| w.id != self.input_id && w.layer_id == around.layer_id && w.enabled);
            hits.any(|w| around.rect.contains_rect(w.interact_rect) && ctx.rect_contains_pointer(w.layer_id, w.interact_rect))
        };
        // A finger might scroll: only when it is lifted it is known that it didn't. It is over nothing then. How long it
        // was down doesn't matter, as it does for a click of egui.
        if let Some(from) = self.mem.finger {
            let (at, down, up) = ctx.input(|i| (i.pointer.interact_pos(), i.pointer.primary_down(), i.pointer.primary_released()));
            let moved = at.is_some_and(|at| at.distance(from) > ctx.options(|o| o.input_options.max_click_dist));
            if moved || !down {
                self.mem.finger = None;
                self.to_input |= up && !moved;
            }
        }
        if !crate::press::is_over(around) || on_other() {
            return;
        }
        if crate::press::primary_down_plain(ctx) {
            self.mem.finger = ctx.input(|i| i.pointer.interact_pos().filter(|_| i.any_touches()));
            self.mem.held |= self.mem.finger.is_none();
        }
    }

    /// The button to lay out in it.
    pub fn button(&self) -> TextFieldButton {
        match self.field.kind {
            Kind::Search => TextFieldButton::Clear,
            Kind::Password(_) => TextFieldButton::Reveal,
            Kind::Text | Kind::Lines(_) => TextFieldButton::None,
        }
    }

    fn can_change(&self) -> bool {
        !self.disabled && !self.field.read_only
    }

    /// The text itself, `width` wide, without a frame.
    pub fn input(&mut self, ui: &mut Ui, width: f32) -> Response {
        let ctx = ui.ctx().clone();
        let (id, can_change) = (self.input_id, self.can_change());
        let lines = matches!(self.field.kind, Kind::Lines(_));
        let composing = crate::composing(&ctx, &mut self.mem.composing);
        if self.had_focus && !composing {
            let search = matches!(self.field.kind, Kind::Search);
            if search && can_change && !self.field.text.is_empty() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                self.empty(&ctx);
            }
            let enter = |e: &egui::Event| matches!(e, egui::Event::Key { key: Key::Enter, pressed: true, repeat: false, modifiers, .. } if modifiers.is_none());
            self.submitted |= !lines && !self.disabled && ctx.input(|i| i.events.iter().any(enter));
        }
        // Always with Escape: egui would drop the focus on it. The key itself still reaches the app.
        let keys = EventFilter { horizontal_arrows: true, vertical_arrows: true, escape: true, tab: false };
        if !self.disabled {
            crate::host::keep_keys(&ctx, id, keys);
        }
        crate::press::let_go_disabled(&ctx, id, self.disabled);
        let before = self.field.text.clone();
        let hidden = matches!(&self.field.kind, Kind::Password(revealed) if !**revealed);
        let mut fixed = before.as_str();
        let buffer: &mut dyn egui::TextBuffer = if can_change { self.field.text } else { &mut fixed };
        let edit = match self.field.kind {
            Kind::Lines(rows) => TextEdit::multiline(buffer).desired_rows(rows),
            // In the middle, where egui makes a row higher than its text.
            _ => TextEdit::singleline(buffer).return_key(None::<egui::KeyboardShortcut>).align(egui::Align2::LEFT_CENTER),
        };
        let edit = edit.id(id).frame(Frame::NONE).desired_width(width).event_filter(keys).password(hidden).hint_text(self.field.placeholder.as_str());
        let marked = |ctx: &egui::Context| TextEdit::load_state(ctx, id).and_then(|s| s.cursor.char_range());
        let kept = marked(&ctx).filter(|_| self.mem.held);
        let mut response = ui.add_enabled(!self.disabled, edit.char_limit(self.field.max_length));
        // Without the focus egui forgets what is selected. It comes back at the end of this frame.
        if let Some(range) = kept.filter(|_| !ctx.memory(|m| m.has_focus(id))) {
            select(&ctx, id, range.secondary.index.0, range.primary.index.0);
        }
        // egui also says "changed" for Backspace in an empty field.
        let changed = *self.field.text != before;
        response.flags.set(egui::response::Flags::CHANGED, changed);
        self.changed |= changed;
        crate::reveal_focus(ui, id, response.rect);
        // Tab selects a line, so that typing replaces it.
        if !lines && response.gained_focus() && ctx.input(|i| i.key_pressed(Key::Tab)) {
            select(&ctx, id, 0, self.field.text.chars().count());
        }
        let field = &self.field;
        let (search, disabled) = (matches!(field.kind, Kind::Search), self.disabled);
        crate::a11y(&ctx, id, |n| {
            if search {
                n.set_role(accesskit::Role::SearchInput);
            }
            n.set_label(field.label.as_str());
            if !field.placeholder.is_empty() {
                n.set_placeholder(field.placeholder.as_str());
            }
            if !field.description.is_empty() {
                n.set_description(field.description.as_str());
            }
            if field.read_only {
                n.set_read_only();
            }
            if field.required {
                n.set_required();
            }
            if field.invalid {
                n.set_invalid(accesskit::Invalid::True);
            }
            if disabled {
                n.set_disabled();
            }
        });
        self.response = Some(response.clone());
        response
    }

    /// The button that shows the password and hides it again. It is a toggle: it says whether the password
    /// is shown, and its name stays.
    pub fn reveal<R>(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ButtonState) -> R) -> Option<R> {
        let Kind::Password(revealed) = &self.field.kind else { return None };
        let was = **revealed;
        let name = crate::locale(ui.ctx()).text().show_password().into_owned();
        let (response, pressed, inner) = self.lay_button(ui, "reveal", name, self.disabled, true, content);
        crate::a11y(&response.ctx, response.id, |n| n.set_toggled((was != pressed).into()));
        self.toggle = Some(response.id);
        if let (Kind::Password(revealed), true) = (&mut self.field.kind, pressed) {
            **revealed = !was;
        }
        Some(inner)
    }

    /// The button that empties the field, disabled while it is empty. It is no Tab stop: Escape and the text's
    /// own keys do the same (React Aria).
    pub fn clear<R>(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ButtonState) -> R) -> R {
        let name = crate::locale(ui.ctx()).text().clear().into_owned();
        let off = !self.can_change() || self.field.text.is_empty();
        let (response, pressed, inner) = self.lay_button(ui, "clear", name, off, false, content);
        if pressed {
            self.empty(&response.ctx);
            self.to_input = true;
        }
        inner
    }

    fn empty(&mut self, ctx: &egui::Context) {
        self.field.text.clear();
        self.changed = true;
        select(ctx, self.input_id, 0, 0);
    }

    fn lay_button<R>(
        &mut self,
        ui: &mut Ui,
        what: &str,
        name: String,
        disabled: bool,
        stop: bool,
        content: impl FnOnce(&mut Ui, &ButtonState) -> R,
    ) -> (Response, bool, R) {
        let state = |c: crate::ControlState, _| ButtonState {
            hovered: c.hovered,
            pressed: c.pressed,
            focused: c.focused,
            focus_visible: c.focus_visible,
            disabled: c.disabled,
            ..ButtonState::default()
        };
        let shown = crate::control::show_with_id(ui, self.id.with(what), disabled, stop, PressConfig::BUTTON, state, content);
        let response = shown.response;
        self.mem.held |= self.had_focus && crate::press::is_over(&response) && crate::press::primary_down_plain(&response.ctx);
        crate::a11y(&response.ctx, response.id, |n| {
            n.set_role(accesskit::Role::Button);
            n.set_label(name);
            n.add_action(accesskit::Action::Click);
        });
        (response, shown.activated.is_some(), shown.inner)
    }
}

/// Select from `from` to `to`, counted in characters.
pub(crate) fn select(ctx: &egui::Context, id: Id, from: usize, to: usize) {
    if let Some(mut state) = TextEdit::load_state(ctx, id) {
        let at = egui::text::CCursor::new;
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(at(from), at(to))));
        state.store(ctx, id);
    }
}
