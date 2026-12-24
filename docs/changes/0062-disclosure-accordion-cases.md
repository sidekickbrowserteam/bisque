# 0062: Disclosure, Accordion: the reference tests

- **Date:** 2026-12-24
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0062-*`

## What

Fixed, seen failing first:

- What was being typed in a panel was lost when a press closed that panel in one slow frame.
- A panel that closed with the focus in it lost the focus. Now its header has it.
- Two disclosures with the same name in one place were one control for a screen reader.

New: `Disclosure::description`.

The ledger `spec/ported/disclosure.tsv`: 340 reference tests, none open.

## Why

- Coverage plan, step 2.

## How

- The panel remembers which control in it has the focus. A press that would close it moves the focus to the header first, and the panel closes one frame later: fields take over what was typed when the focus leaves.
- The panel to close may be another item's (single mode), so this is kept per accordion.
- What waits is the state to go to, not "toggle": the app may have changed it in between.
- Ids come from `control::stable_id`, as for other controls.

## Tested

- `tests/disclosure_cases.rs` (9), with 400 random steps; matrix DA1-7. DC8 changed: the focus goes to the trigger.
- Planted bugs: group `disclosure-cases`, 8.
- Not tested with a real screen reader or touch screen.

## Learned

- `Response::lost_focus` in egui looks two frames back, so a field drawn above the pressed header still hears of it, if it is drawn once more.

## Follow-ups

- When the app itself closes a panel, what was being typed there and not taken over yet is lost: the field isn't drawn again.
- Not built: animated opening and closing (phase 3), arrow keys between headers (Radix), a description per accordion item.

## References

- APG disclosure, accordion; React Aria `useDisclosure`, `DisclosureGroup`; React Spectrum `Accordion`; Radix `accordion`, `collapsible`; Base UI `accordion`, `collapsible`; Ariakit `disclosure`. Ledger in `spec/ported/`.
