# 0108: Date picker

- **Date:** 2026-12-25
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0108-*`

## What

- `DatePicker`: a `DateField` (0107) and a button that opens a `Calendar` (0101) in a popup.
- Fixed: the days of a `Calendar` in a dialog were not inside it for a screen reader.
- `Strings::calendar_of`, the name of the button and the popup. The gallery's Date field page has two pickers.

```rust
let out = DatePicker::new("Departure", &mut date, today).min(today).calendar(|c| c.week_numbers(true)).show(
    ui,
    |ui, picker| { /* picker.field.segments(..), picker.button(..) */ },
    |ui, calendar| { /* calendar.previous(..), next(..), month(..) */ },
);
if out.committed { /* save it */ }
```

## Why

- Issue 13: who knows the date types it, who doesn't looks for it. Putting the two together by hand means getting right where the focus goes, which date the calendar shows while one is typed, and one Escape for each layer.

## How

- **Built from the three components,** with nothing of its own but what is between them. What is set for both (limits, taken dates, read-only, disabled) is set once; `field` and `calendar` set up the rest of each.
- **The calendar shows the settled date,** so that it doesn't jump through the year 202 on the way to 2026.
- **The focus goes back to where it was:** to the button, or to the part of the date that Alt+Down was pressed in. The popup does that by itself: planted bugs showed that code for it here was not needed.
- **Modal,** as in React Aria and the APG: Tab goes round in the calendar, and the page behind it is inert.
- **`committed`** is also true when a day is chosen. An app needs only this one to save.
- **Read-only** disables the button, as in React Aria.

- **The days belong to their dialog.** The calendar asked egui for the node of its grid before the grid's `Ui` was there, to know whether anyone listens. egui then hangs the node on the window, and it stays there: no "Departure, dialog" on entering, and with a modal dialog perhaps no days at all. It asks for the node of the calendar now.

## Tested

- `tests/date_picker.rs`: DP1 to DP16, with random input. On the bench as "date picker". 31 planted bugs in `date-picker`.
- `spec/ported/datefield.tsv`: the tests of React Aria's `DatePicker` that were left for later have their verdict, and 17 more.

- A new test on the bench puts every component in a dialog and checks that all of it is inside in the accessibility tree.

## Learned

- `Context::accesskit_node_builder` makes the node if there is none, under the parent known at that moment. Ask only for one whose `Ui` exists.

## Follow-ups

- Issue 13: a picker for a range, with two fields and one calendar.
- Not heard yet with a real screen reader, and not tried with a real finger.

## References

- React Aria `useDatePicker`, `useDatePickerState`; APG date picker dialog; records 0101, 0107.
