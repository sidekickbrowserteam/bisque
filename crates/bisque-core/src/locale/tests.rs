use super::*;
use Plural::*;

#[test]
fn react_aria_is_rtl_languages() {
    for tag in ["ar", "ar-EG", "AR", "ar_SA", "ar-001", "he", "he-IL", "fa-IR", "ur", "yi", "ps", "dv", "ug", "sd", "ckb", "ks", "syr", "nqo", "pnb", "mzn"] {
        assert_eq!(Direction::of(tag), Direction::Rtl, "{tag}");
    }
    for tag in ["en", "en-US", "de", "ja", "zh-Hant-TW", "sr-Cyrl", "es-419", "hi", "ru", "tr", "", "-", "zz", "x-private"] {
        assert_eq!(Direction::of(tag), Direction::Ltr, "{tag}");
    }
}

#[test]
fn an_explicit_script_decides() {
    // Intl.Locale(...).maximize().script, as browsers and React Aria's main path see it.
    for (tag, rtl) in [
        ("ku-Arab", true),
        ("az-Arab", true),
        ("pa-Arab", true),
        ("ff-Adlm", true),
        ("ms-Arab", true),
        ("ar-Latn", false),
        ("he-Latn", false),
        ("sd-Deva", false),
        ("az-Latn-IR", false),
        ("uz-Latn-AF", false),
    ] {
        assert_eq!(Direction::of(tag).is_rtl(), rtl, "{tag}");
    }
}

#[test]
fn cldr_likely_scripts_for_language_and_region() {
    for (tag, rtl) in [
        ("ku", false), // CLDR: ku-Latn-TR (React Aria's fallback list says RTL; browsers say LTR)
        ("pa", false),
        ("pa-PK", true),
        ("uz", false),
        ("uz-AF", true),
        ("az", false),
        ("az-IR", true),
        ("sd-IN", false),
        ("ha", false),
        ("ha-SD", true),
        ("iw", true),
        ("ji", true),
    ] {
        assert_eq!(Direction::of(tag).is_rtl(), rtl, "{tag}");
    }
}

#[test]
fn extensions_and_private_use_are_ignored() {
    assert_eq!(Direction::of("ar-u-nu-latn"), Direction::Rtl);
    assert_eq!(Direction::of("en-u-ca-islamic"), Direction::Ltr);
    assert_eq!(Direction::of("en-x-arab"), Direction::Ltr, "private use isn't a script");
}

#[test]
fn apg_rtl_arrows_flip_along_a_row_only() {
    use Arrow::*;
    for (arrow, axis, dir, want) in [
        (Right, Axis::X, Direction::Ltr, Some(Step::Forward)),
        (Left, Axis::X, Direction::Ltr, Some(Step::Backward)),
        (Right, Axis::X, Direction::Rtl, Some(Step::Backward)),
        (Left, Axis::X, Direction::Rtl, Some(Step::Forward)),
        (Down, Axis::Y, Direction::Rtl, Some(Step::Forward)),
        (Up, Axis::Y, Direction::Rtl, Some(Step::Backward)),
        (Up, Axis::X, Direction::Ltr, None),
        (Left, Axis::Y, Direction::Rtl, None),
    ] {
        assert_eq!(arrow_step(arrow, axis, dir), want, "{arrow:?} {axis:?} {dir:?}");
    }
    assert_eq!((inline_end(Direction::Ltr), inline_start(Direction::Ltr)), (Right, Left));
    assert_eq!((inline_end(Direction::Rtl), inline_start(Direction::Rtl)), (Left, Right));
}

fn check(tag: &str, cases: &[(Plural, &[u64])]) {
    for (want, ns) in cases {
        for n in *ns {
            assert_eq!(plural(tag, *n), *want, "{tag} {n}");
        }
    }
}

// Samples from the CLDR 44 plural rules tables (unicode.org/cldr/charts/44/supplemental/language_plural_rules.html).

#[test]
fn cldr_english_and_the_default() {
    check("en", &[(One, &[1]), (Other, &[0, 2, 5, 11, 21, 100])]);
    check("de-AT", &[(One, &[1]), (Other, &[0, 2])]);
    check("qq", &[(One, &[1]), (Other, &[0, 2])]);
}

#[test]
fn cldr_romance() {
    check("fr", &[(One, &[0, 1]), (Other, &[2, 17, 100, 1_000_001]), (Many, &[1_000_000, 2_000_000])]);
    check("pt", &[(One, &[0, 1]), (Other, &[2, 100]), (Many, &[1_000_000])]);
    check("pt-BR", &[(One, &[0, 1]), (Other, &[2])]);
    check("pt-PT", &[(One, &[1]), (Other, &[0, 2]), (Many, &[1_000_000])]);
    check("es", &[(One, &[1]), (Other, &[0, 2]), (Many, &[1_000_000])]);
    check("it", &[(One, &[1]), (Other, &[0, 2])]);
    check("ro", &[(One, &[1]), (Few, &[0, 2, 16, 19, 101, 119]), (Other, &[20, 35, 100, 120])]);
}

#[test]
fn cldr_slavic_and_baltic() {
    check("ru", &[(One, &[1, 21, 31, 101, 1001]), (Few, &[2, 3, 4, 22, 24, 102]), (Many, &[0, 5, 11, 12, 13, 14, 19, 20, 100, 111, 112])]);
    check("uk", &[(One, &[1, 21]), (Few, &[2, 23]), (Many, &[0, 11, 25])]);
    check("pl", &[(One, &[1]), (Few, &[2, 3, 4, 22, 23, 24, 32]), (Many, &[0, 5, 11, 12, 14, 21, 112, 1000])]);
    check("cs", &[(One, &[1]), (Few, &[2, 3, 4]), (Other, &[0, 5, 22])]);
    check("hr", &[(One, &[1, 21]), (Few, &[2, 22]), (Other, &[0, 5, 11, 12])]);
    check("lt", &[(One, &[1, 21, 31]), (Few, &[2, 9, 22]), (Other, &[0, 10, 11, 19, 20, 30])]);
    check("lv", &[(Zero, &[0, 10, 11, 19, 20, 30, 100]), (One, &[1, 21, 31, 101]), (Other, &[2, 9, 22])]);
    check("sl", &[(One, &[1, 101, 201]), (Two, &[2, 102]), (Few, &[3, 4, 103]), (Other, &[0, 5, 100])]);
}

#[test]
fn cldr_semitic_celtic_and_others() {
    check("ar", &[(Zero, &[0]), (One, &[1]), (Two, &[2]), (Few, &[3, 10, 103, 110]), (Many, &[11, 26, 99, 111]), (Other, &[100, 101, 102, 200])]);
    check("he", &[(One, &[1]), (Two, &[2]), (Other, &[0, 3, 10, 20])]);
    check("ga", &[(One, &[1]), (Two, &[2]), (Few, &[3, 6]), (Many, &[7, 10]), (Other, &[0, 11])]);
    check("cy", &[(Zero, &[0]), (One, &[1]), (Two, &[2]), (Few, &[3]), (Many, &[6]), (Other, &[4, 5, 7, 100])]);
    check("hi", &[(One, &[0, 1]), (Other, &[2])]);
    check("ja", &[(Other, &[0, 1, 2, 100])]);
    check("zh-Hant", &[(Other, &[1])]);
}

#[test]
fn react_aria_english_messages() {
    assert_eq!(Message::OptionCount(0).text(&English), "No results.");
    assert_eq!(Message::OptionCount(1).text(&English), "1 option available.");
    assert_eq!(Message::OptionCount(6).text(&English), "6 options available.");
}

#[test]
fn an_override_changes_only_what_it_overrides() {
    struct Terse;
    impl Strings for Terse {
        fn no_results(&self) -> Cow<'_, str> {
            "Nothing.".into()
        }
    }
    assert_eq!(Message::OptionCount(0).text(&Terse), "Nothing.");
    assert_eq!(Message::OptionCount(2).text(&Terse), "2 options available.");
    assert_eq!(Terse.show_suggestions(), "Show suggestions");
}
