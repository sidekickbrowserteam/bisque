# 0106: A range of dates

- **Date:** 2026-12-25
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0106-*`

## What

- `Calendar::range(label, &mut Option<DateRange>, today)`: the calendar of 0101 for a range of dates, with keys, two clicks, a drag, a finger that is held, or an assistive technology.
- `bisque_core::DateRange`: two dates, the first never after the second.
- `CalendarDay` also says `in_range`, `range_start`, `range_end` and `preview`; `CalendarOutput` and `CalendarParts` say with which day a range `began`.
- For ranges only: `can_end` (at least three nights, at most fourteen), `across_unavailable`, `give_up_on_leave`.
- `Strings` has four sentences more. The gallery's Calendar page has a range.

```rust
let out = Calendar::range("Stay", &mut stay, today).months(2).can_end(|from, to| from.number().abs_diff(to.number()) <= 14).show(ui, |ui, cal| { /* as for one date */ });
```

## Why

- Issue 13: a stay, a report from one day to another. Two calendars for it are twice the work for who uses them.

## How

- **One component, two kinds of value.** `Calendar<'a, V>`; all but the value is shared, and what only makes sense for ranges can't be called on the other. The machine for one date is unchanged; that for a range is around it.
- **As React Aria does it:** the first press begins, the current day is the other end until the second one. Enter goes on to the next day, so that a screen reader's user hears that more is expected. Going elsewhere chooses what is shown. Days behind an unavailable one are disabled while a range is being chosen, not before.
- **Escape** is the calendar's as long as there is something to give up, with its repeats: a dialog around it closes with the next press.
- **A calendar that goes away with its popup chooses nothing**, unlike one that is left.
- **The pointer is read event by event,** since a slow frame can hold a whole drag. The day under it is computed from where the month was drawn, not from the days' widgets: during a drag egui tells only the widget it began on.
- **A finger** scrolls unless it was held on a day for 0.2 seconds, as in React Aria.
- **The ends can be dragged** only if the range could be chosen as it is. Otherwise it would jump.
- **In a row that wraps,** a month that doesn't fit goes into the next line. It ran out of the row before, also in the calendar for one date.
- **A range has no way to be cleared** by the user: the app sets `None`, as with one date.

## Tested

- `tests/range_calendar.rs`, `calendar/range/tests.rs`, `date` and `locale` tests, `every_frame.rs`: RCA1 to RCA19. Random keys and clicks against a plain model, random input of every kind, and random use of the machine: what is chosen could always be chosen. On the bench as "calendar range". 47 planted bugs in `calendar-range`.
- `spec/ported/calendar.tsv` has a verdict for 83 more reference tests, those of React Aria's `RangeCalendar`.

## Follow-ups

- Issue 13: DateField, DatePicker.
- No invalid state, as in 0101.
- Not heard yet with a real screen reader, and not tried with a real finger.

## References

- React Aria `useRangeCalendar`, `useRangeCalendarState`, `useCalendarCell`; Zag `date-picker`; record 0101.
