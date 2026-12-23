# 0049: A search field in a menu

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0049-*`

## What

- `MenuParts::search(ui, field, items)`: a search field above a menu's or submenu's items. `MenuParts::matches(label)` says which items to show; `MenuParts::query` is the text, for a matching of your own.
- The field keeps the focus. Up and Down move through the items and stop at the field between the ends, Enter chooses, typing makes the first match current. Right at the end of the text opens a submenu, Left at its start closes one (mirrored in right-to-left layouts). In a menubar those keys go on to the next menu, also only from the ends of the text.
- Opened by a tap or by hovering, the field waits for a key, a tap or the pointer, so no on-screen keyboard comes up by itself.
- Changed: Enter on a button whose menu the pointer opened goes into the menu. It closed it.
- The ledger `spec/ported/menu.tsv`: none of 1,318 reference tests open.

## Why

- Coverage plan, step 2: the last 253 reference tests of the menu.

## How

- The popup is a dialog that holds the field and the menu; the field names the current item (`active_descendant`), as the Combobox does. Whatever gives an item the focus makes it the current one, and the field gets the focus back.
- Keys the menu wants are taken before the field sees them, only without modifiers: egui's `consume_key` ignores Shift, which selects text.
- Only the items scroll. What the app draws around them is measured from the last frame.
- Shift+Tab stops at the button: `Overlay::back_to_trigger` takes the key before egui moves on from there.

## Tested

- `tests/menu_search.rs` (42, one of them random use against a model: 1,500 rounds), one in the gallery; matrix MS1 to MS12.
- Planted bugs: group `menu-search`, 22.
- Not tested with a real screen reader, touch screen or input method.

## Learned

- To AccessKit the focus is on the current item, not on the field that names it: tests must ask egui.
- A press takes the focus from a text field. Giving it back a frame later looks like leaving a popup that opened in between.

## Follow-ups

- Differs on purpose, marked in the ledger: no "always highlight the first item"; the app reads the query but can't set it; disabled items are passed over; what an input method is composing already filters.
- Before it was opened once, a button doesn't know that its menu has a field, and says `menu`, not `dialog`.

## References

- Base UI `MenuFilterRoot.test.tsx`, `MenuFilterSubmenuRoot.test.tsx`, `MenuFilterGroup.test.tsx`, `MenuList.test.tsx`, `useMenuFilterItem.test.tsx` and its menu page; ledger `spec/ported/menu.tsv`.
