# 0064: ScrollArea: the reference tests

- **Date:** 2026-12-24
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0064-*`

## What

Fixed, seen failing first:

- Right-to-left: content that grew or shrank, or an area that was resized, moved away from where it was. Now it stays as far from its start, the right side, as in a browser.
- When the direction changed while it was open, the area showed the end of its lines instead of the start.
- A thumb held when the window lost the focus was still held when it came back, without a button down. The slider had the same.

The ledger `spec/ported/scroll-area.tsv`: 304 reference tests, none open.

## Why

- Coverage plan, step 2.

## How

- egui measures the offset from the left. When the widest offset changes in a right-to-left area, the next pass (at once, the first is not shown) puts it at the same distance from the right.
- A drag needs `press::primary_held`: the button down, and no window that just lost the focus. A drag of a bar starts only with a press in that frame, so a button egui still believes to be down starts none.

## Tested

- `tests/scroll_cases.rs` (9), `tests/slider_cases.rs` (one more); matrix SC1-5.
- Planted bugs: group `scroll-cases`, 7.
- Not tested with a real touch screen or a real change of windows.

## Learned

- egui clears the keys when the window loses the focus, but keeps mouse buttons down.

## Follow-ups

- Not built: scroll snapping, a rubber band at the ends.

## References

- Base UI `scroll-area`; Radix `scroll-area`; React Aria `usePreventScroll`, `getScrollParents`. Ledger in `spec/ported/`.
