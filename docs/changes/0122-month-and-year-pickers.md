# 0122: Month and year pickers of a calendar

- **Date:** 2026-12-26
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0122-*`

## What

- `CalendarParts::month_picker` and `CalendarParts::year_picker` give the months and the years to go to, for a `Select` or whatever else the app shows them in. They work in a `Calendar` for a date or a range, and in the popups of the date pickers.
- The calendars of the gallery have both between the arrows, in a row as wide as the days. One that shows two months keeps its title.

## Why

The owner missed it: with the arrows alone, a date of birth is hundreds of presses away. Until now an app could build this with `go_to`, but had to work out the years, the limits and the names itself.

## How

- **As React Aria does it.** `CalendarMonthPicker` and `CalendarYearPicker` hand a name, the items and the value to a function that shows a select. So the calendar stays without a look, and the list has all that `Select` can do: typing a name or a year, the arrows, a screen reader.
- **20 years around the current one,** moved by the limits, as there. The app says how many: with 120 and a maximum of today, a date of birth is one choice.
- **A month without a day to choose is disabled.** React Aria offers it and goes to the nearest day that is allowed.
- **Going to a month chooses nothing.** The current day moves to the same day there, or the last one, and the month is said as with the arrows. The focus stays on the list's button.

## Tested

CAL27: the cases of React Aria, the limits, a disabled calendar, two months, a list inside the popup of a date picker, and any limits by random test. Five planted bugs in group `calendar`.

## Learned

The first row was wider than the days, and in a narrow window it went under the panel beside it. `no_control_hides_under_the_side_panels_at_any_width` found that.

## Follow-ups

None.

## References

- [React Aria: Calendar, month and year pickers](https://react-aria.adobe.com/Calendar)
- [Ark UI: date picker](https://ark-ui.com/docs/components/date-picker), with views of months and of years instead
