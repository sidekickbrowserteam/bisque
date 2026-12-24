# 0067: TagGroup: the reference tests

- **Date:** 2026-12-24
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0067-*`

## What

New: `TagGroup::keep_on_escape` and `Grid::keep_on_escape`: Escape doesn't clear the selection, and is left for the dialog around them (as in lists and trees).

The ledger `spec/ported/taggroup.tsv`: 75 reference tests, none open. No bug was found.

## Why

- Coverage plan, step 2; the option was a follow-up of 0065.

## How

- As in the list: the key isn't taken out of the input.

## Tested

- `tests/tag_cases.rs` (7); matrix TG1-5. Planted bugs: group `tag-cases` (2).
- Not tested with a real screen reader or touch screen.

## Learned

- Nothing new: the tag group was written against the same reference tests.

## Follow-ups

- Not built: a limit on the rows with a "Show all" button (React Spectrum `maxRows`), tags that are links, a tooltip on a tag (a tag takes no focus of its own; `Tag::describe` says more).

## References

- React Aria `TagGroup`; React Spectrum `TagGroup`. Ledger in `spec/ported/`.
