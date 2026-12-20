# 0002: Hover over inner text; keyboard rules for standalone controls and Combobox; keyboard spec

- **Date:** 2026-12-21
- **Phase:** 0 (follow-up from trying the demo)
- **Status:** done
- **Commits:** see `git log -- docs/changes/0002-*`

## What
- **Fix:** moving the pointer from a button's padding onto its text dropped the hover look; same
  for a checkbox's label. Hover and press now use the pointer's position over the whole control.
- Text laid out inside a Button or Checkbox is no longer selectable, so it can't take clicks.
- Button and Checkbox keep focus on arrow keys and Escape (egui moved focus to the nearest widget
  on arrows and dropped it on Escape).
- Combobox keyboard, aligned with React Aria's source:
  - Tab / Shift+Tab chooses the highlighted option, then focus moves on.
  - Left / Right / Home / End drop the highlight (back to editing text); not consumed.
  - Escape on a closed list restores the selected option's text instead of clearing the
    selection, and passes through when there is nothing to undo.
- New `spec/keyboard.md`: every key for every planned component (APG + React Aria), with status.

## Why
The user tried the demo and found the hover flicker on the button text and checkbox label, and asked
that full keyboard support (Esc, Space, Enter, Tab, Shift+Tab, arrows, Page Up/Down, Home, End, …) be
part of the plan. The spec makes that a written, testable requirement for every component.

## How
- Cause: egui labels are selectable by default, so a label inside the control is a separate,
  interactive widget on top of it; egui's `hovered()` then reports the label, not the control.
- `press::is_over(response)`: `ctx.rect_contains_pointer(layer, interact_rect)`, which is true over
  the whole rectangle unless a *higher layer* (popup, window) covers it. Used for hover state and for
  the press machine's inside/outside. Combobox input and trigger use the same check.
- `ui.style_mut().interaction.selectable_labels = false` inside Button/Checkbox content.
- `press::hold_focus(response)`: sets egui's focus-lock `EventFilter` (arrows + Escape) every frame
  while focused; Tab is left to egui.
- Combobox: new core keys `Key::Tab` and `Key::Caret`, never consumed (`wants_key` = false); the egui
  layer observes them with `key_pressed` and sends them. New `SelectReason::Tab`. `revert_text()`
  decides what Escape restores (selected label, or custom text when allowed).
- Alternative rejected for the hover fix: using `contains_pointer()` (also false under a child
  widget) or making the label non-interactive per call (users would have to remember it).

## Tested
- 96 tests pass (61 core, 18 Combobox, 16 Button/Checkbox, 1 doc), clippy clean.
- New egui tests: hover stays on over the button text, click on the button text, hover + click on
  the checkbox label, hover ends on leave, Tab/Shift+Tab order, arrows don't move focus off a
  button, Escape keeps focus, Combobox Tab chooses, Left/Right drop the highlight, Escape on a
  closed list restores text.
- New core tests: Escape restore/pass-through/custom text, Tab with and without a highlight,
  caret keys.
- **Verified the tests catch the bug:** with the old `bisque-ui/src` restored, 4 of the new press
  tests fail (hover over text, checkbox label hover, arrows move focus, Escape drops focus).

## Learned
- In egui, anything interactive laid out inside a control (selectable labels by default) wins
  hover over the control. Headless containers must compute hover geometrically.
- React Aria differs from APG's optional Escape behavior: it restores rather than clears. Read the
  source (`../bisque-refs/react-spectrum/packages/react-aria/src/combobox/useComboBox.ts`, Tab/Escape
  handlers; `react-stately/src/combobox/useComboBoxState.ts`, `commit`/`revert`).

## Follow-ups
- Every component in `spec/keyboard.md` gets a test per row before it is marked done.
- Phase 1: layer stack (Escape to the top layer only), focus return, typeahead, RTL arrow flip.

## References
- `spec/keyboard.md`; APG patterns in `../bisque-refs/aria-practices/content/patterns/`.
- egui `Context::rect_contains_pointer`, `Memory::set_focus_lock_filter`, `Interaction::selectable_labels`.
