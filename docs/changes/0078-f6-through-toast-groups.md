# 0078: F6 goes through every group of toasts

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0078-*`

## What

With several groups of toasts (two `Toasts` in two corners), F6 goes to the first, then the next, and after the last back to where the focus was. With one group nothing changes.

## Why

- The first group took every F6, so F6 never got to the others (issue 10).

## How

- The host lists the groups in the order they are shown, as it does the layers that keep overlays open.
- Where the focus was before the first group goes along from group to group. So F6, Escape and closing the last toast all give it back there, and a modal dialog doesn't pull it away on the way.

## Tested

- `toast_cases.rs`: three groups, with and without a modal dialog, twice round, from inside a toast, past an empty group; a group that empties in the frame F6 is pressed. Five planted bugs in `toast-cases`.

## Learned

- None.

## Follow-ups

- React Aria goes backwards with Shift+F6. Here it still does what F6 does.
