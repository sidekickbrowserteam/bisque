# Bisque

Headless, accessibility-first UI components for [egui](https://github.com/emilk/egui), built on [AccessKit](https://github.com/AccessKit/accesskit).
They work like React Aria and Base UI, in Rust, for desktop, Android and web. On the web screen readers get nothing of an egui app by itself; the crate `bisque-web` gives them its elements, checked in Chrome and not yet with a screen reader (docs/changes/0105).

*Bisque* is pottery that has been fired but not glazed: solid and complete, waiting for its look.
The styled layer that goes on top will be called **Gesso**.

**Status:** early work, not published to crates.io; the API still changes. The unstyled components and their tests come first (Phases 1 and 2), then Gesso. Not yet tried with a real screen reader. Plan: PLAN.md; research: research/; keyboard: spec/keyboard.md; tests: spec/test-matrix.md; every change: docs/changes/.

## Working on it

Run cargo inside the MSVC environment (`vc.cmd`):

| Command | What it does |
|---|---|
| `vc cargo t` | All tests (`fast` profile) |
| `vc cargo xtask check` | The local gate: fmt, clippy, tests, docs, docs consistency. Run before every commit |
| `vc cargo xtask check --full` | The gate plus every planted bug in `xtask/mutants.txt` (about an hour) |
| `vc cargo xtask mutants --list` | The planted bugs and whether each still finds its code |
| `vc cargo run -p bisque-probe --profile fast` | The platform probe (UI Automation on Windows, AT-SPI on Linux): opens a window, checks it like a screen reader, writes `target/probe-report.txt` |
| `gallery` | The gallery: every component and its variants side by side, to try by mouse, keyboard and screen reader. Downloads the newest one built from `main`; `gallery --build` builds yours |
| `vc cargo run -p bisque-ui --example spike --profile fast` | The Phase 0 demo |
