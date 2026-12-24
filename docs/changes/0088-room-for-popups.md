# 0088: Room for popups

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0088-*`

## What

- Tests for where every kind of popup goes: each side and alignment, too little room, no room on any side. This closes P14 in the coverage plan.
- Fixed, found that way:
  - A popover, hover card or menu too wide for the left and the right of its trigger, and too long for above and below, hung out of the window. Now it goes above or below and scrolls; with less than 120 points there, a popover or hover card goes over its trigger.
  - A tooltip with no room on any side was moved into the window up and down, but not sideways.
  - A tooltip that opened again was seen for one frame in the wrong place.
  - A Combobox or Autocomplete list that was scrolled when it closed opened scrolled, with the current option out of view.
  - The last rows of such a list lower than 64 points could not be scrolled into view.

## Why

- P14 was tested in the core, which places a rectangle. What the components make of it was tried on their default side only.
- What has the focus has to be seen (WCAG 2.4.11), also in a window of 320 by 256 points (1.4.10).

## How

- The tests work out the expected place from the trigger's rectangle. They open each popup with the keyboard, look at every frame, and walk through all its rows.
- When no side fits, the core takes the one with the least cut off. That can be the left or the right, where scrolling doesn't help. The overlay and the menus now see that and ask for above or below.
- A tooltip with another size than it was placed with is laid out again before it is seen, as overlays are (0084).
- A list sets its scroll position whenever it opens: egui remembers the old one. It also tells egui its height, as egui makes no scroll area lower than 64 points by itself.

## Tested

- `placement.rs` (6); matrix PL1 to PL6, eight planted bugs in `placement`. Three older ones follow the changed lines.
- Not tested: a scale other than 1, and popups with a search field.

## Learned

- A test that opens a popup once misses what it remembers from the last time. Both the tooltip and the list were right the first time.

## Follow-ups

- Content of a fixed width that is wider than the window is cut off at the side: popovers scroll up and down only.
- To decide: a long list or menu with too little room above and below goes beside its trigger. Base UI does that for popovers and submenus, but keeps the lists of Select and Combobox and the menu of a button above or below, where they scroll.

## References

- `spec/coverage-plan.md`, P14; records 0069, 0077 and 0084; Floating UI `flip`, `shift`, `size`; Base UI `internals/constants.ts` (`DROPDOWN_COLLISION_AVOIDANCE`), `useAnchorPositioning.ts`.
