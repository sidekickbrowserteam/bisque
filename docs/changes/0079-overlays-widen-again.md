# 0079: Overlays widen again

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0079-*`

## What

A dialog, popover, tooltip or toast that got narrow with its window is as wide as before when the window is wide again.

## Why

- It stayed narrow until it was closed: 211 points instead of 469 after zooming to 200% and back. Found by the test for a scale that changes while one is open, the last open part of P7 in the coverage plan (issue 4).

## How

- egui offers an area the width it had last frame. Text that wrapped to fit fills that width, and nothing makes it wider. When the width of the window changes, the content gets the first frame's width once more, in a sizing pass, so that what fills the width doesn't grow with it.
- Not `Area::sizing_pass`: it hides the area for a frame, and hidden controls lose the focus.

## Tested

- `overlay_layout.rs`: four overlays in three places through five scales, by another screen and by a zoom; a dialog with a line across. Matrix OL7, two planted bugs in `overlay-layout`.

## Learned

- None.

## Follow-ups

- Text that gets longer while one is open wraps at the width it had. Menus already widen.
