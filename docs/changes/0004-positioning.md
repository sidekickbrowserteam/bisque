# 0004: Anchored positioning (Floating UI port)

- **Date:** 2026-12-21
- **Phase:** 1, step 1
- **Status:** done
- **Commits:** see `git log -- docs/changes/0004-*`

## What
- `bisque_core::geometry`: `Rect`, `Axis`, `Side`, `Sides` (no egui).
- `bisque_core::position`: `compute(reference, floating_size, &Config) -> Position`, with the
  middleware `Offset`, `Flip`, `Shift` (+ `LimitShift`), `Size`, `Arrow`, `Hide`, RTL, and the
  `Config::popup` preset with Base UI's defaults.
- `bisque_ui::position`: egui wrappers (`place`, `place_rect`, `boundary`, rect conversion).
- The Combobox list now uses it: below and start-aligned, flips above when there's no room,
  shrinks to the room left and scrolls (it used to pick "below unless above is bigger" and could
  run off the window).

## Why
Every popup in Phase 2 (menus, submenus, select, popover, tooltip, date picker) needs the same
thing: stay next to the anchor, stay on screen, point an arrow at it. Floating UI is the reference
algorithm the web libraries (Base UI, Radix, Ariakit) all use, and its edge cases (flip vs shift
order, flip alignment, keeping a shifted popup attached, sizing to the room) took years to get right.

## How
- A line-by-line port of `@floating-ui/core` (`computePosition`, `computeCoordsFromPlacement`,
  `detectOverflow`, the middleware, and the helpers in `@floating-ui/utils`). Function names match,
  so the two can be read side by side.
- Kept: the middleware chain and its **reset loop** (a step may restart the chain with a new
  placement or new sizes, at most 50 times), and merging of middleware data between runs.
- Changed for a native setting: one clipping boundary instead of scrolling ancestors; no CSS
  scale; `Size` can shrink the popup itself (`fit_width`/`fit_height`, from its natural size each
  time so it can grow back) instead of calling into the page. `Hide::escaped` checks against the same
  single boundary.
- `Config::popup` follows Base UI's `useAnchorPositioning.ts`: collision padding 5; flip with
  `crossAxis: 'alignment'` and `fallbackAxisSideDirection: 'end'`; shift with `limitShift`;
  shift-then-flip for centered placements, flip-then-shift otherwise; then size.
- Rejected: writing our own simpler "below or above" logic (that's what the spike had, and it
  breaks on wide popups, submenus and small windows); using egui's `Area::constrain` (clamps into
  the screen but can cover the anchor, has no flip and no arrow).

## Tested
- 33 position tests: the 12 placement cases from Floating UI's `computeCoordsFromPlacement.test.ts`,
  `computePosition.test.ts`'s returned data, RTL, and numeric versions of the visual
  (Playwright) tests: offset per side and axis, flip (stays, flips, best fit both ways, initial
  strategy, other axis start/end, alignment flip, explicit fallbacks), shift, limitShift, size
  (measure and fit), arrow (center, after shift, corner padding), hide, the popup preset (drop
  down, flip up, shrink list), and a degenerate boundary.
- 5 property tests (≈10 000 random layouts per run): stays on screen along the anchor's edge and
  attached to it; never covers the anchor; keeps the asked side when it fits; fitted lists stay on
  screen; finite output for any input.
- Mutation check: breaking the shift clamp and dropping `limitShift` from the preset made 3 tests
  fail (2 numeric, 1 property).
- egui: the Combobox list opens below and spans the input; near the bottom of a 400 pt window it
  flips above and stays inside the window.
- Whole suite: 129 tests pass; clippy clean.

## Learned
- Floating UI's own middleware tests are visual (Playwright screenshots); only the placement math
  has unit tests. Porting means turning each screenshot scenario into numbers.
- `flip`'s "best fit" relies on JavaScript's stable sort picking the first minimum; Rust's
  `Iterator::min_by` also returns the first minimum, so the choice matches.
- In egui the accessible rect of an editable combobox is the text area inside its frame, not the
  frame; the popup lines up with the frame.

## Follow-ups
- Logical sides (`inline-start`/`inline-end`) mapped through RTL, as Base UI does (step 6).
- `autoPlacement` and `inline` middleware: only if a component needs them.
- Anchor tracking (re-position while the anchor moves or scrolls) belongs to the overlay host
  (step 5); `compute` is cheap enough to run every frame.

## References
- `../bisque-refs/floating-ui/packages/core/src/**`, `packages/utils/src/index.ts`
- `../bisque-refs/base-ui/packages/react/src/internals/useAnchorPositioning.ts`
