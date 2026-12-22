# 0036: TagGroup and Combobox chips

- **Date:** 2026-12-22
- **Phase:** 2, group 7, step 4
- **Status:** done, except an NVDA/Narrator pass by the user
- **Commits:** see `git log -- docs/changes/0036-*`

## What

- **`TagGroup`** (`new`, `single`, `multiple`): tags that wrap onto lines. `removable`, `actions`, `follow_focus`, `disallow_empty`, `disabled`, `description`, `gap`. The app draws each tag and takes out what `TagGroupOutput::removed` names.
- **`Tag`**: how a tag looks now; `remove` draws its button, `describe` says more about it.
- **`Combobox::chips`**: what a multiple Combobox has chosen, as removable tags above its input. `SelectReason::Removed`.
- **Core:** `tags::Tags`, on top of the ListBox machine. `Strings::remove`, `remove_hint`, `chosen`.

## Why

- The last component of group 7. A multiple Combobox could show its choice only as text, and nothing chosen could be removed without opening the list.

## How

- **Tags are the ListBox's options**: moving, typeahead and selection are shared. New is removal, and going on from the tag that takes the removed one's place, also when several keys come in one slow frame.
- **Roles as in React Aria**: a grid of one-cell rows, because a cell may hold a button and an option may not. The group has the focus and names the current tag, as in our other lists.
- **Two Tab stops**: the group, then the current tag's button.
- **Lines are made from last frame's sizes.** When a size turns out different, egui is asked to draw the frame again before it is shown.
- **Chips give focus back to the input.** The input's identity doesn't depend on whether there are chips, so typed text and focus stay when the first one comes.

## Tested

- `tests/tag_group.rs` (28), `tests/combobox_chips.rs` (15), core tests with a property test, every-frame and gallery tests. Matrix: TG1–TG17, CH1–CH13, P34.
- Probe: 35 of 35 on Windows, before two guards without effect were removed; P34 (TagGroup) passed again after.
- Planted bugs: 66 of 66 caught, after two rounds. Misses got seven new tests, and three guards that did nothing were removed. Four misses had first counted as caught, probably because a speed test failed on a busy machine; a catch by a speed test alone is no proof.
- Not covered: a real screen reader.

## Learned

- When a widget runs, egui has already moved the focus on for Tab. Whether the button is a Tab stop has to depend on where focus was a frame ago.
- A press found by position alone goes through popups: ask which layer is on top there.

## Follow-ups

- Every tag is laid out, so a group is for hundreds of tags, not thousands.
- Chips are above the input; inside the field, before the text, needs a text field that wraps with them.
- `ComboboxOutput::toggled` names one option per frame. If several chips go in one slow frame, the selection is right but only the last is named.
- The strings are English unless the app gives its own `Strings`.

## References

- React Aria `useTagGroup`, `useTag`, `TagGroup.test.js`; Base UI `ComboboxChip`, `ComboboxChips`, `ComboboxChipRemove`, `ComboboxInput`.
- `crates/bisque-core/src/tags.rs`, `crates/bisque-ui/src/tag_group.rs`, `crates/bisque-ui/src/combobox.rs`.
