# 0029: Screen readers on Windows heard "2 of 0" (the probe's second finding)

- **Date:** 2026-12-22
- **Phase:** 2, group 6, between Select and the full Combobox
- **Status:** fixed; the probe passes 29 of 29
- **Commits:** see `git log -- docs/changes/0029-*`

## What
**The bug:** options, radios, tabs and menu items told Windows the wrong place in their set: the first of four options was "2 of 0". Affected: Combobox, ListBox, Select, menus, RadioGroup, Tabs.

**The fix:**
- Items write `position_in_set` from 0; the container writes `size_of_set`.
- `A11y::position(position, of)` is now `A11y::position(position)` (from 1, as ARIA) for the item, and `A11y::set_size(items)` for the container.
- **Test kit:** new `set_position(node)`, used by the tree dump, the virtual screen reader and the lint. The lint reports a position whose container has no size.

**The probe**, which had to be repaired first:
- Its window shows progress, and each result is printed and saved as it comes. A window that closes early exits with 3.
- P7 pressed the Button named "Close", and the title bar has one too. Lookups now skip the title bar.
- P3 counts only the combobox's own options. P6 also checks that the dialog is still open. P18 gives the field a first value.

**The mutant runner:** a run that was cut short is `NOT RUN` and stops there, never `NOT CAUGHT`.

## Why
- AccessKit differs from ARIA here, and documents it: `aria-setsize` is on each item, `size_of_set` on the container; `aria-posinset` is from 1, `position_in_set` from 0. The Windows and AT-SPI adapters add the 1 and look for the size on an ancestor.
- Bisque's tests, lint and virtual screen reader read the raw properties with ARIA's meaning, so code and tests agreed with each other and were both wrong.
- The full mutant run on `36eede2` was cut off with its session and then listed every remaining mutant as `NOT CAUGHT (0 s)`.

## How
- `set_position` walks up from the item's parent to the first node with a set size, as `size_of_set_from_container` does in `accesskit_consumer`.
- A menu writes its size after its items were laid out, so it is this frame's count. It was last frame's before.
- `find_now` in the probe takes the first match whose parent in UI Automation's raw view isn't a TitleBar.
- `judge` in the runner says "not caught" only for a successful run with test results. A killed compiler also prints "could not compile", but without "due to N previous errors".

## Tested
- **Reproduced first:** P3, P11, P13, P22 and P27 failed with "2 of 0" and the like. They pass after the fix, and so does the rest: 29 of 29.
- `accesskit_positions_count_from_zero_and_the_container_has_the_size`, `a_run_cut_short_is_not_a_missed_mutant`; the position tests of the components now use `set_position`.
- Planted bugs: group `set-position` (16), and one in `xtask`.
- Not covered: how NVDA and Narrator word it (the user).

## Learned
- A test that reads a property back with the writer's own assumption proves nothing about the reader. The test kit now reads as the adapter does.
- The user asked the agent to run the probe. It belongs at the end of every step.

## Follow-ups
- An empty NumberField offers no RangeValue on Windows (AccessKit ties the pattern to a value), so a screen reader can't set its first number that way. Its buttons work.
- The user: an NVDA/Narrator pass on the gallery's Menus, List box and Select pages.

## References
- `accesskit-0.25.2/src/lib.rs` (`SizeOfSet`, `PositionInSet`); `accesskit_consumer-0.39.3/src/node.rs` (`size_of_set_from_container`); `accesskit_windows-0.35.3/src/node.rs` (`position_in_set`, `is_range_value_pattern_supported`)
- 0013 (the probe and the runner), 0014 (the probe's first finding)
