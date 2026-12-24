# 0070: Layout cases of single components

- **Date:** 2026-12-24
- **Phase:** 2, coverage plan step 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0070-*`

## What

Tests for the cases of the coverage plan's section 3 that neither the bench nor a component's own tests had: growing panels, tags wider than their group, options of different heights, deep trees in narrow places, long numbers, chips that wrap, submenus without room. No bug was found.

## Why

- Coverage plan, step 3.

## How

- `tests/own_cases.rs`, one test per case, on the drawn rectangles and on what a click there does.

## Tested

- 7 tests; matrix OC1-7. Planted bugs: group `own-cases` (3).

## Learned

- The bugs of this step were all in the overlays (0069), which had not been on the bench.

## Follow-ups

- Open in the plan: P9 (targets of at least 24 points) and the parts of P5 and P7 marked there; most depend on the look, so they belong to Phase 3.
- Left to the look: a box beside the first line of a long label, a trigger that keeps its width, shortcut text that lines up, separators at full length.

## References

- `spec/coverage-plan.md`, section 3.
