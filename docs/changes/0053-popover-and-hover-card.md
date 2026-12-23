# 0053: Popover: the reference tests; HoverCard

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0053-*`

## What

New:

- `HoverCard`: a card with more about a link or a name, shown on hover and on keyboard focus.
- The ledger `spec/ported/popover.tsv`: none of 539 reference tests open.

Fixed:

- A popover that became modal while open let Tab leave, and a press outside it closed the popover it was in, too. Its settings were read only when it opened.

## Why

- Coverage plan, step 2. A good part of the popover tests of Base UI, Radix and Ariakit are about cards shown on hover; the logic for them (`HoverIntent`) was there since 0008, without a component.

## How

- The focus scope and the layer stack take new settings while open.
- `HoverCard` puts `Hover`, keyboard focus and an `Overlay` together. The triggers of one layer share which card is open: the next one waits until it has closed, and a trigger that the pointer crosses on its way to an open card doesn't count.
- Tab into the card is decided in the overlay host before egui reads the key.
- An overlay that leaves the focus alone (`keeps_focus`) now does so on Escape too.

## Tested

- `tests/popover_cases.rs` (15), `tests/hover_card.rs` (26, one with 1500 random steps); matrix PP1 to PP4, HC1 to HC6; a card in the gallery.
- Planted bugs: group `popover-cases`, 28.
- The speed test of 300 tags judges the typical frame (median), not the average: it failed once on an interrupted frame, with 16.9 ms against 16. Measured before and after this change: about 12 ms.
- Not tested with a real screen reader or touch screen.

## Learned

- Anything that opens on focus must know why the focus came: a click, a closing popup and the window coming back all give focus without meaning "open".

## Follow-ups

- Not built, marked in the ledger: a click popover that hovering opens too, one card shared by several triggers, a card at one line of a wrapped link, following the pointer when the page scrolls under it.
- Differs on purpose: Shift+Tab out of a popover goes before its trigger (React Aria; Base UI stops at the trigger); focus opens a hover card (Base UI; Ariakit has a separate button), and Tab goes into it (Ariakit).

## References

- Radix `popover`, `hover-card`; Base UI `popover`, `preview-card`; React Aria Components `Popover`; Ariakit `popover-*` and `hovercard-*` tests; WCAG 1.4.13. Ledger `spec/ported/popover.tsv`.
