# Bisque: working rules

Headless, accessible egui components. Start with README.md, PLAN.md (decisions in §5 and §9),
SPIKE.md and docs/changes/.

## Build and test
- **Every check runs on GitHub** (the user, 2026-12-24): tests, lints, planted bugs, the probe, builds of the gallery. On the
  user's computer only when they say so explicitly. Agents too: they write and commit, the checks run on the pushed branch.
- **A pull request** gets the gate (fmt, clippy and docs with warnings as errors, all tests, the docs consistency check) and the
  planted bugs its changes can affect. It must be green before the merge. For a branch without one: `gh workflow run check.yml --ref BRANCH`.
- **At the end of every step** also run, on its branch: all planted bugs, `gh workflow run check.yml --ref BRANCH -f gate=false -f shards=12`
  (about 14 minutes), and the gate on Windows, `-f mutants=false -f runner=windows-latest`.
- **L2 platform probe:** opens a window and checks it through UI Automation, on GitHub (`probe.yml`): on every push to `main` and on
  pull requests that change the probe; for another branch, `gh workflow run probe.yml --ref BRANCH`. Read its report. "NOT CHECKED" is
  no pass: run it again. On a person's computer it takes the focus.
- **GitHub:** the repository `sidekickbrowserteam/bisque` is public, and so is everything pushed: no personal details, paths or keys.
  Pass that account's token per command (`GH_TOKEN`), don't switch accounts. No reports to other projects.
  Work goes through a branch and a pull request; update the roadmap issue (18) with it.
  One lasting branch, `main`; a pull request is squashed into one commit. Releases, and fixes for older ones, go as in CONTRIBUTING.md;
  what an app notices gets a line in CHANGELOG.md. Builds of the gallery come from `gallery.yml`. Pictures of its pages come from `pictures.yml`:
  the summary of its run lists what differs from `main`; look at each of those (artifact `changed`) before the merge.
  A new component gets a page in the gallery: the visual rules (`crates/bisque-gallery/tests/visual.rs`) and the pictures find its popups there.
- **Planted bugs live in `xtask/mutants.txt`**, never in throwaway scripts. Add the step's plants there. A mutant first meets the
  target named in `xtask/mutants-first.txt`, then its whole group; a stale one fails the run, so update it with the code.
- A test with a time limit has a name that starts with `speed_`: the gate runs those alone, and they never judge a planted bug.
- **When the user asks for a run on their computer:** cargo goes through the VS environment: `.\vc.cmd cargo t` (tests, `fast` profile),
  `.\vc.cmd cargo xtask check` (the gate), `cargo xtask mutants --group G[,G2]`. Redirect long runs to `target\test.log`.
- A test that hangs usually means a lock re-entry (below).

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
