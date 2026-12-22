# 0026: Menus closed: heard, long-pressed, and opened by a Windows screen reader

- **Date:** 2026-12-22
- **Phase:** 2, group 5 (closing)
- **Status:** done, except the user's runs of the probe and of NVDA/Narrator
- **Commits:** see `git log -- docs/changes/0026-*`

## What

- **Expand and Collapse work everywhere `expanded` is written:** menu buttons, menubar items, submenu items, dialog and popover triggers, and the combobox's button. The actions are offered only while they would do something, and not on disabled controls.
- **A submenu opened by a screen reader gives focus back to its item** when it closes.
- **Two actions now respect a modal dialog:** Expand/Collapse on a combobox's input, and ShowContextMenu.
- **New lint rule `expand-action`:** an enabled node with an expanded state must offer the action that changes it.
- **Speech and tree snapshots** for menus, submenus, context menus and the menubar.
- **Long press** on `ContextMenu` has tests.
- **`bisque-probe`** checks menus (P22–P26).
- **`cargo xtask mutants --jobs N`** runs the planted bugs in N private copies of the workspace at once. `check --full` uses three.
- **`spec/standards.md`** has rows for Menu Button, Menu, context menus and Menubar; stale rows for Phase 2 components are updated.

## Why

An audit of group 5 against `CLAUDE.md` found these missing. Writing the probe's menu checks found the important one: AccessKit's `is_invocable` is false for a node with an expanded state or a popup, so on Windows it has no Invoke pattern, only ExpandCollapse. Bisque ignored Expand there, so NVDA and Narrator could not have opened a menu, a submenu or a dialog through its trigger. The tests used Click, which the platform never sends for these.

## How

- `expand_requested(ctx, id, open)` answers "does an assistive technology ask for the other state?". A request for the state it already has does nothing: other platforms don't filter those, as Windows does.
- `write_expanded` writes the state and offers the matching action, so the two can't drift apart.
- A dialog opens itself on Expand (it holds the `open` flag). The app's button doesn't report a press for it.
- Requests go through `AtActions::read`, which drops them for widgets under a modal.
- Alternative: treat Expand as a press in `press::drive`. It lost because the press machine doesn't know whether the thing is open, so Expand on an open menu would close it.
- **Mutant copies:** `git ls-files` lists what to copy; equal files aren't rewritten, so each copy's build stays warm. Mutant `i` goes to copy `i % N`.
- **Probe:** AccessKit's Windows adapter doesn't implement `ShowContextMenu`, so P25 focuses the target through UIA and the app receives Shift+F10. P1 uses a plain button: a dialog trigger has no Invoke.

## Tested

- `tests/at_expand.rs` (7), long press (4) and snapshots (8) in the menu suites, the lint rule, the shard and mirror helpers. Matrix: MS1–MS5, CX7–CX10, AE1–AE7, LT12, XT9–XT10.
- Planted bugs: group `expand-action` (10).
- Not covered: the probe and a real screen reader. The user runs both.

## Learned

- A simulated screen-reader click proves nothing about a platform that never sends one. When a node gets a state, check which patterns the adapters derive from it (`accesskit_consumer`, `accesskit_windows`).
- Time-budget tests fail on a busy machine; they need a rerun when it is idle.

## Follow-ups

- The user: run `bisque-probe`, and an NVDA/Narrator pass on the gallery's Menus page.
- A Windows `ShowContextMenu` belongs in AccessKit.

## References

- `accesskit_consumer` 0.39 `node.rs` (`is_invocable`, `supports_expand_collapse`); `accesskit_windows` 0.35 `node.rs` (`set_expanded`).
- APG Menu Button, Menu, Menubar; React Aria `useLongPress`; Radix `ContextMenu`.
- `crates/bisque-ui/src/{lib,menu,dialog,combobox}.rs`, `xtask/src/mutants.rs`.
