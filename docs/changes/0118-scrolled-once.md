# 0118: Scrolled once, and back from the first menu

- **Date:** 2026-12-26
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0118-*`

## What

- A control that Tab brings into view is scrolled to once. It went twice as far as it had to, where scrolling isn't animated; in a small window past the control.
- Tab out of an open list to a control below the fold brings that control into view. Where scrolling is not animated the page went to the button of the list.
- The same for a control in a cell of a Grid.
- Toasts still know where the focus was before them when a dialog opened over them meanwhile. It was lost with the last toast.
- A modal dialog that opens from a dialog under another one is above both, and at rest. It was painted anew for ever, by turns above and below.
- A press on a field just as a dialog opens no longer leaves the focus in the field while that is held.
- Shift+Tab out of an open menu whose button is the first control goes round to the last one. The focus was lost.

## Why

- Found by 9,000 storms with the new components (#62): 18 with a fault. 8 of them were the double scroll and the menu; fixing those showed the others.

## How

- The control asks to be shown, and a pass later the scroll area asks for whatever has the focus, for egui's own widgets. egui draws a pass behind while it scrolls, so the second request was for where the control had been, and was added. Now the area leaves it to a control right in it that has asked (`has_asked`).
- Tab out of a list moves the focus twice in one pass: to the button of the list, and on. The area asked for the button after the next control had asked for itself, and the last request counts. A pass later the area asked for the right one, which hid it; with `has_asked` that stopped, and the storms found it. The area no longer asks for what has lost the focus.
- A Grid shows the cell of the control that got the focus, a pass later. It now says so (`shown_by_cell`), and the area leaves it to the Grid.
- The toasts took the focus in the dialog, or nothing while that closed, for the place before them. They keep the earlier one until the focus is on the page again.
- egui puts a sublayer right above its parent in every pass, and the overlay moved itself to the top again. When one that keeps the focus inside opened between the two, it is no sublayer now.
- The dialog took the focus back in every pass, and the field that was held took it again after. A field below a modal dialog is let go now, as one that is disabled was (`let_go_disabled`).
- egui goes back from the first control to the last one it saw: an item of the menu that closes. The host now goes to the last control that stays.
- The other ten were gaps in the rules of the storm app: what is wider than the window can't be scrolled to; a dialog doesn't scroll, up or down; what is typed in a field is taken when the focus leaves it; the app disabled or removed what the focus would go back to; a popover shown again over a dialog closes; the context menu of something disabled has nothing to give the focus back to; a press a frame after the click that opens a dialog comes before it is on the screen.

## Tested

- SA12 (how far it goes), CO26 to CO32 (CO32 for what 0104 does, which only a field of ours tested before). Seven planted bugs in `storms`.

## Follow-ups

- None.

## References

- WCAG 2.4.3, 2.4.11; `egui::ScrollArea` (`Prepared::end`).
