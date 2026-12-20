# 0005: Typeahead, selection model, keyed collections

- **Date:** 2026-12-21
- **Phase:** 1, step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0005-*`

## What
- `bisque_core::typeahead::Typeahead`: type letters to jump to an item (lists, menus, trees,
  selects). Characters within 1 s form one search; the same letter again cycles; the search
  starts after the focused item and wraps; Space counts only while searching; case and common
  accents are ignored; no match means the key isn't consumed.
- `bisque_core::selection`: `Selection<K>` with `SelectionMode` (none/single/multiple),
  `SelectionBehavior` (toggle/replace), `disallow_empty`; changes `toggle`, `replace`, `extend`
  (Shift ranges from the anchor), `set_keys`, `select_all` (the `all` value), `clear`,
  `toggle_select_all`; input rules `press` (pointer + modifiers), `focus_moved` (keyboard
  navigation, select-follows-focus), `select_all_key` (Ctrl/Cmd+A), `escape_key`.
- `bisque_core::collection::Collection<K>`: items in order with an O(1) key index, optional titled
  `Section`s, `key_range`; duplicate keys panic.

## Why
Listbox, Select, Menu, Tree, Grid and TagGroup all need the same three things; React Aria
splits them out the same way (`useTypeSelect`, `SelectionManager`, collections). Doing them once,
in plain Rust, gives every Phase 2 component the same behavior and the same tests.

## How
- Typeahead ports `useTypeSelect` (keydown + keydown-capture for Space) and
  `ListKeyboardDelegate.getKeyForSearch` (search from the item after the start key, then from the
  top). Works on positions with `label`/`disabled` closures, like `navigation`, so it can be used
  on filtered views. Time comes in as an argument (no clocks in core). Accent folding is a small
  table for Latin letters in place of `Intl.Collator({sensitivity: 'base'})`.
- Selection ports `SelectionManager` method by method, `useSelectableItem.onSelect` as `press`
  and `useSelectableCollection.navigateToKey` (+ Home/End rules) as `focus_moved`. Modifiers come
  in already mapped (`toggle` = Ctrl, or Cmd on Apple), so the core has no platform checks.
- The value stays the caller's (D4): methods mutate the `Selection` they are called on and return
  whether it changed; components call them on a copy and emit `Change`.
- Deliberate differences from React Aria:
  1. **Bug fix:** `extendSelection` from `'all'` adds the target key without checking it can be
     selected, so a disabled item could become selected. We check. (Found by the property test;
     unreachable through React Aria's UI because disabled items can't be pressed. Worth
     reporting upstream.)
  2. `disallow_empty` is enforced for every change (React Aria checks it only in toggle and
     clear and relies on disabled items not being pressable).
  3. `Collection` panics on duplicate keys instead of silently keeping the last one.

## Tested
- Typeahead: 12 cases, including all 5 from react-aria-components `Select.test.js` (prefix with
  spaces, same letter after the timeout, same letter twice quickly, wrap, "bb" cycles rather than
  matching "Bb…"), plus Space handling, disabled, case/accents, no-match, control characters.
  Property: focus only lands on enabled items matching the search.
- Selection: 18 cases, including all 3 of react-stately `SelectionManager.test.js` and the
  replace-behavior cases from react-aria-components `ListBox.test.js` (Shift+arrow extend and
  shrink, click replaces, arrows move the selection, Alt/Ctrl moves focus only, Home/End,
  select all, Escape clears then passes through), touch/AT toggle, Ctrl+Space, single mode,
  disallow-empty, mode none, disabled in ranges and "all", toggling out of "all".
  Property: across random sequences of presses, key moves, toggles, ranges, select-all and Escape
  in every mode, no disabled/unknown item is ever selected, single holds ≤ 1, none holds 0,
  disallow-empty never empties.
- Collection: index, sections, ranges, duplicate-key panic.
- Mutation check: disabling same-letter cycling made 3 typeahead tests fail.
- Whole suite 164 tests pass; clippy clean.

## Learned
- After Ctrl+click *deselects* an item, React Aria keeps it as the range anchor, so a following
  Shift+click ranges from the deselected item. Our first test assumed otherwise; we kept React
  Aria's behavior (it matches Finder and Windows Explorer) and fixed the test.
- React Aria's "Meta+Shift+End" test depends on jsdom not being a Mac (Meta isn't the Ctrl
  equivalent there), so it tests a platform quirk rather than the model; not ported.

## Follow-ups
- Phase 2 ListBox wires these to keys and AccessKit (`aria-multiselectable`, `selected`).
- Move Combobox from `&[Item]` to `Collection` when ListBox lands (sections in the popup).
- A real collator (ICU4X) if accent folding beyond Latin is needed.

## References
- `../bisque-refs/react-spectrum/packages/react-aria/src/selection/{useTypeSelect,useSelectableItem,useSelectableCollection,ListKeyboardDelegate}.ts`
- `../bisque-refs/react-spectrum/packages/react-stately/src/selection/SelectionManager.ts` and its test
- `../bisque-refs/react-spectrum/packages/react-aria-components/test/{Select,ListBox}.test.js`
