//! Date field: a date typed part by part, month, day and year, in the order of the language (React
//! Aria `useDateField`; APG spin buttons).
//!
//! - **Each part is a Tab stop and a spin button.** Digits go in, and on to the next part as soon as no
//!   further one fits. Up and Down step, Page Up and Page Down by more, Home and End go to the first and
//!   last number; all of them go round. Left and Right go to the part beside, Backspace takes a digit
//!   away and then goes back.
//! - **A whole date** can be copied, cut and pasted, in the order of the language or as `2026-12-24`.
//! - **Typing makes no other date by surprise.** February 30 can be there while the field has the focus,
//!   as the month may come next; it becomes the last day of the month when the focus leaves. The value is
//!   the last whole date until then.
//! - **Nothing moves** while digits come and go: every part is as wide as its widest number.
//! - **Screen readers** get a group with the date in full and three spin buttons: "month, Birth date,
//!   12 – December".
//!
//! The value follows every key: it is `None` as long as a part is empty, and `202` is a year on the way to
//! `2026`. To save it, or to show it elsewhere, use [`DateFieldOutput::committed`] and
//! [`DateFieldOutput::settled`]. What is wrong with a date ([`DateFieldOutput::error`]) is only said of a
//! settled one.
//!
//! ```no_run
//! # egui::__run_test_ui(|ui| {
//! use bisque_ui::core::Date;
//! let today = Date::new(2026, 12, 24).unwrap();
//! let mut date = None;
//! let out = bisque_ui::DateField::new("Birth date", &mut date, today).max(today).show(ui, |ui, field| {
//!     field.segments(ui, |ui, part| drop(ui.label(&*part.text)), |ui, between| drop(ui.label(between)));
//! });
//! if out.committed { /* save `date` */ }
//! # });
//! ```

use std::borrow::Cow;

use bisque_core::datefield::{self as machine, Key as DKey, Props};
use bisque_core::press::PressConfig;
use bisque_core::{Date, DatePart, DatePattern, PointerType, Politeness};
use egui::{
    accesskit, Context, Event, EventFilter, FocusDirection, FontId, FontSelection, Id, ImeEvent, Key, PointerButton, Rect, Response, Sense, Ui, UiBuilder, Vec2,
};

use crate::{AtActions, Locale, SetValue};

/// A part of the date, for painting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateSegment<'s> {
    /// Which part.
    pub part: DatePart,
    /// What to show: the number, or "mm" and the like while it is empty.
    pub text: Cow<'s, str>,
    /// Its number. It can be 0 while it is typed.
    pub number: Option<u16>,
    /// The keys act on it. Show it, also to who uses the pointer: it is where the next digit goes.
    pub focused: bool,
    /// It has the focus, and the user is on the keyboard or an assistive technology: show a ring.
    pub focus_visible: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// The field can't be used.
    pub disabled: bool,
    /// The field can be read, but not changed.
    pub read_only: bool,
    /// The field is invalid.
    pub invalid: bool,
}

/// The field, for painting a frame around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateFieldState {
    /// One of its parts has the focus.
    pub focused: bool,
    /// And the user is on the keyboard or an assistive technology.
    pub focus_visible: bool,
    /// It can't be used.
    pub disabled: bool,
    /// It can be read, but not changed.
    pub read_only: bool,
    /// The app says so, or [`DateFieldParts::error`] does.
    pub invalid: bool,
}

/// What [`DateField::show`] returns.
#[derive(Debug)]
pub struct DateFieldOutput<R> {
    /// The whole field's response.
    pub response: Response,
    /// The value is another one now, and how it was changed. It can be one that is half typed.
    pub changed: Option<PointerType>,
    /// The user is done with a new value: the focus left the field. Save it now, also when it is `None`.
    pub committed: bool,
    /// Someone is in the middle of it: a part is empty, more digits may come, or there is no such day.
    pub editing: bool,
    /// The date when it was last whole, or gone. A calendar next to the field shows this one: the value
    /// is `None` while the month is typed again.
    pub settled: Option<Date>,
    /// What is wrong, in the user's language: the date is too early, too late or unavailable, or the
    /// field was left with parts of it empty.
    pub error: Option<String>,
    /// The first part, to give it the focus: for a label, or [`crate::Dialog::initial_focus`]. It
    /// is always the same.
    pub first: Id,
    /// The last part.
    pub(crate) last: Id,
    /// The focus is in it now.
    pub(crate) has_focus: bool,
    /// What your content closure returned.
    pub inner: R,
}

/// A headless field to type a date in. See the [module docs](self).
pub struct DateField<'a> {
    label: String,
    value: &'a mut Option<Date>,
    placeholder: Date,
    min: Option<Date>,
    max: Option<Date>,
    unavailable: Option<Box<dyn Fn(Date) -> bool + 'a>>,
    description: String,
    required: bool,
    invalid: bool,
    read_only: bool,
    disabled: bool,
    pattern: Option<DatePattern<'a>>,
    zeros: Option<bool>,
    font: FontSelection,
    size: Vec2,
    reset: bool,
    /// The field for the first day of a range, in the one for the last: it may not be before this.
    pub(crate) not_before: Option<Date>,
    /// It should not be empty: the other end of a range isn't.
    pub(crate) needed: bool,
    /// What is before its first part and after its last one: where the keys and the typing go on.
    pub(crate) neighbours: [Option<Id>; 2],
}

#[derive(Clone)]
struct Mem {
    machine: machine::DateField,
    /// The value that was committed last, or came from the app.
    saved: Option<Date>,
    /// It was left with some parts empty.
    left_incomplete: bool,
    /// An input method is composing.
    composing: bool,
    /// A finger is what went down last.
    finger: bool,
}

/// The parts of a date field, for [`DateField::show`].
pub struct DateFieldParts<'e> {
    ctx: Context,
    /// The app's, for what it draws.
    spacing: Vec2,
    id: Id,
    label: &'e str,
    machine: &'e machine::DateField,
    pattern: DatePattern<'e>,
    locale: &'e Locale,
    font: FontId,
    size: Vec2,
    /// Said of the first part, or of all when the field is invalid.
    about: String,
    error: Option<&'e str>,
    state: DateFieldState,
    required: bool,
    focusable: bool,
    /// The part that keeps the focus: egui takes it away for a click beside it.
    keep: Option<DatePart>,
    /// Where the parts are, in their order.
    rects: [Rect; 3],
    /// The part that was drawn as having the focus.
    focused: Option<DatePart>,
}

impl<'a> DateField<'a> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// Its description, for a look that shows it.
    pub fn about(&self) -> &str {
        &self.description
    }

    /// A field named `label`. An empty part becomes that of `placeholder` with the first Up or Down: take
    /// today, or a date that most answers are near to.
    pub fn new(label: impl Into<String>, value: &'a mut Option<Date>, placeholder: Date) -> Self {
        Self {
            label: label.into(),
            value,
            placeholder,
            min: None,
            max: None,
            unavailable: None,
            description: String::new(),
            required: false,
            invalid: false,
            read_only: false,
            disabled: false,
            pattern: None,
            zeros: None,
            font: FontSelection::Default,
            size: Vec2::splat(24.0),
            reset: false,
            not_before: None,
            needed: false,
            neighbours: [None; 2],
        }
    }

    /// The first date that is valid. Others can be typed; the field is invalid then.
    pub fn min(mut self, date: impl Into<Option<Date>>) -> Self {
        self.min = date.into();
        self
    }

    /// The last date that is valid.
    pub fn max(mut self, date: impl Into<Option<Date>>) -> Self {
        self.max = date.into();
        self
    }

    /// Dates that aren't valid, such as those that are booked. It is asked for one date on every frame.
    pub fn unavailable(mut self, unavailable: impl Fn(Date) -> bool + 'a) -> Self {
        self.unavailable = Some(Box::new(unavailable));
        self
    }

    /// More about the field, for screen readers: the help text shown next to it.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = text.into();
        self
    }

    /// The form needs a date.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// The date isn't acceptable, for a reason of your own. Say which in [`DateField::description`].
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// It can be read, focused and copied, but not changed.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The order of the parts and what is between them (default: those of the [`Locale`]'s tag).
    pub fn pattern(mut self, pattern: DatePattern<'a>) -> Self {
        self.pattern = Some(pattern);
        self
    }

    /// Two digits for months and days below 10, or one (default: as the [`Locale`]'s tag has it).
    pub fn leading_zeros(mut self, zeros: bool) -> Self {
        self.zeros = Some(zeros);
        self
    }

    /// What you draw the parts with (default: the style's font for text). It says how wide they are.
    pub fn font(mut self, font: impl Into<FontSelection>) -> Self {
        self.font = font.into();
        self
    }

    /// Each part is at least this large (default 24 by 24, so that it can be pressed: WCAG 2.5.8).
    pub fn min_size(mut self, size: Vec2) -> Self {
        self.size = size.max(Vec2::splat(1.0));
        self
    }

    /// Show the value again and drop what is half typed: on the frame a form is reset.
    pub fn reset(mut self, reset: bool) -> Self {
        self.reset = reset;
        self
    }

    /// Show it in the plain look, with its name above it and what is wrong with it below, or else its description
    /// ([`crate::plain::date_field`]).
    pub fn ui(self, ui: &mut Ui) -> DateFieldOutput<()> {
        let (label, says, width) = (self.label.clone(), self.description.clone(), crate::plain::field_width(ui));
        crate::plain::checked(ui, &label, width, |ui| {
            let out = self.show(ui, |ui, field| _ = crate::plain::date_field(ui, field, width));
            let (wrong, says) = (out.error.is_some(), out.error.clone().unwrap_or(says));
            (out, says, wrong)
        })
    }

    /// Show it: `content` lays out its parts, and what belongs to them, such as a button that opens a
    /// calendar.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &mut DateFieldParts<'_>) -> R) -> DateFieldOutput<R> {
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::datefield", &self.label));
        let mem_id = id.with("memory");
        let disabled = self.disabled || !ui.is_enabled();
        let locale = crate::locale(&ctx);
        let mut pattern = self.pattern.unwrap_or_else(|| DatePattern::of(locale.tag()));
        if let Some(zeros) = self.zeros {
            pattern = pattern.leading_zeros(zeros);
        }
        let order = pattern.parts();
        let props = Props { pattern, placeholder: self.placeholder, editable: !disabled && !self.read_only };

        // One that wasn't there last frame starts anew.
        let known: Option<Mem> = ctx.data(|d| d.get_temp(mem_id)).filter(|_| !self.reset && crate::host::widget_exists(&ctx, part_id(id, order[0])));
        let mut mem = known.unwrap_or_else(|| Mem {
            machine: machine::DateField::new(*self.value),
            saved: *self.value,
            left_incomplete: false,
            composing: false,
            finger: false,
        });
        if mem.machine.value() != *self.value {
            mem.machine.sync(*self.value);
            (mem.saved, mem.left_incomplete) = (*self.value, false);
        }

        // Before anything is drawn: what is typed shows at once, in all parts.
        let part_with_focus = || DatePart::ALL.into_iter().find(|p| !disabled && ctx.memory(|m| m.has_focus(part_id(id, *p))));
        mem.machine.focus(part_with_focus());
        let composing = crate::composing(&ctx, &mut mem.composing);
        let mut how = PointerType::Keyboard;
        if let Some(part) = mem.machine.current() {
            let away = keys(&ctx, &mut mem.machine, &props, composing, self.neighbours);
            if matches!(away, Some(Away::Tab(FocusDirection::Previous))) {
                crate::host::goes_back_from(&ctx, part_id(id, mem.machine.current().unwrap_or(part)));
            }
            ctx.memory_mut(|m| {
                if let Some(to) = mem.machine.current().filter(|to| *to != part) {
                    m.request_focus(part_id(id, to));
                }
                match away {
                    Some(Away::Tab(to)) => m.move_focus(to),
                    Some(Away::To(id)) => m.request_focus(id),
                    None => {}
                }
            });
        }
        if !disabled && assist(&ctx, id, &mut mem.machine, &props) {
            how = PointerType::Virtual;
        }

        // A press beside the parts, but on nothing else, leaves the focus where it is.
        let released = ctx.input(|i| i.pointer.any_released());
        let beside = |r: &Response| crate::press::is_over(r) && !on_other(r, id);
        let keep = mem.machine.current().filter(|_| released && ctx.read_response(id).is_some_and(|r| beside(&r)));

        let error = self.error(&mem, &pattern, &locale);
        let invalid = self.invalid || error.is_some();
        let slot = crate::rove::begin_item(&ctx, disabled);
        crate::rove::suspend(&ctx);
        let focused = mem.machine.current().is_some();
        let mut parts = DateFieldParts {
            ctx: ctx.clone(),
            spacing: ui.spacing().item_spacing,
            id,
            label: &self.label,
            machine: &mem.machine,
            pattern,
            locale: &locale,
            font: self.font.clone().resolve(ui.style()),
            size: self.size,
            about: String::new(),
            error: error.as_deref(),
            state: DateFieldState { focused, focus_visible: focused && crate::modality::focus_visible(&ctx), disabled, read_only: self.read_only, invalid },
            required: self.required,
            focusable: slot.is_none_or(|s| s.stop),
            keep,
            rects: [Rect::NOTHING; 3],
            focused: None,
        };
        let mut builder = UiBuilder::new().scope_id(id);
        if disabled && ui.is_enabled() {
            builder = builder.disabled();
        }
        let shown = ui.scope_builder(builder, |ui| {
            // What is between the parts belongs to the field: a press there goes to the part before it.
            ui.style_mut().interaction.selectable_labels = false;
            // Words are made only if someone listens, and outside of egui's lock.
            if ctx.accesskit_node_builder(id, |_| ()).is_some() {
                let words = locale.text();
                let date = parts.machine.settled().map(|d| words.selected_date(&words.full_date(d)).into_owned());
                let texts = [date.as_deref(), Some(&*self.description), parts.error];
                let texts: Vec<&str> = texts.into_iter().flatten().filter(|t| !t.is_empty()).collect();
                parts.about = texts.join(". ");
            }
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::Group);
                // What describes it is said with its first part. Here it would be said twice.
                n.set_label(self.label.as_str());
                if disabled {
                    n.set_disabled();
                }
            });
            content(ui, &mut parts)
        });
        crate::rove::resume(&ctx);
        let (rects, drawn_focused) = (parts.rects, parts.focused);
        if slot.is_some() {
            let ids = order.map(|p| part_id(id, p)).to_vec();
            crate::rove::end_item(&ctx, crate::rove::Entry { focus: ids[0], ids, disabled });
        }
        let mut response = shown.response;
        let rect = response.rect;
        crate::a11y(&ctx, id, |n| n.set_bounds(crate::bounds(rect)));

        // A press on the field, beside its parts.
        let (down, clicked, touch) = ctx.input(|i| (i.pointer.button_pressed(PointerButton::Primary), i.pointer.primary_clicked(), i.any_touches()));
        if down {
            mem.finger = touch;
        }
        // A finger may be about to scroll.
        let pressed = if mem.finger { clicked } else { down && crate::press::primary_down_plain(&ctx) };
        if pressed && !disabled && beside(&response) {
            if let Some(at) = ctx.input(|i| i.pointer.latest_pos()) {
                let part = nearest(&mem.machine, order, &rects, pattern.is_rtl(), at.x);
                ctx.memory_mut(|m| m.request_focus(part_id(id, part)));
            }
        }

        let now = part_with_focus();
        if now.is_none() {
            // Nothing is typed any more: February 30 is over.
            if mem.machine.leave() {
                if let Some(date) = mem.machine.value() {
                    let words = locale.text();
                    crate::announce(&ctx, words.selected_date(&words.full_date(date)).into_owned(), Politeness::Polite);
                }
                ctx.request_repaint();
            }
            if mem.left_incomplete != mem.machine.is_incomplete() {
                mem.left_incomplete = mem.machine.is_incomplete();
                ctx.request_repaint();
            }
        } else if !mem.machine.is_incomplete() {
            mem.left_incomplete = false;
        }
        if now != drawn_focused || now.is_some() != focused {
            ctx.request_repaint();
        }
        let value = mem.machine.value();
        let committed = now.is_none() && value != mem.saved;
        if committed {
            mem.saved = value;
        }
        let changed = (value != *self.value).then_some(how);
        if changed.is_some() {
            *self.value = value;
            response.mark_changed();
        }
        let (editing, settled) = (mem.machine.is_editing(), mem.machine.settled());
        ctx.data_mut(|d| d.insert_temp(mem_id, mem));
        DateFieldOutput {
            response,
            changed,
            committed,
            editing,
            settled,
            error,
            first: part_id(id, order[0]),
            last: part_id(id, order[2]),
            has_focus: now.is_some(),
            inner: shown.inner,
        }
    }

    /// What is wrong. Someone who is typing hears nothing new: it is about the date that is settled.
    fn error(&self, mem: &Mem, pattern: &DatePattern<'_>, locale: &Locale) -> Option<String> {
        let words = locale.text();
        if mem.left_incomplete && mem.machine.is_incomplete() {
            return Some(words.date_incomplete().into_owned());
        }
        if self.needed && mem.machine.settled().is_none() && !mem.machine.is_editing() {
            return Some(words.date_incomplete().into_owned());
        }
        let date = mem.machine.settled()?;
        let text = match (self.min, self.max) {
            (Some(min), _) if date < min => words.date_too_early(&pattern.format(min)),
            (_, Some(max)) if date > max => words.date_too_late(&pattern.format(max)),
            _ if self.unavailable.as_ref().is_some_and(|f| f(date)) => words.date_unavailable(),
            _ if self.not_before.is_some_and(|first| date < first) => words.range_reversed(),
            _ => return None,
        };
        Some(text.into_owned())
    }
}

impl DateFieldParts<'_> {
    /// The field's state, for painting a frame around it.
    pub fn state(&self) -> DateFieldState {
        self.state
    }

    /// What is wrong with the date, to show it below the field. See [`DateFieldOutput::error`].
    pub fn error(&self) -> Option<&str> {
        self.error
    }

    /// The parts in a row, with what is between them. Lay them out exactly once. Each gets a place of a
    /// size that doesn't depend on its number, and `segment` and `separator` draw in the middle of it.
    pub fn segments(&mut self, ui: &mut Ui, mut segment: impl FnMut(&mut Ui, &DateSegment<'_>), mut separator: impl FnMut(&mut Ui, &str)) -> Response {
        let ctx = self.ctx.clone();
        let words = self.locale.text();
        let width = |text: &str| ctx.fonts_mut(|f| text.chars().map(|c| f.glyph_width(&self.font, c)).sum::<f32>());
        let digit = ('0'..='9').map(|c| width(c.encode_utf8(&mut [0; 4]))).fold(0.0, f32::max);
        let height = ctx.fonts_mut(|f| f.row_height(&self.font)).max(self.size.y).ceil();
        // A year has as much room beside its digits as a day, which is as wide as a target has to be. At least a point,
        // so that the look of one with the focus doesn't touch its digits.
        let beside = (self.size.x - 2.0 * digit).max(2.0);
        let places: Vec<(DatePart, f32, &str, f32)> = self
            .pattern
            .iter()
            .map(|(part, after)| {
                let numbers = digit * part.digits() as f32;
                let wide = (numbers.max(width(&words.date_placeholder(part))) + beside).ceil();
                (part, wide, after, width(after).ceil())
            })
            .collect();
        let total = places.iter().map(|p| p.1 + p.3).sum();
        let (row, response) = ui.allocate_exact_size(Vec2::new(total, height), Sense::hover());
        // In a `Ui` of their own: where the parts are doesn't concern what comes after.
        let mut ui = ui.new_child(UiBuilder::new().max_rect(row));
        let mut at = 0.0;
        let rtl = self.pattern.is_rtl();
        let mut place = |width: f32| {
            let x = if rtl { row.max.x - at - width } else { row.min.x + at };
            at += width;
            Rect::from_min_size(egui::pos2(x, row.min.y), Vec2::new(width, height))
        };
        for (i, (part, wide, after, gap)) in places.into_iter().enumerate() {
            let rect = place(wide);
            self.rects[i] = rect;
            self.one(&mut ui, part, i == 0, rect, &mut segment);
            if !after.is_empty() {
                let rect = place(gap);
                face(&mut ui, self.spacing, self.id.with(("bisque::separator", i)), rect, |ui| separator(ui, after));
            }
        }
        response
    }

    fn one(&mut self, ui: &mut Ui, part: DatePart, first: bool, rect: Rect, draw: &mut impl FnMut(&mut Ui, &DateSegment<'_>)) {
        let ctx = self.ctx.clone();
        let id = part_id(self.id, part);
        let state = self.state;
        let sense = if self.focusable { Sense::click() } else { Sense::CLICK };
        let mut builder = UiBuilder::new().scope_id(id).sense(sense).accessibility_parent(self.id).max_rect(rect);
        if state.disabled && ui.is_enabled() {
            builder = builder.disabled();
        }
        // egui takes the focus away each time it looks at the part, the last time when its `Ui` ends.
        let kept = self.keep == Some(part);
        let hold = || {
            if kept && ctx.memory(|m| m.focused().is_none()) {
                ctx.memory_mut(|m| m.request_focus(id));
            }
        };
        ui.scope_builder(builder, |ui| {
            ui.set_min_size(rect.size());
            let response = ui.response();
            hold();
            crate::host::keep_keys(&ctx, id, OWN_KEYS);
            if response.has_focus() {
                ctx.memory_mut(|m| m.set_focus_lock_filter(id, OWN_KEYS));
            }
            crate::press::drive(&response, PressConfig::BUTTON.disabled(state.disabled));
            // The press machine does it only for what is a Tab stop, which one in a toolbar need not be.
            if !self.focusable && !state.disabled && crate::press::is_over(&response) && crate::press::primary_down_plain(&ctx) {
                response.request_focus();
            }
            let focused = !state.disabled && response.has_focus();
            if focused {
                self.focused = Some(part);
            }
            let words = self.locale.text();
            let number = self.machine.part(part);
            let editable = !state.disabled && !state.read_only;
            if ctx.accesskit_node_builder(id, |_| ()).is_some() {
                let value = match number {
                    None => words.empty(),
                    Some(n @ 1..) if part == DatePart::Month => format!("{n} – {}", words.month_name(n as u8)).into(),
                    Some(n) => n.to_string().into(),
                };
                let name = format!("{}, {}", words.date_part(part), self.label);
                crate::a11y(&ctx, id, |n| {
                    n.set_role(accesskit::Role::SpinButton);
                    n.set_label(name);
                    n.set_value(&*value);
                    if let Some(number) = number.filter(|n| *n > 0) {
                        n.set_numeric_value(f64::from(number));
                    }
                    n.set_min_numeric_value(1.0);
                    n.set_max_numeric_value(f64::from(part.max()));
                    n.set_numeric_value_step(1.0);
                    n.set_numeric_value_jump(f64::from(machine::page(part)));
                    n.set_bounds(crate::bounds(rect));
                    if (first || state.invalid) && !self.about.is_empty() {
                        n.set_description(self.about.as_str());
                    }
                    if self.required {
                        n.set_required();
                    }
                    if state.invalid {
                        n.set_invalid(accesskit::Invalid::True);
                    }
                    if state.read_only {
                        n.set_read_only();
                    }
                    if state.disabled {
                        n.set_disabled();
                    } else {
                        n.add_action(accesskit::Action::Focus);
                    }
                    if editable {
                        n.add_action(accesskit::Action::Increment);
                        n.add_action(accesskit::Action::Decrement);
                        n.add_action(accesskit::Action::SetValue);
                    }
                });
            }
            if focused && editable && ctx.input(|i| i.has_touch_screen()) {
                // The keyboard on the screen. Elsewhere digits come without an input method.
                let to_global = ctx.layer_transform_to_global(ui.layer_id()).unwrap_or_default();
                let rect = to_global * rect;
                let ime = egui::output::IMEOutput { purpose: egui::IMEPurpose::Normal, rect, cursor_rect: rect, should_interrupt_composition: false };
                ctx.output_mut(|o| o.ime = Some(ime));
            }
            let look = DateSegment {
                part,
                text: number.map_or_else(|| words.date_placeholder(part), |n| self.pattern.number(part, n).into()),
                number,
                focused,
                focus_visible: focused && crate::modality::focus_visible(&ctx),
                hovered: !state.disabled && crate::press::is_over(&response),
                disabled: state.disabled,
                read_only: state.read_only,
                invalid: state.invalid,
            };
            face(ui, self.spacing, id.with("bisque::face"), rect, |ui| draw(ui, &look));
            crate::reveal_focus(ui, id, rect);
        });
        hold();
    }
}

/// Keys that egui must not move the focus with. Tab too: several can come in one frame, with digits between them, and
/// egui would see one.
const OWN_KEYS: EventFilter = EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true };

pub(crate) fn part_id(field: Id, part: DatePart) -> Id {
    field.with(("bisque::date-part", part))
}

/// What the app draws at `rect`, in its middle, for the eye only.
fn face(ui: &mut Ui, spacing: Vec2, id: Id, rect: Rect, add: impl FnOnce(&mut Ui)) {
    let layout = egui::Layout::centered_and_justified(egui::Direction::TopDown);
    let mut ui = ui.new_child(UiBuilder::new().scope_id(id).max_rect(rect).layout(layout));
    crate::a11y(ui.ctx(), id, |n| n.set_hidden());
    ui.set_clip_rect(ui.clip_rect().intersect(rect.expand(1.0)));
    ui.spacing_mut().item_spacing = spacing;
    ui.style_mut().interaction.selectable_labels = false;
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
    add(&mut ui);
}

/// The pointer is on something that takes the press. egui gives a press also to what is only near, and between two
/// narrow parts both are: those count only when the pointer is on them.
pub(crate) fn on_other(response: &Response, id: Id) -> bool {
    let ctx = &response.ctx;
    let hits: Vec<_> = ctx.viewport(|v| [v.hits.click, v.hits.drag].into_iter().flatten().collect());
    hits.into_iter().any(|w| {
        let inside = w.id != id && w.layer_id == response.layer_id && w.enabled && response.rect.contains_rect(w.interact_rect);
        let ours = DatePart::ALL.into_iter().any(|p| part_id(id, p) == w.id);
        inside && (!ours || ctx.rect_contains_pointer(w.layer_id, w.interact_rect))
    })
}

/// The part that a press beside them is for: the one before it, and of several empty ones in a row the
/// first (React Aria `useDatePickerGroup`).
fn nearest(field: &machine::DateField, order: [DatePart; 3], rects: &[Rect; 3], rtl: bool, x: f32) -> DatePart {
    let before = |r: &Rect| if rtl { r.max.x >= x } else { r.min.x <= x };
    let mut at = rects.iter().rposition(before).unwrap_or(2);
    while at > 0 && field.part(order[at]).is_none() && field.part(order[at - 1]).is_none() {
        at -= 1;
    }
    order[at]
}

/// This frame's keys and text, in the order they came; what the field uses is taken out of the input.
/// Returns where the focus leaves the field to, if it does: what comes after that is for others.
fn keys(ctx: &Context, field: &mut machine::DateField, props: &Props<'_>, composing: bool, neighbours: [Option<Id>; 2]) -> Option<Away> {
    let mut events = ctx.input(|i| i.events.clone());
    let before = events.len();
    let rtl = props.pattern.is_rtl();
    let (mut away, mut cut) = (None, false);
    events.retain_mut(|event| {
        if away.is_some() {
            return true;
        }
        match event {
            Event::Key { key: Key::Tab, pressed: true, modifiers: m, .. } if !composing && (m.is_none() || m.shift_only()) => {
                // Used here, it isn't for a second field as well.
                let used = field.go(props, if m.shift { -1 } else { 1 });
                if !used {
                    field.take_past();
                    away = Some(Away::Tab(if m.shift { FocusDirection::Previous } else { FocusDirection::Next }));
                }
                !used
            }
            // With Ctrl, Alt or Shift they belong to the app.
            Event::Key { key, pressed: true, modifiers: m, .. } if !composing && m.is_none() => {
                let key = match key {
                    Key::ArrowRight => [DKey::Next, DKey::Previous][usize::from(rtl)],
                    Key::ArrowLeft => [DKey::Previous, DKey::Next][usize::from(rtl)],
                    Key::Backspace | Key::Delete => DKey::Backspace,
                    _ if !props.editable => return true,
                    Key::ArrowUp => DKey::Up,
                    Key::ArrowDown => DKey::Down,
                    Key::PageUp => DKey::PageUp,
                    Key::PageDown => DKey::PageDown,
                    Key::Home => DKey::First,
                    Key::End => DKey::Last,
                    _ => return true,
                };
                field.key(props, key);
                away = past(field, neighbours);
                false
            }
            Event::Text(text) | Event::Ime(ImeEvent::Commit(text)) => {
                let mut used = false;
                let mut left = text.chars();
                for c in left.by_ref() {
                    used |= field.text(props, c.encode_utf8(&mut [0; 4]));
                    away = past(field, neighbours);
                    if away.is_some() {
                        break;
                    }
                }
                let rest = left.as_str().to_owned();
                if used && away.is_some() && !rest.is_empty() {
                    // The next field's.
                    (*text, cut) = (rest, true);
                    return true;
                }
                !used
            }
            Event::Ime(ImeEvent::DeleteSurrounding { before_chars, .. }) => {
                for _ in 0..*before_chars {
                    field.key(props, DKey::Backspace);
                }
                false
            }
            Event::Copy | Event::Cut => {
                let Some(date) = field.value() else { return true };
                ctx.copy_text(props.pattern.format(date));
                if matches!(event, Event::Cut) {
                    field.clear(props);
                }
                false
            }
            Event::Paste(text) => !field.paste(props, text),
            _ => true,
        }
    });
    if cut || events.len() != before {
        ctx.input_mut(|i| i.events = events);
    }
    away
}

/// Where the focus goes from the field.
enum Away {
    Tab(FocusDirection),
    To(Id),
}

/// To the field before or after this one, if it was at its end.
fn past(field: &mut machine::DateField, [before, after]: [Option<Id>; 2]) -> Option<Away> {
    let to = match field.take_past() {
        ..0 => before,
        0 => None,
        1.. => after,
    };
    to.map(Away::To)
}

/// What an assistive technology asks of the parts, wherever the focus is. `true` if it did.
fn assist(ctx: &Context, id: Id, field: &mut machine::DateField, props: &Props<'_>) -> bool {
    let mut any = false;
    for part in DatePart::ALL {
        let at = AtActions::read(ctx, part_id(id, part));
        if !at.any() {
            continue;
        }
        any = true;
        if at.focus || at.click {
            field.focus(Some(part));
            ctx.memory_mut(|m| m.request_focus(part_id(id, part)));
        }
        for _ in 0..at.increment.min(100) {
            field.step(props, part, 1);
        }
        for _ in 0..at.decrement.min(100) {
            field.step(props, part, -1);
        }
        match at.set_value {
            Some(SetValue::Number(number)) => field.set(props, part, number.round() as u16),
            Some(SetValue::Text(text)) => {
                let current = field.current();
                field.focus(Some(part));
                field.paste(props, &text);
                field.focus(current);
            }
            None => {}
        }
    }
    any
}
