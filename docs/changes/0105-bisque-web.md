# 0105: bisque-web, the library for screen readers in a browser

- **Date:** 2026-12-25
- **Phase:** 3
- **Status:** the crate is done; the other components in a browser come next (step 2 of `research/06-web.md`)
- **Commits:** see `git log -- docs/changes/0105-*`

## What

- `crates/bisque-web`: the companion of 0100 as a crate. One call, `bisque_web::install(&cc.egui_ctx, canvas)?`, in the function that makes the app. `bisque_web::remove(&ctx)` takes it out again. `Error` says what is wrong: `CanvasNotInPage`, `AlreadyInstalled`, `NoElements`.
- Each app of a page has its own state, elements, keys and messages. An app in a shadow root works, and one that starts in an element that isn't shown.
- If AccessKit is switched off later, the browser's console says so, once.
- `crates/bisque-web-lab` is now the crate's test: 30 checks in Chrome, 20 of them from 0100. It runs on pull requests that change `bisque-web` or the lab. Not a required check.

## Why

- D7: adopt `egui-web-accesskit`, with a crate of our own for what it leaves out.

## How

- **A member of the workspace.** What needs a browser is a dependency for WebAssembly only, so the normal gate builds a crate that is empty but for its tests: one small crate more. `Cargo.lock` has one package more, `egui-web-accesskit`; the others were there. `bisque-web` alone says Rust 1.95. The lab stays outside with a lock file of its own: it needs a browser, `serde_json` and a program for `wasm-bindgen`.
- **In step:** `egui-web-accesskit` is pinned to `=0.38.1`. A newer one means a change of that line, and the lab says whether it fits. `web.yml` runs clippy on the half that only WebAssembly builds.
- **Three parts:** `tree.rs` changes egui's tree, `keys.rs` says whose a key is, `dom.rs` does the rest. The first two are plain Rust, tested in the gate.
- **The crate's plugin is inside ours**, not beside it as in 0100. So the order is ours, and an app can't break it by adding plugins. It also lets us leave out its answer to "the page is about to be left" (below).
- **Keys** that went down in the app go up in it, wherever the focus is by then. When another window comes to the front, egui hears that it lost the focus, not that the keys were let go: that would press a button.
- **A text field keeps** what edits: letters, input methods, AltGr, cursor keys, copy and undo. The app gets Tab, Escape, Enter, the keys of a list, function keys and its other shortcuts. The browser keeps reload, back and its other shortcuts.
- **An element is looked up only when an attribute changes.** So the crate costs less than 0100's.
- **It is always on**, also for people without a screen reader: they type into the hidden text fields as well, not into eframe's.

## Tested

- `crates/bisque-web/src/tests.rs`, in the gate: the tree of real components and by hand, 3,000 random trees, the keys. 39 planted bugs in the group `web`.
- The lab, run 51646982194, Chrome 159: `bisque-web` passes 30 of 30 checks, `egui-web-accesskit` alone 9, one of which is only about `install`. Two that it fails are no faults of it: Enter clicks at once there, as on any web page, and not when it goes up as in Bisque.
- New in the lab: a password field; a control that vanishes when pressed, also with its key still down; another window in front; two apps; an app not shown at first; a shadow root; a page that is asked to close and stays; no tree; the errors.
- Cost of a frame where nothing changed: 0.1 ms for the five components, 1.3 ms for 1,000 buttons (1.9 alone), 4.7 ms for 3,000 (6.7 alone). Where each of 1,000 texts changes in every frame: 6.5 ms (6.6 alone).
- **Not run:** any screen reader, Firefox, Safari, touch, mobile keyboards, the other components.

## Learned

- eframe tells its plugins that the app ends when the page is *asked* to close. The user may stay, and a link that starts a download asks too.
- A key that goes up after its element is gone goes to the page. egui then thinks it is still held, and the next press counts as a repeat.
- egui 0.38 has no modifiers in `RawInput`; they are an event.

## Faults of `egui-web-accesskit` 0.38.1

Not reported to anyone. Each is seen in the lab's column "alone", except those marked (read), which are from its source.

| Fault | Smallest example |
|---|---|
| A button says "expanded" | `ui.button("Save")`: `<button aria-expanded="true">` |
| Focus leaves a text field for its option | a `TextInput` with `active_descendant`: focus it, and the option has the focus |
| Arrow keys, Home, End and letters don't reach egui | `if ui.input(\|i\| i.key_pressed(Key::ArrowDown))` with the focus on a mirrored button |
| Enter only comes as a click, never as a key | `key_pressed(Key::Enter)` with the focus on a mirrored button |
| `selected` isn't told | a `ListBoxOption` with `set_selected(true)`: no `aria-selected` |
| The size of a set is on the container | `ListBox` with `set_size_of_set(9)`: `aria-setsize` there, none on the options |
| Messages aren't text | a `Status` with a label: `<div aria-live aria-label="Saved.">`, empty |
| Messages are `inert` under a modal dialog | the same, beside a node with `set_modal()` |
| Elements stay where they were when only the scale changes | change the browser's zoom while the app is still |
| The elements are gone after `beforeunload` | press a link that downloads a file, or choose to stay on the page |
| No attribute for `has_popup`, `controls`, `multiselectable`, `busy`, `aria_current`, `sort_direction`, `language`, `text_direction` (read) | `node.set_busy()` |

## Follow-ups

- **Next: every component in the lab**, with a table of what is right and what isn't.
- **Tab can't leave the app** (WCAG 2.1.2). A proposal, nothing is built. egui needs no change:
  1. Bisque's host already knows the stops of a layer in order (`focusables`), and which layers hold the focus. It would tell whether the focus is on the app's first or last stop, and nothing holds it: one public function, about 30 lines.
  2. On Tab at the last stop (Shift+Tab at the first) `bisque-web` doesn't take the key. It moves the browser's focus to an empty element at the end (start) of its own, and the browser goes on from there to the page. About 40 lines. The decision must be made in the key's own event, so from the last frame.
  3. Coming in from the page, the browser stops at the first or last element, and egui follows as it does today.
  - To decide: on a page with nothing but the app, Tab at the end then goes to the browser's own buttons and not to the first control. Web pages do that, desktop apps don't. I would make it the default, with an option to stay.
  - Without Bisque's host (an app with egui's widgets only) egui itself would have to tell: it has no public way to ask for the order.
- A person with a screen reader (`research/06-web.md`, section 9), and one who types on a phone.

## References

- Record 0100, `research/06-web.md`; `egui-web-accesskit` 0.38.1 (`dom.rs`, `attrs.rs`, `mapper.rs`); eframe 0.38.1 `web/events.rs`, `web/text_agent.rs`; egui 0.38.1 `memory/mod.rs`.
