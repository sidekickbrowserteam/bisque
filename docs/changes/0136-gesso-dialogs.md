# 0136: Gesso: dialogs, toasts, accordion, slider, progress

- **Date:** 2026-12-27
- **Phase:** 4
- **Status:** done
- **Commits:** see `git log -- docs/changes/0136-*`

## What

- In `gesso-ui`: `dialog.rs` (popovers too), `tooltip.rs`, `toast.rs`, `accordion.rs` (one disclosure too), `slider.rs`, `progress.rs`
  (meters too), `link.rs`, `separator.rs`, `card.rs`.
- For looks outside of the library: `name` of sliders, meters, progress bars, links and disclosures, `Tooltip::text`,
  `Slider::is_vertical`, `Separator::is_vertical`, `Dialog::is_popover`.
- A page "Gesso, dialogs" in the gallery.
- `bisque-test`: a target that is too close to another says to which.

## Why

The next components of #17.

## How

- **One function for dialogs and popovers:** they differ in their size only, and `Dialog` knows which it is.
- **A tooltip has the opposite colours of the page,** so that it isn't taken for a part of it. There are no shadows to tell.
- **The arrow of an accordion is at the end** and its text at the start of the line, in line with what opens below it.
- **A link has a line under it always,** as its colour is that of the text.
- **What isn't known stands still:** dashes, no movement, as in the plain look.

## Tested

GSO11 to GSO13, GSO16, five planted bugs, the visual rules and the pictures of the page.

## Learned

- **A page with everything on it finds what tests of one component do not:** see 0135.

## Follow-ups

- Numbers, dates, colours, lists, trees and grids: #17.

## References

- [shadcn/ui: Dialog](https://ui.shadcn.com/docs/components/dialog), [Accordion](https://ui.shadcn.com/docs/components/accordion),
  [Sonner](https://ui.shadcn.com/docs/components/sonner), [Slider](https://ui.shadcn.com/docs/components/slider)
