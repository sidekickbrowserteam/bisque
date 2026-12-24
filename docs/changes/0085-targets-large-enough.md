# 0085: Targets large enough to press

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0085-*`

## What

Every pointer target in the gallery is at least 24 by 24 points or has room around it, and a test checks it on every page and in what opens there.

- The cross of a tag or chip takes a press in 24 by 24 points; it was 16 by 18. It looks the same.
- In a narrow card the field of a number field gives way. Its increase button was cut off: 12 points of it were left in a window 700 wide.

## Why

- WCAG 2.2, 2.5.8 Target Size (Minimum), row P9 of the coverage plan (issue 4). The lint has a rule for it, but nothing used it on the gallery.

## How

- The test reads the rectangles egui tests a press against. The accessibility tree has what is drawn, leaves out parts such as a scroll bar, and doesn't say what lies on top of what.
- A square of 24 points has to fit where nothing lies on top. Otherwise a circle of 24 on the centre of the target may meet no other target, and no circle of another small one. A tag counts for the cross in it: the lint skips nested targets, this test doesn't.
- It opens every popup that a click or Down opens, and what opens from there: a new one is checked without a change to the test. Hover cards, toasts, the context menu, the bars that come and go, and the clear button of a select are opened by name.
- Not targets of their own: text that can be selected; a scrolling region (a press only gives it the focus); a slider's thumb (note 1 of the criterion: a slider is one target); the surface of a popup; a grid cell while the field in it is being edited.
- One exception, "user agent control": the scroll bars egui draws in lists, trees, grids and menus. Those of a `ScrollArea` are checked.
- The larger cross lies in a child `Ui` over the tag's padding, so the tag keeps its size.

## Tested

- `gallery.rs`: every page 1180 and 700 points wide and right-to-left, about 900 targets; popups in the first of these. The check itself, and a press beside the cross. Matrix GA15 to GA17, three planted bugs in `targets`.

## Learned

- The bars of the scroll areas (10 points) and the edges of the side panels (6) pass only by the room around them.

## Follow-ups

- The sign on a stepper is text that can be selected: the press works, but a drag marks it. The other controls turn that off.
- egui's bar at the bottom of a grid lies over part of its last row.

## References

- WCAG 2.2, 2.5.8: https://www.w3.org/TR/WCAG22/#target-size-minimum
