//! What a date field does: a date typed part by part, without a user interface (React Aria
//! `useDateFieldState`, `useDateSegment`; APG spin buttons).
//!
//! The parts are edited one by one, and between two keys they need not be a date. What that means for
//! the value:
//!
//! - **A part is empty:** there is no date.
//! - **They are a date:** it is the value at once, also while a year is typed: `2` is the year 2, then
//!   `20`, `202` and `2026`. [`DateField::is_typing`] says that more digits may come.
//! - **There is no such day,** such as February 30: the value is the last whole date. When the focus leaves
//!   the field, the day becomes the last one of its month ([`DateField::leave`]).
//!
//! [`DateField::is_editing`] is true in all three cases as long as the date isn't whole, and
//! [`DateField::settled`] is the date there was before: for a calendar next to the field, and for all that
//! judges the date, such as limits. A date outside of them is the value; the caller says that it is
//! invalid.

use crate::date::Date;
use crate::datepattern::{DatePart, DatePattern};
use crate::number::digit;

/// What the field is told on every event.
#[derive(Clone, Copy, Debug)]
pub struct Props<'p> {
    /// The order of the parts.
    pub pattern: DatePattern<'p>,
    /// What an empty part becomes with the first Up or Down.
    pub placeholder: Date,
    /// It can be changed: neither read-only nor disabled.
    pub editable: bool,
}

/// What a key does. The caller maps the arrows, by the direction of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Key {
    /// To the next part.
    Next,
    /// To the one before.
    Previous,
    /// One more, or one less.
    Up,
    Down,
    /// Two months, a week, or to the next year that can be divided by five.
    PageUp,
    PageDown,
    /// The smallest and the largest number.
    First,
    Last,
    /// Takes the last digit away. In an empty part it goes to the one before.
    Backspace,
}

/// How far Page Up and Page Down go.
pub fn page(part: DatePart) -> u16 {
    [5, 2, 7][part as usize]
}

/// A date field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateField {
    parts: [Option<u16>; 3],
    value: Option<Date>,
    settled: Option<Date>,
    current: Option<DatePart>,
    /// The number being typed in the current part, and how many digits it has.
    typed: Option<(u16, usize)>,
    /// Where it would have gone if there were more parts: see [`DateField::take_past`].
    past: isize,
}

impl DateField {
    /// A field that shows `value`.
    pub fn new(value: Option<Date>) -> Self {
        Self { parts: DatePart::ALL.map(|p| value.map(|d| p.of(d))), value, settled: value, current: None, typed: None, past: 0 }
    }

    /// The app's value: when it isn't the one from here, it is shown.
    pub fn sync(&mut self, value: Option<Date>) {
        if value != self.value {
            *self = Self { current: self.current, ..Self::new(value) };
        }
    }

    /// The date.
    pub fn value(&self) -> Option<Date> {
        self.value
    }

    /// The date when it was last whole, or gone: not a year half typed, nor nothing because one part is
    /// empty while it is typed again.
    pub fn settled(&self) -> Option<Date> {
        self.settled
    }

    /// The parts are no date yet, or more digits may come.
    pub fn is_editing(&self) -> bool {
        self.typed.is_some() || (self.date().is_none() && self.parts != [None; 3])
    }

    /// Some parts are empty, and others aren't.
    pub fn is_incomplete(&self) -> bool {
        self.parts.contains(&None) && self.parts != [None; 3]
    }

    /// The number a part shows. It can be 0 while it is typed.
    pub fn part(&self, part: DatePart) -> Option<u16> {
        self.parts[part as usize]
    }

    /// The part the keys act on.
    pub fn current(&self) -> Option<DatePart> {
        self.current
    }

    /// Another digit would still belong to the current part.
    pub fn is_typing(&self) -> bool {
        self.typed.is_some()
    }

    /// The focus is on this part, or not in the field. Typing starts anew on another one.
    pub fn focus(&mut self, part: Option<DatePart>) {
        if part != self.current {
            (self.current, self.typed) = (part, None);
            self.settle();
        }
    }

    /// The focus is not in the field: what isn't a date becomes the nearest one. `true` if that changed
    /// what is shown.
    pub fn leave(&mut self) -> bool {
        self.focus(None);
        let before = self.parts;
        if let [Some(year), Some(month), Some(day)] = self.parts {
            let month = Date::new(i32::from(year.max(1)), month.max(1) as u8, 1);
            let date = month.map(|m| m.plus_days(i32::from(day.max(1)).min(i32::from(m.days_in_month())) - 1));
            *self = Self::new(date);
        } else {
            // A lone 0 is nothing that was meant to be there.
            self.parts = self.parts.map(|p| p.filter(|n| *n > 0));
            self.settled = self.value;
        }
        self.parts != before
    }

    /// To the part so many places further on. `false` at the ends.
    pub fn go(&mut self, props: &Props<'_>, by: isize) -> bool {
        let to = self.current.and_then(|c| props.pattern.index(c).checked_add_signed(by));
        let to = to.and_then(|i| props.pattern.parts().get(i).copied());
        if to.is_some() {
            self.focus(to);
        } else if self.current.is_some() {
            self.past = by;
        }
        to.is_some()
    }

    /// It tried to go on from its last part (more than 0) or back from its first (less) since this was asked
    /// last, or not (0): for a second field after this one.
    pub fn take_past(&mut self) -> isize {
        std::mem::take(&mut self.past)
    }

    /// A key.
    pub fn key(&mut self, props: &Props<'_>, key: Key) {
        let Some(part) = self.current else { return };
        let page = i32::from(page(part));
        match key {
            Key::Next => _ = self.go(props, 1),
            Key::Previous => _ = self.go(props, -1),
            Key::Up => self.step(props, part, 1),
            Key::Down => self.step(props, part, -1),
            Key::PageUp => self.step(props, part, page),
            Key::PageDown => self.step(props, part, -page),
            Key::First => self.set(props, part, 1),
            Key::Last => self.set(props, part, part.max()),
            Key::Backspace => match self.part(part) {
                None => _ = self.go(props, -1),
                Some(number) if props.editable => {
                    let rest = Some(number / 10).filter(|n| *n > 0);
                    self.typed = rest.map(|n| (n, n.to_string().len()));
                    self.put(part, rest);
                }
                Some(_) => {}
            },
        }
    }

    /// Change a part by so much, and go on at the other end. An empty one becomes that of the placeholder.
    pub fn step(&mut self, props: &Props<'_>, part: DatePart, by: i32) {
        let max = i32::from(part.max());
        let to = match self.part(part).map(i32::from) {
            None => i32::from(part.of(props.placeholder)),
            // By several years: to the next one that can be divided by so many.
            Some(year) if part == DatePart::Year && by.abs() > 1 => {
                let n = by.abs();
                let to = if by > 0 { (year / n + 1) * n } else { (year - 1).div_euclid(n) * n };
                match to {
                    ..1 => max,
                    to if to > max => 1,
                    to => to,
                }
            }
            // Down from a 0 that is typed is down from 1.
            Some(number) => (if by < 0 { number.max(1) } else { number } + by - 1).rem_euclid(max) + 1,
        };
        self.set(props, part, to as u16);
    }

    /// Set a part, to the nearest number it can be.
    pub fn set(&mut self, props: &Props<'_>, part: DatePart, number: u16) {
        if props.editable {
            if self.current == Some(part) {
                self.typed = None;
            }
            self.put(part, Some(number.clamp(1, part.max())));
        }
    }

    /// Typed text, or text from an input method. Digits go into the current part, and into the next one as soon as no
    /// further digit fits; so does the one after a separator. The rest is ignored. `false` if all of it was.
    pub fn text(&mut self, props: &Props<'_>, text: &str) -> bool {
        let mut used = false;
        if !props.editable || self.current.is_none() {
            return used;
        }
        for c in text.chars() {
            if let Some(d) = digit(c) {
                self.digit(props, u16::from(d));
                used = true;
            } else if self.typed.is_some() && props.pattern.is_separator(c) {
                self.next(props);
                used = true;
            }
        }
        used
    }

    fn digit(&mut self, props: &Props<'_>, digit: u16) {
        let Some(part) = self.current else { return };
        let (before, digits) = self.typed.unwrap_or((0, 0));
        // Never above 99999: what is being typed has fewer digits than the part.
        let number = u32::from(before) * 10 + u32::from(digit);
        let max = u32::from(part.max());
        let shown = if number > max { digit } else { number as u16 };
        self.typed = Some((shown, digits + 1));
        self.put(part, Some(shown));
        if number * 10 > max || digits + 1 >= part.digits() {
            self.next(props);
        }
    }

    /// The part is done.
    fn next(&mut self, props: &Props<'_>) {
        self.go(props, 1);
        self.typed = None;
        self.settle();
    }

    /// Text from the clipboard: a date, else digits for the current part. `false` if it is neither, and
    /// then nothing changes.
    pub fn paste(&mut self, props: &Props<'_>, text: &str) -> bool {
        if !props.editable {
            return false;
        }
        if let Some(date) = props.pattern.parse(text) {
            *self = Self { current: self.current, ..Self::new(Some(date)) };
            return true;
        }
        let text = text.trim();
        let fits = self.current.is_some_and(|p| (1..=p.digits()).contains(&text.chars().count()));
        if !fits || !text.chars().all(|c| digit(c).is_some()) {
            return false;
        }
        self.typed = None;
        self.text(props, text)
    }

    /// Empty every part.
    pub fn clear(&mut self, props: &Props<'_>) {
        if props.editable {
            *self = Self { current: self.current, ..Self::new(None) };
        }
    }

    fn put(&mut self, part: DatePart, number: Option<u16>) {
        self.parts[part as usize] = number;
        self.value = if self.parts.contains(&None) { None } else { self.date().or(self.settled) };
        self.settle();
    }

    /// What the parts are now, if there is such a day.
    fn date(&self) -> Option<Date> {
        let [Some(year), Some(month), Some(day)] = self.parts else { return None };
        Date::new(i32::from(year), month as u8, day as u8)
    }

    fn settle(&mut self) {
        if !self.is_editing() {
            self.settled = self.value;
        }
    }
}

#[cfg(test)]
mod tests;
