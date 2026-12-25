# 0099: The platform probe on Linux

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0099-*`

## What

- `bisque-probe` checks its window on Linux too, through AT-SPI, which Orca reads. The checks are those of Windows, one by one: P0 to P36.
- `probe.yml` has a second job, `linux`, on `ubuntu-latest`. Neither is a required check.
- Two new checks on both systems: a SearchList (P35), and a Combobox option wider than its field (P36).
- The report ends with what the platform doesn't show, and which checks had to leave that out. This is seen in the run, not a fixed list: if AccessKit shows it one day, the report says "NEW".

## Why

- Issue 5 and PLAN.md want the platform's own tree checked on three systems. The tests without a window end at AccessKit.
- The probe didn't know the components of 0096 and 0097.

## How

- `run.rs` has what both share: talking to the app, waiting, making a check. `uia.rs` and `at_spi.rs` have the steps. There is no layer over both APIs: the steps differ too much, and each file reads like its platform.
- AccessKit's adapter waits for `org.a11y.Status.IsEnabled`. The probe sets `ScreenReaderEnabled`, as a screen reader does, and at-spi2-core's launcher then sets the other one. The report says whether that worked.
- The tree is read with one call to the app's cache, as libatspi does. Actions, values, texts and rectangles are asked of the element.
- An element has the focus if its state says so and the last `focused` event was about it: a screen reader hears only the event.
- UI Automation focuses an element before it acts on it, AT-SPI doesn't. So the probe calls `GrabFocus` first.
- The machine: Xvfb, openbox, a session bus, Mesa's llvmpipe, all from Ubuntu's archive. A headless Wayland compositor would have needed one that gives the focus to a window by itself.
- Dependencies, only of the probe and only on Linux: `atspi` (Apache-2.0 or MIT) and `zbus` (MIT). AccessKit already brings both, so `Cargo.lock` gains two lines in the probe's list and no package.

## Tested

- On GitHub, 37 of 37 checks on both systems, twice in a row. Before that Linux had 36 of 37 twice, P30 and then P35 failing for the reason below.
- `crates/bisque-probe`: 13 tests on Linux, PRB1 to PRB13; four of them exist only there. 12 planted bugs, group `probe`, all caught on Linux; six are new, two of those can only be caught there.
- Not tested: Wayland; a desktop such as GNOME; what Orca says; the steps of `at_spi.rs` themselves have no planted bugs, as they need the window.

## Learned

- An arrow key in the frame after a widget got the focus moves the focus away, in every component that uses arrows. egui takes a widget's wish to keep its arrows (`Memory::set_focus_lock_filter`) only once it had the focus in the frame before. The probe on the slow Linux machine met this in P35, and most likely in P30; without a window it happens every time, with a Combobox, SearchList, Slider, Tree, ListBox and Select. One frame later all is well. The probe now waits two frames before a key. The components are as they were.
- AccessKit offers one action on AT-SPI, `click`. An Autocomplete has no button, and a tree's node expands by Expand or by key, so a client of AT-SPI can't open them without the keyboard.
- Not in the tree that AT-SPI gets from AccessKit 0.24: expanded and collapsed, `aria-haspopup`, the value of a Select, the level of a tree's node, how a column is sorted, a cell's row and column, that a switch is one, that a progress bar is read-only. The components set it, and the Windows checks see it, except for a cell's row and column, which they don't ask for.
- egui gives the root of its window no name, so the Frame has none.
- The window opens on X11 without the feature `x11` of eframe.

## Follow-ups

- NSAccessibility on macOS.
- To decide: whether Bisque keeps an arrow key from egui in the frame after the focus came (see above). It does: 0103.

## References

- 0013, 0095 (the probe), 0096, 0097; `accesskit_unix` 0.24.2, `accesskit_atspi_common` 0.21.2 (`node.rs`); `atspi-common` 0.13; Core-AAM.
