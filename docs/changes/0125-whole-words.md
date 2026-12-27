# 0125: Lists of months and years show whole words

- **Date:** 2026-12-27
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0125-*`

## What

- `plain::list_width` says how wide a popup has to be for its options to be whole. The gallery's lists of months and years use it.
- `ColorWheelState::gradient` takes the size of a pixel, and both edges of the ring are smooth.
- The text of a disabled combobox is weak, as in the other fields.
- Gallery: 8 points between the things in a card, not the 16 between cards; toolbars and the horizontal radio group are in a line; drawn arrows and ticks where there were letters; the arrows of a calendar are on one line with the rest, and the calendar button of a date is in its box.
- The pictures show the lists of months and years open.

## Why

The owner saw months and years cut short. A list is as wide as its button unless told otherwise, and the button of the year is as narrow as a year: with the padding and the room of the tick nothing was left. The tests looked only at the row of buttons, and no picture had the list open. The rest was found by going through the pictures of all pages.

## How

- **The app says the width.** Measuring every option in `Select` itself would cost too much with thousands of them, so the helper is for short lists.
- egui puts each thing in a row in the middle of what the row is so far. A row that knows its height from the start has them on one line.

## Tested

CAL28. `no_words_are_cut_short` opens the lists of every page and fails when egui cuts any words short. Three planted bugs in group `steady-look`.

## Learned

Something that opens needs a test and a picture of it open.

## Follow-ups

- In a date field the room of each part is that of its widest number, so narrow numbers leave uneven space beside the separators.

## References

- [Radix Select: `--radix-select-trigger-width`](https://www.radix-ui.com/primitives/docs/components/select)
