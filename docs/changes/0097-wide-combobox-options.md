# 0097: A Combobox's list is as wide as its options

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0097-*`

## What

- The popup of a Combobox or Autocomplete is as wide as its field, or as its widest option or heading if the window has room for that. It was always as wide as the field, and what was wider was cut off.
- What is wider than the window scrolls sideways with the wheel. All of it can be pressed.
- For that a look says how wide it paints an option: `ComboboxLook::option_width`. It has a default, `None`, with which options are cut off as before. The wireframe look has it. `heading_width` has a default that fits the default heading.
- A section heading wider than its list scrolls into view in `ListBox::show_rows`, Select and SearchList. These keep their width.

## Why

- Content that is cut off can't be read (WCAG 1.4.10). Records 0090 and 0094 left these.

## How

- **The look says it, the list doesn't guess.** A look only paints, so nothing else knows its font and margins. Looking at the shapes it painted was the other way: that needs no new method, but knows only the rows in view, and only after they are painted.
- **The width follows the options, not the view.** It is measured when the list opens and when there are other options. Typing and scrolling don't change it. With new results it may grow, and it doesn't shrink before the list closes: a popup that gets narrower and wider with every letter is worse than one with room to spare.
- **Not all are measured.** Up to 100 options all are. Of more, the 100 with the longest names and the 100 with the longest name and description together are; a wide letter as in Chinese counts double. An option that is wider and was missed scrolls sideways once it is in view, and the popup stays as it is.
- Whether there are other options is seen from the length and the ends of their names, on every frame.
- Rows are painted as wide as the widest, so that the mark at the end of each is in one column. The list opens where the text starts, and goes back there when the text changes.
- Left and Right stay the text's.
- The default heading in a row no longer wraps: its second line was under the row.

Base UI and Radix give the popup of a Select the width of the trigger as its minimum and that of the window as its maximum. In Base UI's examples of Combobox and Autocomplete the popup is exactly as wide as the field, and options wrap. Here rows have one height, so they can't.

## Tested

- `combobox_wide.rs` (WO1 to WO7, WO9, WO10), `placement.rs` (WO8). One test compares every frame of lists that fit with those of a look that says no width: they are the same. Twenty-one planted bugs in `wide-options`; each was seen to fail by hand. Two older ones follow the changed lines. A third, options that show past the popup, was no longer caught by the bench, whose look now says its widths: it moved to `wide-options`, with a look that says none.
- Opening costs once 0.3 ms more for 20 options, 1.7 ms for 200 and 2.6 ms for 10,000 (3.1 instead of 0.46 ms). A frame with an arrow held down costs 0.01 ms more for 200 options and 0.07 ms for 10,000 (0.37 instead of 0.30 ms). Without `option_width` and sections nothing is measured.

## Learned

- egui knows of a bar beside the rows only on the frame after it was there. Right-to-left, where a list opens at the end of its scrolling, the first frame was off by the bar.

## Follow-ups

- No key scrolls a Combobox list that is wider than the window: Left and Right are the text's, as in a menu they are the submenus'.
- With filtering, a wide option that doesn't match keeps the popup as wide as it is, and one wider than the window keeps the list scrolling sideways.
- A look with a heading of its own should give `heading_width` too; the default measures the default heading.

## References

- Records 0088, 0090, 0094, 0096; Base UI `select/demos`, `combobox/demos`; Radix `select.tsx`.
