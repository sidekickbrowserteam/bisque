# 0134: Toasts and groups in menus say where they are

- **Date:** 2026-12-27
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0134-*`

## What

The region of the toasts, a group in a menu and the list under a menu's search field tell screen readers the place of their content.

On `main` this is record 0135. Version 0.1.1 is this fix alone.

## Why

#72. The region had the bounds of all the room it was offered, which reached over the page. A screen reader draws a frame around what
it is on.

## How

`place_of(ui)` at the end of a container writes the bounds of what was laid out in it, or of the part that is in view. Dialogs, menus
and tooltips did this before, each by itself.

## Tested

TSR8, MSF13, two planted bugs.

## Learned

- **A container that takes the focus has the bounds of its room, not of its content,** unless they are set. The rule for the size of
  targets found it, in the first test that had toasts over a page.

## Follow-ups

- It goes into 0.1.1.

## References

- [WCAG 4.1.2: Name, Role, Value](https://www.w3.org/WAI/WCAG22/Understanding/name-role-value.html)
