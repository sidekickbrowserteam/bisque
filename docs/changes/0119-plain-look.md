# 0119: A plain look

- **Date:** 2026-12-26
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0119-*`

## What

- `Button`, `Checkbox`, `CheckAll`, `TextField` and `Select` have a method `ui` that shows them without any painting by the app: `Button::new("Save").ui(ui)`.
- The module `plain` has the painter of each part (`button`, `checkbox`, `check_box`, `text_field`, `select`, `option`, `search`, `popup`, `focus_ring`) and its colours (`edge`, `wrong`, `placeholder`, `on_chosen`), for use inside `show`.
- In a text field in the plain look a press on its box, beside the text, goes to the text.
- The gallery has a page "Plain look", painted by the library only.

## Why

Until now nothing could be seen before the app had painted it. Whoever tries a component wants to see it first and to paint it later, or never. `show` stays as it is: the app that paints everything loses nothing.

## How

- **From egui's theme.** All colours are the app's `Visuals`, so a theme of the app, dark or light, is followed. Three are mixed from them, as egui's own are too weak: the edge of a field or box (egui's hardly stands out from the page), the red of an error in small letters, and the placeholder. What is on the colour of the selection has the theme's colour for it, or white or black if that can't be read: the gallery's own theme had such a pair.
- **The size doesn't depend on the state.** The ring is painted outside, the spinner of a busy button in the place of its text, and the button that empties a search keeps its room.
- **Names are painted, not added.** A field has its label above and its description below as paint only: the field itself says them to a screen reader, and a label of its own would be read twice.
- **Three ways, no settings.** `ui` for all of it, a painter of `plain` inside `show` for a part of it, `show` alone for none. A setting for each colour and distance would be a second theme beside egui's.
- **The box of a field** takes no clicks itself: the field looks where the press was, as the date range picker does. A box that takes clicks is something to press for a screen reader, and has no name.
- **The text of a field** is in the middle of its row also where the app's `interact_size` makes the row higher. It was at the top, in every look.
- An error text that comes and goes moves what is below it. Give the field a description at all times if that matters, as the gallery does.

## Tested

`tests/plain.rs` (PK1 to PK7), the gallery's tests with the new page, and 14 planted bugs in group `plain`.

## Learned

Pictures of the page showed what no test had: text too high in its field, an error that wasn't red, white text beside a black tick. With `override_text_color`, as the gallery's theme has it, egui puts that colour into text as it is laid out, and the colour given to the painter does nothing.

egui's `error_fg_color` on its light page is about 3.8 to 1, below the 4.5 that small text needs.

## Follow-ups

- The other components, once the look of these four has been seen and agreed on.

## References

- [WCAG 1.4.11 Non-text Contrast](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html), [2.5.8 Target Size](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html)
