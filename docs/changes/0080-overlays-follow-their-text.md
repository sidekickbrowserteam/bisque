# 0080: Overlays follow their text

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0080-*`

## What

When the text in an open dialog, popover, hover card, tooltip or toast gets longer or shorter, it is as large as one opened with that text.

## Why

- "Saving" that became a sentence wrapped in the width of "Saving": a tall, thin box. Left open in 0079.

## How

- Another height is another content: it is measured again on the next frame, as when the window changes (0079).
- That frame is laid out twice and only the second is shown (`request_discard`, as menus do), so nothing flashes. Events go to the first only.
- The height while it is measured doesn't count: it may differ from the one it is shown with, and then it would be measured on every frame.

## Tested

- `overlay_layout.rs`: four overlays through six changes of text against fresh ones; typing and pressing in a dialog that grows; one measuring for a change; the focus of a dialog that changed while closing. Matrix OL8, four planted bugs in `overlay-layout`.

## Learned

- After `request_discard`, egui counts whatever is drawn in that pass as invisible. The focus was decided again in the second pass, found no control in a dialog that had just opened, and went to the dialog itself. Now it is decided once a frame. Found by the random test of dialogs on GitHub: run here were only the tests of layout.
- The first version did measure for ever. No test of sizes showed it; one that counts did.

## Follow-ups

- A change that leaves the height as it was isn't noticed: with something in it that fills the width, a shorter text leaves the overlay as wide as before.
