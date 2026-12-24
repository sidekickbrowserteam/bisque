# 0001: Phase 0 spike: workspace, press, Button, Checkbox, Combobox

- **Date:** 2026-12-21
- **Phase:** 0
- **Status:** done (manual screen-reader check pending, see SPIKE.md)
- **Commits:** see `git log -- docs/changes/0001-*`

## What
- Workspace with three crates on egui 0.38.1 / AccessKit 0.25:
  - `bisque-core` (no egui): `press`, `modality`, `navigation`, `toggle`, `collection`, `change`, `combobox`.
  - `bisque-ui`: headless `Button`, `Checkbox`, `Combobox`; egui adapters for press and modality;
    a `wireframe` look; `examples/spike.rs` demo.
  - `bisque-test`: `tree()` (text dump of the AccessKit tree), `lint()` / `assert_accessible()`.
- Planning and research: `PLAN.md`, `research/01–05`, `README.md`.
- Attribution and licensing: `NOTICE`, `PORTED.md`, `LICENSE-MIT`, `LICENSE-APACHE` (MIT OR Apache-2.0).
- Build setup: `.cargo/config.toml` (rust-lld, `cargo t` alias), `fast` profile, `vc.cmd` (VS environment).

## Why
PLAN.md §7 Phase 0: prove the architecture on the hardest common component before building the
foundations. Combobox exercises virtual focus (`active_descendant`), filtering, a popup, dismissal and
announcements, and checks the biggest risk in PLAN.md §8: whether screen readers follow virtual focus.

## How
- **Core machines are sans-IO** (D3): events in, effects pushed into a caller-owned `Vec`, no clocks,
  no egui. The combobox owns its input text; the selected value is the caller's (`&mut Option<K>`)
  and is only *requested* via `Effect::Select(Change { value, reason })` (D4).
- **Press** is a port of React Aria's `usePress` semantics: start on down, activate only on release
  over the target, cancel on drag-off, re-press on re-enter, key repeat ignored, Space-only for
  checkboxes, AccessKit `Click` as a complete virtual press.
- **egui layer** reads raw events instead of `Response::clicked()` (which fires on Space down),
  consumes only the keys the machine wants before `TextEdit` sees them, sets `TextEdit`'s
  `EventFilter` so egui doesn't move focus on arrows or drop it on Escape, and writes every
  AccessKit property itself (`EditableComboBox`, `expanded`, `controls`, `active_descendant`,
  `has_popup`, `auto_complete`, option `selected`/`disabled`/`position_in_set`/`size_of_set`,
  a polite `Status` live region).
- **API:** single-part components take one paint closure `|ui, &State|`; multi-part components take
  a look trait (`ComboboxLook`) with one method per part.
- Alternatives: closures per part for Combobox (awkward borrows, no natural home for sizes);
  using egui's `ComboBox`/`Popup` (styled, no virtual focus, churny API). Both rejected.

## Tested
- 56 core unit tests (press order and cancellation, modality, navigation edge cases, 32 combobox
  behaviors from the APG table and React Aria's ComboBox tests).
- 24 egui tests through `egui_kittest`, querying by role and name, with the accessibility lint after
  every step: 15 Combobox, 9 Button/Checkbox (mouse, keyboard, AccessKit clicks; focus ring per
  modality; Space-on-release; Enter doesn't toggle a checkbox; mixed state).
- 1 doc test. Clippy clean.
- **Not yet:** NVDA/Narrator by ear (checklist in SPIKE.md), touch, RTL, property tests, CI.

## Learned
- AccessKit reports the active descendant as the focused node, so the tree says "Cherry" is focused
  while egui's real focus stays in the input. Tests check real focus with `ctx.memory().focused()`.
- egui fires a click on Space **down**; Bisque never uses `clicked()` for activation.
- **egui's context lock is not re-entrant:** calling `response.has_focus()` inside `ctx.input(...)`
  deadlocked the tests. Rule: read values before entering `ctx.input/data/memory` closures.
- egui drops a text field's focus on any click elsewhere, including our popup; the combobox ignores
  that blur when the pointer is over its trigger or popup and requests focus back.
- egui clears focus on Escape in `begin_pass` using the previous frame's `EventFilter`, so the filter
  must be set every frame.
- React Aria fires keyboard presses on key **up** for Enter and Space alike (PLAN.md §2 corrected).

## Follow-ups
- Phase 0: run the manual NVDA/Narrator checklist; record results here.
- Phase 1: `.id_salt()` for Combobox (ids derive from the label today); Floating UI positioning
  (placement is naive); focus scopes/restore (generalize the blur workaround); layer stack;
  typeahead; announcement auto-clear; proptest/fuzz; `insta` tree snapshots; CI.

## References
- `../bisque-refs/react-spectrum/packages/react-aria/src/interactions/usePress.ts`, `useFocusVisible.ts`
- `../bisque-refs/react-spectrum/packages/react-aria/src/combobox/`, ComboBox tests
- `../bisque-refs/aria-practices/content/patterns/combobox/`
- research/01 §2.1–2.3, research/03 Part C, research/04 §1–2, §6
