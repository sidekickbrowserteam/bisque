//! Calendar: one month, or several side by side, to choose a date or a range of dates from (APG date
//! picker dialog and date grid; React Aria `useCalendar`, `useRangeCalendar`).
//!
//! - **One Tab stop for the days**, however many months there are. Arrows go from day to day across
//!   months, Home and End along the week, Page Up and Page Down by months and with Shift by years.
//! - **Unavailable days** can be gone to, so that nobody wonders where they went, but not chosen.
//!   Days before the minimum and after the maximum are disabled: nothing goes there.
//! - **Nothing jumps.** A month is always as high as one of six weeks, and has a width that doesn't
//!   depend on what is in it. What a press changes shows on the next frame, in all parts at once.
//! - **Screen readers** get a grid named after the month, columns with the full names of the
//!   weekdays, and each day once, by its date in full. When a button shows other months, their title
//!   is said.
//! - **A range** ([`Calendar::range`]) begins with one day and is finished with another; in between it goes
//!   to the current day, which is also the one the mouse is over. Dragging does both at once, and moves an
//!   end of the range there is; a finger holds a day first, as otherwise it scrolls. Escape gives up what
//!   was begun. Going elsewhere chooses it as it is shown, unless [`Calendar::give_up_on_leave`] says
//!   not to; a calendar that goes away with its popup chooses nothing.
//!
//! The app says which day today is, and draws the title, the buttons and every day. The words come
//! from [`crate::Locale`], and so does the first day of the week.
//!
//! ```no_run
//! # egui::__run_test_ui(|ui| {
//! use bisque_ui::core::Date;
//! let today = Date::new(2026, 12, 24).unwrap();
//! let mut date = None;
//! let out = bisque_ui::Calendar::new("Departure", &mut date, today).min(today).show(ui, |ui, cal| {
//!     ui.horizontal(|ui| {
//!         cal.previous(ui, |ui, _| ui.label("<"));
//!         ui.label(cal.title());
//!         cal.next(ui, |ui, _| ui.label(">"));
//!     });
//!     cal.month(ui, 0, |ui, h| drop(ui.label(&*h.text)), |ui, day| drop(ui.label(day.date.day().to_string())));
//! });
//! if out.changed.is_some() { /* `date` is another one */ }
//! # });
//! ```
//!
//! A range is the same with another value. A look that only knows `selected` works for it too:
//!
//! ```no_run
//! # egui::__run_test_ui(|ui| {
//! # let today = bisque_ui::core::Date::MIN;
//! let mut stay = None;
//! let nights = |from: bisque_ui::core::Date, to: bisque_ui::core::Date| from.number().abs_diff(to.number());
//! bisque_ui::Calendar::range("Stay", &mut stay, today).can_end(move |from, to| (1..=14).contains(&nights(from, to))).show(ui, |ui, cal| {
//!     cal.month(ui, 0, |ui, h| drop(ui.label(&*h.text)), |ui, day| {
//!         let ends = if day.range_start || day.range_end { "*" } else { "" };
//!         ui.label(format!("{}{ends}", day.date.day()));
//!     });
//! });
//! # });
//! ```

use std::borrow::Cow;

use bisque_core::calendar::{self as machine, day_at, weeks_in_month, EndRule, Key as CKey, Props, RangeCalendar, RangeProps, MAX_MONTHS, MAX_WEEKS};
use bisque_core::locale::first_day_of_week;
use bisque_core::press::PressConfig;
use bisque_core::{Collection, Date, DatePart, DateRange, Item, PointerType, Politeness, Weekday};
use egui::{accesskit, Context, Event, Id, Key, LayerId, Order, PointerButton, Pos2, Rect, Response, Sense, TouchPhase, Ui, UiBuilder, Vec2};

use crate::button::{Button, ButtonOutput, ButtonState};
use crate::listbox::note_drag;
use crate::Locale;

/// A day, for painting. It is as large as [`Calendar::day_size`] says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarDay {
    /// Which day.
    pub date: Date,
    /// It belongs to the month before or after.
    pub outside: bool,
    /// It is today.
    pub today: bool,
    /// It is the chosen one, or one of the range that is shown. Unavailable days in a range aren't.
    pub selected: bool,
    /// It is in the range that is shown, both ends included, also when it is unavailable. The date of a
    /// calendar for one date is a range of one day.
    pub in_range: bool,
    /// That range starts here.
    pub range_start: bool,
    /// It ends here. A range of one day also starts here.
    pub range_end: bool,
    /// The range is still being chosen: this isn't the app's value yet.
    pub preview: bool,
    /// It can be gone to, but not chosen, or a range that was begun can't be finished with it.
    pub unavailable: bool,
    /// It is before the minimum or after the maximum, or the calendar is disabled. While a range is being
    /// chosen also where an unavailable day is in between.
    pub disabled: bool,
    /// The keys act on it: the calendar has the focus and this is the current day.
    pub active: bool,
    /// It is active, and the user is on the keyboard or an assistive technology: show a ring.
    pub focus_visible: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// It is being pressed.
    pub pressed: bool,
}

/// What stands above a column or before a row, for painting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarHeading<'h> {
    /// "Thu", "52", or nothing above the week numbers.
    pub text: Cow<'h, str>,
    /// The column of this weekday.
    pub weekday: Option<Weekday>,
    /// The row of this week.
    pub week: Option<u8>,
}

/// What `show` returns: for one date, or a [`DateRange`].
#[derive(Debug)]
pub struct CalendarOutput<R, V = Date> {
    /// The whole calendar's response.
    pub response: Response,
    /// The date or range is another one now, and how it was chosen.
    pub changed: Option<PointerType>,
    /// A date was chosen, also when it is the one there was: a popup with the calendar closes.
    pub chosen: Option<V>,
    /// The day that a range began with which isn't finished yet.
    pub began: Option<Date>,
    /// The day the keys act on.
    pub current: Date,
    /// What takes the focus, for [`crate::Dialog::initial_focus`]. It is always the same, so keep it from
    /// the last frame: a dialog lays out what is in it before it gives it the focus.
    pub grid: Id,
    /// What your content closure returned.
    pub inner: R,
}

/// A headless calendar to choose one date from ([`Calendar::new`]), or a [`DateRange`]
/// ([`Calendar::range`]). See the [module docs](self).
pub struct Calendar<'a, V = Date> {
    value: &'a mut Option<V>,
    options: Options<'a>,
}

/// All but the value, which is drawn alike.
struct Options<'a> {
    label: String,
    today: Date,
    months: usize,
    page: Option<usize>,
    min: Option<Date>,
    max: Option<Date>,
    unavailable: Option<Box<dyn Fn(Date) -> bool + 'a>>,
    read_only: bool,
    disabled: bool,
    first_day: Option<Weekday>,
    outside: Option<bool>,
    week_numbers: bool,
    start_at: Option<Date>,
    day: Vec2,
    heading: f32,
    can_end: Option<Box<dyn Fn(Date, Date) -> bool + 'a>>,
    across: bool,
    give_up: bool,
}

/// The app's value.
enum Value<'v> {
    One(&'v mut Option<Date>),
    Range(&'v mut Option<DateRange>),
}

impl Value<'_> {
    /// One date is a range of one day.
    fn get(&self) -> Option<DateRange> {
        match self {
            Value::One(date) => date.map(|d| DateRange::new(d, d)),
            Value::Range(range) => **range,
        }
    }

    fn set(&mut self, to: DateRange) {
        match self {
            Value::One(date) => **date = Some(to.start()),
            Value::Range(range) => **range = Some(to),
        }
    }
}

#[derive(Clone, PartialEq)]
enum Machine {
    One(machine::Calendar),
    Range(RangeCalendar),
}

impl Machine {
    fn new(props: &RangeProps<'_>, value: &Value<'_>, start: Date) -> Self {
        match value {
            Value::One(date) => Machine::One(machine::Calendar::new(&props.calendar, **date, start)),
            Value::Range(range) => Machine::Range(RangeCalendar::new(props, **range, start)),
        }
    }

    fn sync(&mut self, props: &RangeProps<'_>, value: &Value<'_>) {
        match self {
            Machine::One(m) => m.sync(&props.calendar, value.get().map(DateRange::start)),
            Machine::Range(m) => m.sync(props, value.get()),
        }
    }

    fn calendar(&self) -> &machine::Calendar {
        match self {
            Machine::One(m) => m,
            Machine::Range(m) => m.calendar(),
        }
    }

    fn month(&self, index: usize) -> Date {
        self.calendar().month(index)
    }

    fn current(&self) -> Date {
        self.calendar().current()
    }

    fn began(&self) -> Option<Date> {
        match self {
            Machine::One(_) => None,
            Machine::Range(m) => m.began(),
        }
    }

    fn give_up(&mut self) -> bool {
        match self {
            Machine::One(_) => false,
            Machine::Range(m) => m.give_up(),
        }
    }

    fn key(&mut self, props: &RangeProps<'_>, key: CKey) -> Option<DateRange> {
        match self {
            Machine::One(m) => m.key(&props.calendar, key).map(|d| DateRange::new(d, d)),
            Machine::Range(m) => m.key(props, key),
        }
    }

    fn press(&mut self, props: &RangeProps<'_>, date: Date) -> Option<DateRange> {
        match self {
            Machine::One(m) => m.press(&props.calendar, date).map(|d| DateRange::new(d, d)),
            Machine::Range(m) => m.press(props, date),
        }
    }

    fn turn(&mut self, props: &RangeProps<'_>, times: i32) {
        match self {
            Machine::One(m) => m.turn(&props.calendar, times),
            Machine::Range(m) => m.turn(props, times),
        };
    }

    fn go(&mut self, props: &RangeProps<'_>, date: Date) {
        match self {
            Machine::One(m) => m.go(&props.calendar, date),
            Machine::Range(m) => m.go(props, date),
        }
    }
}

#[derive(Clone)]
struct Mem {
    machine: Machine,
    /// The finger that is down has moved: it scrolls.
    dragged: bool,
    /// The day that the pointer was on last, and the finger that went down on one, with the time.
    over: Option<Date>,
    held: Option<(Date, f64)>,
    /// The pointer is a finger. egui forgets it in the frame it is lifted.
    finger: bool,
    /// The Escape that gave up a range is still down: its repeats go nowhere.
    escaped: bool,
}

/// What was pressed while it was drawn. It takes effect when all is drawn.
#[derive(Default)]
struct Pass {
    pressed: Option<(Date, PointerType)>,
    at_focus: Option<Date>,
    turn: i32,
    go: Option<Date>,
    /// The current day is in this frame's accessibility tree.
    exposed: bool,
    /// The days were drawn as having the focus.
    focused: bool,
    /// Where the months are, if days are found by the pointer: for a range.
    places: Vec<Place>,
}

struct Place {
    month: Date,
    layer: LayerId,
    /// All of it, and what of that can be seen.
    all: Rect,
    seen: Rect,
}

struct Env<'e> {
    ctx: Context,
    /// The app's, for what it draws.
    spacing: Vec2,
    id: Id,
    focus_id: Id,
    props: Props<'e>,
    machine: &'e machine::Calendar,
    /// The range to draw: for one date the value.
    range: Option<DateRange>,
    /// It is a calendar for ranges.
    ranges: bool,
    /// The day that the range began with which is being chosen, and which days may finish it.
    began: Option<Date>,
    can_end: Option<EndRule<'e>>,
    today: Date,
    outside: bool,
    week_numbers: bool,
    day: Vec2,
    heading: f32,
    disabled: bool,
    focusable: bool,
    keep_focus: bool,
}

impl Env<'_> {
    fn is_unavailable(&self, date: Date) -> bool {
        let cannot_end = || self.began.zip(self.can_end).is_some_and(|(began, rule)| !rule.0(began, date));
        self.props.unavailable.is_some_and(|f| f(date)) || cannot_end()
    }
}

/// The parts of a calendar, for [`Calendar::show`].
pub struct CalendarParts<'e> {
    env: Env<'e>,
    locale: &'e Locale,
    pass: Pass,
}

impl<'a> Calendar<'a> {
    /// A calendar named `label`. `today` is marked, and is where it starts without a date.
    pub fn new(label: impl Into<String>, value: &'a mut Option<Date>, today: Date) -> Self {
        Self { value, options: Options::new(label.into(), today) }
    }

    /// Show it in the plain look ([`crate::plain::calendar`]). Its days are narrower where there is less room.
    pub fn ui(mut self, ui: &mut Ui) -> CalendarOutput<()> {
        self.options.fit(ui);
        self.show(ui, crate::plain::calendar)
    }

    /// Show it: `content` lays out its parts.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &mut CalendarParts<'_>) -> R) -> CalendarOutput<R> {
        let CalendarOutput { response, changed, chosen, began, current, grid, inner } = self.options.show(ui, Value::One(self.value), content);
        CalendarOutput { response, changed, chosen: chosen.map(DateRange::start), began, current, grid, inner }
    }
}

impl<'a> Calendar<'a, DateRange> {
    /// A calendar to choose a range of dates from, otherwise like [`Calendar::new`].
    pub fn range(label: impl Into<String>, value: &'a mut Option<DateRange>, today: Date) -> Self {
        Self { value, options: Options::new(label.into(), today) }
    }

    /// Which day (the second) may finish a range that began on the first of the two, which can be
    /// before or after it: at least three nights, or at most fourteen. The others are unavailable while
    /// a range is being chosen. It is asked for every day shown on every frame then.
    pub fn can_end(mut self, can_end: impl Fn(Date, Date) -> bool + 'a) -> Self {
        self.options.can_end = Some(Box::new(can_end));
        self
    }

    /// A range may have unavailable days in it, but not at its ends (default: it can't, and days behind
    /// them are disabled as soon as a range is begun).
    pub fn across_unavailable(mut self, across: bool) -> Self {
        self.options.across = across;
        self
    }

    /// A range that was begun is given up when the focus goes elsewhere (default: it is chosen as it is
    /// shown, as in React Aria).
    pub fn give_up_on_leave(mut self, give_up: bool) -> Self {
        self.options.give_up = give_up;
        self
    }

    /// Show it in the plain look ([`crate::plain::calendar`]). Its days are narrower where there is less room.
    pub fn ui(mut self, ui: &mut Ui) -> CalendarOutput<(), DateRange> {
        self.options.fit(ui);
        self.show(ui, crate::plain::calendar)
    }

    /// Show it: `content` lays out its parts.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &mut CalendarParts<'_>) -> R) -> CalendarOutput<R, DateRange> {
        self.options.show(ui, Value::Range(self.value), content)
    }
}

impl Options<'_> {
    /// Days that fit in the room there is, but not too small to press.
    fn fit(&mut self, ui: &Ui) {
        let columns = if self.week_numbers { 8.0 } else { 7.0 };
        self.day.x = self.day.x.min((ui.available_width() / columns).floor().max(24.0));
    }

    fn new(label: String, today: Date) -> Self {
        Self {
            label,
            today,
            months: 1,
            page: None,
            min: None,
            max: None,
            unavailable: None,
            read_only: false,
            disabled: false,
            first_day: None,
            outside: None,
            week_numbers: false,
            start_at: None,
            day: Vec2::new(32.0, 28.0),
            heading: 24.0,
            can_end: None,
            across: false,
            give_up: false,
        }
    }
}

impl<'a, V> Calendar<'a, V> {
    /// Days that are no wider than there is room in `ui`, and no less than 24 points.
    pub fn fit(mut self, ui: &Ui) -> Self {
        self.options.fit(ui);
        self
    }

    /// How many months are shown (default 1, at most 12). Draw each with [`CalendarParts::month`].
    pub fn months(mut self, months: usize) -> Self {
        self.options.months = months.clamp(1, MAX_MONTHS);
        self
    }

    /// How many months the previous and next buttons go (default: as many as are shown).
    pub fn page(mut self, months: usize) -> Self {
        self.options.page = Some(months.clamp(1, MAX_MONTHS));
        self
    }

    /// The first day that isn't disabled.
    pub fn min(mut self, date: impl Into<Option<Date>>) -> Self {
        self.options.min = date.into();
        self
    }

    /// The last day that isn't disabled.
    pub fn max(mut self, date: impl Into<Option<Date>>) -> Self {
        self.options.max = date.into();
        self
    }

    /// Days that can't be chosen, such as those that are booked. It is asked for every day shown on
    /// every frame, and while a range is being chosen for all days since it began.
    pub fn unavailable(mut self, unavailable: impl Fn(Date) -> bool + 'a) -> Self {
        self.options.unavailable = Some(Box::new(unavailable));
        self
    }

    /// It can be looked through, but nothing can be chosen.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.options.read_only = read_only;
        self
    }

    /// Disable all of it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.options.disabled = disabled;
        self
    }

    /// The day weeks start with (default: that of the [`Locale`]'s tag).
    pub fn first_day(mut self, day: Weekday) -> Self {
        self.options.first_day = Some(day);
        self
    }

    /// Fill the first and the last week with the days of the months around (default: with one month
    /// only, as with several each of them would be there twice). They are for the pointer; keys and
    /// screen readers get to them in their own month.
    pub fn outside_days(mut self, show: bool) -> Self {
        self.options.outside = Some(show);
        self
    }

    /// A column with the number of each week, by ISO 8601: the week of its Thursday.
    pub fn week_numbers(mut self, show: bool) -> Self {
        self.options.week_numbers = show;
        self
    }

    /// Where it starts without a date (default: today).
    pub fn start_at(mut self, date: Date) -> Self {
        self.options.start_at = Some(date);
        self
    }

    /// How large each day is (default 32 by 28: a month needs 224 points, with week numbers 256). It is
    /// what you say wherever the calendar is: in a narrow place give less, but 24 at least, so that
    /// each day can be pressed (WCAG 2.5.8).
    pub fn day_size(mut self, size: Vec2) -> Self {
        self.options.day = size.max(Vec2::splat(1.0));
        self
    }

    /// How high the row of weekdays is (default 24).
    pub fn heading_height(mut self, points: f32) -> Self {
        self.options.heading = points.max(1.0);
        self
    }
}

impl Options<'_> {
    fn show<R>(self, ui: &mut Ui, mut value: Value<'_>, content: impl FnOnce(&mut Ui, &mut CalendarParts<'_>) -> R) -> CalendarOutput<R, DateRange> {
        let Options {
            label,
            today,
            months,
            page,
            min,
            max,
            unavailable,
            read_only,
            disabled,
            first_day,
            outside,
            week_numbers,
            start_at,
            day,
            heading,
            can_end,
            across,
            give_up,
        } = self;
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::calendar", &label));
        let mem_id = id.with("memory");
        // Always this one, wherever the current day is: egui would take the next arrow key for its
        // own if the focus went from one widget to another.
        let focus_id = month_id(id, 0);
        let disabled = disabled || !ui.is_enabled();
        let locale = crate::locale(&ctx);
        let props = Props {
            months,
            page: page.unwrap_or(months),
            first_day: first_day.unwrap_or_else(|| first_day_of_week(locale.tag())),
            min: min.unwrap_or(Date::MIN),
            max: max.unwrap_or(Date::MAX),
            unavailable: unavailable.as_deref(),
            read_only,
        };
        let props = RangeProps { calendar: props, can_end: can_end.as_deref().map(EndRule), across };
        // One that wasn't there last frame starts anew: a popup opens at the date.
        let known: Option<Mem> = ctx.data(|d| d.get_temp(mem_id)).filter(|_| crate::host::widget_exists(&ctx, focus_id));
        let mut mem = known.unwrap_or_else(|| {
            let machine = Machine::new(&props, &value, start_at.unwrap_or(today));
            Mem { machine, dragged: false, over: None, held: None, finger: false, escaped: false }
        });
        mem.machine.sync(&props, &value);
        if disabled {
            mem.machine.give_up();
        }

        // A pointer that goes down on a month focuses the days, and egui takes the focus away again on
        // the click, as what is under the pointer isn't what has it.
        let (down, up) = ctx.input(|i| (i.pointer.button_pressed(PointerButton::Primary), i.pointer.any_released()));
        // Asked first: reading the response of a widget already takes the focus from it.
        let had_focus = ctx.memory(|m| m.has_focus(focus_id));
        let over = !disabled && (down || up) && (0..months).any(|m| ctx.read_response(month_id(id, m)).is_some_and(|r| crate::press::is_over(&r)));
        let keep_focus = over && (down || had_focus);
        if keep_focus {
            ctx.memory_mut(|m| m.request_focus(focus_id));
        }
        if down {
            mem.dragged = false;
        }

        // Before anything is drawn: the title comes before the days.
        let before = value.get();
        let mut how = PointerType::Keyboard;
        let (mut chosen, mut given_up) = (None, false);
        if !disabled && ctx.memory(|m| m.has_focus(focus_id)) {
            (chosen, given_up) = keys(&ctx, &mut mem, &props, locale.is_rtl());
        } else if (mem.machine.began().is_some() || mem.escaped) && ctx.memory(|m| m.focused()).is_none_or(|f| is_inside(&ctx, f, id)) {
            // On a button of it, or on something there that lost it to this very Escape.
            given_up = escape(&ctx, &mut mem);
        }
        if let Some(range) = chosen {
            value.set(range);
        }

        let slot = crate::rove::begin_item(&ctx, disabled);
        crate::rove::suspend(&ctx);
        let env = Env {
            ctx: ctx.clone(),
            spacing: ui.spacing().item_spacing,
            id,
            focus_id,
            props: match &mem.machine {
                Machine::One(_) => props.calendar,
                Machine::Range(m) => m.limits(&props, 0),
            },
            machine: mem.machine.calendar(),
            range: match &mem.machine {
                Machine::Range(m) if m.began().is_some() => m.shown(),
                _ => value.get(),
            },
            ranges: matches!(mem.machine, Machine::Range(_)),
            began: mem.machine.began(),
            can_end: props.can_end,
            today,
            outside: outside.unwrap_or(months == 1),
            week_numbers,
            day,
            heading,
            disabled,
            focusable: slot.is_none_or(|s| s.stop),
            keep_focus,
        };
        let mut parts = CalendarParts { env, locale: &locale, pass: Pass::default() };
        let mut builder = UiBuilder::new().scope_id(id).layout(crate::column(&ctx));
        if disabled && ui.is_enabled() {
            builder = builder.disabled();
        }
        let shown = ui.scope_builder(builder, |ui| {
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::Group);
                n.set_label(label.as_str());
                if disabled {
                    n.set_disabled();
                }
            });
            content(ui, &mut parts)
        });
        crate::rove::resume(&ctx);
        if slot.is_some() {
            crate::rove::end_item(&ctx, crate::rove::Entry { focus: focus_id, ids: vec![focus_id], disabled });
        }
        let pass = parts.pass;
        let mut response = shown.response;
        let rect = response.rect;
        crate::a11y(&ctx, id, |n| n.set_bounds(crate::bounds(rect)));

        // Only a day in this frame's accessibility tree: AccessKit panics on a missing one.
        restore_focus(&ctx, focus_id, keep_focus);
        let focused = !disabled && ctx.memory(|m| m.has_focus(focus_id));
        if focused && pass.exposed && ui.is_visible() && !ui.is_sizing_pass() {
            let node = day_id(id, mem.machine.current()).accesskit_id();
            crate::a11y(&ctx, focus_id, |n| n.set_active_descendant(node));
        }

        // What was pressed shows on the next frame: the title is drawn already.
        note_drag(&ctx, &mut mem.dragged);
        let drawn = mem.machine.clone();
        let mut to_grid = pass.at_focus.is_some();
        if let Some(date) = pass.at_focus {
            mem.machine.go(&props, date);
        }
        let mut let_go = false;
        if !disabled && !read_only {
            let under = |pos| day_under(&ctx, &pass.places, pos, (props.calendar.first_day, usize::from(week_numbers), locale.is_rtl()), (day, heading));
            let done = pointer(&ctx, &mut mem, &props, focus_id, under);
            let_go = done.let_go;
            if done.chosen.is_some() {
                (chosen, how) = (done.chosen, done.by);
            }
        }
        // What the pointer did above is no click as well.
        let pressed = pass.pressed.filter(|p| !(let_go && p.1 != PointerType::Virtual));
        if let Some((date, by)) = pressed.filter(|p| !(p.1 == PointerType::Touch && mem.dragged)) {
            if let Some(range) = mem.machine.press(&props, date) {
                (chosen, how) = (Some(range), by);
            }
            to_grid |= by == PointerType::Virtual;
        }
        let first = mem.machine.month(0);
        if pass.turn != 0 {
            mem.machine.turn(&props, pass.turn);
        }
        if let Some(date) = pass.go {
            mem.machine.go(&props, date);
        }
        // Someone on the days hears the day they are on, which says its month.
        if mem.machine.month(0) != first && !to_grid && !focused {
            crate::announce(&ctx, title(&locale, mem.machine.calendar(), months), Politeness::Polite);
        }
        if to_grid {
            ctx.memory_mut(|m| m.request_focus(focus_id));
        }
        if let Machine::Range(m) = &mut mem.machine {
            if m.began().is_some() && !m.is_pressed() && !to_grid && has_left(&ctx, id, rect) {
                let range = if give_up { None } else { m.leave(&props) };
                given_up |= m.give_up();
                if range.is_some() {
                    let keys = crate::modality::focus_visible(&ctx);
                    (chosen, how) = (range, if keys { PointerType::Keyboard } else { PointerType::Mouse });
                }
            }
            let words = locale.text();
            let said = chosen.map(|range| words.selected_range(range)).or(given_up.then(|| words.range_canceled()));
            if let Some(said) = said {
                crate::announce(&ctx, said, Politeness::Polite);
            }
        }
        if let Some(range) = chosen {
            value.set(range);
        }
        if to_grid || mem.machine != drawn || (pass.exposed && pass.focused != focused) {
            ctx.request_repaint();
        }
        let changed = chosen.filter(|d| Some(*d) != before).map(|_| how);
        if changed.is_some() {
            response.mark_changed();
        }
        let (began, current) = (mem.machine.began(), mem.machine.current());
        ctx.data_mut(|d| d.insert_temp(mem_id, mem));
        CalendarOutput { response, changed, chosen, began, current, grid: focus_id, inner: shown.inner }
    }
}

/// The months or the years to go to, for a component that chooses one of a list: see [`CalendarParts::month_picker`].
pub struct CalendarPicker {
    /// What it is called: "month", in the user's language.
    pub label: String,
    /// The months (1 to 12) or the years. A month without a day to choose is disabled.
    pub items: Collection<i32>,
    /// The one of the current day. Set it to go to another.
    pub value: Option<i32>,
    /// The calendar is disabled.
    pub disabled: bool,
}

impl CalendarParts<'_> {
    /// The months of the year, to go to one of them: `show` is a [`Select`](crate::Select), or whatever chooses one of
    /// a list. No day is chosen by it.
    ///
    /// ```no_run
    /// # fn show(ui: &mut egui::Ui, cal: &mut bisque_ui::CalendarParts<'_>) {
    /// use bisque_ui::Select;
    /// cal.month_picker(|p| Select::single(&p.label, &p.items, &mut p.value).disabled(p.disabled).ui(ui));
    /// cal.year_picker(20, |p| Select::single(&p.label, &p.items, &mut p.value).disabled(p.disabled).ui(ui));
    /// # }
    /// ```
    pub fn month_picker<R>(&mut self, show: impl FnOnce(&mut CalendarPicker) -> R) -> R {
        let (machine, words) = (self.env.machine, self.locale.text());
        let item = |m: u8| Item::new(i32::from(m), words.month_name(m)).disabled(!machine.has_month(&self.env.props, m));
        let year = machine.current().year();
        self.pick(DatePart::Month, (1..=12).map(item).collect(), i32::from(machine.current().month()), show, |month| (year, month))
    }

    /// The years around the current one, `count` of them (React Aria has 20), as far as the limits of the calendar
    /// allow. See [`CalendarParts::month_picker`].
    pub fn year_picker<R>(&mut self, count: usize, show: impl FnOnce(&mut CalendarPicker) -> R) -> R {
        let (years, at) = (self.env.machine.years(&self.env.props, count), self.env.machine.current());
        self.pick(DatePart::Year, years.map(|y| Item::new(y, y.to_string())).collect(), at.year(), show, |year| (year, i32::from(at.month())))
    }

    fn pick<R>(
        &mut self,
        part: DatePart,
        items: Vec<Item<i32>>,
        at: i32,
        show: impl FnOnce(&mut CalendarPicker) -> R,
        to: impl FnOnce(i32) -> (i32, i32),
    ) -> R {
        let label = self.locale.text().date_part(part).into_owned();
        let mut picker = CalendarPicker { label, items: Collection::new(items), value: Some(at), disabled: self.env.disabled };
        let out = show(&mut picker);
        if let Some(value) = picker.value.filter(|v| *v != at) {
            let (year, month) = to(value);
            if let Some(date) = u8::try_from(month).ok().and_then(|month| self.env.machine.day_in(year, month)) {
                self.go_to(date);
            }
        }
        out
    }

    /// How many months are shown.
    pub fn months(&self) -> usize {
        self.env.props.months
    }

    /// How wide the days of a month are together, with the numbers of the weeks.
    pub fn month_width(&self) -> f32 {
        self.env.day.x * if self.env.week_numbers { 8.0 } else { 7.0 }
    }

    /// The title of what is shown: "December 2026", or "December 2026 to January 2027".
    pub fn title(&self) -> String {
        title(self.locale, self.env.machine, self.env.props.months)
    }

    /// The title of one of the months shown, counted from 0.
    pub fn month_title(&self, index: usize) -> String {
        let month = self.month_shown(index);
        self.locale.text().month_and_year(month.year(), month.month()).into_owned()
    }

    /// The first day of one of the months shown, counted from 0.
    pub fn month_shown(&self, index: usize) -> Date {
        self.env.machine.month(index)
    }

    /// The day the keys act on. It is always in a month that is shown.
    pub fn current(&self) -> Date {
        self.env.machine.current()
    }

    /// The day that a range began with which is being chosen: for a hint to choose the other end.
    pub fn began(&self) -> Option<Date> {
        self.env.began
    }

    /// The range that is shown: the one being chosen, else the value.
    pub fn shown_range(&self) -> Option<DateRange> {
        self.env.range
    }

    /// Go to this day, or the nearest one that isn't disabled, without choosing it: for a list of
    /// months or years, or a button for today. The months it shows are said.
    pub fn go_to(&mut self, date: Date) {
        if !self.env.disabled {
            self.pass.go = Some(date);
        }
    }

    /// The button to the months before. Where there are none, it can't be pressed but keeps the
    /// focus.
    pub fn previous<R>(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ButtonState) -> R) -> ButtonOutput<R> {
        let name = self.locale.text().previous_months(self.env.props.page).into_owned();
        let out = Button::new(name).unavailable(!self.env.machine.can_go_back(&self.env.props)).show(ui, content);
        self.pass.turn -= out.presses as i32;
        out
    }

    /// The button to the months after. See [`CalendarParts::previous`].
    pub fn next<R>(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ButtonState) -> R) -> ButtonOutput<R> {
        let name = self.locale.text().next_months(self.env.props.page).into_owned();
        let out = Button::new(name).unavailable(!self.env.machine.can_go_on(&self.env.props)).show(ui, content);
        self.pass.turn += out.presses as i32;
        out
    }

    /// The days of a month, counted from 0, with their headings. Lay out each month exactly once.
    pub fn month(
        &mut self,
        ui: &mut Ui,
        index: usize,
        mut heading: impl FnMut(&mut Ui, &CalendarHeading<'_>),
        mut day: impl FnMut(&mut Ui, &CalendarDay),
    ) -> Response {
        let (env, locale, pass) = (&self.env, self.locale, &mut self.pass);
        let words = locale.text();
        let ctx = &env.ctx;
        let index = index.min(env.props.months - 1);
        let grid = month_id(env.id, index);
        let month = env.machine.month(index);
        let weeks = weeks_in_month(month, env.props.first_day);
        let before = usize::from(env.week_numbers);
        let columns = before + 7;
        // Words are made only if someone listens, and outside of egui's lock. (Not asked of the grid: before its
        // `Ui` is there egui would put its node into the window, out of the dialog it is in.)
        let told = ctx.accesskit_node_builder(env.id, |_| ()).is_some();
        let name = if told { words.month_and_year(month.year(), month.month()) } else { Cow::Borrowed("") };
        let sense = if grid == env.focus_id && env.focusable { Sense::focusable_noninteractive() } else { Sense::hover() };
        let size = Vec2::new(columns as f32 * env.day.x, env.heading + MAX_WEEKS as f32 * env.day.y);
        // A row that wraps goes on in the next line only for what is allocated in one piece.
        if ui.layout().is_horizontal() && ui.layout().main_wrap() && ui.available_size_before_wrap().x < size.x && !at_start(ui) {
            ui.end_row();
        }
        let builder = UiBuilder::new().scope_id(grid).sense(sense).layout(crate::column(ctx));
        let out = ui.scope_builder(builder, |ui| {
            if grid == env.focus_id {
                let response = ui.response();
                crate::press::hold_focus(&response);
                if !env.disabled && crate::AtActions::read(ctx, grid).focus {
                    response.request_focus();
                }
            }
            restore_focus(ctx, env.focus_id, env.keep_focus);
            // Not before: Tab gives the focus to a widget when it is made.
            let focused = !env.disabled && ctx.memory(|m| m.has_focus(env.focus_id));
            pass.focused = focused;
            let (all, _) = ui.allocate_exact_size(size, Sense::hover());
            crate::a11y(ctx, grid, |n| {
                n.set_role(accesskit::Role::Grid);
                n.set_label(&*name);
                // The headings are a row and a column too.
                n.set_row_count(weeks + 1);
                n.set_column_count(columns);
                n.set_bounds(crate::bounds(all));
                if env.props.read_only {
                    n.set_read_only();
                }
                if env.ranges {
                    n.set_multiselectable();
                }
                if env.disabled {
                    n.set_disabled();
                }
            });
            if env.ranges {
                pass.places.push(Place { month, layer: ui.layer_id(), all, seen: ui.clip_rect().intersect(all) });
            }
            let rtl = locale.is_rtl();
            let place = |row: usize, column: usize| {
                let column = (if rtl { columns - 1 - column } else { column }) as f32;
                let (y, height) = if row == 0 { (0.0, env.heading) } else { (env.heading + (row - 1) as f32 * env.day.y, env.day.y) };
                Rect::from_min_size(all.min + Vec2::new(column * env.day.x, y), Vec2::new(env.day.x, height))
            };
            // In a `Ui` of their own: where the parts are doesn't concern what comes after.
            let mut ui = ui.new_child(UiBuilder::new().max_rect(all));
            for row in 0..=MAX_WEEKS {
                // Without a day of this month a week is only drawn.
                let hidden = row > weeks;
                let days: [Option<Date>; 7] = std::array::from_fn(|c| {
                    let date = (row > 0).then(|| day_at(month, env.props.first_day, (row - 1) * 7 + c)).flatten();
                    date.filter(|d| env.outside || d.month() == month.month())
                });
                if row > 0 && days == [None; 7] {
                    continue;
                }
                let line = place(row, 0).union(place(row, columns - 1));
                let row_id = grid.with(("bisque::week", row));
                part(&mut ui, row_id, grid, line, Sense::hover(), false, |ui| {
                    crate::a11y(ctx, row_id, |n| {
                        if hidden {
                            n.set_hidden();
                            return;
                        }
                        n.set_role(accesskit::Role::Row);
                        n.set_row_index(row);
                        n.set_bounds(crate::bounds(line));
                    });
                    if env.week_numbers {
                        // By ISO 8601 the week that its Thursday is in, whatever day it starts with.
                        let thursday = (row > 0).then(|| (row - 1) * 7 + Weekday::Thursday.days_after(env.props.first_day));
                        let week = thursday.and_then(|t| day_at(month, env.props.first_day, t)).map(|d| d.iso_week().1);
                        let role = if row == 0 { accesskit::Role::ColumnHeader } else { accesskit::Role::RowHeader };
                        let name = match week {
                            Some(week) if told => words.week_number(week),
                            None if told && row == 0 => words.week(),
                            _ => Cow::Borrowed(""),
                        };
                        let text = week.map_or(Cow::Borrowed(""), |w| Cow::Owned(w.to_string()));
                        let look = CalendarHeading { text, weekday: None, week };
                        head(ui, env, (row_id, row, 0), place(row, 0), role, &name, |ui| heading(ui, &look));
                    }
                    for (c, date) in days.into_iter().enumerate() {
                        let (column, rect) = (before + c, place(row, before + c));
                        if row == 0 {
                            let weekday = env.props.first_day.plus(c as i32);
                            let name = if told { words.weekday_name(weekday) } else { Cow::Borrowed("") };
                            let look = CalendarHeading { text: words.weekday_short(weekday), weekday: Some(weekday), week: None };
                            head(ui, env, (row_id, 0, column), rect, accesskit::Role::ColumnHeader, &name, |ui| heading(ui, &look));
                        } else if let Some(date) = date {
                            let own = date.month() == month.month();
                            let id = if own { day_id(env.id, date) } else { row_id.with(("bisque::outside", date)) };
                            let name = if told && own { day_name(locale, env, date, focused) } else { (String::new(), String::new()) };
                            one_day(ui, env, pass, (id, row_id), (row, column), rect, date, own, name, &mut day);
                        }
                    }
                });
            }
        });
        restore_focus(ctx, env.focus_id, env.keep_focus);
        out.response
    }
}

fn month_id(calendar: Id, index: usize) -> Id {
    calendar.with(("bisque::month", index))
}

/// By its date: a screen reader is on another node when the current day is another one.
fn day_id(calendar: Id, date: Date) -> Id {
    calendar.with(("bisque::day", date))
}

/// egui dropped the focus for the click that gave it.
fn restore_focus(ctx: &Context, id: Id, keep: bool) {
    if keep && ctx.memory(|m| m.focused().is_none()) {
        ctx.memory_mut(|m| m.request_focus(id));
    }
}

fn title(locale: &Locale, machine: &machine::Calendar, months: usize) -> String {
    let (first, last) = (machine.month(0), machine.month(months - 1));
    let words = locale.text();
    let title = if months == 1 { words.month_and_year(first.year(), first.month()) } else { words.months_shown(first, last) };
    title.into_owned()
}

/// What a day is called, and what else there is to say about it.
fn day_name(locale: &Locale, env: &Env<'_>, date: Date, focused: bool) -> (String, String) {
    let words = locale.text();
    let mut name = words.full_date(date).into_owned();
    if date == env.today {
        name = words.today(&name).into_owned();
    }
    let mut more = Vec::new();
    let unavailable = env.props.in_range(date) && env.is_unavailable(date);
    if unavailable {
        more.push(words.unavailable());
    }
    if date == env.props.min && date != Date::MIN {
        more.push(words.first_available());
    }
    if date == env.props.max && date != Date::MAX {
        more.push(words.last_available());
    }
    if env.ranges {
        // The ends say the whole range, and the day with the focus what a press does (React Aria).
        if let Some(range) = env.range.filter(|r| env.began.is_none() && (date == r.start() || date == r.end())) {
            more.push(words.selected_range(range));
        }
        if focused && date == env.machine.current() && !unavailable && !env.props.read_only {
            more.push(if env.began.is_some() { words.finish_range() } else { words.begin_range() });
        }
    }
    (name, more.join(", "))
}

/// Is this widget one of the calendar's, or drawn by the app among them? What has opened over it is not.
fn is_inside(ctx: &Context, widget: Id, calendar: Id) -> bool {
    let of = |id| ctx.viewport(|v| v.this_pass.widgets.get(id).or_else(|| v.prev_pass.widgets.get(id)).map(|w| (w.layer_id, w.rect)));
    of(widget).zip(of(calendar)).is_some_and(|((layer, w), (own, c))| layer == own && c.contains(w.center()))
}

/// The focus went from the calendar to something else on the page, or a click beside it took it. From a
/// popup over it, such as a list of months, it comes back.
fn has_left(ctx: &Context, calendar: Id, rect: Rect) -> bool {
    match ctx.memory(|m| m.focused()) {
        Some(focus) => {
            let layer = |id| ctx.viewport(|v| v.this_pass.widgets.get(id).or_else(|| v.prev_pass.widgets.get(id)).map(|w| w.layer_id));
            layer(focus).is_some_and(|l| l.order <= Order::Middle || Some(l) == layer(calendar)) && !is_inside(ctx, focus, calendar)
        }
        None => ctx.input(|i| i.pointer.any_click() && i.pointer.interact_pos().is_some_and(|p| !rect.contains(p))),
    }
}

/// The day at a position on the screen, if it is one of the month it stands in.
fn day_under(ctx: &Context, places: &[Place], pos: Pos2, order: (Weekday, usize, bool), size: (Vec2, f32)) -> Option<Date> {
    let ((first_day, before, rtl), (day, heading)) = (order, size);
    let layer = ctx.layer_id_at(pos)?;
    let pos = ctx.layer_transform_from_global(layer).map_or(pos, |t| t * pos);
    let place = places.iter().find(|p| p.layer == layer && p.seen.contains(pos))?;
    let (x, y) = (pos.x - place.all.left(), pos.y - place.all.top() - heading);
    if y < 0.0 {
        return None;
    }
    let (column, row) = (((x / day.x) as usize).min(before + 6), ((y / day.y) as usize).min(MAX_WEEKS - 1));
    let column = if rtl { before + 6 - column } else { column }.checked_sub(before)?;
    day_at(place.month, first_day, row * 7 + column).filter(|d| (d.year(), d.month()) == (place.month.year(), place.month.month()))
}

/// How long a finger is held on a day before it chooses a range instead of scrolling (React Aria).
const HOLD: f64 = 0.2;

/// What the pointer did on the days.
struct Pointed {
    chosen: Option<DateRange>,
    by: PointerType,
    /// A press that did something here was let go.
    let_go: bool,
}

/// The mouse, and a finger that is held, for a range: event by event, as a slow frame can hold a whole
/// drag.
fn pointer(ctx: &Context, mem: &mut Mem, props: &RangeProps<'_>, grid: Id, under: impl Fn(Pos2) -> Option<Date>) -> Pointed {
    let mut out = Pointed { chosen: None, by: PointerType::Mouse, let_go: false };
    let Machine::Range(range) = &mut mem.machine else { return out };
    let is_pointer = |e: &&Event| {
        matches!(
            e,
            Event::PointerMoved(_)
                | Event::PointerButton { button: PointerButton::Primary, .. }
                | Event::PointerGone
                | Event::Touch { phase: TouchPhase::Start, .. }
                | Event::WindowFocused(false)
        )
    };
    let (events, now) = ctx.input(|i| (i.events.iter().filter(is_pointer).cloned().collect::<Vec<_>>(), i.time));
    // What is around the calendar, a window or a scroll area, doesn't move along.
    let claim = || ctx.set_dragged_id(grid);
    for event in events {
        match event {
            Event::Touch { .. } => mem.finger = true,
            Event::PointerButton { pos, pressed: true, .. } => {
                mem.over = under(pos);
                if mem.finger {
                    mem.held = mem.over.map(|date| (date, now));
                } else if mem.over.is_some_and(|date| range.down(props, date)) {
                    claim();
                }
            }
            Event::PointerMoved(pos) => {
                let over = under(pos);
                if over != mem.over && (!mem.finger || range.is_pressed()) {
                    if let Some(date) = over {
                        range.over(props, date);
                    }
                }
                mem.over = over;
            }
            Event::PointerButton { .. } => {
                let by = if std::mem::take(&mut mem.finger) { PointerType::Touch } else { PointerType::Mouse };
                mem.held = None;
                if range.is_pressed() {
                    out = Pointed { chosen: range.up(props).or(out.chosen), by, let_go: true };
                }
            }
            // The mouse can leave the window with its button down, and come back.
            Event::PointerGone if !mem.finger => mem.over = None,
            _ => {
                (mem.over, mem.held, mem.finger) = (None, None, false);
                range.lost();
            }
        }
    }
    if let Some((date, since)) = mem.held.filter(|h| !mem.dragged && mem.over == Some(h.0)) {
        if now - since < HOLD {
            ctx.request_repaint_after_secs((HOLD - (now - since)) as f32);
        } else {
            mem.held = None;
            if range.down(props, date) {
                claim();
            }
        }
    }
    out
}

/// Escape: without a range to give up it is left for what is around the calendar. Returns whether this
/// event is used up, and notes whether a range was given up.
fn give_up(mem: &mut Mem, repeat: bool, given_up: &mut bool) -> bool {
    if !repeat {
        mem.escaped = mem.machine.give_up();
        *given_up |= mem.escaped;
    }
    mem.escaped
}

/// Only this frame's Escape, for when the focus is on something else in the calendar.
fn escape(ctx: &Context, mem: &mut Mem) -> bool {
    let mut given_up = false;
    ctx.input_mut(|i| {
        i.events.retain(|event| match event {
            Event::Key { key: Key::Escape, pressed: true, repeat, modifiers, .. } if modifiers.is_none() => !give_up(mem, *repeat, &mut given_up),
            _ => true,
        });
    });
    given_up
}

/// This frame's keys, in the order they came; what the calendar uses is taken out of the input.
/// Returns what was chosen last, and whether a range was given up.
fn keys(ctx: &Context, mem: &mut Mem, props: &RangeProps<'_>, rtl: bool) -> (Option<DateRange>, bool) {
    let mut events = ctx.input(|i| i.events.clone());
    let before = events.len();
    let (mut chosen, mut given_up) = (None, false);
    events.retain(|event| {
        let Event::Key { key, pressed: true, repeat, modifiers: m, .. } = event else { return true };
        if *key == Key::Escape && m.is_none() {
            return !give_up(mem, *repeat, &mut given_up);
        }
        let ctrl = m.ctrl || m.command || m.mac_cmd;
        // Alt belongs to the window and the app, and Ctrl with anything but Home and End.
        if m.alt || (ctrl && !matches!(key, Key::Home | Key::End)) {
            return true;
        }
        let k = match key {
            Key::ArrowRight => [CKey::NextDay, CKey::PrevDay][usize::from(rtl)],
            Key::ArrowLeft => [CKey::PrevDay, CKey::NextDay][usize::from(rtl)],
            Key::ArrowDown => CKey::NextWeek,
            Key::ArrowUp => CKey::PrevWeek,
            Key::Home if ctrl => CKey::MonthStart,
            Key::End if ctrl => CKey::MonthEnd,
            Key::Home => CKey::WeekStart,
            Key::End => CKey::WeekEnd,
            Key::PageDown => [CKey::NextMonth, CKey::NextYear][usize::from(m.shift)],
            Key::PageUp => [CKey::PrevMonth, CKey::PrevYear][usize::from(m.shift)],
            // Holding it acts once; the repeats go nowhere else either.
            Key::Enter | Key::Space if *repeat => return false,
            Key::Enter | Key::Space => CKey::Choose,
            _ => return true,
        };
        chosen = mem.machine.key(props, k).or(chosen);
        false
    });
    if events.len() != before {
        ctx.input_mut(|i| i.events = events);
    }
    (chosen, given_up)
}

/// Nothing is in this line yet.
fn at_start(ui: &Ui) -> bool {
    let (cursor, line) = (ui.cursor(), ui.max_rect());
    if ui.layout().prefer_right_to_left() {
        cursor.max.x > line.max.x - 1.0
    } else {
        cursor.min.x < line.min.x + 1.0
    }
}

/// Something at `rect` with a node of its own under `parent`.
fn part(ui: &mut Ui, id: Id, parent: Id, rect: Rect, sense: Sense, disabled: bool, add: impl FnOnce(&mut Ui)) {
    let mut builder = UiBuilder::new().scope_id(id).sense(sense).accessibility_parent(parent).max_rect(rect);
    if disabled && ui.is_enabled() {
        builder = builder.disabled();
    }
    ui.scope_builder(builder, |ui| {
        ui.set_min_size(rect.size());
        add(ui);
    });
}

/// What the app draws in a cell, in its middle, for the eye only: the cell's name says it in full.
fn face(ui: &mut Ui, env: &Env<'_>, id: Id, rect: Rect, add: impl FnOnce(&mut Ui)) {
    let id = id.with("bisque::face");
    let layout = egui::Layout::centered_and_justified(egui::Direction::TopDown);
    let mut ui = ui.new_child(UiBuilder::new().scope_id(id).max_rect(rect).layout(layout));
    crate::a11y(&env.ctx, id, |n| n.set_hidden());
    ui.set_clip_rect(ui.clip_rect().intersect(rect));
    ui.spacing_mut().item_spacing = env.spacing;
    ui.style_mut().interaction.selectable_labels = false;
    add(&mut ui);
}

/// A weekday above its column, or the number of a week before its row.
fn head(ui: &mut Ui, env: &Env<'_>, at: (Id, usize, usize), rect: Rect, role: accesskit::Role, name: &str, add: impl FnOnce(&mut Ui)) {
    let (parent, row, column) = at;
    let id = parent.with(("bisque::head", column));
    part(ui, id, parent, rect, Sense::hover(), env.disabled, |ui| {
        crate::a11y(&env.ctx, id, |n| {
            n.set_role(role);
            n.set_label(name);
            n.set_row_index(row);
            n.set_column_index(column);
            n.set_bounds(crate::bounds(rect));
            if env.disabled {
                n.set_disabled();
            }
        });
        face(ui, env, id, rect, add);
    });
}

#[allow(clippy::too_many_arguments)]
fn one_day(
    ui: &mut Ui,
    env: &Env<'_>,
    pass: &mut Pass,
    (id, parent): (Id, Id),
    (row, column): (usize, usize),
    rect: Rect,
    date: Date,
    own: bool,
    (name, more): (String, String),
    draw: &mut impl FnMut(&mut Ui, &CalendarDay),
) {
    let ctx = &env.ctx;
    let disabled = env.disabled || !env.props.in_range(date);
    let unavailable = env.is_unavailable(date);
    let can_choose = !disabled && !unavailable && !env.props.read_only;
    let current = own && date == env.machine.current();
    let in_range = env.range.is_some_and(|r| r.contains(date));
    let selected = in_range && (!env.ranges || (env.props.in_range(date) && !unavailable));
    let sense = if can_choose { Sense::CLICK } else { Sense::hover() };
    part(ui, id, parent, rect, sense, disabled, |ui| {
        let response = ui.response();
        let press = crate::press::drive(&response, PressConfig::BUTTON.disabled(disabled));
        if let Some(how) = press.activated {
            pass.pressed = Some((date, how));
        }
        if own && !disabled && crate::AtActions::read(ctx, id).focus {
            pass.at_focus = Some(date);
        }
        crate::a11y(ctx, id, |n| {
            if !own {
                n.set_hidden();
                return;
            }
            n.set_role(accesskit::Role::GridCell);
            n.set_label(name);
            if !more.is_empty() {
                n.set_description(more);
            }
            n.set_row_index(row);
            n.set_column_index(column);
            n.set_bounds(crate::bounds(rect));
            n.set_selected(selected);
            if date == env.today {
                n.set_aria_current(accesskit::AriaCurrent::Date);
            }
            if disabled {
                n.set_disabled();
            } else {
                n.add_action(accesskit::Action::Focus);
            }
            if can_choose {
                n.add_action(accesskit::Action::Click);
            }
        });
        let look = CalendarDay {
            date,
            outside: !own,
            today: date == env.today,
            selected,
            in_range,
            range_start: env.range.is_some_and(|r| r.start() == date),
            range_end: env.range.is_some_and(|r| r.end() == date),
            preview: in_range && env.began.is_some(),
            unavailable,
            disabled,
            active: current && pass.focused,
            focus_visible: current && pass.focused && crate::modality::focus_visible(ctx),
            hovered: !disabled && !unavailable && crate::press::is_over(&response),
            pressed: press.is_pressed && can_choose,
        };
        face(ui, env, id, rect, |ui| draw(ui, &look));
        if current {
            pass.exposed = true;
            crate::reveal_item(ui, env.focus_id, id, rect);
        }
    });
}
