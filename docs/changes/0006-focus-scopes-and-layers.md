# 0006: Focus scopes and the layer stack

- **Date:** 2026-12-21
- **Phase:** 1, step 3
- **Status:** done (core); the egui side is step 5
- **Commits:** see `git log -- docs/changes/0006-*`

## What
- `bisque_core::layer::LayerStack<Id>`: the open popups, menus and dialogs, bottom to top, with
  parents (submenus, a popover opened from a dialog). It decides:
  - **Escape** → the top layer only; if that layer doesn't close on Escape, nothing closes and the
    key goes to the app (lower layers never see it).
  - **Outside press** → every layer that neither contains the press nor is an ancestor of the
    layer that does, top first, but never layers below the highest **modal** layer; a press
    below a modal layer is reported **blocked**.
  - **Focus outside** → the same rule for focus.
  - `remove` closes a layer with everything opened from it.
  - Presets: `POPUP`, `DIALOG`, `ALERT_DIALOG`, `TOOLTIP`.
- `bisque_core::focus_scope::FocusScope<W>`: `contain` (Tab wraps, escaping focus is pulled back),
  `restore` (focus returns on close, only if it was still inside), `auto_focus` (first tabbable,
  unless something inside already has focus), and tabbing out of a non-trapping popup as if it
  sat right after its trigger. Plus `focus_next` (React Aria's `FocusManager`).

## Why
Every overlay in Phase 2 (menus, submenus, select, popover, dialog, tooltip, toast) needs these
rules, and they're where hand-rolled UI usually goes wrong: Escape closing two things at once, a
click in a submenu closing the menu, a dialog leaking Tab to the page behind it, focus lost
after a popup closes. The spec (`spec/keyboard.md`, "rules for every component") requires them.

## How
- Layer rules from Radix `DismissableLayer` (ordered stack, Escape on the highest layer,
  `disableOutsidePointerEvents` → our `modal`, branches → pass the popup's layer as `hit` for its
  trigger, touch dismissal deferred to release), with Floating UI's tree rule (a child layer is
  inside its parent).
- Focus rules from React Aria `FocusScope` (`useFocusContainment`, `useRestoreFocus` including the
  tab-out-after-the-trigger walk, `useAutoFocus`, `createFocusManager`).
- Sans-IO as before: the caller gives the hit layer, the focused element and the tabbable lists in
  tab order; the core returns what to close or focus. Nested scopes: the caller asks from the
  innermost scope out; a scope that doesn't trap or restore returns `None`.
- Chosen difference: on an outside press React Aria closes only the top-most overlay; Radix and
  Floating UI close every layer outside the press. We follow Radix, which nested menus need; the
  React Aria behavior is what you get when the layers are modal (its overlays are), and its test
  passes that way.

## Tested
- Layers: 20 tests: Radix (outside press/focus vs inside, branch, touch deferral, modal child
  dismisses alone ×2 regression cases, nested layer in a modal parent stays interactive, modal
  child disables its parent, Escape to the nested layer first, focus into the parent closes the
  child, focus outside closes both), React Aria (isDismissable, Escape when not press-dismissable,
  top-most only with modal overlays), plus submenu tree, unrelated popups, backdrop press, alert
  dialog, no Escape fall-through, tooltips, cascading remove, reopen keeps order. One property
  test: dismissals never include the hit layer or its ancestors, never go below the highest modal,
  are top first, and `remove` leaves no orphans.
- Focus scopes: 25 tests named after React Aria's `FocusScope.test.js` cases: containment (wrap
  both ways, modifier keys, multiple scopes, pull back on focus out), restoration (on close, after
  auto focus, tab away after/before the trigger, skipping the scope's own elements, no handling
  without restore, not when focus moved elsewhere, focus dropped, removed target, nothing to
  restore), auto focus (first, already focused), nested (child lock, child without contain,
  restore into the parent), focus manager (forward/backward/wrap/skip).
- Mutation check: ignoring modal layers fails 4 tests; dropping the ancestor rule fails 1;
  restoring even after the user moved focus fails 1.
- Whole suite 209 tests pass; clippy clean.

## Learned
- Radix's two "deferred parent" regression tests (#3461) are really about modal layers: with
  both layers modal, the parent can't receive the press at all. Modeling `modal` as "pointer
  input stops here" makes both pass without touch special cases.
- React Aria's Shift+Tab out of a non-trapping popup goes to the element *before* the trigger,
  not to the trigger itself (`walker.previousNode()` from the restore node).

## Follow-ups
- Step 5 (egui): hit-testing layers from egui `Area` rects, the tabbable order from egui's focus
  list, consuming Tab/Escape, making content below a modal inert (input and AccessKit), focus
  return through `memory.request_focus`.
- Radix's "focus outside while mounting into an ancestor layer" guard, if a real case needs it.

## References
- `../bisque-refs/primitives/packages/react/dismissable-layer/src/dismissable-layer{.tsx,.test.tsx}`
- `../bisque-refs/react-spectrum/packages/react-aria/src/focus/FocusScope.tsx`, `test/focus/FocusScope.test.js`
- `../bisque-refs/react-spectrum/packages/react-aria/test/overlays/useOverlay.test.js`
