# 0087: Dialogs that keep their size, and two hover cards in a frame

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0087-*`

## What

Three tests, no change to the library:

- a dialog that keeps its size opens on the pressed button of a group;
- a dialog that keeps its size opens on the selected tab;
- of two hover cards never both show, looked at in every frame while the pointer goes to and fro.

## Why

- The run of all planted bugs on `main` after 0085 had three that no test caught. A pull request tries only those that its changes affect, so they weren't seen before.

## How

- Since 0084 an overlay whose size changes as it opens is laid out a second time before it is seen. By then a group knows its items, and chooses the right one without `rove::prefer`. A dialog that keeps its size has no second layout and still needs it.
- The hover card test counts the cards in every frame, not only once they have settled.

## Tested

- Each planted bug put in by hand: only the new test fails. `button_cases.rs` (BC6), `tabs_cases.rs` (TC6), `hover_card.rs` (HC2).

## Learned

- After a change to how overlays are laid out, run all planted bugs, not only those the change affects.

## Follow-ups

- Some test IDs in the matrix are used more than once (TC6 three times).
