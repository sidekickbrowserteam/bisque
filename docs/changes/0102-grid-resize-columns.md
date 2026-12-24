# 0102: Resizing the columns of a Grid

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0102-*`

## What

- The user can resize a Grid's columns by mouse, touch, keys and assistive technology: `Column::resizable(true)` and `Grid::widths(&mut ColumnWidths)`.
- The end of a header is a handle of 24 points. The app draws it (`GridHeader::handle`); a double press on it fits the column to its content.
- `GridOutput::resized` says when a resize is over and there is something to save, `resizing` which column it is.
- `GridHeader::text`, `GridHeader::needs`, `GridCell::needs` and `Grid::content_width` say how wide things have to be, for fitting. `Column::key` names a column for its saved width.
- New words in `Strings`: `resize_column`, `column_width`, `resize_hint`.
- Grids without `widths` are as they were.

## Why

- A line of issue 8. Records 0035 and 0050 left it.

## How

- **The app owns the widths**, as it owns the sort order and the selection. React Aria offers both ways. Kept in the grid they would be gone with it, and the app would need another way to save, set and clear them. They are kept by the columns' keys, so a column that moves, or goes and comes back, has its width.
- **The columns before the edge get the width they have**, those after it go on sharing the rest (React Aria). Else the start of the dragged column would move.
- **The widths change while the edge is dragged**, before anything is laid out, so the edge is where the pointer is on the same frame. The place is worked out from the start of the first column, not added up from movements: scrolling, limits and a slow frame don't add an error.
- **Scrolled to its end, a column that gets narrower leaves less to scroll.** The view would move, the pointer would be further along the column, and it would get narrower still. So the content keeps its width until the edge is let go.
- **Handles reach 4 points over the edge into the next header**, and 20 back. A column without a least width of its own is at least 52 wide: 24 of its header are free to sort by. Where several edges are in one place, the last one is taken: a closed column can be opened again.
- **F2 on a header goes to its handle**, Enter too if the column doesn't sort. The handle is a control in the header's cell, as any other there. Enter keeps the width, Escape gives the old one back. In React Aria Escape keeps it; here it undoes, as in an edited cell. Tab keeps it and goes on.
- **The handle is a slider** for assistive technologies (React Aria), not a splitter: a slider's value can be set. The step is 10 points. Nothing is announced: a screen reader reads the value of the slider that has the focus, and a drag changes one that hasn't.
- **Fitting measures only what is there**: the header and the rows in view, on the one frame it is asked for. egui knows how wide a text would be without cutting it, so nothing is laid out for it. For rows out of view the app can say (`content_width`).

The other way was a handle between the headers. It would be a child of the header row that is no header, and the arrows would have a stop more for each column.

## Tested

- `tests/grid_resize.rs`, `grid/resize/tests.rs` with two property tests, every-frame and gallery tests. Matrix: COL1 to COL23. The 43 tests for resizing in the ledger have a verdict; ten of them differ, with the reason.
- 38 planted bugs in `grid-resize`. The first run said that all were caught, but five tests failed without any bug too. The next one missed three, which got tests.
- 10,000 rows of 12 columns, on GitHub's Linux: 1.70 ms a frame while an edge is dragged, 1.55 ms with only the pointer moving, 1.50 ms without `widths`. Only the rows in view are laid out, once a frame.
- Not covered: a real screen reader, a real finger.

## Learned

- **Right-to-left, columns wider than the grid were drawn beside their headers.** egui's `set_min_size` makes room on the side the layout starts from, so the rows went as far to the left as there was to scroll. Fixed, for all grids.
- **While the wheel still scrolls sideways, the header is one frame ahead of the rows**, by some points: egui scrolls after the rows are drawn. That was so before, and is left.

## Follow-ups

- The view doesn't scroll by itself while the pointer is past its end during a drag; the edge goes on, out of view.
- A header doesn't say with the pointer alone how to resize without dragging (WCAG 2.5.7): a double press fits, anything else is the app's, as a menu that calls `ColumnWidths::set`.
- The header that is a frame ahead of the rows while the wheel scrolls.
- No widths in percent and no weights for columns that share.
- Reordering columns.

## References

- React Aria `useTableColumnResize`, `TableColumnLayout`, `tableResizingTests.tsx`; React Spectrum `TableSizing.test.tsx`; APG Window Splitter and Grid; WCAG 2.2, 2.5.7 and 2.5.8.
- Records 0035, 0050.
