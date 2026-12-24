# 0072: A public repository

- **Date:** 2026-12-24
- **Phase:** 2, tooling
- **Status:** done
- **Commits:** see `git log -- docs/changes/0072-*`

## What

The repository is public: `sidekickbrowserteam/bisque`. The gallery's fonts come with their licenses.

## Why

- The owner decided so on 2026-12-24. Public repositories get GitHub's standard machines without a limit on minutes, with twice the cores, and can require reviews and checks. A team will contribute.

## How

- `Inter-LICENSE.txt` and `GeistMono-LICENSE.txt` beside the fonts, named in `NOTICE`.
- The author's mail address in all commits became GitHub's no-reply address, so every commit got a new hash. Records name no hashes for that reason.
- The first, private repository was put aside, not reused: GitHub keeps serving replaced commits by their hash.

## Tested

- The whole history searched for keys, passwords, personal paths and names before publishing: none.

## Learned

- Records from before today that call the repository private and local (0013, 0071) describe their time.

## Follow-ups

- Never connect a contributor's computer as a runner to a public repository: anyone's pull request could run code there.
- A guide for contributors, issue and pull request forms, required reviews and checks.
