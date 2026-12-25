# 0107: Date field

- **Date:** 2026-12-25
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0107-*`

## What

- `DateField`: a date typed part by part, month, day and year, in the order of the language.
- `bisque_core::DatePattern`: how a date is written in numbers in 766 locales of CLDR 48, or as the app writes it (`d.M.y`), to text and back.
- `bisque_core::datefield`: what the keys do, without a user interface.
- `Strings` has the names of the parts and what is wrong with a date. The gallery has a Date field page.

```rust
let out = DateField::new("Birth date", &mut date, today).max(today).show(ui, |ui, field| {
    field.segments(ui, |ui, part| drop(ui.label(&*part.text)), |ui, between| drop(ui.label(between)));
});
if out.committed { /* save it */ }
```

## Why

- Issue 13: a birthday is typed, not looked for in a calendar. In a text field nobody knows whether `3/2` is in February or in March.

## How

- **One egui focus per part,** as in React Aria: a screen reader says "month, Birth date, 12 – December" by itself.
- **The value follows every key.** `None` while a part is empty; `202` on the way to `2026` is the year 202. So there are three signals: `editing`, `settled` (the date when it was last whole, for a calendar beside it and for limits) and `committed` (the focus left: save it now). Nothing is called wrong that is still being typed.
- **February 30** can be there while the field has the focus, as the month may come next. The value is the last whole date until then; when the focus leaves, the day becomes the last of its month, and that is said.
- **Tab is read by the field.** A slow frame can hold a whole date with its Tabs; egui would see one of them.
- **Nothing moves:** a part is as wide as its widest number, in the font that the app names.
- **Right-to-left** is a matter of the pattern, not of the language: Arabic writes dates from right to left, Hebrew and Persian don't.
- **Pasting** takes ISO 8601 or the order of the field, with a year of four digits. Nothing is guessed.

## Tested

- `tests/date_field.rs`, `datefield/tests.rs`, `datepattern/tests.rs`, `every_frame.rs`: DF1 to DF22, with random input for the machine, the widget and the parser. On the bench as "date field". 67 planted bugs in `date-field`.
- `spec/ported/datefield.tsv` has a verdict for 200 reference tests, those of React Aria's `DateField` and `DatePicker`.

## Follow-ups

- Issue 13: DatePicker. Times and other calendar systems: only if someone needs them.
- Not heard yet with a real screen reader, and not tried with a real finger or a keyboard on the screen.

## References

- APG date picker spin button; React Aria `useDateField`, `useDateFieldState`, `useDateSegment`; Zag `date-input`; Unicode CLDR 48; record 0101.
