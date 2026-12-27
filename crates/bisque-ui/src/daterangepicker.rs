//! Date range picker: two [`DateField`]s, for the first and the last day, and a button that opens a
//! [`Calendar::range`] (React Aria `useDateRangePicker`).
//!
//! It is a [`crate::DatePicker`] for two dates. What is different:
//!
//! - **The two fields are like one:** the arrow keys go from one to the other, and so does typing. After
//!   the last digit of the first day the next one is for the last day.
//! - **The value is a range or nothing.** With one day, or with the last before the first, it is `None`; the
//!   days stay in the fields. The last day is invalid then as soon as it is typed, and an empty one when the
//!   focus has left both.
//! - **In the calendar** a range takes two days, and closes it with the second. The first Escape gives up a
//!   range that was begun, the next one closes the calendar.
//!
//! ```no_run
//! # egui::__run_test_ui(|ui| {
//! use bisque_ui::core::{Date, DateRange};
//! let today = Date::new(2026, 12, 24).unwrap();
//! let mut trip: Option<DateRange> = None;
//! let out = bisque_ui::DateRangePicker::new("Trip", &mut trip, today).min(today).show(
//!     ui,
//!     |ui, picker| {
//!         picker.start(ui, |ui, f| drop(f.segments(ui, |ui, part| drop(ui.label(&*part.text)), |ui, t| drop(ui.label(t)))));
//!         ui.label("–");
//!         picker.end(ui, |ui, f| drop(f.segments(ui, |ui, part| drop(ui.label(&*part.text)), |ui, t| drop(ui.label(t)))));
//!         picker.button(ui, |ui, _| ui.label("v"));
//!     },
//!     |ui, calendar| {
//!         calendar.previous(ui, |ui, _| ui.label("<"));
//!         calendar.next(ui, |ui, _| ui.label(">"));
//!         calendar.month(ui, 0, |ui, h| drop(ui.label(&*h.text)), |ui, day| drop(ui.label(day.date.day().to_string())));
//!     },
//! );
//! if out.committed { /* save `trip` */ }
//! # });
//! ```

use bisque_core::{Date, DateRange, PointerType};
use egui::accesskit::Role;
use egui::{Id, PointerButton, Rect, Response, Ui, UiBuilder};

use crate::button::{ButtonOutput, ButtonState};
use crate::calendar::{Calendar, CalendarParts};
use crate::datefield::{DateField, DateFieldParts};
use crate::datepicker::{calendar_button, Opener};

type SetUpFields<'a> = Option<Box<dyn for<'c> Fn(DateField<'c>) -> DateField<'c> + 'a>>;
type SetUpCalendar<'a> = Option<Box<dyn for<'c> FnOnce(Calendar<'c, DateRange>) -> Calendar<'c, DateRange> + 'a>>;

/// What [`DateRangePicker::show`] returns.
#[derive(Debug)]
pub struct DateRangePickerOutput<R> {
    /// The response of all of it.
    pub response: Response,
    /// The value is another one now, and how it was changed. It can be one that is half typed.
    pub changed: Option<PointerType>,
    /// The user is done with a new value: it was chosen, or the focus left both fields. Save it now, also when
    /// it is `None`.
    pub committed: bool,
    /// Someone is in the middle of typing one of the days.
    pub editing: bool,
    /// What is wrong with the first and with the last day: see [`crate::DateFieldOutput::error`].
    pub errors: [Option<String>; 2],
    /// The calendar is open.
    pub open: bool,
    /// The first part of the first day, to give it the focus. It is always the same. `None` if that field
    /// wasn't laid out.
    pub first: Option<Id>,
    /// What your closure for the fields returned.
    pub inner: R,
}

/// A headless picker for a range of dates. See the [module docs](self).
pub struct DateRangePicker<'a> {
    value: &'a mut Option<DateRange>,
    options: Options<'a>,
    keep_open: bool,
    reset: bool,
    calendar: SetUpCalendar<'a>,
    animation: f32,
}

/// What both fields and the calendar need.
struct Options<'a> {
    label: String,
    today: Date,
    placeholder: Date,
    min: Option<Date>,
    max: Option<Date>,
    unavailable: Option<Box<dyn Fn(Date) -> bool + 'a>>,
    read_only: bool,
    disabled: bool,
    fields: SetUpFields<'a>,
}

/// The parts of a range picker that are always there, for [`DateRangePicker::show`].
pub struct DateRangePickerParts<'p> {
    options: &'p Options<'p>,
    /// What the fields are called.
    labels: [String; 2],
    days: &'p mut [Option<Date>; 2],
    /// Of the frame before.
    before: Mem,
    reset: bool,
    fields: [Option<Field>; 2],
    name: String,
    about: String,
    usable: bool,
    pressed: bool,
    button: Option<Response>,
}

/// What a field said.
struct Field {
    rect: Rect,
    /// Its first and last part.
    ends: [Id; 2],
    changed: Option<PointerType>,
    settled: Option<Date>,
    editing: bool,
    has_focus: bool,
    error: Option<String>,
}

#[derive(Clone, Copy, Default)]
struct Mem {
    /// What the two fields have.
    days: [Option<Date>; 2],
    /// The value as it was left here: another one is the app's.
    given: Option<DateRange>,
    /// The value that was committed last, or came from the app.
    saved: Option<DateRange>,
    /// It was left with one of the days empty.
    left_half: bool,
    /// The focus was in one of the fields.
    focused: bool,
    /// A finger is what went down last.
    finger: bool,
    /// The first and the last part of each field.
    ends: [Option<[Id; 2]>; 2],
}

fn range_of(days: [Option<Date>; 2]) -> Option<DateRange> {
    match days {
        [Some(start), Some(end)] if start <= end => Some(DateRange::new(start, end)),
        _ => None,
    }
}

impl<'a> DateRangePicker<'a> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.options.label
    }

    /// Is it disabled, for a look that shows it?
    pub fn is_disabled(&self) -> bool {
        self.options.disabled
    }

    /// A picker named `label`. `today` is marked in the calendar, and is the placeholder.
    pub fn new(label: impl Into<String>, value: &'a mut Option<DateRange>, today: Date) -> Self {
        let options = Options {
            label: label.into(),
            today,
            placeholder: today,
            min: None,
            max: None,
            unavailable: None,
            read_only: false,
            disabled: false,
            fields: None,
        };
        Self { value, options, keep_open: false, reset: false, calendar: None, animation: 0.0 }
    }

    /// A date near to most answers: the calendar opens there without a date, and an empty part of a field
    /// becomes that of it with the first Up or Down (default: today). For the last day it is the first day, once
    /// there is one.
    pub fn placeholder(mut self, date: Date) -> Self {
        self.options.placeholder = date;
        self
    }

    /// The first date that is valid.
    pub fn min(mut self, date: impl Into<Option<Date>>) -> Self {
        self.options.min = date.into();
        self
    }

    /// The last date that is valid.
    pub fn max(mut self, date: impl Into<Option<Date>>) -> Self {
        self.options.max = date.into();
        self
    }

    /// Dates that a range can't begin or end with, such as those that are booked. In the calendar it can't have
    /// them in it either ([`Calendar::across_unavailable`]). It is asked for every day shown on every frame.
    pub fn unavailable(mut self, unavailable: impl Fn(Date) -> bool + 'a) -> Self {
        self.options.unavailable = Some(Box::new(unavailable));
        self
    }

    /// It can be read and copied, but not changed. The calendar doesn't open.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.options.read_only = read_only;
        self
    }

    /// Disable all of it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.options.disabled = disabled;
        self
    }

    /// The calendar stays open when a range is chosen.
    pub fn keep_open(mut self, keep: bool) -> Self {
        self.keep_open = keep;
        self
    }

    /// Show the value again, and forget what is half typed: when a form is reset. `None` as the value doesn't do
    /// that by itself, as it is also the value of one day.
    pub fn reset(mut self, reset: bool) -> Self {
        self.reset = reset;
        self
    }

    /// Set up both fields further: `|f| f.required(true)`.
    pub fn fields(mut self, set_up: impl for<'c> Fn(DateField<'c>) -> DateField<'c> + 'a) -> Self {
        self.options.fields = Some(Box::new(set_up));
        self
    }

    /// Set up the calendar further: `|c| c.months(2).can_end(|start, end| ..)`.
    pub fn calendar(mut self, set_up: impl for<'c> FnOnce(Calendar<'c, DateRange>) -> Calendar<'c, DateRange> + 'a) -> Self {
        self.calendar = Some(Box::new(set_up));
        self
    }

    /// Animate the popup in and out over this many seconds.
    pub fn animation(mut self, seconds: f32) -> Self {
        self.animation = seconds;
        self
    }

    /// Show it in the plain look, with its name above it and what is wrong with it below ([`crate::plain::date_range`],
    /// [`crate::plain::calendar`]).
    pub fn ui(self, ui: &mut Ui) -> DateRangePickerOutput<()> {
        let (label, width) = (self.options.label.clone(), crate::plain::field_width(ui));
        crate::plain::checked(ui, &label, width, |ui| {
            let days = |ui: &mut Ui, cal: &mut CalendarParts<'_>| crate::plain::calendar_popup(ui, cal);
            let out = self.show(ui, |ui, picker| _ = crate::plain::date_range(ui, picker, width), days);
            let says = out.errors.iter().flatten().next().cloned();
            let wrong = says.is_some();
            (out, says.unwrap_or_default(), wrong)
        })
    }

    /// Show it: `content` lays out the fields and the button, `calendar` the parts of the calendar when it is
    /// open.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        content: impl FnOnce(&mut Ui, &mut DateRangePickerParts<'_>) -> R,
        calendar: impl FnOnce(&mut Ui, &mut CalendarParts<'_>),
    ) -> DateRangePickerOutput<R> {
        let Self { value, options, keep_open, reset, calendar: set_up, animation } = self;
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::daterangepicker", &options.label));
        // One that wasn't there last frame starts anew.
        let there = |m: &Mem| m.ends[0].is_some_and(|e| crate::host::widget_exists(&ctx, e[0]));
        let known: Option<Mem> = ctx.data(|d| d.get_temp(id)).filter(|m| !reset && there(m) && m.given == *value);
        let mut mem = known.unwrap_or_else(|| Mem {
            days: [value.map(DateRange::start), value.map(DateRange::end)],
            given: *value,
            saved: *value,
            left_half: false,
            focused: false,
            finger: false,
            ends: ctx.data(|d| d.get_temp::<Mem>(id)).unwrap_or_default().ends,
        });

        let locale = crate::locale(&ctx);
        let words = locale.text();
        let before = mem;
        let mut parts = DateRangePickerParts {
            options: &options,
            labels: [words.start_date_of(&options.label).into_owned(), words.end_date_of(&options.label).into_owned()],
            days: &mut mem.days,
            before,
            reset,
            fields: [None, None],
            name: words.calendar_of(&options.label).into_owned(),
            about: value.map_or_else(String::new, |range| words.selected_range(range).into_owned()),
            usable: !options.disabled && !options.read_only && ui.is_enabled(),
            pressed: false,
            button: None,
        };
        let shown = ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
            crate::a11y(&ctx, id, |n| {
                n.set_role(Role::Group);
                n.set_label(options.label.as_str());
                if options.disabled {
                    n.set_disabled();
                }
            });
            content(ui, &mut parts)
        });
        let DateRangePickerParts { fields, usable, pressed, button, .. } = parts;
        let mut response = shown.response;
        let rect = response.rect;
        crate::a11y(&ctx, id, |n| n.set_bounds(crate::bounds(rect)));

        // As in a field: on the press, and again with the release, when egui takes the focus away.
        let (down, up, clicked, touch) =
            ctx.input(|i| (i.pointer.button_pressed(PointerButton::Primary), i.pointer.any_released(), i.pointer.primary_clicked(), i.any_touches()));
        if down {
            mem.finger = touch;
        }
        // A finger may be about to scroll.
        let pressed_here = if mem.finger { clicked } else { (down && crate::press::primary_down_plain(&ctx)) || (up && mem.focused) };
        let to = pressed_here.then(|| pressed_between(&response, id, &fields)).flatten();
        if let Some(to) = to {
            ctx.memory_mut(|m| m.request_focus(to));
        }
        let focused = to.is_some() || fields.iter().flatten().any(|f| f.has_focus);
        mem.focused = focused;
        let settled = [0, 1].map(|i| fields[i].as_ref().and_then(|f| f.settled));
        let mut editing = fields.iter().flatten().any(|f| f.editing);
        let mut how = fields.iter().flatten().find_map(|f| f.changed);
        let mut chosen = false;

        let opener = Opener { button, pressed, in_field: focused, usable, animation };
        let mut range = range_of(settled);
        let (open, picked) = opener.show(&ctx, id, |ui| {
            let mut days = Calendar::range(options.label.as_str(), &mut range, options.today);
            days = days.min(options.min).max(options.max).start_at(settled[0].or(settled[1]).unwrap_or(options.placeholder));
            if let Some(taken) = options.unavailable.as_deref() {
                days = days.unavailable(taken);
            }
            if let Some(set_up) = set_up {
                days = set_up(days);
            }
            let out = days.show(ui, calendar);
            (out.grid, out.chosen.is_some() && !keep_open, out.chosen.map(|range| (range, out.changed)))
        });
        if let Some((range, by)) = picked.flatten() {
            let days = [Some(range.start()), Some(range.end())];
            if mem.days != days {
                mem.days = days;
                (how, editing, chosen) = (by.or(Some(PointerType::Keyboard)), false, true);
            }
        }

        let now = range_of(mem.days);
        let half = mem.days[0].is_some() != mem.days[1].is_some();
        let left_half = half && (mem.left_half || !(focused || open));
        if left_half != mem.left_half {
            mem.left_half = left_half;
            ctx.request_repaint();
        }
        let committed = (chosen || !focused) && now != mem.saved;
        if committed {
            mem.saved = now;
        }
        let changed = if now == *value { None } else { how.or(Some(PointerType::Keyboard)) };
        if changed.is_some() {
            *value = now;
            response.mark_changed();
        }
        if changed.is_some() || chosen || mem.days != before.days {
            // The other field, and what the button says.
            ctx.request_repaint();
        }
        mem.given = now;
        mem.ends = [0, 1].map(|i| fields[i].as_ref().map(|f| f.ends));
        ctx.data_mut(|d| d.insert_temp(id, mem));
        let first = mem.ends[0].map(|e| e[0]);
        let errors = fields.map(|f| f.and_then(|f| f.error).filter(|_| !chosen));
        DateRangePickerOutput { response, changed, committed, editing, errors, open, first, inner: shown.inner }
    }
}

impl DateRangePickerParts<'_> {
    /// The field for the first day. Lay out its [`DateFieldParts::segments`]. Before [`Self::end`], and once.
    pub fn start<R>(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &mut DateFieldParts<'_>) -> R) -> R {
        self.field(ui, 0, content)
    }

    /// The field for the last day.
    pub fn end<R>(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &mut DateFieldParts<'_>) -> R) -> R {
        self.field(ui, 1, content)
    }

    fn field<R>(&mut self, ui: &mut Ui, i: usize, content: impl FnOnce(&mut Ui, &mut DateFieldParts<'_>) -> R) -> R {
        let o = self.options;
        let start = self.fields[0].as_ref().and_then(|f| f.settled);
        let placeholder = start.filter(|_| i == 1).unwrap_or(o.placeholder);
        let mut field = DateField::new(self.labels[i].as_str(), &mut self.days[i], placeholder);
        field = field.min(o.min).max(o.max).read_only(o.read_only).disabled(o.disabled).reset(self.reset);
        if let Some(taken) = o.unavailable.as_deref() {
            field = field.unavailable(taken);
        }
        if let Some(set_up) = &o.fields {
            field = set_up(field);
        }
        field.needed = self.before.left_half;
        let ends = self.before.ends;
        if i == 0 {
            field.neighbours = [None, ends[1].map(|e| e[0])];
        } else {
            field.not_before = start;
            field.neighbours = [ends[0].map(|e| e[1]), None];
        }
        let out = field.show(ui, content);
        self.fields[i] = Some(Field {
            rect: out.response.rect,
            ends: [out.first, out.last],
            changed: out.changed,
            settled: out.settled,
            editing: out.editing,
            has_focus: out.has_focus,
            error: out.error,
        });
        out.inner
    }

    /// The button that opens the calendar, without which it doesn't open. Lay it out once.
    pub fn button<R>(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ButtonState) -> R) -> ButtonOutput<R> {
        let out = calendar_button(ui, &self.name, &self.about, self.usable, content);
        self.pressed |= out.pressed.is_some();
        self.button = Some(out.response.clone());
        out
    }
}

/// Where the focus goes for a press between the fields, or beside them: to the end of the one before, or to its
/// start if it is empty (React Aria).
fn pressed_between(group: &Response, id: Id, fields: &[Option<Field>; 2]) -> Option<Id> {
    let ctx = &group.ctx;
    if !crate::press::is_over(group) || crate::datefield::on_other(group, id) {
        return None;
    }
    let at = ctx.input(|i| i.pointer.interact_pos())?;
    let [start, end] = [fields[0].as_ref()?, fields[1].as_ref()?];
    if start.rect.contains(at) || end.rect.contains(at) {
        return None;
    }
    let past_end = if end.rect.min.x >= start.rect.max.x { at.x > end.rect.max.x } else { at.x < end.rect.min.x };
    let field = if past_end { end } else { start };
    Some(field.ends[usize::from(field.settled.is_some() || field.editing)])
}
