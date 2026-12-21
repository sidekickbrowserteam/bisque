# 0017: Slider, NumberField, Meter, ProgressBar (Phase 2, group 3)

- **Date:** 2026-12-21
- **Phase:** 2, group 3
- **Status:** step 1 done (numeric core + Slider); NumberField, Meter and ProgressBar next
- **Commits:** see `git log -- docs/changes/0017-*`

## What

### Step 1: numeric core and Slider

**Numeric core** (`bisque-core`, pure):
- **`range`:** `Range` and `Thumbs`.
  - Snapping counts steps from `min`.
  - Float noise is rounded away: 0.1 + 0.2 = 0.3.
  - Page size.
  - Fractions along the track.
  - Broken ranges (swapped, NaN, infinite, empty) are repaired, never a panic.
  - Thumbs keep their order and a minimum gap.
  - A press picks the closest thumb; stacked thumbs are settled by which side the press is on.
- **`number`:** locale separators and lenient parsing.
  - A lone `.` in a comma-decimal locale is a decimal point unless three digits follow.
  - Unicode minus and full-width or Arabic-Indic digits are accepted.
  - A `%` suffix is understood.
  - A partial-input check for typing, and formatting with grouping.
- **`slider`:** what each key does (`on_key`) and where it takes a thumb (`apply`).

**`Slider`** (`bisque-ui`): one or more thumbs on a track, headless.
- You give the track's size and paint from `SliderState`: the track, each thumb's rect, value, fraction, hovered/dragging/focused, and `point_at` for fills.
- The output reports `changed` (which thumb, and how) and `committed`.

**Test kit.** `User::find`:
- Only a control swallows matches nested inside it, so a slider inside a group of the same name is still found.
- A disabled control (no actions) wins over a container of the same name.

**Probe:** P17 checks the Slider through UIA RangeValue.

**Plant fixes from the 0016 full run** (committed separately): a stale screen-reader plant, and dead radio focus code.

## Why
PLAN.md group 3. Value controls need exact, locale-aware arithmetic. A slider that drifts off its step grid, or shows 0.30000000000000004, is broken for everyone. A thumb that announces the wrong range is broken for screen-reader users.

## How
**Choices where the libraries disagree:**

| Question | Bisque | Following | Instead of |
|---|---|---|---|
| Slider Page Up/Down | a tenth of the range in whole steps (at least one) | React Spectrum (`useSliderState.ts:230`) | Radix (step × 10), Base UI (absolute `largeStep`, may leave the grid) |
| Slider Shift+Arrow | same as Page Up/Down | Radix, Base UI | React Spectrum (none) |
| Steps counted from | `min`, keeping the precision of min and step | HTML, Radix, Base UI, React Aria | — |
| Thumbs meeting | stop at the neighbour (+ minimum gap); each thumb exposes its own min/max | APG, React Spectrum | Radix (swap), Base UI (push) |
| Vertical slider and Left/Right | accepted (Right +, Left −) | APG, Base UI, React Aria | — |
| Track press | moves the closest thumb on press; stacked: before → lower, after → upper | React Aria | — |
| Pressing a thumb | grabs it, keeps the grab point, no change | Radix, Base UI | — |
| Change vs commit | `changed` on every move; `committed` once per interaction that ended with a different value (a key frame, a release, a lost pointer, an AT action) | React Stately, Radix, Base UI | — |
| NumberField Page Up/Down | a tenth of the range when bounded, else 10 steps | ours (Spectrum: one step; Base UI: none) | — |
| NumberField blur | invalid text reverts; valid text clamps and snaps to the step | React Spectrum | Base UI (no snap), APG (keeps it, aria-invalid) |
| NumberField role | spinbutton with value, min, max | APG | React Spectrum (textbox + roledescription) |
| Stepper hold | step on press, repeat after 400 ms, then every 60 ms (600 ms first for touch) | React Spectrum, Base UI | — |
| Progress indeterminate | no value, no value text | React Aria | Base UI ("indeterminate progress") |

**Exact arithmetic.**
- A step is counted as an index from `min`.
- The offset (index × step) is rounded to the step's decimal places; `min` itself is never rounded.
- The sum is rounded only while f64 still has digits to spare (below 1e14 once scaled). Past that, rounding moved values that were already on the grid, so snapping wasn't idempotent.
- Decimal places come from Rust's shortest exact `Display`, not from a tolerance loop. The loop stopped early on large numbers.

**Pointer.**
- A press on a thumb records where on the thumb it was grabbed.
- A press on the track moves the closest thumb there at once.
- The drag runs from egui's pointer state each frame. It ends when the primary button is up, which also covers a pointer that left or a cancelled touch, and commits only if the value differs from where it started.

**Focus.**
- Thumbs are ordinary focusable widgets, so egui handles Tab order and screen-reader Focus itself.
- Focus is locked against egui's arrow-key navigation while a thumb has it, as `press::hold_focus` does.

## Tested

**Numeric core:**
- 15 unit tests.
- 9 property tests at 2,000 cases each: any input stays finite, inside the range, on the grid and idempotent; a step never skips; thumbs stay ordered and apart; format → parse round-trips in 10 locales; parsing never panics on any text.

**Property tests found 4 real bugs in the core before any widget used it:**
- Decimal counting stopped early on large numbers, so a value was pushed off the grid.
- `snap(NaN)` disagreed with `snap(min)`.
- Rounding a 15-decimal minimum broke idempotence.
- The on-grid check ignored float noise around large values with tiny steps.

They also caught three mistakes in the tests themselves (fixed tolerances that should scale).

**Slider:**
- 43 tests ported from APG, React Aria/Spectrum, Radix and Base UI.
- A model test: 8 seeds × 40 random keys, clicks, drags and AT actions, with every invariant checked after each step.
- One every-frame accessibility check, including bad values set from outside.

**Planted bugs:**
- `phase2-values`: 20 of 20 caught.
  - First run: 17 of 20. One plant was ambiguous and was made unique.
  - One plant changed nothing in behaviour, so it was replaced with a meaningful one.
  - One plant sat in dead code (the slider's own AT Focus handling, which egui already does). The dead code was removed.
- Test-kit driver plants: 9 of 9 caught.

## Learned
- **Property tests earn their keep on arithmetic.** None of the four core bugs would have shown up in hand-written cases with round numbers.
- **A plant that isn't caught can mean the code is dead.** Twice now (the radio's and the slider's Focus handling), the honest fix was deleting the code, not adding a test.
- **egui delivers a burst of key events over several frames.** Commit counting is per frame, not per key: one commit per frame whose keys changed the value.

## Follow-ups
- Step 2: NumberField (spinbutton; typing with partial-input checks; blur reverts, clamps and snaps; steppers with hold-to-repeat; wheel only while focused).
- Step 3: Meter and ProgressBar.
- The user runs the probe; P13–P17 are new.

## References
- APG slider, multi-thumb slider (and their regression tests: `slider_slider-multithumb.js`, `slider_slider-temperature.js`)
- React Stately `useSliderState.ts` (page size), React Aria `useSliderThumb.ts` (thumb min/max), the S1/RAC/RA/RSt slider tests
- Radix `slider.tsx` and `slider.test.tsx` (min precision, off-grid stepping, commit rules, thumb alignment)
- Base UI `slider` tests (keyboard cases table, RTL, grab offset, thumb collisions, commit)
- `@internationalized/number` `NumberParser` (lenient parsing, partial numbers)
- accesskit_windows `node.rs`: RangeValue (Value, Minimum, Maximum, SmallChange = step, LargeChange = jump; SetValue → `Action::SetValue` with a number)
