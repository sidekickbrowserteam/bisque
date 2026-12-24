# 0073: Pull requests, and faster checks

- **Date:** 2026-12-24
- **Phase:** 2, tooling
- **Status:** done
- **Commits:** see `git log -- docs/changes/0073-*`

## What

- `check.yml` runs on every pull request: the gate, and the planted bugs the change can affect. One check, `all-green`, stands for all of them.
- `xtask`: `check --lint` and `--tests`; `mutants --changed COMMIT`; `mutants --save-hints` and `xtask/mutants-first.txt`.
- `CONTRIBUTING.md`, forms for issues and pull requests.

## Why

- A team will review and try the changes. Answers to a pull request must come quickly.

## How

- **Which test catches which bug** is kept in the repository. A fresh checkout knew nothing and built 6.7 test programs per bug on average; now it starts with the one that caught it last time. Only the whole group can still say "not caught".
- **Side by side:** lints, tests and planted bugs start together. A run counts only if all are green, so a test that fails by itself can't pass for a caught bug.
- **`--changed`** takes a bug if its file, or a test file named by its group, differs from the base, or if it is new. A change in another file can still weaken a test: run all bugs by hand at the end of a step.
- **Caches** hold what our crates need, not our crates, and an older one is used when a dependency changes. No debug info; incremental builds only for planted bugs, which build again and again.
- **Rejected:** one program for all tests, the usual advice for slow links. Every planted bug would then rebuild all tests.

## Tested

- `xtask`'s own tests: the order of saved hints, which bugs a change affects, shards.

## Learned

- GitHub lists a workflow that starts by hand only after a push that changes its file on the default branch.

## Follow-ups

- Time limits in tests on a busy machine (issue 6).
- macOS (issue 5).
