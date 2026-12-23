//! Property tests for numeric ranges, thumbs and locale numbers (0017). Whatever the input —
//! huge, tiny, negative, NaN, infinite, swapped — results stay finite, inside the range, on the
//! step grid, and in order; parse(format(x)) gives x back.

use bisque_core::number::{self, Separators};
use bisque_core::range::{Range, Thumbs};
use proptest::prelude::*;

/// 2000 cases by default; `PROPTEST_CASES=100000` searches harder.
fn cases() -> u32 {
    std::env::var("PROPTEST_CASES").ok().and_then(|v| v.parse().ok()).unwrap_or(2000)
}

fn any_f64() -> impl Strategy<Value = f64> {
    prop_oneof![-1e6..1e6f64, -10.0..10.0f64, Just(f64::NAN), Just(f64::INFINITY), Just(f64::NEG_INFINITY), Just(0.0), Just(-0.0), Just(1e300), Just(-1e-300),]
}

fn steps() -> impl Strategy<Value = Option<f64>> {
    prop_oneof![
        Just(None),
        Just(Some(1.0)),
        Just(Some(0.1)),
        Just(Some(0.25)),
        Just(Some(0.01)),
        Just(Some(5.0)),
        Just(Some(3.0)),
        Just(Some(1e-6)),
        Just(Some(0.0)),
        Just(Some(-2.0)),
        Just(Some(f64::NAN)),
    ]
}

fn on_grid(r: &Range, v: f64) -> bool {
    match r.step {
        None => true,
        Some(s) => {
            let n = (v - r.min) / s;
            (n - n.round()).abs() < 1e-6 * n.abs().max(1.0) || v == r.max || v == r.min
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: cases(), ..ProptestConfig::default() })]

    #[test]
    fn snap_is_finite_inside_on_the_grid_and_idempotent(a in any_f64(), b in any_f64(), step in steps(), v in any_f64()) {
        let r = Range::new(a, b, step);
        prop_assert!(r.min.is_finite() && r.max.is_finite() && r.min <= r.max);
        let s = r.snap(v);
        prop_assert!(s.is_finite());
        prop_assert!(s >= r.min && s <= r.max, "{s} outside {r:?}");
        prop_assert!(on_grid(&r, s), "{s} off the grid of {r:?}");
        prop_assert_eq!(r.snap(s), s);
    }

    #[test]
    fn a_step_up_never_goes_down_and_never_skips_a_value(min in -100.0..100.0f64, span in 0.0..200.0f64, step in steps(), v in -400.0..400.0f64) {
        let r = Range::new(min, min + span, step);
        let start = r.snap(v);
        let up = r.add_steps(start, 1.0);
        let down = r.add_steps(start, -1.0);
        prop_assert!(up >= start && down <= start);
        let k = r.key_step();
        // Float noise scales with the values, not the step.
        let noise = 1e-12 * start.abs().max(r.max.abs()).max(1.0);
        prop_assert!(up - start <= k + noise, "jumped {} with step {k}", up - start);
        prop_assert!(start - down <= k + noise);
        // Up then down comes back whenever up moved a whole step.
        if (up - start - k).abs() <= noise {
            prop_assert!((r.add_steps(up, -1.0) - start).abs() <= noise);
        }
    }

    #[test]
    fn page_is_whole_steps_and_at_least_one(min in -1e4..1e4f64, span in 0.0..1e4f64, step in steps()) {
        let r = Range::new(min, min + span, step);
        let p = r.page();
        let k = r.key_step();
        prop_assert!(p >= k);
        prop_assert!(((p / k) - (p / k).round()).abs() < 1e-6);
    }

    #[test]
    fn fraction_round_trips(min in -1e3..1e3f64, span in 0.001..1e3f64, f in 0.0..=1.0f64) {
        let r = Range::new(min, min + span, None);
        let v = r.at_fraction(f);
        prop_assert!((r.fraction(v) - f).abs() < 1e-9);
    }

    #[test]
    fn thumbs_stay_ordered_apart_and_inside(
        start in prop::collection::vec(-50.0..150.0f64, 1..5),
        moves in prop::collection::vec((0usize..5, -50.0..150.0f64), 0..30),
        gap in 0u32..4,
        step in prop_oneof![Just(Some(1.0)), Just(Some(5.0)), Just(Some(0.5))],
    ) {
        let t = Thumbs { range: Range::new(0.0, 100.0, step), gap: f64::from(gap) };
        let mut v = start.clone();
        t.normalize(&mut v);
        let g = f64::from(gap) * t.range.key_step();
        let fits = (v.len() as f64 - 1.0) * g <= 100.0;
        let check = |v: &[f64]| -> Result<(), TestCaseError> {
            for w in v.windows(2) {
                prop_assert!(w[0] <= w[1], "out of order {v:?}");
                if fits {
                    prop_assert!(w[1] - w[0] >= g - 1e-9, "gap broken {v:?}");
                }
            }
            for x in v {
                prop_assert!(*x >= 0.0 && *x <= 100.0);
            }
            Ok(())
        };
        check(&v)?;
        for (i, to) in moves {
            let i = i % v.len();
            let before = v.clone();
            let changed = t.set(&mut v, i, to);
            prop_assert_eq!(changed, before != v);
            for (j, (a, b)) in before.iter().zip(&v).enumerate() {
                if j != i {
                    prop_assert_eq!(a, b, "set moved another thumb");
                }
            }
            check(&v)?;
        }
    }

    #[test]
    fn closest_thumb_is_closest(v in prop::collection::vec(0.0..100.0f64, 1..6), at in 0.0..100.0f64) {
        let mut v = v;
        v.sort_by(f64::total_cmp);
        let t = Thumbs { range: Range::new(0.0, 100.0, None), gap: 0.0 };
        let i = t.closest(&v, at).unwrap();
        let best = v.iter().map(|x| (x - at).abs()).fold(f64::INFINITY, f64::min);
        prop_assert_eq!((v[i] - at).abs(), best);
    }

    #[test]
    fn format_then_parse_gives_the_number_back(
        whole in -1_000_000_000i64..1_000_000_000,
        frac in 0u32..10_000,
        digits in 0u32..5,
        grouping: bool,
        tag in prop::sample::select(vec!["en-US", "de-DE", "fr-FR", "de-CH", "ru", "en-ZA", "es-MX", "pt-BR", "ja", "ar"]),
    ) {
        let s = Separators::of(tag);
        let v = number::format(whole as f64 + f64::from(frac) / 10_000.0 * whole.signum().max(1) as f64, s, Some(digits), grouping);
        let parsed = number::parse(&v, s, false);
        prop_assert!(parsed.is_some(), "{tag}: {v:?} didn't parse");
        let back = number::format(parsed.unwrap(), s, Some(digits), grouping);
        prop_assert_eq!(back, v);
    }

    #[test]
    fn parse_never_panics_and_is_finite(text in "\\PC{0,24}", tag in prop::sample::select(vec!["en", "de", "fr", "de-CH"])) {
        if let Some(v) = number::parse(&text, Separators::of(tag), true) {
            prop_assert!(v.is_finite());
        }
        let _ = number::is_partial(&text, Separators::of(tag), true);
    }

    #[test]
    fn whatever_parses_was_a_valid_partial(text in "[-+0-9.,% ]{0,12}", tag in prop::sample::select(vec!["en", "de"])) {
        let s = Separators::of(tag);
        if number::parse(&text, s, true).is_some() && !text.trim().contains(' ') {
            prop_assert!(number::is_partial(text.trim(), s, true), "{text:?} parses but was refused while typing");
        }
    }
}

mod numberfield {
    use super::cases;
    use bisque_core::number::Separators;
    use bisque_core::numberfield::{commit, text, Bounds, Commit};
    use proptest::prelude::*;

    fn opt() -> impl Strategy<Value = Option<f64>> {
        prop_oneof![Just(None), (-1e5..1e5f64).prop_map(Some), Just(Some(0.0)), Just(Some(f64::NAN))]
    }

    fn step() -> impl Strategy<Value = Option<f64>> {
        prop_oneof![Just(None), Just(Some(1.0)), Just(Some(0.1)), Just(Some(0.25)), Just(Some(5.0)), Just(Some(0.001)), Just(Some(-3.0))]
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: cases(), ..ProptestConfig::default() })]

        #[test]
        fn snap_is_inside_and_idempotent(min in opt(), max in opt(), step in step(), v in -2e5..2e5f64) {
            let b = Bounds::new(min, max, step);
            let s = b.snap(v).unwrap();
            prop_assert!(b.min.is_none_or(|m| s >= m) && b.max.is_none_or(|m| s <= m), "{s} outside {b:?}");
            prop_assert_eq!(b.snap(s), Some(s));
        }

        #[test]
        fn committing_the_shown_text_gives_the_value_back(min in opt(), max in opt(), step in step(), v in -2e5..2e5f64, grouping: bool, percent: bool,
            any in prop::option::of(0..6u32),             tag in prop::sample::select(vec!["en", "de", "fr", "de-CH", "ru"])) {
            // Any number, rounded to some decimals; or on the steps.
            let b = Bounds { any: any.is_some(), digits: any.map(|d| d + 2), ..Bounds::new(min, max, step) };
            let s = Separators::of(tag);
            let value = b.snap(v).unwrap();
            let shown = text(Some(value), s, &b, grouping, percent);
            let back = commit(&shown, s, &b, percent);
            if any.is_none() {
                prop_assert_eq!(back, Commit::Value(value), "{} shown as {:?}", value, shown);
            }
            // A limit may have more decimals than are shown.
            let Commit::Value(back) = back else { panic!("{shown:?} is no number") };
            prop_assert_eq!(text(Some(back), s, &b, grouping, percent), shown);
        }

        #[test]
        fn a_step_moves_at_most_one_step_the_right_way(min in opt(), max in opt(), step in step(), v in prop::option::of(-2e5..2e5f64), up: bool) {
            let b = Bounds::new(min, max, step);
            let start = v.and_then(|v| b.snap(v));
            let n = if up { 1.0 } else { -1.0 };
            let to = b.step_by(start, n).unwrap();
            if let Some(s) = start {
                let noise = 1e-9 * s.abs().max(1.0);
                if up { prop_assert!(to >= s && to - s <= b.step + noise) } else { prop_assert!(to <= s && s - to <= b.step + noise) }
                prop_assert_eq!(b.can_step(start, up), to != s);
            }
            prop_assert_eq!(b.snap(to), Some(to));
        }
    }
}
