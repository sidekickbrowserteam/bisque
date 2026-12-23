# 0042: Every Combobox test of the reference libraries has a verdict

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0042-*`

## What

- The 1,363 tests of Base UI and Ariakit are sorted too. Of all 1,535: 364 are covered by a test of ours, 590 don't apply, 32 differ on purpose, 549 are open.
- 26 more cases in `tests/combobox_ported.rs`.
- Fixed: the default filter ignores accents, so "cafe" finds "Café". So does typing to find an option in Select, List and Menu when the accent is a mark of its own (`e` + U+0301).

## Why

- All four libraries compare without accents. Select's typing did already, the Combobox didn't.

## How

- `contains_words` uses `typeahead::fold`, which now drops U+0300 to U+036F as well.
- The first version made typing over 10,000 options take 47 to 66 ms a frame, and the gate stopped it. Plain text is now compared without a copy (about 2 ms), and letters with accents are looked up in a table.
- Verdicts were given from the names of the reference tests, not from their code (see 0041).
- Two decisions, both in the ledger as `differs`: emptying the search of a multiple Combobox highlights nothing (Base UI goes back to the first chosen option, where Enter would drop it), and typed text always filters, also when it equals the chosen label.

## Tested

- `tests/combobox_ported.rs` (37 in all) and `collection::tests::filter_is_case_insensitive_and_word_based`; matrix CL11 to CL20.
- `stress.rs` types over 10,000 accented options, a fuzz test compares both ways through the filter, and `the_quick_fold_is_the_same_for_every_character` covers all of Unicode.
- Planted bugs: 3 more in `ledger-combobox`.

## Learned

- Of the 26 cases two failed at first: the accents, and one where the test itself pressed an option in the list that covered the chip. Tests should look for a control where it can be seen.

## Follow-ups

- Open, about half: tests of Ariakit's Select, to be sorted with the Select.
- Open, as missing features: read-only, required and invalid, a loading state, a clear button, opening on a click in the input, the input inside the popup, a limit, options in a grid.
- Open, as missing tests: among them results filtered by the app, inline completion while deleting, chips with modified keys, press-drag-release from the button.

## References

- `spec/ported/combobox.tsv`; Base UI `packages/react/src/combobox`; Ariakit `combobox-*` examples.
