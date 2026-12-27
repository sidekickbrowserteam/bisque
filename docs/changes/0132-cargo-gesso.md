# 0132: cargo gesso copies the files into an app

- **Date:** 2026-12-27
- **Phase:** 4
- **Status:** done
- **Commits:** see `git log -- docs/changes/0132-*`

## What

The crate `cargo-gesso` with the program of that name: `cargo gesso init`, `add`, `list` and `diff`.

## Why

Gesso is files that belong to the app (#17, `research/07-gesso.md`). Copying them by hand misses what they need, and nobody would know later which of them were changed.

## How

- **The files are in the program** (`include_str!`), so it works without a network, and what is copied is what was tested here.
- **The first line of a copied file has a hash of the rest.** A file whose hash is right was changed by nobody and is updated. Any other is only written over when it is named and `--overwrite` is given.
- **What is only needed is never forced:** `add select --overwrite` leaves a changed `theme.rs` alone, which nearly every app has.
- **First it looks, then it writes.** If one file is in the way, none is written.
- **No list by hand:** what a file needs is read from its `use super::` lines, what it gives from `gesso-ui/src/lib.rs`.
- The ends of lines don't count, since git changes them on Windows.
- No dependencies.

## Tested

CGO1 to CGO6 and six planted bugs. The files are also compiled as a folder of another crate, as an app has them.

## Learned

Nothing.

## Follow-ups

- Before publishing: `include_str!` reaches into the folder of another crate, which a package on crates.io can't. #17.
- The other components, and an example app: #17.

## References

- [FNV hash](http://www.isthe.com/chongo/tech/comp/fnv/), [cargo's own commands](https://doc.rust-lang.org/cargo/reference/external-tools.html#custom-subcommands)
- [shadcn CLI](https://ui.shadcn.com/docs/cli)
