# 0089: Focus of items that go, and tags that get lower

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0089-*`

## What

- An item that goes while a popover, menu or dialog opened from it is open leaves the focus to the next one, or the one before: menubar titles, tabs, toggle groups, radio groups and accordion headers. It went nowhere. This was so for controls in a toolbar only (0086).
- The same for a menubar title, radio or accordion header that has the focus itself. It was lost too.
- A selected tab that goes while its popover or dialog is open gives the selection to its neighbour as well, as when the tab has the focus.
- A menu opened from a button in a tag that goes gives the focus to the tag group.
- An open menu of a menubar stays open, under its title, when titles before it come or go. It closed, or its neighbour's opened.
- A tag gets lower again when its text does. It kept the greatest height it ever had.

This finishes the first follow-up of 0086.

## Why

- The focus must not get lost (WCAG 2.4.3).
- A tag as high as text that is no longer there looks broken.

## How

- `rove::leave_heirs` of 0086 is called by the other lists. Radio groups and accordions kept no list of their items between frames; `rove::follow` does that for them.
- A radio group in a toolbar is one of its items, with all its radios. When one goes, the group decides, not the toolbar.
- The menubar remembers which title is open, not only its place. After Left or Right between menus, the menu would give the focus back to the title where it was opened first, so the bar gives it to the neighbour of the one that went.
- What is in a tag is centered in the height the tag had, and egui makes it at least that high. A tag higher than a line of controls is now measured anew when its name or the text sizes change, in a pass that isn't shown. When only its width tells that something changed, that happens on the next frame.

## Tested

- `anchor_cases.rs` (AN10 to AN13): each kind of list, with a popover, a dialog and a menu, with neighbours that go as well. `tag_cases.rs` (TG6): down, up and down again, on a page and in a dialog. Both check that nothing goes on repainting. Seventeen planted bugs in `anchor-cases` and `tag-cases`.

## Learned

- State kept by place in a list (the menubar's open menu) breaks when the list changes. Keep the id.

## Follow-ups

- A tag whose other text (not its name) gets lower without a change of its width keeps its height until something else changes.
- A focused control that goes from a popover that isn't modal: the focus still goes nowhere, as in Radix. Base UI gives it to the popover.

## References

- Records 0083, 0086; React Aria `FocusScope.tsx`, `Overlay.tsx`; Base UI `FloatingFocusManager.tsx`, `PopoverPopup.tsx`; Radix `focus-scope.tsx`.
