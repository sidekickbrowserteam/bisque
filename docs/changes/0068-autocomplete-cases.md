# 0068: Autocomplete: the reference tests

- **Date:** 2026-12-24
- **Phase:** 2, coverage plan step 2 (the last component)
- **Status:** done
- **Commits:** see `git log -- docs/changes/0068-*`

## What

Fixed: a field that turned read-only while it showed a suggestion nobody had accepted yet took that suggestion as its value afterwards. Now the typed text comes back.

The ledger `spec/ported/autocomplete.tsv`: 177 reference tests, none open. With it every component has its ledger.

## Why

- Coverage plan, step 2.

## How

- The core drops the completion when it is synced read-only.

## Tested

- `tests/autocomplete_cases.rs` (9); matrix AC1-5. Planted bugs: group `autocomplete-cases` (2).
- Not tested with a real screen reader, touch screen or input method.

## Learned

- React Aria's `Autocomplete` is something else than ours: a field that filters a list or a menu that always shows, with the focus staying in the field (a command palette).

## Follow-ups

- Not built: that field over a list or menu that always shows; suggestions with submenus; suggestions that are links.
- Coverage plan step 3: each component's own cases.

## References

- React Aria `Autocomplete`, `useSearchAutocomplete`; Base UI `Autocomplete`. Ledger in `spec/ported/`.
