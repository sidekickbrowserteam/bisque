# 0051: NumberField: the reference tests

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0051-*`

## What

Fixed:

- "1,234.56" pasted into a field of a comma-decimal locale was 1.23456; there "0.125" was 125 and "1234.567" was 1,234,567. Of two kinds of separators the last is now the decimal point, and a lone dot groups only where thousands can be meant.
- A refused character moved the caret or dropped the selection.
- Letting go of a step button took the focus from the field.
- A finger that scrolled with a step button under it changed the value. It steps when lifted now, or once held.
- The step buttons looked at the value, not at what was typed.
- Leaving an untouched field replaced a value finer than its text.
- Disabling a field while a button was held only paused the hold.

New:

- `NumberField::any_number` (numbers between the steps are kept) and `NumberField::decimals`.
- `NumberField::percent` shows percents too: 0.5 is "50%", typed with or without the sign. It read "50%" but showed 0.50, and "50" was fifty.
- Digits of 17 more scripts and Han, Arabic separators, Unicode signs and direction marks are read.
- The ledger `spec/ported/numberfield.tsv`: none of 811 reference tests open.

## Why

- Coverage plan, step 2. A number misread in silence is the worst a number field can do.

## How

- `number::parse` first rewrites the text with ASCII digits and signs, then decides which sign is the decimal point (`effective_decimal`).
- `Bounds` has `any` and `digits`; the widget sets them. The text is committed only if it differs from what the field wrote itself.

## Tested

- `tests/number_cases.rs` (17), nine new unit tests, the random round trip now also with percents and unsnapped numbers; matrix NN1 to NN9.
- Planted bugs: group `number-cases`, 25.
- Not tested with a real screen reader, touch screen or input method.

## Learned

- egui surrenders a text field's focus when a click elsewhere ends, so focusing it on the press isn't enough.

## Follow-ups

- Not built, marked in the ledger: changing the value by dragging, currencies and units, rounding modes and scientific forms, a small step with Alt.
- Differs on purpose: the value changes on Enter, on leaving and by steps, not with each key; values stay in the range; numbers are shown with Latin digits; "1.234" is a thousand in a comma-decimal locale.

## References

- Base UI `number-field` tests; React Spectrum, React Aria and React Stately `NumberField` and `useSpinButton` tests; `@internationalized/number` `NumberParser.test.js`; APG spinbutton tests. Ledger `spec/ported/numberfield.tsv`.
