# 0059: RadioGroup: the reference tests, descriptions

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0059-*`

## What

New: `RadioGroup::description` (help or an error text for the group) and `describe` (what is said about one radio: a price, why it is disabled). The ledger `spec/ported/radio.tsv`: none of 363 reference tests open.

## Why

- Coverage plan, step 2. The references describe both; ours could describe neither.

## How

- `describe` is a function of the key, so items carry nothing they don't need.

## Tested

- `tests/radio_cases.rs` (8); matrix RC1 to RC5. All but the first passed at once: they hold what already worked.
- Planted bugs: group `radio-cases`, 5.
- Not tested with a real screen reader or touch screen.

## Learned

- Nothing new.

## Follow-ups

- One difference is kept: an arrow on the only radio that can be used checks it (Base UI leaves it).

## References

- APG radio group (three examples); React Aria `useRadioGroup`; React Spectrum; Radix `radio-group`; Base UI `radio-group`; Ariakit `radio`. Ledger `spec/ported/radio.tsv`.
