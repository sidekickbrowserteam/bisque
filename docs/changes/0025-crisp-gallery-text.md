# 0025: Crisp text in the gallery

- **Date:** 2026-12-21
- **Phase:** 2 (tooling)
- **Status:** done
- **Commits:** see `git log -- docs/changes/0025-*`

## What

- The gallery's text is sharper:
  - **Sub-pixel binning is off.** It placed each glyph at one of four fractional horizontal offsets.
  - **Text sizes are whole physical pixels** at the current display scale, and are re-snapped when the scale changes (another monitor, a zoom).
  - **The type scale uses whole sizes:** small 12 and code 13, which were 11.5 and 12.5.

## Why

The user saw blurry text in the gallery. egui 0.38 says so of sub-pixel binning itself: it "also lead[s] to text looking more blurry". At 125 % or 150 % Windows scaling, 14 pt is 17.5 or 21 px. A fractional pixel size puts the glyph stems between pixels and softens them.

## How

- **`theme::crisp(Visuals)`** turns `text_options.subpixel_binning` off and hinting on, for both themes. egui keeps these per theme in `Visuals`. The colour transfer stays egui's per theme: the sharper curve for white-on-dark, plain for dark-on-light.
- **`theme::px(ctx, points)`** rounds `points × pixels_per_point` to a whole pixel and divides back. For example, 14 pt at 125 % becomes 14.4 pt, which is 18 px.
- **`theme::sync(ctx)`** runs every frame. It re-applies the type scale only when the scale changed. The few explicit sizes (card titles, the top bar) go through `px` too.
- **Already fine, no change needed:** egui snaps text positions to pixels (`round_text_to_pixels`), and Bisque's wireframe looks use whole sizes.

## Tested

- GA14 `text_is_crisp_no_subpixel_binning_and_whole_pixel_sizes_at_any_scale`: at 100 %, 125 %, 150 % and 175 %, every text style is a whole number of physical pixels and neither theme bins glyphs.
- The gallery's 14 tests and the gate.

## Follow-ups

- The user should look at it on their screen. If text is still soft, the next suspects are the GPU's sRGB handling (glow vs wgpu) and Inter's thin strokes on dark backgrounds, which a slightly heavier weight would fix.
- Gesso's theme should do the same snapping.

## References

- epaint 0.38 `TextOptions` (`subpixel_binning`, `font_hinting`), `FontTweak::hinting_target`, `FontColorTransferFunction`; `TessellationOptions::round_text_to_pixels`.
- `crates/bisque-gallery/src/theme.rs`.
