# 0033: Several clicks or keys in one slow frame

- **Date:** 2026-12-22
- **Phase:** 2, group 7, between steps
- **Status:** done
- **Commits:** see `git log -- docs/changes/0033-*`

## What

- **Combobox, Autocomplete:** every press of a key counts, in the order pressed. Of several equal keys in one frame only the first did.
- **Button:** `ButtonOutput::presses` says how many clicks the frame held (`pressed` stays).
- **Checkbox, ToggleButton, Switch, Disclosure:** flip once per click. Two clicks in one frame flipped them once.
- **Tests:** the older tests about one frame now deliver their input in one frame.
- **Autocomplete:** a test that Escape doesn't submit.
- **Probe:** clears its report when it starts. A run that crashed while opening its window left the last run's 32 passes standing.

## Why

- Writing 0032 showed that `egui_kittest` gives every queued event a frame of its own, so tests named "in one frame" had never tested that. Made honest, two of them failed.
- The full planted-bug run on 0031 caught 433 of 434; nothing noticed when Escape submitted.

## How

- The Combobox walks the frame's events and takes the keys it wants, instead of `consume_key`, which removes every equal press and reports one.
- The press machine already handled each click; only the result kept the last. It now has a count.

## Tested

- `tests/stress.rs` and the list box, radio and slider tests. Matrix: SF1–SF3.
- Planted bugs: group `phase2-slow-frames` (6), and the four other groups touched (70), all caught.
- Probe: 32 of 32, run after the commit. Until then the machine's OpenGL driver (atio6axx.dll, in `ChoosePixelFormat`) had crashed every program that opened an OpenGL window, also the version before this change.

## Follow-ups

- Links, tabs, menu triggers and menu items still act once per frame. A double click in one frame on a menu's trigger opens it instead of opening and closing it.

## References

- `crates/bisque-ui/src/{press,control,combobox}.rs`; `egui_kittest` `Harness::step`.
