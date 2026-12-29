# 0149: Version 0.3.0

- **Date:** 2026-12-29
- **Phase:** 5
- **Status:** done
- **Commits:** see `git log -- docs/changes/0149-*`

## What

- The number 0.3.0, and what it brings, in `CHANGELOG.md`.
- README.md names the new version, `bisque-web` and `bisque-android`.
- Record 0148 says that not every fresh Mac loses letters.

## Why

Web and Android (#14, #15) were the aim of this version. It also has a fix that apps in a browser need: with 0.2.0 a click or Tab moves a
long page.

## How

- **0.3.0 and not 0.2.1,** since it brings something new, and Tab leaves an app in a browser, which it didn't.
- **What an app must do is in the changelog.** The public functions were compared with v0.2.0: none was taken away or changed.

## Tested

`cargo xtask check` compares the numbers (XT13).

## Learned

Nothing new.

## Follow-ups

None.

## References

- `docs/changes/0133-releases.md`
