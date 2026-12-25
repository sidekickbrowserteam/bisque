//! A range of dates, chosen with a [`Calendar`] (React Aria `useRangeCalendarState`).
//!
//! - **It begins with one day and is finished with another**, before or after it. In between the range
//!   goes to the current day, wherever the keys or the pointer take it, and the app's value stays.
//! - **Nothing booked in it.** As long as a range is being chosen, days that can only be reached across
//!   an unavailable one are disabled, unless [`RangeProps::across`] is set.
//! - **A pointer can also drag:** from the first day to the last, or either end of the range there is.

use super::{Calendar, Key, Props};
use crate::date::{Date, DateRange};

/// What the app says about the calendar this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct RangeProps<'a> {
    /// As for one date.
    pub calendar: Props<'a>,
    /// Which day a range that began on the first of the two may be finished with: at least three
    /// nights, or at most fourteen.
    pub can_end: Option<EndRule<'a>>,
    /// A range may have unavailable days in it, though not at its ends.
    pub across: bool,
}

/// May a range that began on the first day be finished with the second?
#[derive(Clone, Copy)]
pub struct EndRule<'a>(pub &'a dyn Fn(Date, Date) -> bool);

impl std::fmt::Debug for EndRule<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("EndRule")
    }
}

/// The button that is down, or the finger that was held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    None,
    /// It began a range, and is still on that day: let go there it was a click.
    Began,
    /// It is on an end of the range there was: let go there it begins a new one.
    Edge,
    /// It was moved, or is to finish the range.
    Drag,
}

/// A [`Calendar`] to choose a range with.
#[derive(Clone, Debug, PartialEq)]
pub struct RangeCalendar {
    calendar: Calendar,
    began: Option<Date>,
    /// The app's value when it was last seen.
    value: Option<DateRange>,
    /// What was chosen since: the app's value is this next, unless it doesn't take it.
    chosen: Option<DateRange>,
    press: Press,
}

impl RangeCalendar {
    /// Shown for the first time: at the start of `value`, else at `start`. If the end of the range
    /// isn't in the months shown then, it starts with the first (React Aria).
    pub fn new(props: &RangeProps<'_>, value: Option<DateRange>, start: Date) -> Self {
        let p = &props.calendar;
        let mut calendar = Calendar::new(p, value.map(DateRange::start), start);
        if value.is_some_and(|r| r.end().month_index() > calendar.first + p.more()) {
            calendar.first = calendar.current.month_index();
            calendar.keep_in_range(p);
        }
        Self { calendar, began: None, value, chosen: None, press: Press::None }
    }

    /// Call every frame, before anything else. A value that the app changed is gone to, and a range
    /// that was being chosen is given up for it; also if the day it began with can't be chosen now.
    pub fn sync(&mut self, props: &RangeProps<'_>, value: Option<DateRange>) {
        let other = value != self.value && (value.is_none() || value != self.chosen);
        (self.value, self.chosen) = (value, None);
        if other || self.began.is_some_and(|d| !props.calendar.can_choose(d)) {
            self.give_up();
        }
        match value.filter(|_| other) {
            Some(range) => self.calendar.go(&props.calendar, range.start()),
            None => self.near(props, 0, |c, near| c.stay(near)),
        }
    }

    /// The months shown and the current day.
    pub fn calendar(&self) -> &Calendar {
        &self.calendar
    }

    /// The day that the range being chosen began with.
    pub fn began(&self) -> Option<Date> {
        self.began
    }

    /// The range to show: the one being chosen, else the app's.
    pub fn shown(&self) -> Option<DateRange> {
        self.began.map(|began| DateRange::new(began, self.calendar.current)).or(self.value)
    }

    /// Is a button or a finger choosing?
    pub fn is_pressed(&self) -> bool {
        self.press != Press::None
    }

    /// The calendar's props with the limits that hold now: while a range is being chosen it ends
    /// before the next unavailable day, on both sides. That day is looked for as far as the months
    /// shown and `months` more on each side.
    pub fn limits<'p>(&self, props: &RangeProps<'p>, months: i32) -> Props<'p> {
        let mut near = props.calendar;
        if let (Some(began), Some(taken), false) = (self.began, near.unavailable, props.across) {
            let first = self.calendar.month(0).plus_months(months.saturating_neg()).plus_days(-1);
            let last = self.calendar.month(0).plus_months(near.more().saturating_add(months)).last_of_month().plus_days(1);
            near.min = last_free(began, first.max(near.min), -1, taken).unwrap_or(near.min);
            near.max = last_free(began, last.min(near.max), 1, taken).unwrap_or(near.max);
        }
        near
    }

    /// Do something within the limits. The months shown don't change for these: they are limited by the
    /// app's, and only go where the current day is.
    fn near<R>(&mut self, props: &RangeProps<'_>, months: i32, act: impl FnOnce(&mut Calendar, &Props<'_>) -> R) -> R {
        let (near, first) = (self.limits(props, months), self.calendar.first);
        let out = act(&mut self.calendar, &near);
        self.calendar.first = first;
        self.calendar.show_current(&props.calendar);
        out
    }

    /// May the range being chosen be finished with this day? Without one: may it begin with it?
    /// `limits` are those of [`RangeCalendar::limits`].
    pub fn can_choose(&self, props: &RangeProps<'_>, limits: &Props<'_>, date: Date) -> bool {
        limits.can_choose(date) && self.can_end(props, date)
    }

    fn can_end(&self, props: &RangeProps<'_>, date: Date) -> bool {
        self.began.is_none_or(|began| props.can_end.is_none_or(|rule| rule.0(began, date)))
    }

    /// A key. Returns the range if it finished one.
    pub fn key(&mut self, props: &RangeProps<'_>, key: Key) -> Option<DateRange> {
        if key != Key::Choose {
            let months = if matches!(key, Key::NextYear | Key::PrevYear) { 12 } else { 1 };
            self.near(props, months, |c, near| c.key(near, key));
            return None;
        }
        let at = self.calendar.current;
        if self.began.is_some() {
            return self.finish(props, at);
        }
        if props.calendar.can_choose(at) {
            self.began = Some(at);
            // On to the next day, which shows that this is to be a range (React Aria).
            let near = self.limits(props, 1);
            if let Some(next) = [1, -1].map(|n| at.plus_days(n)).into_iter().find(|d| *d != at && near.in_range(*d)) {
                self.calendar.go(&props.calendar, next);
            }
        }
        None
    }

    /// A day was tapped, or clicked by an assistive technology: it begins a range or finishes it. One
    /// that can't be chosen is gone to, and a disabled one does nothing.
    pub fn press(&mut self, props: &RangeProps<'_>, date: Date) -> Option<DateRange> {
        let near = self.limits(props, 1);
        if !near.in_range(date) {
            return None;
        }
        self.calendar.go(&props.calendar, date);
        if self.began.is_some() {
            return self.finish(props, date);
        }
        self.began = near.can_choose(date).then_some(date);
        None
    }

    /// The mouse button went down on a day of a month that is shown, or a finger was held on it.
    /// Returns whether it does anything there.
    pub fn down(&mut self, props: &RangeProps<'_>, date: Date) -> bool {
        if !self.can_choose(props, &self.limits(props, 0), date) {
            return false;
        }
        if self.began.is_some() {
            self.press = Press::Drag;
        } else {
            let other = self.other_end(props, date);
            self.began = other.or(Some(date));
            self.press = if other.is_some() { Press::Edge } else { Press::Began };
        }
        self.calendar.go(&props.calendar, date);
        true
    }

    /// The pointer came onto a day, pressed or not: the range being chosen goes there, if it can.
    pub fn over(&mut self, props: &RangeProps<'_>, date: Date) {
        if self.began.is_none() || date == self.calendar.current || !self.can_choose(props, &self.limits(props, 0), date) {
            return;
        }
        self.calendar.go(&props.calendar, date);
        if self.is_pressed() {
            self.press = Press::Drag;
        }
    }

    /// The button or the finger was let go, wherever that was. Returns the range if that finished one.
    pub fn up(&mut self, props: &RangeProps<'_>) -> Option<DateRange> {
        match std::mem::replace(&mut self.press, Press::None) {
            Press::None | Press::Began => None,
            Press::Edge => {
                self.began = Some(self.calendar.current);
                None
            }
            Press::Drag => self.finish(props, self.calendar.current),
        }
    }

    /// The pointer is gone, and won't be let go.
    pub fn lost(&mut self) {
        if std::mem::replace(&mut self.press, Press::None) == Press::Edge {
            self.began = None;
        }
    }

    /// The user went elsewhere with a range begun: it is what they saw. If it can't be finished with
    /// the current day, then with the nearest one toward its beginning. Returns `None` if with none.
    pub fn leave(&mut self, props: &RangeProps<'_>) -> Option<DateRange> {
        let (began, at) = (self.began?, self.calendar.current);
        let near = self.limits(props, 0);
        let step = if at < began { 1 } else { -1 };
        let days = i32::try_from(at.number().abs_diff(began.number())).unwrap_or(i32::MAX);
        let last = (0..=days).map(|n| at.plus_days(n * step)).find(|d| self.can_choose(props, &near, *d));
        let range = last.and_then(|date| self.finish(props, date));
        self.give_up();
        range
    }

    /// Escape: the app's range is shown again. Returns whether one was being chosen.
    pub fn give_up(&mut self) -> bool {
        self.press = Press::None;
        self.began.take().is_some()
    }

    /// See [`Calendar::turn`].
    pub fn turn(&mut self, props: &RangeProps<'_>, times: i32) -> bool {
        let months = times.saturating_abs().saturating_mul(props.calendar.page as i32);
        let near = self.limits(props, months);
        let (was, calendar) = (self.calendar.first, &mut self.calendar);
        let by = times.saturating_mul(props.calendar.page.clamp(1, super::MAX_MONTHS) as i32);
        calendar.first = was.saturating_add(by);
        calendar.keep_in_range(&props.calendar);
        if calendar.first != was {
            calendar.move_months(&near, by);
            calendar.show_current(&props.calendar);
            // Where the range can't follow, the months don't go the other way for its last day.
            calendar.first = if by > 0 { calendar.first.max(was) } else { calendar.first.min(was) };
        }
        calendar.first != was
    }

    /// See [`Calendar::go`].
    pub fn go(&mut self, props: &RangeProps<'_>, date: Date) {
        let months = date.month_index() - self.calendar.first;
        self.near(props, months.saturating_abs(), |c, near| c.go(near, date));
    }

    fn finish(&mut self, props: &RangeProps<'_>, date: Date) -> Option<DateRange> {
        if !self.can_choose(props, &self.limits(props, 0), date) {
            return None;
        }
        self.chosen = self.began.map(|began| DateRange::new(began, date));
        self.give_up();
        self.calendar.go(&props.calendar, date);
        self.chosen
    }

    /// `date` is an end of the app's range: the other one, if the range could be chosen as it is. One
    /// that couldn't would jump when it is dragged.
    fn other_end(&self, props: &RangeProps<'_>, date: Date) -> Option<Date> {
        let range = self.value?;
        if date != range.start() && date != range.end() {
            return None;
        }
        let other = if date == range.start() { range.end() } else { range.start() };
        let from = Self { began: Some(other), ..self.clone() };
        (props.calendar.can_choose(other) && from.can_choose(props, &from.limits(props, 0), date)).then_some(other)
    }
}

/// From `day` on, in steps of one day until `end`: the last day before one that is `taken`.
fn last_free(day: Date, end: Date, step: i32, taken: &dyn Fn(Date) -> bool) -> Option<Date> {
    let days = (end.number() - day.number()) * step;
    let mut days = (0..days).filter_map(|n| Some((n, Date::from_number(day.number() + (n + 1) * step)?)));
    days.find(|(_, date)| taken(*date)).map(|(n, _)| day.plus_days(n * step))
}

#[cfg(test)]
mod tests;
