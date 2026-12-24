# 0077: A tooltip with no room on any side

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0077-*`

## What

A tooltip that fits on no side of its button lies over it, whole, instead of hanging out of the window.

## Why

- Text that is cut off can't be read (issue 10; left open in 0069).

## How

- 0069 cut it off so that it wouldn't be in the way. It isn't: a tooltip takes no clicks, they go to the button under it.
- Measured first: it happens only in very small windows, 160 by 120 points with the button in the middle.

## Tested

- `overlay_layout.rs`: the exception for tooltips is gone from the test of every place and text; hovering and clicking through one. Matrix OL6, a planted bug in `overlay-layout`.

## Learned

- None.

## Follow-ups

- None.
