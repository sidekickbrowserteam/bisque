# 0008: Hover intent and the announcer

- **Date:** 2026-12-21
- **Phase:** 1, step 4
- **Status:** done (core); the egui side (repaint at deadlines, live-region nodes) is step 5
- **Commits:** see `git log -- docs/changes/0008-*`

## What
- `bisque_core::hover::HoverIntent`: opens a popup when its trigger is hovered, and keeps it
  open while the pointer travels to it.
  - `HoverConfig`: open delay, close delay, `rest` (open once the pointer rests), safe polygon,
    `mouse_only`.
  - Presets: `SUBMENU` (100 ms), `TOOLTIP` (600 ms, hoverable, mouse only), `HOVER_CARD`
    (600/300 ms), `POPOVER` (300 ms).
  - Fed one `HoverFrame` per frame: the pointer, what the caller hit-tested it over, the rects,
    the side, and whether a child popup is open. Emits `Open` / `Close`.
  - `next_deadline()` tells the caller when to repaint so timers fire without input.
  - `is_traversing()` lets a menu ignore sibling items while the pointer heads for a submenu
    (Radix's pointer grace).
  - `set_open()` is for opens and closes from elsewhere (click, keyboard, Escape). Hover doesn't
    close those, and Escape-dismissed content stays hidden until the pointer leaves
    (WCAG 1.4.13).
- `DelayGroup`: tooltips in a toolbar. After the first, the next opens at once, the previous one
  closes at once, and the group stays warm for a timeout (Base UI uses 400 ms).
- `bisque_core::announce::Announcer`: polite and assertive live-region text. Messages clear after
  7 s. Only the latest batch is shown, and the same message twice is spoken twice. Floods are
  capped at 3 messages.
- `geometry::Point`, `Rect::contains`, `Rect::clamp`.

## Why
- **Hover intent:** submenus, tooltips, hover cards and hover popovers (Phase 2) all need it.
  Hand-rolled hover menus usually break in the same ways: the submenu closes on a diagonal
  move, a sibling steals it, a tooltip flickers between buttons, or a dismissed tooltip comes
  back.
- **Announcer:** combobox result counts, copy confirmations, drag-and-drop moves and toasts all
  need one place to talk to screen readers.

## How
- **Ports.** Hover is Floating UI `useHover` + Base UI's `safePolygon` (trough, close when
  leaving away from the popup, close after landing and leaving, slow-cursor and 40 ms intent
  rules, nested child), plus Floating UI's delay group. The announcer is React Aria's
  `LiveAnnouncer`, adapted to AccessKit.
- **egui frame sampling.** The DOM fires `mousemove` only on movement; egui runs frames.
  - Speed is measured only between samples where the pointer moved. A repaint with the pointer
    standing still is not "slow movement".
  - Standing still is caught by the intent deadline instead, and the caller repaints at it.
  - The exit point is where the segment from the last inside sample to the first outside sample
    crosses the trigger's edge. A frame can land far past the edge, unlike `mouseleave`.
- **Safe area deviation.** The safe area is the convex hull of a ±0.5 pt square at the exit
  point plus the popup's four corners. Base UI uses a quadrilateral from the exit point to the
  popup's near edge.
  - The hull contains every straight path from the exit point into the popup, for any geometry.
  - For a popup facing the trigger it is the same triangle plus the popup itself.
- **AccessKit live regions.** A region is announced when its name changes, so:
  - The region shows only the newest batch, so old text isn't re-read when it expires.
  - It alternates a trailing no-break space, so a repeated message still changes the name.

## Bugs found by the battle tests (before commit)
| # | Bug | Found by | Fix |
|---|---|---|---|
| 1 | The exit point was the first outside sample clamped to the trigger; after a fast frame it sat at the corner, so the safe area was wrong | `base_ui_stays_open_inside_the_diagonal…` | compute the edge crossing between samples (`exit_point`) |
| 2 | Pausing in the gap didn't count as traversing, so a menu would let siblings steal the highlight | `radix_diagonal…` | the trough counts as traversing |
| 3 | A straight move to a popup shifted off the trigger's span (entering through its side) closed it | property `a_straight_move…` | hull with all four popup corners |
| 4 | Leaving the trigger through a corner, at an angle to the placement side, put the exit point outside the area (the apex was pulled along the side) | same property | a square around the exit point instead of a side-oriented apex |

Planted-bug check: each of these five fails at least one test. Counting idle frames as slow fails
2, dropping Escape suppression fails 1, clamping the exit point fails 3, never traversing in the
gap fails 1, and removing the trough fails 1. The first pass caught only 2 of the 5; the tests
were strengthened until all 5 were caught. The straight-path property was also run once at
100,000 cases.

## Tested
- 213 core unit tests (34 hover, 8 announcer).
- 11 battle_hover tests:
  - Straight-path, leave-away, stop-and-close and storm properties.
  - Delay-group and announcer properties.
  - Menu simulations at 30/60/144/240 Hz × 3 speeds × 3 targets.
  - A toolbar sweep, and throughput.
- Everything else unchanged: 6 fuzz, 16 + 23 + 20 + 16 + 14 UI, 1 doctest.
- Total 320, all pass. Clippy clean.
- Measured: 70 ns per hover update; 200k announcements in 90 ms.

## Learned
- Floating UI's safe area is built from DOM events. Sampling it per frame needs two changes:
  speed only from samples where the pointer moved, and the exit point from the edge crossing.
- A guarantee ("straight paths are safe") turns geometry tuning into something a property test
  can check. It found two shape bugs that the ported example tests missed.
- Floats: a test summing 0.05 s steps landed 2e-16 short of a deadline. Use binary-exact steps
  (1/16 s) in timing tests.

## Follow-ups
- Step 5: the egui side.
  - Call `request_repaint_after(next_deadline - now)`.
  - Hit-test with layer-aware `rect_contains_pointer`.
  - Create both live-region nodes at startup and feed them from `Announcer`.
  - Move the Combobox's own status node onto it.
- When the popup's size is unknown on its first frame (`floating: None`), the safe area is off
  for that frame. Step 5's sizing pass should make the rect available.
- Polite announcements on every keystroke may queue up in NVDA. Consider debouncing in the
  combobox (step 5, with a real screen reader check).

## References
- Base UI `safePolygon.ts` + tests.
- Floating UI `useHover.ts`, `FloatingDelayGroup.tsx` + tests.
- Radix `menu.tsx` (pointer grace), `tooltip.tsx` (`getHull`).
- React Aria `LiveAnnouncer.tsx`.
- WCAG 2.2 SC 1.4.13 Content on Hover or Focus.
