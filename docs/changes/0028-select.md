# 0028: Select

- **Date:** 2026-12-22
- **Phase:** 2, group 6, step 2
- **Status:** done, except the user's runs of the probe (P28) and of NVDA/Narrator
- **Commits:** see `git log -- docs/changes/0028-*`

## What

- **`Select`**: a button that shows the choice and opens a list. `single` binds an `Option<K>`, `multiple` a `Selection<K>`. Sections, placeholder, `keep_open`, `wrap`, `placement`, `width`, `rows`, `frame`, `heading`.
- **`ListBoxOutput::pressed`**: the option pressed or chosen by key, also when that changed nothing.
- **Core:** `ListBox::open` with an `Entry` (where a popup's list starts); `Outcome::pressed`.
- **Combobox fix:** an arrow key right after a wheel turn keeps the highlighted option in view.
- A gallery page, probe check P28.

## Why

Step 2 of group 6. The Combobox bug is the follow-up from 0027: suspected there, confirmed by a test here (the option ended 640 pt outside the list).

## How

- **An `Overlay` holding a `ListBox`.** Placement, dismissal, focus return and nesting come from the one, keys, typeahead and virtualization from the other. `InPopup` (crate-private) says what differs: hovering moves the current option, Escape belongs to the popup, Alt+Up chooses, and a drag from the trigger can end on an option.
- **Focus moves to the list.** The APG example keeps it on the combobox; Base UI, Radix and React Aria move it. It lets the list be the plain ListBox.
- **No key gets lost while it opens.** egui lays a new popup out invisibly first, and it can't take focus then. Until it does, the list reads the trigger's keys, and the trigger ignores Enter and Space. The key that opened it is taken out, so it doesn't also choose.
- **Mouse:** opens on the way down, as MenuButton. Let go outside both, it closes.
- **Typing on the closed trigger chooses** (native selects, React Aria). With multiple selection it does nothing: it would replace the choice.
- An empty Select doesn't open. It still offers Expand, as it offers Click, because a node with an expanded state must.
- `hold_scroll` moved from ListBox to the crate root, and Combobox uses it.

## Tested

- `tests/select.rs`, every-frame, core, Combobox and gallery tests. Matrix: SE1–SE29, LB39, C30, P28.
- Planted bugs: group `phase2-select` (33).
- Not covered: the probe and a real screen reader. The user runs both.

## Learned

- The planted bugs found two missing tests, both about several keys in one slow frame. The test driver spreads events over frames, so such cases need events pushed into one raw frame.
- Bisque's buttons act on the key's release. A test that holds Enter must let go before the list opens.

## Follow-ups

- The user: `bisque-probe`, an NVDA/Narrator pass on the gallery's Select page, a look at the page itself.
- Next in group 6: the full Combobox (multiple selection, sections) and Autocomplete.

## References

- APG `combobox-select-only` example; React Aria `useSelect`, `Select.test.js`; Base UI `SelectTrigger.tsx`, `SelectRoot.test.tsx`.
- `crates/bisque-ui/src/{select,listbox,combobox,lib}.rs`, `crates/bisque-core/src/listbox.rs`.
