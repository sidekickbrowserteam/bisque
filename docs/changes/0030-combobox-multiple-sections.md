# 0030: Combobox: multiple selection and sections

- **Date:** 2026-12-22
- **Phase:** 2, group 6, step 3
- **Status:** done, except an NVDA/Narrator pass by the user
- **Commits:** see `git log -- docs/changes/0030-*`

## What

- **`Combobox::multiple(label, &collection, &mut selection)`**: Enter or a press toggles an option and the list stays open. `ComboboxOutput::toggled` reports it.
- **Sections** in both kinds: pass a `Collection`. Headings are drawn by `ComboboxLook::heading` (a weak small title by default); sections without a match disappear.
- **API change:** `Combobox::new` takes `impl Into<ComboboxItems>` (a slice, `Vec`, array or `Collection`), and keys need `Eq`.
- **Fix:** with `auto_highlight`, a caret key (Left, Right, Home, End) drops the highlight until the text changes. Before, it came back on the next frame, and Tab chose it.
- **Runner:** `cargo xtask mutants --group G,G2`; a misspelt group fails instead of passing with nothing run.
- Gallery cards, probe check P29.

## Why

Step 3 of group 6. The random tests found the caret bug once they sent Tab and caret keys, which they had filtered out.

## How

- **The text is only a search** with multiple selection. Choosing empties it and shows the whole list again; so does closing, unless custom values are allowed. Emptying it never clears the choice.
- **Tab chooses nothing** with multiple selection (React Aria): on a chosen option it would drop it.
- **The choice is the input's description**, "Red, Blue", as the text can't show it.
- **After choosing while filtering, the option is scrolled into view once**, since the whole list comes back around it. The wheel is free from then on.
- **Rows and groups come from ListBox** (`Rows`, `named_group`, now crate-private), so virtualization, headings and group nodes are the same code. A group's id comes from its place in the whole list, so filtering doesn't change it.

## Tested

- `tests/combobox_multiple.rs`, core tests, `multiple_combobox_invariants`, every-frame, stress and gallery tests. Matrix: CM1–CM17, P29.
- 10,000 options in 100 sections (fast profile): 0.7 ms per frame moving with none chosen, 2.3 ms with all chosen, 12–14 ms typing.
- Planted bugs: group `phase2-combobox` (22, all caught).
- Not covered: a real screen reader.

## Learned

- A random test that skips the inputs a component ignores can't find bugs in how it ignores them.
- A `Selection` also holds an anchor and a current key. Compare its keys, not the value, with an expected set.

## Follow-ups

- Chips for the chosen options, and Backspace to remove the last: with TagGroup, group 7.
- Autocomplete, the last step of group 6. With it: a test for an automatic highlight on options that arrive after a caret key and more typing (a planted bug got through).

## References

- React Aria `useComboBoxState.ts`, `ComboBox.test.js`; Base UI `ComboboxRoot.test.tsx`; APG listbox (grouping).
- `crates/bisque-core/src/combobox.rs`, `crates/bisque-ui/src/{combobox,listbox}.rs`, `xtask/src/mutants.rs`.
