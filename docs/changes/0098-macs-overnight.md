# 0098: macOS is checked overnight and holds nothing up

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0098-*`

## What

- `macos.yml`: the gate on macOS, tried six times a night until it has passed for the newest commit of `main`. By hand for any branch.
- `gallery.yml` builds for macOS only for a release and when asked for (`-f macos=true`). `gallery-latest` has Windows and Linux.

## Why

- GitHub had no macOS machine for most runs of 2026-12-24 and cancelled the jobs after about 15 minutes. The gate has never run on macOS (issue 5).
- The gallery was published only after that wait (0093), and the next merge cancelled it. So `gallery-latest` stayed two merges behind.

## How

- A first job on Linux asks whether the workflow has succeeded for this commit. If so the rest is skipped.
- The list of systems in `gallery.yml` depends on what started it.

## Tested

- The gallery workflow on its pull request: Windows and Linux are built, and no macOS job is there. The overnight run and the build for a release can only be seen once this is on `main`, and at the next tag.

## Learned

- A job that waits for a machine counts as running: with `cancel-in-progress` the next push throws away what the other jobs have built.

## Follow-ups

- Read the first nights and fix what the gate finds on macOS (issue 5).

## References

- Records 0071, 0076, 0093.
