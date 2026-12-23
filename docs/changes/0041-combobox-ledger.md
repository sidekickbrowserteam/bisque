# 0041: A ledger of reference tests, and popups that don't lose their trigger

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** in progress
- **Commits:** see `git log -- docs/changes/0041-*`

## What

- `spec/ported/combobox.tsv` lists the 1,535 Combobox tests of React Aria, Base UI, Ariakit and Zag, each with a verdict. `cargo xtask check` fails on a missing verdict or a test that doesn't exist, and prints how many are open.
- The 172 of React Aria, React Stately, React Spectrum and Zag are sorted: 84 covered, 41 don't apply, 4 differ, 43 open. The 1,363 of Base UI and Ariakit are not looked at yet.
- Fixed, found that way:
  - Typing in a Combobox scrolls its list back to the top, where the best matches are.
  - An open list, menu, Select, popover or tooltip closes when its trigger is scrolled out of view. Modal dialogs stay.
  - Typing in a field that is out of view brings it back.

## Why

- `PORTED.md` names files, not tests, so nobody could say what was missing.

## How

- egui cuts a response's `interact_rect` to the part in view, so `Overlay::trigger` knows when nothing is left. The new `DismissReason::TriggerHidden` can be vetoed as the others can.
- React Aria closes on any scrolling of the page, Base UI follows the trigger. Bisque follows while the trigger shows and closes after that.
- Focus goes back to the trigger without bringing it into view: the user just scrolled away from it.
- Verdicts were given from the names of the reference tests only, not from their code. A name can mislead: a "test" verdict says that we test the case by that name, not that every assertion is the same.

## Tested

- `tests/combobox_ported.rs` (11), two more in `tests/reveal.rs`; matrix CL1 to CL10. Two of the first ten cases tried failed.
- Planted bugs: group `ledger-combobox`, 7.

## Learned

- Cases without a test of ours by name are worth trying at once: most pass, and those that fail are real.

## Follow-ups

- Sort the Base UI and Ariakit tests, then decide on the open ones: read-only, invalid, loading, a clear button and opening on a click are missing features, not only tests.
- Then Select, Menu, Grid, NumberField and the overlays.

## References

- `spec/coverage-plan.md`; React Aria `useCloseOnScroll.ts`; Zag `e2e/combobox.e2e.ts`.
