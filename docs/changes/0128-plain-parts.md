# 0128: The plain look of menus, tabs, sliders and more

- **Date:** 2026-12-27
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0128-*`

## What

- `ui` for `MenuButton`, `Tabs`, `Slider`, `Meter`, `ProgressBar`, `ToggleButton`, `ToggleGroup`, `Disclosure`, `Accordion`, `Link`, `Separator`, `Tooltip` and `NumberField`; `MenuParts::add` for an item.
- Their painters in `plain`: `menu_button`, `menu`, `menu_item`, `tab`, `slider`, `meter`, `toggle`, `disclosure`, `link`, `separator`, `tooltip`, and `link_color`.
- Two icons: an arrow to the right and one to the left.

## Why

The first components with a look of their own (0119) are agreed on. These follow the same style.

## How

- **What is on has one colour everywhere:** a toggle, the line of a tab, the filled part of a slider and of a meter are in `plain::on`, as a ticked box is.
- **A menu is as wide as its widest row.** Its rows are laid out one by one, so the first ones can't know. The width is kept from the pass before, and the frame is laid out again when a wider row turns up; nobody sees the first try.
- **A progress bar that doesn't know how far it is** has dashes along all of it. They stand still, as the owner wants no animations. A screen reader hears that it is under way, not how far.
- **A link has a line under it:** its colour alone doesn't say so to everyone. egui's own blue is 2.8 to 1 on its light page, so it is mixed with the colour of the text.
- **The tab that is shown** has a line, below it or at its start, not only a stronger colour.
- What lies close together (tabs, rows, questions) has its focus ring inside, as the neighbour would cover it.

## Tested

PP1 to PP8, nine planted bugs, the visual rules and the pictures of the gallery's page.

## Learned

A row of radios or toggles that has no room made its card wider than the page, and all the cards after it. Now they are one below the other there. The page was already too wide in this way since 0119; the test of target sizes showed it only when a button came to lie right at its edge.

## Follow-ups

- Dialog, popover, hover card, toast, combobox, lists, tree, grid, calendar, date and time fields, colour, tags, toolbar, menu bar and context menu have no `ui` yet.

## References

- [WCAG 1.4.1 Use of Color](https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html), [1.4.11 Non-text Contrast](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html)
- [shadcn/ui](https://github.com/shadcn-ui/ui), [Radix Themes](https://github.com/radix-ui/themes)
