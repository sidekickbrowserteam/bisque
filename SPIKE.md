# Phase 0 spike: results

Date: 2026-12-21 · egui 0.38.1 · AccessKit 0.25 · egui_kittest 0.38.1

## What exists

| Crate | Contents | Tests |
|---|---|---|
| `bisque-core` (no egui) | `press` (usePress port), `modality` (focus-visible), `navigation` (list keys), `toggle`, `collection`, `change`, `combobox` machine | 56 unit tests |
| `bisque-ui` | `Button`, `Checkbox`, `Combobox` (headless), egui adapters for press and modality, `wireframe` look, `examples/spike.rs` | 15 Combobox + 9 Button/Checkbox tests through egui + AccessKit, 1 doc test |
| `bisque-test` | `tree()` text dump of the AccessKit tree, `lint()` / `assert_accessible()` | used by every egui test, after every step |

Run: `vc cargo t` (all tests), `vc cargo run -p bisque-ui --example spike --profile fast` (demo).

## Exit check

| Check | Status |
|---|---|
| Combobox API feels good to use | ✅ in tests and the demo; the launcher has not adopted it yet |
| Tests green | ✅ 81/81, clippy clean, lint clean at every step |
| AccessKit tree correct for virtual focus | ✅ the input stays focused, `active_descendant` points at the highlighted option, and AccessKit reports that option as the focus (what a screen reader announces) |
| **NVDA / Narrator announce the highlighted option** | ⏳ **manual check still to do** (checklist below) |

## What the spike taught us (feeds Phase 1)

1. **Virtual focus works at the tree level.** AccessKit's consumer treats the active descendant as the focused node, so assistive technology is told "Cherry, 4 of 6, selected" while egui's real focus stays in the text field. The test that checks *real* focus must read `ctx.memory().focused()`, not AccessKit's `is_focused`.
2. **egui fires a click on Space *down*** (`Context::create_widget` → `FAKE_PRIMARY_CLICKED`). Bisque components ignore `clicked()` and run the press machine on raw events: activation on key up, no repeats, Space-only for checkboxes. Verified by tests.
3. **egui's context lock is not re-entrant.** Calling `response.has_focus()` inside `ctx.input(|i| …)` deadlocked the test run. **Convention: never call `Response`/`Context` methods inside a `ctx.input`/`ctx.data`/`ctx.memory` closure**; read values first. Phase 1: add a debug-build lint or wrapper.
4. **egui drops a text field's focus on any click elsewhere**, including our own popup. The combobox ignores the blur when the pointer is over its trigger or popup and requests focus back (React Aria does the same with `relatedTarget`). A focus-scope primitive in Phase 1 should own this pattern.
5. **Escape needs the `EventFilter` one frame ahead**: egui clears focus on Escape in `begin_pass`, using the filter set during the previous frame. The combobox sets `escape: wants_escape` on its `TextEdit` every frame. Works, and is tested.
6. **API shape:** single-part components take one closure `|ui, &State|` (Button, Checkbox). Multi-part components take a **look trait** (`ComboboxLook`) with one method per part. This is easier in Rust than many closures, and it is exactly what Gesso will implement. Keep this split.
7. **Popup placement is naive** (below, or above if it doesn't fit). The Floating UI port is Phase 1 work. The first frame of a new `Area` is an invisible sizing pass; tests are fine because `Harness::run` steps until idle.
8. Ids: the combobox derives its id from its label, so two comboboxes with the same label in one `Ui` would clash. Add `.id_salt()` in Phase 1.

## Not yet covered (Phase 1)

Typeahead, focus scopes/trap/restore, the layer stack (Escape and outside clicks for nested popups), Floating UI positioning, announcement auto-clear, RTL, touch-specific behavior (long press, scroll cancel), virtualized lists, model-based/property tests and fuzzing, tree snapshots with `insta`, CI.

## Manual screen-reader check (please run)

Start the demo: `vc cargo run -p bisque-ui --example spike --profile fast`

With **NVDA** running (then repeat with **Narrator**: Win+Ctrl+Enter):

1. Tab into the Fruit field. Expected: "Fruit, combo box, collapsed, editable" (wording varies).
2. Press Down. Expected: the list opens and "Apple, 1 of 32" is read, plus "32 options available" soon after.
3. Press Down twice more. Each option is read as it is highlighted.
4. Type "an". Expected: "N options available" is read.
5. Press Down, then Enter. Expected: the field now reads the chosen fruit and says "collapsed".
6. Press Escape with the list open. Expected: it closes and the earlier text comes back.
7. Tab to "Subscribe to updates", press Space (should toggle; Enter should not), Tab to "Save", press Enter and Space.

Note what each screen reader actually said at steps 1–5. If step 2/3 is silent in one of them, that is the
"virtual focus" risk from PLAN.md §8, and we switch to the fallback for that platform.
