# 0134: Gesso: radios, switches, tabs, menus

- **Date:** 2026-12-27
- **Phase:** 4
- **Status:** done
- **Commits:** see `git log -- docs/changes/0134-*`

## What

- `radio.rs`, `switch.rs`, `tabs.rs` and `menu.rs` in `gesso-ui`, which `cargo gesso add` copies. `menu.rs` has the menu button, the
  context menu and the menu bar.
- For looks outside of the library: `name` of switches, menu buttons and radio groups, `about`, `is_invalid`, `is_horizontal` and
  `items` of radio groups, `is_horizontal` of tabs, `plain::menu_in`.
- A page "Gesso, more" in the gallery.

## Why

The next components of #17, in the order of the gallery.

## How

- **Shared parts stay where they are first needed:** a mark with a text beside it is in `checkbox.rs`, the face of a button with an
  icon in `button.rs`, a row of a list in `select.rs`. The tool copies those files too.
- **Items are functions,** `item(ui, menu, "Open", "Ctrl+O")`, as `MenuParts` belongs to the library and can't get methods in an app.
- **A chosen tab has a line,** not only another surface: a grey on a grey is hardly seen.

## Tested

GSO9 and GSO10, four planted bugs, the visual rules and the pictures of the page.

## Learned

Nothing.

## Follow-ups

- The other components: #17.

## References

- [shadcn/ui: Radio Group](https://ui.shadcn.com/docs/components/radio-group), [Tabs](https://ui.shadcn.com/docs/components/tabs),
  [Dropdown Menu](https://ui.shadcn.com/docs/components/dropdown-menu)
