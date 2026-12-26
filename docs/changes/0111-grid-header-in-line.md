# 0111: A Grid's header moves with its rows

- **Date:** 2026-12-26
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0111-*`

## What

While the wheel scrolls a `Grid` sideways, its header is in line with its rows on every frame. It was one frame ahead of them, by some points.

## Why

A follow-up of 0102. The columns seemed to come apart while they moved.

## How

egui turns the wheel after the content of a scroll area is drawn. The header was drawn after the rows, at the offset for the next frame. Now it takes the offset the rows were drawn with.

## Tested

- `grid_resize.rs`: matrix COL24, frame by frame, in both directions and to both ends. One planted bug more in group `grid-resize`.

## Follow-ups

None.

## References

- 0102 (resizing columns), 0035 (Grid).
