# 0061: Toolbar, Link, Separator: the reference tests

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0061-*`

## What

Fixed, seen failing first:

- Disabled menu buttons, selects and other controls in a toolbar weren't always announced as disabled (a select never was).
- (While writing the middle click: a button held while the link was disabled counted later.)
- A focused control that disappears from a toolbar took the focus with it. Now the next one has it.

New:

- `LinkOutput::background`: the link was followed with a middle click, or with Ctrl (Cmd on a Mac) held with a click or Enter.
- `Link::current` (this is the page you are on), `Link::description`, `Separator::label`.

The ledgers `spec/ported/toolbar.tsv` (159), `link.tsv` (45) and `separator.tsv` (26): none open.

## Why

- Coverage plan, step 2. A toolbar was only tested with plain buttons, toggles and radios in it.

## How

- egui says "disabled" only of widgets that can take the focus, which most items of a toolbar can't: the shared control says it for all.
- `rove::heir`, as in tabs and toggle groups.
- Whether Ctrl was held is read from the event that let the button go, not from the end of the frame. The middle button is followed by the link itself: egui counts a click only if it is let go within 0.8 s.

## Tested

- `tests/toolbar_cases.rs` (12); a new test for every component on the bench; matrix BR1, BR2, LK1, LK2, SR1.
- Planted bugs: group `toolbar-cases`, 11.
- Not tested with a real screen reader or touch screen.

## Learned

- `Sense::CLICK` without focus: egui makes no accessibility node of its own for it.

## Follow-ups

- A text field in a toolbar is a Tab stop of its own. Base UI lets the arrows leave it at the ends of its text.
- A link follows on Enter only, also in a toolbar (Radix takes Space there).

## References

- APG toolbar, link; React Aria `useToolbar`, `useLink`, `Separator`; React Spectrum `Link`, `Divider`; Radix `toolbar`, `separator`; Base UI `toolbar`, `separator`; Ariakit `toolbar`, `link`, `separator`. Ledgers in `spec/ported/`.
