# 0081: "all-green" means every job

- **Date:** 2026-12-24
- **Phase:** 2, tooling
- **Status:** done
- **Commits:** see `git log -- docs/changes/0081-*`

## What

`all-green`, the check a merge needs, looks at each job of the run and passes only if every one succeeded or was left out on purpose.

## Why

- It passed on a run in which a job was cancelled: GitHub found no macOS machine for it and gave up.

## How

- It asked `needs.*.result`, one result for all jobs of a matrix, and that one didn't say "cancelled". Now it asks the API for the jobs.

## Tested

- Its lines, against three finished runs: the one with the cancelled job and one with a planted bug that got away fail, a green one passes. Then in its own pull request.

## Learned

- The pull requests merged before this had no such job: each of their jobs succeeded.

## Follow-ups

- None.
