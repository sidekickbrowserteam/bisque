# 0023: Menubar

- **Date:** 2026-12-21
- **Phase:** 2, group 5 (menus), step 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0023-*`

## What

- **`Menubar::new(label).wrap(bool).show(ui, |ui, bar| ...) -> MenubarOutput { response, open, inner }`**: a row of menus, such as an app's File, Edit, View (APG Menubar).
  - Each menu is added with `bar.menu(ui, label, disabled, trigger, menu) -> MenubarMenuOutput`. The menu content is the same `MenuParts` as everywhere else, so items, checkboxes, radios, groups, separators and submenus all work.
  - `open` says which menu is open, even on the frame of a switch, before the new menu shows.
- **Accessibility:** role `menubar` with a name and horizontal orientation. Its items are `menuitem`s with `haspopup=menu`, `expanded`, and `controls` while their menu is open.
- **The bar:**
  - One Tab stop: the last item used.
  - Left/Right move between menus, skipping disabled ones and wrapping by default. They are mirrored in RTL.
  - Home/End go to the first and last menu.
  - Down, Enter and Space open a menu on its first item; Up opens it on its last.
- **The pointer:**
  - A click toggles a menu, leaving focus on the bar.
  - While a menu is open, moving along the bar switches to the menu under the pointer. Hovering alone opens nothing.
  - Press on the bar, drag into the menu and release to choose.
- **Moving between open menus:**
  - Left/Right on the bar open the neighbouring menu.
  - Left in a top menu, and Right on an item without a submenu, open the neighbouring menu on its first item. This works from deep inside submenus too.
  - Right on a submenu item opens its submenu instead.
- **Closing:**
  - Escape closes the innermost menu. When a top menu closes, focus goes to its bar item.
  - Choosing closes everything, with focus on the bar item.
  - Tab closes the menu and moves on. A press outside closes it.
  - A menu disabled while open closes.
- **Gallery:** an "Application" menubar on the Menus page:
  - File: Open recent is a submenu.
  - Edit, and View with a checkbox.
  - Window is disabled.
  - Help.

## Why

The last component of Phase 2 group 5. Desktop apps put their commands in a menubar, and the APG Menubar pattern is how screen readers and keyboard users expect one to behave.

## How

- **Same body.** Every menu of the bar runs the shared `run_menu` from 0022. The bar owns which menu is open (`BarMem.open`). Each item keeps its own menu memory (pending focus, typeahead, labels).
- **The bar is a horizontal roving scope**, like the toolbar. With a menu open, moving along the bar closes it and schedules the neighbour (`switch`) for the next frame, with nothing focused. Focus stays on the bar, as Radix does.
- **Left/Right from inside a menu.**
  - `run_menu` already reports Left as `back`. For a top menu of the bar, that means "previous menu".
  - Right is left unconsumed by items without a submenu, because a submenu item consumes it first. The bar item takes it when focus is off the bar's layer, meaning "next menu".
  - Either way, the neighbour (found by `neighbour()`, which skips disabled items and respects `wrap`) opens next frame on its first item.
- **Focus on close.** The overlay gives focus back to wherever it was when the menu opened. For a menu reached by Left/Right, that is the previous menu's item. So a menu of the bar closed by a choice or Escape focuses its own bar item. Tab and a press outside leave focus where they put it.
- **A bar not shown for a frame** starts closed, like menus.

## Tested

- `tests/menubar.rs`: MBR1–MBR19 and two battles:
  - MBB1: 12 seeds × 150 keys, mixing RTL and no-wrap. One chain at most, never the disabled menu, and focus always in the bar or its menus. Escapes close everything with nothing left on the overlay stack.
  - MBB2: 8 seeds × 100 random clicks and hovers. One menu at most, never the disabled one, the output agrees with the tree, and nothing is chosen.
- EF11 lints a menubar on every frame through keys, switches, a submenu, a click, a slide and a choice.
- GA13 covers the gallery's menubar.
- **Planted bugs:** a new group, `phase2-menubar`, with 25 plants.
  - The first run caught 21. Three misses were missing tests: the output during a switch (MBR18); hovering alone, where the first pointer move had no motion; and a menu disabled while open (MBR19).
  - The fourth miss was a redundant line: `widget_info` already sets the role. The line was removed and the plant moved to `widget_info`.
  - **The second run caught 24.** The switch test still started a frame late: kittest's `key_press` runs the frame that handles the key. It now queues the raw key event, and catches the plant (checked by applying it by hand). Final: 25/25.
- Seven older plants (menu, submenu) were widened to stay unique now that the menubar repeats their lines; the mutations are unchanged.
- All bisque-ui and gallery tests, and `cargo xtask check`.

## Follow-ups

- Typeahead on the bar itself (letters jump between menus) is optional in the APG. Not done.
- Alt to focus the menubar and access keys (Alt+F) are Windows conventions, not APG. They belong with keyboard shortcuts, later.
- The probe check of `menubar` / `haspopup` / `expanded` over UIA, and the manual NVDA / Narrator pass for group 5 (MenuButton, submenus, ContextMenu, Menubar). This needs the user.

## Learned

- Restoring focus "to where it was" is wrong when menus hand over to each other. The menu that closes must know its own home.
- A pointer's first position has no motion to compare against. A test of "hover alone opens nothing" must move the pointer across the item, or it proves nothing. The planted bug showed this.

## References

- WAI-ARIA APG, Menubar pattern (Navigation Menubar and Editor Menubar examples).
- Radix `Menubar`; React Aria `Menu` / `MenuTrigger`.
- `crates/bisque-ui/src/menu.rs`, `crates/bisque-ui/tests/menubar.rs`.
