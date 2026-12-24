# 0076: The gallery as a download

- **Date:** 2026-12-24
- **Phase:** 2, tooling
- **Status:** done
- **Commits:** see `git log -- docs/changes/0076-*`

## What

- `gallery.yml` builds the gallery for Windows, Linux and macOS. Every merge to `main` replaces the files of the pre-release `gallery-latest`; a tag `v1.2.3` makes a draft release.
- `gallery.cmd` downloads that build and runs it. `--offline` runs the last one, `--build` builds what is checked out.
- One lasting branch, `main`, with named short branches and tags for releases: `CONTRIBUTING.md`.
- `check.yml` can run on macOS, by hand.

## Why

- Local builds took 29 GB and kept the laptop busy. Trying the components needs neither Rust nor a build.

## How

- The job that builds can only read the repository; a second one, on pushes only, may write releases and compiles nothing.
- Checksums lie beside the files. They are not signed, so Windows or macOS may warn when one is downloaded with a browser.
- `.gitattributes` keeps `*.cmd` with Windows line ends: cmd.exe misses labels otherwise.

## Tested

- `gallery.cmd`: without a release (it says so), and offline with and without a downloaded file. The workflow builds in its own pull request; the download is tried after the merge.

## Learned

- macOS had never been tried: everything passed there the first time, but for a planted bug that was stale everywhere.

## Follow-ups

- Sign the files, once there are releases for others.
