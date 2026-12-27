//! The calendar machine: which months are shown, which day the keys act on, and which one is
//! chosen (APG date picker dialog and date grid; React Aria `useCalendarState`).
//!
//! - **One current day**, whatever the number of months. It is always between the minimum and the
//!   maximum, and always in a month that is shown.
//! - **Days that can't be chosen** are of two kinds. Those outside the minimum and maximum are
//!   disabled: nothing goes there. Unavailable ones (booked, a holiday) can be gone to, so that
//!   nobody has to wonder where they went, but not chosen.
//! - **The day of the month is remembered** while moving by months and years, as in the APG's example:
//!   from January 31 to February 28 and on to March 31.
//! - It keeps no value. Choosing reports a date. For a range of dates see [`RangeCalendar`].

use std::ops::RangeInclusive;

use crate::date::{Date, Weekday};

mod range;
pub use range::{EndRule, RangeCalendar, RangeProps};

/// Rows of days in a month at most.
pub const MAX_WEEKS: usize = 6;

/// The most months shown at once.
pub const MAX_MONTHS: usize = 12;

/// What the app says about the calendar this frame.
#[derive(Clone, Copy)]
pub struct Props<'a> {
    /// How many months are shown side by side (1 to [`MAX_MONTHS`]).
    pub months: usize,
    /// How many months the previous and next buttons go.
    pub page: usize,
    /// The day weeks start with.
    pub first_day: Weekday,
    /// The first day that can be chosen ([`Date::MIN`]: no limit).
    pub min: Date,
    /// The last one. Before `min` it counts as `min`.
    pub max: Date,
    /// Days that can be gone to but not chosen.
    pub unavailable: Option<&'a dyn Fn(Date) -> bool>,
    /// Nothing can be chosen.
    pub read_only: bool,
}

impl Default for Props<'_> {
    fn default() -> Self {
        Self { months: 1, page: 1, first_day: Weekday::Monday, min: Date::MIN, max: Date::MAX, unavailable: None, read_only: false }
    }
}

impl std::fmt::Debug for Props<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { months, page, first_day, min, max, unavailable, read_only } = self;
        let some = unavailable.is_some();
        write!(f, "Props {{ {months} months, by {page}, from {first_day:?}, {min} to {max}, unavailable: {some}, read_only: {read_only} }}")
    }
}

impl Props<'_> {
    /// Is this day between the minimum and the maximum?
    pub fn in_range(&self, date: Date) -> bool {
        self.clamp(date) == date
    }

    /// Can this day be chosen?
    pub fn can_choose(&self, date: Date) -> bool {
        !self.read_only && self.in_range(date) && !self.unavailable.is_some_and(|f| f(date))
    }

    /// The nearest day that isn't disabled.
    fn clamp(&self, date: Date) -> Date {
        date.min(self.max).max(self.min)
    }

    /// The months after the first one.
    fn more(&self) -> i32 {
        self.months.clamp(1, MAX_MONTHS) as i32 - 1
    }
}

/// What a key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// The arrow toward the end of the line.
    NextDay,
    /// The arrow toward its start.
    PrevDay,
    /// Down.
    NextWeek,
    /// Up.
    PrevWeek,
    /// Home: the first day of the week.
    WeekStart,
    /// End: the last day of the week.
    WeekEnd,
    /// Ctrl+Home: the first day of the month.
    MonthStart,
    /// Ctrl+End: the last day of the month.
    MonthEnd,
    /// Page Down.
    NextMonth,
    /// Page Up.
    PrevMonth,
    /// Shift+Page Down.
    NextYear,
    /// Shift+Page Up.
    PrevYear,
    /// Enter and Space.
    Choose,
}

/// What is shown and where the keys are.
#[derive(Clone, Debug, PartialEq)]
pub struct Calendar {
    /// The first month shown, as [`Date::month_index`].
    first: i32,
    current: Date,
    /// The day of the month to go back to where months are long enough.
    day: u8,
    /// The app's value when it was last seen.
    value: Option<Date>,
    /// What was chosen since: the app's value is this next, unless it doesn't take it.
    chosen: Option<Date>,
}

impl Calendar {
    /// Shown for the first time: at `value`, else at `start`. Of several months that one is in the
    /// middle, or before it (React Aria).
    pub fn new(props: &Props<'_>, value: Option<Date>, start: Date) -> Self {
        let current = props.clamp(value.unwrap_or(start));
        let mut new = Self { first: current.month_index() - props.more() / 2, current, day: current.day(), value, chosen: None };
        new.keep_in_range(props);
        new
    }

    /// Call every frame, before anything else. A value that the app changed is gone to.
    pub fn sync(&mut self, props: &Props<'_>, value: Option<Date>) {
        let new = value.filter(|_| value != self.value && value != self.chosen);
        (self.value, self.chosen) = (value, None);
        match new {
            Some(date) => self.go(props, date),
            None => self.stay(props),
        }
    }

    /// Where it is, unless the limits are others now.
    fn stay(&mut self, props: &Props<'_>) {
        if props.in_range(self.current) {
            self.show_current(props);
        } else {
            self.go(props, self.current);
        }
    }

    /// The day the keys act on.
    pub fn current(&self) -> Date {
        self.current
    }

    /// The first day of a month that is shown, counted from 0.
    pub fn month(&self, index: usize) -> Date {
        month_at(self.first + index.min(MAX_MONTHS) as i32)
    }

    /// Make `date` the current day, or the nearest one that isn't disabled, and show its month.
    pub fn go(&mut self, props: &Props<'_>, date: Date) {
        self.current = props.clamp(date);
        self.day = self.current.day();
        self.show_current(props);
    }

    /// The years to choose from: `count` of them with the current one about in the middle, as far as the limits allow
    /// (React Aria).
    pub fn years(&self, props: &Props<'_>, count: usize) -> RangeInclusive<i32> {
        let (min, max) = (props.min.year(), props.max.max(props.min).year());
        let more = i32::try_from(count.max(1)).unwrap_or(i32::MAX).min(Date::MAX.year()) - 1;
        let last = (self.current.year() + more / 2).min(max);
        let first = (last - more).max(min);
        first..=(first + more).min(max)
    }

    /// Is any day of this month of the current year between the limits?
    pub fn has_month(&self, props: &Props<'_>, month: u8) -> bool {
        Date::new(self.current.year(), month, 1).is_some_and(|d| d.last_of_month() >= props.min && d <= props.max.max(props.min))
    }

    /// The current day in this year and month, or the last day of that month.
    pub fn day_in(&self, year: i32, month: u8) -> Option<Date> {
        Date::new(year, month, 1).map(|d| Date::in_month(d.month_index() as u32, self.current.day()))
    }

    /// A key. Returns the date if it chose one.
    pub fn key(&mut self, props: &Props<'_>, key: Key) -> Option<Date> {
        let at = self.current;
        let to = match key {
            Key::NextDay => at.plus_days(1),
            Key::PrevDay => at.plus_days(-1),
            Key::NextWeek => at.plus_days(7),
            Key::PrevWeek => at.plus_days(-7),
            Key::WeekStart => at.first_of_week(props.first_day),
            Key::WeekEnd => at.last_of_week(props.first_day),
            Key::MonthStart => at.first_of_month(),
            Key::MonthEnd => at.last_of_month(),
            Key::NextMonth => return self.key_by_months(props, 1),
            Key::PrevMonth => return self.key_by_months(props, -1),
            Key::NextYear => return self.key_by_months(props, 12),
            Key::PrevYear => return self.key_by_months(props, -12),
            Key::Choose => return self.press(props, at),
        };
        self.go(props, to);
        None
    }

    /// A day was pressed: it is the current one, and chosen if it can be. A disabled one does nothing.
    pub fn press(&mut self, props: &Props<'_>, date: Date) -> Option<Date> {
        if !props.in_range(date) {
            return None;
        }
        self.go(props, date);
        if !props.can_choose(date) {
            return None;
        }
        self.chosen = Some(date);
        self.chosen
    }

    /// The previous or next button, this many times. The current day goes along. Returns whether
    /// other months are shown now.
    pub fn turn(&mut self, props: &Props<'_>, times: i32) -> bool {
        let was = self.first;
        let months = times.saturating_mul(props.page.clamp(1, MAX_MONTHS) as i32);
        self.first = self.first.saturating_add(months);
        self.keep_in_range(props);
        if self.first != was {
            self.move_months(props, months);
        }
        self.first != was
    }

    /// Is there anything to choose before the months shown?
    pub fn can_go_back(&self, props: &Props<'_>) -> bool {
        month_at(self.first) > props.min
    }

    /// Is there anything after them?
    pub fn can_go_on(&self, props: &Props<'_>) -> bool {
        month_at(self.first + props.more()).last_of_month() < props.max
    }

    fn key_by_months(&mut self, props: &Props<'_>, months: i32) -> Option<Date> {
        self.move_months(props, months);
        self.show_current(props);
        None
    }

    fn move_months(&mut self, props: &Props<'_>, months: i32) {
        let index = self.current.month_index().saturating_add(months);
        self.current = props.clamp(u32::try_from(index).map_or(Date::MIN, |i| Date::in_month(i, self.day)));
    }

    /// The current day's month at the end when it is before those shown, at the start when after
    /// (React Aria).
    fn show_current(&mut self, props: &Props<'_>) {
        let at = self.current.month_index();
        if at < self.first {
            self.first = at - props.more();
        } else if at > self.first + props.more() {
            self.first = at;
        }
        self.keep_in_range(props);
    }

    /// No months in which everything is disabled, unless there are fewer than are shown.
    fn keep_in_range(&mut self, props: &Props<'_>) {
        let (min, max) = (props.min.month_index(), props.max.max(props.min).month_index());
        let last = Date::MAX.month_index() - props.more();
        self.first = self.first.min(max - props.more()).max(min).min(last);
    }
}

fn month_at(index: i32) -> Date {
    Date::in_month(index.max(0) as u32, 1)
}

/// The day at `place` in the rows of a month, from 0; the first and last rows also hold days of the
/// months around it. `month` is any day of the month. `None` before year 1 and after 9999.
pub fn day_at(month: Date, first_day: Weekday, place: usize) -> Option<Date> {
    let first = month.first_of_month();
    Date::from_number(first.number() - first.weekday().days_after(first_day) as i32 + i32::try_from(place).ok()?)
}

/// How many weeks have days of this month: 4 to [`MAX_WEEKS`].
pub fn weeks_in_month(month: Date, first_day: Weekday) -> usize {
    (month.first_of_month().weekday().days_after(first_day) + usize::from(month.days_in_month())).div_ceil(7)
}

#[cfg(test)]
mod tests;
