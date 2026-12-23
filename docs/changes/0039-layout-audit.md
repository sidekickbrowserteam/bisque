# 0039: Layout that holds in every place

- **Date:** 2026-12-23
- **Phase:** 2, group 7, follow-up
- **Status:** done
- **Commits:** see `git log -- docs/changes/0039-*`

## What

One round over the library, looking for layout bugs: 31 plain components in 6 kinds of places. Fixed:

- **Combobox, Autocomplete:** the field gets narrower where there is less room (64 points at least). In a line that wraps, it wraps first.
- **Combobox in right-to-left:** the trigger is at the left, and the text, the default heading and the `Wireframe` options start at the right.
- **Combobox with chips:** the chips stay above the input in a line too.
- **Grid, and `show_rows` of ListBox and Tree:** they stack their parts themselves, so in a line a grid's header is above its rows.
- **Grid with scroll bars that take room:** the columns share what is left beside the bar.
- **ListBox, Tree, Grid, Select, Menu, Menubar:** what the app draws in an item has the app's `item_spacing`. The list's own "no gap between rows" leaked into it.

## Why

- User request: small layout bugs must not come from the library. The styled layer sits on all of this, and an app can't style them away.

## How

- Lists keep the app's spacing before they set their own, and give it back in each item.
- `column` in `lib.rs` is the one layout for parts that belong together.
- `ListBox::show` and `Tree::show` still follow the app's layout and spacing: that is what they are for.

How the reference libraries do it:

| Question | They | Bisque |
|---|---|---|
| Popup width | Base UI, Radix and React Aria give the popup its trigger's width | same, already right |
| Before it is placed | Base UI keeps it invisible | same: egui's sizing pass, already right |
| Room of a table | React Aria measures `clientWidth`, without the scroll bar | same, now |
| Right-to-left, wrapping, narrow places | the browser's CSS does it | ours to do, so most bugs were here |

## Tested

- `tests/layout.rs`, 9 tests; matrix LY1 to LY9. The first run found 38 problems, 12 of them from the test measuring the text instead of the field.
- States: focus, keys, hover, press and choice moved nothing in any component. That was already right.
- Planted bugs: 11 of 11 caught in group `layout`.
- Not covered: fractional zoom, toasts, and vertical sliders and lists.

## Learned

- A browser gives a component library mirroring, wrapping and shrinking for free. In egui, each component that places its own parts must do it.
- Killing a build can leave object files that no longer link ("undefined symbol: anon…llvm"). Clean our own crates then.

## Follow-ups

- Phase 3: the same tests over every styled component, from the first one.

## References

- Base UI `useAnchorPositioning.ts`; React Aria `ScrollView.tsx`, `Table.tsx`; Radix `select.tsx`; records 0037 and 0038.
