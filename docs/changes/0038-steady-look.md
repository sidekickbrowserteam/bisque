# 0038: Nothing moves on focus, and headings stand by their options

- **Date:** 2026-12-23
- **Phase:** 2, group 7, follow-up
- **Status:** done
- **Commits:** see `git log -- docs/changes/0038-*`

## What

- **Library:** in lists with rows of one height (`ListBox::show_rows`, `Select`) and in the Combobox, the default heading of a section stands at the end of its row.
- **Gallery:** borders take their room from the padding, sections have more room above their heading than below, and list rows touch.

## Why

- Two reports from the gallery: its layout shifts, and a section's heading looks too close to the section before.

## How

- **Shifts were the gallery's.** An egui `Frame` counts its border in its size. Borders went from 0 or 1 to 2 points on focus, so focusing a page in the sidebar moved the whole page by 4 points. `bordered` keeps the sum of border and padding.
- **Headings were both.** The library drew its default heading at the top of its row, next to the options before it. In the gallery, the 16 points between cards also came between the rows of its lists.

## Tested

- A test hovers and focuses the controls of every gallery page and compares where everything is: over 9,000 moves before, none now. The Scroll area page compares sizes only, as Tab scrolls there.
- Heading to the options before and after: 12 and 4 points in ListBox and Select, 15 and 3 in Combobox. Matrix: SL1, SL2.
- Planted bugs: 4 of 4 caught.
- Not covered: moves caused by choosing or pressing.

## Learned

- For the styled layer: a component's size must not depend on its state. The test for it is cheap and belongs there from the start.

## Follow-ups

- Do the same in Gesso, for pressed and selected looks too.

## References

- egui `Frame` (`total_margin`); record 0037.
