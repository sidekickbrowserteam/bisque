# 0055: Toasts: the reference tests, updating one

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0055-*`

## What

New: `Toasts::update` ("Saving…" becomes "Saved"), `close_all`, `set_max_visible`, `label`. The ledger `spec/ported/toast.tsv`: none of 266 reference tests open.

Fixed, each seen failing first:

- Escape with the focus on the region closed the toast in its middle, not the newest, and lost the focus.
- A modal dialog made toasts unusable: no click reached them, F6 was pulled back, Escape closed the dialog.
- With toasts showing, Tab at the end of a modal dialog got stuck instead of going round.
- After closing one with the mouse the focus went to the next toast, which stopped the timers of all.
- A focused toast closed from code left the focus nowhere.
- Shift+Tab out of the toasts, and Tab past the last, didn't go back to where F6 had come from.

## Why

- Coverage plan, step 2.

## How

- The toasts' layer is above dialogs (`Order::Tooltip`).
- F6 notes the visit in the overlay host: while it lasts, a dialog's trap and Escape leave the focus and the key to the toasts. Tab at either end is decided there too, before egui reads it.
- A modal layer turns Tab round by itself, from its own list of what takes the focus.

## Tested

- `tests/toast_cases.rs` (20, one with 1200 random steps); matrix TS1 to TS6.
- Planted bugs: group `toast-cases`, 16.
- Not tested with a real screen reader or touch screen.

## Learned

- egui's modal layer blocks what is below it, not what is above: anything that floats above takes part in Tab.

## Follow-ups

- Not built: swiping a toast away, a toast at a widget.
- With two regions on a page, F6 goes to the first one shown.

## References

- Base UI `toast`; Radix `toast`; React Aria `useToast`, `useToastRegion`; React Spectrum `ToastContainer`; WCAG 2.2.1. Ledger `spec/ported/toast.tsv`.
