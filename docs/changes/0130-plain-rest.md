# 0130: The plain look of dates, colours, codes, grids and bars

- **Date:** 2026-12-27
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0130-*`

## What

- `ui` for `Calendar`, `DateField`, `DatePicker`, `DateRangePicker`, `ColorArea`, `ColorSlider`, `ColorWheel`, `ColorField`, `ColorSwatch`, `CodeField`, `Grid`, `Toolbar`, `ButtonGroup`, `Menubar` and `ContextMenu`.
- In menus `MenubarParts::add`, `MenuParts::add_checkbox`, `add_radio`, `add_menu` and `add_separator`; in calendars `CalendarParts::months` and `month_width`.
- Their painters in `plain`.

## Why

With them every component that has a look can be shown without painting it: the simple look is complete, and Gesso can start from it.

## How

- **A date field says what is wrong with it** in the line below it, where its description was.
- **Several months are beside each other where there is room,** and below each other elsewhere; days get narrower before that, to 24 points at least.
- **Between the ends of a range** the colour of what is on is paler, and the text keeps its own: only the ends look chosen.
- **A slider for a colour has a length, an area a size:** they have no text to measure.

## Tested

LKR1 to LKR6, five planted bugs, the visual rules and the pictures of two pages.

## Learned

- The gallery had painted all of this already, for its own pages. What is in `plain` now is mostly that, with the colours of the app's theme instead of the gallery's.

## Follow-ups

- The gallery's pages for dates and colours could use these painters instead of their own.

## References

- [React Aria: Calendar](https://react-aria.adobe.com/Calendar)
- [WCAG 2.2: Reflow](https://www.w3.org/WAI/WCAG22/Understanding/reflow.html)
