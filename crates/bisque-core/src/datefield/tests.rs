use super::*;
use proptest::prelude::*;
use DatePart::{Day, Month, Year};

fn d(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

fn props(tag: &'static str) -> Props<'static> {
    Props { pattern: DatePattern::of(tag), placeholder: d(2026, 12, 24), editable: true }
}

/// With the focus on `part`.
fn on(part: DatePart, value: Option<Date>) -> DateField {
    let mut f = DateField::new(value);
    f.focus(Some(part));
    f
}

fn shown(f: &DateField) -> [Option<u16>; 3] {
    DatePart::ALL.map(|p| f.part(p))
}

/// React Aria: "should support using the arrow keys / page up and down / home and end".
#[test]
fn react_aria_keys_step_and_wrap() {
    let p = props("en-US");
    let start = d(2019, 2, 3);
    let cases = [
        (Month, start, Key::Up, d(2019, 3, 3)),
        (Month, start, Key::Down, d(2019, 1, 3)),
        (Month, d(2019, 12, 3), Key::Up, d(2019, 1, 3)),
        (Month, d(2019, 1, 3), Key::Down, d(2019, 12, 3)),
        (Month, d(2019, 1, 3), Key::PageUp, d(2019, 3, 3)),
        (Month, d(2019, 1, 3), Key::PageDown, d(2019, 11, 3)),
        (Month, d(2019, 2, 3), Key::PageDown, d(2019, 12, 3)),
        (Month, d(2019, 6, 3), Key::Last, d(2019, 12, 3)),
        (Month, d(2019, 6, 3), Key::First, d(2019, 1, 3)),
        (Day, start, Key::Up, d(2019, 2, 4)),
        (Day, start, Key::Down, d(2019, 2, 2)),
        (Day, d(2019, 8, 31), Key::Up, d(2019, 8, 1)),
        (Day, d(2019, 8, 1), Key::Down, d(2019, 8, 31)),
        (Day, start, Key::PageUp, d(2019, 2, 10)),
        (Day, start, Key::PageDown, d(2019, 2, 27)),
        (Day, d(2019, 8, 5), Key::Last, d(2019, 8, 31)),
        (Day, d(2019, 8, 5), Key::First, d(2019, 8, 1)),
        (Year, start, Key::Up, d(2020, 2, 3)),
        (Year, start, Key::Down, d(2018, 2, 3)),
        (Year, start, Key::PageUp, d(2020, 2, 3)),
        (Year, start, Key::PageDown, d(2015, 2, 3)),
        (Year, d(2020, 2, 3), Key::PageUp, d(2025, 2, 3)),
        (Year, d(2020, 2, 3), Key::PageDown, d(2015, 2, 3)),
        // No years before 1 here, so it goes round.
        (Year, d(1, 2, 3), Key::Down, d(9999, 2, 3)),
        (Year, d(9999, 2, 3), Key::Up, d(1, 2, 3)),
        (Year, d(3, 2, 3), Key::PageDown, d(9999, 2, 3)),
        (Year, d(9997, 2, 3), Key::PageUp, d(1, 2, 3)),
    ];
    for (part, value, key, to) in cases {
        let mut f = on(part, Some(value));
        f.key(&p, key);
        assert_eq!((f.value(), f.settled(), f.current()), (Some(to), Some(to), Some(part)), "{part:?} of {value} {key:?}");
    }
}

/// React Aria: "should use arrow keys to modify placeholder"; Zag: "ArrowUp value starts from the
/// placeholder date".
#[test]
fn react_aria_an_empty_part_starts_at_the_placeholder() {
    let p = props("en-US");
    for key in [Key::Up, Key::Down, Key::PageUp, Key::PageDown] {
        let mut f = on(Month, None);
        f.key(&p, key);
        assert_eq!((shown(&f), f.value()), ([None, Some(12), None], None), "{key:?}");
        f.key(&p, Key::Next);
        f.key(&p, key);
        f.key(&p, Key::Next);
        f.key(&p, key);
        assert_eq!(f.value(), Some(p.placeholder), "{key:?}");
    }
    let mut f = on(Day, None);
    f.key(&p, Key::Last);
    assert_eq!(f.part(Day), Some(31));
}

/// React Aria `testInput`: the digits, what they give, and whether it goes on.
#[test]
fn react_aria_digits_go_in_and_on() {
    let start = d(2019, 2, 3);
    let cases = [
        (Month, "1", d(2019, 1, 3), Month),
        (Month, "01", d(2019, 1, 3), Day),
        (Month, "12", d(2019, 12, 3), Day),
        (Month, "4", d(2019, 4, 3), Day),
        (Month, "13", d(2019, 3, 3), Day),
        (Day, "1", d(2019, 2, 1), Day),
        (Day, "01", d(2019, 2, 1), Year),
        (Day, "12", d(2019, 2, 12), Year),
        (Day, "4", d(2019, 2, 4), Year),
        (Day, "35", d(2019, 2, 5), Year),
        (Year, "1993", d(1993, 2, 3), Year),
        (Year, "٢٠٢٤", d(2024, 2, 3), Year),
        (Year, "２０２４", d(2024, 2, 3), Year),
        (Month, "1231", d(2019, 12, 31), Year),
        (Month, "12312030", d(2030, 12, 31), Year),
        (Year, "19932", d(2, 2, 3), Year),
    ];
    for (part, text, to, at) in cases {
        let (p, mut f) = (props("en-US"), on(part, Some(start)));
        assert!(f.text(&p, text));
        assert_eq!((f.value(), f.current()), (Some(to), Some(at)), "{text} into {part:?}");
    }
}

/// React Aria: each digit of the year is a value ("should enter a date to modify placeholder"). What the
/// date was before the typing is still there for a calendar and for limits.
#[test]
fn react_aria_a_year_half_typed_is_the_value_but_not_settled() {
    let (p, start) = (props("en-US"), d(2019, 4, 5));
    let mut f = on(Year, Some(start));
    for (digit, year) in [("2", 2), ("0", 20), ("2", 202)] {
        f.text(&p, digit);
        assert_eq!((f.value(), f.settled(), f.is_editing(), f.is_typing()), (Some(d(year, 4, 5)), Some(start), true, true), "{year}");
    }
    f.text(&p, "6");
    let to = Some(d(2026, 4, 5));
    assert_eq!((f.value(), f.settled(), f.is_editing()), (to, to, false));
    // Left halfway it is what it says.
    f.text(&p, "20");
    f.focus(Some(Day));
    assert_eq!((f.value(), f.settled(), f.is_editing()), (Some(d(20, 4, 5)), Some(d(20, 4, 5)), false));
}

/// React Aria: "should allow entering invalid dates, and constrain on blur", both of them.
#[test]
fn react_aria_february_30_waits_until_the_field_is_left() {
    let (p, start) = (props("en-US"), d(2026, 2, 28));
    let mut f = on(Day, Some(start));
    f.key(&p, Key::Up);
    f.key(&p, Key::Up);
    assert_eq!((shown(&f), f.value(), f.settled(), f.is_editing()), ([Some(2026), Some(2), Some(30)], Some(start), Some(start), true));
    assert!(f.leave());
    assert_eq!((shown(&f), f.value(), f.is_editing()), ([Some(2026), Some(2), Some(28)], Some(start), false));
    assert!(!f.leave());

    let mut f = on(Month, None);
    f.text(&p, "02312026");
    assert_eq!((shown(&f), f.value()), ([Some(2026), Some(2), Some(31)], None));
    assert!(f.leave());
    assert_eq!((f.value(), f.settled(), f.current()), (Some(start), Some(start), None));

    let mut f = on(Month, Some(d(2028, 1, 31)));
    f.text(&p, "2");
    assert_eq!(f.value(), Some(d(2028, 1, 31)), "still the one there was");
    f.leave();
    assert_eq!(f.value(), Some(d(2028, 2, 29)), "a leap year");
}

/// React Aria `testIgnored`.
#[test]
fn react_aria_a_zero_is_shown_and_becomes_one() {
    let (p, start) = (props("en-US"), d(2019, 2, 3));
    for (part, text) in [(Month, "0"), (Month, "00"), (Day, "0"), (Day, "00"), (Year, "0"), (Year, "0000")] {
        let mut f = on(part, Some(start));
        f.text(&p, text);
        assert_eq!((f.part(part), f.value()), (Some(0), Some(start)), "{part:?} {text}");
        assert!(f.leave());
        assert_eq!((f.part(part), f.is_editing()), (Some(1), false), "{part:?} {text}");
    }
    // Without a date around it, it is nothing.
    let mut f = on(Month, None);
    f.text(&p, "0");
    assert!(f.leave());
    assert_eq!((shown(&f), f.is_incomplete()), ([None; 3], false));
    for (key, to) in [(Key::Up, 1), (Key::Down, 12)] {
        let mut f = on(Month, None);
        f.text(&p, "0");
        f.key(&p, key);
        assert_eq!(f.part(Month), Some(to), "{key:?}");
    }
}

/// React Aria: backspace in each part; "should focus previous segment when backspacing on an empty date
/// segment". Zag: "Backspace removes last character (12 -> 1)".
#[test]
fn react_aria_backspace_takes_a_digit_then_goes_back() {
    let (p, start) = (props("en-US"), d(2024, 12, 31));
    let mut f = on(Year, Some(start));
    f.key(&p, Key::Backspace);
    assert_eq!((f.value(), f.settled()), (Some(d(202, 12, 31)), Some(start)));
    for _ in 0..3 {
        f.key(&p, Key::Backspace);
    }
    assert_eq!((shown(&f), f.current()), ([None, Some(12), Some(31)], Some(Year)));
    assert_eq!((f.value(), f.settled(), f.is_incomplete()), (None, Some(start), true), "no date, but it isn't over");
    f.key(&p, Key::Backspace);
    assert_eq!(f.current(), Some(Day));
    for _ in 0..3 {
        f.key(&p, Key::Backspace);
    }
    assert_eq!(f.current(), Some(Month));
    for _ in 0..3 {
        f.key(&p, Key::Backspace);
    }
    assert_eq!((shown(&f), f.current()), ([None; 3], Some(Month)), "it stays on the first one");
    assert_eq!((f.settled(), f.is_editing()), (None, false), "all of it gone is an answer");
}

#[test]
fn after_backspace_typing_goes_on_where_it_was() {
    let (p, start) = (props("en-US"), d(2024, 12, 31));
    let mut f = on(Year, Some(start));
    f.key(&p, Key::Backspace);
    f.text(&p, "6");
    assert_eq!((f.value(), f.is_typing()), (Some(d(2026, 12, 31)), false));
    let mut f = on(Month, Some(start));
    f.key(&p, Key::Backspace);
    f.text(&p, "1");
    assert_eq!((f.value(), f.current()), (Some(start), Some(Day)), "November 31: not January, which nobody meant");
    assert_eq!((f.part(Month), f.leave(), f.value()), (Some(11), true, Some(d(2024, 11, 30))));
}

/// Someone empties the month and types another one: a calendar next to the field keeps its place.
#[test]
fn retyping_a_part_keeps_the_settled_date_until_it_is_done() {
    let (p, start) = (props("en-US"), d(2026, 2, 3));
    let mut f = on(Month, Some(start));
    f.key(&p, Key::Backspace);
    assert_eq!((f.value(), f.settled(), f.is_editing()), (None, Some(start), true));
    f.text(&p, "1");
    assert_eq!((f.value(), f.settled(), f.is_editing()), (Some(d(2026, 1, 3)), Some(start), true), "it could be 12");
    f.text(&p, "2");
    assert_eq!((f.value(), f.settled(), f.is_editing()), (Some(d(2026, 12, 3)), Some(d(2026, 12, 3)), false));
    // The day now, and left empty: that is no date.
    f.key(&p, Key::Backspace);
    assert_eq!((f.value(), f.settled()), (None, Some(d(2026, 12, 3))));
    f.leave();
    assert_eq!((f.value(), f.settled(), f.is_incomplete()), (None, None, true));
}

#[test]
fn a_part_left_empty_is_no_date() {
    let p = props("en-US");
    let mut f = on(Day, Some(d(2026, 2, 3)));
    f.key(&p, Key::Backspace);
    assert!(!f.leave());
    assert_eq!((shown(&f), f.value(), f.settled(), f.is_incomplete()), ([Some(2026), Some(2), None], None, None, true));
}

#[test]
fn a_separator_goes_on_only_after_a_digit() {
    let p = props("en-US");
    for text in ["1/2/2026", "01/02/2026", "1-2-2026", "1.2.2026", "1 2 2026", "/1//2 / 2026/"] {
        let mut f = on(Month, None);
        assert!(f.text(&p, text));
        assert_eq!(f.value(), Some(d(2026, 1, 2)), "{text}");
    }
    let mut f = on(Month, None);
    assert!(!f.text(&p, "/a+é"), "nothing of it was used");
    assert_eq!((shown(&f), f.current()), ([None; 3], Some(Month)));
    let mut f = on(Year, Some(d(2026, 1, 2)));
    f.text(&p, "20/");
    assert_eq!((f.is_typing(), f.settled(), f.current()), (false, Some(d(20, 1, 2)), Some(Year)));
}

#[test]
fn the_parts_go_in_the_order_of_the_pattern() {
    for (tag, order) in [("en-US", [Month, Day, Year]), ("de", [Day, Month, Year]), ("ja", [Year, Month, Day]), ("ar", [Day, Month, Year])] {
        let (p, mut f) = (props(tag), on(order[0], None));
        assert!(!f.go(&p, -1));
        for part in order {
            assert_eq!(f.current(), Some(part), "{tag}");
            f.key(&p, Key::Next);
        }
        assert!(!f.go(&p, 1));
        assert_eq!(f.current(), Some(order[2]), "{tag}");
        f.key(&p, Key::Previous);
        assert_eq!(f.current(), Some(order[1]), "{tag}");
    }
}

#[test]
fn typing_starts_anew_on_another_part_and_after_a_step() {
    let (p, mut f) = (props("en-US"), on(Month, None));
    f.text(&p, "1");
    f.key(&p, Key::Next);
    f.key(&p, Key::Previous);
    f.text(&p, "1");
    assert_eq!((f.part(Month), f.current()), (Some(1), Some(Month)));
    f.key(&p, Key::Up);
    f.text(&p, "1");
    assert_eq!((f.part(Month), f.current()), (Some(1), Some(Month)));
}

#[test]
fn a_date_is_pasted_whole_and_digits_into_the_part() {
    let p = props("en-US");
    for text in ["2026-02-03", "2/3/2026"] {
        let mut f = on(Day, Some(d(2000, 1, 1)));
        f.text(&p, "1");
        assert!(f.paste(&p, text));
        assert_eq!((f.value(), f.settled(), f.current(), f.is_typing()), (Some(d(2026, 2, 3)), Some(d(2026, 2, 3)), Some(Day), false));
    }
    let mut f = on(Day, Some(d(2000, 1, 1)));
    f.text(&p, "1");
    assert!(f.paste(&p, " 24 "));
    assert_eq!((f.value(), f.current()), (Some(d(2000, 1, 24)), Some(Year)));
    f.focus(Some(Day));
    for text in ["2/30/2026", "", "240", "hello", "2 4", "x1"] {
        let before = f.clone();
        assert!(!f.paste(&p, text), "{text}");
        assert_eq!(f, before, "{text}");
    }
    f.clear(&p);
    assert_eq!((shown(&f), f.value(), f.settled()), ([None; 3], None, None));
}

#[test]
fn react_aria_read_only_changes_nothing_but_can_be_gone_through() {
    let (mut p, start) = (props("en-US"), Some(d(2019, 2, 3)));
    p.editable = false;
    let mut f = on(Month, start);
    for key in [Key::Up, Key::Down, Key::PageUp, Key::PageDown, Key::First, Key::Last, Key::Backspace] {
        f.key(&p, key);
    }
    assert!(!f.text(&p, "4") && !f.paste(&p, "2026-02-03"));
    f.clear(&p);
    f.set(&p, Month, 5);
    assert_eq!((f.value(), f.current()), (start, Some(Month)));
    f.key(&p, Key::Next);
    assert_eq!(f.current(), Some(Day));
    let mut f = on(Day, None);
    f.key(&p, Key::Backspace);
    assert_eq!(f.current(), Some(Month));
}

#[test]
fn a_value_from_the_app_is_shown_and_its_own_isnt_taken_for_one() {
    let p = props("en-US");
    let mut f = on(Day, Some(d(2026, 2, 28)));
    f.key(&p, Key::Up);
    f.sync(f.value());
    assert_eq!(f.part(Day), Some(29), "still what was typed");
    f.sync(Some(d(2030, 5, 6)));
    assert_eq!((shown(&f), f.settled(), f.current()), ([Some(2030), Some(5), Some(6)], Some(d(2030, 5, 6)), Some(Day)));
    f.sync(None);
    assert_eq!(shown(&f), [None; 3]);
}

#[test]
fn a_number_from_outside_is_made_to_fit() {
    let (p, mut f) = (props("en-US"), DateField::new(Some(d(2026, 2, 3))));
    f.set(&p, Month, 99);
    f.set(&p, Year, 0);
    assert_eq!(f.value(), Some(d(1, 12, 3)));
}

#[derive(Clone, Debug)]
enum Op {
    Key(usize),
    Text(String),
    Focus(usize),
    Leave,
    Sync(Option<i32>),
    Step(usize, i32),
    Paste(String),
    Editable(bool),
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        4 => (0usize..9).prop_map(Op::Key),
        4 => "[0-9/a]{1,9}".prop_map(Op::Text),
        1 => (0usize..3).prop_map(Op::Focus),
        1 => Just(Op::Leave),
        1 => prop::option::of(0..=Date::MAX.number()).prop_map(Op::Sync),
        1 => (0usize..3, any::<i16>()).prop_map(|(p, by)| Op::Step(p, i32::from(by))),
        1 => "[0-9]{1,4}[-/][0-9]{1,2}[-/][0-9]{1,4}".prop_map(Op::Paste),
        1 => any::<bool>().prop_map(Op::Editable),
    ]
}

proptest! {
    /// Whatever happens: no part is out of its range, the value is what is shown whenever that is a date,
    /// a date that is settled is one that was whole, and out of the field it is at rest.
    #[test]
    fn any_input_leaves_a_field_that_makes_sense(ops in prop::collection::vec(op(), 0..60), tag in prop::sample::select(vec!["en-US", "de", "ja", "hu"])) {
        let mut p = props(tag);
        let mut f = on(p.pattern.parts()[0], None);
        let all = [Key::Next, Key::Previous, Key::Up, Key::Down, Key::PageUp, Key::PageDown, Key::First, Key::Last, Key::Backspace];
        for o in ops {
            let before = f.clone();
            let (left, was_left) = (matches!(o, Op::Leave), matches!(o, Op::Leave | Op::Editable(_)));
            match o {
                Op::Key(k) => f.key(&p, all[k]),
                Op::Text(t) => _ = f.text(&p, &t),
                Op::Focus(i) => f.focus(Some(DatePart::ALL[i])),
                Op::Leave => _ = f.leave(),
                Op::Sync(n) => f.sync(n.and_then(Date::from_number)),
                Op::Step(i, by) => f.step(&p, DatePart::ALL[i], by),
                Op::Paste(t) => _ = f.paste(&p, &t),
                Op::Editable(on) => {
                    p.editable = on;
                    f.leave();
                    f.focus(Some(Day));
                }
            }
            for part in DatePart::ALL {
                prop_assert!(f.part(part).is_none_or(|n| n <= part.max()), "{:?}", f);
            }
            let date = match shown(&f) {
                [Some(y), Some(m), Some(d)] => Date::new(i32::from(y), m as u8, d as u8),
                _ => None,
            };
            if date.is_some() || shown(&f).contains(&None) {
                prop_assert_eq!(f.value(), date);
            }
            if f.is_editing() {
                prop_assert!(was_left || f.settled() == before.settled() || f.settled().is_some(), "{:?}", f);
            } else {
                prop_assert_eq!(f.settled(), f.value());
            }
            if left {
                prop_assert_eq!((f.settled(), f.is_typing()), (f.value(), false));
                prop_assert!(!f.is_editing() || f.is_incomplete());
                let rest = f.clone();
                prop_assert!(!f.leave());
                prop_assert_eq!(&rest, &f);
            }
        }
    }
}
