use super::*;
use proptest::prelude::*;

/// A day of December 2026; the 1st is a Tuesday. After the 31st it goes on in January.
fn dec(day: i32) -> Date {
    Date::new(2026, 12, 1).unwrap().plus_days(day - 1)
}

fn range(from: i32, to: i32) -> DateRange {
    DateRange::new(dec(from), dec(to))
}

fn shown(c: &RangeCalendar) -> DateRange {
    c.shown().expect("a range")
}

/// A calendar at this day, without a range, and one that has begun there.
fn at(props: &RangeProps<'_>, day: i32) -> RangeCalendar {
    RangeCalendar::new(props, None, dec(day))
}

fn begun(props: &RangeProps<'_>, day: i32) -> RangeCalendar {
    let mut c = at(props, day);
    assert_eq!(c.press(props, dec(day)), None);
    assert_eq!(c.began(), Some(dec(day)));
    c
}

/// React Aria: "selects a range with the keyboard".
#[test]
fn react_aria_keys_begin_extend_and_finish() {
    let p = RangeProps::default();
    let mut c = at(&p, 4);
    assert_eq!(c.key(&p, Key::Choose), None);
    assert_eq!((c.began(), shown(&c)), (Some(dec(4)), range(4, 5)), "on to the next day");
    for _ in 0..4 {
        assert_eq!(c.key(&p, Key::NextDay), None);
    }
    assert_eq!(shown(&c), range(4, 9));
    assert_eq!(c.key(&p, Key::Choose), Some(range(4, 9)));
    assert_eq!((c.began(), c.calendar().current()), (None, dec(9)));
}

#[test]
fn it_can_go_backwards_and_be_one_day() {
    let p = RangeProps::default();
    let mut c = begun(&p, 17);
    c.over(&p, dec(7));
    assert_eq!(shown(&c), range(7, 17));
    assert_eq!(c.press(&p, dec(7)), Some(range(7, 17)));
    assert_eq!(c.press(&p, dec(3)), None);
    let one = c.press(&p, dec(3)).unwrap();
    assert_eq!((one, one.days(), one.start() == one.end()), (range(3, 3), 1, true));
}

/// The day after isn't free: back by one (React Aria `focusNearestAvailableDate`). Neither: it stays.
#[test]
fn react_aria_it_begins_toward_a_free_day() {
    for (taken, to) in [(vec![11], 9), (vec![9, 11], 10), (vec![9], 11)] {
        let taken = |d: Date| taken.contains(&i32::from(d.day()));
        let p = RangeProps { calendar: Props { unavailable: Some(&taken), ..Props::default() }, ..RangeProps::default() };
        let mut c = at(&p, 10);
        c.key(&p, Key::Choose);
        assert_eq!(c.calendar().current(), dec(to));
    }
}

#[test]
fn escape_gives_up_once() {
    let p = RangeProps::default();
    let mut c = RangeCalendar::new(&p, Some(range(10, 12)), dec(1));
    assert!(!c.give_up(), "nothing was begun");
    c.press(&p, dec(20));
    assert_eq!(shown(&c), range(20, 20));
    assert!(c.give_up());
    assert_eq!((c.shown(), c.give_up()), (Some(range(10, 12)), false));
}

/// React Aria: "does not allow selecting a range across unavailable dates".
#[test]
fn react_aria_nothing_unavailable_gets_in() {
    let taken = |d: Date| d == dec(7) || d == dec(15) || d == dec(18);
    let p = RangeProps { calendar: Props { unavailable: Some(&taken), ..Props::default() }, ..RangeProps::default() };
    let mut c = begun(&p, 10);
    let near = c.limits(&p, 0);
    assert_eq!((near.min, near.max), (dec(8), dec(14)));
    for (key, to) in [(Key::NextWeek, 14), (Key::NextDay, 14), (Key::NextMonth, 14), (Key::NextYear, 14), (Key::PrevWeek, 8), (Key::PrevYear, 8)] {
        c.key(&p, key);
        assert_eq!(c.calendar().current(), dec(to), "{key:?}");
    }
    assert_eq!((c.press(&p, dec(16)), shown(&c)), (None, range(8, 10)), "disabled now");
    c.over(&p, dec(16));
    assert!(!c.down(&p, dec(16)));
    assert_eq!(shown(&c), range(8, 10));
    c.go(&p, dec(300));
    assert_eq!(c.press(&p, c.calendar().current()), Some(range(10, 14)));
    let free = c.limits(&p, 0);
    assert_eq!((free.min, free.max), (Date::MIN, Date::MAX), "until the next one");
}

/// React Aria: "allowsNonContiguousRanges".
#[test]
fn react_aria_unless_the_app_allows_it() {
    let taken = |d: Date| d == dec(15);
    let p = RangeProps { calendar: Props { unavailable: Some(&taken), ..Props::default() }, across: true, ..RangeProps::default() };
    let mut c = begun(&p, 10);
    c.key(&p, Key::NextWeek);
    assert_eq!(c.calendar().current(), dec(17));
    c.key(&p, Key::PrevDay);
    c.key(&p, Key::PrevDay);
    assert_eq!((c.calendar().current(), c.key(&p, Key::Choose)), (dec(15), None), "but not at an end");
    assert_eq!(c.press(&p, dec(20)), Some(range(10, 20)));
    assert_eq!((c.press(&p, dec(15)), c.began()), (None, None), "nor to begin with");
}

#[test]
fn which_days_can_end_it_is_up_to_the_app() {
    let nights = |from: Date, to: Date| (3..=14).contains(&from.number().abs_diff(to.number()));
    let p = RangeProps { can_end: Some(EndRule(&nights)), ..RangeProps::default() };
    let mut c = begun(&p, 20);
    assert_eq!((c.press(&p, dec(22)), shown(&c)), (None, range(20, 22)), "gone to, but not chosen");
    assert_eq!(c.press(&p, dec(35)), None);
    c.over(&p, dec(19));
    assert_eq!(c.calendar().current(), dec(35), "the mouse doesn't take it there");
    assert_eq!(c.press(&p, dec(17)), Some(range(17, 20)), "in both directions");
}

/// React Aria: "selects by dragging", "drags the start / the end of an existing range".
#[test]
fn react_aria_dragging() {
    let p = RangeProps::default();
    let mut c = at(&p, 1);
    assert!(c.down(&p, dec(17)));
    assert_eq!((c.is_pressed(), shown(&c)), (true, range(17, 17)));
    c.over(&p, dec(20));
    c.over(&p, dec(23));
    assert_eq!((c.up(&p), c.is_pressed()), (Some(range(17, 23)), false));
    for (end, to, expected) in [(23, 19, range(17, 19)), (17, 10, range(10, 23)), (17, 25, range(23, 25)), (23, 23, range(23, 23))] {
        c.sync(&p, Some(range(17, 23)));
        c.down(&p, dec(end));
        assert_eq!(shown(&c), range(17, 23), "it stays until it is moved");
        c.over(&p, dec(to));
        let done = c.up(&p);
        if end == to {
            assert_eq!((done, c.began()), (None, Some(dec(end))), "a click on an end begins anew");
        } else {
            assert_eq!(done, Some(expected));
        }
        c.give_up();
        c.sync(&p, Some(range(1, 2)));
    }
}

/// Moved off a day and back is a drag, let go where it began a click.
#[test]
fn a_click_begins_and_a_drag_finishes() {
    let p = RangeProps::default();
    let mut c = at(&p, 1);
    c.down(&p, dec(5));
    assert_eq!((c.up(&p), c.began()), (None, Some(dec(5))));
    c.down(&p, dec(8));
    assert_eq!(c.up(&p), Some(range(5, 8)), "the second click");
    c.down(&p, dec(5));
    c.over(&p, dec(6));
    c.over(&p, dec(5));
    assert_eq!(c.up(&p), Some(range(5, 5)));
    assert_eq!(c.up(&p), None);
}

/// A range that the app gave and that couldn't be chosen: its ends aren't taken hold of (React Aria).
#[test]
fn react_aria_an_end_of_an_invalid_range_begins_a_new_one() {
    let taken = |d: Date| d == dec(12);
    let p = RangeProps { calendar: Props { unavailable: Some(&taken), max: dec(25), ..Props::default() }, ..RangeProps::default() };
    for (value, end) in [(range(10, 14), 14), (range(10, 12), 10), (range(20, 28), 20)] {
        let mut c = RangeCalendar::new(&p, Some(value), dec(1));
        c.down(&p, dec(end));
        assert_eq!(c.began(), Some(dec(end)), "{value}");
    }
}

#[test]
fn a_pointer_that_is_lost_chooses_nothing() {
    let p = RangeProps::default();
    let value = Some(range(10, 20));
    let mut c = RangeCalendar::new(&p, value, dec(1));
    c.down(&p, dec(20));
    c.lost();
    assert_eq!((c.began(), c.shown(), c.up(&p)), (None, value, None));
    c.down(&p, dec(3));
    c.over(&p, dec(5));
    c.lost();
    assert_eq!((c.began(), c.is_pressed()), (Some(dec(3)), false), "it can be finished with a click");
}

/// React Aria: "should clear the anchor when the value is reset", and what isn't the user's.
#[test]
fn the_app_changes_things_in_the_middle() {
    let mut p = RangeProps::default();
    let value = Some(range(10, 12));
    let mut c = RangeCalendar::new(&p, value, dec(1));
    c.press(&p, dec(20));
    c.sync(&p, value);
    assert_eq!(c.began(), Some(dec(20)), "the same value is no change");
    c.sync(&p, Some(range(60, 61)));
    assert_eq!((c.began(), c.calendar().current(), c.calendar().month(0)), (None, dec(60), dec(60).first_of_month()));
    c.press(&p, dec(61));
    c.sync(&p, None);
    assert_eq!((c.began(), c.shown()), (None, None));
    c.press(&p, dec(61));
    p.calendar.min = dec(62);
    c.sync(&p, None);
    assert_eq!((c.began(), c.calendar().current()), (None, dec(62)), "the first day is no day to choose any more");
    c.press(&p, dec(63));
    p.calendar.read_only = true;
    c.sync(&p, None);
    assert_eq!(c.began(), None);
}

/// Neither when the app takes what was chosen, nor when it doesn't.
#[test]
fn what_was_chosen_is_not_gone_to() {
    let p = RangeProps::default();
    for takes in [true, false] {
        let mut c = begun(&p, 10);
        let chosen = c.press(&p, dec(12));
        c.key(&p, Key::NextMonth);
        c.sync(&p, chosen.filter(|_| takes));
        assert_eq!(c.calendar().current().month(), 1, "{takes}");
    }
}

#[test]
fn going_elsewhere_chooses_what_is_shown() {
    let weekend = |d: Date| d.weekday() as usize > 4;
    let mut p = RangeProps { calendar: Props { unavailable: Some(&weekend), ..Props::default() }, across: true, ..RangeProps::default() };
    assert_eq!(at(&p, 10).leave(&p), None);
    for (from, to, expected) in [(10, 20, range(10, 18)), (15, 5, range(7, 15)), (15, 16, range(15, 16))] {
        let mut c = begun(&p, from);
        c.go(&p, dec(to));
        assert_eq!((c.leave(&p), c.began()), (Some(expected), None));
    }
    let nights = |from: Date, to: Date| from.number().abs_diff(to.number()) >= 3;
    p.can_end = Some(EndRule(&nights));
    let mut c = begun(&p, 14);
    c.go(&p, dec(15));
    assert_eq!((c.leave(&p), c.began()), (None, None), "none that may be");
}

/// Two months: limits that are only for now don't move them.
#[test]
fn the_months_stay_when_a_range_begins() {
    let taken = |d: Date| d == dec(15);
    let p = RangeProps { calendar: Props { months: 2, unavailable: Some(&taken), ..Props::default() }, ..RangeProps::default() };
    let mut c = at(&p, 10);
    assert_eq!(c.calendar().month(0), dec(1));
    c.key(&p, Key::Choose);
    c.sync(&p, None);
    assert_eq!(c.calendar().month(0), dec(1));
    c.key(&p, Key::NextMonth);
    assert_eq!((c.calendar().month(0), c.calendar().current()), (dec(1), dec(14)));
    assert!(!c.calendar().can_go_on(&c.limits(&p, 0)) && c.calendar().can_go_back(&c.limits(&p, 0)));
    assert!(!c.turn(&p, 1));
    assert_eq!((c.calendar().month(0), c.calendar().current()), (dec(1), dec(14)));
}

#[test]
fn turning_goes_on_as_far_as_the_range_can() {
    let taken = |d: Date| d == dec(96); // March 6
    let p = RangeProps { calendar: Props { unavailable: Some(&taken), ..Props::default() }, ..RangeProps::default() };
    let mut c = begun(&p, 10);
    for (month, day) in [(1, 10), (2, 10), (3, 5)] {
        assert!(c.turn(&p, 1));
        let at = c.calendar().current();
        assert_eq!((at.month(), at.day(), c.calendar().month(0).month()), (month, day, month));
    }
    assert!(!c.turn(&p, 1));
    assert!(c.turn(&p, -3));
    assert_eq!(c.calendar().current(), dec(10), "the day of the month is remembered");
    let mut c = begun(&p, 10);
    c.turn(&p, 7);
    assert_eq!(c.calendar().current(), dec(95), "many at once stop there too");
}

/// React Aria: "should center the start, unless the end would be out of view".
#[test]
fn react_aria_where_it_starts() {
    let p = RangeProps { calendar: Props { months: 3, ..Props::default() }, ..RangeProps::default() };
    for (to, first) in [(40, 11), (70, 12)] {
        let c = RangeCalendar::new(&p, Some(range(5, to)), dec(200));
        assert_eq!((c.calendar().month(0).month(), c.calendar().current()), (first, dec(5)));
    }
    assert_eq!(at(&p, 200).calendar().current(), dec(200));
}

#[test]
fn the_ends_of_time() {
    let taken = |_: Date| false;
    let p = RangeProps { calendar: Props { unavailable: Some(&taken), ..Props::default() }, ..RangeProps::default() };
    for (day, key) in [(Date::MAX, Key::NextYear), (Date::MIN, Key::PrevYear)] {
        let mut c = RangeCalendar::new(&p, None, day);
        c.key(&p, Key::Choose);
        assert_ne!(c.calendar().current(), day, "to the only side there is");
        c.key(&p, key);
        c.turn(&p, i32::MIN);
        c.go(&p, day);
        assert_eq!(c.key(&p, Key::Choose), Some(DateRange::new(day, day)));
    }
}

proptest! {
    /// Whatever is done, in any order: a range that is reported could be chosen, and the current day is
    /// shown and within the limits.
    #[test]
    fn whatever_is_done_the_range_is_legal(
        taken in proptest::collection::vec(-40i32..80, 0..12),
        ops in proptest::collection::vec((0u8..14, -40i32..80), 1..80),
        across: bool,
        months in 1usize..4,
        limits in (-60i32..0, 40i32..120),
        least in 0u32..4,
    ) {
        let is_taken = |d: Date| taken.contains(&(d.number() - dec(0).number()));
        let rule = |a: Date, b: Date| a.number().abs_diff(b.number()) >= least;
        let calendar = Props { months, min: dec(limits.0), max: dec(limits.1), unavailable: Some(&is_taken), ..Props::default() };
        let p = RangeProps { calendar, across, can_end: Some(EndRule(&rule)) };
        let mut c = at(&p, 10);
        let mut value = None;
        for (op, n) in ops {
            let date = dec(n);
            let keys = [Key::NextDay, Key::PrevDay, Key::NextWeek, Key::PrevWeek, Key::NextMonth, Key::PrevMonth, Key::NextYear, Key::WeekEnd];
            c.sync(&p, value);
            let done = match op {
                0..=2 => c.key(&p, keys[n.rem_euclid(8) as usize]),
                3 | 4 => c.key(&p, Key::Choose),
                5 => c.press(&p, date),
                6 => { c.down(&p, date); None }
                7 | 8 => { c.over(&p, date); None }
                9 => c.up(&p),
                10 => c.leave(&p),
                11 => { c.turn(&p, n % 3); None }
                12 => { c.go(&p, date); None }
                _ => { if n % 2 == 0 { c.lost() } else { c.give_up(); } None }
            };
            if let Some(r) = done {
                prop_assert!(r.start() <= r.end() && p.calendar.can_choose(r.start()) && p.calendar.can_choose(r.end()), "{}", r);
                prop_assert!(r.days() > least, "{}", r);
                prop_assert!(across || !(0..r.days()).any(|i| is_taken(r.start().plus_days(i as i32))), "{}", r);
                prop_assert!(c.began().is_none() && !c.is_pressed());
                value = Some(r);
            }
            let (now, first) = (c.calendar().current(), c.calendar().month(0));
            prop_assert!(p.calendar.in_range(now));
            prop_assert!(first <= now && now <= c.calendar().month(months - 1).last_of_month());
        }
    }
}
