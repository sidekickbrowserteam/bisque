# 0058: Checkbox group, "select all"; Checkbox and Switch: the reference tests

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0058-*`

## What

New:

- `CheckboxGroup`: several checkboxes under one name; disabled, read-only, required or invalid together.
- `CheckAll`: one checkbox for all of them. It is mixed while some are checked, goes round all, none and the mix there was before, and leaves locked ones alone.
- `Checkbox`: `read_only`, `required`, `invalid`, `description`. `Switch`: `required`, `description`.

The ledger `spec/ported/checkbox.tsv`: none of 588 reference tests open.

Fixed, seen failing first: something appearing above a radio group, a toolbar or a menu bar took the focus out of it (as in tabs, 0057).

## Why

- Coverage plan, step 2. Every reference library has the group, and "select all" is easy to get wrong by hand: the gallery's own lost the mix.

## How

- `bisque_core::toggle::All` remembers the mix and how it left the values; any other change starts it anew, so nobody has to tell it (Base UI tracks proposals and commits for the same).
- The group is noted while its content is laid out, so its checkboxes know that they are read-only or invalid; "all" says which checkboxes it controls (APG).
- ARIA has no "required" for a group: it is said in its description (`Text::required`, translatable).
- The ids of radio group, toolbar and menu bar come from their names.

## Tested

- `tests/checkbox.rs` (13, one with 400 random steps), 4 in the core; matrix CB1 to CB7.
- Planted bugs: group `checkbox-cases`, 19.
- Not tested with a real screen reader or touch screen.
- The bench no longer noticed a menu that keeps the width of its old text (menus have scrolled since 0047). `a_menu_is_as_large_as_its_items_are_now` does.

## Learned

- Inside `accesskit_node_builder` egui's lock is held: reading the locale there waits for ever.

## Follow-ups

- A group within a group: the app gives `CheckAll` the values of both.

## References

- APG checkbox (two and three states), switch; React Aria `useCheckbox`, `useCheckboxGroup`, `useSwitch`; React Spectrum; Radix `checkbox`, `switch`; Base UI `checkbox`, `checkbox-group` (`useCheckboxGroupParent`), `switch`; Ariakit `checkbox`. Ledger `spec/ported/checkbox.tsv`.
