# 0117: Drag and drop

- **Date:** 2026-12-26
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0117-*`

## What

- `Draggable` carries a value of any type; `DropTarget` takes the values of one type. By mouse, finger, keyboard and screen reader.
- `Sortable`: a list whose rows the user puts in another order.
- `drag_preview` paints what follows the pointer, `scroll_while_dragging` scrolls near the edge, `is_dragging` tells.

```rust
Draggable::new("Photo", FileId(7)).show(ui, |ui, st| { /* the row */ });
if let Some(file) = DropTarget::<FileId>::new("Archive").show(ui, |ui, st| { /* … */ }).dropped {
    archive(*file);
}
Sortable::new("Tasks").show(ui, &mut tasks, |t| t.title.clone(), |ui, t, st| { /* the row */ });
```

## Why

- The last component of the plan. egui's own `dnd_drag_source` is for the mouse only.

## How

- **One drag at a time**, kept for the whole app. Before each pass the input is read for it, before anything else. By the keyboard, all keys are its own.
- **Places tell where they are** in each pass, and the next pass goes by that. What happens in the first pass of a drag waits until all places are known: in a slow app the release comes at once.
- **The innermost place** under the pointer gets it: the smallest one.
- **By the keyboard** it begins with the place around it, or the nearest (React Aria), and goes round by way of where it came from. Enter drops when it comes up, so that a key held down doesn't pick it up again.
- **One at a time:** a mouse button that is down on one item while the keyboard picks up another begins nothing. (Found by the random input: the first drag never ended.)
- **The Escape** that ends a drag is not for the dialog around it, also when it is held.
- **A modal dialog** that opens over it ends the drag.
- **`dropped` is an `Arc`** of the value: the source keeps drawing with its own.
- **A list** has its places from the middle of one row to the middle of the next. Where the row would stay as it is there is none.

## Tested

- `tests/drag.rs` and the core's own: DD1 to DD13, with random input. On the bench three times. The storm app has the new fields, colours, files and a list to sort. 41 planted bugs in `dnd`.
- `spec/ported/drag.tsv`: 157 tests of React Aria, none open.

## Follow-ups

- Between windows, and files from the system: egui tells of dropped files itself (`RawInput::dropped_files`).
- Several rows at once.
- Not heard yet with a real screen reader, nor tried with a finger.

## References

- React Aria `useDrag`, `useDrop`, `useDraggableCollection`, `useDroppableCollection`, `DragManager`; WCAG 2.5.7.
