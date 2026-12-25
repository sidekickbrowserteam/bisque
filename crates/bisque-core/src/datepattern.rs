//! How a date is written in numbers: which of year, month and day comes first, and what is between
//! them. [`DatePattern::of`] has it for a language tag, [`DatePattern::new`] takes the app's own.
//! [`DatePattern::format`] and [`DatePattern::parse`] go from a date to text and back.
//!
//! - The order and the separators are those of the short date format in Unicode CLDR 48. The year is
//!   always written in full, also where the short format has two digits of it.
//! - Every calendar is the Gregorian one, and digits are written in ASCII. They are read in the scripts
//!   that [`crate::number`] reads.

use crate::date::Date;
use crate::locale::{subtags, Direction, Sub};
use crate::number::digit;

/// A part of a date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum DatePart {
    Year,
    Month,
    Day,
}

impl DatePart {
    /// All three, the largest first.
    pub const ALL: [DatePart; 3] = [DatePart::Year, DatePart::Month, DatePart::Day];

    /// The largest number it can be: a day is up to 31, whatever the month. The smallest is 1.
    pub fn max(self) -> u16 {
        [9999, 12, 31][self as usize]
    }

    /// How many digits the largest number has.
    pub fn digits(self) -> usize {
        [4, 2, 2][self as usize]
    }

    /// This part of `date`.
    pub fn of(self, date: Date) -> u16 {
        [date.year() as u16, u16::from(date.month()), u16::from(date.day())][self as usize]
    }
}

/// The order of the parts of a date, and the text after each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DatePattern<'p> {
    parts: [DatePart; 3],
    after: [&'p str; 3],
    /// Months and days have two digits.
    zeros: [bool; 3],
    /// The parts go from right to left.
    rtl: bool,
}

/// Patterns, and where they are used: a language, or `language-` with regions and scripts that differ from
/// it (CLDR 48 `dateFormats-short`, with the whole year). Everywhere else it is that of CLDR's root, which
/// is ISO 8601.
const PATTERNS: [(&str, &str); 25] = [
    ("d\u{200F}/M\u{200F}/y", "ar"),
    (
        "d/M/y",
        "agq ak ast bas bm bn ca ccp dje doi dua dyo el es ewo ff ga gu ha haw hi ig kab khq km kn ksf kxv ky ln lo lu mai mfe ml \
         mni mr mua my nmg pa qu rn sa sat scn seh ses sg shi su ta th to twq ur vi xnr yav yo zgh bal-latn en-au,hk,sg,zw ks-deva \
         zh-hk,mo",
    ),
    (
        "dd/MM/y",
        "am asa bem bez br cgg cy dav ebu fr fur gd gl guz ht id in it jmc kam kde kea kgp ki kln ksb lag lg luo luy mas mer mgh mt \
         naq nd nnh nyn pcm pt rof rwk saq sbp sc so sw teo tg tzm uz vai vec vun xog yi yrl en-001,150,ae,ag,ai,at,bb,be,bm,bs,bw,bz,\
         cc,ck,cm,cx,cy,cz,de,dg,dk,dm,ee,er,es,fi,fj,fk,fm,fr,gb,gd,ge,gg,gh,gi,gm,gs,gy,hu,id,ie,il,im,in,io,it,je,jm,ke,ki,kn,ky,\
         lc,lr,ls,lt,lv,mg,mo,ms,mt,mu,mw,my,na,nf,ng,nl,no,nr,nu,nz,pg,pk,pl,pn,pt,pw,ro,rw,sb,sc,sd,sh,si,sk,sl,ss,sx,sz,tc,tk,to,\
         tt,tv,tz,ua,ug,vc,vg,vu,ws,zm es-mx hi-latn ms-id pa-arab zh-sg",
    ),
    ("dd.MM.y", "az ba cs da de et fo gsw hy ka kk ku lb lld lv nb nn no os ro ru tk tt uk en-ch fr-ch it-ch se-fi"),
    ("M/d/y", "blo ceb chr ee en fil ks lkt om or ti tl xh zu sd-deva"),
    ("y-MM-dd", "az-arab bm-nkoo en-ca,dsrt,se,shaw fr-ca ha-arab iu-latn ku-arab mn-mong mni-mtei sat-deva uz-arab zh-latn"),
    ("dd-MM-y", "brx fy ia jv mi nl rm te wo es-cl kk-arab"),
    ("d.M.y", "dsb fi he hsb ie is iw smn sq sv-ax,fi"),
    ("y/M/d", "eu fa ne ps sah yue zh"),
    ("d/MM/y", "ms nus es-co,gt,pe fr-be nl-be"),
    ("d-M-y", "as kok en-mv ff-adlm"),
    ("y.MM.dd", "cv mn mn-mn"),
    ("d. M. y", "ksh sk sl"),
    ("d.MM.y", "be pl tr"),
    ("d. M. y.", "bs sr hr-ba"),
    ("MM/dd/y", "iu es-pa,pr"),
    ("y/MM/dd", "ja en-jp,za"),
    ("y. M. d.", "ko"),
    ("dd. MM. y.", "hr"),
    ("dd/MM y", "kkj"),
    ("d.MM.y г.", "bg"),
    ("y. MM. dd.", "hu"),
    ("d-MM-y", "syr"),
    ("d.M.y г.", "mk"),
    ("d.M.y.", "bs-cyrl"),
];
const ROOT: &str = "y-MM-dd";

impl<'p> DatePattern<'p> {
    /// The pattern written as in CLDR: `d.M.y`, or `dd/MM/y` for two digits also below 10. Each of `d`,
    /// `M` and `y` is there once, one of them first; all other text comes after the part before it. `None`
    /// if it isn't one.
    ///
    /// With a right-to-left mark (U+200F) after a part, the parts go from right to left. That is so in
    /// Arabic; Hebrew and Persian write even dates in numbers from left to right.
    pub fn new(pattern: &'p str) -> Option<Self> {
        let mut out = Self { parts: DatePart::ALL, after: [""; 3], zeros: [false; 3], rtl: false };
        let mut rest = pattern;
        for i in 0..3 {
            let letter = rest.chars().next()?;
            let part = match letter {
                'y' => DatePart::Year,
                'M' => DatePart::Month,
                'd' => DatePart::Day,
                _ => return None,
            };
            let text = rest.trim_start_matches(letter);
            let end = text.find(['y', 'M', 'd']).unwrap_or(text.len());
            // Only a digit of a separator would be read as one of the date.
            if out.parts[..i].contains(&part) || text[..end].chars().any(|c| digit(c).is_some()) {
                return None;
            }
            out.parts[i] = part;
            out.after[i] = text[..end].trim_start_matches('\u{200F}');
            out.rtl |= out.after[i].len() < end;
            out.zeros[part as usize] = part != DatePart::Year && rest.len() - text.len() > 1;
            rest = &text[end..];
        }
        rest.is_empty().then_some(out)
    }

    /// Two digits for months and days, whatever the locale does; or as many as they have.
    pub fn leading_zeros(mut self, zeros: bool) -> Self {
        self.zeros = [false, zeros, zeros];
        self
    }

    /// The parts, in their order.
    pub fn parts(&self) -> [DatePart; 3] {
        self.parts
    }

    /// Each part with the text after it, which can be empty.
    pub fn iter(&self) -> impl Iterator<Item = (DatePart, &'p str)> {
        self.parts.into_iter().zip(self.after)
    }

    /// The first part is the one on the right.
    pub fn is_rtl(&self) -> bool {
        self.rtl
    }

    /// The place of `part`, from 0.
    pub fn index(&self, part: DatePart) -> usize {
        self.parts.iter().position(|p| *p == part).unwrap_or(0)
    }

    /// Does `c` separate parts, here or anywhere?
    pub fn is_separator(&self, c: char) -> bool {
        matches!(c, '/' | '-' | '.' | ',' | ' ') || self.after.iter().any(|t| t.contains(c))
    }

    /// The number of a part as it is shown.
    pub fn number(&self, part: DatePart, number: u16) -> String {
        if self.zeros[part as usize] {
            format!("{number:02}")
        } else {
            number.to_string()
        }
    }

    /// The date in numbers. The year has four digits, so that [`DatePattern::parse`] reads it again.
    pub fn format(&self, date: Date) -> String {
        let mut out = String::new();
        for (part, after) in self.iter() {
            match part {
                DatePart::Year => out.push_str(&format!("{:04}", date.year())),
                _ => out.push_str(&self.number(part, part.of(date))),
            }
            out.push_str(after);
        }
        out
    }

    /// Read a date in numbers: ISO 8601 (`2026-12-24`, `20261224`, also with a time after it, which is
    /// left out), one with the year first, or the parts in this order. Other separators are fine. The year needs
    /// four digits: nobody knows which century `26` is in. `None` also for a day that doesn't exist.
    pub fn parse(&self, text: &str) -> Option<Date> {
        let mark = |c: char| matches!(c, '\u{61C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}');
        let text = text.trim_matches(|c: char| c.is_whitespace() || mark(c));
        let iso = |t: &str| t.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
        let day = text.get(..10).filter(|t| iso(t));
        let timed = day.is_some() && matches!(text.as_bytes().get(10), Some(b'T' | b't' | b' '));
        let text = day.filter(|_| timed).unwrap_or(text);
        text.chars().next().and_then(digit)?;
        let mut numbers = [(0u32, 0usize); 3];
        let (mut found, mut inside) = (0, false);
        for c in text.chars() {
            if let Some(d) = digit(c) {
                found += usize::from(!inside);
                inside = true;
                let number = numbers.get_mut(found - 1)?;
                *number = (number.0 * 10 + u32::from(d), number.1 + 1);
                if number.1 > 8 {
                    return None;
                }
            } else {
                inside = false;
                // Words are none of ours: "24 December 2026" isn't guessed at.
                if c.is_alphanumeric() && !self.is_separator(c) && !"年月日년월일".contains(c) {
                    return None;
                }
            }
        }
        if (found, numbers[0].1) == (1, 8) {
            let n = numbers[0].0;
            return Date::new((n / 10_000) as i32, (n / 100 % 100) as u8, (n % 100) as u8);
        }
        let read = |order: [DatePart; 3]| {
            let mut date = [0; 3];
            for (part, (number, digits)) in order.into_iter().zip(numbers) {
                let fits = if part == DatePart::Year { digits == 4 } else { (1..=2).contains(&digits) };
                date[part as usize] = if fits { number } else { return None };
            }
            Date::new(date[0] as i32, date[1] as u8, date[2] as u8)
        };
        if day.is_some() {
            read(DatePart::ALL)
        } else {
            // Where the year comes first, what comes after it is in this order too.
            read(self.parts).or_else(|| if self.parts[0] == DatePart::Year { None } else { read(DatePart::ALL) })
        }
    }
}

impl DatePattern<'static> {
    /// The pattern where the BCP 47 tag is used, as a browser's `Intl.DateTimeFormat(tag)` has it.
    pub fn of(tag: &str) -> Self {
        let (lang, script, region) = subtags(tag);
        let (lang, region) = (lang.as_str(), region.as_ref().map_or("", Sub::as_str));
        // Some regions say which script it is (`uz-AF`).
        let likely = if Direction::of(tag).is_rtl() { "arab" } else { "" };
        let script = script.as_ref().map_or(likely, Sub::as_str);
        // How much an entry says about this tag: its region more than its script.
        let rank = |entry: &str| match entry.split_once('-') {
            None => usize::from(entry == lang),
            Some((l, _)) if l != lang => 0,
            Some((_, subs)) if !region.is_empty() && subs.split(',').any(|s| s == region) => 3,
            Some((_, subs)) if !script.is_empty() && subs.split(',').any(|s| s == script) => 2,
            Some(_) => 0,
        };
        let ranked = PATTERNS.iter().map(|(pattern, tags)| (tags.split_ascii_whitespace().map(rank).max().unwrap_or(0), *pattern));
        let best = ranked.fold((0, ROOT), |best, it| if it.0 > best.0 { it } else { best });
        // Every pattern of the table is one: a test goes through them.
        Self::new(best.1).unwrap_or(Self { parts: DatePart::ALL, after: ["-", "-", ""], zeros: [false, true, true], rtl: false })
    }
}

#[cfg(test)]
mod tests;
