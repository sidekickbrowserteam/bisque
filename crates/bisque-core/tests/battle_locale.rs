//! Property tests for the locale basics: direction from any tag, RTL arrow mirroring, CLDR plural
//! periodicity and category sets. See `spec/test-matrix.md` (L rows).

use bisque_core::locale::{arrow_step, inline_end, inline_start, plural, Arrow, Direction, Plural, Step};
use bisque_core::Axis;
use proptest::prelude::*;
use std::time::Instant;

fn tag() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        "[a-zA-Z]{2,3}([-_][a-zA-Z]{4})?([-_]([a-zA-Z]{2}|[0-9]{3}))?([-_]u[-_][a-z]{2}[-_][a-z]{3,8})?",
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 4000, ..ProptestConfig::default() })]

    #[test]
    fn direction_never_panics_and_ignores_case_and_separators(t in tag()) {
        let d = Direction::of(&t);
        prop_assert_eq!(Direction::of(&t.to_uppercase()), d);
        prop_assert_eq!(Direction::of(&t.replace('_', "-")), d);
    }

    #[test]
    fn unicode_extensions_never_change_the_direction(lang in "(ar|he|fa|en|de|ja|ur|ku|pa)", ext in "[a-z]{2}-[a-z]{3,8}") {
        prop_assert_eq!(Direction::of(&format!("{lang}-u-{ext}")), Direction::of(&lang));
    }

    #[test]
    fn an_rtl_script_makes_any_language_rtl(lang in "[a-z]{2,3}", script in "(Arab|Hebr|Thaa|Syrc|Nkoo|Adlm)", region in "([A-Z]{2})?") {
        let t = if region.is_empty() { format!("{lang}-{script}") } else { format!("{lang}-{script}-{region}") };
        prop_assert_eq!(Direction::of(&t), Direction::Rtl);
    }

    #[test]
    fn a_ltr_script_makes_any_language_ltr(lang in "[a-z]{2,3}", script in "(Latn|Cyrl|Deva|Hans|Grek)", region in "([A-Z]{2})?") {
        let t = if region.is_empty() { format!("{lang}-{script}") } else { format!("{lang}-{script}-{region}") };
        prop_assert_eq!(Direction::of(&t), Direction::Ltr);
    }

    #[test]
    fn plural_never_panics_and_english_is_one_only_for_one(t in tag(), n in any::<u64>()) {
        let _ = plural(&t, n);
        prop_assert_eq!(plural("en", n) == Plural::One, n == 1);
    }

    #[test]
    fn cldr_rules_repeat_every_hundred(n in 100u64..u64::MAX / 2) {
        // Rules that look only at n % 10 and n % 100 (for n ≥ 100) give the same answer for n and
        // for n % 100 + 100.
        for lang in ["ru", "uk", "be", "pl", "hr", "sr", "lt", "lv", "ar", "sl", "ro"] {
            prop_assert_eq!(plural(lang, n), plural(lang, n % 100 + 100), "{} {}", lang, n);
        }
    }

    #[test]
    fn categories_stay_in_each_languages_set(n in any::<u64>()) {
        use Plural::*;
        let sets: [(&str, &[Plural]); 12] = [
            ("en", &[One, Other]),
            ("ja", &[Other]),
            ("fr", &[One, Many, Other]),
            ("ru", &[One, Few, Many]),
            ("pl", &[One, Few, Many]),
            ("cs", &[One, Few, Other]),
            ("ar", &[Zero, One, Two, Few, Many, Other]),
            ("he", &[One, Two, Other]),
            ("lv", &[Zero, One, Other]),
            ("cy", &[Zero, One, Two, Few, Many, Other]),
            ("ga", &[One, Two, Few, Many, Other]),
            ("sl", &[One, Two, Few, Other]),
        ];
        for (lang, set) in sets {
            prop_assert!(set.contains(&plural(lang, n)), "{} {} -> {:?}", lang, n, plural(lang, n));
        }
    }
}

#[test]
fn rtl_mirrors_ltr_exactly_along_rows_and_never_along_columns() {
    let arrows = [Arrow::Up, Arrow::Down, Arrow::Left, Arrow::Right];
    let mirror = |a| match a {
        Arrow::Left => Arrow::Right,
        Arrow::Right => Arrow::Left,
        a => a,
    };
    for a in arrows {
        assert_eq!(arrow_step(a, Axis::X, Direction::Rtl), arrow_step(mirror(a), Axis::X, Direction::Ltr), "{a:?}");
        assert_eq!(arrow_step(a, Axis::Y, Direction::Rtl), arrow_step(a, Axis::Y, Direction::Ltr), "{a:?}");
    }
    // Each axis has exactly one forward and one backward key, in both directions.
    for axis in [Axis::X, Axis::Y] {
        for dir in [Direction::Ltr, Direction::Rtl] {
            let steps: Vec<_> = arrows.iter().filter_map(|a| arrow_step(*a, axis, dir)).collect();
            assert_eq!(steps.len(), 2);
            assert!(steps.contains(&Step::Forward) && steps.contains(&Step::Backward));
        }
    }
    for dir in [Direction::Ltr, Direction::Rtl] {
        assert_eq!(arrow_step(inline_end(dir), Axis::X, dir), Some(Step::Forward), "inline end is forward along a row");
        assert_eq!(arrow_step(inline_start(dir), Axis::X, dir), Some(Step::Backward));
    }
}

#[test]
fn locale_lookups_are_cheap() {
    let tags = ["en-US", "ar-EG", "zh-Hant-TW", "pa-PK", "sr-Latn-RS", "he", "az-Arab-IR", "de-CH-u-nu-latn"];
    let n = 200_000;
    let start = Instant::now();
    let mut rtl = 0;
    for i in 0..n {
        rtl += Direction::of(tags[i % tags.len()]).is_rtl() as usize;
        rtl += (plural(tags[i % tags.len()], i as u64) == Plural::Other) as usize;
    }
    let per = start.elapsed() / n as u32;
    eprintln!("direction + plural: {per:?} per lookup pair ({rtl})");
    assert!(per.as_micros() < 2, "{per:?} (measured ~150 ns)");
}
