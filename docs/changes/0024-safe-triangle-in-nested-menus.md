# 0024: The safe triangle in real nested menus

- **Date:** 2026-12-21
- **Phase:** 2, group 5 (menus), hardening
- **Status:** done
- **Commits:** see `git log -- docs/changes/0024-*`

## What

- **A battle for the safe triangle** (hover intent towards a submenu) in the places where geometry gets hard, not only a submenu opening to the right of a menu at the top left:
  - three levels deep;
  - at every corner of the window, where menus open upwards and submenus flip to the other side or shift to fit;
  - right-to-left layouts;
  - context menus opened at each edge and in the middle;
  - a menubar, left-to-right and RTL;
  - narrow windows (300–460 pt), where level 3 flips on top of level 1;
  - 30, 60 and 144 frames per second, at speeds from 300 to 2000 pt/s.
- **Fix: pausing on the way.** Stopping over a sibling on the way to a submenu closes the submenu after 40 ms, as before. The sibling under the resting pointer is now current at once. Before, focus stayed on the old item until the pointer moved again.

## Why

The user asked for the safe triangle to work in nested and complex places, not just the trivial layout. The earlier tests (SM8–SM10) covered one submenu, opening right, at one frame rate.

## How

- **The property** (Floating UI `safePolygon`, Radix pointer grace) is checked on every frame of hundreds of random straight-line dives. Each dive goes from a random point on a submenu's item to a random point on a random item of its open submenu. On every frame:
  - the chain of open menus holds; one submenu item crossed slowly on the way may open its own submenu, which is the polygon working, as in Radix;
  - focus is only ever on the submenu's item or the submenu's own items, so nothing crossed in the parent takes it.
  - After landing and resting past the hover delay, the chain is exactly the expected one and the item under the pointer is focused.
- **Pausing.** Each menu remembers whether its items were held last frame. When the hold ends (a 40 ms pause in the triangle, or a turn away), the item under a resting pointer takes focus without waiting for the pointer to move.
- **Holding a grandparent's items was tried and removed.** Printing the menus' positions showed it can never be needed. A submenu is anchored to the item that opened it: it sits 2 pt from that item and its height covers the item's row, even when it flips over level 1 in a narrow window. So a straight move into it never crosses an exposed item of a menu further up. The two planted bugs for that hold were never caught, which is what pointed this out. Code no test can reach was not kept.
- `SAFE_TRIANGLE_SCALE=N` multiplies the trials for a deeper search. It was run once at 8× (about 1,800 dives) and passed.

## Tested

- `tests/safe_triangle.rs`:
  - **Dives:** top left, top right, bottom left, bottom right, middle, RTL, context menus at five points, narrow windows at five widths, menubar.
  - **What must close or stay open:**
    - stopping on a sibling closes the submenu and focuses the sibling, at 3 frame rates;
    - turning away closes it at once, at 3 frame rates;
    - a crawl (about 30 pt/s) closes it;
    - heading from level 3 back to a level-1 item closes both submenus;
    - keyboard focus in level 2 keeps it when the pointer leaves;
    - keyboard focus two levels down keeps the whole chain when the pointer leaves the window;
    - 30 round trips between the levels leave nothing open.
- Planted bugs: the new group `phase2-safe-triangle` (6 plants):
  - no hold from last frame;
  - no hold from this frame;
  - no resume after a pause;
  - the flipped side ignored;
  - the submenu's rect not given to hover intent;
  - "a deeper submenu is open" ignored.
- The menu, submenu and menubar groups were re-run on the changed code.
- All bisque-ui tests, and `cargo xtask check`.

## Follow-ups

- A submenu with a custom gap or offset could expose a grandparent's items. If one is ever added, holding all ancestors comes back with a test that reaches it.

## Learned

- Two planted bugs that nothing catches are worth a look before writing more tests. Here they meant the code they broke could never run.
- `settle()` in tests stops when nothing is due at once, so it doesn't wait out a hover delay; rest explicitly.

## References

- Floating UI `safePolygon`; Base UI `useHover`; Radix `DropdownMenu.Sub` pointer grace.
- `crates/bisque-ui/src/menu.rs`, `crates/bisque-ui/tests/safe_triangle.rs`, `crates/bisque-core/src/hover.rs`.
