# 0019: The gallery, every component side by side

- **Date:** 2026-12-21
- **Phase:** 2 (tooling between groups 4 and 5)
- **Status:** done; the user runs it (`gallery.cmd`)
- **Commits:** see `git log -- docs/changes/0019-*`

## What

**`bisque-gallery`**, a new workspace crate (a demo app, not part of the library):
- **Pages** for everything built so far, each with its variants side by side in cards:
  - buttons, toggle buttons, links
  - checkbox (with a select-all that goes mixed) and switch
  - radio group: vertical, horizontal and required, disabled
  - tabs: automatic, manual, vertical
  - toolbar (with a separator, a toggle and a radio group inside), vertical toolbar, separators
  - disclosure, single and multiple accordion
  - slider: single, range with a minimum gap, three thumbs, vertical with negative values, fractions, disabled
  - number field: limits, empty, step, percent, grouping, read-only, disabled
  - meter, progress with a simulated upload, indeterminate
  - dialog, alert dialog, popovers in four placements (optionally modal)
  - tooltips in a toolbar, in four placements, and a hoverable one
  - toasts: normal, urgent, sticky with Undo, five at once
  - combobox: empty with a disabled item, with a value, disabled
- **The sidebar is itself a Bisque vertical tab list**, so the page switcher is a demo too.
- **Top bar:** a dark-theme switch, and a locale radio group (English, Deutsch, English right-to-left).
- **Events panel:** what each component reported, newest first.
- **Looks:** each control is drawn in a few lines from `wireframe::stroke`/`fill` and egui's visuals, which also shows what writing a look takes.
- **`gallery.cmd`** builds into `target\gallery`, so a running gallery never locks, or waits on, the main `target`.

## Why

The user wanted to see and try what exists so far, side by side, without interrupting development. A gallery is also the first place where every component shares one screen, so it doubles as an integration test.

## How

- `Gallery` lives in the crate's library, with `ui(&mut Ui)`. `main.rs` is an eframe shell that installs Bisque and calls it, and the tests drive the same `Gallery` through kittest.
- Toasts are drawn outside the pages, so they outlive a page switch.
- **Cards wrap themselves.** egui's `horizontal_wrapped` wraps an item only after drawing it, so a card that doesn't fit would overflow. Each card starts a new row first, and shrinks to the column in a narrow window.
- **Rows of headless buttons don't wrap** (see Learned), so the popover triggers sit in a grid and the toast buttons are stacked.
- **Arabic is not shown.** egui's default fonts have no Arabic glyphs, and a missing glyph panics. Right-to-left is shown with English text in an RTL layout (`Locale::direction(Rtl)`).

## Tested

`crates/bisque-gallery/tests/gallery.rs`: 9 tests. The test kit's `User` lints the accessibility tree after every frame, so every test also checks the tree.

| Id | Test |
|---|---|
| GA1 | Every page renders with exactly one page panel |
| GA2 | The sidebar is a tab list: Down through every page, then Home |
| GA3 | Tabbing 60 times on every page reaches at least 3 stops and never traps |
| GA4 | The dialog opens and returns focus on Escape; the alert dialog starts on Cancel; each popover toggles on its trigger |
| GA5 | Toasts outlive a page switch, at most 3 show, and all close in time |
| GA6 | Tabbing to a toolbar button shows its tooltip |
| GA7 | Switching the locale and theme on three pages |
| GA8 | 80 random keys and clicks on every page; the tree stays valid |
| GA9 | At 1180, 900 and 760 px wide, no control on any page is under the side panels |

GA9 came from GA4 failing: the "Above" popover trigger had overflowed under the Events panel, so the click landed on the log.

No planted bugs: the gallery is a demo, and the components it uses are covered by their own groups.

## Learned

- **Headless controls don't wrap in `horizontal_wrapped`.** egui wraps a widget only if it knows the widget's size before placing it. A Bisque control learns its size by drawing its content, which is too late, so a row of them overflows.
- **egui's default fonts have no Arabic, Hebrew or other non-Latin scripts.** A label in those scripts panics with `No glyph`, unless the app installs a font or sets `MissingGlyphPolicy::Tofu`.

## Follow-ups

- A wrap-aware layout for rows of headless controls: measure on the first frame and remember the size, as egui's `Area` sizing pass does (Phase 2, before Gesso).
- An Arabic and Hebrew page once the gallery bundles a font (Phase 3, with the web and RTL work).
- Gallery pages for each new group as it lands, starting with menus (group 5).

## References

- `crates/bisque-gallery/src/lib.rs`, `gallery.cmd`
- egui 0.38 `Ui::horizontal_wrapped`, `epaint::text::fonts::MissingGlyphPolicy`
