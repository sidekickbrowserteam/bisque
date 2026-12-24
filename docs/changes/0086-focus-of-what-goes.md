# 0086: Focus of what goes, and chips in place

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0086-*`

## What

Four small bugs left open in 0083 to 0085:

- A control that goes from a toolbar while its menu or list is open leaves the focus to the next one, or the one before. It went nowhere.
- When the focused control in a modal dialog goes or is disabled, the dialog has the focus again at once. Before, it could take until the next input.
- A dialog with chips is where it stays from its first frame. It moved by 10 points.
- A drag on the button of a number field no longer marks its sign.

Two changes to be seen: a TagGroup in a dialog, popover or hover card fills its lines the first time it opens, too (each tag had a line of its own), and tags there are at least as high as a line of controls, as they are on a page.

## Why

- The focus must not get lost (WCAG 2.4.3), and nothing should move when it opens.

## How

- A toolbar tells the overlay host which controls went and who their neighbours are, as a grid or tree does (0083). The neighbour is the one that takes the focus when the focused control itself goes. It may go too before the popup closes: the host follows the chain.
- The host asks for one more frame when the focus of a pass is lost while something that contains the focus is open. Only if the control was there in the pass before, so a focus on something that never existed asks for nothing.
- Tags are placed by the sizes they had, and a new one was put on a line of its own until its size was known. That pass isn't shown, but the dialog was placed by its height. Now the group is as large as the sizes just measured make it.
- The height of a tag was another in the pass that measures an overlay (15 points, not 20), so one more chip in an open dialog moved it for a frame.

## Tested

- `toolbar_cases.rs` (BR3), `dialog_cases.rs` (DG9), `combobox_chips.rs` (CH14), `number_cases.rs` (NN10), `bench.rs`: BN25 without its exception, and opened again it is where it was the first time. All but the bench also check that nothing goes on repainting. Eight planted bugs in `toolbar-cases`, `dialog-cases`, `phase2-tags` and `number-cases`; two older ones follow the code.

## Learned

- A dialog hides the second bug when it changes its size: it is measured again, and that is a frame. The test keeps the size.
- On a page the chips were right from the first frame already; only what is placed by their height was not.

## Follow-ups

- The same for a title that goes from a menubar while its menu is open, and for a tab with a popover: the focus goes nowhere.
- A focused control that goes from a popover that isn't modal: the focus goes nowhere, as nothing holds it there.

## References

- Records 0080, 0083, 0084, 0085; React Aria `FocusScope.tsx`; Base UI `FloatingFocusManager.tsx`, `CompositeRoot.test.tsx`.
