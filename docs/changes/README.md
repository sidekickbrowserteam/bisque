# Change records

One file per phase or notable change, so anyone (including a future us) can see **what** was done,
**why**, **how**, and what we learned, without digging through diffs.

- Name: `NNNN-short-slug.md`, numbered in order (`0001-phase-0-spike.md`, `0002-focus-scope.md`, …).
- Write it in the same commit as the change. A commit that changes behavior or a decision without a
  record (new or updated) is incomplete.
- Small fixes don't need their own record: add a line under "Follow-ups / changes since" in the
  record they belong to, or rely on the commit message.
- Decisions that change `PLAN.md` are written here first, then `PLAN.md` is updated.

## Template

```markdown
# NNNN: Title

- **Date:** YYYY-MM-DD
- **Phase:** 0 / 1 / …
- **Status:** done | in progress | superseded by NNNN
- **Commits:** <short shas, filled in after committing>

## What
What changed, in a few bullets: crates, components, public API.

## Why
The problem or goal, and which PLAN.md decision or research finding drove it.

## How
The approach and the important details (state machine shape, egui mechanisms used, trade-offs).
Alternatives considered and why they lost.

## Tested
Which tests prove it (files, counts), what was checked by hand, what is not covered yet.

## Learned
Surprises, egui/AccessKit quirks, rules we now follow.

## Follow-ups
What this leaves for later, with the phase it belongs to.

## References
Source files in ../bisque-refs, APG pages, research sections, issues.
```
