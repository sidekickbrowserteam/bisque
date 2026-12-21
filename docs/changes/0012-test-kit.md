# 0012: The test kit: driver, virtual screen reader, snapshots, lint v1

- **Date:** 2026-12-21
- **Phase:** 1, step 7
- **Status:** done
- **Commits:** see `git log -- docs/changes/0012-*`

## What
`bisque-test` grows from a lint and a tree dump into the kit from PLAN §6.2.

- **`User`, the user-event driver** (`driver.rs`). It wraps a kittest `Harness` and derefs to it.
  - **Finding things:** controls are found by accessible name. An ambiguous or missing name fails with the candidates and the tree.
  - **Keyboard:** `key`, `chord`, `tab`, `shift_tab`, `tab_to`, `hold` (with key repeats) / `let_go`, `type_text`, `type_slowly`.
  - **Pointer:** `hover`, `click`, `right_click`, `press_at` / `release_at`, `drag`, `wheel_at`, `pointer_gone`.
  - **Touch:** `tap`, `touch_down` / `touch_up`.
  - **Window:** `blur_window`, `focus_window`.
  - **Assistive technology:** `at(name, action)` and `at_with`.
  - **Every call** delivers its events, runs frames until egui is idle, lints the tree, and lets the screen reader listen.
- **A virtual screen reader** (`sr.rs`).
  - `phrase(node)` speaks a node in NVDA's words and order, e.g. `"Banana, option, 1 of 2"`, `"Settings, dialog, Changes apply at once."`.
  - `read_all(root)` reads the page in order.
  - `VirtualSr` listens frame by frame. It speaks focus moves, dialogs and other containers entered on the way, the active descendant, state changes on the focused control, and live-region updates. It follows real readers' rules: a region born with text isn't read, a repeat is read only if the text changed, and assertive is read before polite.
- **Snapshots** (`snapshot.rs`, `assert_snapshot!`). Plain text files in `tests/snapshots/`.
  - A missing file is written; on CI it fails instead.
  - A difference fails with a line diff and writes `.snap.new` beside the file.
  - `BISQUE_UPDATE=1` accepts a change.
  - Our own diff (LCS, removals first, 2 lines of context) replaces `insta`, which isn't vendored.
- **Lint v1** (`lint.rs`).
  - Every rule has an id (`Rule`), printed as `[dialog-name] …`.
  - `Lint::allow(rule)` silences one rule for a documented deviation.
  - `Lint::target_size(24.0)` adds WCAG 2.5.8, with its spacing exception and the user-agent-control exception for scroll bars.
  - Hidden subtrees are no longer checked: they aren't exposed.
- **The tree dump** now shows `[modal]`, `[hidden]` and the description.
- **Sessions with real widgets** (`bisque-ui/tests/screen_reader.rs`): dialog, alert dialog, popover, checkbox, combobox, the page read in order, the mouse path, and translated announcements. Each has its speech asserted and kept as a snapshot. The combobox and dialog trees are also snapshots.

## Why
- **Shared helpers.** Every test file rebuilt its own `click`, `key`, `focused_label` and `run`. Getting those subtly wrong caused several false alarms in 0011, such as touch and press arriving in different frames. One driver, tested itself, removes that class of mistake.
- **Asserting speech.** Tests asserted node properties. A screen-reader user hears a sequence of phrases, and only a reader model can say whether that sequence is right: the dialog announced once, the option position read, the count spoken. Research R5 §1.2 called this "the highest-leverage custom tool".
- **Reviewable snapshots.** Snapshots turn every change to what is exposed or spoken into a diff a reviewer sees.

## How
- **Focus.** The reader uses the tree's real focus (`is_focused_in_tree`) and reads the active descendant separately. AccessKit's `is_focused` reports the active descendant as the focus, which would hide the combobox itself.
- **Ancestry.** On a focus move, containers that NVDA announces (dialogs, menus, toolbars, named groups and others) are read outermost first, but only those that weren't already ancestors of the previous focus. Tabbing inside a dialog doesn't repeat "dialog".
- **Live regions.** They are compared raw and spoken clean. The announcer's trailing NBSP makes a repeat a change, but isn't heard.
- **Presentational children.** `read_all` stops at roles with presentational children (button, check box, option, tab, slider…), so a button's text isn't read as a second item.
- **Settling.** `User::settle` uses kittest's `run_ok`, which runs until idle and never panics on animations. The step limit bounds it.

## Tested
- **New tests:**
  - 12 screen reader tests on hand-built trees
  - 8 snapshot tests, 2 of them property tests on the diff
  - 7 new lint tests, 1 of them a property test on target size
  - 13 driver tests, including a 4-seed × 250-step storm with the reader listening and a cost check
  - 9 real-widget sessions
- **Cost:** `observe` takes 6 µs and `read_all` 42 µs on a 10,000-item list.
- **Planted bugs:** 22 in the kit, all caught. Two of the first plants were equivalent mutants:
  - the hidden check in `observe` was redundant with `exposed_children`, so the plant moved there;
  - the second settle after an AT action was dead code, so it was removed.

  The one real gap, the driver not ending a touch, got its own test (`after_a_tap_the_mouse_is_a_mouse_again`).
- **Suite:** 485 tests pass, up from 436; clippy is clean.

## Learned
- Writing the sessions caught three wrong expectations of my own, and all three match the references:
  - **A popover is a non-modal dialog.** Base UI and React Aria give the panel `role=dialog`, so NVDA says "More actions, dialog".
  - **Disabled options are skipped** by the arrows (React Aria). The second Down is silent.
  - **A mouse press focuses the trigger first**, as browsers do, so "Settings, button" comes before the dialog.
- **Bisque ships English strings only.** A translated announcement needs the app's `Strings`, and the Arabic session supplies one.
- **What NVDA says when a combobox value is chosen** depends on the browser. The virtual reader doesn't speak text-field value changes, because it doesn't model typing echo. The session asserts the field's phrase instead.

## Follow-ups
- Move the older test files onto `User`, as they are touched. New tests use it from now on (CLAUDE.md).
- Vendor ARIA-AT's assertion CSVs for the combobox, dialog and checkbox and map each `assertionId` to a session check (R5 §1.3).
- The story corpus format (PLAN Phase 1) and step 8: a local `check` script and the L2 platform probes.
- Part names (D12) in the tree format, once Phase 2 components exist.

## References
- guidepup virtual-screen-reader: https://github.com/guidepup/virtual-screen-reader
- W3C ARIA-AT: https://aria-at.w3.org/
- WCAG 2.2 SC 2.5.8 Target Size (Minimum), with its spacing and user-agent exceptions
- WAI-ARIA 1.2 "Children Presentational"
- Testing Library user-event
- research/05-testing.md §1.2, §5.1; PLAN.md §6.2
