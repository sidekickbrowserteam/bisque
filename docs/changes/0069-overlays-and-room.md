# 0069: Overlays in windows too small for them

- **Date:** 2026-12-24
- **Phase:** 2, coverage plan step 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0069-*`

## What

Fixed, each seen failing first:

- A dialog or popover higher than the window was cut off, and Tab went to buttons nobody could see. Now it scrolls, by wheel, by Tab, and by Page Up and Page Down.
- A popover with too little room above and below hung out of the window. Now it scrolls beside its trigger; with less than 120 points there, it goes over the trigger.
- A long tooltip was one line, wider than the window. Now it wraps.
- Several long toasts in a low window pushed the newest one out of it. Now they scroll, the newest in view.

New: `OverlayState::max_size`, the most an overlay can be without scrolling, for apps that keep a title or buttons in place and scroll what is between them.

## Why

- On the web this is CSS (`max-height`, `overflow`), so no library's tests ask for it. In egui nobody else does it.
- Overlays were never on the bench of 0040, which has what is in the page.

## How

- `overlay::fit` puts a scroll area around the content only while it is too high. A scroll area always there would cut off shadows. The content has an id of its own, so that its widgets keep theirs, and the focus, when the scroll area comes and goes.

## Tested

- `tests/overlay_layout.rs` (7); matrix OL1-5. Planted bugs: group `overlay-layout` (6).
- Not tested by eye, with a real screen reader or on a touch screen.

## Learned

- What the web gets from CSS has no reference test. The plan's own cases are where such bugs are found.

- A planted bug showed that the new test measured only what was in view, which is always in the window. It now measures the whole overlay unless it scrolls.

## Follow-ups

- A tooltip with too little room on every side is cut off: over its button it would be in the way.
- Growing past the window shows one frame of the old size.

## References

- React Aria `Popover` (`maxHeight`); Base UI `--available-height`; Floating UI `size`; WCAG 1.4.10, 2.1.1, 2.4.11.
