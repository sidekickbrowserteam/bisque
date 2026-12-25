use super::*;
use proptest::prelude::*;

fn d(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap_or_else(|| panic!("{year}-{month}-{day}"))
}

fn any_date() -> impl Strategy<Value = Date> {
    // The ends are where things go wrong.
    let last = Date::MAX.number();
    prop_oneof![6 => 0..=last, 1 => 0..=800, 1 => last - 800..=last].prop_map(|n| Date::from_number(n).unwrap())
}

/// A calendar on paper: one day after the other, by the rules as people say them.
struct Paper {
    year: i32,
    month: u8,
    day: u8,
    weekday: usize,
}

impl Paper {
    fn next(&mut self) {
        let leap = self.year % 400 == 0 || (self.year % 4 == 0 && self.year % 100 != 0);
        let length = match self.month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        self.weekday = (self.weekday + 1) % 7;
        self.day += 1;
        if self.day > length {
            (self.day, self.month) = (1, self.month + 1);
        }
        if self.month > 12 {
            (self.month, self.year) = (1, self.year + 1);
        }
    }
}

/// Every day there is, against [`Paper`]: 3.65 million.
#[test]
fn battle_every_day_of_9999_years_follows_the_one_before() {
    let mut paper = Paper { year: 1, month: 1, day: 1, weekday: 0 };
    let mut before = None;
    for number in 0..=Date::MAX.number() {
        let date = Date::from_number(number).unwrap();
        assert_eq!((date.year(), date.month(), date.day()), (paper.year, paper.month, paper.day), "day {number}");
        assert_eq!(date.number(), number, "{date}");
        assert_eq!(date.weekday() as usize, paper.weekday, "{date}");
        assert!(before < Some(date), "{date} comes after {before:?}");
        before = Some(date);
        paper.next();
    }
    assert_eq!((paper.year, paper.month, paper.day), (10_000, 1, 1), "nothing is left over");
}

/// ISO 8601: a week belongs to the year that has its Thursday. Counted from one Monday to the next.
#[test]
fn battle_iso_weeks_count_up_and_start_again() {
    let (mut year, mut week) = (1, 0);
    for number in 0..=Date::MAX.number() {
        let date = Date::from_number(number).unwrap();
        if date.weekday() == Weekday::Monday {
            let thursday = Date::from_number(number + 3).map_or(10_000, Date::year);
            (year, week) = if thursday == year { (year, week + 1) } else { (thursday, 1) };
        }
        assert_eq!(date.iso_week(), (year, week), "{date}");
    }
}

#[test]
fn known_days() {
    // From other sources: the first Moon landing, the first day of the Gregorian calendar, Unix time 0.
    assert_eq!(d(1969, 7, 20).weekday(), Weekday::Sunday);
    assert_eq!(d(1582, 10, 15).weekday(), Weekday::Friday);
    assert_eq!(d(1970, 1, 1).number(), 719_162);
    assert_eq!(d(2026, 12, 24).weekday(), Weekday::Thursday);
    assert_eq!(d(2000, 2, 29).weekday(), Weekday::Tuesday);
}

/// Zag `get-week-of-year.test.ts`.
#[test]
fn zag_iso_weeks() {
    assert_eq!(d(2026, 1, 4).iso_week(), (2026, 1), "January 4 is always in week 1");
    assert_eq!(d(2024, 12, 30).iso_week(), (2025, 1), "its Thursday is in January");
    assert_eq!(d(2020, 12, 31).iso_week(), (2020, 53));
    assert_eq!(d(2021, 1, 3).iso_week(), (2020, 53));
    assert_eq!(d(2026, 12, 24).iso_week(), (2026, 52));
}

#[test]
fn only_days_that_exist() {
    for (y, m, day) in [(0, 1, 1), (-1, 1, 1), (10_000, 1, 1), (2026, 0, 1), (2026, 13, 1), (2026, 1, 0), (2026, 1, 32), (2026, 4, 31), (i32::MAX, 1, 1)] {
        assert_eq!(Date::new(y, m, day), None, "{y}-{m}-{day}");
    }
    for (year, leap) in [(2023, false), (2024, true), (1900, false), (2000, true), (2100, false), (4, true), (9996, true)] {
        assert_eq!(Date::new(year, 2, 29).is_some(), leap, "{year}");
        assert_eq!(d(year, 1, 1).in_leap_year(), leap, "{year}");
        assert_eq!(d(year, 2, 1).days_in_month(), if leap { 29 } else { 28 }, "{year}");
    }
    assert_eq!(Date::from_number(-1), None);
    assert_eq!(Date::from_number(Date::MAX.number() + 1), None);
    assert_eq!((Date::from_number(0), Date::from_number(Date::MAX.number())), (Some(Date::MIN), Some(Date::MAX)));
}

/// React Aria `manipulation.test.js`, "add" and "subtract" of a `CalendarDate`.
#[test]
fn react_aria_adds_and_subtracts() {
    assert_eq!(d(2020, 1, 1).plus_years(5), d(2025, 1, 1));
    assert_eq!(d(2020, 1, 1).plus_months(5), d(2020, 6, 1));
    assert_eq!(d(2020, 9, 1).plus_months(5), d(2021, 2, 1));
    assert_eq!(d(2020, 9, 1).plus_months(17), d(2022, 2, 1));
    assert_eq!(d(2020, 8, 31).plus_months(1), d(2020, 9, 30), "constrains the day");
    assert_eq!(d(2020, 9, 1).plus_days(5), d(2020, 9, 6));
    assert_eq!(d(2020, 9, 20).plus_days(15), d(2020, 10, 5));
    assert_eq!(d(2020, 9, 20).plus_days(46), d(2020, 11, 5));
    assert_eq!(d(2020, 12, 20).plus_days(15), d(2021, 1, 4));
    assert_eq!(d(2020, 2, 28).plus_days(1), d(2020, 2, 29), "a leap year");
    assert_eq!(d(2019, 2, 28).plus_days(1), d(2019, 3, 1));
    assert_eq!(d(2020, 2, 29).plus_years(1), d(2021, 2, 28));
    assert_eq!(d(2020, 9, 5).plus_days(-6), d(2020, 8, 30));
    assert_eq!(d(2020, 3, 1).plus_days(-1), d(2020, 2, 29));
    assert_eq!(d(2019, 3, 1).plus_days(-1), d(2019, 2, 28));
    assert_eq!(d(2020, 10, 31).plus_months(-1), d(2020, 9, 30));
    assert_eq!(d(2020, 1, 31).plus_months(-2), d(2019, 11, 30));
}

/// React Aria: "should constrain when hitting the maximum year" and the minimum one.
#[test]
fn arithmetic_stops_at_the_ends() {
    for n in [1, 12, 400, i32::MAX] {
        assert_eq!(Date::MAX.plus_days(n), Date::MAX);
        assert_eq!(Date::MAX.plus_months(n), Date::MAX);
        assert_eq!(Date::MAX.plus_years(n), Date::MAX);
        assert_eq!(Date::MIN.plus_days(-n), Date::MIN);
        assert_eq!(Date::MIN.plus_months(-n), Date::MIN);
        assert_eq!(Date::MIN.plus_years(-n), Date::MIN);
    }
    for n in [i32::MIN, i32::MIN + 1] {
        assert_eq!((Date::MAX.plus_days(n), Date::MAX.plus_months(n), Date::MAX.plus_years(n)), (Date::MIN, Date::MIN, Date::MIN));
    }
    assert_eq!(d(9999, 12, 5).plus_months(1), Date::MAX);
    assert_eq!(d(1, 1, 20).plus_months(-1), Date::MIN);
}

/// React Aria `queries.test.js`: "startOfWeek", "endOfWeek", "getDayOfWeek".
#[test]
fn react_aria_weeks() {
    let date = d(2021, 8, 4);
    assert_eq!(date.weekday(), Weekday::Wednesday);
    assert_eq!((date.first_of_week(Weekday::Sunday), date.last_of_week(Weekday::Sunday)), (d(2021, 8, 1), d(2021, 8, 7)));
    assert_eq!((date.first_of_week(Weekday::Monday), date.last_of_week(Weekday::Monday)), (d(2021, 8, 2), d(2021, 8, 8)));
    assert_eq!(date.first_of_week(Weekday::Wednesday), date);
    assert_eq!(date.last_of_week(Weekday::Thursday), date);
    assert_eq!((date.first_of_month(), date.last_of_month()), (d(2021, 8, 1), d(2021, 8, 31)));
}

#[test]
fn iso_text() {
    assert_eq!(d(2026, 12, 24).to_string(), "2026-12-24");
    assert_eq!(format!("{:?}", d(7, 3, 9)), "0007-03-09");
}

#[test]
fn a_date_is_small() {
    assert_eq!(std::mem::size_of::<Date>(), 4);
}

#[test]
fn a_range_is_in_order_and_has_both_its_ends() {
    let (a, b) = (Date::new(2026, 12, 24).unwrap(), Date::new(2027, 1, 2).unwrap());
    for range in [DateRange::new(a, b), DateRange::new(b, a)] {
        assert_eq!((range.start(), range.end(), range.days()), (a, b, 10));
        assert!(range.contains(a) && range.contains(b) && !range.contains(a.plus_days(-1)) && !range.contains(b.plus_days(1)));
        assert_eq!(range.to_string(), "2026-12-24/2027-01-02");
    }
    assert_eq!(DateRange::new(a, a).days(), 1);
    assert_eq!(DateRange::new(Date::MIN, Date::MAX).days(), 3_652_059);
}

proptest! {
    #[test]
    fn days_add_up(date in any_date(), a in -40_000i32..40_000, b in -40_000i32..40_000) {
        let there = date.plus_days(a);
        let number = (date.number() + a).clamp(0, Date::MAX.number());
        prop_assert_eq!(there.number(), number);
        prop_assert_eq!(there.plus_days(b).number(), (number + b).clamp(0, Date::MAX.number()));
    }

    /// Against one month at a time, by the first of the month and the day before it.
    #[test]
    fn months_are_counted_one_by_one(date in any_date(), months in -60i32..60) {
        let mut first = date.first_of_month();
        let mut out = false;
        for _ in 0..months.abs() {
            let next = if months > 0 { first.last_of_month().plus_days(1) } else { first.plus_days(-1).first_of_month() };
            out |= next == first || (months > 0 && first.last_of_month() == Date::MAX);
            first = next;
        }
        let expected = match out {
            true if months > 0 => Date::MAX,
            true => Date::MIN,
            false => first.plus_days(i32::from(date.day().min(first.days_in_month())) - 1),
        };
        prop_assert_eq!(date.plus_months(months), expected);
    }

    #[test]
    fn a_week_holds_its_day(date in any_date(), first in 0usize..7) {
        let first = Weekday::ALL[first];
        let (start, end) = (date.first_of_week(first), date.last_of_week(first));
        prop_assert!(start <= date && date <= end);
        prop_assert!(start.weekday() == first || start == Date::MIN);
        prop_assert!(end.weekday().plus(1) == first || end == Date::MAX);
        prop_assert!(end.number() - start.number() == 6 || start == Date::MIN || end == Date::MAX);
        prop_assert_eq!(first.plus(date.weekday().days_after(first) as i32), date.weekday());
        prop_assert_eq!(first.plus(-7), first);
    }

    #[test]
    fn numbers_in_and_out(year in -5i32..10_005, month in 0u8..15, day in 0u8..34) {
        if let Some(date) = Date::new(year, month, day) {
            prop_assert_eq!((date.year(), date.month(), date.day()), (year, month, day));
            prop_assert_eq!(Date::from_number(date.number()), Some(date));
        }
    }
}
