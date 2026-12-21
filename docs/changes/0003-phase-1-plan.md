# 0003: Phase 1 (Foundations): scope, order and progress

- **Date:** 2026-12-21
- **Phase:** 1
- **Status:** in progress (this file is the phase's tracker; each step gets its own record)
- **Branch:** `phase-1`

## What
Phase 1 builds the shared pieces every Phase 2 component needs (PLAN.md §7). It is split into
steps that each land with tests, a change record and a commit, so the phase can pause after any one.

| # | Step | Crate | Status | Record |
|---|---|---|---|---|
| 1 | Anchored positioning (Floating UI port), Combobox uses it | core, ui | ✅ | 0004 |
| 2 | Typeahead; selection model (single/multiple, ranges); collection by key with sections | core | ✅ | 0005 |
| 3 | Focus scopes (contain, restore, auto-focus) and the layer stack (Escape and outside-press go to the top layer only) | core | ✅ | 0006 |
| 3a | Battle tests and stress tests for everything so far (test matrix in `spec/test-matrix.md`) | all | ✅ | 0007 |
| 4 | Hover intent (submenus: safe triangle, delays); announcer queue (polite/assertive, clear after) | core | ✅ | 0008 |
| 5 | egui layer: overlay host + presence (mount/unmount with exit animation), focus manager, `A11y` builder, AT-action routing, announcer node | ui | ✅ | 0009 |
| 6 | i18n basics: RTL arrow flip, overridable strings (“No results.”, counts) | core, ui | ✅ | 0010 |
| 7 | Test kit: user-event driver, tree snapshot format (insta), virtual screen reader v1, lint v1 | test | 🔜 | |
| 8 | CI on Windows/macOS/Linux; L2 probes | build | 🔜 | |

**Exit check (PLAN.md):** each primitive has unit tests, property tests and conformance tests; L2
probes pass on all three desktop OSes.

## Why
Doing the core pieces first means every one of them is plain Rust, testable without egui, and
every Phase 2 component reuses them instead of solving positioning, focus or typeahead again.
Ordering: positioning first because the only popup we have (Combobox) used a crude rule; focus and
layers next because menus and dialogs depend on them.

## How
Same rules as Phase 0 (CLAUDE.md): sans-IO machines in core, effects into a caller-owned Vec, the
egui layer only translates; every port names its source in PORTED.md; the reference repos are in
`../bisque-refs`.

## Follow-ups
- Mark each step ✅ here with its record number as it lands.
- Battle tests are part of every step: standards cases, egui hazards, stress and property tests, rows in `spec/test-matrix.md`, and planted-bug checks that the new tests fail without the code.
