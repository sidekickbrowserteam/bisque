# 0110: The focus after a context menu, and in what can no longer take it

- **Date:** 2026-12-26
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0110-*`

## What

- A `ContextMenu` opened while nothing has the focus gives it to its target when it closes, also after a right click that took the focus from something else.
- A `ScrollArea` that has the focus keeps it when its content gets too short to scroll. After Tab it is no Tab stop any more.
- A text field (`NumberField`, `SearchList`) that is disabled while the pointer holds it leaves the focus.
- The storms say why a frame is drawn twice, and no longer blame a key for the focus that the app just took away.

## Why

The first two were follow-ups of 0104: the focus went to nothing, and the next Tab started from the top of the window. The third came from 9,000 longer storms (80 steps, seeds 5000 to 13999), which found 16 faults.

## How

- `Overlay` took the trigger as the place the focus came from when nothing had it. A context menu has no trigger, as a press on its target is a press outside. It now names its target separately (`came_from`). (One that can't take the focus, as a picture, doesn't: egui sees to that.)
- With the mouse too: a right press on a tree doesn't give it the focus, and egui takes it from what had it.
- `ScrollArea` counted as focusable only while it scrolls. egui then moved the focus away with the next arrow key. Now it also is while it has the focus.
- egui's text field asks for the focus with every move of a pointer that holds it, also when it is disabled. It is let go first.

## Tested

- `submenu.rs`, `scroll_area.rs` and `combined.rs`: matrix CO20 to CO22. Eight planted bugs, group `focus-kept`.
- Storms around seed 7026, on GitHub (`storms.yml`).

## Follow-ups

- What an egui widget was pressed on before a dialog opened hears of the release under the dialog (0104). egui has no call that ends a press.

## References

- 0104 (components together), 0032 (ScrollArea).
