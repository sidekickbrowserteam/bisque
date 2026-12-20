# 05: Testing strategy and environments, end to end

Scope: how to make a headless, accessible egui component library (egui 0.36 + AccessKit, targeting desktop, Android and wasm) "battle tested". It covers automated screen reader testing, platform accessibility-tree assertions, interaction fidelity, property-based and model-based testing, snapshots, the CI matrix, manual AT protocol, and conformance suites. It ends with a recommended pyramid and tool list.

> Research date: Dec 2026. Version numbers drift. `egui_kittest` was 0.38.1 on docs.rs at the time of writing, so pin the kittest release that matches the egui version you build on.

---

## 0. The one fact that shapes everything

The web libraries we want to emulate (React Aria, Base UI, Ariakit, Radix) get two things for free that we don't:

1. **A browser accessibility engine.** They emit ARIA attributes. The browser computes names and roles and maps them to UIA, AX, AT-SPI and IA2. Their tests assert on the DOM and ARIA, and real AT behavior follows from the browser's mapping.
2. **A shared, deterministic test DOM** (jsdom or happy-dom) plus `user-event` and `axe-core`.

We have to provide both ourselves:

- Our "DOM" is the **AccessKit `TreeUpdate`** that egui emits each frame.
- Our "browser mapping" is the set of **AccessKit platform adapters** (`accesskit_windows`, `accesskit_macos`, `accesskit_unix`, `accesskit_android`, `accesskit_ios`; see https://github.com/AccessKit/accesskit).
- Our "jsdom" is **`egui_kittest`**, which is built on AccessKit and queries by the same role and name a screen reader sees (https://docs.rs/egui_kittest, https://raw.githubusercontent.com/emilk/egui/main/docs/accessibility.md).

So the test strategy has three layers of truth, which map onto the pyramid's tiers 1–3:

- **L1. Behavior plus AccessKit tree, headless.** This is the fast layer where about 90% of assertions live. It is deterministic and cross-platform.
- **L2. AccessKit tree → platform API, in a real window.** Does UIA, AX or AT-SPI actually expose what we intended? This catches adapter gaps, such as a role AccessKit maps poorly on one OS.
- **L3. Platform API → actual screen reader output and behavior** (NVDA, VoiceOver, Orca, TalkBack, Narrator, JAWS). This layer is slow, flaky and partly manual, but it is the only one that proves users are served.

**Web caveat.** egui on wasm paints to a `<canvas>`. AccessKit has **no web/DOM adapter** in its adapter list. eframe has a feature-gated web "screen reader" module (`web_screen_reader`, https://docs.rs/crate/eframe/0.34.2/source/src/web/mod.rs), which as far as we can tell speaks through the browser's speech synthesis rather than exposing a DOM tree. **Confirm this before relying on it.** As a result, `axe-core`, Guidepup-on-web and `virtual-screen-reader` have nothing to inspect on egui-web today. We have two choices: treat web a11y as "best effort until an AccessKit DOM-mirror adapter exists", or build such a mirror (a hidden parallel DOM generated from the `TreeUpdate`, the approach some other Rust engines use; see https://docs.rs/crate/ply-engine/1.1.1/source/src/accessibility_web.rs). If we build the mirror, all the web tooling (axe, Playwright, Guidepup, virtual-screen-reader) becomes usable. **This is a strategic decision for the project, flagged here, not settled.**

---

## 1. Automated screen reader testing: survey

### 1.1 Guidepup (real screen readers)
- **What it is.** Guidepup is a Node library that drives **VoiceOver (macOS)** and **NVDA (Windows)** programmatically: it sends commands like `next()` and `act()`, reads `spokenPhraseLog()`, and so on (https://www.guidepup.dev/, https://github.com/guidepup/guidepup). It is app-agnostic because it drives the OS screen reader, so **it works against a native egui window**. You launch the app, focus it, then use VO or NVDA navigation.
- **CI setup.** `@guidepup/setup` configures VoiceOver for automation by writing the TCC database and the AppleScript-enable flag. It also installs a portable NVDA with the Guidepup add-on. The `guidepup/setup-action` GitHub Action is **archived and no longer supported**; its README tells you to use the `@guidepup/setup` CLI directly (https://github.com/guidepup/setup-action). It listed support for macOS Sonoma, Sequoia and Tahoe runners and Windows Server 2022 and 2025. The macOS option `record: true` captures a screen recording for debugging CI failures.
- **Reality check.** VoiceOver automation on hosted macOS runners works but is flaky. Speech timing, the VO cursor and TCC changes across macOS versions all cause trouble. Expect retries. Keep this tier to **nightly**, and assert on stable substrings ("button", the name, "selected"), not exact phrases.

### 1.2 Virtual screen reader
- `@guidepup/virtual-screen-reader` simulates a screen reader over the **DOM**. It computes phrases from ACCNAME 1.2, CORE-AAM, HTML-AAM and WAI-ARIA 1.2 and is checked against Web Platform Tests (https://github.com/guidepup/virtual-screen-reader). Its API is `virtual.start({container})`, `next()`, `lastSpokenPhrase()` and `spokenPhraseLog()`, with output like `"heading, Section Heading, level 1"`. It says plainly that it **augments** real-AT testing and does not replace it.
- **Lesson for us.** We can't use it directly, but **we should build the same thing over the AccessKit tree**: a Rust crate (working name `*-virtual-sr`) that walks `accesskit_consumer::Tree` in reading order and emits NVDA-like phrases, for example `"Fruits, combo box, collapsed, Apple"` or `"Banana, option, 2 of 5, not selected, unavailable"`. It also tracks focus changes and live-region announcements between frames. This gives fast, deterministic "what would a screen reader say" tests in plain `cargo test`. It is the highest-leverage custom tool on this list. Golden phrase logs go into `insta` snapshots.

### 1.3 NVDA automation and the W3C ARIA-AT project
- **ARIA-AT** (https://aria-at.w3.org/, repo https://github.com/w3c/aria-at) maintains a test suite asserting screen reader behavior for the APG example patterns. The test format, V2 (https://github.com/w3c/aria-at/wiki/Test-Format-Definition-V2), works like this:
  - Each plan lives in `tests/<plan>/data/` and contains:
    - `tests.csv`: `testId, title, presentationNumber, setupScript, instructions, assertions`.
    - `assertions.csv`: `assertionId, priority, assertionStatement, assertionPhrase, refIds`.
    - One `<at>-commands.csv` per AT (for example `jaws-commands.csv` and `voiceover_macos-commands.csv`), with columns `testId, command, settings, assertionExceptions`.
    - `scripts.csv` and `references.csv`.
  - **Priority 1 = MUST, 2 = SHOULD, 3 = MAY.** Priority 0 removes an assertion for a specific command.
  - `settings` captures modes such as JAWS virtual cursor versus PC cursor and NVDA browse versus focus mode.
  - Command tokens come from `commands.json` and AT definitions from `support.json`.
- **Can we reuse their plans as a spec? Yes, as the source of truth for *what to assert*.** For each component (combobox, listbox, menu button, menubar, radio group, checkbox, switch, slider, spin button, tabs, disclosure, accordion, dialog, alert, toolbar, tree, grid, link), ARIA-AT lists the AT commands users issue and what must be conveyed: role, name, state, position in set, and so on. We can:
  1. Vendor the CSVs (they are under the W3C Document License; check LICENSE.md before redistributing) and map each `assertionId` to a check in our virtual-SR (L1) and a platform-tree property check (L2).
  2. Use the per-AT command lists to drive real NVDA and VoiceOver nightly (L3).
  3. Report our results in the same MUST/SHOULD/MAY shape, which gives instant credibility.
  - **Caveat.** ARIA-AT assumes browser mode and focus mode semantics (NVDA browse mode over web content). A native app is always in "focus mode", with object navigation. So browse-mode commands (`h`, `Down Arrow` in virtual cursor) map to **object or review navigation** (NVDA `NVDA+Numpad`, VO `VO+Right`). Take the *assertions*; adapt the *commands*.
- **AT Driver.** The W3C AT Driver protocol (https://w3c.github.io/at-driver/) is a WebSocket protocol for driving screen readers, modeled on WebDriver BiDi. It has an NVDA implementation (https://github.com/Prime-Accessibility-Services/nvda-at-automation) and a macOS VoiceOver implementation, and the ARIA-AT app runs them in GitHub Actions through https://github.com/w3c/aria-at-gh-actions-helper. **That repo is the best working reference for running NVDA and VoiceOver on GH-hosted runners.** Read its workflows before writing ours. AT Driver lets you send keystrokes and subscribe to speech output, which suits our nightly L3.

### 1.4 Windows: Accessibility Insights and axe-windows
- **Axe.Windows** (https://github.com/microsoft/axe-windows) is the rules engine behind Accessibility Insights for Windows. It ships a **NuGet API** (`Config.Builder.ForProcessId(pid)` → `ScannerFactory.CreateScanner(config).Scan()`, with results exposing `ErrorCount`) and a **CLI** designed for build pipelines (https://raw.githubusercontent.com/microsoft/axe-windows/main/src/CLI/README.MD). The CLI accepts:
  - `--processId` or `--processName`
  - `--outputDirectory`
  - `--scanId`
  - `--verbosity`
  - `--delayInSeconds` (0–60), useful to scan transient popups such as menus and listboxes
  - `alwayssavetestfile`

  It writes `.a11ytest` files that open in Accessibility Insights. **It runs fine on `windows-latest` against a native window**, because UIA works in the runner's interactive session.
- **How we use it.** For each example app or story, launch the binary, drive it into each state (open popup, error state, disabled), run AxeWindowsCLI with a delay, and fail CI on errors. Axe.Windows rules catch real UIA problems such as missing names, bad control-type and pattern combinations, focusable-but-offscreen elements, missing `IsKeyboardFocusable`, and bounding-rect issues. Run it nightly or on PR for the Windows job.
- **Accessibility Insights for Windows** (https://accessibilityinsights.io/docs/windows/overview/): its manual "FastPass" and "Inspect" modes and its color-contrast checker belong in the manual protocol.

### 1.5 Apple
- **Accessibility Inspector** (Xcode) has a manual inspector and an "Audit" tab. **XCUITest `performAccessibilityAudit()`** (iOS 17 and macOS 14 and later) runs Apple's audit from a UI test. It can target any app by bundle id, so a minimal Xcode UI-test target can launch our bundled egui example and audit it. Configuring that on CI (a signed `.app` bundle) is doable but fiddly, so treat it as nightly.
- **AX API from Rust.** `accessibility-sys` and `objc2-application-services` wrap `AXUIElementCreateApplication(pid)`, `AXUIElementCopyAttributeValue` and related calls. Cross-process AX needs the **Accessibility TCC permission** for the test runner. Guidepup's setup grants this by writing TCC.db; on SIP-enabled hosted runners this mostly works, and the setup action exposes `ignoreTccDb` for when it doesn't.

### 1.6 Android
- Egui on Android renders into a single native surface. There are **no Android Views**, so Espresso view matchers and `AccessibilityChecks.enable()` don't see our widgets the normal way. `accesskit_android` exposes a **virtual view hierarchy** (`AccessibilityNodeProvider`), and these tools *do* see virtual nodes:
  - **UiAutomator** (`adb shell uiautomator dump` or the `androidx.test.uiautomator` APIs): dump the tree, find by text or content-desc, perform clicks and accessibility actions.
  - **Accessibility Test Framework (ATF)** (https://github.com/google/Accessibility-Test-Framework-for-Android): its checks run on an `AccessibilityHierarchy` built from `AccessibilityNodeInfo`, which can come from a `UiAutomation` root. It covers touch target size (48dp), duplicate or missing labels, contrast in screenshots, and clickable spans.
  - **Accessibility Scanner** app: manual, on device.
  - **TalkBack automation**: no robust public driver exists. You can enable TalkBack on an emulator (`adb shell settings put secure enabled_accessibility_services com.google.android.marvin.talkback/...`) and inject gestures, but output capture isn't really possible. TalkBack is **manual**.

### 1.7 Linux
- **AT-SPI2** over D-Bus. `accesskit_unix` uses zbus. Tools:
  - **Accerciser** (manual inspector).
  - **Orca** (screen reader). It is scriptable for testing via its debug logs or speech-dispatcher dummy output, but that's awkward.
  - **pyatspi**.
  - The Rust **`atspi`** crate from the Odilia project (https://github.com/odilia-app/atspi). It is async, zbus-based, and can list applications, walk the tree, read roles, states, names and interfaces, and subscribe to events.
- **CI recipe.** Run `xvfb-run` with `dbus-run-session`, start `at-spi-bus-launcher` / `at-spi2-registryd`, and set the a11y "enabled" flag (`org.a11y.Status IsEnabled = true` or the GNOME `toolkit-accessibility` setting). AccessKit's Unix adapter only activates when the bus reports a11y enabled. Then a Rust test using `atspi` finds our app by name and asserts on the tree. **This is the cheapest L2 to run in CI** because Linux runners are cheap and fast.

### 1.8 Web
- **axe-core** (https://github.com/dequelabs/axe-core) and Playwright with `@axe-core/playwright` are only meaningful if we have a DOM mirror (§0). Without one, axe checks only the page shell: canvas labeling, `lang`, the hidden text agent input. Still worth running as a smoke check.
- **wasm-bindgen-test** (https://rustwasm.github.io/wasm-bindgen/wasm-bindgen-test/index.html): run the *pure-logic* tests (state machines, typeahead, collections, keyboard maps) in headless Chrome, Firefox and Safari (`wasm-pack test --headless --chrome --firefox`). This catches wasm-only issues: `Instant` panics (use `web-time`), float and text-layout differences, and missing `std::thread`.
- Playwright against the eframe web build, for **input fidelity on web**: IME composition, clipboard, touch emulation, and browser key events mapping to egui `Key`s (keyboard layouts, `Dead` keys, AltGr).

---

## 2. Asserting on the platform accessibility tree from Rust (L2)

### 2.1 How AccessKit tests its own adapters (read these)
From the repo tree (https://github.com/AccessKit/accesskit, CI in `.github/workflows/ci.yml`):

- **Windows:** `adapters/windows/src/tests/{mod.rs, simple.rs, subclassed.rs}`. The harness registers a real Win32 window class (`AccessKitTest`), creates an HWND on a thread, wires an `Adapter` into `wndproc` (`WM_GETOBJECT`), then uses **`IUIAutomation` in-process** through the `windows` crate. It gets the element from the HWND and walks with a tree walker. Tests include `has_native_uia`, `navigation` (forward and backward sibling navigation, checking `UIA_ButtonControlTypeId` and the name), and `focus` (`HasKeyboardFocus`, `IsKeyboardFocusable`), with a 5 s timeout and a condvar to wait for the window.
- **macOS:** `adapters/macos/tests/integration/{harness.rs, main.rs, subclassing_adapter.rs, util.rs}`. It uses **`libtest-mimic`** with a custom harness that forces `test_threads = 1` so tests run on the **main thread**, which AppKit requires.
- **iOS:** `adapters/ios/tests/integration/` with `accessibility_tree.rs`, `actions.rs`, `text.rs`, `text_input.rs`, `updates.rs` and others, plus `ios-sim-runner.sh` for the simulator.
- **CI matrix:** `cargo test` on `windows-latest`, `macOS-latest` and `ubuntu-latest`. The Android job just rebuilds `classes.dex` and diffs it. **There are no automated Android a11y tree tests upstream, and no Unix adapter integration tests in the tree.** Those are gaps we'd fill ourselves.

**Takeaway.** Copy these patterns:
- **Windows:** in-process HWND plus IUIAutomation. You can also run cross-process: spawn the example exe and use the `uiautomation` crate (https://crates.io/crates/uiautomation), a friendly wrapper with `UIAutomation::new()`, `create_matcher().name(..).control_type(..)` and pattern access (`UIInvokePattern`, `UISelectionItemPattern`, `UIExpandCollapsePattern`, `UIValuePattern`, `UIRangeValuePattern`, `UITogglePattern`).
- **macOS:** main-thread `libtest-mimic` harness plus AX queries.
- **Linux:** `atspi` crate client plus a spawned app under dbus and xvfb.

### 2.2 Proposed L2 design: one "platform tree" abstraction
Write one internal crate, `*-platform-probe`, with a trait:

```rust
trait PlatformProbe {
    fn find(&self, role: ProbeRole, name: &str) -> Result<ProbeNode>;
    fn focused(&self) -> Result<ProbeNode>;
    fn snapshot(&self, root: &ProbeNode) -> PlatformTreeText; // normalized text
    fn invoke(&self, n: &ProbeNode) -> Result<()>;           // UIA Invoke / AXPress / AT-SPI do_action
    fn set_value(&self, n: &ProbeNode, v: &str) -> Result<()>;
    fn events_since(&mut self, mark: Mark) -> Vec<ProbeEvent>; // focus changed, selection, live region
}
```

It has Windows (UIA), macOS (AX) and Linux (AT-SPI) backends, and later an Android backend (UiAutomator over adb, parsing XML). Each component then gets **one cross-platform L2 test** per key state: "combobox closed / open / option active / option selected". Each test asserts the platform-normalized role, name, states and relations (`aria-controls` → UIA `ControllerFor`, AT-SPI `CONTROLLER_FOR`) plus the **platform events** fired. Missing focus or selection events are the number-one source of "NVDA says nothing" bugs.

Keep per-platform expectations in a table keyed by component and state. AccessKit maps roles differently per OS, for example a switch becomes UIA `Button` with Toggle on Windows but `AXCheckBox` with subrole `AXSwitch` on macOS.

### 2.3 Accessing the AccessKit tree in L1
`egui_kittest` exposes `Harness::root()`, the `kittest::Queryable` methods (`get_by_role`, `get_by_label`, `get_by_role_and_label`, `get_by_value`, `query_all_*`, `get_by(predicate)`), and `Node::accesskit_node()` for the full `accesskit_consumer` node: role, states, actions, `active_descendant`, `controls`, `labelled_by`, `toggled`, `expanded`, `selected`, `position_in_set` and `size_of_set` (https://docs.rs/kittest/latest/kittest/trait.Queryable.html). It also offers `check_accessibility()` and `unnamed_widgets()`, a built-in lint that panics if a visible input lacks a name. We run that automatically on every frame in every test, and extend it with our own lint rules (§2.4).

### 2.4 Our own "axe for AccessKit" lint (L1, every test)
Write rules over `accesskit_consumer::Tree`, run inside the harness after every `run()`:

- Every focusable node has a role and a non-empty name.
- No `Role::GenericContainer` is focusable.
- `active_descendant` points to an existing, visible, non-disabled descendant of a node that `controls`, or owns, the popup.
- Disabled nodes are not focused and not actionable (no `Action::Click` handled).
- `position_in_set` ≤ `size_of_set`, and both are present on option, treeitem, tab and menuitem.
- Bounds are non-empty for focusable nodes, the focused node is inside the visible clip, and the touch target is ≥ 24×24 logical px (WCAG 2.5.8) or ≥ 44/48 when a mobile profile is set.
- Required parent and child role pairs (APG / ARIA "required owned elements": listbox→option, tablist→tab, menu→menuitem*, tree→treeitem, grid→row→gridcell).
- `labelled_by` and `described_by` targets exist.
- Exactly one focused node, and it is in the tree.
- Modal dialog open ⇒ focus is inside it, and the tree outside is hidden or `modal`.
- Live region announcements don't fire every frame (no churn).

The ARIA "required context/owned elements" tables and APG patterns are the specs for this rule list. Axe-core's rule IDs (`aria-required-children`, `aria-valid-attr-value` and so on) are good names to borrow.

---

## 3. Interaction fidelity (L1)

### 3.1 Lessons from the web
- **testing-library `user-event`** (https://testing-library.com/docs/user-event/intro) replaced `fireEvent` because components break on *sequences*, not single events. Its `pointer()` API takes descriptors like `[MouseLeft>]` (press), `[/MouseLeft]` (release) and `{Shift>}` (hold). `keyboard()` handles holds and repeats, `type()` focuses and then types, and every action dispatches the full browser sequence: `pointerover → pointerenter → mouseover → pointermove → pointerdown → mousedown → focus → pointerup → mouseup → click`. It also checks `pointer-events: none` and disabled targets.
- **Ariakit `@ariakit/test`** (https://github.com/ariakit/ariakit/tree/main/packages/ariakit-test) is a lighter, more realistic take with `click`, `press.Tab()`, `press.ArrowDown()`, `type`, `hover` and `select`. It reproduces browser defaults *in the test env*: Tab moves focus by tabbable order, Enter on a button clicks, Space clicks on keyup, typing into inputs fires input events, and every step waits for microtasks and animation frames. Ariakit runs the **same tests in jsdom and real browsers** (Playwright), which is exactly the two-tier idea we want.
- **React Aria** wraps press handling (`usePress`) to normalize pointer, mouse, touch, keyboard *and virtual clicks from screen readers*. Their tests explicitly cover the case where a screen reader fires `click` with no preceding pointer events (detail = 0). Our equivalent is **AccessKit `ActionRequest{action: Click}` with no pointer events**.

### 3.2 Our interaction layer on top of egui_kittest
`egui_kittest::Harness` gives us the following (https://docs.rs/egui_kittest/latest/egui_kittest/struct.Harness.html):
- Keys: `key_press`, `key_down`, `key_up`, `key_press_modifiers`, `key_combination`.
- Pointer: `hover_at`, `drag_at`, `drop_at`, `remove_cursor`.
- Raw input: `event()` and `input_mut()` for any `egui::Event`.
- Frames: `step`, `run`, `run_steps`, `try_run_realtime`.
- Setup: `set_size`, `set_pixels_per_point`.

There is no `type_text`, so we need `Event::Text`.

Build a `user`-style crate (working name `*-test-user`) with **realistic sequences**:

| Helper | Event sequence |
|---|---|
| `user.click(node)` | `PointerMoved(center)` → step → `PointerButton{pressed:true}` → step → `PointerButton{pressed:false}` → run. Assert focus moved on *press* when the component specifies it; React Aria focuses on press, some patterns on release. |
| `user.a11y_click(node)` | AccessKit `ActionRequest{Click, target}` only, with no pointer events. This is the screen reader and voice-control path. **Every clickable test runs both variants** (parametrized). |
| `user.touch_tap(node)` | `Event::Touch{Start/End}` plus egui's synthesized pointer, to check press-and-hold, scroll-vs-tap disambiguation and no hover state. |
| `user.press(Key)` | `Key{pressed:true, repeat:false}` → step → `Key{pressed:false}`. |
| `user.hold(Key, n)` | Key down, n × `repeat:true`, key up. Tests auto-repeat on sliders and listbox. |
| `user.tab()` / `user.shift_tab()` | Real egui focus traversal, not `request_focus`. |
| `user.type_text("ab")` | `Event::Text` per grapheme, plus `Ime` composition variants (`ImeEvent::Enabled/Preedit/Commit`) for CJK. |
| `user.typeahead("ba", delay)` | Text events with simulated time between them. Needs a **controllable clock** in components (inject time via `ctx.input(|i| i.time)` and set `RawInput.time` in tests). |
| `user.drag(node, delta, steps)` | Move/press/move×N/release, used by sliders, splitters and scroll. |
| `user.wheel(delta)` | `MouseWheel` with each unit (Line, Point, Page). |

Rules borrowed from user-event and Ariakit:
1. **Never call component internals to change state in tests.** Only input events and AccessKit actions.
2. **Step frames like a real app.** egui is immediate mode, so many bugs are "state visible one frame late", flicker, or a popup opened but the AccessKit tree not updated until the next frame. Run with `run()` (until settled) by default, and add a **"one-frame mode"** variant that asserts the tree is correct right after `step()` where it matters (focus moves, announcements).
3. **Disabled and hidden targets refuse interaction.** `user.click` on a disabled node should be a no-op, and the test helper should *warn* that you clicked something disabled, as user-event does with `pointer-events: none`.
4. **Time is input.** Typeahead timeouts, long press, tooltip delays and animations all read `RawInput.time` and never `Instant::now()`. That makes them deterministic, and it also makes wasm work.

---

## 4. Property-based, model-based and fuzz testing

Headless components *are* state machines (Zag.js, the engine behind Ark UI, makes this explicit: https://zagjs.com/). The industry-standard approach is model-based testing.

### 4.1 Tools
- **proptest** (https://github.com/proptest-rs/proptest): strategies plus shrinking. Use it for collection logic, for example typeahead matching, selection ranges with Shift+Click, and virtualized-list index math.
- **proptest-state-machine** (https://docs.rs/proptest-state-machine): you define a `ReferenceStateMachine`, a pure model with `init_state`, `transitions`, `apply` and `preconditions`, and a `StateMachineTest` that applies the same transitions to the system under test and checks invariants after each step. `prop_state_machine!` generates the test with a transition-count range, and **shrinking reduces a failing sequence to a minimal repro**. See the Proptest Book chapter "State Machine testing".
- **quickcheck**: simpler, with weaker shrinking. Prefer proptest.
- **cargo-fuzz / libFuzzer** (https://rust-fuzz.github.io/book/cargo-fuzz.html) with **`arbitrary`**-derived `Vec<UserAction>`. You get coverage-guided exploration of event sequences. **bolero** (https://github.com/camshaft/bolero) lets one harness run as proptest in `cargo test` and as libFuzzer or AFL in nightly. It's a good fit.

### 4.2 Applying it to components
Define one action alphabet shared by all components:

```rust
#[derive(Arbitrary, Debug, Clone)]
enum UserAction {
    Key { key: KeySubset, mods: ModsSubset, repeat: bool },
    Text(SmallString),
    ClickItem(u8), A11yClick(u8), A11yFocus(u8), A11ySetValue(f32),
    PointerMove(u8), Wheel(i8), Tab, ShiftTab, Escape,
    AdvanceTime(u16 /*ms*/), Resize(u16, u16),
    MutateItems(ItemsMutation), // insert/remove/disable while open: very bug-rich
    ToggleDisabledRoot, BlurWindow, FocusWindow,
}
```

Run each action through the kittest harness, then check **global invariants** (applied to every component) plus **per-component invariants**:

- **Global:**
  - No panic.
  - At most one focused node.
  - The focused node is enabled and visible.
  - The a11y lint (§2.4) passes.
  - `run()` settles within N steps, so there is no infinite repaint loop.
  - The AccessKit `TreeUpdate` is valid: no dangling ids, and a parent never lists a missing child.
  - No allocation growth across a cycle, if we measure it.
- **Listbox / select / combobox:**
  - The highlighted item is never disabled.
  - The highlighted index is < length after items mutate.
  - `active_descendant` equals the highlighted item's id.
  - Selection ⊆ items.
  - Single-select ⇒ |selection| ≤ 1.
  - Escape closes and restores focus to the trigger.
- **Dialog / popover:**
  - While open and modal, focus ∈ dialog subtree (focus trap).
  - After close, focus == the element that opened it, or the documented fallback if that element was removed.
  - Nested popovers close inner-first.
- **Slider:**
  - min ≤ value ≤ max.
  - value ∈ {min + k·step}.
  - Keyboard Home and End hit the bounds exactly.
  - RTL inverts arrows.
- **Tabs:** exactly one tab selected; the selected tab's panel is visible and `labelled_by` the tab.
- **Menu:** typeahead never lands on a separator or disabled item; submenu open ⇒ parent item `expanded`.

**Model-based** means also writing the *reference model*, a tiny pure Rust struct for the pattern, and asserting that the SUT's observable state (read from the AccessKit tree, not internals) equals the model's after each step. This catches "works but drifts" bugs that invariants miss.

**Bug → corpus.** Every fuzz or proptest failure, once shrunk, becomes a named regression test (`tests/regressions/issue_123_combobox_remove_highlighted.rs`). Also check proptest's `proptest-regressions/` files and the fuzz `corpus/` into git.

---

## 5. Snapshot testing

### 5.1 Accessibility-tree snapshots as text (primary)
Use **insta** (https://insta.rs/) with a stable, human-diffable format. Proposal:

```
window "Story: Combobox"
└─ group
   ├─ label "Fruit" #lbl
   ├─ combobox "Fruit" [focused, expanded, haspopup=listbox] value="Ba" controls=#lb active=#opt2 labelledby=#lbl
   └─ listbox "Fruit" #lb [bounds≈(10,40 200×120)]
      ├─ option "Apple"  #opt1 [1/3]
      ├─ option "Banana" #opt2 [2/3, selected]
      └─ option "Cherry" #opt3 [3/3, disabled]
events: focus→#opt2? no | active_descendant_changed #opt1→#opt2 | live(polite)="2 results"
```

Format rules:
- One node per line, in tree order.
- `role "name"`.
- A stable **symbolic id** (`#opt2`) derived from egui `Id` debug paths or a test-assigned key. **Never raw u64 ids**, because they churn.
- States in a fixed alphabetical order.
- Relations printed as symbolic ids.
- Bounds are **opt-in** and rounded, because they are fragile.
- Omit default-valued properties.
- Prune generic containers that are unnamed and not focusable, as `--compact` does.
- Append the **AccessKit events or diff since the previous snapshot**. With `insta::assert_snapshot!` per state transition, the snapshot file reads like a storyboard.

Also snapshot the **virtual screen reader log** (§1.2) per interaction script:

```
> Tab        "Fruit, combo box, collapsed, editable, blank"
> type "b"   "Banana, 2 of 3"     (live: "2 results available")
> Down       "Cherry, unavailable, 3 of 3"   ← review: should skip?
> Enter      "Fruit, combo box, Banana"
```

These two text snapshot kinds are the library's **real API contract** and review artifact. PR diffs show reviewers exactly what changed for AT users.

### 5.2 Visual snapshots (secondary for headless)
- `egui_kittest` with features `wgpu` and `snapshot`: `harness.snapshot("name")` compares against `tests/snapshots/*.png` using dify. Update with `UPDATE_SNAPSHOTS=true` (or `force`). Thresholds come from `kittest.toml` (`threshold`, `max_failed_pixels`) or `SnapshotOptions`, and there is an `OsThreshold` for per-OS tolerance. `mask()` hides volatile regions. `start_recording` / `finish_recording` (feature `video`) produce MP4s, which are good for CI failure artifacts.
- For a **headless** library, pixels matter less, but the *example styled layer* and the **focus ring** do need visual tests. Cover:
  - The focus-visible indicator showing on keyboard focus only.
  - High-contrast and forced-colors themes.
  - 200% text scale without clipping.
  - RTL mirroring.
- **GPU-less CI.** On Linux, wgpu falls back to Vulkan via **Mesa lavapipe** (`mesa-vulkan-drivers`) or GL via llvmpipe. On Windows, WARP via DX12. On macOS, runners have Metal (Apple Silicon, paravirtualized). egui's own CI generates snapshots on one OS (Linux with lavapipe) and uses higher thresholds elsewhere. Follow that: **make one OS the canonical snapshot platform** and run visual diffs only there, so you don't fight font hinting across three rasterizers.

---

## 6. CI matrix

### 6.1 Runners
- **GitHub-hosted:** `ubuntu-latest` (x64; arm64 runners are also available), `windows-latest` (Server 2022/2025), `macos-latest` (Apple Silicon, macOS 14/15). Linux runners have **KVM enabled**, so the Android emulator runs at full speed with `reactivecircus/android-emulator-runner` (https://github.com/ReactiveCircus/android-emulator-runner).
- **Android build:** `cargo-ndk` or `xbuild`, with egui on `android-activity` (GameActivity / NativeActivity). On the emulator, install the example APK, then run a UiAutomator- or ATF-based instrumented test or adb-driven script that dumps the virtual a11y tree and asserts on it (L2 Android). Use API 30 and 34 images.
- **wasm:** `wasm32-unknown-unknown` build plus `wasm-pack test --headless --chrome --firefox` (Safari via `safaridriver` on macOS runners). Use `getrandom` with the `js`/`wasm_js` feature and `web-time` instead of `std::time`.
- **iOS** (future): AccessKit has an iOS adapter and simulator runner (`ios-sim-runner.sh`). Mirror that if or when egui-iOS matters.

### 6.2 Screen readers on CI
- **NVDA on `windows-latest`:** works via Guidepup's portable NVDA (`@guidepup/setup`) or the AT-Driver NVDA add-on (`nvda-at-automation`), as proven by `w3c/aria-at-gh-actions-helper`.
- **VoiceOver on `macos-latest`:** works via `@guidepup/setup`, which edits TCC.db and enables AppleScript control. The same helper repo shows VoiceOver runs.
- **Orca:** feasible under xvfb plus dbus with speech-dispatcher's dummy module logging. Low priority; the `atspi`-based L2 covers most of it.
- **JAWS:** needs a license and a self-hosted runner. Manual only.
- **Narrator:** no automation API. Manual only.
- **TalkBack:** manual only.

Flakiness strategy: screen reader jobs run **nightly** with up to 2 retries each. Record video (Guidepup's setup `record`, or ffmpeg screen capture) as an artifact, and post results to a dashboard or matrix page rather than gating PRs.

### 6.3 Proposed workflow layout

| Job | Trigger | OS | What |
|---|---|---|---|
| `lint` | PR | ubuntu | fmt, clippy `-D warnings` for all targets incl. `wasm32` and `aarch64-linux-android`, `cargo deny`, `cargo doc -D warnings`, MSRV check |
| `unit+kittest` | PR | ubuntu, windows, macos | `cargo nextest run`: L1 behavior, AccessKit-tree insta snapshots, virtual-SR logs, a11y lint, proptest (default 256 cases) |
| `platform-tree` | PR | ubuntu (xvfb+dbus+atspi), windows (UIA), macos (AX) | L2: launch stories, assert platform tree and events |
| `wasm` | PR | ubuntu | build + `wasm-pack test --headless --chrome --firefox`, size budget on the example `.wasm` |
| `visual` | PR | ubuntu (lavapipe) | kittest wgpu snapshots on the canonical platform; upload diffs on failure |
| `android` | PR (light) / nightly (full) | ubuntu+KVM | build APK; emulator; UiAutomator tree dump asserts; ATF checks |
| `axe-windows` | nightly (or PR on Windows changes) | windows | AxeWindowsCLI per story-state; fail on errors |
| `screen-readers` | nightly | windows (NVDA), macos (VO) | Guidepup / AT-Driver scripts derived from ARIA-AT commands; phrase assertions; video artifacts |
| `fuzz` | nightly (time-boxed 30–60 min per target) | ubuntu | cargo-fuzz / bolero on the per-component action alphabet; new crashes → issues |
| `proptest-deep` | nightly | ubuntu | `PROPTEST_CASES=100000` for state machines |
| `perf` | PR (report) / nightly (gate) | ubuntu | criterion/divan or **iai-callgrind** (instruction counts, stable on CI) for frame cost and TreeUpdate size; memory budget |
| `xcui-audit` | nightly/weekly | macos | XCUITest `performAccessibilityAudit()` on the bundled example (optional) |

Use **cargo-nextest** (https://nexte.st/) for retries (`--retries` on L2 and L3 only), JUnit output and per-test timeouts. L1 must have **zero retries**. A flake in L1 is a bug.

---

## 7. Manual testing protocol

### 7.1 How the big libraries publish AT support
- **React Aria:** documents that components are tested across browsers and screen readers (VoiceOver macOS/iOS, NVDA, JAWS, TalkBack), and each component page lists keyboard interactions and a11y notes (https://react-spectrum.adobe.com/react-aria/accessibility.html). Adobe also wrote up its testing approach on the React Spectrum blog and in its contribution docs.
- **APG:** each pattern example has an "Assistive Technology Support" section that links ARIA-AT reports per AT and browser (https://www.w3.org/WAI/ARIA/apg/). The reports are published at https://aria-at.w3.org/reports.
- **GOV.UK Design System:** the clearest public model. It keeps a list of AT and browser combinations to test against, covering the most-used combinations (JAWS+Chrome/Edge, NVDA+Chrome/Firefox/Edge, VoiceOver+Safari on macOS and iOS, TalkBack+Chrome, Dragon, Windows Magnifier/ZoomText, high contrast). It publishes component-level research and testing notes, and its frontend repo has a documented testing guide (https://design-system.service.gov.uk/accessibility/, https://github.com/alphagov/govuk-frontend/tree/main/docs). It also publishes **known issues** honestly. Copy that.
- **Lesson:** publish a **support matrix per component × AT × platform** with Pass / Partial (with note) / Fail / Not tested and a "last verified" date and version. Make it generated from a data file in the repo (YAML), like ARIA-AT's reports.

### 7.2 Our matrix
Required screen reader and platform combinations:

| Platform | Primary AT | Secondary |
|---|---|---|
| Windows 11 | NVDA (latest + previous) | Narrator, JAWS (when available) |
| macOS (latest) | VoiceOver | Voice Control, Full Keyboard Access |
| Linux (GNOME, Wayland and X11) | Orca | Accerciser inspection |
| Android 13+ | TalkBack | Switch Access, Voice Access |
| Web (if DOM mirror) | NVDA+Firefox/Chrome, VO+Safari | — |

### 7.3 Per-component checklist template (one markdown file per component)
For each component, fill in this checklist. Each row records the expected result, plus actual results per AT.

1. **Discover.** Reach it with Tab. Reach it with SR navigation (NVDA object nav, VO `VO+→`, TalkBack swipe, Orca flat review). Role, name, description and state are announced correctly.
2. **Operate by keyboard.** Every APG keyboard interaction listed for the pattern works: arrows, Home/End, PageUp/PageDown, typeahead, Escape, Enter/Space, and modifiers.
3. **Operate by AT action.** NVDA Enter/Space in focus mode, VO `VO+Space`, TalkBack double-tap, Voice Control "click Banana", Switch Access. This is AccessKit's action path.
4. **State changes are announced.** Expanded and collapsed, selected, checked, value changes, and "n of m". There are no double announcements and no silent changes.
5. **Focus management.** Focus goes to the right place on open, returns on close, never lands on disabled or invisible elements, and the focus indicator is visible.
6. **Live regions.** Results count, errors and toasts are announced once, at the right politeness.
7. **Visual a11y.** Contrast. Forced colors / high contrast (Windows HC themes, macOS Increase Contrast). Focus ring visible in HC. Text scaling to 200% (OS font scale on Android, egui `zoom_factor` / `pixels_per_point` on desktop) without clipping or overlap. Reduced motion (Windows client-area animation setting, macOS Reduce Motion, Android animator duration scale, web `prefers-reduced-motion`) disables non-essential animation.
8. **Touch.** Targets ≥ 44pt (Apple HIG) or 48dp (Material), and at least 24×24 CSS px (WCAG 2.2 SC 2.5.8). Press-cancel by dragging off works. No hover-only affordances.
9. **RTL.** Arrow semantics mirror (slider, tabs, menubar), layout mirrors, and the SR reading order is correct.
10. **Magnification.** Windows Magnifier and macOS Zoom follow focus. This needs correct bounds in the tree, which breaks easily with scroll areas and DPI.
11. **Pointer only.** Mouse with no keyboard, including right-click and context menu where relevant.

Record the AT version, OS build, app commit, tester and date. Store the results in YAML in the repo, and render the matrix page from it.

### 7.4 Cadence
- **Every release:** run the full manual protocol on the primary AT per platform for components changed since the last release.
- **Quarterly:** the full matrix, including secondaries.
- **Recruit real AT users** for usability sessions on new complex components. Every big library cites this as where the remaining issues surface.

---

## 8. Other "battle tested" practices

### 8.1 Shared conformance suite (Base UI `describeConformance` equivalent)
Base UI and MUI run `describeConformance(<Component/>, () => ({ render, refInstanceof, ... }))` on every component. It tests the generic contract: ref forwarding, `className` and `render`-prop merging, prop spreading, and event handler composition (https://github.com/mui/base-ui, `packages/react/test/conformance`).

Our Rust equivalent is a `conformance::check::<C: Component>(factory)` that every component calls. It verifies:
- Accepts a custom `Id` and is stable across frames, including under reordering.
- Exposes a role and name through AccessKit, and `labelled_by` works.
- Respects `disabled`: no actions, no focus, exposed as disabled.
- Respects the user-supplied render/style closure: the headless contract that the user paints and the library never paints unasked. Check this by asserting zero shapes painted when the render closure paints nothing.
- Composes with a parent `enabled(false)` and with `Ui::disable()`.
- Handles both the pointer click and the AccessKit click path (§3.2).
- Works in RTL and at multiple `pixels_per_point` values (1.0, 1.5, 2.0).
- Survives being removed while focused, with focus going to the documented fallback.
- Has no repaint loop when idle: `run()` settles, and **an idle frame requests no repaint**. This is important for battery and CPU, and it's the user's own perf concern.
- Produces no AccessKit tree diff when nothing changed. Unnecessary `TreeUpdate`s make screen readers chatty and cost CPU.
- Holds up across the `Send`/clone/state persistence (`egui::Memory`) contract.

### 8.2 Shared pattern testers, shipped to users
React Aria ships **`@react-aria/test-utils`** with pattern testers (for example a Select tester exposing `open()`, `selectOption()` and `options()`) so *app developers* can test their composed components. Ship a `*-testing` crate with `ComboboxTester`, `MenuTester` and the rest, built on kittest, so the styled (shadcn-like) layer and downstream apps reuse the same realistic interactions and assertions.

### 8.3 Cross-component regression corpus
- A `stories/` crate holds one or more "stories" per component and state. This is our Storybook. The same stories feed L1 snapshots, L2 platform probes, axe-windows, Guidepup scripts, visual snapshots and the manual protocol. **Write each scenario once and consume it everywhere.**
- A `tests/regressions/` directory holds one file per bug, named by issue, minimal and shrunk.
- **Composition stories** cover the cross-component cases that break: a combobox inside a dialog inside a popover, a menu in a scroll area, a tooltip on a disabled button, nested modals, a select inside a table, and a virtualized listbox with 10k items.

### 8.4 Perf tests
Track these:
- Frame time for N components.
- TreeUpdate node count and bytes per frame.
- Allocations per idle frame (`dhat` or a counting allocator; the goal is zero).
- Collection operations (typeahead over 100k items).
- Virtualization keeping the a11y tree bounded. Expose `size_of_set` without materializing every node.

Use `iai-callgrind` for CI-stable instruction-count gating and `criterion` or `divan` for local wall-clock work. Cross-check that AccessKit is only active when an AT connects: AccessKit adapters are lazy, so measure both the "a11y off" and "a11y on" paths.

### 8.5 Spec traceability
Each component doc page links the APG pattern, the ARIA-AT plan and the list of test ids covering each APG keyboard row and ARIA-AT assertion. A small script fails CI if an APG keyboard row has no test, giving coverage by spec rather than by line.

---

## 9. Recommended testing pyramid

```
                 ▲  L4 Manual AT matrix + real-user sessions        (release/quarterly)
                ▲▲  L3 Real screen readers: NVDA & VO via Guidepup/AT-Driver; axe-windows;
               ▲▲▲     XCUITest audit; Android ATF on emulator           (nightly)
             ▲▲▲▲▲  L2 Platform tree probes: UIA / AX / AT-SPI / UiAutomator  (PR, 3 OS)
         ▲▲▲▲▲▲▲▲▲  L1b Model-based proptest + fuzz on event sequences  (PR light, nightly deep)
 ▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲▲  L1a kittest behavior + AccessKit-tree snapshots + virtual-SR logs
                    + a11y lint + conformance suite + pure-logic unit tests (PR, all OS + wasm)
```

### Tooling list

| Need | Tool |
|---|---|
| Headless harness | `egui_kittest` (version locked to egui), `kittest` queries |
| Realistic input | own `*-test-user` crate (pointer, touch, a11y-action, keys with repeat, IME, time) |
| Tree snapshots | `insta` with the custom text format (§5.1) |
| Speech simulation | own `*-virtual-sr` over `accesskit_consumer` |
| A11y lint | own rules over `accesskit_consumer::Tree`, plus kittest `check_accessibility` |
| Model and property tests | `proptest`, `proptest-state-machine`, `bolero` (`arbitrary`) |
| Fuzz | `cargo-fuzz` (libFuzzer) via `bolero`, corpus in git |
| Visual | kittest `wgpu` + `snapshot`, Linux lavapipe as canonical |
| Windows tree | `uiautomation` crate / `windows` IUIAutomation; Axe.Windows CLI; Accessibility Insights (manual) |
| macOS tree | AX via `objc2-application-services` / `accessibility-sys`; libtest-mimic main-thread harness; XCUITest audit; Accessibility Inspector (manual) |
| Linux tree | `atspi` crate, xvfb + dbus + at-spi2; Accerciser (manual) |
| Android | emulator-runner (KVM), UiAutomator dump, ATF checks; TalkBack and Accessibility Scanner (manual) |
| Web | `wasm-bindgen-test` / `wasm-pack test --headless`; Playwright for input; axe-core + virtual-screen-reader only if a DOM mirror exists |
| Screen readers | `@guidepup/guidepup` + `@guidepup/setup`; W3C AT-Driver (`nvda-at-automation`); reference `w3c/aria-at-gh-actions-helper` |
| Spec source | ARIA-AT test plans (CSV), APG patterns, ARIA required-context tables |
| Runner | `cargo-nextest` (retries only for L2/L3, JUnit) |
| Perf | `iai-callgrind` (CI gate), `criterion`/`divan`, `dhat` |

### What runs where

- **Every PR (minutes):** lint, L1a on Linux, Windows and macOS plus the wasm logic tests, L1b with default case counts and replay of the regression corpus, L2 platform probes on all three desktop OSes, visual snapshots on Linux, an Android build plus a light emulator smoke test, and a perf report.
- **Nightly (hours):**
  - Deep proptest and fuzzing.
  - Axe.Windows over every story state.
  - NVDA and VoiceOver scripted runs from ARIA-AT-derived plans, with video.
  - A full Android emulator suite with ATF.
  - XCUITest audit.
  - Perf gating.

  Failures auto-file issues, and any shrunk repro graduates to `tests/regressions/`.
- **Manual (release and quarterly):** the per-component checklist (§7.3) across the matrix (§7.2), forced colors, reduced motion, 200% text, RTL, touch targets, magnifiers, and real-user sessions. Publish the support matrix from YAML.

### Decisions to make early
1. **Web strategy.** Build an AccessKit-to-DOM mirror adapter (which unlocks axe, Playwright and SR on web), or declare web a11y out of scope for v1. Recommendation: out of scope for v1, but keep every test AT-agnostic so the mirror can plug into L2 later.
2. **Time and clock injection** in every component from day one. This is required for deterministic typeahead, tooltip and long-press tests and for fuzzing.
3. **Symbolic, stable ids** for snapshot readability. This is a design decision in the component API: give every part a "part name".
4. **One story corpus feeds all tiers.** Decide the `stories` crate format before writing components.
5. **ARIA-AT as the assertion spec,** with commands adapted from browse mode to native object navigation. Track divergence explicitly.
6. **Canonical visual-snapshot OS** (Linux lavapipe), with other OSes running tree-only tests.
7. **Gate PRs only on deterministic tiers** (L1, L2). L3 informs but never blocks merges, because flaky gates get disabled.

Sources: everything is linked inline. The main references are the AccessKit repo tree and `ci.yml` (adapters/windows/src/tests, adapters/macos/tests/integration), egui accessibility docs, the egui_kittest and kittest docs.rs pages, guidepup/setup-action, guidepup/virtual-screen-reader, the w3c/aria-at wiki "Test-Format-Definition-V2", and the microsoft/axe-windows README and CLI README.
