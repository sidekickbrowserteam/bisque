# 0109: Date range picker

- **Date:** 2026-12-25
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0109-*`

## What

- `DateRangePicker`: two `DateField`s and a button that opens a `Calendar::range` in a popup. The value is an `Option<DateRange>`.
- `Strings::start_date_of`, `end_date_of` and `range_reversed`. The gallery's Date field page has one.

```rust
let out = DateRangePicker::new("Trip", &mut trip, today).min(today).calendar(|c| c.months(2)).show(
    ui,
    |ui, picker| { /* picker.start(..), picker.end(..), picker.button(..) */ },
    |ui, calendar| { /* calendar.previous(..), next(..), month(..) */ },
);
if out.committed { /* save it */ }
```

## Why

- Issue 13. Two `DatePicker`s next to each other can't do it: neither knows of the other day, and a range is chosen in one calendar.

## How

- **The fields are like one.** Each `DateField` knows the part before and after it. The arrow keys, Backspace and typing go on there, and the rest of a text typed in one frame too.
- **A range or nothing.** `DateRange` can't have its last day before its first, so the value is `None` then, and with one day alone. The days stay in the fields. React Aria hands the app a reversed range and calls it invalid.
- **What is wrong is said at the field it is about.** A last day before the first as soon as it is typed; a missing one when the focus has left both, and not while the calendar is open. React Aria says nothing of a missing one.
- **`reset`** is there because `None` is also the value of one day alone: the app setting `None` again changes nothing.
- **Shift+Tab out of a `DateField`** onto another component, and Escape in the very next frame: the focus stays where Shift+Tab went. It went back to the field, as the field moves the focus itself and `host` did not know. A single field had this fault too.
- **The popup** is that of `DatePicker`, moved into `Opener`.

## Tested

- `tests/date_range_picker.rs`: DRP1 to DRP17, with random input. On the bench as "date range picker". 45 planted bugs in `date-range`.
- `spec/ported/daterangepicker.tsv`: 80 tests of React Aria, none open.

## Follow-ups

- Not heard yet with a real screen reader, and not tried with a real finger.

## References

- React Aria `useDateRangePicker`, `useDateRangePickerState`, `useDatePickerGroup`; records 0101, 0106 to 0108.
