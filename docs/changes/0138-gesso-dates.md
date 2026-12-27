# 0138: Gesso: calendars, dates and colours

- **Date:** 2026-12-27
- **Phase:** 4
- **Status:** done
- **Commits:** see `git log -- docs/changes/0138-*`

## What

- In `gesso-ui`: `date.rs` (calendar for a day or a range, date field, both date pickers) and `color.rs` (colour field, colour picker).
- For looks outside of the library: `Calendar::fit`, and `name`, `about` and `is_disabled` of the date and colour fields.
- `field::checked` in `gesso-ui`, for a field that knows only when it is shown whether it is wrong.
- A page "Gesso, dates" in the gallery.

## Why

The last components of #17.

## How

- **A chosen day looks like the most important button.** Days between the ends of a range are grey, today has a line below it.
- **The area and the sliders of a colour are the ones of `plain`:** they show colours, not the look of an app.
- **The names of the colour picker come from the app,** since the library has no words for them.

## Tested

GSO17 and GSO18, three planted bugs, the visual rules and the pictures of the page.

## Learned

- **In a narrow place a calendar has no room for the name of a month, a year and two arrows.** The arrows go first: the words still open their lists.

## Follow-ups

- The example app: #17.

## References

- [shadcn/ui: Calendar](https://ui.shadcn.com/docs/components/calendar), [Date Picker](https://ui.shadcn.com/docs/components/date-picker)
