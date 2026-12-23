# 0044: Select with a search field; lists that grow stay where they are scrolled

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0044-*`

## What

- `Select::search(|ui, edit| ui.add(edit))` puts a search field above the options. `Select::no_match` and `Select::filter` replace the text for no match and the filter.
- `Collection::filter`; `Strings::search` ("Search").
- Fix: a list, tree, grid or combobox that grows and is scrolled in the same frame no longer drifts away from where it was scrolled.
- Fix: a Select with a long list in a low window opens under its trigger, not beside it. Its room didn't count the 5 points the positioner keeps free at the window's edge.
- Fix in the gallery: its list of components scrolls. Tab went to entries below the edge of a low window, with no way to see them (reported by the user). The library's own scrolling to the focus was not at fault: a new test tabs through every page.

## Why

- The ledger had 47 Base UI tests waiting for this feature.

## How

- As Base UI's Combobox with its input in the popup: the popup is a dialog, the field starts empty, a choice or Escape empties it.
- The field holds the keyboard focus, and the ListBox works for it: it takes the keys the field leaves and puts its active descendant on the field. No second state machine.
- Typing makes the first match current; without a search it is the chosen option again.
- A key that comes after one of the list's in the same frame waits for the next frame, because it has to act on what that one did.
- A popup above its trigger keeps its height while it is open, so the field stays in place.
- The filtered `Collection` is built again only when the answer changes.
- The growing lists: egui 0.38 checks a new scroll position against last frame's length, and springs back from what it takes for the end (rubber banding). `no_bounce` turns that off for the frame in which we set the position.

## Tested

- `tests/select_search.rs` (26, one of them random input), `tests/grow.rs` (each of its four cases fails without the fix), one `Collection` test, one gallery test; matrix SS1 to SS14.
- Planted bugs: group `select-search`, 20.
- Not tested with a real screen reader or a real touch screen.

## Learned

- Don't call `ctx` inside `crate::a11y`'s closure: egui holds its lock, and the test hangs.
- AccessKit's `is_focused` is true for the active descendant, not for the field that has it. Tests ask `focused_role`.
- egui marks a second press of a key without a release between as a repeat.

## Follow-ups

- The app can't see the search, so it can't fetch options for it.
- A clear button, required and read-only on Select: with the sorting of the Select tests.
- The ledger's verdicts are given from the reference tests' names, and their code only where a case was unclear.

## References

- Base UI `AriaCombobox.tsx` (`inputInsidePopup`) and `ComboboxRoot.test.tsx`; egui `scroll_physics.rs`; ledger `spec/ported/combobox.tsv`.
