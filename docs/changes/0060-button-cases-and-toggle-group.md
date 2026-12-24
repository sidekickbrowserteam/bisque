# 0060: ToggleGroup; Button: unavailable and busy; the reference tests

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0060-*`

## What

New:

- `ToggleGroup`: toggle buttons that belong together, one or several of them on. One Tab stop, arrows, Home and End; one can be made to stay on.
- `Button::unavailable`: it does nothing now, but takes the focus, so a tooltip or a description can say why.
- `Button::busy`: what it started isn't finished. It can't be pressed twice, keeps the focus, and a screen reader is told once.
- `description` for `Button` and `ToggleButton`.

Fixed, seen failing first: a control disabled while the pointer or a key held it kept its pressed look until the next input.

The ledger `spec/ported/button.tsv`: none of 289 reference tests open.

## Why

- Coverage plan, step 2. All reference libraries have the group; React Aria, Base UI and Ariakit have the button that stays reachable. Disabling the button one has just pressed loses the keyboard's place.

## How

- Only the press machine is disabled (`PressConfig::disabled`), not the widget: egui still gives it hover and focus.
- The group is a roving scope of its own, or part of the toolbar it is in (`rove::inside`).
- A `group` of `aria-pressed` buttons in every case, as in Base UI. Radix uses radios for one and a toolbar for several; a radio that can be turned off would say something wrong.

## Tested

- `tests/button_cases.rs` (20, one with 500 random steps); matrix BC1 to BC7; on the bench.
- Planted bugs: group `button-cases`, 21.
- Not tested with a real screen reader or touch screen.

## Learned

- Nothing new.

## Follow-ups

- Only `Button` can be unavailable. Menu and select triggers are disabled or not.

## References

- APG button; React Aria `useButton`, `Button` (`isPending`), `ToggleButtonGroup`; React Spectrum; Radix `toggle`, `toggle-group`; Base UI `button`, `useButton`, `toggle`, `toggle-group`; Ariakit `button`. Ledger `spec/ported/button.tsv`.
