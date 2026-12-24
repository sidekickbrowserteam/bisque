# 0101: Calendar

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0101-*`

## What

- `Calendar`: a headless calendar to choose one date from, of one month or up to twelve side by side. The app draws each day, the weekdays, the title and the buttons.
- `bisque_core::Date`: a day of the Gregorian calendar, from 0001-01-01 to 9999-12-31, and `Weekday`. No time, no time zone and no clock: the app passes today.
- `bisque_core::calendar`: what the keys, a press and the buttons do, without a user interface.
- `Strings` has names of months and weekdays and the calendar's other words, in English by default. `locale::first_day_of_week` gives the day weeks start with for a language tag.
- A Calendar page in the gallery.

```rust
let out = Calendar::new("Departure", &mut date, today).min(today).unavailable(|d| booked.contains(&d)).show(ui, |ui, cal| {
    cal.previous(ui, |ui, _| ui.label("<"));
    ui.label(cal.title());
    cal.next(ui, |ui, _| ui.label(">"));
    cal.month(ui, 0, |ui, h| drop(ui.label(&*h.text)), |ui, day| drop(ui.label(day.date.day().to_string())));
});
```

## Why

- It is the last component of Phase 2 in PLAN.md, and what DateField, DatePicker and ranges need first (issue 13).

## How

- **A date type of our own.** `chrono`, `time` and `jiff` are all in use, and a library that takes one of them makes the others' users carry two. `Date` is 4 bytes; the docs of `bisque_core::date` say how to convert. Years 1 to 9999 are those of React Aria and of HTML. A wider range can come later without breaking an app.
- **Arithmetic stops at the ends** instead of failing: a key at the last day does nothing. `number` and `from_number` are for an app that wants to know.
- **One widget has the focus**, the first month's grid; the current day is its active descendant, as in Grid. The days change when the month turns, so a day can't have it.
- **Home and End go along the week**, as in the APG. React Aria goes along the month; here that is with Ctrl.
- **The day of the month is remembered:** January 31, Page Down twice is March 31. The APG's example does that, React Aria doesn't.
- **An unavailable day can be gone to** and says that it is unavailable, so that a screen reader's user learns why it can't be chosen. A day outside the minimum and maximum can't be gone to.
- **At the ends the buttons keep the focus.** They say that they are disabled and do nothing. In React Aria the focus goes to the days, away from the button that is being pressed.
- **Always as high as six weeks,** so nothing below it moves. An app that wants less room gives smaller days.
- **Days are as large as the app says,** 32 by 28 by default, also where a month has no room. Narrower days by themselves were tried: a popup gives its content the width it had on the frame before, so a calendar that comes into an open dialog would have stayed small, and days below 24 points are too small to press (WCAG 2.5.8).
- **Days of the months around** can be pressed, which goes there. Screen readers don't get them: the same date would be there twice with several months.
- The month is announced when a button or the app turns the page. With the keys the name of the day has the month in it.
- A calendar that wasn't shown on the frame before starts at the date again, so a popup needs nothing for that.
- Ranges fit in: the machine gives the day chosen and leaves what it means to its caller, and `CalendarDay` is a struct that can grow. `CalendarOutput::chosen` is also set when the same date is chosen again, for a popup that closes then.

The first days of the week and the English names are from CLDR 48, the other English words from React Aria. As with all of `Strings`, other languages are the app's.

## Tested

- `tests/calendar.rs` in `bisque-ui`, `date`, `calendar` and `locale` tests in `bisque-core`: CAL1 to CAL26. Dates are compared with a plain count of every day of 9999 years, and random calendars with a plain model. Both calendars are on the bench. Forty-five planted bugs in `calendar`.
- `spec/ported/calendar.tsv` has a verdict for 409 reference tests.

## Follow-ups

- Issue 13: ranges, DateField, DatePicker.
- No invalid state: an app says it beside the calendar.
- No other calendar systems, no years before 1, no views of weeks or days, no list of months or years; for the last an app has `go_to`.
- Not heard yet with a real screen reader.

## References

- APG date picker dialog and date picker combobox; React Aria `useCalendar`, `@internationalized/date`; Zag `date-utils`; CLDR 48.
