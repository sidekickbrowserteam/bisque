//! Locale basics: writing direction, arrow keys in right-to-left layouts, plural categories,
//! and the user-visible strings components say or show ([`Strings`]).
//!
//! - **Direction** ([`Direction::of`]) from a BCP 47 tag, the way a browser's
//!   `Intl.Locale(tag).maximize()` sees it (React Aria `isRTL`, Zag `isRTL`): an explicit script
//!   decides; otherwise the language's likely script (CLDR likely subtags), including the few
//!   language + region pairs written in Arabic script (`pa-PK`, `az-IR`, ...).
//! - **Arrows** ([`arrow_step`]): along a horizontal row, Right is "next" in left-to-right
//!   layouts and "previous" in right-to-left ones (React Aria `ListKeyboardDelegate`, APG
//!   "Developing a keyboard interface: RTL"). Up/Down never flip. Home/End are logical already.
//!   [`inline_end`] is the arrow that goes "in" (opens a submenu, expands a tree item).
//! - **Plurals** ([`plural`]): CLDR cardinal categories for whole numbers, for the languages
//!   most apps ship, so a [`Strings`] implementation can say "1 option" / "2 options" right.
//! - **Weeks** ([`first_day_of_week`]): the day a calendar's weeks start with (CLDR week data).

use crate::date::{Date, DateRange, Weekday};
use crate::datepattern::DatePart;
use crate::geometry::Axis;
use std::borrow::Cow;

/// Writing direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Left to right.
    #[default]
    Ltr,
    /// Right to left (Arabic, Hebrew, Persian, Urdu, ...).
    Rtl,
}

/// Scripts written right to left (Unicode script codes; React Aria's list plus Zag's `Avst`,
/// `Armi`, and `Phnx`).
const RTL_SCRIPTS: [&str; 13] = ["arab", "syrc", "samr", "mand", "thaa", "mend", "nkoo", "adlm", "rohg", "hebr", "avst", "armi", "phnx"];

/// Languages whose likely script (CLDR) is right to left. React Aria's fallback list minus `ku`
/// (CLDR: Latin, so a browser says LTR), plus `ks`, `syr`, `lrc`, `prs`, `azb`, `sdh`, `bal`,
/// `bgn`, `luz`, and the legacy tags `iw` (Hebrew) and `ji` (Yiddish).
const RTL_LANGS: [&str; 29] = [
    "ae", "ar", "arc", "bcc", "bqi", "ckb", "dv", "fa", "glk", "he", "mzn", "nqo", "pnb", "ps", "sd", "ug", "ur", "yi", "ks", "syr", "lrc", "prs", "azb",
    "sdh", "bal", "bgn", "luz", "iw", "ji",
];

/// Language + region pairs whose likely script is Arabic (CLDR likely subtags).
const RTL_LANG_REGIONS: [(&str, &str); 9] =
    [("pa", "pk"), ("uz", "af"), ("az", "ir"), ("ha", "sd"), ("ha", "cm"), ("tg", "pk"), ("ky", "cn"), ("kk", "cn"), ("ms", "cc")];

/// Language + region pairs whose likely script is *not* the language's default RTL one.
const LTR_LANG_REGIONS: [(&str, &str); 1] = [("sd", "in")];

/// A subtag, lowercased into a fixed buffer (no allocation). Longer than 8 bytes: empty.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Sub {
    buf: [u8; 8],
    len: u8,
}

impl Sub {
    fn new(s: &str) -> Self {
        let mut buf = [0u8; 8];
        if s.len() > 8 || !s.is_ascii() {
            return Self::default();
        }
        for (d, c) in buf.iter_mut().zip(s.bytes()) {
            *d = c.to_ascii_lowercase();
        }
        Self { buf, len: s.len() as u8 }
    }

    pub(crate) fn as_str(&self) -> &str {
        // Only ASCII is ever stored.
        std::str::from_utf8(&self.buf[..self.len as usize]).unwrap_or("")
    }
}

/// The parts of a BCP 47 tag we need: language, script, region (lowercase).
pub(crate) fn subtags(tag: &str) -> (Sub, Option<Sub>, Option<Sub>) {
    let mut parts = tag.split(['-', '_']).filter(|p| !p.is_empty());
    let lang = Sub::new(parts.next().unwrap_or(""));
    let (mut script, mut region) = (None, None);
    for p in parts {
        if p.len() == 1 {
            break; // extensions (-u-, -t-) and private use (-x-)
        }
        if script.is_none() && region.is_none() && p.len() == 4 && p.bytes().all(|c| c.is_ascii_alphabetic()) {
            script = Some(Sub::new(p));
        } else if region.is_none() && ((p.len() == 2 && p.bytes().all(|c| c.is_ascii_alphabetic())) || (p.len() == 3 && p.bytes().all(|c| c.is_ascii_digit())))
        {
            region = Some(Sub::new(p));
        }
    }
    (lang, script, region)
}

impl Direction {
    /// The direction of a BCP 47 locale tag (`"ar-EG"`, `"he"`, `"az-Arab"`, `"en_US"`). Case and
    /// `_` vs `-` don't matter; anything unknown is left to right.
    pub fn of(tag: &str) -> Self {
        let (lang, script, region) = subtags(tag);
        let lang = lang.as_str();
        let rtl = match (script, region) {
            (Some(script), _) => RTL_SCRIPTS.contains(&script.as_str()),
            (None, Some(region)) if RTL_LANG_REGIONS.iter().any(|(l, r)| *l == lang && *r == region.as_str()) => true,
            (None, Some(region)) if LTR_LANG_REGIONS.iter().any(|(l, r)| *l == lang && *r == region.as_str()) => false,
            (None, _) => RTL_LANGS.contains(&lang),
        };
        if rtl {
            Direction::Rtl
        } else {
            Direction::Ltr
        }
    }

    /// Right to left?
    pub fn is_rtl(self) -> bool {
        self == Direction::Rtl
    }
}

/// An arrow key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Arrow {
    /// ↑
    Up,
    /// ↓
    Down,
    /// ←
    Left,
    /// →
    Right,
}

/// A logical move: toward the end of the items, or back toward the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Step {
    /// To the next item.
    Forward,
    /// To the previous item.
    Backward,
}

/// The step an arrow key takes through items laid out along `axis` (a vertical list: `Y`; a
/// toolbar, tab list, or horizontal radio group: `X`), or `None` if that arrow doesn't move
/// along it. Along `X`, Right goes forward in LTR and backward in RTL; along `Y`, direction
/// doesn't matter.
pub fn arrow_step(arrow: Arrow, axis: Axis, direction: Direction) -> Option<Step> {
    match (axis, arrow) {
        (Axis::Y, Arrow::Down) => Some(Step::Forward),
        (Axis::Y, Arrow::Up) => Some(Step::Backward),
        (Axis::X, Arrow::Right) => Some(if direction.is_rtl() { Step::Backward } else { Step::Forward }),
        (Axis::X, Arrow::Left) => Some(if direction.is_rtl() { Step::Forward } else { Step::Backward }),
        _ => None,
    }
}

/// The arrow toward the end of a line: opens a submenu, expands a tree item (APG menu/tree).
pub fn inline_end(direction: Direction) -> Arrow {
    if direction.is_rtl() {
        Arrow::Left
    } else {
        Arrow::Right
    }
}

/// The arrow toward the start of a line: closes a submenu, collapses a tree item.
pub fn inline_start(direction: Direction) -> Arrow {
    if direction.is_rtl() {
        Arrow::Right
    } else {
        Arrow::Left
    }
}

/// Regions by the first day of their weeks, and languages by that of their likely region, for tags
/// without one (CLDR 48 `weekData`, `likelySubtags`). Everywhere else it is Monday.
const WEEK_STARTS: [(Weekday, &str, &str); 3] = [
    (Weekday::Friday, "mv", "dv"),
    (Weekday::Saturday, "af bh dj dz eg iq ir jo kw ly om qa sd sy", "ae ar arc azb bqi ckb fa glk kab lrc luz mzn prs ps sdh syr"),
    (
        Weekday::Sunday,
        "ag as bd br bs bt bw bz ca co dm do et gt gu hk hn id il in is jm jp ke kh kr la mh mm mo mt mx mz ni np pa pe ph pk pr pt py sa sg sv th tt tw \
         um us ve vi ws ye za zw",
        "aa af am as bn ch cr dz en fil gn gu he hi id ik in is iu iw ja jv jw ki km kn ko ks lo mh ml mr mt my nd ne nr nso nv oj om or pa pt qu sa \
         sd sm sn ss st su ta te th ti tl tn ts ur ve xh yue zu",
    ),
];

/// The first day of the week where the BCP 47 tag is used: that of its region, else of the region
/// its language is most used in, as a browser's `Intl.Locale(tag).getWeekInfo()`. The extension
/// `-u-fw-` decides alone (`en-US-u-fw-mon`).
pub fn first_day_of_week(tag: &str) -> Weekday {
    let mut parts = tag.split(['-', '_']).skip_while(|p| !p.eq_ignore_ascii_case("u") && !p.eq_ignore_ascii_case("x"));
    if parts.next().is_some_and(|p| p.eq_ignore_ascii_case("u")) {
        let mut own = parts.take_while(|p| p.len() > 1).skip_while(|p| !p.eq_ignore_ascii_case("fw")).skip(1);
        let names = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
        if let Some(day) = own.next().and_then(|d| names.iter().position(|n| d.eq_ignore_ascii_case(n))) {
            return Weekday::ALL[day];
        }
    }
    let (lang, script, region) = subtags(tag);
    let (lang, script) = (lang.as_str(), script.as_ref().map_or("", Sub::as_str));
    // The script says more than the language.
    let likely = match (lang, script) {
        ("az" | "ku", "arab") => "ir",
        ("uz", "arab") => "af",
        ("zh", "hant") => "tw",
        _ => "",
    };
    let region = region.as_ref().map_or(likely, Sub::as_str);
    let is = |list: &str, it: &str| list.split_ascii_whitespace().any(|l| l == it);
    let found = WEEK_STARTS.iter().find(|(_, regions, langs)| is(regions, region) || (region.is_empty() && is(langs, lang)));
    found.map_or(Weekday::Monday, |f| f.0)
}

/// CLDR plural category.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Plural {
    /// Arabic 0, Welsh 0, Latvian 0/10/11–19/...
    Zero,
    /// English 1, French 0–1, Russian 1/21/31/...
    One,
    /// Arabic, Hebrew, Welsh, Irish, Slovenian 2.
    Two,
    /// Polish/Russian/Czech 2–4, Arabic 3–10, ...
    Few,
    /// Polish/Russian 5–20, Arabic 11–99, French 1 000 000, ...
    Many,
    /// Everything else.
    Other,
}

/// The CLDR cardinal plural category of the whole number `n` in the language of `tag` (CLDR 44
/// rules for integers, `v = 0`). Unknown languages use the English rule (`one` for 1).
pub fn plural(tag: &str, n: u64) -> Plural {
    use Plural::*;
    let (lang, _, region) = subtags(tag);
    let (i10, i100) = (n % 10, n % 100);
    let slavic = |other_many: Plural| {
        if i10 == 1 && i100 != 11 {
            One
        } else if (2..=4).contains(&i10) && !(12..=14).contains(&i100) {
            Few
        } else {
            other_many
        }
    };
    let millions = n != 0 && n.is_multiple_of(1_000_000);
    match lang.as_str() {
        // No plural forms.
        "ja" | "zh" | "ko" | "th" | "vi" | "id" | "ms" | "lo" | "my" | "km" | "yue" | "jv" | "su" | "bo" | "dz" | "ig" | "yo" | "to" | "wo" | "sah" => Other,
        // one: i = 0,1
        "hi" | "bn" | "gu" | "kn" | "zu" | "am" | "fa" | "hy" | "as" | "ff" | "kab" | "pcm" => {
            if n <= 1 {
                One
            } else {
                Other
            }
        }
        "fr" => match n {
            0 | 1 => One,
            _ if millions => Many,
            _ => Other,
        },
        "pt" if region.map(|r| r.as_str() == "pt") != Some(true) => match n {
            0 | 1 => One,
            _ if millions => Many,
            _ => Other,
        },
        "pt" | "es" | "it" | "ca" => match n {
            1 => One,
            _ if millions => Many,
            _ => Other,
        },
        "ru" | "uk" | "be" => slavic(Many),
        "hr" | "sr" | "bs" | "sh" => slavic(Other),
        "pl" => match n {
            1 => One,
            _ if (2..=4).contains(&i10) && !(12..=14).contains(&i100) => Few,
            _ => Many,
        },
        "cs" | "sk" => match n {
            1 => One,
            2..=4 => Few,
            _ => Other,
        },
        "lt" => {
            if i10 == 1 && !(11..=19).contains(&i100) {
                One
            } else if (2..=9).contains(&i10) && !(11..=19).contains(&i100) {
                Few
            } else {
                Other
            }
        }
        "lv" => {
            if i10 == 0 || (11..=19).contains(&i100) {
                Zero
            } else if i10 == 1 && i100 != 11 {
                One
            } else {
                Other
            }
        }
        "ro" | "mo" => match n {
            1 => One,
            _ if n == 0 || (1..=19).contains(&i100) => Few,
            _ => Other,
        },
        "ar" => match n {
            0 => Zero,
            1 => One,
            2 => Two,
            _ if (3..=10).contains(&i100) => Few,
            _ if (11..=99).contains(&i100) => Many,
            _ => Other,
        },
        "he" | "iw" => match n {
            1 => One,
            2 => Two,
            _ => Other,
        },
        "ga" => match n {
            1 => One,
            2 => Two,
            3..=6 => Few,
            7..=10 => Many,
            _ => Other,
        },
        "cy" => match n {
            0 => Zero,
            1 => One,
            2 => Two,
            3 => Few,
            6 => Many,
            _ => Other,
        },
        "sl" => match i100 {
            1 => One,
            2 => Two,
            3 | 4 => Few,
            _ => Other,
        },
        _ => {
            if n == 1 {
                One
            } else {
                Other
            }
        }
    }
}

/// The words components say (announcements, accessible names of built-in buttons) or show
/// (the empty state). Implement it to translate; every method has an English default, so an
/// override can change just one.
pub trait Strings: Send + Sync + 'static {
    /// The language of these strings (BCP 47), given to screen readers so they speak them with
    /// the right voice.
    fn language(&self) -> Cow<'_, str> {
        Cow::Borrowed("en")
    }

    /// A combobox or list filtered down to nothing.
    fn no_results(&self) -> Cow<'_, str> {
        Cow::Borrowed("No results.")
    }

    /// The options are still being loaded.
    fn loading(&self) -> Cow<'_, str> {
        Cow::Borrowed("Loading…")
    }

    /// How many options a filtered list shows (`count > 0`).
    fn options_available(&self, count: usize) -> Cow<'_, str> {
        if count == 1 {
            Cow::Borrowed("1 option available.")
        } else {
            Cow::Owned(format!("{count} options available."))
        }
    }

    /// The accessible name of a combobox's button that opens the list.
    fn show_suggestions(&self) -> Cow<'_, str> {
        Cow::Borrowed("Show suggestions")
    }

    /// The accessible name of the button that empties a combobox.
    fn clear(&self) -> Cow<'_, str> {
        Cow::Borrowed("Clear")
    }

    /// The accessible name of the button that shows a password. It is a toggle: it says itself whether it is on.
    fn show_password(&self) -> Cow<'_, str> {
        Cow::Borrowed("Show password")
    }

    /// The accessible name of the field that searches the options of a select.
    fn search(&self) -> Cow<'_, str> {
        Cow::Borrowed("Search")
    }

    /// The name of one number of a colour, such as the slider for its hue.
    fn color_channel(&self, channel: crate::color::Channel) -> Cow<'_, str> {
        use crate::color::Channel;
        Cow::Borrowed(match channel {
            Channel::Hue => "Hue",
            Channel::Saturation => "Saturation",
            Channel::Lightness => "Lightness",
            Channel::Brightness => "Brightness",
            Channel::Red => "Red",
            Channel::Green => "Green",
            Channel::Blue => "Blue",
            Channel::Alpha => "Alpha",
        })
    }

    /// What a two-dimensional slider for colours is (React Aria).
    fn color_area(&self) -> Cow<'_, str> {
        Cow::Borrowed("2D slider")
    }

    /// What a colour that is only shown is (React Aria).
    fn color_swatch(&self) -> Cow<'_, str> {
        Cow::Borrowed("color swatch")
    }

    /// A colour of which nothing is seen.
    fn transparent(&self) -> Cow<'_, str> {
        Cow::Borrowed("transparent")
    }

    /// A colour in words, without how transparent it is.
    fn color_name(&self, name: &crate::color::ColorName) -> Cow<'_, str> {
        name.english()
    }

    /// `color` with how transparent it is, written as a percentage.
    fn color_transparent(&self, color: &str, percent: &str) -> Cow<'_, str> {
        Cow::Owned(format!("{color}, {percent} transparent"))
    }

    /// How to pick something up that can be dragged (this and the next five: React Aria).
    fn drag_to_start(&self) -> Cow<'_, str> {
        Cow::Borrowed("Press Enter to start dragging.")
    }

    /// What was picked up, on the thing itself.
    fn drag_to_cancel(&self) -> Cow<'_, str> {
        Cow::Borrowed("Dragging. Press Enter to cancel drag.")
    }

    /// Said when it is picked up.
    fn drag_started(&self) -> Cow<'_, str> {
        Cow::Borrowed("Started dragging. Press Tab to navigate to a drop target, then press Enter to drop, or press Escape to cancel.")
    }

    /// On a place that takes it.
    fn drop_here(&self) -> Cow<'_, str> {
        Cow::Borrowed("Press Enter to drop. Press Escape to cancel drag.")
    }

    /// Said when it is called off.
    fn drop_canceled(&self) -> Cow<'_, str> {
        Cow::Borrowed("Drop canceled.")
    }

    /// Said when it is dropped.
    fn drop_complete(&self) -> Cow<'_, str> {
        Cow::Borrowed("Drop complete.")
    }

    /// A place in a list that can be sorted, between the items of these names (`None`: at the end).
    fn insert_between(&self, before: Option<&str>, after: Option<&str>) -> Cow<'_, str> {
        Cow::Owned(match (before, after) {
            (Some(before), Some(after)) => format!("Insert between {before} and {after}"),
            (None, Some(after)) => format!("Insert before {after}"),
            (Some(before), None) => format!("Insert after {before}"),
            (None, None) => "Drop on".to_owned(),
        })
    }

    /// The accessible name of the toast region (Base UI, React Aria).
    fn notifications(&self) -> Cow<'_, str> {
        Cow::Borrowed("Notifications")
    }

    /// The accessible name of a button that closes something with no other label (a toast's).
    fn close(&self) -> Cow<'_, str> {
        Cow::Borrowed("Close")
    }

    /// The button that removes a tag (React Aria).
    fn remove(&self, tag: &str) -> Cow<'_, str> {
        Cow::Owned(format!("Remove {tag}"))
    }

    /// Said when the button called `label` has begun something that takes a while (React Aria).
    fn busy(&self, label: &str) -> Cow<'_, str> {
        Cow::Owned(format!("{label}, busy"))
    }

    /// Said of a group of checkboxes of which one must be checked.
    fn required(&self) -> Cow<'_, str> {
        Cow::Borrowed("required")
    }

    /// How a tag is removed with the keyboard (React Aria).
    fn remove_hint(&self) -> Cow<'_, str> {
        Cow::Borrowed("Press Delete to remove tag.")
    }

    /// The name of the chips of a combobox called `label`.
    fn chosen(&self, label: &str) -> Cow<'_, str> {
        Cow::Owned(format!("{label}, chosen"))
    }

    /// How many rows of a grid are selected now (React Aria).
    fn rows_selected(&self, count: usize, all: bool) -> Cow<'_, str> {
        match count {
            0 => Cow::Borrowed("No rows selected."),
            _ if all => Cow::Borrowed("All rows selected."),
            1 => Cow::Borrowed("1 row selected."),
            _ => Cow::Owned(format!("{count} rows selected.")),
        }
    }

    /// A grid's rows were sorted (React Aria).
    fn sorted_by(&self, column: &str, descending: bool) -> Cow<'_, str> {
        let order = if descending { "descending" } else { "ascending" };
        Cow::Owned(format!("sorted by column {column} in {order} order"))
    }

    /// The name of the handle that resizes a grid's column.
    fn resize_column(&self, column: &str) -> Cow<'_, str> {
        Cow::Owned(format!("Resize column {column}"))
    }

    /// How wide a column is, in points (React Aria calls them pixels too).
    fn column_width(&self, points: u32) -> Cow<'_, str> {
        Cow::Owned(if points == 1 { "1 pixel".to_owned() } else { format!("{points} pixels") })
    }

    /// Said on a header whose column can be resized.
    fn resize_hint(&self) -> Cow<'_, str> {
        Cow::Borrowed("Press F2 to resize.")
    }

    /// A month by itself (1 to 12). The English names are CLDR's, as a browser's `Intl` has them.
    fn month_name(&self, month: u8) -> Cow<'_, str> {
        let names = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
        Cow::Borrowed(names[usize::from(month.clamp(1, 12)) - 1])
    }

    /// A day of the week.
    fn weekday_name(&self, day: Weekday) -> Cow<'_, str> {
        Cow::Borrowed(["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"][day as usize])
    }

    /// A day of the week, short enough for the top of a column.
    fn weekday_short(&self, day: Weekday) -> Cow<'_, str> {
        Cow::Borrowed(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][day as usize])
    }

    /// The title of a month in a calendar: "December 2026". Said when other months are shown.
    fn month_and_year(&self, year: i32, month: u8) -> Cow<'_, str> {
        Cow::Owned(format!("{} {year}", self.month_name(month)))
    }

    /// The title of several months side by side, by the first and the last one (React Aria).
    fn months_shown(&self, first: Date, last: Date) -> Cow<'_, str> {
        let end = self.month_and_year(last.year(), last.month());
        let start = if first.year() == last.year() { self.month_name(first.month()) } else { self.month_and_year(first.year(), first.month()) };
        Cow::Owned(format!("{start} to {end}"))
    }

    /// A date in full, with the day of the week: what a day in a calendar is called.
    fn full_date(&self, date: Date) -> Cow<'_, str> {
        Cow::Owned(format!("{}, {} {}, {}", self.weekday_name(date.weekday()), self.month_name(date.month()), date.day(), date.year()))
    }

    /// Today, in a calendar; `date` is its [`Strings::full_date`] (React Aria).
    fn today(&self, date: &str) -> Cow<'_, str> {
        Cow::Owned(format!("Today, {date}"))
    }

    /// Said of a day in a calendar that can't be chosen.
    fn unavailable(&self) -> Cow<'_, str> {
        Cow::Borrowed("unavailable")
    }

    /// Said of the first day in a calendar that isn't disabled (React Aria).
    fn first_available(&self) -> Cow<'_, str> {
        Cow::Borrowed("First available date")
    }

    /// Said of the last one (React Aria).
    fn last_available(&self) -> Cow<'_, str> {
        Cow::Borrowed("Last available date")
    }

    /// Said of both ends of a range of dates in a calendar, and when one was chosen (React Aria).
    fn selected_range(&self, range: DateRange) -> Cow<'_, str> {
        let (start, end) = (self.full_date(range.start()), self.full_date(range.end()));
        Cow::Owned(if start == end { format!("Selected Date: {start}") } else { format!("Selected Range: {start} to {end}") })
    }

    /// Said of a day in a calendar that a range can begin with (React Aria).
    fn begin_range(&self) -> Cow<'_, str> {
        Cow::Borrowed("Click to start selecting date range")
    }

    /// Said of a day that the range being chosen can be finished with (React Aria).
    fn finish_range(&self) -> Cow<'_, str> {
        Cow::Borrowed("Click to finish selecting date range")
    }

    /// A range that was begun was given up with Escape.
    fn range_canceled(&self) -> Cow<'_, str> {
        Cow::Borrowed("Date range selection canceled")
    }

    /// The accessible name of a calendar's button that goes back by this many months.
    fn previous_months(&self, count: usize) -> Cow<'_, str> {
        match count {
            1 => Cow::Borrowed("Previous month"),
            _ => Cow::Owned(format!("Previous {count} months")),
        }
    }

    /// The accessible name of the button that goes on by this many months.
    fn next_months(&self, count: usize) -> Cow<'_, str> {
        match count {
            1 => Cow::Borrowed("Next month"),
            _ => Cow::Owned(format!("Next {count} months")),
        }
    }

    /// The accessible name of the column of week numbers.
    fn week(&self) -> Cow<'_, str> {
        Cow::Borrowed("Week")
    }

    /// The accessible name of a week in it.
    fn week_number(&self, number: u8) -> Cow<'_, str> {
        Cow::Owned(format!("Week {number}"))
    }

    /// What a part of a date field is called (CLDR).
    fn date_part(&self, part: DatePart) -> Cow<'_, str> {
        Cow::Borrowed(["year", "month", "day"][part as usize])
    }

    /// What an empty part of a date field shows (React Aria).
    fn date_placeholder(&self, part: DatePart) -> Cow<'_, str> {
        Cow::Borrowed(["yyyy", "mm", "dd"][part as usize])
    }

    /// Said of a part of a date field that is empty (React Aria).
    fn empty(&self) -> Cow<'_, str> {
        Cow::Borrowed("Empty")
    }

    /// The date in a date field; `date` is its [`Strings::full_date`] (React Aria).
    fn selected_date(&self, date: &str) -> Cow<'_, str> {
        Cow::Owned(format!("Selected date: {date}"))
    }

    /// The button of a date picker, and the popup with its calendar; `label` is the picker's (React Aria).
    fn calendar_of(&self, label: &str) -> Cow<'_, str> {
        Cow::Owned(format!("Calendar, {label}"))
    }

    /// The field for the first day of a range of dates; `label` is the picker's (React Aria).
    fn start_date_of(&self, label: &str) -> Cow<'_, str> {
        Cow::Owned(format!("Start date, {label}"))
    }

    /// The field for the last day of it (React Aria).
    fn end_date_of(&self, label: &str) -> Cow<'_, str> {
        Cow::Owned(format!("End date, {label}"))
    }

    /// The last day of a range is before its first (React Aria).
    fn range_reversed(&self) -> Cow<'_, str> {
        Cow::Borrowed("Start date must be before end date.")
    }

    /// The date in a date field is before the first one allowed (React Aria).
    fn date_too_early(&self, first: &str) -> Cow<'_, str> {
        Cow::Owned(format!("Value must be {first} or later."))
    }

    /// It is after the last one allowed (React Aria).
    fn date_too_late(&self, last: &str) -> Cow<'_, str> {
        Cow::Owned(format!("Value must be {last} or earlier."))
    }

    /// It is one that can't be chosen (React Aria).
    fn date_unavailable(&self) -> Cow<'_, str> {
        Cow::Borrowed("Selected date unavailable.")
    }

    /// A date field was left with some of its parts empty.
    fn date_incomplete(&self) -> Cow<'_, str> {
        Cow::Borrowed("Enter the whole date.")
    }
}

/// The built-in English strings.
#[derive(Clone, Copy, Debug, Default)]
pub struct English;

impl Strings for English {}

/// Something a component says, before it's put into words by a [`Strings`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    /// A filtered list shows this many options (0: "No results.").
    OptionCount(usize),
    /// The options are being loaded.
    Loading,
}

impl Message {
    /// In words.
    pub fn text(&self, strings: &dyn Strings) -> String {
        match *self {
            Message::Loading => strings.loading().into_owned(),
            Message::OptionCount(0) => strings.no_results().into_owned(),
            Message::OptionCount(n) => strings.options_available(n).into_owned(),
        }
    }
}

#[cfg(test)]
mod tests;
