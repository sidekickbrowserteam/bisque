# 0139: An example app in the look of Gesso

- **Date:** 2026-12-27
- **Phase:** 4
- **Status:** done
- **Commits:** see `git log -- docs/changes/0139-*`

## What

- "Things to do", an app with a menu bar, a field, a filter, a list with checkboxes, a dialog to edit, a question before much is
  deleted, and messages with "Undo". A page of the gallery, and `cargo run -p bisque-gallery --example tasks` in a window of its own.
- `gesso-ui`: `toast::with_action`, a toast with a button.
- `bisque-test`: a target in a modal dialog isn't compared with those behind it, which can't be pressed then.
- `gesso-ui`: buttons with an outline or only text have the theme's `accent` under the pointer.

## Why

The end of #17. A page for each component shows how it looks. An app shows how they work together, and is something to begin from.

## How

- **In the gallery,** so that every rule for pages and every picture is for the app too.
- **It edits a copy.** "Cancel" and Escape only drop it.
- **A message with "Undo" stays until it is closed:** who reads slowly needs the button too (WCAG 2.2.1).
- **Buttons that look the same say what they are for:** "Edit" is "Edit Water the plants" for a screen reader.

## Tested

GSO19, GSO20, LT14, five planted bugs, the visual rules and the pictures of the page.

## Learned

- **An app finds what pages don't:** the toast of Gesso had no place for a button, and in the dark a menu that is
  open could hardly be told from the others on a card of the gallery (28 against 23 of 255).

## Follow-ups

None.

## References

- [WCAG 2.2.1, timing adjustable](https://www.w3.org/WAI/WCAG22/Understanding/timing-adjustable)
