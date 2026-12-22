# 0037: Lists keep their height

- **Date:** 2026-12-22
- **Phase:** 2, group 7, follow-up
- **Status:** done
- **Commits:** see `git log -- docs/changes/0037-*`

## What

- `Grid`, and `ListBox` and `Tree` with rows laid out by need, are always as high as their rows, up to `max_height`. Before, they could shrink to one row.

## Why

- Reported from the gallery: no rows were visible in the tables. All four grids there were 28 to 43 points high, their header and at most half a row. The big List box and Tree shrank to 64 points in some windows.

## How

- egui's `ScrollArea` takes no more height than is left where it is, but at least `min_scrolled_height`. In a flowing layout, or low in the window, little is left. The Grid had set that minimum to 0; List box and Tree had egui's 64. It is now the height the list wants.
- A list low in a small window therefore runs past its edge instead of shrinking, as our `ScrollArea` with a `max_height` already did. Put it in a scroll area, or give it a lower `max_height`.

## Tested

- `lists_keep_their_height_wherever_they_are` measures every grid, list box and tree in the gallery in three window sizes. Matrix: LH1.
- Planted bugs: 3 of 3 caught.
- Probe: 34 of 35. P33 (Grid) failed because another program's fullscreen window held the focus; to be repeated.

## Learned

- The Grid's own tests put it at the top of a roomy window, and the gallery's test only used keys, which work on a grid nobody can see. Checking a page's tree is not checking that it can be seen: sizes need a test in a real layout.

## Follow-ups

- A way to fill the height that is left, for a list that is the whole of a panel.

## References

- egui `ScrollArea::min_scrolled_height`; record 0032 (ScrollArea).
