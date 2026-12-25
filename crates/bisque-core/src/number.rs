//! Locale-aware numbers for number fields and value text: parsing what people type, checking
//! partial input while they type, and formatting (React Aria `NumberParser` /
//! `@internationalized/number`, reduced to decimal numbers).
//!
//! Separators come from the language tag. Parsing is lenient where it's safe: grouping
//! separators anywhere are ignored, Unicode minus signs and Arabic, Persian, Devanagari, Bengali,
//! Han and full-width digits are accepted, and in comma-decimal locales a lone `.` with other than three digits after it is
//! read as the decimal point (people type `1.5` on any keyboard).

use std::borrow::Cow;

/// A locale's decimal and grouping separators, and where its percent sign goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Separators {
    /// The decimal point.
    pub decimal: char,
    /// The thousands separator.
    pub group: char,
    /// What a percentage has before and after its number: "25%", "25 %", "%25".
    pub percent: (&'static str, &'static str),
}

impl Separators {
    /// The separators for a BCP 47 tag (language and region), as the Unicode locale data (CLDR)
    /// has them.
    pub fn of(tag: &str) -> Self {
        let lower = tag.to_ascii_lowercase();
        let mut parts = lower.split(['-', '_']);
        let lang = parts.next().unwrap_or("");
        let digits = |p: &str| p.len() == 3 && p.bytes().all(|b| b.is_ascii_digit());
        let region = parts.find(|p| p.len() == 2 || digits(p)).unwrap_or("");
        let percent = match (lang, region) {
            ("de", "ch" | "li") | ("fr", "ch") => ("", "%"),
            // Spanish outside Spain.
            ("es", r) if !matches!(r, "" | "es") => ("", "%"),
            ("ku" | "tr", _) => ("%", ""),
            ("eu", _) => ("%\u{A0}", ""),
            ("oc", _) => ("", "\u{202F}%"),
            (
                "be" | "br" | "ca" | "ce" | "cs" | "cv" | "da" | "de" | "dz" | "es" | "fi" | "fo" | "fr" | "gl" | "hr" | "kl" | "lb" | "lt" | "mk" | "nb"
                | "nn" | "no" | "qu" | "rn" | "ro" | "ru" | "se" | "sk" | "sl" | "sv" | "tk" | "tt",
                _,
            ) => ("", "\u{A0}%"),
            _ => ("", "%"),
        };
        let comma = |group| Self { decimal: ',', group, percent };
        let dot = |group| Self { decimal: '.', group, percent };
        match (lang, region) {
            ("de", "ch" | "li") | ("it", "ch") => dot('’'),
            ("fr", "ch") => comma('\u{202F}'),
            ("en", "za") | ("fr", "ca") | ("de", "at") | ("es", "cr") | ("pt", "pt" | "ao" | "ch" | "lu" | "mo") => comma('\u{A0}'),
            ("es", "mx" | "us" | "pe" | "419" | "do" | "gt" | "hn" | "ni" | "pa" | "pr" | "sv" | "br" | "cu" | "bz") => dot(','),
            ("fr" | "eo" | "rm", _) => comma('\u{202F}'),
            (
                "az" | "bs" | "ca" | "da" | "de" | "el" | "es" | "eu" | "fo" | "fy" | "gl" | "hr" | "id" | "is" | "it" | "ku" | "lb" | "lo" | "mk" | "nl"
                | "pt" | "ro" | "sl" | "sr" | "su" | "tr" | "vi",
                _,
            ) => comma('.'),
            (
                "af" | "be" | "bg" | "br" | "cs" | "et" | "fi" | "hu" | "hy" | "ka" | "kk" | "ky" | "lt" | "lv" | "nb" | "nn" | "no" | "oc" | "pl" | "ru"
                | "se" | "sk" | "sq" | "sv" | "tg" | "tk" | "tt" | "uk" | "uz",
                _,
            ) => comma('\u{A0}'),
            _ => dot(','),
        }
    }
}

/// The zeros of the numeral systems that are read (each has its ten digits in a row):
/// Arabic, Persian, Devanagari, Bengali, Gurmukhi, Gujarati, Odia, Tamil, Telugu, Kannada,
/// Malayalam, Thai, Lao, Tibetan, Burmese, Khmer, full-width.
const ZEROS: [u32; 17] =
    [0x0660, 0x06F0, 0x0966, 0x09E6, 0x0A66, 0x0AE6, 0x0B66, 0x0BE6, 0x0C66, 0x0CE6, 0x0D66, 0x0E50, 0x0ED0, 0x0F20, 0x1040, 0x17E0, 0xFF10];
const HAN: [char; 10] = ['〇', '一', '二', '三', '四', '五', '六', '七', '八', '九'];

fn normalize_char(c: char, s: Separators) -> Option<char> {
    let digit = |d: u32| char::from_digit(d, 10);
    match c {
        '\u{2212}' | '\u{2010}'..='\u{2015}' | '\u{FE63}' | '\u{FF0D}' => Some('-'),
        '\u{FE62}' | '\u{FF0B}' => Some('+'),
        '\u{066A}' | '\u{FE6A}' | '\u{FF05}' => Some('%'),
        '\u{066B}' => Some(s.decimal),
        '\u{066C}' => Some(s.group),
        '\u{FF0C}' => Some(','),
        '\u{FF0E}' => Some('.'),
        '零' => Some('0'),
        // Marks that only say which way text runs.
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' => None,
        _ => {
            let zero = ZEROS.iter().find(|&&z| (z..z + 10).contains(&(c as u32)));
            let han = || HAN.iter().position(|&h| h == c).and_then(|d| digit(d as u32));
            zero.and_then(|z| digit(c as u32 - z)).or_else(han).or(Some(c))
        }
    }
}

/// The digit that `c` is, in any of the scripts that are read.
pub(crate) fn digit(c: char) -> Option<u8> {
    let ascii = normalize_char(c, Separators { decimal: '.', group: ',', percent: ("", "%") });
    ascii.and_then(|c| c.to_digit(10)).map(|d| d as u8)
}

/// `text` with ASCII digits, signs and percent signs, and this locale's separators.
fn normalize(text: &str, s: Separators) -> String {
    text.chars().filter_map(|c| normalize_char(c, s)).collect()
}

/// `text` (normalized) without the percent sign before or after it, and whether it had one.
fn without_percent(text: &str) -> (Cow<'_, str>, bool) {
    if let Some(t) = text.strip_suffix('%').or_else(|| text.strip_prefix('%')) {
        return (t.trim().into(), true);
    }
    // After the sign: "-%25" (Turkish).
    let signed = ['-', '+'].iter().find_map(|&s| Some((s, text.strip_prefix(s)?.trim_start().strip_prefix('%')?)));
    signed.map_or((text.into(), false), |(s, t)| (format!("{s}{}", t.trim()).into(), true))
}

/// Is there a percent sign, of any script, in `text`?
pub fn has_percent(text: &str) -> bool {
    text.contains(['%', '\u{066A}', '\u{FE6A}', '\u{FF05}'])
}

fn is_group(c: char, s: Separators) -> bool {
    c == s.group || matches!(c, ' ' | '\u{A0}' | '\u{202F}' | '\'' | '’') && s.decimal != c
}

/// Parse `text` as a number in this locale. `None` for anything that isn't one (an empty
/// field, `-`, `1.2.3`, letters). With `percent` it is in hundredths, with or without a `%`.
pub fn parse(text: &str, s: Separators, percent: bool) -> Option<f64> {
    let text = normalize(text, s);
    let (text, _) = without_percent(text.trim());
    let text = text.as_ref();
    if text.is_empty() {
        return None;
    }
    let (decimal, other) = effective_decimal(text, s);
    let mut out = String::new();
    let mut seen_decimal = false;
    for (i, c) in text.chars().enumerate() {
        match c {
            '0'..='9' => out.push(c),
            '-' | '+' if i == 0 => out.push(c),
            c if c == decimal && !seen_decimal => {
                seen_decimal = true;
                out.push('.');
            }
            ' ' | '\u{A0}' | '\u{202F}' => {}
            // Nothing groups digits after the decimal point.
            c if c != decimal && !seen_decimal && (is_group(c, s) || c == s.group || other == Some(c)) => {}
            _ => return None,
        }
    }
    if !out.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let v: f64 = out.parse().ok()?;
    let v = if percent { v / 100.0 } else { v };
    v.is_finite().then_some(v)
}

/// The decimal point used in `text`, and what else separates digits there besides the locale's
/// own signs. It is the locale's, except: of `,` and `.` in one number the last is the decimal point
/// ("1,234.56" pasted into a German field), and a lone `.` in a comma-decimal locale is one,
/// unless it can only mean thousands ("1.500", but not "0.500" or "1234.500").
fn effective_decimal(text: &str, s: Separators) -> (char, Option<char>) {
    if let (Some(comma), Some(dot)) = (text.rfind(','), text.rfind('.')) {
        let (last, other) = if comma > dot { (',', '.') } else { ('.', ',') };
        let between = text.rsplit(last).nth(1).and_then(|t| t.rsplit(other).next()).unwrap_or("");
        // "1.5," in an English field is no 15: another locale's number has whole thousands.
        if last == s.decimal || between.chars().filter(char::is_ascii_digit).count() == 3 {
            return (last, Some(other));
        }
        return (s.decimal, None);
    }
    if s.decimal == ',' && text.matches('.').count() == 1 {
        let digits = |t: &str| t.chars().filter(char::is_ascii_digit).count();
        let (before, after) = text.split_once('.').unwrap_or((text, ""));
        let thousands = digits(after) == 3 && (1..=3).contains(&digits(before)) && before.trim_start_matches(['-', '+']) != "0";
        if !thousands {
            return ('.', None);
        }
    }
    (s.decimal, None)
}

/// Whether `text` could still become a number while typing (React Aria
/// `isValidPartialNumber`): empty, a sign, a decimal point alone, digits with separators.
/// `allow_negative` is false when the minimum is ≥ 0.
pub fn is_partial(text: &str, s: Separators, allow_negative: bool) -> bool {
    let text = normalize(text, s);
    let (text, _) = without_percent(&text);
    let mut decimals = 0;
    for (i, c) in text.chars().enumerate() {
        match c {
            '0'..='9' => {}
            '-' if i == 0 && allow_negative => {}
            '+' if i == 0 => {}
            c if c == s.decimal || c == '.' => {
                decimals += 1;
                if decimals > 1 && s.decimal == '.' && !text.contains(',') {
                    return false;
                }
            }
            c if is_group(c, s) || c == s.group => {}
            _ => return false,
        }
    }
    true
}

/// `value` in hundredths as this locale writes a percentage (0.25 is "25%", "25 %", "%25"), like
/// [`format()`].
pub fn format_percent(value: f64, s: Separators, fraction_digits: Option<u32>, grouping: bool) -> String {
    let number = format(value * 100.0, s, fraction_digits, grouping);
    let (sign, number) = number.strip_prefix('-').map_or(("", number.as_str()), |n| ("-", n));
    if number.is_empty() {
        return String::new();
    }
    format!("{sign}{}{number}{}", s.percent.0, s.percent.1)
}

/// Format `value` with `fraction_digits` decimals (`None`: as many as needed, up to 12) and
/// grouping, in this locale.
pub fn format(value: f64, s: Separators, fraction_digits: Option<u32>, grouping: bool) -> String {
    if !value.is_finite() {
        return String::new();
    }
    let digits = fraction_digits.unwrap_or_else(|| crate::range::decimals(value));
    let text = format!("{:.*}", digits as usize, value.abs());
    let (int, frac) = text.split_once('.').unwrap_or((&text, ""));
    let mut out = String::new();
    if value < 0.0 && text.chars().any(|c| c.is_ascii_digit() && c != '0') {
        out.push('-');
    }
    let n = int.len();
    for (i, c) in int.chars().enumerate() {
        if grouping && i > 0 && (n - i) % 3 == 0 {
            out.push(s.group);
        }
        out.push(c);
    }
    if !frac.is_empty() {
        out.push(s.decimal);
        out.push_str(frac);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const EN: Separators = Separators { decimal: '.', group: ',', percent: ("", "%") };
    const DE: Separators = Separators { decimal: ',', group: '.', percent: ("", "\u{A0}%") };

    #[test]
    fn separators_by_locale() {
        assert_eq!(Separators::of("en-US"), EN);
        assert_eq!(Separators::of("de-DE"), DE);
        assert_eq!(Separators::of("fr").decimal, ',');
        assert_eq!(Separators::of("de-CH"), Separators { decimal: '.', group: '’', percent: ("", "%") });
        assert_eq!(Separators::of("ar").decimal, '.');
    }

    #[test]
    fn percentages_are_written_as_the_locale_does_and_read_back() {
        // As `Intl.NumberFormat` has them (React Aria, Base UI format with it).
        for (tag, text) in [
            ("en", "-1,250.5%"),
            ("de-DE", "-1.250,5\u{A0}%"),
            ("de-CH", "-1’250.5%"),
            ("fr", "-1\u{202F}250,5\u{A0}%"),
            ("es", "-1.250,5\u{A0}%"),
            ("es-MX", "-1,250.5%"),
            ("es-419", "-1,250.5%"),
            ("es-AR", "-1.250,5%"),
            ("tr-TR", "-%1.250,5"),
            ("eu", "-%\u{A0}1.250,5"),
            ("sv", "-1\u{A0}250,5\u{A0}%"),
            ("ja", "-1,250.5%"),
            ("pt-PT", "-1\u{A0}250,5%"),
            ("pt-BR", "-1.250,5%"),
        ] {
            let s = Separators::of(tag);
            assert_eq!(format_percent(-12.505, s, Some(1), true), text, "{tag}");
            assert_eq!(parse(text, s, true), Some(-12.505), "{tag}");
            assert!(is_partial(text, s, true), "{tag}");
        }
        assert_eq!(format_percent(f64::NAN, EN, Some(0), true), "");
        assert_eq!(format_percent(-0.001, EN, Some(0), true), "0%");
    }

    #[test]
    fn parse_in_each_locale() {
        assert_eq!(parse("1,234.5", EN, false), Some(1234.5));
        assert_eq!(parse("1.234,5", DE, false), Some(1234.5));
        assert_eq!(parse("1.5", DE, false), Some(1.5), "a lone dot that isn't grouping");
        assert_eq!(parse("1.500", DE, false), Some(1500.0), "a lone dot before three digits groups");
        assert_eq!(parse("−3", EN, false), Some(-3.0), "Unicode minus");
        assert_eq!(parse("１２", EN, false), Some(12.0), "full-width digits");
        assert_eq!(parse("  7 ", EN, false), Some(7.0));
        assert_eq!(parse("50%", EN, true), Some(0.5));
        assert_eq!(parse(".5", EN, false), Some(0.5));
    }

    #[test]
    fn parse_rejects_non_numbers() {
        for t in ["", "-", ".", "1.2.3", "abc", "1-2", "1e5", "--1", "NaN", "inf"] {
            assert_eq!(parse(t, EN, false), None, "{t:?}");
        }
    }

    #[test]
    fn partial_input_while_typing() {
        for t in ["", "-", "1.", ".", "1,2", "-0.0"] {
            assert!(is_partial(t, EN, true), "{t:?}");
        }
        assert!(!is_partial("-", EN, false), "no minus when min ≥ 0");
        assert!(!is_partial("1a", EN, true));
        assert!(!is_partial("1..2", EN, true));
        assert!(is_partial("1,5", DE, true));
    }

    #[test]
    fn format_with_grouping_and_decimals() {
        assert_eq!(format(1234567.891, EN, Some(2), true), "1,234,567.89");
        assert_eq!(format(1234.5, DE, None, true), "1.234,5");
        assert_eq!(format(-0.001, EN, Some(1), false), "0.0", "no -0");
        assert_eq!(format(-12.0, EN, None, true), "-12");
        assert_eq!(format(f64::NAN, EN, None, true), "");
    }

    #[test]
    fn format_and_parse_round_trip() {
        for tag in ["en", "de", "fr", "de-CH", "ru", "en-ZA"] {
            let s = Separators::of(tag);
            for v in [0.0, 1.5, -1234.25, 1_000_000.0, 0.125] {
                assert_eq!(parse(&format(v, s, None, true), s, false), Some(v), "{tag} {v}");
            }
        }
    }

    #[test]
    fn base_ui_digits_of_other_scripts() {
        for (text, expected) in [
            ("١٢٣٤٥٦٧٨٩٠", 1_234_567_890.0),
            ("۱۲۳۴۵۶۷۸۹۰", 1_234_567_890.0),
            ("१२३४५६७८९०", 1_234_567_890.0),
            ("১২৩৪৫৬৭৮৯০", 1_234_567_890.0),
            ("１２３４５６７８９０", 1_234_567_890.0),
            ("一二三四五六七八九〇", 1_234_567_890.0),
            ("一零", 10.0),
            ("۱۲٬۳۴۵٫۶۷", 12_345.67),
            ("１，２３４．５", 1234.5),
            ("−۵", -5.0),
            ("＋5", 5.0),
            ("\u{200E}-\u{200E}5\u{200F}", -5.0),
        ] {
            assert_eq!(parse(text, EN, false), Some(expected), "{text}");
            assert!(is_partial(text, EN, true), "{text}");
        }
        assert_eq!(parse("۱٬۲۳۴٫۵", DE, false), Some(1234.5), "Arabic separators mean the same everywhere");
        assert_eq!(parse("一十", EN, false), None, "ten is not a digit");
    }

    #[test]
    fn base_ui_the_digits_of_every_script_that_is_read() {
        for zero in ZEROS {
            let text: String = (1..=10).map(|d| char::from_u32(zero + d % 10).unwrap()).collect();
            assert_eq!(parse(&text, EN, false), Some(1_234_567_890.0), "{text}");
        }
        assert_eq!(parse("१२๓", EN, false), Some(123.0));
    }

    #[test]
    fn base_ui_a_lone_dot_in_a_comma_locale() {
        for (text, expected) in [
            ("1.5", 1.5),
            ("-1.05", -1.05),
            ("0.125", 0.125),
            ("-0.125", -0.125),
            ("1.2345", 1.2345),
            ("1234.567", 1234.567),
            (".125", 0.125),
            ("12.345", 12_345.0),
            ("-1.500", -1500.0),
            ("1.234.567", 1_234_567.0),
            ("12.345,67", 12_345.67),
        ] {
            assert_eq!(parse(text, DE, false), Some(expected), "{text}");
        }
    }

    #[test]
    fn base_ui_percents_are_hundredths_with_or_without_the_sign() {
        for text in ["50%", "50 %", "50\u{A0}%", "%50", "50", "۵۰٪", "50％"] {
            assert_eq!(parse(text, EN, true), Some(0.5), "{text}");
        }
        assert_eq!(parse("-12.5%", EN, true), Some(-0.125));
        assert_eq!(parse("50%", EN, false), Some(50.0));
        assert!(has_percent("۵۰٪") && !has_percent("50"));
    }

    #[test]
    fn base_ui_of_two_kinds_of_separators_the_last_is_the_decimal_point() {
        let fr = Separators::of("fr");
        for s in [EN, DE, fr] {
            for (text, expected) in
                [("1,234.56", 1234.56), ("1.234,56", 1234.56), ("1,234,567.8", 1_234_567.8), ("1.234.567,8", 1_234_567.8), ("100,000.", 100_000.0)]
            {
                assert_eq!(parse(text, s, false), Some(expected), "{text} {s:?}");
                assert!(is_partial(text, s, true), "{text} {s:?}");
            }
            for text in ["1.234,567,890", "1,234.567.890"] {
                assert_eq!(parse(text, s, false), None, "{text} {s:?}");
            }
        }
        assert_eq!(parse("1.5,", EN, false), None);
        assert_eq!(parse("1,23.5", EN, false), Some(123.5), "a digit was deleted: its own signs may stand anywhere");
        assert_eq!(parse("1.23,5", fr, false), Some(123.5), "the dot groups, though French uses a space");
        assert_eq!(parse("1'234’567.5", Separators::of("de-CH"), false), Some(1_234_567.5));
        assert_eq!(parse("1 234 567,5", fr, false), Some(1_234_567.5));
    }

    #[test]
    fn base_ui_what_is_not_a_number() {
        for text in ["(5)", "5-", "--5", "∞", "Infinity", "1e999", "+", "%", "  ", "$5", "1%2"] {
            assert_eq!(parse(text, EN, false), None, "{text}");
        }
    }
}
