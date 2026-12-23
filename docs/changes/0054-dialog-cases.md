# 0054: Dialog and AlertDialog: the reference tests

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0054-*`

## What

- The ledger `spec/ported/dialog.tsv`: none of 890 reference tests open.

Fixed, each seen failing first:

- In a popover inside a dialog, Escape closed both, and a click on the popover's own text closed it, when the focus had been in a field there.
- Tab moved the focus while an input method was composing.
- A composition that never ended (its field went away) kept Escape and Tab for good.
- `final_focus` was ignored when nothing had the focus at opening.
- A dialog that isn't modal moved from the middle of the window to its trigger; a modal popover without a placement moved from its trigger to the middle.
- An overlay with a `final_focus` whose code stops running took the focus from where the user had gone.

## Why

- Coverage plan, step 2.

## How

- egui drops the focus on Escape and when a press lands on plain text. A dialog's trap then took it to its own first part. It now goes back to where it was, also when that is in a popup opened from the dialog.
- The composition remembers its widget and ends when the focus leaves it. While it lasts, Tab is taken out of the input before egui reads it.
- `FocusScope::gives_back` decides for both ways an overlay can close.
- Where a dialog or popover sits depends on what it is, not on whether it is modal.

## Tested

- `tests/dialog_cases.rs` (23), one more in `tests/popover_cases.rs`; matrix DG1 to DG8.
- Planted bugs: group `dialog-cases`, 10.
- Not tested with a real screen reader, touch screen or input method.

## Learned

- A nested overlay needs a test with the focus on something other than its first part or its trigger: both hide a trap that pulls to the wrong place.

## Follow-ups

- No hidden close button for screen readers on touch screens (React Aria, Ariakit have one): Escape works with a keyboard; give a dialog a close part.
- A disabled close part is a `Button` with `request_close`.
- egui follows the first finger only, so rules for several fingers don't apply.
- A dialog taller than the window: coverage plan, step 3.

## References

- APG dialog and alertdialog; Radix `dialog`, `alert-dialog`, `dismissable-layer`, `focus-scope`; Base UI `dialog`, `alert-dialog`; React Aria `useDialog`, `FocusScope`, `overlays`; React Spectrum `dialog`, `overlays`; Ariakit `dialog-*`. Ledger `spec/ported/dialog.tsv`.
