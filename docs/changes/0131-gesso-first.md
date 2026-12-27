# 0131: Gesso begins: theme, button, checkbox, text field, select

- **Date:** 2026-12-27
- **Phase:** 4
- **Status:** done
- **Commits:** see `git log -- docs/changes/0131-*`

## What

- The crate `gesso-ui` with `theme.rs`, `button.rs`, `checkbox.rs`, `field.rs` and `select.rs`: the files that an app will copy.
- For looks outside of this library: `name` of buttons and checkboxes, `name`, `about` and `is_invalid` of text fields and selects, `TextFieldParts::button` and `press_around`, the names of `ButtonOutput` and `CheckboxOutput`, `plain::level`, `input_drop`, `next_line`, `text_width` and `faded`.
- A page "Gesso" in the gallery.

## Why

The plain look is for tools and prototypes. Gesso is a finished design that is the app's own after copying (#17, `research/07-gesso.md`).

## How

- **A function per component,** not a builder of its own: `button(ui, Button::new("Delete"), Variant::Destructive)`. All settings of the headless component stay as they are, and a new one there needs no change in the copied file.
- **`paint` beside it** has only the look, for a `show` with a text of the app's own.
- **What a look needs is in the library.** The files need to know a component's name to show it, and how to put capital letters in the middle of a box: both were private.
- **The theme is stored in the context** and also sets egui's `Visuals`, so that what isn't styled yet fits in.

## Tested

GSO1 to GSO8, eight planted bugs, the visual rules and the pictures of the page.

## Learned

- Whatever the plain look did with private functions, another look can't do. Writing the first four files outside of the library showed nine of them.
- The pictures showed what no test asked: buttons squeezed into the rest of a line, one letter per line, and what is off faded twice.

## Follow-ups

- `cargo-gesso`, which copies the files into an app, and the other components: #17.

## References

- [shadcn/ui](https://github.com/shadcn-ui/ui), its [theming](https://ui.shadcn.com/docs/theming)
