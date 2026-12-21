# 0015: ToggleButton, Switch, RadioGroup, Link (Phase 2, group 1)

- **Date:** 2026-12-21
- **Phase:** 2, group 1 (PLAN.md: "Button, Toggle, Checkbox, Switch, RadioGroup, Link")
- **Status:** done in tests; probe checks P9–P12 need a user run
- **Commits:** see `git log -- docs/changes/0015-*`

## What
Four new components:
- **`ToggleButton`:** a button with a pressed state (`aria-pressed`).
- **`Switch`:** on/off (`role=switch`).
- **`Link`:** Enter-only activation, exposes its URL.
- **`RadioGroup`:** one choice out of `Item`s, with a roving Tab stop.

Supporting changes:
- **`control::show`:** a new internal helper. ToggleButton, Switch, Link and the radios share it: one focusable, pressable region, the press machine, focus holding, and node bounds.
- **`PressConfig::LINK`:** Enter only.
- **`bisque_core::radio`:** the group's keyboard logic as pure functions (`tab_stop`, `on_key`).
- **Virtual screen reader:** a button with a pressed state is now "toggle button", as NVDA says it.
- **Probe:** P9–P12 check the new widgets against real UI Automation. The every-frame probe sequence covers them too.
- **Draft upstream report:** `docs/upstream/accesskit-controls-unwrap.md`, for the AccessKit panic from 0014. It is not filed; that is the user's call.

## Why
These are the first Phase 2 group. They are simple enough to settle the shared patterns every later component uses: the shared control core, a roving Tab stop in egui, and group nodes in the AccessKit tree.

## How
**Roving Tab stop in egui.**
- egui's Tab order is the set of widgets that register interest in focus, and only focusable senses register.
- So only the Tab-stop radio gets `Sense::click()`; the others get `Sense::CLICK`, which is not focusable.
- The stop is the focused radio, else the checked one, else the first enabled one. Since it follows focus, the radio holding focus is always focusable, and egui never drops it.
- Arrows, clicks and a screen reader's Focus action move focus with `request_focus`. egui keeps focus that was requested this frame, and the next frame that radio is the stop.

**Group node first.**
- AccessKit parents a widget to the nearest node that already exists.
- The first attempt wrote the group's node after its radios, so they landed at the root.
- Then an inner scope added a nameless container in between.
- Fix: the group scope senses hover, so it has a node of its own, and its node is written before any radio.

**Bounds.**
- Nodes written directly never got bounds; egui fills them only through `widget_info`.
- Without bounds, kittest can't click a radio. A real screen reader couldn't place it on screen either.
- `control::show` now sets bounds on every node it makes.

**Where the libraries disagree, and our choice:**

| Question | React Aria | Radix | Base UI | APG | Bisque |
|---|---|---|---|---|---|
| Shift+Tab into a group with nothing checked | last radio | first | first | first | **first** |
| RTL swaps Left/Right | horizontal groups only | (roving: yes) | always | — | **always** (simpler; arrows mean the same in any orientation) |
| Enter on a switch | submits the form | toggles | toggles | optional | **toggles** |
| Read-only | focus moves, nothing checks | no read-only | same as RA | — | **as React Aria** |
| Wrap | always | default on | yes | yes | **always** |
| Home/End in a radio group | — | moves focus, no check | — | — | **not handled** (no library tests them) |

## Tested
**Sources.** Cases were collected from APG regression tests, React Aria (RAC, RSP, usePress/useLink), Radix, Base UI and ariakit. Each matrix row names its source.
- RadioGroup: 8 core tests and 33 egui tests (RC1–RC8, RG1–RG33).
- ToggleButton, Switch, Link: 21 tests (TG1–TG17, LK1–LK4).

**Battle and stress tests:**
- 100 arrow presses at once
- 1000 radios
- hiding the group while a radio has focus
- an empty group
- a value that isn't one of the items
- fast clicking
- dragging off before release
- disabling a control mid-press

**Model test.** `random_use_matches_a_model` runs random arrows, Space, clicks and disabling, 12 seeds × 40 steps. It compares the widget against a model written without the core's helpers: value, focus, every radio's checked state, and Tab re-entry.

**Every frame.** Every test drives the widgets through `User`, so every frame of every test is linted (0014). The every-frame probe sequence now includes them too.

**Planted bugs:** group `phase2-toggles`, 15 of 15 caught.
- One was equivalent at first. "Clicking the checked radio reports a change" changed nothing, because a later guard already prevented it.
- The redundant check was removed from the code, and the plant moved to the guard that matters.

**Suite:** `cargo xtask check` passes.

## Learned
- **The roving Tab stop needs no hacks.** Choosing the sense per frame (`Sense::click()` vs `Sense::CLICK`) is enough.
- **Order matters in AccessKit.** A parent's node must exist before its children are laid out. `UiBuilder::accessibility_parent` doesn't help when the parent's node is written later.
- **Write bounds yourself.** egui adds them only through `widget_info`, so every node Bisque writes directly needs its own.

## Follow-ups
- The user runs the probe; P9–P12 are new.
- Move `Button` and `Checkbox` onto `control::show`; they still carry their own copy.
- Next, group 2: Disclosure, Accordion, Tabs, Toolbar, Separator.
- Decide whether to file the AccessKit report (`docs/upstream/accesskit-controls-unwrap.md`).

## References
- APG: radio group, switch, button (toggle), link patterns and their regression tests
- React Aria `useRadioGroup.ts`, `useRadio.ts`, `usePress.ts` (links: Enter only), `useLink`
- Radix `radio-group`, `roving-focus`, `switch`, `toggle`; Base UI `radio-group`, `radio`, `switch`, `toggle`
- accesskit_windows `node.rs`: control types and patterns for Switch, RadioButton and Link
