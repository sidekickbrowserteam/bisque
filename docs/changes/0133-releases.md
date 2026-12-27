# 0133: Releases with a number

- **Date:** 2026-12-27
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0133-*`

## What

- `CHANGELOG.md`: what each version brings to an app. The first one is 0.1.0.
- How a version is released, and how a bug is fixed for one that apps use already: CONTRIBUTING.md, "Releases".
- `cargo xtask release TAG` prints the text of a release. `cargo xtask check` finds a version that was forgotten in the changelog or
  the README.
- A tag is only built if every check passed on its commit: the gate on Linux and Windows, and all planted bugs.
- A pull request becomes one commit on `main` (squash) instead of a commit and a merge.
- `cargo gesso init` names the version of `bisque-ui` that its files were tested with.

## Why

The owner wants bugs to be fixed in a way that apps which depend on Bisque can follow, and a history that is easy to read. Until now
an app could only take what `main` was at the moment.

## How

- **Tags, not crates.io:** cargo takes a git tag as a dependency, and nothing has to be published under names that aren't checked yet.
- **A branch for an old version only when it is needed.** Most fixes can be released from `main`. Branches that nobody needs would
  still have to be looked after.
- **Fixes go to `main` first** and are then taken over, so that no later version has the bug again. With one commit for each change,
  `git cherry-pick -x` takes exactly one.
- **The checks are asked for, not run again:** the workflow looks at which jobs passed on the commit of the tag.
- The rule that the screen reader test must be done before any release is now one for 1.0; until then every release says that it isn't.

## Tested

XT13 and two planted bugs. The workflow for tags runs for the first time with v0.1.0.

## Learned

Nothing.

## Follow-ups

- crates.io, once the names are checked: #17.

## References

- [Cargo: git dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#specifying-dependencies-from-git-repositories),
  [versions before 1.0](https://doc.rust-lang.org/cargo/reference/semver.html), [Keep a Changelog](https://keepachangelog.com)
