# 0043: Combobox: read-only, required, invalid, loading, clear button, open on click

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0043-*`

## What

- `Combobox` and `Autocomplete` take `read_only`, `required`, `invalid`, `description`, `loading`, `clearable` and `open_on_click`.
- `ComboboxLook` has `clear` and `clear_width`; `InputState` says `read_only` and `invalid`. `ComboboxOutput::cleared` reports that a multiple Combobox was emptied.
- `Strings` has `loading` ("Loading…") and `clear` ("Clear").

## Why

- The ledger (0042) showed them as missing, not only untested.

## How

- **Read-only** follows Base UI: the list opens and can be looked through. React Aria keeps it closed. egui's own read-only text field is used, so the text can be selected and copied.
- **Clear button**: its room is kept free while there is nothing to clear, so the text never moves. It is no Tab stop (Base UI); Ariakit makes it one.
- **Open on click** is off by default, as in React Aria and Zag; Base UI and Ariakit have it on. It uses our own press handling, because egui stops counting a slow click as one after 0.8 s.
- **Loading**: "Loading…" is said once, and the number of options only when it is final. An Autocomplete shows its list while loading, though it hides an empty one otherwise.
- Clearing an Autocomplete closes its list, as deleting its text does.

## Tested

- `tests/combobox_states.rs` (10), the three Combobox fuzz tests with the new events, the bench with `combobox clearable`; matrix CX1 to CX9.
- Planted bugs: group `combobox-states`, 20.

## Learned

- `Response::clicked()` depends on how long the press lasted. Don't use it for controls.

## Follow-ups

- The input inside the popup (a Select with search), then the missing tests the ledger lists.
- Forms aren't Bisque's: the app checks the value and passes `invalid`.

## References

- Base UI `ComboboxInput.tsx`, `ComboboxClear.tsx`, `ComboboxChipRemove.tsx`; React Aria `useComboBox`; ledger `spec/ported/combobox.tsv`.
