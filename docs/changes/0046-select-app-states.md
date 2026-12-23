# 0046: Select: what the app can tell it, its own search results, clearing

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0046-*`

## What

- `Select::read_only`, `required`, `invalid`, `description`. A read-only select opens, to look through it, and changes nothing.
- `Select::loading`: it opens without options too and says "Loading…"; what arrives is presented on the chosen option.
- `Select::clear_button`: a button in the trigger that empties the select. Delete and Backspace on the closed trigger do the same.
- `Select::filtered(false)` and `known`: the options are the app's answer to `SelectOutput::query`.
- `Select::open`: the app opens and closes it.
- `SelectOutput<K>` has `cleared`, `highlighted` and `query`; `SelectState` has `read_only`, `invalid` and the list's `side`.
- Left and Right on the closed trigger choose the option before and after (single selection, not in a toolbar).
- Changed: a long list opens with the chosen option in the middle, not at the edge (Select and Combobox).
- Fix: typing on the closed trigger, leaving and coming back within the timeout went on with the old search.
- The ledger: all 770 reference tests of the Select have a verdict in `spec/ported/select.tsv`, and the 285 left in `combobox.tsv`.

## Why

- Coverage plan, step 2. The Combobox had most of these (0043, 0045); a Select needs them as much.

## How

- `filtered(false)`: keys that choose and come in the same frame as new text wait a frame, for the app's answer. While the app says `loading`, Enter, Alt+Up and Tab choose nothing from the old options.
- The names of what is chosen are kept with `collection::remember`, now shared with the Combobox.
- Read-only is the ListBox's: it puts the choice back before anything is drawn, so no frame shows another one. It copies the choice only on frames with input.
- The clear button is no Tab stop (as in the Combobox), so it has keys.

## Tested

- `tests/select_states.rs` (39), one in the gallery; matrix SO1 to SO17.
- Planted bugs: group `select-states`, 45.
- Not tested with a real screen reader or touch screen.

## Learned

- An app that searches answers a frame late even when it answers at once: the text of this frame is only told at its end.

## Follow-ups

- Not built, and marked so in the ledger: a list laid over the trigger with the chosen option on it (macOS), a select of nested lists (Zag's cascade select).
- Ledgers of Menu, Grid, NumberField, the overlays and the rest.

## References

- Base UI `SelectRoot.test.tsx`, `SelectFilterRoot.test.tsx`, `SelectItem.test.tsx`, `SelectTrigger.test.tsx`; Radix `select.test.tsx`; React Aria `Select.test.js`, `useSelect.ts`; React Spectrum `Picker.test.js`; Ariakit `select-*`; Zag `select.e2e.ts`, `cascade-select.e2e.ts`; ledger `spec/ported/select.tsv`.
