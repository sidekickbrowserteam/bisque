//! A date without a time: year, month and day in the proleptic Gregorian calendar, for the
//! calendar and what comes after it.
//!
//! - **No clock and no time zone.** The app says which day today is.
//! - **From year 1 to 9999**, as React Aria's `@internationalized/date` and HTML's date input.
//!   Arithmetic stops at the ends ([`Date::MIN`], [`Date::MAX`]) and never overflows. Where the end
//!   matters, count days with [`Date::number`] and [`Date::from_number`].
//! - **Month ends.** A month later than January 31 is the last day of February.
//!
//! It is no date library, and none is needed for it. The three numbers convert to any:
//!
//! ```
//! use bisque_core::Date;
//! // chrono: Date::new(d.year(), d.month() as u8, d.day() as u8)
//! //         NaiveDate::from_ymd_opt(d.year(), d.month().into(), d.day().into())
//! // time:   Date::new(d.year(), d.month() as u8, d.day())
//! //         time::Date::from_calendar_date(d.year(), d.month().try_into()?, d.day())
//! // jiff:   Date::new(d.year().into(), d.month() as u8, d.day() as u8)
//! //         jiff::civil::Date::new(d.year() as i16, d.month() as i8, d.day() as i8)
//! let d = Date::new(2026, 12, 24).unwrap();
//! assert_eq!((d.year(), d.month(), d.day()), (2026, 12, 24));
//! assert_eq!(Date::new(2026, 2, 29), None);
//! ```

use std::fmt;

/// A day of the week.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    /// All seven, from Monday.
    pub const ALL: [Weekday; 7] =
        [Weekday::Monday, Weekday::Tuesday, Weekday::Wednesday, Weekday::Thursday, Weekday::Friday, Weekday::Saturday, Weekday::Sunday];

    /// The weekday this many days later (or earlier).
    pub fn plus(self, days: i32) -> Self {
        Self::ALL[(self as usize + days.rem_euclid(7) as usize) % 7]
    }

    /// How many days it comes after `first`, 0 to 6: its place in a week that starts on `first`.
    pub fn days_after(self, first: Weekday) -> usize {
        (self as usize + 7 - first as usize) % 7
    }
}

/// A date. See the [module docs](self). Earlier dates are smaller.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    // In this order: the derived comparison is that of dates.
    year: u16,
    month: u8,
    day: u8,
}

/// The days before each month in a year that is no leap year, and the length of that year.
const BEFORE: [u16; 13] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 365];

fn is_leap(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// The days of `year` before month `after + 1`.
fn days_before(year: u16, after: u8) -> u16 {
    BEFORE[usize::from(after)] + u16::from(after >= 2 && is_leap(year))
}

fn month_length(year: u16, month: u8) -> u8 {
    (days_before(year, month) - days_before(year, month - 1)) as u8
}

impl Date {
    /// The first date there is: January 1, year 1.
    pub const MIN: Date = Date { year: 1, month: 1, day: 1 };
    /// The last one: December 31, 9999.
    pub const MAX: Date = Date { year: 9999, month: 12, day: 31 };

    /// The date, if there is such a day. Months and days count from 1.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        let year = u16::try_from(year).ok().filter(|y| (1..=9999).contains(y))?;
        ((1..=12).contains(&month) && day >= 1 && day <= month_length(year, month)).then_some(Self { year, month, day })
    }

    /// Its year.
    pub fn year(self) -> i32 {
        i32::from(self.year)
    }

    /// Its month, 1 to 12.
    pub fn month(self) -> u8 {
        self.month
    }

    /// Its day of the month, from 1.
    pub fn day(self) -> u8 {
        self.day
    }

    /// How many days its month has.
    pub fn days_in_month(self) -> u8 {
        month_length(self.year, self.month)
    }

    /// Its year has a February 29.
    pub fn in_leap_year(self) -> bool {
        is_leap(self.year)
    }

    /// Days since [`Date::MIN`]. The difference of two is the days between the dates.
    pub fn number(self) -> i32 {
        let y = i32::from(self.year) - 1;
        365 * y + y / 4 - y / 100 + y / 400 + i32::from(days_before(self.year, self.month - 1)) + i32::from(self.day) - 1
    }

    /// The date with this [`Date::number`], if it is in the range.
    pub fn from_number(number: i32) -> Option<Self> {
        if !(0..=Self::MAX.number()).contains(&number) {
            return None;
        }
        // Cycles of 400, 100, 4 years and 1. The last day of a cycle of 400 or 4 would begin a fifth part.
        let (cycles, rest) = (number / 146_097, number % 146_097);
        let centuries = (rest / 36_524).min(3);
        let rest = rest - centuries * 36_524;
        let (fours, rest) = (rest / 1_461, rest % 1_461);
        let ones = (rest / 365).min(3);
        let year = (cycles * 400 + centuries * 100 + fours * 4 + ones + 1) as u16;
        let rest = (rest - ones * 365) as u16;
        let month = (1..12).find(|m| rest < days_before(year, *m)).unwrap_or(12);
        Some(Self { year, month, day: (rest - days_before(year, month - 1) + 1) as u8 })
    }

    /// The day of the week.
    pub fn weekday(self) -> Weekday {
        // January 1, year 1 was a Monday.
        Weekday::ALL[(self.number() % 7) as usize]
    }

    /// This many days later (or earlier).
    pub fn plus_days(self, days: i32) -> Self {
        let number = self.number().saturating_add(days);
        Self::from_number(number).unwrap_or(if days < 0 { Self::MIN } else { Self::MAX })
    }

    /// The same day this many months later (or earlier), or the last day of a month that is shorter.
    pub fn plus_months(self, months: i32) -> Self {
        let index = u32::try_from(self.month_index().saturating_add(months));
        index.map_or(Self::MIN, |i| Self::in_month(i, self.day))
    }

    /// The same day this many years later (or earlier); February 28 for a 29th that isn't there.
    pub fn plus_years(self, years: i32) -> Self {
        self.plus_months(years.saturating_mul(12))
    }

    /// Months since January of year 0.
    pub(crate) fn month_index(self) -> i32 {
        i32::from(self.year) * 12 + i32::from(self.month) - 1
    }

    /// The day `day` of the month with this [`Date::month_index`], or its last day.
    pub(crate) fn in_month(index: u32, day: u8) -> Self {
        let (year, month) = (index / 12, (index % 12) as u8 + 1);
        match u16::try_from(year) {
            Ok(0) => Self::MIN,
            Ok(year @ 1..=9999) => Self { year, month, day: day.clamp(1, month_length(year, month)) },
            _ => Self::MAX,
        }
    }

    /// The first day of its month.
    pub fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    /// The last day of its month.
    pub fn last_of_month(self) -> Self {
        Self { day: self.days_in_month(), ..self }
    }

    /// The first day of its week, in weeks that start on `first`.
    pub fn first_of_week(self, first: Weekday) -> Self {
        self.plus_days(-(self.weekday().days_after(first) as i32))
    }

    /// The last day of its week, in weeks that start on `first`.
    pub fn last_of_week(self, first: Weekday) -> Self {
        self.plus_days(6 - self.weekday().days_after(first) as i32)
    }

    /// Its week by ISO 8601, and the year that week belongs to: weeks start on Monday, and the first
    /// week of a year is the one with its first Thursday.
    pub fn iso_week(self) -> (i32, u8) {
        // Never past an end: year 1 begins with a Monday, and 9999 ends with a Friday.
        let thursday = self.plus_days(3 - self.weekday() as i32);
        let day = days_before(thursday.year, thursday.month - 1) + u16::from(thursday.day) - 1;
        (thursday.year(), (day / 7 + 1) as u8)
    }
}

/// ISO 8601: `2026-12-24`.
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl fmt::Debug for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// A range of dates, with both its ends. The start is never after the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DateRange {
    start: Date,
    end: Date,
}

impl DateRange {
    /// From one day to another, whichever is first.
    pub fn new(a: Date, b: Date) -> Self {
        Self { start: a.min(b), end: a.max(b) }
    }

    /// The first day.
    pub fn start(self) -> Date {
        self.start
    }

    /// The last day.
    pub fn end(self) -> Date {
        self.end
    }

    /// Is this day in it?
    pub fn contains(self, date: Date) -> bool {
        self.start <= date && date <= self.end
    }

    /// How many days it has, with both ends: 1 or more. Nights are one less.
    pub fn days(self) -> u32 {
        self.end.number().abs_diff(self.start.number()) + 1
    }
}

/// As in ISO 8601: `2026-12-24/2026-12-31`.
impl fmt::Display for DateRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.start, self.end)
    }
}

#[cfg(test)]
mod tests;
