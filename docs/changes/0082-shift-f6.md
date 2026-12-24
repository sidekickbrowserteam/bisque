# 0082: Shift+F6 goes back through the toasts

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0082-*`

## What

Shift+F6 goes through the groups of toasts the other way round: the last one first, and from the first back to where the focus was.

## Why

- It did what F6 does. React Aria goes backwards. Left open in 0078.

## How

- From the page, only the last group answers it; inside, the group before takes the place of the one after. With one group it does what F6 does.

## Tested

- `toast_cases.rs`: three groups, with and without a modal dialog; F6 undoes it; one group. Matrix TS7, two planted bugs in `toast-cases`.

## Learned

- None.

## Follow-ups

- None.
