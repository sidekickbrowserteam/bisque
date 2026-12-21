# 0013: The local gate (`cargo xtask`) and the Windows UI Automation probe

- **Date:** 2026-12-21
- **Phase:** 1, step 8 (the last foundations step)
- **Status:** done. The gate and the mutants are run; the probe needs the user to run it once (see Follow-ups).
- **Commits:** `style: rustfmt…` (formatting only), then this one

## What
- **`cargo xtask check`:** a Rust workspace tool that replaces hosted CI, since the repo stays private and local. It runs, in order:
  - `cargo fmt --check`
  - clippy with warnings as errors
  - every test
  - `cargo doc` with warnings as errors
  - a docs consistency check: every test named in `spec/test-matrix.md` and `spec/standards.md` exists; every change record has What, Why, How and Follow-ups (and Tested from 0004 on); record numbers have no gaps

  It continues past a failure and prints a table with the time of each part. `--full` adds the mutants.
- **`cargo xtask mutants`:** the planted bugs, previously five throwaway Python scripts in `target/`, are now one reviewed data file, `xtask/mutants.txt`. It has 60 mutants in 5 groups: overlay, locale, hardening, test kit, and the gate itself.
  - Each group names its test command.
  - A mutant must make at least one test fail. One that can't find its code is reported as stale; one that no longer compiles is reported too.
  - Code is matched ignoring whitespace, so formatting doesn't make mutants stale.
  - A unit test checks on every `cargo test` that every mutant still finds its code exactly once, so the list can't rot between full runs.
  - Options: `--group`, `--name`, `--list`.
- **`bisque-probe`, the L2 platform probe:** a window with the fixture (buttons, checkbox, combobox, dialog, alert dialog, live regions). A second thread connects to it as a UI Automation client, the way NVDA and Narrator do, and checks rows P0–P8 (`spec/test-matrix.md`):
  - control types and ARIA roles
  - Toggle, ExpandCollapse and Invoke driving the widgets
  - list positions and disabled items
  - LiveSetting
  - IsDialog, IsModal and FullDescription
  - focus moving in and back
  - a page button under the modal ignoring Invoke

  It writes `target/probe-report.txt`, closes itself, and exits 1 on any failure. `--manual` only shows the fixture, for trying it by hand with a screen reader.
- **rustfmt:** `rustfmt.toml` (width 160, small heuristics Max) matches the house style. The one formatting pass is a separate commit.

## Why
- **The PLAN's "CI on 3 OSes" doesn't fit a private, local repo.** A local gate run before every commit gives the same guarantee without a server, and stays Rust-only per the project rules.
- **Planted bugs kept as throwaway scripts got lost.** Two of the lists were overwritten during the 0011 and 0012 re-runs and had to be rebuilt from history. As data in the repo, they are reviewed, versioned, and checked for staleness.
- **The L1 tests stop at AccessKit's tree.** What NVDA actually reads is UI Automation, produced by `accesskit_windows`. A wrong mapping there, or a missing pattern (Toggle, ExpandCollapse), would pass every kittest test.

## How
- **xtask:** the usual `cargo xtask` pattern, a workspace crate plus an alias in `.cargo/config.toml`. Cargo runs as child processes, inheriting the `vc.cmd` environment. A `Restore` guard writes the original source back when it is dropped, so a panic during a run can't leave a mutant planted.
- **Whitespace-insensitive matching:** both texts are stripped of whitespace, with an index map back to the source, so the replacement lands on the exact original span.
- **Docs check:** it collects every `fn name` in the workspace. Backticked tokens in the specs that look like test names (lower snake case with two or more underscores) must match one, as a prefix when they end in `…`.
- **The probe:**
  - It uses the `windows` 0.62 crate, already in the lockfile through `accesskit_windows`; only extra features of the same version are added.
  - The client runs on its own MTA thread. Calling UI Automation from the UI thread of the same process would deadlock.
  - Each expectation is polled for up to 3 seconds while requesting repaints, since AccessKit tree updates come with frames.
  - The probe's unsafe COM code stays in this dev-only crate; the library crates still `forbid(unsafe_code)`.

## Tested
- **xtask unit tests:** 7, covering matching, stale and ambiguous mutants, the file format, the real file, test-name extraction and resolution, and record sections.
- **The first run of `check` found real problems:**
  - the new files weren't formatted
  - two broken doc links (an ambiguous `lint` link in `bisque-test`, a link to the private `Host` in `bisque-ui`)
  - a matrix row naming a snapshot instead of its test
- **After the fixes:** `check` passes (fmt, clippy, tests, docs, consistency).
- **Mutants:** `cargo xtask mutants` caught all 60, in 74 minutes. The source tree was restored cleanly after every plant.
- **The probe:** builds; not yet run (it opens a window, so the user runs it).

## Learned
- `TryFrom<&VARIANT> for BSTR` in `windows` 0.62 needs the `Win32_System_Com_StructuredStorage` feature.
- `accesskit_windows` maps dialogs to UIA `Window` with `IsDialog` and `WindowPattern.IsModal`, as Chromium does, and alert dialogs to `Window` with ARIA role `alertdialog`. Descriptions go to `FullDescription`, which NVDA reads after the name.
- rustfmt's defaults would have rewritten 677 places. Width 160 with small heuristics Max rewrote 101: almost all the existing style is that config.

## Follow-ups
- **The user runs the probe once:** `vc cargo run -p bisque-probe --profile fast`. Don't touch the mouse or keyboard for the few seconds it shows, then share `target/probe-report.txt`. Any failure becomes a test or a fix.
- AT-SPI (Linux) and NSAccessibility (macOS) probes, when those platforms are worked on.
- Mutants for steps 1–4 were never kept; add them as those areas are touched.
- Phase 1's exit check: each primitive has unit, property and conformance tests (done, except the conformance-suite *format*, which comes with the first Phase 2 family), and the L2 probes pass (pending the run above).

## References
- PLAN.md §6.1 (test levels), §6.2; research/05-testing.md §1.4, §2 (platform probes)
- `bisque-refs/accesskit/platforms/windows/src/node.rs`: the UIA property and pattern mapping
- Core Accessibility API Mappings 1.2 (Core-AAM): role and state to UIA
- The `cargo xtask` convention: https://github.com/matklad/cargo-xtask
