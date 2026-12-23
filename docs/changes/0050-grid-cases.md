# 0050: Grid: the reference tests, column limits

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0050-*`

## What

- `Column::at_least` and `Column::at_most`: limits for a column's width. The other columns share what it leaves or needs.
- A grid of several rows says how many are selected ("3 rows selected.", "All rows selected.", "No rows selected.") when a change goes beyond the current row. `Strings::rows_selected`, `Selection::is_several`.
- The ledger `spec/ported/grid.tsv`: none of 711 reference tests open.

## Why

- Coverage plan, step 2. Screen readers say whether the current row is selected, but not what a range, Ctrl+A or Escape did to the others.

## How

- `grid::column_widths` shares the room as CSS flexible lengths do: columns that a share doesn't fit are settled first, on the side that is off by more, and the rest is shared again.
- React Aria also names the row that changed. Here the screen reader says that of the current cell already, so only the number is announced.

## Tested

- `tests/grid_cases.rs` (36), two in the core, one of them 20,000 random sets of columns; matrix GC1 to GC11.
- Planted bugs: group `grid-cases`, 16.
- Not tested with a real screen reader or touch screen.

## Learned

- A default limit must give way to one the app sets: "at most 60" was first ignored for the built-in least of 80.
- Verdicts given by row number need a second look beside the tests' names: about twenty were wrong or not covered.

## Follow-ups

- Not built, marked in the ledger: dragging rows, resizing columns by hand, rows that open, cells that span columns and grouped headers, a footer and sections, rows of different heights.
- Differs on purpose: disabled rows are passed over; the arrows stop at the ends of a row; the current thing is a cell, never a row; Tab leaves the grid, Enter or F2 goes into a cell; the headers of an empty grid still sort; no long press to start selecting.

## References

- React Spectrum `TableTests.js`, `TableSizing.test.tsx`, `TableUtils.test.js`, `EditableTableView.test.tsx`; React Aria `Table.test.js`, `GridList.test.js`, `useGrid.test.js`, `useTable.test.tsx`; APG data grid and layout grid tests; CSS Flexible Box, 9.7. Ledger `spec/ported/grid.tsv`.
