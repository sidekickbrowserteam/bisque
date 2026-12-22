# 0027: ListBox

- **Date:** 2026-12-22
- **Phase:** 2, group 6, step 1
- **Status:** done, except the user's runs of the probe (P27) and of NVDA/Narrator
- **Commits:** see `git log -- docs/changes/0027-*`

## What

- **`ListBox`**: `single` (binds an `Option<K>`), `multiple` (a `Selection<K>`) and `action` (options only do something). Options come from a `Collection`, with sections.
- **Two selection models**: toggle (default) and `follow_focus` (file managers). Plus `actions`, `disallow_empty`, `wrap`, `disabled`, `orientation`, `heading`.
- **`show`** lays every option out as you draw it. **`show_rows`** scrolls rows of one height and lays out only those in view.
- **`bisque_core::listbox`**: the machine behind it, without egui.
- **`Collection` and `Selection`** are exported from `bisque-ui`.
- **Selection fixes** (core): a plain move onto an already selected item selects only it; a range whose anchor was removed starts at the current item; select all in an empty list does nothing.
- **The focus ring appears with the first key after a click**, also when a component uses that key up.
- **Test kit**: options may sit in a named group (lint); the virtual screen reader says an option's group and changes of selection on the current option; hidden subtrees are neither printed nor found by name; a disabled control's text is not a second control.
- **Mutants run faster**: a mutant first meets the test target that caught it last time.
- A gallery page, probe check P27.

## Why

ListBox opens group 6: Select is a button with a listbox, and the full Combobox shares its options. The selection fixes are cases that only showed once a widget used `Selection`.

## How

- **The list holds focus; the current option is its active descendant.** Options can then be virtualized without focus getting lost, and one node takes the keys. Alternative: roving focus on options, as in React Aria. It lost because an option scrolled out of view would have to stay a live widget to keep focus.
- The current option stays in the tree when it is scrolled out of view: AccessKit panics on an active descendant that isn't there (0014).
- **The current option is a key**, not an index: sorting and filtering keep it. When it goes away, the option in its place takes over.
- **Keys are read in order from the event list**, and only used ones are removed. So several keys in one frame all count, and an Escape with nothing to clear still closes the dialog around the list.
- **egui takes focus from a widget when a click lands on a child of it**, once where the scope starts and once where it ends. The list asks for it back both times.
- **egui spreads a wheel turn over some frames.** Without care, the rest of a turn scrolls away the option an arrow key just brought into view. The list drops that rest.
- Modality is now read when the pass begins (`on_begin_pass`), before any component removes events.
- **A finger that scrolls**: past 6 pt from where it went down, lifting it selects nothing, though the row may still be under it.
- Entering never selects, also with `follow_focus` (React Aria selects there): Tab through a form must not change it.
- **Mutant hints** live in `target/mutants-first.txt`. Only the whole group can report "not caught", so a wrong hint costs time, never a result.

## Tested

- `tests/listbox.rs` (36), core unit and model tests (2000 random sessions), every-frame, lint, gallery and xtask tests. Matrix: LB1–LB38, LT13, P27.
- Planted bugs: groups `phase2-listbox` (40) and `phase2-listbox-lint` (1).
- Not covered: the probe and a real screen reader. The user runs both.

## Learned

- The model test found the empty "select all" in its first run.
- `ctx.input` after a kittest `step` shows the last queued event's frame, not all of them. To see which events are left, look from inside the UI.

## Follow-ups

- The user: `bisque-probe`, an NVDA/Narrator pass on the gallery's List box page, a look at the page itself.
- Combobox scrolls its list the same way, so the rest of a wheel turn probably moves it after an arrow key too: test and fix with Select.
- Select (step 2) reuses this machine in a popup.

## References

- APG Listbox (pattern, scrollable, rearrangeable, grouped examples); ARIA 1.2 `listbox`, `option`, `group`.
- React Aria `useListBox`, `useSelectableCollection`, `useSelectableItem`, `ListBox.test.js`; Base UI `ListboxRoot.test.tsx`.
- egui 0.38 `context.rs` (`surrender_focus_on`), `containers/scroll_area.rs` (`smooth_scroll_delta`).
- `crates/bisque-core/src/{listbox,selection}.rs`, `crates/bisque-ui/src/{listbox,host}.rs`, `xtask/src/mutants.rs`.
