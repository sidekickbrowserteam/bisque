# 0119: A plain look

- **Date:** 2026-12-26
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0119-*`

## What

- `Button`, `Checkbox`, `CheckAll`, `RadioGroup`, `Switch`, `TextField` and `Select` have a method `ui` that shows them without any painting by the app: `Button::new("Save").ui(ui)`.
- The module `plain` has the painter of each part (`button`, `checkbox`, `check_box`, `radio`, `circle`, `switch`, `track`, `text_field`, `select`, `option`, `search`, `popup`, `focus_ring`) and its colours (`edge`, `wrong`, `placeholder`, `on`, `on_text`), for use inside `show`.
- In a text field in the plain look a press on its box, beside the text, goes to the text.
- The module `icon` has the nine signs these need, drawn as lines: tick, line, arrow, cross, eye, glass, warning, dots.
- What is disabled is faded to one half, in every component. It was a quarter, and an eighth inside a disabled group: hardly to be seen, above all on a light page.
- The gallery has a page "Plain look", painted by the library only. Its own colours are Tailwind's neutral greys and blue 600 now, as the owner wants them.

## Why

Until now nothing could be seen before the app had painted it. Whoever tries a component wants to see it first and to paint it later, or never. `show` stays as it is: the app that paints everything loses nothing.

## How

- **From egui's theme.** All colours are the app's `Visuals`, so a theme of the app, dark or light, is followed. Three are mixed from them, as egui's own are too weak: the edge of a field or box (egui's hardly stands out from the page), the red of an error in small letters, and the placeholder. What is on or ticked is nearly the colour of the text, from a picture the owner likes: it suits every theme.
- **The size doesn't depend on the state.** The ring is painted outside, the dots of a busy button in the place of its text, and the button that empties a search keeps its room.
- **Nothing moves and nothing has a shadow,** as the owner wants it. A state shows at once, so nothing asks for another frame either. A busy button has three dots that stand still. A list that floats has an edge.
- **Measures from the libraries that are taken as models.** The box of a checkbox and the circle of a radio are 18 points, corners 3, the dot 0.4 of the circle (the owner's picture). The track of a switch is 36 by 20 (Radix: 1.75 to 1) with a thumb 2 from its edge; off it is filled with the colour of an edge, so that it is seen (3 to 1), and the place of the thumb says the state without colour. The ring is 2 wide and 2 away (Radix). A field with the focus has a thicker edge in the colour of the ring instead of two lines. What is wrong has an icon beside its red text (Carbon).
- **The chosen option has a tick,** and only the one under the pointer or the keyboard a surface: with both as surfaces one had to guess which was which.
- **Icons are lines, not letters or pictures:** sharp at every scale, in the colour of the text, no font to load. The shapes are Lucide's. egui's lines have square ends, so round ones are added.
- **Names are painted, not added.** A field has its label above and its description below as paint only: the field itself says them to a screen reader, and a label of its own would be read twice.
- **Three ways, no settings.** `ui` for all of it, a painter of `plain` inside `show` for a part of it, `show` alone for none. A setting for each colour and distance would be a second theme beside egui's.
- **The box of a field** takes no clicks itself: the field looks where the press was, as the date range picker does. A box that takes clicks is something to press for a screen reader, and has no name.
- **Letters are in the middle of their box,** measured by the capital letters: egui puts the *line* in the middle, which has room for what goes below it, more or less in every font. They are placed by whole pixels: egui rounds a box and its text each for itself, and the two added up to a pixel and a half at 125 and 150 percent. A text field sits on whole points, as egui's margins are. The one line of every field of the library (also NumberField, Combobox, the searches of menus and selects) is now in the middle of its row in every look; it was at the top where the row is higher than its text.
- An error text that comes and goes moves what is below it. Give the field a description at all times if that matters, as the gallery does.

## Tested

`tests/plain.rs` (PK1 to PK10), the gallery's tests with the new page, and 19 planted bugs in group `plain`.

## Learned

The first test of the text in a field compared it to 1.5 points and let through what the owner saw at once. It is now to the pixel, at six scales, five sizes of text and three heights.

A finger that is lifted is over nothing in the same frame: egui has taken the pointer away. Where it was has to be known from the press. And a press of more than 0.8 seconds is no click to egui, so what a finger did is judged by how far it moved.

The same letter in the same font can be a pixel higher or lower in a `TextEdit` than in the text of a widget: egui gives the latter a line height and an alignment, and rounds after that. What measures a text has to lay it out as the text is.

Pictures of the page showed what no test had: a tick that vanished when disabled (it was faded twice), text too high in its field, an error that wasn't red, white text beside a black tick. With `override_text_color`, as the gallery's theme has it, egui puts that colour into text as it is laid out, and the colour given to the painter does nothing.

egui's `error_fg_color` on its light page is about 3.8 to 1, below the 4.5 that small text needs.

## Follow-ups

- The other components, once the look of these has been seen and agreed on.

## References

- [Lucide](https://lucide.dev), [shadcn/ui](https://github.com/shadcn-ui/ui), [Radix Themes](https://github.com/radix-ui/themes), [Carbon: select](https://www.carbondesignsystem.com/components/select/style)
- [Primer: toggle switch accessibility](https://primer.style/product/components/toggle-switch/accessibility), [Chrome: styling checkboxes](https://developer.chrome.com/docs/modern-web-guidance/guides/ui-components/checkbox)
- [WCAG 1.4.11 Non-text Contrast](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html), [2.5.8 Target Size](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html)
