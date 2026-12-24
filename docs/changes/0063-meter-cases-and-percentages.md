# 0063: Meter, ProgressBar: the reference tests, percentages per locale

- **Date:** 2026-12-24
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0063-*`

## What

Fixed:

- Percentages were written "25%" in every language. German, French, Spanish, Russian, Swedish and about 30 others write "25 %" (with a no-break space), Turkish "%25", Basque "% 25". Meters, progress bars and percent number fields now do as the locale does.
- "-%25", a negative percentage as Turkish writes it, couldn't be read.
- Decimal and thousands signs now follow the locale data for about 30 more languages and regions (Catalan, Kazakh, Icelandic, Austrian German, Latin American Spanish and so on).

New: `MeterState::text`, the text a screen reader gets, to show beside the bar.

**Changed for apps:** `MeterState` is no longer `Copy` (it has a text). `Separators` has a third field, `percent`.

The ledger `spec/ported/meter.tsv`: 116 reference tests, none open.

## Why

- Coverage plan, step 2. Base UI's `Progress.Value` and `Meter.Value` show the same text as is read out; ours left the app to write it a second time, and differently.

## How

- The forms are from the Unicode locale data (CLDR), listed with `Intl.NumberFormat` for every language and region Node knows.
- `number::format_percent` in the core, used by all three.
- Left as they were: Latin digits everywhere, and the Swiss thousands sign (`’`), which newer data has as `'`. Both are read.

## Tested

- `tests/meter.rs` (15), core `number.rs` with 14 locales, `tests/numberfield.rs`; matrix MP1-3.
- Planted bugs: groups `percent` (5) and `meter-cases` (3).

## Learned

- A region can be three digits: `es-419` is Spanish of Latin America.

## Follow-ups

- Digits of other scripts (Arabic, Bengali, Persian) are read, but Latin ones are written.
- Without a value nothing is read out (React Aria). Base UI says "indeterminate progress".

## References

- React Aria `useProgressBar`, `useMeter`; React Spectrum `ProgressCircle`; Radix `progress`; Base UI `progress`, `meter`; APG meter; CLDR `percentFormat`. Ledger in `spec/ported/`.
