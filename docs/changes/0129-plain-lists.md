# 0129: The plain look of lists, dialogs, tags and toasts

- **Date:** 2026-12-27
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0129-*`

## What

- `ui` for `Combobox`, `Autocomplete`, `ListBox`, `Tree`, `SearchList`, `TagGroup`, `Dialog` (also alert and popover), `HoverCard` and `Toasts`; `DialogParts::text`, `close_button` and `cancel_button`.
- Their painters in `plain`: `ComboboxPaint`, `list`, `tree_row`, `tag`, `dialog`, `card`, `title`, `toast`.

## Why

As 0128: whoever tries a component sees it without painting it first.

## How

- **One row for all lists.** The options of a select, a combobox, a list box, a search list and a tree are painted by the same function, so that they can't drift apart.
- **Lists scroll after eight rows** and lay out only the rows in view, however many there are.
- **A combobox is measured before it is painted,** so its look is a type, not a function: `ComboboxPaint`.
- **What floats has an edge, no shadow,** as the owner wants it. A dialog is at most 360 points wide, a popover and a hover card 280.
- **An urgent toast has a sign beside its red text:** not only its colour says so.

## Tested

LKL1 to LKL6, six planted bugs, the visual rules and the pictures of the gallery's page.

## Learned

- What a dialog or a menu covers is still there for the check of target sizes, and counts as if it were beside it. With one open, the tests measure its own parts instead.

## Follow-ups

- The other components: 0130.

## References

- [APG: Alert dialog](https://www.w3.org/WAI/ARIA/apg/patterns/alertdialog/)
- [shadcn/ui](https://github.com/shadcn-ui/ui), [Radix Themes](https://github.com/radix-ui/themes)
