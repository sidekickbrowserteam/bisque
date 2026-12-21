# 0022: Submenus and ContextMenu

- **Date:** 2026-12-21
- **Phase:** 2, group 5 (menus), step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0022-*`

## What

- **`MenuParts::submenu(ui, label, disabled, item, menu) -> SubmenuOutput`**: an item that opens a menu at its side.
  - **Accessibility:** role `menuitem`, `haspopup=menu`, `expanded`, and `controls` while its menu is open.
  - **Keys:** Right (Left in RTL), Enter and Space open it on its first item. Left (Right in RTL) or Escape close it and focus its item again.
  - **Pointer:** a click opens it with nothing focused. Resting the pointer on it for 100 ms opens it. Moving diagonally towards it keeps it open (a safe triangle), and the items crossed on the way don't take focus.
  - **Closing:** choosing anything inside closes every menu. Focus moving to another item of the parent closes it. Press-drag-release from the trigger works through submenus.
  - **Placement:** it opens at its item's inline end (`RIGHT_START`, or `LEFT_START` in RTL) and flips when there is no room.
- **`ContextMenu::new(label).show(&target, menu) -> ContextMenuOutput`**:
  - **Pointer:** a right-click on the target opens it at the pointer, on release as on Windows. A long press does the same.
  - **Keys and AT:** Shift+F10, the Menu key or AccessKit's `ShowContextMenu` action (offered on the target) open it at the target on its first item.
  - **Then:** Down/Up from the target go in. Escape gives focus back to the target. A second right-click moves it. `disabled`, `wrap` and `keep_open` work as on `MenuButton`.
- **`MenuItemState::expanded`**: `Some(open)` on submenu items, which stay `highlighted` while their menu is open.
- **`OverlayOutput::layer`**: the overlay's egui layer, so hover intent can hit-test it.
- **Gallery:** an "Insert" menu with nested submenus (Shape > Arrow, Table), and a context-menu area with Arrange and a "Snap to grid" checkbox.

## Why

- Group 5 of Phase 2: real menus nest (APG Menu, Radix Sub, React Aria `SubmenuTrigger`), and desktop apps live on context menus.
- Shift+F10 and the Menu key are the Windows keyboard paths to a context menu. The AccessKit action is the screen reader's path.
- Without hover intent, moving towards a submenu across its siblings closes it (the classic "menu dive" problem). Base UI and Radix solve it with a safe polygon, which our core already had from step 4 of group 4.

## How

- **One menu body.** `run_menu` is shared by `MenuButton`, submenus and `ContextMenu`:
  - the overlay
  - typeahead (from an item, or from "home": the trigger or the context target)
  - the roving scope with only the focused item a Tab stop
  - items, Down/Up/Home/End, pending first/last focus
  - Left (inline start) reported as "back"
  - `MenuButton` keeps its trigger logic; the context menu has its own open paths; a submenu is a `MenuParts` method.
- **Choosing propagates up.** A submenu whose menu reports `close` sets its parent's `close`, so the chain closes and focus returns to the root trigger (the overlay stack restores it).
- **Escape** is the overlay stack's: only the top layer closes, and focus goes back to its trigger (the submenu item).
- **Stale submenus.** Each menu stores the frame it was last shown. One not shown last frame was closed with its parent, so it starts closed. Reopening a menu never shows an old submenu.
- **Hover intent.** `Hover` with `HoverConfig::SUBMENU` gets the submenu's last rect, layer, side and whether a deeper submenu is open.
  - While it reports `traversing`, items don't take focus from the pointer: that frame's flag for items drawn after the submenu item, last frame's for those before it.
  - A hover close with focus inside the submenu is ignored, so the keyboard user keeps it.
- **A shared edge.** A pointer sample exactly on the edge between two items is inside both rectangles. `Hover` now asks egui's single hovered widget, so the item egui gives the hover to is the one the pointer is over, and leaving towards the submenu across that edge counts as leaving.
  - While a button is held, egui hovers nothing else, so then "inside" counts (press-drag-release through submenus).
  - Non-interactive triggers keep "inside".
- **The context menu's anchor** is a zero-size rect at the pointer (`BOTTOM_START`, so it flips at the edges) or the target's rect for keys. It has no `trigger`, so a left click on the target is a press outside and closes it.
- **A right-click on an open menu** belongs to the menu: the target only reacts when its own layer is on top at that point.

## Tested

- `tests/submenu.rs`: SM1–SM18, CX1–CX6, and two battles:
  - SB1: 12 seeds × 120 random keys through nested and context menus, RTL included. At most one chain of menus is open, focus stays on an item or a trigger, and Escapes close everything with nothing left on the overlay stack.
  - SB2: 8 seeds × 150 random pointer moves over open menus. Always one valid chain, and nothing is chosen by moving.
- EF10 lints nested and context menus on every frame through keys, hover, clicks, right-clicks and Shift+F10.
- GA12 covers the gallery's Insert submenus and its context menu.
- Step 1's 27 menu tests, battle models, overlays and the gallery all pass on the shared body. bisque-ui has 542 tests.
- Planted bugs: the new group `phase2-submenu` (27 plants: keys, RTL, choice propagation, hover open/close/traversing, the shared edge, the held button, a11y, placement, stale reset, the context menu's paths). `phase2-menu` (33) was rewritten for the shared body.
  - **Run:** 33/33 and 27/27 caught.
  - **The first run of the new group missed 4.** Each pointed to a missing test, now added:
    - the RTL test's menu sat at the window's edge, so the submenu flipped left anyway (now it has room on both sides);
    - nothing hid a menu with its submenu open (SM18);
    - only a sibling took the pointer away, which closes by focus, not by hover (SM17);
    - the submenu item's highlight was only checked while it had focus.
- `cargo xtask check`.

## Follow-ups

- Menubar (step 3), then a probe check of `haspopup=menu` / `expanded` over UIA, and the manual screen-reader pass for group 5.
- A long press's timing comes from egui (`long_touched`). It is untested headless, because kittest has no touch events.
- A context menu inside a scroll area should close when it scrolls (Radix doesn't, macOS does). Left for Gesso.

## Learned

- kittest can land a pointer sample exactly on the edge between two items. `contains_pointer` is then true for both, while egui hovers one. Anything deciding "the pointer is over X" must agree with egui's choice, or two parts of the UI believe different things on the same frame.
- egui hovers nothing but the pressed widget while a button is held, so press-drag gestures need geometry instead.

## References

- WAI-ARIA APG, Menu and Menubar: submenu keys.
- Radix `DropdownMenu.Sub` and `ContextMenu`; React Aria `SubmenuTrigger` and `useMenuTrigger`.
- Base UI / Floating UI `safePolygon`.
- AccessKit `Action::ShowContextMenu`.
- `crates/bisque-ui/src/menu.rs`, `crates/bisque-ui/src/hover.rs`, `crates/bisque-ui/tests/submenu.rs`.
