# 0065: ListBox: the reference tests

- **Date:** 2026-12-24
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0065-*`

## What

New:

- `Item::description`: more about an option than its name, read out after it. In lists, selects, comboboxes, trees, tag groups and grid rows.
- `ListBox::keep_on_escape`: Escape doesn't clear the selection, and is left for the dialog around the list.

The ledger `spec/ported/listbox.tsv`: 210 reference tests, none open. No bug was found: all new cases about existing behaviour passed at once.

## Why

- Coverage plan, step 2. An option that shows a second line had no way to tell a screen reader about it.

## How

- The description is on the item, beside its name, so everything that shows a `Collection` has it.
- `select.rs` no longer looks for a finger on its clear button itself: since 0057 `press` ignores presses on any control inside another. Its planted bug went with it; those of `press` and the tests of the clear button stay.

## Tested

- `tests/listbox_cases.rs` (8); matrix LC1-6. The description is tested in a list only; the others write it in the same way.
- Planted bugs: group `listbox-cases` (3).
- Not tested with a real screen reader or touch screen.

## Learned

- Shift+End without Ctrl: with selection that follows the focus React Aria selects only the last option; APG changes nothing where moving doesn't select. Ours does both.

## Follow-ups

- Not built: options in a grid, dragging options, a long press to choose in a list with actions (a tap chooses, a double tap acts).
- `keep_on_escape` for the grid, the tree and the tag group (React Aria has it there too).

## References

- APG listbox (scrollable, grouped, rearrangeable); React Aria `ListBox`; React Spectrum `ListBox`. Ledger in `spec/ported/`.
