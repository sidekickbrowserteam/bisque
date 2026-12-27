use super::*;
use proptest::prelude::*;

fn d(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap_or_else(|| panic!("{year}-{month}-{day}"))
}

fn props() -> Props<'static> {
    Props { first_day: Weekday::Sunday, ..Props::default() }
}

/// The current day after each of `keys`.
fn walk(props: &Props<'_>, from: Date, keys: &[Key]) -> Vec<Date> {
    let mut c = Calendar::new(props, Some(from), from);
    keys.iter().map(|k| (c.key(props, *k), c.current()).1).collect()
}

/// The first months shown and the last, as year and month.
fn shown(c: &Calendar, props: &Props<'_>) -> [(i32, u8); 2] {
    [0, props.months - 1].map(|i| (c.month(i).year(), c.month(i).month()))
}

/// React Aria `useCalendarYearPicker`: as many on each side, moved by the limits.
#[test]
fn react_aria_years_around_the_current_one() {
    let years = |at: i32, min: i32, max: i32, count: usize| {
        let p = Props { min: d(min, 6, 15), max: d(max, 6, 15), ..props() };
        Calendar::new(&p, None, d(at, 6, 15)).years(&p, count)
    };
    assert_eq!(years(2026, 1, 9999, 20), 2016..=2035);
    assert_eq!(years(2026, 1, 9999, 5), 2024..=2028);
    assert_eq!(years(2026, 1, 2028, 20), 2009..=2028);
    assert_eq!(years(2026, 2020, 9999, 20), 2020..=2039);
    assert_eq!(years(2026, 2025, 2028, 20), 2025..=2028);
    assert_eq!(years(2026, 1, 9999, 1), 2026..=2026);
    assert_eq!(years(2026, 1, 9999, 0), 2026..=2026);
    assert_eq!(years(9999, 1, 9999, 20), 9980..=9999, "the last year once");
    assert_eq!(years(3, 1, 9999, 20), 1..=20);
    assert_eq!(years(2026, 1, 9999, usize::MAX), 1..=9999);
}

#[test]
fn a_month_can_be_gone_to_if_a_day_of_it_can() {
    let p = Props { min: d(2026, 3, 31), max: d(2026, 9, 1), ..props() };
    let mut c = Calendar::new(&p, None, d(2026, 5, 31));
    let months: Vec<u8> = (0..=13).filter(|m| c.has_month(&p, *m)).collect();
    assert_eq!(months, [3, 4, 5, 6, 7, 8, 9]);
    assert_eq!(c.day_in(2026, 6), Some(d(2026, 6, 30)), "there is no June 31");
    assert_eq!(c.day_in(2024, 2), Some(d(2024, 2, 29)));
    assert_eq!((c.day_in(2026, 0), c.day_in(2026, 13), c.day_in(10_000, 1), c.day_in(0, 1)), (None, None, None, None));
    c.go(&p, d(2026, 9, 30));
    assert_eq!(c.current(), d(2026, 9, 1));
}

/// APG date picker dialog, "Keyboard Support" of the date grid.
#[test]
fn apg_keys() {
    let at = d(2026, 12, 24); // A Thursday.
    for (key, to) in [
        (Key::NextDay, d(2026, 12, 25)),
        (Key::PrevDay, d(2026, 12, 23)),
        (Key::NextWeek, d(2026, 12, 31)),
        (Key::PrevWeek, d(2026, 12, 17)),
        (Key::WeekStart, d(2026, 12, 20)),
        (Key::WeekEnd, d(2026, 12, 26)),
        (Key::MonthStart, d(2026, 12, 1)),
        (Key::MonthEnd, d(2026, 12, 31)),
        (Key::NextMonth, d(2027, 1, 24)),
        (Key::PrevMonth, d(2026, 11, 24)),
        (Key::NextYear, d(2027, 12, 24)),
        (Key::PrevYear, d(2025, 12, 24)),
    ] {
        assert_eq!(walk(&props(), at, &[key]), [to], "{key:?}");
    }
    let monday = Props { first_day: Weekday::Monday, ..props() };
    assert_eq!(walk(&monday, at, &[Key::WeekStart, Key::WeekEnd]), [d(2026, 12, 21), d(2026, 12, 27)]);
}

#[test]
fn arrows_go_across_months() {
    assert_eq!(walk(&props(), d(2026, 12, 31), &[Key::NextDay, Key::PrevDay]), [d(2027, 1, 1), d(2026, 12, 31)]);
    assert_eq!(walk(&props(), d(2026, 3, 3), &[Key::PrevWeek, Key::NextWeek]), [d(2026, 2, 24), d(2026, 3, 3)]);
}

/// APG: "If that day does not exist, moves focus to the last day of the month"; its example goes
/// back to the day it came from (`lastDate`).
#[test]
fn the_day_of_the_month_is_remembered() {
    let to = walk(&props(), d(2026, 1, 31), &[Key::NextMonth, Key::NextMonth, Key::NextMonth, Key::PrevMonth, Key::PrevMonth, Key::PrevMonth]);
    assert_eq!(to, [d(2026, 2, 28), d(2026, 3, 31), d(2026, 4, 30), d(2026, 3, 31), d(2026, 2, 28), d(2026, 1, 31)]);
    let years = walk(&props(), d(2024, 2, 29), &[Key::NextYear, Key::NextYear, Key::NextYear, Key::NextYear]);
    assert_eq!(years, [d(2025, 2, 28), d(2026, 2, 28), d(2027, 2, 28), d(2028, 2, 29)]);
    // An arrow is a new choice.
    assert_eq!(walk(&props(), d(2026, 1, 31), &[Key::NextMonth, Key::PrevDay, Key::NextMonth])[2], d(2026, 3, 27));
}

#[test]
fn nothing_goes_past_the_minimum_and_maximum() {
    let p = Props { min: d(2026, 12, 10), max: d(2027, 1, 20), ..props() };
    for (from, key, to) in [
        (d(2026, 12, 10), Key::PrevDay, d(2026, 12, 10)),
        (d(2026, 12, 12), Key::PrevWeek, d(2026, 12, 10)),
        (d(2026, 12, 12), Key::PrevYear, d(2026, 12, 10)),
        (d(2026, 12, 10), Key::WeekStart, d(2026, 12, 10)),
        (d(2026, 12, 24), Key::NextMonth, d(2027, 1, 20)),
        (d(2027, 1, 20), Key::NextDay, d(2027, 1, 20)),
        (d(2027, 1, 5), Key::MonthEnd, d(2027, 1, 20)),
    ] {
        assert_eq!(walk(&p, from, &[key]), [to], "{key:?}");
    }
}

#[test]
fn the_ends_of_the_calendar_are_no_trouble() {
    use Key::*;
    for key in [NextDay, PrevDay, NextWeek, PrevWeek, WeekStart, WeekEnd, MonthStart, MonthEnd, NextMonth, PrevMonth, NextYear, PrevYear] {
        for end in [Date::MIN, Date::MAX] {
            for months in [1, 3, MAX_MONTHS] {
                let p = Props { months, ..props() };
                let mut c = Calendar::new(&p, Some(end), end);
                c.key(&p, key);
                let [first, last] = shown(&c, &p);
                assert!(first.0 >= 1 && last.0 <= 9999, "{end} {key:?}: {first:?} to {last:?}");
            }
        }
    }
    let c = Calendar::new(&props(), Some(Date::MAX), Date::MAX);
    assert!(!c.can_go_on(&props()) && c.can_go_back(&props()));
    let c = Calendar::new(&props(), Some(Date::MIN), Date::MIN);
    assert!(c.can_go_on(&props()) && !c.can_go_back(&props()));
}

#[test]
fn unavailable_days_can_be_gone_to_but_not_chosen() {
    let taken = |date: Date| date.day() == 25;
    let p = Props { unavailable: Some(&taken), ..props() };
    let mut c = Calendar::new(&p, Some(d(2026, 12, 24)), Date::MIN);
    c.key(&p, Key::NextDay);
    assert_eq!((c.current(), c.key(&p, Key::Choose)), (d(2026, 12, 25), None));
    c.key(&p, Key::NextDay);
    assert_eq!(c.key(&p, Key::Choose), Some(d(2026, 12, 26)));
    assert_eq!((c.press(&p, d(2026, 12, 25)), c.current()), (None, d(2026, 12, 25)));
}

#[test]
fn a_press_on_a_disabled_day_does_nothing() {
    let p = Props { min: d(2026, 12, 10), ..props() };
    let mut c = Calendar::new(&p, Some(d(2026, 12, 24)), Date::MIN);
    assert_eq!((c.press(&p, d(2026, 12, 9)), c.current()), (None, d(2026, 12, 24)));
    let p = Props { read_only: true, ..p };
    assert_eq!((c.press(&p, d(2026, 12, 11)), c.current()), (None, d(2026, 12, 11)), "read-only: only gone to");
}

/// React Aria `Calendar.test.js`: "should center the selected date if multiple months are visible",
/// "should constrain the visible region depending on the minValue".
#[test]
fn react_aria_the_first_months() {
    let at = |months, min, max| {
        let p = Props { months, min, max, ..props() };
        shown(&Calendar::new(&p, Some(d(2019, 2, 3)), Date::MIN), &p)
    };
    assert_eq!(at(3, Date::MIN, Date::MAX), [(2019, 1), (2019, 3)]);
    assert_eq!(at(2, Date::MIN, Date::MAX), [(2019, 2), (2019, 3)]);
    assert_eq!(at(3, d(2019, 2, 1), Date::MAX), [(2019, 2), (2019, 4)]);
    assert_eq!(at(3, Date::MIN, d(2019, 2, 28)), [(2018, 12), (2019, 2)]);
    assert_eq!(at(3, d(2019, 2, 1), d(2019, 2, 28)), [(2019, 2), (2019, 4)], "fewer than are shown");
}

/// React Aria `CalendarBase.test.js`: "should change the month when keyboard navigating and multiple
/// months are visible".
#[test]
fn react_aria_the_months_turn_by_as_many_as_are_shown() {
    let p = Props { months: 3, page: 3, ..props() };
    let mut c = Calendar::new(&p, Some(d(2019, 6, 5)), Date::MIN);
    assert_eq!(shown(&c, &p), [(2019, 5), (2019, 7)]);
    c.go(&p, d(2019, 7, 31));
    assert_eq!(shown(&c, &p), [(2019, 5), (2019, 7)], "in view already");
    c.key(&p, Key::NextDay);
    assert_eq!(shown(&c, &p), [(2019, 8), (2019, 10)]);
    c.key(&p, Key::PrevDay);
    assert_eq!(shown(&c, &p), [(2019, 5), (2019, 7)]);
}

/// React Aria `useCalendar.test.js`, "pagination", by all months and by one (`pageBehavior`).
#[test]
fn react_aria_turning_pages() {
    for (page, times, to) in [
        (2, 1, [(2019, 3), (2019, 4)]),
        (2, 2, [(2019, 5), (2019, 6)]),
        (2, -1, [(2018, 11), (2018, 12)]),
        (2, -2, [(2018, 9), (2018, 10)]),
        (1, 1, [(2019, 2), (2019, 3)]),
        (1, 2, [(2019, 3), (2019, 4)]),
        (1, -1, [(2018, 12), (2019, 1)]),
        (1, -2, [(2018, 11), (2018, 12)]),
    ] {
        let p = Props { months: 2, page, ..props() };
        let mut c = Calendar::new(&p, Some(d(2019, 1, 1)), Date::MIN);
        assert_eq!(shown(&c, &p), [(2019, 1), (2019, 2)]);
        for _ in 0..i32::abs(times) {
            assert!(c.turn(&p, times.signum()));
        }
        assert_eq!(shown(&c, &p), to, "by {page}, {times} times");
        assert_eq!(c.current().day(), 1);
    }
}

/// React Aria `CalendarBase.test.js`: "should disable the previous button if outside valid date
/// range", the next one, and both.
#[test]
fn react_aria_the_buttons_at_the_ends() {
    for (value, min, max, back, on) in [
        (d(2019, 2, 10), d(2019, 2, 3), d(2019, 3, 20), false, true),
        (d(2019, 3, 10), d(2019, 2, 3), d(2019, 3, 20), true, false),
        (d(2019, 3, 10), d(2019, 2, 3), d(2019, 2, 20), false, false),
        // The first of a month and the last: there is nothing before and after.
        (d(2019, 2, 10), d(2019, 2, 1), d(2019, 2, 28), false, false),
        (d(2019, 2, 10), d(2019, 1, 31), d(2019, 3, 1), true, true),
    ] {
        let p = Props { min, max, ..props() };
        let c = Calendar::new(&p, Some(value), Date::MIN);
        assert_eq!((c.can_go_back(&p), c.can_go_on(&p)), (back, on), "{value} in {min} to {max}");
        assert_eq!((c.clone().turn(&p, -1), c.clone().turn(&p, 1)), (back, on), "{value} in {min} to {max}");
    }
}

#[test]
fn a_page_past_the_maximum_stops_at_it() {
    let p = Props { months: 2, page: 2, min: d(2026, 1, 5), max: d(2026, 5, 9), ..props() };
    let mut c = Calendar::new(&p, Some(d(2026, 3, 31)), Date::MIN);
    assert_eq!(shown(&c, &p), [(2026, 3), (2026, 4)]);
    assert!(c.turn(&p, 1));
    assert_eq!((shown(&c, &p), c.current()), ([(2026, 4), (2026, 5)], d(2026, 5, 9)));
    assert!(!c.turn(&p, 1));
    assert_eq!(c.current(), d(2026, 5, 9), "nothing moved");
}

#[test]
fn a_value_from_the_app_is_gone_to_and_the_same_one_is_not() {
    let p = props();
    let (a, b) = (d(2026, 12, 24), d(2030, 5, 1));
    let mut c = Calendar::new(&p, Some(a), Date::MIN);
    c.turn(&p, 1);
    c.sync(&p, Some(a));
    assert_eq!(c.current(), d(2027, 1, 24), "it didn't change");
    c.sync(&p, Some(b));
    assert_eq!((c.current(), shown(&c, &p)[0]), (b, (2030, 5)));
    c.sync(&p, None);
    assert_eq!(c.current(), b, "nowhere to go");
    c.sync(&p, Some(b));
    assert_eq!(c.current(), b);
}

/// An Enter and an arrow in one slow frame, and an app that doesn't take what is chosen (React
/// Aria's controlled value).
#[test]
fn what_was_chosen_is_not_gone_back_to() {
    let p = props();
    let was = d(2026, 12, 1);
    for accepted in [true, false] {
        let mut c = Calendar::new(&p, Some(was), Date::MIN);
        c.key(&p, Key::NextDay);
        let new = c.key(&p, Key::Choose);
        assert_eq!(new, Some(d(2026, 12, 2)));
        c.key(&p, Key::NextWeek);
        for _ in 0..3 {
            c.sync(&p, if accepted { new } else { Some(was) });
            assert_eq!(c.current(), d(2026, 12, 9), "accepted: {accepted}");
        }
    }
}

#[test]
fn limits_that_change_move_the_current_day() {
    let mut c = Calendar::new(&props(), None, d(2026, 12, 24));
    let p = Props { min: d(2027, 3, 5), ..props() };
    c.sync(&p, None);
    assert_eq!((c.current(), shown(&c, &p)[0]), (d(2027, 3, 5), (2027, 3)));
    let p = Props { min: d(2027, 3, 5), max: d(2020, 1, 1), ..props() };
    c.sync(&p, None);
    assert_eq!(c.current(), d(2027, 3, 5), "a maximum before the minimum counts as the minimum");
}

/// React Aria `queries.test.js`, "getWeeksInMonth"; and months of 4, 5 and 6 weeks.
#[test]
fn rows_of_a_month() {
    let weeks = |y, m, first| weeks_in_month(d(y, m, 9), first);
    assert_eq!(weeks(2021, 8, Weekday::Sunday), 5);
    assert_eq!(weeks(2021, 10, Weekday::Sunday), 6);
    assert_eq!(weeks(2021, 2, Weekday::Monday), 4);
    assert_eq!(weeks(2021, 2, Weekday::Sunday), 5);
    let month = d(2026, 12, 24);
    assert_eq!(day_at(month, Weekday::Sunday, 0), Some(d(2026, 11, 29)));
    assert_eq!(day_at(month, Weekday::Sunday, 41), Some(d(2027, 1, 9)));
    assert_eq!(day_at(Date::MIN, Weekday::Sunday, 0), None, "a Monday");
    assert_eq!(day_at(Date::MIN, Weekday::Sunday, 1), Some(Date::MIN));
    assert_eq!(day_at(Date::MAX, Weekday::Sunday, 34), None, "a Friday");
    assert_eq!(day_at(Date::MAX, Weekday::Sunday, 33), Some(Date::MAX));
    assert_eq!(day_at(month, Weekday::Sunday, usize::MAX), None);
}

#[derive(Clone, Copy, Debug)]
enum Op {
    Key(Key),
    Press(i32),
    Turn(i32),
    Value(Option<i32>),
    Limits(i32, i32),
}

fn op() -> impl Strategy<Value = Op> {
    use Key::*;
    let keys = vec![NextDay, PrevDay, NextWeek, PrevWeek, WeekStart, WeekEnd, MonthStart, MonthEnd, NextMonth, PrevMonth, NextYear, PrevYear, Choose];
    prop_oneof![
        8 => prop::sample::select(keys).prop_map(Op::Key),
        2 => (-60i32..60).prop_map(Op::Press),
        2 => (-3i32..4).prop_map(Op::Turn),
        1 => prop::option::of(-900i32..900).prop_map(Op::Value),
        1 => (-900i32..900, -300i32..900).prop_map(|(a, b)| Op::Limits(a, b)),
    ]
}

proptest! {
    /// Whatever is pressed: the current day is allowed and shown, only what can be chosen is, a page
    /// turns exactly when its button says so, and no month is shown in which all is disabled while
    /// another could be.
    #[test]
    fn the_current_day_is_always_allowed_and_shown(
        base in prop_oneof![Just(0), Just(Date::MAX.number()), 0..Date::MAX.number()],
        months in 1usize..5, page in 1usize..5, first in 0usize..7,
        ops in prop::collection::vec(op(), 1..60),
    ) {
        let near = |n: i32| Date::from_number((base + n).clamp(0, Date::MAX.number())).unwrap();
        let odd = |date: Date| date.number() % 5 == 0;
        let mut p = Props { months, page, first_day: Weekday::ALL[first], unavailable: Some(&odd), ..Props::default() };
        let mut value = None;
        let mut c = Calendar::new(&p, value, near(0));
        for op in ops {
            let before = (shown(&c, &p), c.can_go_back(&p), c.can_go_on(&p));
            let chosen = match op {
                Op::Key(key) => c.key(&p, key),
                Op::Press(n) => c.press(&p, c.current().plus_days(n)),
                Op::Turn(times) => {
                    let turned = c.turn(&p, times);
                    let could = if times < 0 { before.1 } else { times > 0 && before.2 };
                    prop_assert_eq!(turned, could, "{:?} from {:?}", op, before);
                    prop_assert_eq!(turned, shown(&c, &p) != before.0);
                    None
                }
                Op::Value(n) => {
                    value = n.map(near);
                    None
                }
                Op::Limits(from, length) => {
                    (p.min, p.max) = (near(from), near(from + length));
                    None
                }
            };
            if let Some(date) = chosen {
                prop_assert!(p.can_choose(date) && !odd(date), "{} was chosen", date);
                prop_assert_eq!(date, c.current());
                value = chosen;
            }
            c.sync(&p, value);
            let max = p.max.max(p.min);
            let (first, last) = (c.month(0), c.month(months - 1).last_of_month());
            prop_assert!(p.min <= c.current() && c.current() <= max, "{:?}: {} is not in {:?}", op, c.current(), p);
            prop_assert!(first <= c.current() && c.current() <= last, "{:?}: {} is not in {} to {}", op, c.current(), first, last);
            prop_assert!(last.month_index() - first.month_index() == months as i32 - 1, "{} to {}", first, last);
            let ends = last >= Date::MAX;
            prop_assert!(first.last_of_month() >= p.min || ends, "{} is before {}", first, p.min);
            prop_assert!(last.first_of_month() <= max || first <= p.min, "{} is after {}", last, max);
        }
    }

    /// The current year is always one of those to choose, and there are as many as were asked for if the limits allow.
    #[test]
    fn the_current_year_can_be_chosen(at in 0..Date::MAX.number(), a in 0..Date::MAX.number(), b in 0..Date::MAX.number(), count in 1usize..60) {
        let day = |n| Date::from_number(n).unwrap();
        let p = Props { min: day(a.min(b)), max: day(a.max(b)), ..Props::default() };
        let c = Calendar::new(&p, None, day(at));
        let years = c.years(&p, count);
        prop_assert!(years.contains(&c.current().year()), "{} in {:?}", c.current(), years);
        prop_assert!(*years.start() >= p.min.year() && *years.end() <= p.max.year());
        let all = (p.max.year() - p.min.year() + 1) as usize;
        prop_assert_eq!(years.count(), count.min(all));
        prop_assert!(c.has_month(&p, c.current().month()));
    }

    /// Every day of a month is in its rows once, under its weekday.
    #[test]
    fn a_month_is_laid_out_by_weekday(number in 0..Date::MAX.number(), first in 0usize..7) {
        let (month, first) = (Date::from_number(number).unwrap(), Weekday::ALL[first]);
        let days: Vec<_> = (0..MAX_WEEKS * 7).map(|i| day_at(month, first, i)).collect();
        for (i, date) in days.iter().enumerate() {
            prop_assert!(date.is_none_or(|d| d.weekday() == first.plus(i as i32)));
        }
        let own: Vec<_> = days.iter().enumerate().filter(|(_, d)| d.is_some_and(|d| d.month_index() == month.month_index())).map(|(i, _)| i).collect();
        prop_assert_eq!(own.len(), usize::from(month.days_in_month()));
        prop_assert!(own[0] < 7);
        prop_assert_eq!(own[own.len() - 1] / 7 + 1, weeks_in_month(month, first));
    }
}
