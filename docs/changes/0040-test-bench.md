# 0040: A test bench for every component

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 1
- **Status:** done
- **Commits:** see `git log -- docs/changes/0040-*`

## What

- `tests/bench_scene` holds 31 plain components and 12 places to put them. `tests/bench.rs` runs each through text, script, text size, screen scale, state, narrow windows, changes and open popups. A new public component that isn't on the bench fails the check.
- Fixed in the library, all found by the bench:
  - **Focus is brought into view.** Tab or an arrow to something below the fold scrolls the area around it, also egui's own `ScrollArea`.
  - **Rows keep their height.** Content taller than its row is cut off in ListBox, Tree and Grid. It used to grow over the next row, so a click there could choose the wrong one.
  - **ScrollArea:** content too wide for an area that only scrolls down is cut off at its side.
  - **Menu:** as wide as its longest item, also when that grows while open; it wraps at the width of the window.
  - **Popovers and dialogs:** their text wraps before they are wider than the window.
  - **Combobox:** options are cut off at the popup's edge, and the field grows with large text.

## Why

- User request: no surprises. Record 0039 showed that ported tests don't cover what the browser does for the other libraries.

## How

- `reveal_focus` in `lib.rs` asks once each time the keyboard brings focus somewhere, so the wheel can still scroll it away. A click asks for nothing.
- egui gives such a request to the scroll area that ends next. In a popup without one, that is the page behind it, so popups don't ask.
- egui serves only the innermost scroll area. Lists and `ScrollArea` therefore ask the one around them too. Two plain egui areas in each other still scroll the inner one only.
- React Aria's virtualizer cuts rows off in the same way (`overflow: hidden`, `contain: size`).

## Tested

- `tests/bench.rs` (12 tests) and `tests/reveal.rs` (6); matrix BN1 to BN17.
- The first runs found 121 cases of focus out of view, before the fix. The rest were a few cases per component above.
- Planted bugs: 15 of 15 caught in group `bench`.
- Not covered: real fonts for Arabic, Hebrew, Chinese and emoji (boxes stand in for them, so line lengths are only roughly right), targets of 24 points (P9), layout during an animation, and menus higher than the window.

## Learned

- `egui_kittest` stops on a letter no font has; an app draws a box.
- A text label in an egui `Area` wraps at the area's last width, so an open popup doesn't get wider by itself.

## Follow-ups

- Coverage plan step 2: the ledger of reference tests, from the Combobox on.
- Step 3: menus and dialogs higher than the window.

## References

- `spec/coverage-plan.md`; WCAG 2.2 (1.4.4, 1.4.10, 2.4.11); egui `test_widgets.rs`; React Aria `VirtualizerItem.tsx`; React Spectrum `s2/chromatic`.
