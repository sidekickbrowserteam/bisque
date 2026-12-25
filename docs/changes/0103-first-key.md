# 0103: The first key after the focus came

- **Date:** 2026-12-25
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0103-*`

## What

- An arrow key or Escape in the first frame after a component got the focus is the component's, as every later one. Before, an arrow moved the focus to a neighbour and Escape dropped it.
- It holds whatever gave the focus: Tab, Shift+Tab, a click, a screen reader, the app, a popup or a dialog that opens or closes.
- Plain egui widgets behave as without Bisque.
- The probe no longer waits two frames before a key. The handle of a Grid's column no longer takes its first keys back by itself (0102).

## Why

- Found by the probe on a slow machine (0099). A person meets it when a frame takes long, or when an assistive technology or a fast typist sends the focus and a key together.

## How

- egui reads the keys before anything is drawn, by the filter of the widget that has the focus. A widget can set that filter (`Memory::set_focus_lock_filter`) only once it has the focus, so egui doesn't know it for the first keys.
- **In one place:** each component says in every pass which keys it wants (`host::keep_keys`, mostly through `press::hold_focus`). The plugin compares that with the focus right after egui has read the keys, before anything is drawn, and puts the direction or the dropped focus right.
- **A component that gets the focus while the pass is drawn** is handled at its end, before egui moves the focus with the arrow.
- **Only what goes wrong is changed.** The keys stay in the input, so the app and the component see them as before. The direction is worked out as in egui's `Focus::begin_pass`; a test compares both on random input.

The other way was that every component takes its keys back when it sees that it is new. That is the same code many times, and too late for Escape.

## Tested

- `tests/first_key.rs`: every component on the bench, each of its Tab stops, seven ways to get the focus, five keys, in the same frame and the two after it. Each must end as if the key had come five frames later: the focus and the whole tree. Matrix: FK1 to FK12.
- 27 planted bugs in `first-key`.
- 2,000 controls with an arrow in every frame must cost less than twice an idle frame and 2 ms.
- Not covered: a real screen reader, real keys on a slow computer.

## Learned

- **The full run of planted bugs showed what the change made unneeded:** two in Grid were no longer caught, as their code did nothing any more, and went with it. Three others (a menu that isn't drawn again when an item gets the focus, a dialog that forgets where the focus was) had been caught only by the keys that egui took, and got tests of their own.
- A first run said that all planted bugs were caught while two tests failed without any. Both expected the wrong thing: a click opens a Select, and egui's slider has two Tab stops.

## Follow-ups

- None known.

## References

- egui 0.38.1, `Focus::begin_pass`; 0099.
