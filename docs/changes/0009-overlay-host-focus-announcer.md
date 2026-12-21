# 0009: The egui layer: overlay host, focus manager, A11y builder, AT actions, announcer

- **Date:** 2026-12-21
- **Phase:** 1, step 5
- **Status:** done
- **Commits:** see `git log -- docs/changes/0009-*`

## What
- `bisque_ui::Overlay` (`overlay.rs`): popovers, dialogs and alert dialogs above the page.
  - Constructors: `Overlay::popover`, `dialog` and `alert_dialog(id_salt, &mut open)`.
  - Options: `.label()`, `.role()`, `.anchor(rect, placement, gap)`, `.at(pos)`, `.trigger(&Response)`,
    `.animation(secs)`, `.initial_focus(id)`, `.layer(LayerConfig)` and `.focus(FocusScopeConfig)`.
  - `show(ctx, |ui, &OverlayState{open, presence, side}| ..)` returns `OverlayOutput{inner, dismissed, rect, node_id}`.
- **Dismissal** goes through the core `LayerStack`:
  - Escape closes the top layer only, and only if its content didn't use the key.
  - A press outside closes every layer the press isn't inside. A press in a child is inside its parents, and a press on the trigger counts as inside, so clicking the trigger toggles the overlay.
  - Focus leaving a non-modal popup closes it.
  - Alert dialogs ignore both Escape and outside presses.
- **Focus** goes through the core `FocusScope`:
  - When an overlay opens, focus moves into it (to `initial_focus` or the first focusable widget).
  - Modal overlays trap Tab, and Escape can't strand focus.
  - Tabbing out of a popover goes to what follows its trigger; Shift+Tab goes to what precedes it.
  - On close, focus returns to the trigger, but only if focus was still inside or nowhere.
  - Overlays whose owner stops calling `show` are pruned the next frame, and focus is restored.
- **Presence:** with `.animation(secs)` the content stays mounted while it animates out. During that time it is disabled, AccessKit-hidden and no longer modal, so the page is usable at once.
- **Nesting:** overlays shown inside an overlay's content are its children, and `set_sublayer` keeps them drawn above it. The Combobox list registers as a passive child layer, so picking an option inside a dialog is not an outside press for the dialog.
- `bisque_ui::A11y` (`a11y.rs`) is a builder for the AccessKit node properties we use:
  - role, name, description, value, expanded, selected, toggled, disabled, hidden, modal, read-only, required, live, has-popup
  - controls, labelled-by, described-by, active descendant, bounds
  - actions, position in set, and numeric value/range/step
- `AtActions::read(ctx, id)` gathers the AT action requests for one node in one frame: click, focus, expand, collapse, increment/decrement counts, scroll into view, context menu, `SetValue` (non-finite numbers ignored) and replace selected text.
- `bisque_ui::install(ctx)` and `bisque_ui::announce(ctx, msg, Politeness)` (`host.rs`): an egui `Plugin` that does three things.
  1. Decides outside presses and Tab-out before egui's focus code runs (`input_hook`).
  2. Prunes stale overlays.
  3. Writes two live regions every frame (Status/polite and Alert/assertive), empty when idle, fed by the core `Announcer`, with repaints at its deadlines.
- The Combobox now announces through the shared announcer and no longer has a status node of its own.
- `bisque_ui::Hover` (`hover.rs`) drives the core `HoverIntent` from egui.
  - The popup counts as hovered only when it is the top layer under the pointer.
  - Touch is detected from egui's touch state.
  - It asks egui to repaint at the machine's next deadline, so delays fire with no input.

## Why
Every overlay component in Phase 2 (Popover, Dialog, Menu, Select, Tooltip, Hover Card) needs the same three things: who closes on Escape or a click, where focus goes, and how to leave while animating. egui gives us pieces (`Area`, `Modal`, `set_modal_layer`, focus), but not the rules the web libraries have battle-tested. Getting the rules into one host means each component is a thin layer on top.

## How
- **Shared state:** one `Arc<Mutex<Host>>` in `ctx.data`, shared by widgets and the plugin.
- **Overlay records:** each overlay keeps a record holding its layer, parent, rect, trigger, focus scope and last-seen frame. A record not seen for a frame is stale.
- **Parent tracking:** `Host::showing` is a stack of the overlays whose content is running. The innermost entry is the parent of any overlay shown inside it.
- **Why the work happens in `input_hook`:** it runs before egui's focus `begin_pass`.
  - Outside presses are decided there, against last frame's rectangles, for all layers at once.
  - Tab-out is handled there too. Focus is put on the trigger and egui's own Tab moves on from it, so Tab order stays egui's call order without our reimplementing it. The popover is marked dismissed, and it closes when shown.
- **Modal layer:** egui applies `set_modal_layer` to the *next* frame, so an overlay calls it last, once it knows it is still open.
  - Calling it earlier left the page blocked for a frame after a close.
  - That also made egui drop the focus given back to the trigger.
- **Focus for a trigger drawn after its dialog:** egui strips focus from such a trigger during the closing frame, because last frame's modal layer still covers it. The host therefore re-applies the restore at the start of the next frame (only if focus went nowhere) and requests that frame.
- **Escape:** handled after the content, with `consume_key`. An open Combobox list or a nested popover uses it first, and the app never sees it.
- **Position:** the size comes from last frame; on the first frame egui sizes the area invisibly. Anchored overlays use the Floating UI port with `Config::popup`.
- **Announcer change:** the first message is now plain text, and every second revision carries the no-break space. Previously the first carried it.

## Tested
`bisque-ui/tests/battle_overlay.rs` has 34 tests (rows O1–O24 in `spec/test-matrix.md`).
- **APG dialog:** focus in on open; Tab and Shift+Tab wrap; Escape closes and restores; a Close button restores; Escape is not leaked to the app.
- **The page is inert under a modal:** a click doesn't activate it, and it is interactive again right after close.
- **Roles:** Dialog/AlertDialog with name, modal flag and bounds.
- **Alert dialog:** ignores Escape and outside presses, and pulls focus back in.
- **Nesting:**
  - Escape closes only the top layer, and focus goes back step by step.
  - A press in the child doesn't close the dialog; a press in the dialog closes only the child.
  - The child stays above when the dialog is raised.
  - Closing the dialog closes the child.
  - Escape belongs to the top layer even when a lower sticky panel is drawn earlier.
- **Trigger drawn after the dialog:** focus returns (Escape and app close).
- **Combobox in a dialog:** an option click is inside; Escape closes the list, then the dialog.
- **Popover:**
  - The trigger toggles it.
  - Tab out goes after the trigger, Shift+Tab before it.
  - AT focus elsewhere closes it.
  - An outside click closes it and still activates what was clicked.
  - An overlay that stops being shown is cleaned up.
- **Presence:** an exiting dialog is inert and hidden and then unmounts; reopening during the exit works.
- **Multi-pass frames:** open, trap and close once.
- **Announcer:** regions exist before anything is said; repeats change the name; text clears after 7 s.
- **AT actions:** two increments count twice; a NaN `SetValue` is ignored.
- **Hover:** opens after 600 ms with no input, and egui is asked to wake at the deadline.
- **Stress:**
  - 200 rounds of open/close by keyboard.
  - 101 fast trigger clicks.
  - 40 random storms of 60 steps each: Tab, Escape, Enter, clicks on buttons and random points, the app closing things, multi-pass toggling, combobox and sticky panels. Invariants are checked every step: the stack matches app state, no orphan child, and focus stays in an open dialog. Afterwards the page works again.
  - 50 nested popovers cost 1.1 ms per frame (budget 8), and 50 Escapes close them one at a time.
- **Planted bugs:** 15 planted, all caught.
  - trigger not inside
  - modal layer set before Escape
  - no modal layer
  - no sublayer
  - stale never pruned
  - the trap forgets last focus
  - Escape not top-only
  - combobox list not a child layer
  - no re-restore after the modal drop
  - an exiting dialog still modal
  - Tab-out not handled
  - repeats not marked
  - never cleared
  - no hover deadline repaint
  - NaN accepted
- **Totals:** the whole suite is 354 tests, and clippy is clean.

## Learned
- egui's `set_modal_layer` takes effect on the next frame. Widgets drawn while it is active call `ignore_focus`, which *drops* focus they hold, so restore order matters.
- egui clears focus on Escape in its own `begin_pass`, before any widget runs. A focus trap has to remember the last focused widget itself.
- kittest delivers one AccessKit action request per frame. `step()` always runs a frame, so to test a deadline repaint you have to read `repaint_delay` from the output.
- A pointer move makes egui repaint at once on that frame. Read the delay on a quiet frame.
- The first planted-bug pass missed 2 of 10 bugs. Escape order is hidden by call order, and the re-restore only matters when a trigger is drawn after its dialog. Each needed its own scene.

## Follow-ups
- Touch: an outside *tap* should dismiss on release, not on press (Radix). egui's `PointerButton` doesn't say the pointer type; use `any_touches()` (Phase 2, with Popover).
- Phase 2 components (Popover, Dialog, Menu, Tooltip) are built on `Overlay` + `Hover`; Menu uses `is_traversing`.
- `descends` stops at 64 levels of nesting.
- Install the plugin before the first frame (`install`); a lazily installed plugin misses one `input_hook`.
- Scroll lock under a modal and `inert` for AT (hiding the page from the tree) are not done yet. AccessKit's modal flag is what screen readers use today.
- Manual check with NVDA/Narrator: dialog announcement, live regions (SPIKE.md list).

## References
- `bisque-refs/primitives/packages/react/dismissable-layer`, `focus-scope`, `presence`, `dialog`
- `bisque-refs/react-spectrum/packages/@react-aria/overlays` (`useOverlay`, `useModal`), `@react-aria/focus/src/FocusScope.tsx`, `@react-aria/live-announcer`
- `bisque-refs/base-ui` dialog/popover and transitions
- `bisque-refs/aria-practices` dialog-modal and alertdialog patterns
- egui 0.38.1:
  - `memory/mod.rs` (`set_modal_layer`, focus `begin_pass`/`end_pass`, `ignore_focus`)
  - `context.rs` (`create_widget`, plugins)
  - `containers/area.rs`, `containers/modal.rs`
