# Bisque: working rules

Headless, accessible egui components. Start with README.md, PLAN.md (decisions in §5 and §9),
SPIKE.md and docs/changes/.

## Build and test
- Always run cargo through the VS environment: `.\vc.cmd cargo t` (tests, `fast` profile),
  `.\vc.cmd cargo clippy --workspace --all-targets --profile fast`,
  `.\vc.cmd cargo run -p bisque-ui --example spike --profile fast`.
- Long runs: redirect to `target\test.log` and read it; a test that hangs usually means a lock re-entry (below).
- **Before every commit:** `.\vc.cmd cargo xtask check` (fmt, clippy with warnings as errors, all
  tests, docs with warnings as errors, and the docs consistency check). It must pass.
- **At the end of every step:** `.\vc.cmd cargo xtask check --full`, which also runs the mutants, in three private copies of the
  workspace at once (`target/mutants/`), so the working tree isn't touched. A test with a time limit
  has a name that starts with `speed_`: the gate runs those alone, and they never judge a planted bug.
- **Planted bugs live in `xtask/mutants.txt`**, never in throwaway scripts. Add the step's plants
  there; `cargo xtask mutants --group G[,G2]` runs those groups (`--jobs N` in N copies at once); a mutant
  first meets the target that caught it last time (`target/mutants-first.txt`), then its whole group; a stale mutant fails the run (and the
  `xtask` unit tests), so update it with the code.
- **On GitHub:** `.github/workflows/check.yml` runs the gate and the planted bugs in the public repository
  `sidekickbrowserteam/bisque`, started by hand (`gh workflow run`). Everything pushed is public: no personal details, paths or keys. Pass that
  account's token per command (`GH_TOKEN`), don't switch accounts. No reports to other projects.
  At the end of every step run all planted bugs there: `gh workflow run check.yml --ref BRANCH -f shards=16` (about 14 minutes).
  Work goes through a branch and a pull request; update the roadmap issue (18) with it.
  One lasting branch, `main`; names and releases are in CONTRIBUTING.md. Builds of the gallery come from `gallery.yml`.
- **L2 platform probe:** `.\vc.cmd cargo run -p bisque-probe --profile fast` opens a window and checks it
  through UI Automation. It writes `target/probe-report.txt`. The agent runs it, at the end of every step
  (the user asked for that on 2026-12-22; it sends no system-wide keys or clicks), with a time limit, and reads the report.

## Documenting every change (required)
- Every phase, and every change to behavior, public API or a PLAN.md decision, gets a record in
  `docs/changes/NNNN-slug.md` using the template in `docs/changes/README.md`
  (What / Why / How / Tested / Learned / Follow-ups / References), written in the same commit.
- Commit messages follow `.gitmessage`: subject `<area>: <what>`, then What, Why, How, Tested, Record.
- Ported tests and logic: add a row to PORTED.md and cite the source test in a comment; keep NOTICE current.

## Battle testing (required, every step)
Unit tests are not enough. Every step also ships, in the same commit:
- **Standards cases**: WCAG 2.2 / APG / React Aria / Radix / Base UI / Floating UI behaviors and
  their ported tests; platform conventions (Windows, macOS, GTK).
- **egui hazards**: several events per frame, repaints without input, stalled frames, multi-pass
  frames, same-label ids, keys the app must still see, layers on top, 2x scale, IME.
- **Stress**: fast repeated input, held keys (auto-repeat), mashing, random storms (no panic,
  nothing stuck, lint clean), time budgets on large inputs.
- **Properties/fuzz** (proptest) for every machine's invariants.
- **Planted bugs**: break the new code on purpose (or stash the fix) and check the new tests fail.
- A row per requirement in `spec/test-matrix.md`, with an ID no other row has (the lint checks it); bugs found are listed in the record.
- New egui tests use `bisque_test::User` (the driver: find by accessible name, every step settled, linted and heard by the virtual screen reader). Assert speech with `u.spoken()` for anything a screen-reader user hears, and keep each component's speech log and tree as snapshots (`assert_snapshot!`, files in `tests/snapshots/`, reviewed like code; accept changes with `BISQUE_UPDATE=1`).
- Keep `spec/standards.md` current: every WCAG/ARIA/APG requirement a component touches gets a row with its status and test ID; mine the reference suites in `../bisque-refs` for cases (React Aria, Radix, Base UI, Floating UI, Ariakit, APG tests).

## Code rules
- `bisque-core` never depends on egui. Machines are sans-IO: events in, effects out, time passed in.
- Never use `Response::clicked()` for activation; use `press::drive` (activation on release, no repeats).
- **egui's context lock is not re-entrant:** don't call `Response`/`Context` methods inside
  `ctx.input/data/memory` closures. Read values first.
- **Anything that writes `expanded` handles Expand and Collapse** (`write_expanded`, `expand_requested`):
  Windows offers no Invoke on it, so a screen reader there has no other way in (0026; lint `expand-action`).
  Read AT requests with `AtActions::read`, never straight from the input: it drops them under a modal.
- Every component writes its full AccessKit semantics and handles AccessKit actions as events.
- **Every frame's tree must be valid, not only the settled one.** Relations (`controls`,
  `active_descendant`, `labelled_by`, `described_by`) point only at nodes in the same frame's tree:
  AccessKit unwraps them, and the app crashes under a screen reader otherwise (0014). Watch egui's
  sizing passes: a new `Area` exposes nothing on its first frame.
- **Positions count from 0, and the set size goes on the container** (`position_in_set` on the item,
  `size_of_set` on the listbox, menu, tab list or radio group). ARIA does both differently; AccessKit's
  adapters add the 1 and read the size from an ancestor (0029). Assert with `bisque_test::set_position`.
- **Focusable things need stable ids.** egui's `id_salt` mixes in a position counter, so ids
  change when something above comes or goes, and focus is dropped. Build controls on
  `control::show` (stable ids, roving scopes, bounds, AT Focus) rather than on `scope_builder`.
- **Write a parent's node before its children** (AccessKit parents a widget to the nearest node
  that already exists) and set bounds on every node you write (egui only does for `widget_info`).
- egui tests query by role and name and call `bisque_test::assert_accessible` after every step.
  Check real keyboard focus with `ctx.memory().focused()`; AccessKit reports the active descendant as focused.

## References
Shallow clones of React Aria, Base UI, Radix, Ariakit, Zag, Floating UI, AccessKit, egui and APG
live in `../bisque-refs/`. Read sources there instead of fetching web pages.
