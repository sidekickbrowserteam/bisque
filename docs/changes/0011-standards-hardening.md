# 0011: Standards hardening for steps 4–6

- **Date:** 2026-12-21
- **Phase:** 1, hardening after steps 4–6
- **Status:** done
- **Commits:** see `git log -- docs/changes/0011-*`

## What
Three agents read the test suites of React Aria, Radix, Base UI, Floating UI, Ariakit and the APG regression tests. Each case went into a merged list, compared with `spec/test-matrix.md`, and every gap that matters became a test. The tests found real bugs, which are fixed here.

**Bugs fixed**
1. **A screen-reader "click" on a page button behind a modal dialog activated it.** egui blocks keyboard and pointer input below a modal layer, but AccessKit actions went through. `press` and `AtActions::read` now drop actions on widgets that egui itself makes inert (`host::at_actions_allowed`).
2. **A dialog with nothing focusable left focus nowhere.** The container now becomes focusable and takes focus (APG, Radix, React Aria). This only happens after the dialog was visibly drawn: egui's first frame of a new `Area` is an invisible sizing pass, and deciding then made every dialog focus itself.
3. **A dialog opened from a popover item restored focus to nothing,** because the item was gone. Closed overlays now leave a record of where they sent focus, and the restore follows that chain (React Aria FocusScope). This fix goes to the popover's trigger.
4. **The focused widget disappearing inside a dialog** made the trap pull focus back to a widget that no longer exists. Recovery now goes to the first focusable inside, or to the dialog itself.
5. **Touch outside-press dismissed on touch-down,** so a scroll starting outside closed the popover. The core rule (`dismiss_on_press`) wasn't used. Touch now dismisses on the tap, and cancels if released inside. Touch state is kept across frames, because the platform may deliver the touch and the press in different frames.
6. **A modal backdrop closed on press.** It now closes on release (Base UI, Radix Dialog). A drag from inside a dialog or popover released outside never closes it.
7. **Escape during an IME composition closed the dialog.** It now belongs to the input method (Floating UI, Radix). Tab-out of a popover is also suspended while composing.
8. **Alert dialogs ignored Escape.** APG's alert dialog uses the modal dialog's keys, and Radix AlertDialog and React Spectrum close on Escape. `LayerConfig::ALERT_DIALOG` now has `escape: true`; outside presses still don't close it.
9. **The `A11y` builder wrote impossible values:** `aria-posinset` 0 or past the set size, NaN or ∞ values, `min > max`, and steps ≤ 0. Screen readers read "NaN". These are no longer written.

**New API**
- `Overlay::description`: the alert-dialog message (APG requires it), or a dialog's purpose.
- `Overlay::final_focus(id)`: where focus goes on close (Base UI `finalFocus`).
- `Overlay::prevent_dismiss(|reason| bool)`: veto Escape, outside presses and focus-outside, for example for unsaved changes. A vetoed Escape is still consumed.
- `host::keep_overlays_open_on(ctx, layer)`: areas that float above everything, such as toasts, don't count as outside, for presses or for focus.
- `host::at_actions_allowed(ctx, layer)`.
- The Combobox's button now `controls` the list while it is open (APG).

**Lint (`bisque-test`)**
New rules:
- dialogs and alert dialogs need a name
- alert dialogs need a description
- `modal` is allowed only on dialogs
- live regions must not be hidden

The lint has its own tests (`bisque-test/tests/lint.rs`).

**Docs**
- `spec/standards.md` (new) goes requirement by requirement through WCAG 2.2, ARIA 1.2, the APG patterns (Dialog, Alert Dialog, Combobox; Tooltip, Menu, Tabs and Slider marked as pending), and behaviour from the libraries. Each row has a status and a test ID, and the deliberate deviations are listed.
- `spec/test-matrix.md` gains O25–O60, U1–U5, LT1–LT4, H20–H21 and L13.

## Why
The user asked for robustness against the best standards, checked one by one, using the reference projects' own tests. Our first tests came from reading the specs. Their tests encode years of bug reports: menu-item-opens-dialog, IME Escape, touch scrolling, drag-out-of-dialog, screen-reader actions on inert content. Porting them found 9 bugs in code that our own tests passed.

## How
**Dismissal timing**
- In `input_hook`, each outside press is split into "dismiss now" (mouse or pen on a non-modal layer) and "pending" (touch, or outside a modal layer).
- On release, the pending ones are re-hit-tested and dismissed only if the release is still outside.
- `PointerGone` and window blur clear the pending list.

**Restore chain**
- `Host::closed` keeps the last 32 closed overlays: their layer, their restore target, and that target's layer.
- `resolve_restore` walks the chain, at most 8 steps, until it finds a widget that still exists.

**Gating screen-reader actions:** `Memory::allows_interaction(layer)` is exactly egui's own rule for the modal layer, so the AT gate can't disagree with what the mouse can do.

**Self-focus:** `UiBuilder::sense(Sense::focusable_noninteractive())` on the content `Ui` makes the dialog node focusable. It is used only once the dialog has been drawn visibly with nothing focusable inside.

## Tested
- **New tests:**
  - 36 egui battle tests in `battle_overlay.rs`, which now has 71
  - 5 `A11y` builder unit tests
  - 4 lint tests
  - 2 hover property and battle tests
  - 1 RTL test
- **The first run found:**
  - the AT-click leak
  - the empty dialog
  - toasts closing popovers through focus
  - touch arriving in a later frame than its press
- **Planted bugs:** 21 for this pass, all caught. The first round missed one, the `AtActions` gate, which only a non-click action reaches; that led to the slider-under-modal test.
- **Re-run of earlier plants:** the step 5 and step 6 plants were re-run against the new dismissal timing, and all are still caught.
- **Suite:** 436 tests in total, up from 386; clippy is clean.

## Learned
- Several decisions turned out to be settled by the reference tests themselves.
  - **The "dialog + non-modal child" outside press:** the agent summary said Radix closes only the child, but the Radix test uses a *modal* child. Reading the source settled it: both close, which matches what we already did.
  - **Alert dialog Escape:** reading the actual sources showed that APG, Radix and React Spectrum agree. Our earlier "deliberate" choice was simply wrong.
- egui's modal layer blocks input, not AccessKit. Every action handler has to check it.
- kittest delivers queued events across frames, and so do real platforms (touch, then pointer). State that pairs events has to live across frames.

## Follow-ups
- Tooltip, Menu, Tabs, Slider and Toolbar: the rows in `spec/standards.md` marked 🔜, with the reference test cases already listed by the agents, become tests as each component lands (Phase 2).
- A hidden dismiss action for touch screen-reader users (React Spectrum's hidden dismiss buttons, Ariakit `dialog-hidden-dismiss`). AccessKit has no "dismiss" action yet; revisit with Android.
- The lint has no minimum target size rule yet (WCAG 2.5.8); it lands with Gesso's sizes.
- The scroll lock under a modal is egui's own (O39). Scroll position restoring on close is not needed in egui.

## References
- `bisque-refs/react-spectrum/packages/react-aria/test/focus/FocusScope.test.js`, `test/overlays/useOverlay.test.js`, `ariaHideOutside.test.js`; `react-aria-components/test/Dialog.test.js`; `@adobe/react-spectrum/test/overlays/Popover.test.js`, `tooltip/TooltipTrigger.test.js`
- `bisque-refs/primitives/packages/react/{dialog,alert-dialog,dismissable-layer,focus-scope,presence}/src/*.test.tsx`
- `bisque-refs/base-ui/packages/react/test/popupFocusConformanceTests.tsx`; `src/dialog`, `src/popover`, `src/tooltip` tests
- `bisque-refs/floating-ui/packages/react/test/unit/{useDismiss,FloatingFocusManager,useFocus,useHover}.test.tsx`, `safePolygon.ts`
- `bisque-refs/ariakit` dialog, hovercard and focus-trap example tests
- `bisque-refs/aria-practices/content/patterns/{dialog-modal,alertdialog,combobox}` and `test/tests/*`
