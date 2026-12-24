# 0075: Speed tests apart

- **Date:** 2026-12-24
- **Phase:** 2, tooling
- **Status:** done
- **Commits:** see `git log -- docs/changes/0075-*`

## What

- The 19 tests with a time limit have names that start with `speed_`. `cargo xtask check` runs them after the others, one at a time; planted bugs are tested without them.

## Why

- On a busy machine they fail with nothing wrong. That stops a check for no reason, and makes a planted bug look caught when no test noticed it (issue 6).

## How

- By name, with cargo's own `--skip`: no list to keep, no attribute, and `cargo t` still runs all.
- **Rejected:** wider limits on GitHub. They would hide a real slowdown there and still not make a "caught" sure.

## Tested

- All planted bugs without the speed tests, on GitHub: the result is in the pull request.

## Learned

- A planted bug that makes the grid lay out every row was caught only by a count inside its speed test, and got away once those were skipped. The count is a test of its own now, `only_the_rows_in_view_are_laid_out`; the other speed tests only measure, or check what another test does too.

## Follow-ups

- Nothing forces the prefix on a new test with a time limit.
