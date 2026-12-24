# 0057: Tabs: the reference tests, tabs that close

- **Date:** 2026-12-23
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0057-*`

## What

The ledger `spec/ported/tabs.tsv`: none of 418 reference tests open. Fixed, each seen failing first:

- A number still being typed in a panel was lost when another tab was pressed: the panel was gone before the field could take it over.
- Closing the focused tab left the focus nowhere, and selected the first tab. Now the next one takes both, or the one before the last.
- Something appearing above the tabs (a message, a banner) took the focus out of them and out of their panel.
- A press on a close mark selected the tab it closes. A button inside a tab was a stop for the arrow keys.
- In a grid, using a control that only takes drags (egui's own slider) in a cell selected its row: the check for the close mark now sees those too.
- A dialog with tabs opened with the focus on the first tab, not the selected one.

Changed: the panel is a Tab stop of its own only when nothing inside it can take the focus. `panel_focusable(true)` keeps it one always.

## Why

- Coverage plan, step 2. APG asks for a panel that takes the focus when its content has nothing that does; React Aria, React Spectrum and Ariakit look for themselves. Until now the app had to say it.

## How

- The tabs' id comes from their name (`control::stable_id`), as for all other controls.
- A press on a tab while the focus is elsewhere counts one frame later: in this one the focus leaves the field, which takes over what was typed.
- `rove::heir`: which item takes the focus of one that is gone. `rove::prefer`: the Tab stop while last frame's items are unknown or were all disabled (a dialog is laid out once like that).
- `press::on_part`: egui knows what a click would hit; if that is something inside the control, the press isn't the control's. For all controls, as in React Aria's `usePress`.
- What is inside an item of a roving scope is no item itself.

## Tested

- `tests/tabs_cases.rs` (12, one with 720 random steps); matrix TC1 to TC8.
- Planted bugs: group `tabs-cases`, 16.
- Not tested with a real screen reader or touch screen.

## Learned

- Whatever makes content disappear at once must let the focus leave it first.
- egui counts a press as a click only if it is let go within 0.8 s: a test that clicks an egui widget needs a real frame time.

## Follow-ups

- A selected tab that is closed without having the focus: the first enabled tab is selected (Base UI, React Aria). An app that wants its neighbour sets the value.
- A screen reader's click on a tab doesn't wait for a field in the panel.
- Not built: dragging tabs to another place, tabs that are links, tabs that turn into a list when they don't fit.

## References

- APG tabs; Radix `tabs`; Base UI `tabs`; React Aria `useTabList`, `useTabPanel`; React Spectrum `Tabs`; Ariakit `tab`, recipe `tabs/closable`. Ledger `spec/ported/tabs.tsv`.
