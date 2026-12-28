# 0143: A finger that scrolls presses nothing

- **Date:** 2026-12-28
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0143-*`

## What

- A press by finger ends without effect once a scroll area (or a window) takes the finger and it has moved more than 6 points.
- A tab is chosen when the finger is lifted. A mouse still chooses it on press.

## Why

Found while trying Android (#15). Scrolling a page with the finger on a button pressed the button: it moves along with the finger, so
the finger is still over it when it is lifted. The same for checkboxes, switches, links and everything else that is pressed. Tabs changed
as soon as they were touched.

## How

- **As a browser does it:** `pointercancel` when the page takes the finger. egui says who has it (`dragged_id`).
- **Only when something takes it.** Where nothing scrolls, a finger that moves within a button still presses it.
- **6 points,** as egui has it for clicks and the lists here had it already.
- The guards of its own that the list box, the tree and the grid had against this are gone: the press does it for them.
- The place where the finger came down is kept by the press: egui has forgotten it in the frame of the release.

## Tested

- `touch_scroll.rs` (PR27, PR28), with the moves and the release in one slow frame too.
- Every page of the gallery: one control of each kind is where the finger scrolls from. Nothing may be chosen, opened or reported.
- Six planted bugs.

## Learned

- The tests with a finger that there were only tapped, or dragged what is empty.
- `Harness::event` runs a frame for each event. What comes in one slow frame has to go in by `User::one_frame`.

## Follow-ups

- The finger still gives the focus to what it comes down on, also when it then scrolls. A browser gives it on the tap.

## References

- Pointer Events, `pointercancel`; React Aria `usePress` (`onPointerCancel`, `onDragStart`).
