# 0137: Gesso: comboboxes, lists, trees, grids, numbers

- **Date:** 2026-12-27
- **Phase:** 4
- **Status:** done
- **Commits:** see `git log -- docs/changes/0137-*`

## What

- In `gesso-ui`: `combobox.rs` (autocomplete too), `list.rs` (list box, search list), `tree.rs`, `tag.rs`, `toggle.rs` (groups too),
  `number.rs`, `code.rs`, `grid.rs`.
- For looks outside of the library: `name`, `about` and `is_invalid` of those that have them, `Combobox::is_multiple`,
  `ToggleGroup::items` and `is_horizontal`.
- Pages "Gesso, lists" and "Gesso, inputs" in the gallery.

## Why

The next components of #17.

## How

- **One way to paint a row** (`select::row`), for the options of selects, comboboxes and lists and for the nodes of trees.
- **A toggle that is on looks like the most important button,** one that is off like an outlined one: seen without knowing the colours.
- **A row of a grid that is chosen is darker than one under the pointer,** and rows have lines between them.

## Tested

GSO14 and GSO15, three planted bugs, the visual rules and the pictures of the pages.

## Learned

- **egui wraps only what is a single widget:** the boxes of a code are more than that, and stayed in one row (GSO15).
- **A field that fits proves nothing about wrapping:** the test had four boxes, which fit, and the planted bug showed it.

## Follow-ups

- Dates and colours, and the example app: #17.

## References

- [shadcn/ui: Combobox](https://ui.shadcn.com/docs/components/combobox), [Table](https://ui.shadcn.com/docs/components/table),
  [Toggle Group](https://ui.shadcn.com/docs/components/toggle-group)
