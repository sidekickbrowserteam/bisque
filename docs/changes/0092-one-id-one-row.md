# 0092: One ID, one row

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0092-*`

## What

- Every row of `spec/test-matrix.md` has an ID of its own. About 100 were used two or three times.
- `cargo xtask check --lint` refuses an ID that is used twice.

## Why

- `spec/standards.md` refers to rows by ID, so it wasn't clear which test it meant (issue 33).

## How

- 153 rows have a new ID. One section keeps the prefix, the others got their own:

| Section | Was | Is |
|---|---|---|
| Press | P | PR (P is the probe's) |
| Snapshots and the driver | LT | DV |
| ToggleButton, Switch, Link; stable ids | TG | TGL (TG is the TagGroup's) |
| Disclosure, Accordion, Separator | AC | ACC (AC is the Autocomplete's) |
| Positions in a set (0029) | SP | SPS |
| Steady looks (0038) | SL | STL |
| Combobox and Autocomplete: states (0043) | CX | CBS |
| Select with a search field (0044) | SS | SSF |
| A search field in a menu (0049) | MS | MSF |
| Tooltip, Dialog, Toasts: reference tests (0052, 0054, 0055) | TT, DG, TS | TTR, DGR, TSR |
| Tabs, RadioGroup, ScrollArea (0057, 0059, 0064) | TC, RC, SC | TBR, RCR, SCA |
| Separator, Link in 0061 | SR, LK | SEP, LKR |
| Tree, TagGroup, Autocomplete (0066 to 0068) | TC, TG, AC | TRR, TGR, ACR |

- Within one section DG9 was used twice; the row of 0086 is DG20 now.
- Older records keep the IDs they were written with; this table translates them.

## Tested

- `an_id_is_one_row` (XT12) and a planted bug in `xtask`. The lint refused the matrix with one ID put back.

## Learned

- A rule that nothing checks is broken sooner or later, also in documents.

## Follow-ups

- None.
