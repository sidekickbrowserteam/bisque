use super::*;
use proptest::prelude::*;

fn d(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

/// Every locale of CLDR 48, also in the way other software writes its tag.
#[test]
fn cldr_every_locale_has_its_pattern() {
    let mut locales = 0;
    for line in include_str!("cldr.txt").lines().filter(|l| !l.starts_with('#')) {
        let (pattern, tags) = line.split_once('|').unwrap();
        for tag in tags.split(' ') {
            assert_eq!(DatePattern::of(tag), DatePattern::new(pattern).unwrap(), "{tag}");
            assert_eq!(DatePattern::of(&tag.to_uppercase().replace('-', "_")), DatePattern::of(tag), "{tag}");
            locales += 1;
        }
    }
    assert_eq!(locales, 766);
    for (pattern, _) in PATTERNS {
        assert!(DatePattern::new(pattern).is_some(), "{pattern}");
    }
}

#[test]
fn tags_that_cldr_has_no_file_for() {
    let of = |tag| DatePattern::of(tag).format(d(2026, 2, 3));
    assert_eq!(of(""), "2026-02-03");
    assert_eq!(of("tlh"), "2026-02-03", "the root of CLDR is ISO 8601");
    assert_eq!(of("en-CN"), "2/3/2026", "its language's");
    assert_eq!(of("en-GB-u-ca-buddhist"), "03/02/2026");
    assert_eq!(of("de-x-us"), "03.02.2026");
    assert_eq!(of("iw"), "3.2.2026", "Hebrew's old tag");
    assert_eq!(of("uz-AF"), DatePattern::of("uz-Arab-AF").format(d(2026, 2, 3)), "a region that says which script it is");
    assert_ne!(of("uz-AF"), of("uz"));
}

/// By the bidirectional algorithm, `3.2.2026` is one number and goes from left to right in any text;
/// CLDR has marks in the Arabic pattern, and only there, that make it go the other way.
#[test]
fn cldr_only_arabic_dates_go_from_right_to_left() {
    for (tag, rtl) in [("ar", true), ("ar-EG", true), ("he", false), ("fa", false), ("ur-PK", false), ("en", false), ("tlh", false)] {
        assert_eq!(DatePattern::of(tag).is_rtl(), rtl, "{tag}");
    }
    assert_eq!(DatePattern::of("ar").iter().map(|(_, after)| after).collect::<Vec<_>>(), ["/", "/", ""], "the marks aren't drawn");
    assert!(!DatePattern::new("d/M/y").unwrap().is_rtl());
}

#[test]
fn an_app_can_write_its_own() {
    let p = DatePattern::new("y年M月d日").unwrap();
    assert_eq!((p.parts(), p.format(d(2026, 2, 3))), (DatePart::ALL, "2026年2月3日".to_owned()));
    assert_eq!(p.leading_zeros(true).format(d(2026, 2, 3)), "2026年02月03日");
    assert_eq!(DatePattern::of("de").leading_zeros(false).format(d(2026, 2, 3)), "3.2.2026");
    assert_eq!(p.iter().map(|(_, after)| after).collect::<Vec<_>>(), ["年", "月", "日"]);
    for wrong in ["", "d", "d/M", "d/M/d", "d/M/y/d", "/d/M/y", "d1M1y", "d٣M/y", "EEE d/M/y", "dd de MM, y"] {
        assert_eq!(DatePattern::new(wrong), None, "{wrong}");
    }
    assert_eq!(DatePattern::new("dMy").unwrap().format(d(2026, 2, 3)), "322026", "ugly, but it is one");
}

#[test]
fn dates_are_read_in_iso_8601_and_in_the_locales_order() {
    let (us, de, jp) = (DatePattern::of("en-US"), DatePattern::of("de"), DatePattern::of("ja"));
    let day = Some(d(2026, 2, 3));
    for p in [us, de, jp, DatePattern::new("y/d/M").unwrap()] {
        for text in ["2026-02-03", " 2026-02-03\n", "20260203", "2026-02-03T10:20:30Z", "2026-02-03 23:59"] {
            assert_eq!(p.parse(text), day, "{text}");
        }
    }
    for text in ["2/3/2026", "02/03/2026", "2.3.2026", "2 3 2026", "2-3-2026", "2026/2/3", "2026年2月3日"] {
        assert_eq!(us.parse(text), day, "{text}");
    }
    assert_eq!(de.parse("3.2.2026"), day);
    assert_eq!(de.parse("2/3/2026"), Some(d(2026, 3, 2)), "the field's own order, whatever the separator");
    assert_eq!(DatePattern::of("ar-EG").parse("\u{200F}٣\u{200F}/٢\u{200F}/٢٠٢٦"), day, "as CLDR writes it");
    assert_eq!(DatePattern::of("bg").parse("3.02.2026 г."), day);
    assert_eq!(DatePattern::new("y/d/M").unwrap().parse("2026/3/2"), day);
}

#[test]
fn what_is_no_date_is_not_guessed_at() {
    let us = DatePattern::of("en-US");
    let wrong = [
        "",
        " ",
        "2",
        "2/3",
        "2/3/26",
        "2/3/02026",
        "2/3/2026/4",
        "2/30/2026",
        "13/1/2026",
        "0/1/2026",
        "2026-02-29",
        "2026-13-01",
        "20260230",
        "202602031",
        "Feb 3 2026",
        "3 February 2026",
        "-2026-02-03",
        "2026-02-0312",
        "2//2026",
        "3.02.2026 г.",
        "99999999999999999999",
        "é2/3/2026",
        "２０２６",
        "2026-02-0é",
    ];
    for text in wrong {
        assert_eq!(us.parse(text), None, "{text:?}");
    }
    assert_eq!(DatePattern::of("ja").parse("2/3/2026"), None, "the year is first there");
}

#[test]
fn the_pattern_knows_its_parts() {
    let de = DatePattern::of("de");
    assert_eq!([DatePart::Day, DatePart::Month, DatePart::Year].map(|p| de.index(p)), [0, 1, 2]);
    assert_eq!((de.number(DatePart::Day, 5), de.number(DatePart::Year, 5)), ("05".to_owned(), "5".to_owned()));
    assert!(de.is_separator('.') && de.is_separator('/') && !de.is_separator('g') && !de.is_separator('+'));
    assert!(DatePattern::of("bg").is_separator('г'));
    for part in DatePart::ALL {
        assert_eq!(part.max().to_string().len(), part.digits());
        assert_eq!(u32::from(part.of(Date::MAX)), u32::from(part.max()));
    }
}

proptest! {
    #[test]
    fn what_is_written_is_read_again(n in 0..=Date::MAX.number(), at in 0..PATTERNS.len()) {
        let date = Date::from_number(n).unwrap();
        let pattern = DatePattern::new(PATTERNS[at].0).unwrap();
        prop_assert_eq!(pattern.parse(&pattern.format(date)), Some(date));
        prop_assert_eq!(pattern.parse(&date.to_string()), Some(date));
    }

    #[test]
    fn any_text_is_read_or_refused(text in "[0-9/. \\-T年г\u{200f}٣a]{0,24}", any in ".{0,12}", at in 0..PATTERNS.len()) {
        let pattern = DatePattern::new(PATTERNS[at].0).unwrap();
        pattern.parse(&text);
        pattern.parse(&any);
        DatePattern::new(&any);
        DatePattern::of(&any);
    }
}
