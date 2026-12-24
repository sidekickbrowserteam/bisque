# 0083: Anchors that scroll away or go

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0083-*`

## What

- Tests for every popup whose anchor scrolls away or is no longer shown, the last open part of P15 in the coverage plan.
- Fixed, found that way:
  - A Combobox whose field went away with its list open had the list open again when it came back, without the focus.
  - A popover that stays open without its anchor (modal, vetoed, or opened while its anchor is out of view) was out of the window too, with the focus in it. Now it stays at the window's edge.
  - A menu whose row was removed from a grid or tree, for example by its own "Remove", lost the focus. Now the grid or tree has it.
  - When the app stopped showing a popover, its focus came back only with the next input. Now it does at once.

## Why

- A popup nobody sees must not hold the focus (WCAG 2.4.11), and the focus must not get lost with a row.

## How

- The Combobox notes the frame it was last shown in, as Select and the menus do.
- An open overlay whose anchor is wholly out of the window is moved back into it. One that fades out isn't: it leaves with its anchor.
- A grid or tree tells the overlay host which controls went with their rows. Focus that was to go back to such a control goes to the grid or tree, also after a dialog that the menu opened (React Aria does it with its `react-aria-focus-scope-restore` event).
- The host asks for one more frame when an overlay wasn't shown.

## Tested

- `anchor_cases.rs` (9); four of them fail without the fixes. Matrix AN1 to AN9, six planted bugs in `anchor-cases`.

## Learned

- None.

## Follow-ups

- A context menu stays where it was opened when its target is scrolled away.
- A popover the app keeps open opens again when its row comes back into view, as in a list that shows only the rows in view.
- A menu button that goes from a toolbar while its menu is open: the focus goes nowhere.
- A focused control that goes from a dialog, without a popup of its own: the dialog takes the focus with the next frame, but doesn't ask for one.

## References

- `spec/coverage-plan.md`, P15; records 0041 and 0053; React Aria `useCloseOnScroll.ts`, `FocusScope.tsx`, `useSelectableCollection.ts`; Base UI `useAnchorPositioning.ts`.
