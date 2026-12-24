# 0093: The gallery publishes what was built, and a menu test

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0093-*`

## What

- The `gallery-latest` pre-release gets the files of the platforms that were built, also when one is missing. A file that wasn't built is taken away, and the notes say so. A `v*` release still needs all three.
- A test: the arrow keys work at once after the only usable item of a menu changed places.

## Why

- GitHub had no macOS machine for a build of `main`. Nothing was published, and `gallery` went on downloading an old one.
- The runs of all planted bugs on 0090 and 0091 had one that no test caught: "an arrow right after the current item moved leaves the menu".

## How

- `publish` runs unless the workflow was cancelled, as it is by a newer push.
- Since 0090 a menu whose size changes is laid out again before it is seen, which hides that a frame is missing. The test keeps the size. The arrow has to come around to the same item: otherwise the menu asks for the focus of another one, and that wins over egui's own arrows.

## Tested

- `menu_changes.rs`; the planted bug put in by hand: only the new test fails.
- The workflow can only be tried on `main`.

## Learned

- This is the third time that a second layout hid a planted bug (0087). A test about what happens in one frame has to keep the size of the overlay.

## Follow-ups

- Look at the first build of `main` without macOS: the Windows file has to be the new one.
