# 0074: Guards nobody needed any more

- **Date:** 2026-12-24
- **Phase:** 2, coverage plan
- **Status:** done
- **Commits:** see `git log -- docs/changes/0074-*`

## What

- `tag_group.rs` and `tree.rs` no longer look themselves for a press on a button or toggle inside a tag or node.
- The core has a test that the arrows leave the text of a read-only Autocomplete alone in the frame of the key.

## Why

- The first run of all 1,124 planted bugs in one go, on GitHub, left three uncaught.

## How

- Since 0057, `press` ignores presses that go down on a control inside another. The two guards of our own did nothing after that, and their planted bugs went with them; those of `press` stay. The same happened to Select in 0065.
- The third was a missing test. Since 0068, `sync` drops a completion of a read-only field, which hid the bug from the tests with real frames. Without the guard the text would be wrong for one frame, so it stays.

## Tested

- The suites of tags, tree, chips, combobox and the core. All planted bugs run again on GitHub: the result is in the pull request.

## Learned

- Running only the groups of the files a step touched misses this: a new shared guard makes others needless in files nobody changed. All bugs now take about 14 minutes on GitHub, so they run at the end of every step.

## Follow-ups

- None.
