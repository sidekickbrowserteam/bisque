# 0031: Autocomplete

- **Date:** 2026-12-22
- **Phase:** 2, group 6, step 4 (the last)
- **Status:** done, except an NVDA/Narrator pass by the user
- **Commits:** see `git log -- docs/changes/0031-*`

## What

- **`Autocomplete`**: a text field that suggests, bound to a `String`. `inline`, `filtered`, `filter`, `auto_highlight`, `wrap`, sections. Reports `chosen`, `submitted` and, through the response, `changed()`.
- **Core:** `Props::free_text` and `Props::inline`; `Combobox::value`, `set_value`.
- **Combobox fixes:**
  - After a choice the caret goes to the end of the text. Before, choosing Walnut for "wa" and typing "s" gave "Waslnut".
  - Backspace and Delete in an empty input do nothing. Before, they opened the list.
- Gallery cards, probe check P30.

## Why

Step 4 of group 6. Both Combobox bugs were found by the Autocomplete's tests and shown on the Combobox before the fix.

## How

- **A mode of the Combobox machine**, not a second one: the same popup, keys, IME handling and look, without a trigger. `Autocomplete` is a thin wrapper.
- **The list shows only when it has something to suggest.** It stays wanted meanwhile, so suggestions from a search service open it when they arrive. Enter, Escape, Tab and leaving call it off, so the machine hears of Enter and Escape also when it doesn't take them.
- **Inline: the bound value stays the typed text** until the suggestion is accepted (Base UI). Otherwise each arrow key would start a new search and replace the list being walked through.
- **Tab never chooses**, unlike the Combobox. Any text is valid here, and the highlight may only be where the mouse rests.
- **Escape doesn't clear the field** (React Aria's search field does): the same decision as for the Combobox.
- **The caret:** the field remembers the text it showed last frame; a different one was put there by us or by the app.

## Tested

- `tests/autocomplete.rs`, core tests, `free_text_invariants`, every-frame, stress and gallery tests; two new Combobox tests. Matrix: AC1–AC17, C31, C32, P30.
- 10,000 suggestions (fast profile): 1.1 ms per frame moving, 22 ms typing.
- Planted bugs: group `phase2-autocomplete` (30). One of them got past 0030's tests (an automatic highlight on options that arrive late); its test is here.
- Not covered: a real screen reader.

## Learned

- egui's `TextEdit` keeps its caret where it was when the text is replaced from outside, and says `changed()` for a Backspace that deleted nothing. Compare the text itself.

## Follow-ups

- Completion while typing, with the rest of the word selected (the APG's `both` example).
- A clear button and Escape-to-clear, for a SearchField.

## References

- Base UI `AutocompleteRoot.tsx`; React Aria `useSearchAutocomplete.ts`; APG `combobox-autocomplete-both` example.
- `crates/bisque-ui/src/{autocomplete,combobox}.rs`, `crates/bisque-core/src/combobox.rs`.
