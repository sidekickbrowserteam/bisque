# 0091: A popover has the focus when its control goes

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0091-*`

## What

- When the focused control in a popover goes or is disabled, the popover itself has the focus, without input. It went nowhere, and the next Tab began at the top of the page. The same for a dialog that isn't modal and for a hover card, which closed as well.
- A dialog or popover opened from a control in a popover, which closes after that control went, gives the focus to that popover.
- A checkbox that goes from its group, or a popover or dialog opened from it, leaves the focus to the next one, or the one before.
- A tag gets lower also when its other text does and it stays as wide.

This finishes the two follow-ups of 0089.

## Why

- The focus must not get lost (WCAG 2.4.3). Focus on the popover, not on its first control: nobody presses a button they didn't go to.

## How

- At the end of a pass the host looks whether the control with the focus was drawn and is enabled. If not, the popover it was in gets the focus before the next pass reads its keys, so a Tab pressed then already goes on from the popover.
- Only a control that went counts. A press on text leaves the focus nowhere, as before, and focus that the app or the user moved stays where it is.
- The popover is something to focus only while it has the focus (like `tabindex="-1"`). Tab isn't trapped.
- Menus and lists see to their own focus, and modal dialogs hold it already (0086); nothing changes there.
- A tag higher than a line of controls compares the sizes of the widgets in it with those of the last frame. If they differ it is measured anew on the next frame. Tags of one line pay nothing.

## Tested

- `popover_cases.rs` (PP5 to PP8), `anchor_cases.rs` (AN10 with checkbox groups, AN14), `tag_cases.rs` (TG6). They check that nothing goes on repainting. Thirteen planted bugs in `popover-cases`, `anchor-cases` and `tag-cases`.
- Already right: listbox, Select, Combobox, Autocomplete and number field. Their options, clear buttons and steppers take no focus; the field or the list has it.

## Learned

- egui keeps a focus that was asked for one pass longer, also when the widget is gone. What had the focus and what has it now must both be looked at.

## Follow-ups

- A press on text in a hover card that was opened by the keyboard closes it, as the focus is then nowhere. It did before.
- What an app only paints in a tag, without a widget, isn't seen when it gets lower.

## References

- Records 0086, 0089; Base UI `FloatingFocusManager.tsx`, `PopoverPopup.tsx`, `PopoverRoot.test.tsx`.
