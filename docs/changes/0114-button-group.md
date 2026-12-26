# 0114: Button group

- **Date:** 2026-12-26
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0114-*`

## What

- `ButtonGroup`: a named group of buttons in a row, or below each other when the row has no room.

## Why

- Dialogs and forms end in a few buttons that belong together. In a narrow window or a longer language a row of them was cut off.

## How

- **The row's width is remembered.** Once it is too wide the buttons go below each other, in the same frame. When there is room for it again they go back.
- **Other buttons, another row.** Below each other their row can't be measured. When their size changes, the row is tried again; that frame isn't shown.
- **Each button stays a Tab stop** (React Spectrum). `Toolbar` and `ToggleGroup` are for the other cases.

## Tested

- `tests/button_group.rs`: BG1 to BG4. On the bench as "button group". 7 planted bugs in `button-group`.
- `spec/ported/buttongroup.tsv`: 16 tests of React Spectrum and React Aria, none open.

## Follow-ups

None.

## References

- React Spectrum `ButtonGroup`; React Aria `Group`.
