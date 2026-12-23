# 0056: Slider: the reference tests, thumbs that can always be pulled apart

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0056-*`

## What

New: `Slider::thumbs_inside` keeps the thumbs inside the track at both ends; `SliderState::travel` is where their centres go. The ledger `spec/ported/slider.tsv`: none of 569 reference tests open.

Fixed, each seen failing first:

- Two thumbs on one spot could not be pulled apart with the mouse in one direction: the top one was grabbed, and the other one was in its way. At the end of the track there was no other direction, so the slider was stuck there for the mouse.
- A drag went on after values were taken away and others added, with whichever thumb had that number.
- With a gap of fractional steps a thumb stopped at 0.32499999999999996 instead of 0.325.

## Why

- Coverage plan, step 2, and "thumb inside the track at both ends" of step 3.

## How

- Which thumb moves is decided at the first move, not at the press (`Thumbs::pulled`): if the grabbed one is held by a neighbour that was under the pointer too, that one is taken, and gets the focus. Base UI does this only at the maximum.
- A drag notes how many values there were and ends when that changes (Base UI).
- A gap is added and taken off in one place (`Thumbs::beside`), rounded to the places of the step and the neighbour; `normalize` used to bring the noise back on the next frame.
- With `thumbs_inside` places and pointer use the track less half a thumb at each end; `point_at` too, so a fill ends at the thumb.

## Tested

- `tests/slider_cases.rs` (17), one in the core; matrix SC1 to SC8.
- Planted bugs: group `slider-cases`, 12.
- Not tested with a real screen reader or touch screen.

## Learned

- A press doesn't tell which of several things on one spot is meant; the first move does.

## Follow-ups

- Not built: disabling one thumb of several, thumbs that swap or push each other, gaps that aren't whole steps.

## References

- Base UI `slider` (`SliderControl`, `resolveThumbCollision`); Radix `slider` (`thumbAlignment`, `minStepsBetweenThumbs`); React Aria `useSlider`, `useSliderThumb`; React Spectrum `Slider`, `RangeSlider`; APG slider, multi-thumb slider. Ledger `spec/ported/slider.tsv`.
