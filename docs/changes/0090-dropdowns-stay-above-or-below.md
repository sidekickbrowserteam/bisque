# 0090: Dropdowns stay above or below, wide content scrolls

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0090-*`

## What

- The lists of Select, Combobox and Autocomplete, and the menus of a menu button and a menubar, stay on their axis. Asked for above or below, they go to the opposite side or take the larger of the two and scroll there. They no longer go left or right of the trigger.
- Without room for one row above or below, they go over the trigger, inside the window. A Combobox or Autocomplete list is then one row high, so that it covers little of the field.
- Popups wider than the window:
  - Lists are no wider than the window has room for.
  - Popovers, dialogs, hover cards and menus scroll sideways when their content is wider than that. Text still wraps first. What fits is laid out as before.
- Fixed, found on the way:
  - A menu that opened with other items than last time was seen for one frame in the old place.
  - A Combobox list was a part of a pixel off at a scale of 1.25 or 1.5, and so were the bounds it reports.

## Why

- Base UI does this (`DROPDOWN_COLLISION_AVOIDANCE`). A list beside its trigger covers other content, and the eye expects it below or above.
- Content that is cut off can't be read or reached (WCAG 1.4.10).

## How

- `position::dropdown` turns off the other axis in the config of the core. The API of the core and of the components is unchanged.
- An app that asks for left or right gets left or right, as in Base UI. When neither is wide enough the list goes above or below: Base UI stays, but here it would be cut off.
- Submenus, popovers, hover cards and tooltips go to any side, as before. So does a context menu, unlike in Base UI, where it slides over the pointer: here it goes beside the pointer, which stays free.
- `overlay::fit` knows the width of the content as well as its height, and scrolls on the axis that is too long. Right-to-left it starts at the right. In a dialog with nothing to focus, Left and Right scroll it.

## Tested

- `placement.rs` (11, five of them new); matrix PL3 and PL6 to the new promise, PL7 to PL9 new: a search field, a scale of 1.25 and 1.5, wide content. Five of the 11 fail on the code before.
- Twelve new planted bugs in `placement`. Four older ones follow the changed lines.

## Learned

- egui gives content in a scroll area the width of the area, not an endless one, so text in it wraps by itself.

## Follow-ups

- An option of a Select or Combobox with a fixed width that is wider than its list is still cut off: these lists scroll up and down only.
- A menu scrolls sideways with the wheel, not with the keys: there Left and Right open and close submenus.

## References

- Records 0084 and 0088; Base UI `internals/constants.ts`, `MenuPositioner.tsx`, `useAnchorPositioning.ts`.
