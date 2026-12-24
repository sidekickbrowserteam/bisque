# 0071: The checks on GitHub's machines

- **Date:** 2026-12-24
- **Phase:** 2, tooling
- **Status:** done
- **Commits:** see `git log -- docs/changes/0071-*`

## What

`.github/workflows/check.yml` runs `cargo xtask check` and the planted bugs on GitHub's machines, in a private repository. It starts by hand only.

## Why

- All planted bugs at once keep a laptop busy for hours. The user decided on 2026-12-24 to use a private repository for this; before that the project had no GitHub at all.

## How

- The gate runs with no bug planted, on one commit or on several side by side. Only if it passes, the planted bugs are split over up to 16 machines with the existing `--shard I/N`: a test that fails there by itself would make every bug look caught.
- By hand only, because a private repository has a limited monthly allowance. Linux by default: it costs less than Windows.
- The two actions used are GitHub's own, pinned by commit. The job may only read the repository.
- The laptop stays the place for daily checks, speed limits and `bisque-probe`, which needs a screen.

## Tested

- Read as YAML and its commands run locally. Its first run on GitHub follows the push.

## Learned

- Runs on the laptop that seemed slow (Grid 46 minutes, NumberField 30) had been asleep: Windows sleeps after three idle minutes. Awake, a planted bug takes 3 to 10 seconds.
- Step 0061 had dropped the heading of the group `control`; its four planted bugs ran, and were caught, with `phase2-toggles`. It is back.
- On Linux, eframe needs `libwayland-dev` to build.

## Follow-ups

- Tests with a time limit may fail on a slow shared machine and make a planted bug look caught.
- `target/mutants-first.txt` (which test caught a bug last time) isn't there, so each bug builds its whole group.
- Merging the 70 or so test programs into fewer would save linking; to be measured.
