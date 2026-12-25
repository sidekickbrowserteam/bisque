//! Date picker: a [`DateField`] to type a date in, and a button that opens a [`Calendar`] to look for one
//! (React Aria `useDatePicker`; APG date picker dialog).
//!
//! - **The button** opens the calendar in a popup, and so does Alt+Down or Alt+Up anywhere in the picker. It
//!   opens at the date of the field, else at the placeholder, with the focus on the days.
//! - **Choosing a day** closes it, and so do Escape and a press beside it. The focus goes back to where it
//!   was: to the button, or to the part of the date that Alt+Down was pressed in.
//! - **While it is open** the page behind it is inert, and Tab goes round in it.
//! - **Limits** and dates that are taken are the same ones for both. In the field such a date can be typed,
//!   and is invalid then; in the calendar it can't be chosen.
//!
//! ```no_run
//! # egui::__run_test_ui(|ui| {
//! use bisque_ui::core::Date;
//! let today = Date::new(2026, 12, 24).unwrap();
//! let mut date = None;
//! let out = bisque_ui::DatePicker::new("Departure", &mut date, today).min(today).show(
//!     ui,
//!     |ui, picker| {
//!         picker.field.segments(ui, |ui, part| drop(ui.label(&*part.text)), |ui, between| drop(ui.label(between)));
//!         picker.button(ui, |ui, _| ui.label("v"));
//!     },
//!     |ui, calendar| {
//!         calendar.previous(ui, |ui, _| ui.label("<"));
//!         calendar.next(ui, |ui, _| ui.label(">"));
//!         calendar.month(ui, 0, |ui, h| drop(ui.label(&*h.text)), |ui, day| drop(ui.label(day.date.day().to_string())));
//!     },
//! );
//! if out.committed { /* save `date` */ }
//! # });
//! ```

use bisque_core::{Date, PointerType};
use egui::{Context, Id, Key, Modifiers, Response, Ui};

use crate::button::{Button, ButtonOutput, ButtonState};
use crate::calendar::{Calendar, CalendarParts};
use crate::datefield::{DateField, DateFieldParts};
use crate::dialog::Dialog;

type SetUpField<'a> = Option<Box<dyn for<'c> FnOnce(DateField<'c>) -> DateField<'c> + 'a>>;
type SetUpCalendar<'a> = Option<Box<dyn for<'c> FnOnce(Calendar<'c>) -> Calendar<'c> + 'a>>;

/// What [`DatePicker::show`] returns.
#[derive(Debug)]
pub struct DatePickerOutput<R> {
    /// The response of the field, with the button if that was drawn in it.
    pub response: Response,
    /// The value is another one now, and how it was changed. It can be one that is half typed.
    pub changed: Option<PointerType>,
    /// The user is done with a new value: it was chosen, or the focus left the field. Save it now, also when it
    /// is `None`.
    pub committed: bool,
    /// Someone is in the middle of typing it.
    pub editing: bool,
    /// The date when it was last whole, or gone: see [`crate::DateFieldOutput::settled`].
    pub settled: Option<Date>,
    /// What is wrong with the date: see [`crate::DateFieldOutput::error`].
    pub error: Option<String>,
    /// The calendar is open.
    pub open: bool,
    /// The first part of the date, to give it the focus. It is always the same.
    pub first: Id,
    /// What your closure for the field returned.
    pub inner: R,
}

/// A headless date picker. See the [module docs](self).
pub struct DatePicker<'a> {
    label: String,
    value: &'a mut Option<Date>,
    today: Date,
    placeholder: Date,
    min: Option<Date>,
    max: Option<Date>,
    unavailable: Option<Box<dyn Fn(Date) -> bool + 'a>>,
    read_only: bool,
    disabled: bool,
    keep_open: bool,
    field: SetUpField<'a>,
    calendar: SetUpCalendar<'a>,
    animation: f32,
}

/// The parts of a date picker that are always there, for [`DatePicker::show`].
pub struct DatePickerParts<'p, 'e> {
    /// The parts of the date: lay out its [`DateFieldParts::segments`] once.
    pub field: &'p mut DateFieldParts<'e>,
    name: String,
    about: String,
    usable: bool,
    pressed: bool,
    shown: Option<Response>,
}

#[derive(Clone, Copy, Default)]
struct Mem {
    open: bool,
    /// What takes the focus in the calendar.
    grid: Option<Id>,
}

impl<'a> DatePicker<'a> {
    /// A picker named `label`. `today` is marked in the calendar, and is the placeholder.
    pub fn new(label: impl Into<String>, value: &'a mut Option<Date>, today: Date) -> Self {
        Self {
            label: label.into(),
            value,
            today,
            placeholder: today,
            min: None,
            max: None,
            unavailable: None,
            read_only: false,
            disabled: false,
            keep_open: false,
            field: None,
            calendar: None,
            animation: 0.0,
        }
    }

    /// A date near to most answers: the calendar opens there without a date, and an empty part of the field
    /// becomes that of it with the first Up or Down (default: today).
    pub fn placeholder(mut self, date: Date) -> Self {
        self.placeholder = date;
        self
    }

    /// The first date that is valid.
    pub fn min(mut self, date: impl Into<Option<Date>>) -> Self {
        self.min = date.into();
        self
    }

    /// The last date that is valid.
    pub fn max(mut self, date: impl Into<Option<Date>>) -> Self {
        self.max = date.into();
        self
    }

    /// Dates that can't be chosen, such as those that are booked. It is asked for every day shown on every
    /// frame.
    pub fn unavailable(mut self, unavailable: impl Fn(Date) -> bool + 'a) -> Self {
        self.unavailable = Some(Box::new(unavailable));
        self
    }

    /// It can be read and copied, but not changed. The calendar doesn't open.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Disable all of it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The calendar stays open when a day is chosen.
    pub fn keep_open(mut self, keep: bool) -> Self {
        self.keep_open = keep;
        self
    }

    /// Set up the field further: `|f| f.required(true).description("As in your passport")`.
    pub fn field(mut self, set_up: impl for<'c> FnOnce(DateField<'c>) -> DateField<'c> + 'a) -> Self {
        self.field = Some(Box::new(set_up));
        self
    }

    /// Set up the calendar further: `|c| c.months(2).week_numbers(true)`.
    pub fn calendar(mut self, set_up: impl for<'c> FnOnce(Calendar<'c>) -> Calendar<'c> + 'a) -> Self {
        self.calendar = Some(Box::new(set_up));
        self
    }

    /// Animate the popup in and out over this many seconds.
    pub fn animation(mut self, seconds: f32) -> Self {
        self.animation = seconds;
        self
    }

    /// Show it: `content` lays out the field and the button, `calendar` the parts of the calendar when it is
    /// open.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        content: impl FnOnce(&mut Ui, &mut DatePickerParts<'_, '_>) -> R,
        calendar: impl FnOnce(&mut Ui, &mut CalendarParts<'_>),
    ) -> DatePickerOutput<R> {
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::datepicker", &self.label));
        let mut mem: Mem = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let usable = !self.disabled && !self.read_only && ui.is_enabled();
        let locale = crate::locale(&ctx);
        let words = locale.text();
        let name = words.calendar_of(&self.label).into_owned();
        let about = self.value.map_or_else(String::new, |d| words.selected_date(&words.full_date(d)).into_owned());
        let taken = self.unavailable.as_deref();

        let mut field = DateField::new(self.label.as_str(), &mut *self.value, self.placeholder);
        field = field.min(self.min).max(self.max).read_only(self.read_only).disabled(self.disabled);
        if let Some(taken) = taken {
            field = field.unavailable(taken);
        }
        if let Some(set_up) = self.field {
            field = set_up(field);
        }
        let out = field.show(ui, |ui, field| {
            let in_field = field.state().focused;
            let mut parts = DatePickerParts { field, name, about, usable, pressed: false, shown: None };
            let inner = content(ui, &mut parts);
            (inner, in_field, parts.pressed, parts.shown)
        });
        let (inner, in_field, pressed, button) = out.inner;
        let (mut changed, mut committed, mut settled, mut error) = (out.changed, out.committed, out.settled, out.error);

        if changed.is_some() {
            // The button says the date too.
            ctx.request_repaint();
        }
        if pressed {
            mem.open = !mem.open;
        }
        let on_button = button.as_ref().is_some_and(Response::has_focus);
        if usable && !mem.open && (in_field || on_button) && alt_arrow(&ctx) {
            mem.open = true;
        }
        // Without its button it would have no place and no name.
        mem.open &= usable && button.is_some();

        let was_open = mem.open;
        let mut dialog = Dialog::popover(id.with("popup"), &mut mem.open).modal(true).animation(self.animation);
        if let Some(button) = &button {
            dialog = dialog.trigger(button);
        }
        if let Some(grid) = mem.grid {
            dialog = dialog.initial_focus(grid);
        }
        let mut shown = settled;
        let popup = dialog.show(&ctx, |ui, dialog| {
            let mut days = Calendar::new(self.label.as_str(), &mut shown, self.today);
            days = days.min(self.min).max(self.max).start_at(self.placeholder);
            if let Some(taken) = taken {
                days = days.unavailable(taken);
            }
            if let Some(set_up) = self.calendar {
                days = set_up(days);
            }
            let out = days.show(ui, calendar);
            if out.chosen.is_some() && !self.keep_open {
                dialog.request_close();
            }
            (out.grid, out.chosen, out.changed)
        });
        if let Some((grid, chosen, how)) = popup.inner {
            mem.grid = Some(grid);
            if chosen.is_some() && chosen != *self.value {
                *self.value = chosen;
                (changed, committed) = (how.or(Some(PointerType::Keyboard)), true);
                (settled, error) = (chosen, None);
                ctx.request_repaint();
            }
        }
        if mem.open != was_open {
            ctx.request_repaint();
        }
        let open = mem.open;
        ctx.data_mut(|d| d.insert_temp(id, mem));
        let editing = out.editing && !committed;
        DatePickerOutput { response: out.response, changed, committed, editing, settled, error, open, first: out.first, inner }
    }
}

impl DatePickerParts<'_, '_> {
    /// The button that opens the calendar, without which it doesn't open. Lay it out once, inside of the field's frame or beside it.
    pub fn button<R>(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ButtonState) -> R) -> ButtonOutput<R> {
        let out = Button::new(self.name.as_str()).disabled(!self.usable).description(self.about.as_str()).show(ui, content);
        self.pressed |= out.pressed.is_some();
        self.shown = Some(out.response.clone());
        out
    }
}

/// Alt+Down or Alt+Up, taken out of the input.
fn alt_arrow(ctx: &Context) -> bool {
    ctx.input_mut(|i| i.consume_key(Modifiers::ALT, Key::ArrowDown) | i.consume_key(Modifiers::ALT, Key::ArrowUp))
}
