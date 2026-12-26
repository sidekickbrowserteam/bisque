# 0112: Tab that goes round, and a search with hardly any room

- **Date:** 2026-12-26
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0112-*`

## What

- Tab from the last control of a dialog to the first (and Shift+Tab the other way) shows the focus ring and scrolls the control into view, also when the pointer was used before.
- Tab onto a control in a cell of a `Grid` that is itself scrolled off the page brings it into view.
- Back from the toasts, the focus goes to what opened the popover or list it was in, when that is closed meanwhile. It was lost.
- A `Select` with a search field in a very small window is no longer laid out twice on every frame.

## Why

Found by longer storms (issue 56).

## How

- The host takes that Tab out of the input, so that egui doesn't move on from there. What tells the keyboard from the pointer never saw the key. The host now says so.
- A popup above its button keeps the height it had, so that its search field doesn't move with each option that goes. With that height it had no room above, and went below; there it was lower, fitted above again, and so on. When it has to go below, its old height is now forgotten.
- egui scrolls a control into the part of the rows that the page shows. With none on the page the sum came out wrong. A control in a cell no longer asks for that: the `Grid` brings the cell into its own view and has the page show it, as it does for its current cell.
- A list of a `Select` that Tab leaves doesn't hold the focus itself, so nothing was remembered of where it came from. Now its trigger is.

## Tested

- `combined.rs`: matrix CO23 to CO25. Five planted bugs, group `storms`.

## Learned

- Two more changes to the `Select` looked needed. The storms ran 9,000 times without them and found nothing, so they are not in it.
- Two faults the storms still found are the app's own doing, and the storms now know them: a popover shown again under a dialog closes at a press in the dialog, and a menu on a disabled list has nothing to give the focus back to.

## Follow-ups

None.

## References

- 0104 (components together), 0110.
