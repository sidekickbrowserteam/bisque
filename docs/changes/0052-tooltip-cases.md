# 0052: Tooltip: the reference tests

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0052-*`

## What

Fixed:

- Of two nested triggers with tooltips (a button in a card) both opened, taking turns in every frame. Only the innermost opens now.
- A trigger that went away with its tooltip open left the group open: every later tooltip opened without its delay.
- After a click on a trigger any key, Escape too, opened its tooltip.

New:

- `Tooltip::on_disabled`: a disabled trigger can say why it is disabled.
- The ledger `spec/ported/tooltip.tsv`: none of 347 reference tests open.

## Why

- Coverage plan, step 2.

## How

- What a window's tooltips share also holds which triggers are under the pointer. A trigger that contains another one of them isn't hovered.
- The frame in which the open tooltip last ran is kept; a gap means its trigger was gone.
- Focus that arrived with a click stays quiet until it leaves.
- Disabled triggers take no focus, so with `on_disabled` the text is their description at all times.

## Tested

- `tests/tooltip_cases.rs` (22); matrix TT1 to TT6. The three bugs were seen failing before they were fixed.
- Planted bugs: group `tooltip-cases`, 12.
- Not tested with a real screen reader or touch screen.

## Learned

- Focus-visible can turn on long after the focus arrived, so "focus-visible began" isn't "keyboard focus arrived".

## Follow-ups

- Not built, marked in the ledger: a tooltip that follows the pointer, one the app opens or holds, a closing delay, hover or focus alone, one tooltip shared by several triggers.
- Differs on purpose: hovered and focused, whichever ends first closes it (React Spectrum; Ariakit keeps it); it follows a trigger that scrolls (React Aria closes it) and goes when the trigger does.

## References

- Radix, Base UI, React Aria, React Spectrum and Ariakit tooltip tests; WCAG 1.4.13. Ledger `spec/ported/tooltip.tsv`.
