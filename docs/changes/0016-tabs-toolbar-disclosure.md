# 0016: Tabs, Toolbar, Disclosure, Accordion, Separator (Phase 2, group 2)

- **Date:** 2026-12-21
- **Phase:** 2, group 2 (PLAN.md: "Disclosure, Accordion, Tabs, Toolbar, Separator")
- **Status:** done in tests; probe checks P13–P16 need a user run
- **Commits:** see `git log -- docs/changes/0016-*`

## What
**Components:**
- **`Tabs`:** roving tab list. Activation is automatic or manual, wrapping is on by default, and Home/End jump. The panel is drawn through `TabsOutput::panel`.
- **`Toolbar`:** one Tab stop for any Bisque controls inside. Re-entry returns to the last focused item. A radio group inside is one item and takes the other axis.
- **`Disclosure`:** a trigger, optionally inside a heading, plus a panel through the returned handle.
- **`Accordion`:** single or multiple, collapsible or not, headers in h3.
- **`Separator`:** exposed or decorative.

**Shared machinery:**
- `bisque_core::roving`: arrows along an orientation, Home/End, wrapping, choosing the Tab stop.
- `bisque_ui::rove` (internal): a per-frame stack of roving scopes. Every control made by `control::show` registers in the scope it sits in.

**Fixes that apply to everything:**
- **Stable control ids.** A control's id came from egui's `id_salt`, which mixes in a position counter. Adding or removing a control above a focused one changed its id, and egui dropped focus. This affected Button, Checkbox, Switch and Link everywhere. Ids now come from the label in the parent scope, and a second control with the same label falls back to a position-based id.
- **Screen reader Focus on roving items.** It now goes through `AtActions`, so it is dropped under a modal.
- **Screen reader Expand/Collapse** opens and closes disclosure and accordion triggers. UIA's ExpandCollapse pattern sends these actions.

**Test kit:** `User::find` and `User::exists` no longer miss a node that labels another node. kittest's label query leaves such nodes out by default.
- So searching for "Details" returned the disclosure's panel, not its trigger.
- It also meant one tabs test passed without testing anything: it clicked the panel instead of the tab.
- `find` now uses `include_labels`, ignores matches nested inside another match (a button's own text), and prefers a clickable node over a focusable panel with the same name.

**Probe:** P13–P16 check Tabs (UIA Tab/TabItem, Select), Toolbar (ToolBar, Invoke), Disclosure (ExpandCollapse) and Separator.

## Why
These are PLAN.md's second group. They are the first components that need focus to rove across controls the caller lays out, which egui has no notion of.

## How
**Roving scopes.**
- egui puts a widget in the Tab order only when it's created with a focusable sense, and a control's id isn't known before then.
- So a scope picks its Tab stop by position, from the previous frame's items: the focused one, else the scope's preference (the selected tab, or the toolbar's last focused item), else the first enabled one. On the first frame, the first enabled item takes it.
- Keys are handled at the end of the scope, against this frame's items.
- If items shift under the focused one, egui drops its focus because the widget was created non-focusable. The scope gives focus back in the same frame, but only when nothing else has it, so a click elsewhere still wins. The tabs model test caught a first version that stole focus back from a click.

**Composites.** A radio group in a scope registers once, under its own Tab stop. It suspends the scope for its radios and takes the scope's other axis.

**Panels exist only while open.** `controls` is written by the panel call itself, so the relation can't point at nothing (0014).

**Where the libraries disagree, and our choice:**

| Question | Choice | Following | Instead of |
|---|---|---|---|
| Accordion arrow keys | **none** | APG (removed them), Base UI (deprecated), React Aria | Radix |
| `aria-controls` on a closed disclosure | **only while open** (panel unmounted) | Radix, Base UI | React Aria, APG (always) |
| Tabs activation default | **automatic** | APG, Radix, React Aria, ariakit | Base UI (manual) |
| Disabled tabs and toolbar items | **skipped** | Radix, React Aria, S1 | Base UI, ariakit (focusable) |
| Vertical tabs and Left/Right | **ignored** | Base UI, Radix | RAC (accepts them) |
| Tabs, all disabled | **Tab goes to the panel** | RAC, S1 | Base UI (selects nothing) |
| Toolbar wrapping | **wraps** | APG, Radix, Base UI, ariakit | React Aria |
| Single accordion, collapsible by default | **yes** | React Aria | Radix (no) |
| Separator `aria-orientation` | **only when vertical** | React Aria, Radix | Base UI, ariakit (always) |
| Tab panel focusable | **yes by default; can be turned off** | APG, Radix | S1 (auto-detects, which egui can't) |
| Delete to close a tab | **not implemented** | — | (no library implements it) |

**Separator and kittest.**
- AccessKit has one role, `Splitter`, for both a static separator and a resize handle.
- egui and kittest treat it as an input that needs a name.
- A static separator is marked read-only: it can't be operated, which takes it out of that check.

## Tested
**New tests:** 6 core roving, 31 tabs, 19 toolbar, 21 disclosure/accordion/separator, 3 stable ids, and 1 every-frame test for all group-2 widgets (also with an invalid value set from outside).
- Model tests: tabs, 10 seeds × 40 random steps.
- Ported sources: APG, React Aria (RAC, S1), Radix, Base UI, ariakit. Each row in `spec/test-matrix.md` names its source.

**Planted bugs:**
- `phase2-structure`: 22 of 22 caught
- `control`: 4 of 4 caught. "Activation doesn't mark the response changed" was missed at first; a test for `response.changed()` was added.
- The test-kit driver plants were updated for the new `find`: 7 of 7 caught.

**Suite:** `cargo xtask check` passes.

**Full planted-bug run** (all 109, after the commit): 107 caught. The two misses were in the
plants, not the widgets, and are fixed in a follow-up commit:
- `sr: states before the role` no longer compiled: group 1 changed that code (toggle buttons).
  Retargeted; caught by 11 tests.
- `radio: a screen reader can't focus a radio that isn't the Tab stop` wasn't caught because the
  radio's own Focus handling had become dead code: the control core now does it for every
  control. The duplicate is removed; the core's plant (`control: a screen reader can't focus a
  roving item`) covers it.

## Learned
- **egui's `id_salt` ids depend on position.** Any control whose id must survive layout changes, which means anything focusable, needs an explicit, stable id.
- **kittest's label query hides labelling nodes on purpose** (for label/input pairs). For controls that label regions, ask for `include_labels`.
- **The model tests were the most valuable here.** They found the focus-stealing restore and the selection that didn't follow End; no hand-written case found either.

## Follow-ups
- The user runs the probe; P13–P16 are new.
- Plain egui widgets inside a Toolbar stay in the Tab order. A wrapper that registers any egui `Response` as a toolbar item could come later.
- `Tabs` cannot yet tell whether the panel holds anything focusable; S1 decides that automatically.
- Next, group 3: Slider (multi-thumb), NumberField, Meter, ProgressBar.

## References
- APG tabs (automatic, manual), toolbar, disclosure, accordion and their regression tests; aria-practices PR 3434 (accordion arrow keys removed)
- React Aria `useTabList`, `useToolbar`, `useDisclosure`; Radix `roving-focus`, `tabs`, `accordion`, `collapsible`, `toolbar`, `separator`; Base UI `tabs`, `toolbar`, `accordion`, `collapsible`, `separator`; ariakit `tab`, `toolbar`
- egui `Ui::new_child` (ids: `scope_id.with(salt).with(next_auto_id_salt)`); kittest `By::include_labels`
- accesskit_windows `node.rs`: Tab/TabItem, ToolBar, ExpandCollapse (`set_expanded`), SelectionItem (`set_selected` sends Click)
