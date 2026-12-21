# 0014: A valid tree on every frame (the probe's first finding)

- **Date:** 2026-12-21
- **Phase:** 1, after step 8
- **Status:** fixed; the probe needs a re-run to confirm
- **Commits:** see `git log -- docs/changes/0014-*`

## What
The first run of `bisque-probe` crashed before any check ran:

```
thread 'main' panicked at accesskit_consumer-0.39.3/src/node.rs:999:85:
called `Option::unwrap()` on a `None` value
```

**The bug:**
- AccessKit's `NodeRef::controls()` unwraps every target. On Windows, the UI Automation adapter calls it, and so does our lint.
- On the frame the Combobox opens, the input and its suggestions button said they `controls` the listbox. The listbox node wasn't in that frame's tree: a new egui `Area` spends its first frame on an invisible sizing pass, and egui exposes nothing from it.
- One frame later the tree was complete again. Every kittest test linted only settled frames, so none of them saw the broken one.

For a real user this is a crash of the app the moment a screen reader is running and a combobox opens.

**The fix:**
- **Combobox:** `controls` and `active_descendant` point at the list only when the list node is in this frame's tree (`!ui.is_sizing_pass() && ui.is_visible()` inside its `Area`). They appear one frame later, and nothing is lost.
- **Lint:** relations (`controls`, `labelled_by`, `described_by`) are checked against the set of node ids, never through AccessKit's panicking accessor. A broken tree is reported, not crashed on.
- **Driver:** `User::settle` lints and listens after every frame, not only the settled one. It uses kittest's own idle rule (no immediate repaint, no extra pass) and stops at `User::MAX_FRAMES` (8).
- **New tests:** `bisque-ui/tests/every_frame.rs` steps the probe's sequence, and every way to open and close the combobox, one frame at a time, linting each frame.

## Why
The tree a screen reader receives is every frame's tree, not the settled one. AccessKit trusts it enough to unwrap, so an invalid in-between frame isn't a cosmetic problem: it crashes the app.

## How
- `listbox_exposed` is set inside the popup `Area` closure, from egui's own sizing-pass and visibility state, in the same frame. A one-frame delay based on the previous frame would also work, but would be later than needed.
- The lint collects all node ids once per check, hidden nodes included, since relations may point at hidden nodes.

## Tested
- **Reproduced first:** two of the new every-frame tests failed with exactly the dangling `controls` from the probe. They pass after the fix.
- **Planted bugs** (group `every-frame` in `xtask/mutants.txt`): 5, all caught.
  - The combobox regressions are now caught by five tests, including the screen-reader storm through the per-frame driver.
  - "The driver lints only the settled frame" needed a test of its own (`the_driver_lints_frames_in_between_too`): a scene broken for exactly one frame.
- **The mutants runner** now passes `--no-fail-fast`. Before, cargo stopped at the first failing test binary and the report undercounted which tests caught a plant.
- **Suite:** 497 tests pass; `cargo xtask check` passes.

## Learned
- **AccessKit unwraps relations.** Every relation Bisque writes must point at a node in the *same* frame's tree. This is now a rule in CLAUDE.md, and both the lint and the driver enforce it on every frame.
- **The probe found in seconds what nearly 500 tests missed.** The platform layer is worth running at each step's end.

## Follow-ups
- Re-run the probe: `vc cargo run -p bisque-probe --profile fast`.
- Consider reporting upstream that `accesskit_consumer::NodeRef::controls()` panics on a missing target (it could filter like `active_descendant` does). This is a public issue, so ask the user first.
- The older battle tests call `run()` and lint at the end. Moving them onto `User` gives them per-frame linting for free.

## References
- `accesskit_consumer-0.39.3/src/node.rs:993` (`controls`) vs `:1002` (`active_descendant`, which filters instead)
- egui `Ui::is_sizing_pass`; 0011 (the first sizing-pass finding)
