# 0021: The gallery's look: Inter, a type scale, a calm palette

- **Date:** 2026-12-21
- **Phase:** 2 (tooling)
- **Status:** done
- **Commits:** see `git log -- docs/changes/0021-*`

## What

- **Fonts:** Inter (Regular and SemiBold) for text and Geist Mono for code, bundled into the gallery only (`crates/bisque-gallery/assets`, SIL OFL 1.1, with a README). egui's own fonts stay behind them for symbols they lack.
- **Type scale:** body 14, small 11.5, headings 22 in Inter SemiBold, code 12.5.
- **Palettes:** a dark one (near-black page, raised cards, hairline borders, soft shadows) and a light one, both with an indigo accent (`#6366F1`) for selection and focus.
- **Layout:**
  - Cards are rounded and padded, with semibold titles.
  - The page sits on the darkest background, with a padded top bar and side panels.
  - The sidebar shows the current page as a tinted pill in semibold.
  - Menus, popovers, dialogs and toasts share one popup surface.

## Why

The user asked for Inter and "some good styling" so the gallery feels good to use. The library stays unstyled: all of this lives in `crates/bisque-gallery/src/theme.rs`.

## How

- `theme::install` runs once, on the gallery's first frame: `set_fonts`, the text styles and spacing for every theme, and `set_visuals_of` for dark and light. The theme switch then only calls `set_theme`.
- Semibold is a named font family (`Inter SemiBold`), since egui has no font weights.
- `theme::card_frame` and `theme::popup_frame` give the surfaces.
- Larger text made three rows too wide for a card at 760 px, which GA9 caught:
  - the toggle buttons: now two rows
  - the tooltip placements: now a 2×2 grid
  - the combobox input: now 220 px on its page

## Tested

- GA11 `the_theme_installs_inter_headings_and_both_palettes`: semibold headings and the accent in both themes, and Inter first in the proportional family.
- GA9 (no control under the side panels at 1180, 900 and 760 px) passes again with the bigger type.
- The gallery's 11 tests and the gate.

## Follow-ups

- Gesso (the styled layer) will own a real theme. This one is the gallery's and may seed Gesso's tokens.

## References

- Inter: rsms.me/inter. Geist Mono: vercel.com/font. Both SIL OFL 1.1.
- `crates/bisque-gallery/src/theme.rs`
