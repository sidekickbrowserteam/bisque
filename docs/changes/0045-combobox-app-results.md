# 0045: Combobox: results and text the app holds, the drag from the button, completing while typing

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0045-*`

## What

- `Combobox::filtered(false)`: the options are the app's answer to `ComboboxOutput::query`. What is chosen keeps its name when the results don't hold it; `Combobox::known` names what was chosen before the first answer.
- `Combobox::filter_items`: a filter that sees the whole item.
- `Combobox::input_text`: the text, both ways.
- `ComboboxOutput` has `query`, `highlighted`, `open_reason` and `in_view` (to load more near the end). `InputState` and `TriggerState` have the list's `side`, `InputState` also `empty`.
- The button opens the list on the way down with a mouse: press, drag to an option, release.
- `Autocomplete::complete_typing`: the APG's inline completion, with the rest selected.
- Fix: custom text that replaced the text of a choice left that choice selected. Now nothing is (`SelectReason::Custom`).
- Changed: Enter with custom text and no highlight also reaches the app; a press in the text drops the highlight; Select's list stays open when the mouse is let go within 5 points of its button.

## Why

- 138 reference tests of the Combobox were open for these. `allow_custom_value` had no way to read the custom text.

## How

- The core remembers the chosen items (`Combobox::chosen`), in the order they came up, so chips don't move with the results.
- The automatic highlight is marked as such: it follows the best match, and goes while results load. The user's stays on its option.
- Opened before there is anything to highlight, the list remembers where the highlight goes.
- A completion is the existing inline completion plus a mark that it came from typing. It is worked out in `sync`, so results that arrive later complete too.
- `complete_typing` is its own option: with `inline` and `auto_highlight` alone Base UI doesn't touch what is typed, and a ported test says so.

## Tested

- `tests/combobox_results.rs` (44), 13 cases in `tests/autocomplete.rs`, 1 in the core, 4 in `tests/combobox_chips.rs`, `free_text_invariants` and the random input extended; matrix CR1 to CR17.
- Planted bugs: group `combobox-app`, 46.
- Not tested with a real screen reader, touch screen or input method.

## Learned

- `Response::hovered()` is false for everything but the pressed widget while the button is down. A drag needs the pointer's place.
- egui takes the focus from a text field on the release of a click elsewhere, a frame after a press may have given it back.
- The first move of a pointer that wasn't there before has no `delta()`.

## Follow-ups

- Options in a grid (10 reference tests): marked "not built" in the ledger.
- The same for a Select with a search (its query isn't told to the app): with the sorting of the Select tests.
- `ComboboxOutput::in_view` can count a row past the edge, as egui lays one more out.

## References

- Base UI `ComboboxRoot.test.tsx`, `ComboboxTrigger.test.tsx`, `createItems`; Ariakit `combobox-group`, `combobox-group-basic`; APG `combobox-autocomplete-both`; React Stately `useComboBoxState.ts`; Zag combobox e2e; ledger `spec/ported/combobox.tsv`.
