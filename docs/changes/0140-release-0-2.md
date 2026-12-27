# 0140: Version 0.2.0

- **Date:** 2026-12-27
- **Phase:** 4
- **Status:** done
- **Commits:** see `git log -- docs/changes/0140-*`

## What

- The number 0.2.0, and what it brings, in `CHANGELOG.md`. The section of 0.1.1 is there too, from `release/0.1`.
- README.md says that Gesso is built, and names the new version.

## Why

Gesso has a look for every component (#17), which was the aim of this version.

## How

- **0.2.0 and not 0.1.2,** since it brings something new, and files of Gesso from 0.1 have to be updated together.
- **What an app must do is in the changelog.** The public functions were compared with v0.1.0: in `bisque-ui` nothing was taken away
  or changed. In `gesso-ui` only `button::ring` was.

## Tested

`cargo xtask check` compares the numbers (XT13).

## Learned

Comparing the public functions before a release finds what the changelog forgot: `button::ring` wasn't in it.

## Follow-ups

None.

## References

- `docs/changes/0133-releases.md`
