# 0047: Menus whose items change, menus longer than the window, dialogs from a menu

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0047-*`

## What

- Fix: a menu longer than the room beside its button is as high as that room and scrolls; before, it ran out of the window and its last items could not be seen. Keys, typing and the wheel reach every item.
- Fix: when the current item goes or is disabled while the menu is open, the next one takes the focus (else the one before); before, focus was lost and the keys did nothing.
- Fix: a menu that opens without an item to use (loading, or empty) focuses the first one that comes; until then focus stays on its button, so Escape and Tab work.
- Fix: the controls of a popup shown from inside a menu or a toolbar are the popup's own. They were counted as items: Tab did not reach them.
- Fix: an arrow key right after the focused item changed its place left the menu (and tabs and toolbars): egui took it for its own. One more frame is drawn when focus is given back.
- The ledger `spec/ported/menu.tsv`: 1,318 reference tests, 364 still open.
- Gallery: a menu longer than the window.

## Why

- Coverage plan, step 2, and step 3's "menus taller than the window".

## How

- The menu lays out all its items in a scroll area. The place and the height come from all of them (`Mem::natural`), as Floating UI's `size` does it, so a long menu may go beside its button when there is more room there.
- `core::menu::successor` picks who takes over; `keep_focus` in `menu.rs` applies it, also to an item whose submenu had the focus.
- `Overlay::show` suspends the roving scope around its content.

## Tested

- `tests/menu_changes.rs` (30), with 200 rounds of random changes and keys; one in core, one in the gallery; matrix MX1 to MX11.
- Planted bugs: group `menu-changes`, 15.
- Not tested with a real screen reader or touch screen.

## Learned

- Limiting a menu to its own height of the last frame cuts it for a frame when it grows, which hides a submenu's item, and that closes the submenu. The limit has to be the room, not the height.
- An item can get the focus in the last frame before the app goes idle. egui also drops the focus of a disabled item while drawing it. So who has the focus is noted before the items are drawn.

## Follow-ups

- A border the app draws around the items scrolls with them.
- Differs from Ariakit on purpose: the neighbour takes over from an item that went, not the first item.
- Still open in the ledger: a search field in a menu (253 tests), opening by hovering the button, the app opening and closing it, a vertical menubar, and smaller ones.

## References

- Ariakit `menu-*` tests; Base UI `MenuRoot.test.tsx`, `MenuItem.test.tsx`, `MenuPopup.test.tsx`; React Aria `Menu.test.tsx`; Zag `menu.e2e.ts`; Floating UI `size`; ledger `spec/ported/menu.tsv`.
