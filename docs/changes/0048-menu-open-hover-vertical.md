# 0048: Menus: the app opens them, hovering opens them, vertical menubars

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0048-*`

## What

- `MenuButton::open` and `ContextMenu::open`: the app opens and closes the menu.
- `MenuButton::open_on_hover(HoverConfig)`: resting on the button opens it, leaving both closes it. A click within half a second of that keeps it open.
- `Menubar::vertical` and `Menubar::disabled`.
- Changed: menus close when the window loses focus, as the system's own menus do.
- Fix: of two context menus, one inside the other's area, only the inner one opens. Both did.
- Fix: a long press on a control inside a context menu's area opens the menu. Only the area itself counted.
- Fix: a press on a disabled item of a menu the mouse opened took the focus from its button, and the keys did nothing after that.
- Fix: a second finger ends a long press.
- The ledger `spec/ported/menu.tsv`: 253 of 1,318 reference tests still open, all about a search field in a menu.

## Why

- Coverage plan, step 2.

## How

- Hovering uses the submenus' machine (`core::hover`), with its safe way from the button into the menu. The menu remembers what had the focus; leaving gives it back there, and the button never takes it.
- With the keys in use in a hovered menu, the pointer wandering off does not close it.
- Nested context menus: the inner one is shown first and takes the click; the outer one sees that it was taken this pass.
- In a vertical menubar the menus open beside the bar; the arrow keys along the bar are its own, the ones across open and close.

## Tested

- `tests/menu_cases.rs` (34), one in the gallery; matrix MZ1 to MZ12.
- Planted bugs: group `menu-cases`, 25.
- Not tested with a real screen reader or touch screen.

## Follow-ups

- A search field in a menu (253 reference tests), its own step.
- Differs on purpose, marked in the ledger: a chosen checkbox closes the menu unless Space chose it; Tab closes a context menu and moves on; a menu whose button is disabled stays closed also when the app opens it; a second tap on an open submenu's item leaves it open.

## References

- Base UI `MenuRoot.test.tsx`, `MenuTrigger.test.tsx`, `MenuSubmenuTrigger.test.tsx`, `Menubar.test.tsx`, `ContextMenuRoot.test.tsx`, `ContextMenuTrigger.test.tsx`; Radix `context-menu.test.tsx`, `dropdown-menu.test.tsx`; React Aria `Menu.test.tsx`; React Spectrum `ActionMenu.test.js`; Ariakit `menubar-7410`, `menu-tooltip`, `menu-button-disabled`; ledger `spec/ported/menu.tsv`.
