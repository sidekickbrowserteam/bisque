# 0007: Battle tests and stress tests (Phase 0 and Phase 1 steps 1–3)

- **Date:** 2026-12-21
- **Phase:** 0 and 1 (steps 1–3)
- **Status:** done
- **Commits:** see `git log -- docs/changes/0007-*`

## What
Tests that attack what exists so far, from the standards (WCAG 2.2, APG), the libraries we port
(React Aria, Radix, Base UI, Floating UI), platform conventions, and egui's own hazards. Plus a
stress suite of the things real users do: fast clicks, held keys, mashing, random input, and
large lists. **84 new tests; they found 13 bugs, all fixed.**

- `bisque-ui/tests/battle_press.rs` (23): Button and Checkbox press semantics.
- `bisque-ui/tests/battle_combobox.rs` (16): Combobox through egui.
- `bisque-ui/tests/stress.rs` (14): fast clicks (also 10 per frame), Space/Enter held for 300
  repeats, arrows held for 250 frames, 2000 repeats in one frame, PgDn mashing, fast typing,
  open/close spam, random input storms (5 seeds × 1500 frames of pointer, keys, text, wheel,
  window focus, pointer gone), and time budgets.
- `bisque-core/tests/fuzz.rs` (6 properties, 2000/1000 cases each): press invariants for any
  input order, combobox invariants for any user action sequence, positioning translation
  invariance and RTL mirroring.
- `spec/test-matrix.md`: every requirement → source → test.

## Bugs found and fixed

| # | Bug | Found by | Fix |
|---|---|---|---|
| 1 | Pressing Ctrl during a held Space left the button stuck pressed (the KeyUp came with a modifier and was dropped) | bp | `press::drive`: KeyUp is always honored; only KeyDown checks modifiers |
| 2 | A disabled button was still a Tab stop | bp | `UiBuilder::disabled()` before the response is made (`ui.disable()` inside is too late) |
| 3 | Alt+Tab away mid key press: stuck pressed | bp | `WindowFocused(false)` → Blur + PointerCancel |
| 4 | Same for a pointer press | bp | same |
| 5 | Dragging out and back in while held didn't re-press (moves were only forwarded while pressed) | bp | always forward `PointerMove` |
| 6 | Clicking a button didn't focus it (egui doesn't), so Space after a click did nothing | bp | focus on pointer down for focusable targets (React Aria usePress) |
| 7 | Two comboboxes with the same label shared state | bc | id from `next_auto_id` + label; new `Combobox::id_salt` |
| 8 | Escape with nothing to undo dropped focus from the combobox input (egui's TextEdit surrenders focus on Escape) | bc | the input always filters Escape; the key still reaches the app when unused |
| 9 | A disabled combobox wasn't reported disabled to AT | bc | `set_disabled` on the input node |
| 10 | Enter confirming an IME composition chose an option | bc | track Preedit/Commit; no combobox keys while composing or on the commit frame |
| 11 | The lint flagged egui's unnamed scrollbars (ARIA doesn't require a name) | bc | lint exempts `ScrollBar` |
| 12 | 10k-item list: 50 ms per frame (every row laid out) | st | virtualized with `show_rows`; scroll-into-view computed from the index; the highlighted row stays in the tree when scrolled away (its active descendant). Now 0.4 ms |
| 13 | An AT click during a pointer press nested a second Start and let the old press activate too | fz | `Virtual` replaces an active press (ends it without activating) |

Also hardened: a KeyUp only activates if the target still accepts that key (fz: a button re-shown
as a checkbox mid-press).

Verified the other way round: with the fixes stashed, 20 of the new tests fail (6 bc, 8 bp,
4 st, 2 fz); with them, all pass.

## Why
The user asked for battle testing against industry standards and egui's caveats, and for stress
tests of fast and repeated input. Twelve of the thirteen bugs were invisible to the 209 tests we
had, because those tests followed the happy path one event per frame.

## How
- Scenes are small egui apps in kittest; every frame runs the accessibility lint.
- Pointer and key events are injected raw (`Event::PointerButton`, `Event::Key { repeat }`,
  `Event::WindowFocused`, `Event::Ime`, `ActionRequest`), several per frame where users do that.
- Fuzzing uses proptest in core (shrinks to a minimal sequence) and a seeded xorshift in the UI
  storm (deterministic, no dependency).
- Time budgets are 5–20× what we measure in the `fast` profile, so they catch order-of-magnitude
  regressions, not machine noise. Measured: idle frame 0.05 ms; open 10k list with an arrow held
  0.4 ms; typing over 10k items 11 ms (filtering every item per keystroke; fine for now, a
  follow-up for 100k).

## Tested
`cargo t`: 173 core unit + 6 fuzz + 16 battle_combobox + 23 battle_press + 20 combobox + 16 press
+ 14 stress + 1 doctest = 269 pass. Clippy clean.

## Learned (egui)
- A child `Ui`'s response id mixes in the auto-id counter, so same-label buttons are fine; any
  id we derive ourselves from a label is not.
- `TextEdit` drops focus on Escape unless the event filter takes Escape.
- egui-winit doesn't hold back keys during IME composition; we must.
- kittest's `run()` never settles if every frame asks for a discard; use `run_steps`.
- `ScrollArea::show_rows` + an explicit offset is the way to scroll to a row that isn't laid out.

## Follow-ups
- Lint: WCAG 2.5.8 minimum target size (24×24).
- Typing over 100k items: incremental filtering (narrow the previous result when text grows).
- Manual screen reader pass (NVDA, Narrator) is still pending from SPIKE.md.
- Real IME check on Windows (Japanese IME) once a demo exists; the test simulates the events.

## References
WCAG 2.2 (2.1.1, 2.1.2, 2.4.3, 2.4.7, 2.5.2, 2.5.3, 4.1.2); APG combobox and button patterns;
React Aria `usePress`, `useComboBox`, Virtualizer; Base UI Combobox; egui 0.38 source
(`ui.rs` `new_child`, `text_edit/builder.rs`, `scroll_area.rs`).
