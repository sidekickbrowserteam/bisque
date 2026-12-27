# Bisque: plan v0.1 (draft for review)

> Headless, accessibility-first UI components for egui. They work like React Aria and Base UI, in Rust, and run on desktop, Android and the web.
> The styled layer on top comes later, under the name **Gesso**.

Status: **plan v0.1, decisions agreed 2026-12-21 (§9).** Nothing is built yet. Next: Phase 0 spike.
Sources: everything here comes from the five reports in [`research/`](research/). Section references look like *(R1 §2.1)*.

| Report | Covers |
|---|---|
| [R1 `01-react-aria.md`](research/01-react-aria.md) | React Aria / Stately / RAC: press, focus-visible, focus scopes, collections, selection, overlays, announcer, i18n, test inventories |
| [R2 `02-radix-baseui-floating.md`](research/02-radix-baseui-floating.md) | Radix → Base UI lessons, API anatomy, dismiss layers, Floating UI algorithms, Base UI testing |
| [R3 `03-ariakit-zag-apg.md`](research/03-ariakit-zag-apg.md) | Ariakit composite/virtual focus, Zag state machines, **the APG spec tables**, Downshift |
| [R4 `04-egui-accesskit.md`](research/04-egui-accesskit.md) | What egui 0.36–0.38 and AccessKit actually give us, the platform status, upstream PR list |
| [R5 `05-testing.md`](research/05-testing.md) | Test pyramid, virtual screen reader, a11y lint, platform tree probes, CI matrix, manual protocol |
| [R6 `06-web.md`](research/06-web.md) | Bisque in a browser: `egui-web-accesskit`, how others do it, an experiment, a proposal for D7 |
| [R7 `07-gesso.md`](research/07-gesso.md) | The styled layer: what is copied, the theme, how updates reach an app |

---

## 1. What we are building, in one paragraph

Bisque is a set of components (Button, Checkbox, Tabs, Dialog, Menu, Select, Combobox, Slider, …). They handle **all the behavior**: keyboard, pointer, touch, screen-reader actions, focus, the overlay stack, positioning and the accessibility tree. They **draw nothing**. Each component hands the caller its parts, their rectangles and a `State` (hovered, pressed, focus-visible, selected, open, side, …), and the caller paints them in any way. Under that sits a **pure-Rust core with no egui dependency**: state machines and algorithms that are unit-tested, property-tested and fuzzed on their own. The rule we hold ourselves to: **if the AccessKit tree is right and every APG keyboard rule passes, the component is right.** We prove both with automated tests on every PR.

## 2. The ten ideas we take from the web libraries

These are the "secret sauce", and every one of them shows up in the architecture below.

1. **Three layers, and the state layer never touches the platform** *(R1 §1, R3 B.5)*. State, then behavior, then look.
2. **One semantic `press`, not "click"** *(R1 §2.1)*. It comes from mouse, pen, touch, keyboard or a screen reader (virtual). It cancels if released outside the target. A keyboard press activates on key *release* (Enter and Space alike), ignores key repeat, and checkboxes accept only Space.
3. **A global input-modality tracker** (keyboard / pointer / virtual) drives focus-visible. Focus set by the app itself does not change the modality *(R1 §2.3)*. egui 0.38's `focused_via` helps here *(R4 §2)*.
4. **Collections addressed by stable keys, never by index.** Navigation (`KeyboardDelegate`) and selection (`SelectionManager`) are separate pieces *(R1 §2.5–2.6)*. Items are *data passed in* each frame, as in Zag v1 *(R3 B.5.7)*.
5. **One composite-navigation core, two focus modes**: *roving* (real focus moves) and *virtual* (`active_descendant`, focus stays in the input) *(R3 A.2)*. One tab stop per composite; arrow keys move inside it *(R3 C.2)*.
6. **Selection depends on modality.** With touch or a screen reader, "replace" behaves as "toggle", because those users have no modifier keys *(R1 §2.6)*.
7. **One overlay stack.** Only the top layer gets Escape or an outside press, and the outside press is consumed. "Inside" means inside the logical tree, not geometric containment *(R1 §2.7, R2 §4.1)*.
8. **Modal = contain focus + restore focus + hide the rest from AT + block scroll.** Each is a separate primitive. On Android/TalkBack the trap is loosened, because a strict trap loops *(R1 §2.7, §3)*.
9. **Every state change is controllable and comes with a *reason*.** It can be cancelled, as Base UI's `eventDetails.cancel()` does, or rewritten, as Downshift's `stateReducer` does *(R2 §2.3, R3 D.2)*.
10. **Tests are written from the user's side.** Every behavior test runs once per modality (mouse, keyboard, touch, AT action), and shared conformance suites cover every component of a family *(R1 §4, R2 §6, R5 §8)*.

## 3. The facts about our platform (they shape everything)

From R4, read against the egui sources.

| Fact | Consequence |
|---|---|
| `ctx.accesskit_node_builder(id, …)` lets us set **any** AccessKit property | We can express the full ARIA semantics today without upstream changes. Our layer always writes role and states itself. |
| The AccessKit tree is built **only while an AT is connected**, and rebuilt in full every frame | Accessibility costs nothing when off; tests must call `enable_accesskit()`. Keep large lists virtualized. |
| egui maps "selected" to "toggled" | Options and tabs set `selected` themselves. |
| **Focus**: one slot, Tab order = call order, arrow keys move focus *spatially* across the whole window, Escape clears focus, no trap, no restore, losing a widget loses focus | We build **FocusScope / roving / virtual focus / trap / restore** ourselves. Every focused composite sets the `EventFilter` lock every frame. |
| Popups size themselves one frame late, and only flip between preset alignments | We write our **own positioner** (a Floating UI port) and handle first-frame sizing on purpose. |
| egui breaks its API about 5 times a year (0.33 → 0.38 in 14 months) | **The core has zero egui dependency.** `bisque-ui` pins one egui minor and releases in lockstep with it. CI also builds against egui `main` nightly. |
| **0.37 brought most of the a11y work** (roles, popup parenting, invisible nodes hidden, kittest fails a test when an input has no name) | **Target egui 0.38**, not 0.36. The launcher can upgrade separately. |
| **Web**: eframe throws away AccessKit output, and AccessKit has no web adapter | egui on the web is **inaccessible today**. See decision D7. |
| **Android**: the adapter exists but egui-winit doesn't switch it on; it needs GameActivity; crashes have been reported | **Experimental.** We ship a sample app and test TalkBack by hand. |
| `egui_kittest` queries by role and label and clicks by pointer *or* by AT action | That's our "jsdom + Testing Library". It's missing Tab-order, announcement and touch helpers, so we add them. |

**Support matrix we will publish (honest):**

| Platform | Status at v1 |
|---|---|
| Windows (UIA: NVDA, Narrator, JAWS) | Supported, primary dev platform |
| macOS (VoiceOver) | Supported |
| Linux (AT-SPI: Orca) | Supported |
| Android (TalkBack) | Experimental |
| Web / wasm | Depends on D7 |
| iOS | Future |

## 4. Architecture

### 4.1 Crates

A lesson from React Aria: **200+ separately versioned packages was a mistake, so keep it to a few crates** *(R1 §1.2)*. A lesson from the same place: **ship the low-level primitives *and* ready components from day one**, because "hooks only" was too hard for users.

```
bisque/
├─ crates/
│  ├─ bisque-core      # NO egui. State machines + algorithms. Sans-IO.
│  ├─ bisque-ui        # Headless egui layer. Pins egui 0.38. Draws nothing.
│  ├─ bisque-test      # Published test kit: user-event driver, virtual screen reader,
│  │                   #   a11y lint, tree snapshot format, conformance suites, pattern testers
│  ├─ bisque-android   # For Android (D8): keyboard, Back, the bars of the system, TalkBack
│  └─ bisque-web       # For browsers (D7): egui-web-accesskit, and what it leaves out
├─ stories/            # One story corpus feeding every test tier and the demo app
├─ examples/           # desktop, android (GameActivity), web
├─ spec/               # APG tables + our touch/TalkBack spec, one file per pattern
├─ tests/regressions/  # every bug becomes a permanent test here
└─ research/           # the five reports
```

Later: `gesso-ui` (styled, shadcn-like, distributed as copy-in source).

### 4.2 `bisque-core`: what lives in it

Everything that can be expressed without a screen. Modules are organized like Zag's sub-packages *(R3 B.5.8)* and React Stately *(R1 §5.1)*:

| Module | Contents |
|---|---|
| `controllable` | `Controllable<T>`: the controlled/uncontrolled rule. When controlled, the machine *requests* a change and waits for the next props instead of changing the value itself *(R3 B.5.2)*. |
| `change` | `Change<T> { value, reason, cancelled }` + the per-component `reducer` hook *(R2, R3 D.2)* |
| `interactions` | `Press` (pointer type, cancel on exit, Space-on-up), `Hover` (ignore emulated hover after touch), `LongPress` (500 ms), `Move` (keyboard deltas for sliders), `Modality` tracker |
| `collection` | `Key`, `Node`, sections, disabled keys, `Collection` trait (supports virtualization) |
| `navigation` | The composite core: 1D / 2D / tree, wrap, skip-disabled, *disabled-but-focusable*, Home/End/PageUp/PageDown, orientation, **RTL arrow flip** |
| `typeahead` | Separate tiny machine: a 1000 ms buffer, the same letter cycles, locale-aware matching |
| `selection` | `SelectionManager`: none/single/multiple, replace vs toggle (modality-aware), Shift ranges, Ctrl toggles, select-all |
| `focus` | `FocusScopeTree` over ordered ids: contain, restore, auto-focus, next/prev with wrap |
| `layer` | `LayerStack`: top-most only, outside-press rules, branches, modal flag |
| `position` | **Port of Floating UI core**: `compute_position` + middleware `offset → flip → shift → size → arrow → hide` + `detect_overflow` *(R2 §3)* |
| `hover_intent` | Safe-polygon / grace-area geometry for submenus and tooltips *(R2 §3.6, §4.4)* |
| `announce` | Polite/assertive queue: 100 ms delay, 7 s clear *(R1 §2.8)* |
| `i18n` | `Direction`, minimal locale hooks, collator-like matching |
| `time` | `Instant`-free clock: time comes in through events (`Tick(now)`), so everything is deterministic |
| `machines::*` | One per component: `toggle`, `checkbox`, `radio_group`, `switch`, `slider`, `tabs`, `disclosure`, `dialog`, `popover`, `tooltip`, `menu`, `listbox`, `select`, `combobox`, `toast`, `number_field`, `tree`, `grid`, … |

**The machine shape** (Zag's model, made sans-IO, which is the Elm-style "effects as data" approach) *(R3 B.5, Part E)*:

```rust
pub trait Machine {
    type Props;      // config + Controllable<T> values, re-supplied every frame
    type State;      // small enum: Idle, Open, Opening, Closing, …
    type Event;      // SEMANTIC events: Key(ArrowDown), Press(Part, PointerType), Ax(Action), Tick(now)…
    type Effect;     // FocusPart(..), Highlight(key), RequestChange(Change<T>), Announce(..),
                     // WakeAt(now+ms), ScrollIntoView(key), Close(reason)…
    fn send(&mut self, props: &Self::Props, ev: Self::Event) -> Effects<Self::Effect>;
}
```

* No egui, no clocks, no IO, no allocation in the hot path.
* A test sends events and asserts on state and effects; nothing gets rendered.
* Timers are deadlines kept in state. The egui layer sends `Tick(now)` and calls `request_repaint_after`, which fits egui's frame loop exactly.

### 4.3 `bisque-ui`: the headless egui layer

Its five jobs *(R4 §12)*:

1. **Input adapter**: turns `Response` / `InputState` / **AccessKit `ActionRequest`s** (Click, Focus, Expand, Collapse, Increment, Decrement, SetValue, ScrollIntoView, ShowContextMenu) into core events. AT actions are first-class, because without them TalkBack and VoiceOver users can't operate sliders or menus *(R3 C.3)*.
2. **Focus manager** (an `egui::Plugin` + state in `ctx.data`): scopes, trap, restore-to-trigger, roving, virtual focus, the per-frame `EventFilter` lock, and Escape handled top-layer first.
3. **Overlay host**: `Area` + `Order` + our `LayerStack` + our positioner, plus *presence* (mounted vs open, so exits can animate).
4. **A11y writer**: an `A11y` property builder (`.role() .expanded() .controls() .active_descendant() .selected() .live() …`), modeled on Slint's property bag *(R4 §10)*. It does nothing when AccessKit is off.
5. **Parts out**: every part's `Id`, `Rect` and `PartState` go back to the caller, which paints.

**API shape (proposal, to be validated by the spike):** Base UI-style anatomy with explicit parts and a separate Positioner *(R2 §2.1)*, using closures in place of a `render` prop:

```rust
let out = bisque::Combobox::new("fruit", &mut selected)          // Controllable
    .items(&fruits, |f| f.key(), |f| f.label())                    // collection as data
    .on_change(|c| if c.reason == Reason::Typed { /* veto/rewrite */ })
    .show(ui, |cb| {
        cb.input(|ui, s: &InputState| paint_input(ui, s));        // s.focus_visible, s.open, s.invalid…
        cb.trigger(|ui, s| paint_chevron(ui, s));
        cb.popup(|p| {                                             // positioned, layered, dismissable
            p.list(|item, s: &ItemState| paint_row(item, s));      // s.highlighted, s.selected, s.disabled
            p.empty(|ui| ui.label("No results"));
        });
    });
```

## 5. Decisions: please confirm or change

Each decision has the recommended option first.

| # | Decision | Recommendation | Why |
|---|---|---|---|
| **D1** | egui version | **0.38**, pinned per minor, lockstep releases | 0.37 brought most of the a11y fixes *(R4 §0)* |
| **D2** | Crate count | **3 now** (core, ui, test) + web later | React Aria's package-explosion lesson |
| **D3** | Core style | **Sans-IO machines, effects as data** | Testable, fuzzable, egui-proof |
| **D4** | Controlled model | **`Controllable<T>` + `Change{reason}` + reducer** | Combines Zag, Base UI and Downshift |
| **D5** | Focus modes | **Roving by default; virtual only for Combobox-style inputs** | APG + ARIA-AT results; virtual focus must be checked on every adapter |
| **D6** | Tab order | **Call order (egui's model), documented**; scopes add trap and wrap | Fighting egui here costs a lot and gains little |
| **D7** | **Web accessibility** | **Adopt `egui-web-accesskit` (pinned) with a crate of our own, `bisque-web`, that gives it what Bisque's tree says and it leaves out: keys, active descendant, selected, set sizes, live regions. Offer the general fixes upstream if the owner agrees; move to an AccessKit web adapter if there is one. "Supported" only after a person has tried it with NVDA, VoiceOver and TalkBack.** (Decided 2026-12-24, 0100) | An experiment passes all 20 checks this way and 5 without the companion; writing our own DOM would repeat 6,500 lines *(R6)* |
| **D8** | Android | **Experimental tier**: sample GameActivity app, manual TalkBack checks every release | Adapter is not wired by default, and crashes have been reported |
| **D9** | Spec source | **APG tables + ARIA-AT assertions + our own touch/TalkBack spec** in `spec/` | APG says nothing about touch *(R3 Part E.8)* |
| **D10** | License | **MIT OR Apache-2.0**, a `NOTICE` for Adobe-derived code, `PORTED.md` mapping each ported test to its source@sha | React Aria is Apache-2.0; Radix, Base UI, Zag and Ariakit are MIT *(R1 §5.5)* |
| **D11** | Clock | **Injected time everywhere, from day one** | Deterministic typeahead, tooltip and long-press tests and fuzzing *(R5 decision 2)* |
| **D12** | Part naming | **Every part has a stable symbolic name** (`combobox.input`, `combobox.option[apple]`) | Readable tree snapshots and styling hooks for Gesso |
| **D13** | PR gate | **Only deterministic tiers block merges.** Real screen-reader runs report results but don't block | Flaky gates get disabled *(R5 decision 7)* |
| **D14** | Upstream | **Contribute fixes to egui/kittest/AccessKit** (11 candidates in R4 §11), with workarounds in our layer meanwhile | Global spatial-arrow opt-out, focus restore, announce API, … |

## 6. Testing: how "battle tested" is made concrete

### 6.1 The tiers *(R5 §9)*

```
  L4  Manual AT matrix + real users                        release / quarterly
  L3  Real screen readers: NVDA & VoiceOver scripted        nightly (reports, doesn't block)
      (Guidepup / AT-Driver), Axe.Windows, Android ATF
  L2  Platform tree probes: UIA / AX / AT-SPI / UiAutomator every PR, 3 desktop OSes
  L1b Model-based proptest + fuzz over event sequences      PR (light), nightly (deep)
  L1a kittest behavior + AccessKit tree snapshots           every PR, all OS (+ wasm core)
      + virtual-SR logs + a11y lint + conformance suites
  L0  bisque-core unit tests (pure, no egui)                every PR
```

### 6.2 What `bisque-test` provides (and what users get to reuse)

1. **User-event driver**: realistic sequences instead of single events (pointer down → focus → up → click; key repeat; touch; IME), with a fake clock. Every "click" assertion runs **twice**: once with the pointer, once as an AccessKit `Click` *(R3 A.5, R5 §3)*.
2. **Per-modality parametrization**: `#[bisque_test(modalities = [mouse, keyboard, touch, virtual])]` *(R1 §4.2)*.
3. **AccessKit-tree snapshots** in a stable text format via `insta` *(R5 §5.1)*.
4. **Virtual screen reader**: walks the tree and logs what an SR would say ("Fruit, combo box, collapsed, Apple"). The logs are snapshotted, so a wrong announcement is a failing test *(R5 §1.2)*.
5. **A11y lint after every frame** (our axe): every focusable node has a name; `controls` and `active_descendant` targets exist; role parent/child rules hold (listbox contains options); value lies within its range; no focusable node is hidden; Tab order has no dead ends.
6. **Conformance suites** per family (popup, dismiss, focus, list, positioner, form field), run against every component in the family, like Base UI's `describeConformance` *(R2 §6, R5 §8.1)*.
7. **Pattern testers / page objects**: `ComboboxTester::open() .type_text("ap") .highlighted() .select("Apple")`, based on React Aria test-utils and Zag models. **Shipped publicly**, so apps built on Bisque test themselves the same way.
8. **Invariants for proptest/fuzz**, for example: the highlighted item is never disabled (when skip-disabled is on), focus never leaves an open modal, exactly one tab stop per composite, the layer stack is consistent after any event sequence, the positioner never puts the popup outside the boundary when it fits.

### 6.3 Where the test cases come from (traceability)

- **APG keyboard tables** → one test per row, per pattern *(R3 C.1)*.
- **React Aria test files**: the richest ComboBox file has 177 tests; also Button, Checkbox, Slider, Tabs, ListBox, Menu, Select and Dialog, plus the interaction/focus/overlay primitives *(R1 §4.4)*.
- **Base UI / Radix test cases** for Combobox, Select, Menu, Dialog, Popover, Tooltip, Tabs, Slider, Checkbox and ScrollArea *(R2 §7)*.
- **Zag's ~80 e2e scenario files** as a checklist *(R3 B.5.6)*.
- **W3C ARIA-AT test plans** for what each screen reader must announce (MUST/SHOULD/MAY) *(R5 §1.3)*.
- **Screen-reader pitfalls catalogue** → regression tests where a behavior can be modeled *(R1 §3)*.
- `PORTED.md` maps every test to its source and commit so we can re-sync later. `spec/<pattern>.md` lists every requirement next to the tests that cover it.

### 6.4 CI

| When | What |
|---|---|
| Every PR | fmt/clippy · L0+L1a on Win/macOS/Linux · core tests on wasm32 · L1b default cases + regression corpus · L2 tree probes on 3 OSes · Android build · perf report |
| Nightly | Deep proptest + cargo-fuzz · Axe.Windows over every story · NVDA + VoiceOver scripted runs · Android emulator + ATF · build against egui `main` |
| Release | Manual matrix: NVDA, JAWS, Narrator, VoiceOver, Orca, TalkBack × each component checklist; plus high contrast/forced colors, reduced motion, 200% text scale, RTL, touch target size |

## 7. Roadmap

Each phase has an **exit check**. We don't move on until it passes.

### Phase 0: Spike (validate the architecture), ~2 weeks
- Set up the workspace on egui 0.38 and confirm `egui_kittest` works with `enable_accesskit`.
- Build `Controllable`, `Press` + `Modality`, the `navigation` core and the `Machine` trait.
- **Button**, **Checkbox** and **Combobox** (virtual focus, filter, popup), headless, with a throwaway painter.
- Port about 15 React Aria ComboBox tests plus the APG combobox keyboard table.
- Check by hand that **`active_descendant` is announced by NVDA and Narrator on Windows**. This is the biggest technical risk; if it fails, D5 changes.
- **Exit check:** the Combobox API feels good to use in the launcher, the tests are green, and NVDA reads the highlighted option.

### Phase 1: Foundations, ~4–6 weeks
- core: `collection`, `selection`, `typeahead`, `focus`, `layer`, `position` (Floating UI port), `hover_intent`, `announce`, `i18n`.
- ui: focus manager plugin, overlay host + presence, `A11y` builder, AT-action routing, announcer node.
- test: user-event driver, tree snapshot format, virtual SR v1, a11y lint v1, story corpus format, CI on 3 OSes. *(Done in 0012–0013, except the story corpus. "CI" became the local gate `cargo xtask check`, because the repo is private and local; the Windows UIA probe exists, and the Linux and macOS probes come with those platforms.)*
- **Exit check:** each primitive has unit tests, property tests and conformance tests; L2 probes pass on Windows/macOS/Linux.

### Phase 2: Components, in order of difficulty
1. Button, Toggle, Checkbox (incl. indeterminate), Switch, RadioGroup, Link
2. Disclosure, Accordion, Tabs, Toolbar, ButtonGroup, Separator
3. Slider (multi-thumb), NumberField / SpinButton, TextField (password, search, several lines), CodeField, ColorArea, ColorSlider, ColorWheel, ColorField, ColorSwatch, Meter, ProgressBar
4. Dialog, AlertDialog, Popover, Tooltip, Toast (+ announcer)
5. Menu, MenuButton, ContextMenu, Submenus (hover intent), Menubar
6. ListBox, Select, Combobox (full), Autocomplete, SearchList (a command palette)
7. ScrollArea, Tree, Grid/Table (virtualized), TagGroup
8. Calendar (one date, or a range), DateField, DatePicker, DateRangePicker
9. Draggable, DropTarget, Sortable

Each component is **done** when every row for it in [`spec/keyboard.md`](spec/keyboard.md) has a test, its APG table is fully covered, its ported tests are green, the conformance suites pass, the a11y lint is clean, its battle/stress/property tests are in `spec/test-matrix.md`, its tree and SR snapshots are reviewed, and its manual checklist has been run on NVDA + VoiceOver + Narrator.

### Phase 3: Platforms
- Web: evaluate `egui-web-accesskit`, then adopt, contribute or build `bisque-web`. Use Playwright + axe-core + virtual-screen-reader on the mirrored DOM (D7).
- Android: GameActivity sample, TalkBack checklist, IME notes (D8).
- Put the launcher on Bisque for real-world use.

### Phase 4: Gesso
- Styled layer, theme tokens, copy-in CLI (`cargo gesso add combobox`). Decisions and order: `research/07-gesso.md`.

## 8. Risks

| Risk | Mitigation |
|---|---|
| `active_descendant` is not announced reliably on some adapter | Check it in Phase 0. Fallback: roving focus into the list with the input value mirrored |
| egui API churn | Core has no egui dependency; thin adapter; nightly build against egui `main`; lockstep releases |
| Full-tree rebuild is slow in big lists | Virtualize collections and measure node counts. Upstream incremental updates (R4 §11.6) |
| egui's built-in spatial arrow focus fights our composites | Lock filter every frame; upstream an opt-out flag |
| Web stays inaccessible | D7: build or adopt a DOM mirror, and say so honestly in the support matrix until then |
| Android a11y crashes | Experimental tier, sample app, report issues upstream |
| Scope creep (React Aria took a team years) | Strict phase exit checks; components in difficulty order; Gesso only after Phase 2 |
| Tests derived from web libraries assume DOM-only behavior | `spec/` notes every divergence; `PORTED.md` records what was adapted |

## 9. Decided (2026-12-21)

1. **Web:** desktop first. Accessible web is Phase 3 (D7).
2. **License:** MIT OR Apache-2.0 (D10).
3. **Repo:** private until the Phase 0 spike proves the API, then public.
4. **egui:** 0.38 (D1). The launcher stays on 0.36 until it adopts Bisque in Phase 3.
5. **Spike:** Combobox is the main target, with Button and Checkbox alongside for press and focus-visible.

D2–D6 and D8–D14 stand as recommended unless revisited.
