# 0094: Wide options scroll, and a pressed hover card stays

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0094-*`

## What

- A press on text in a hover card that was open for the keyboard focus no longer closes it. It stays until the pointer leaves it, a press outside or Escape.
- An option wider than its list, in a Select or in `ListBox::show_rows`, can be scrolled to: by the wheel, and with Left and Right. It was cut off. All of it can be pressed. Lists whose options fit are as before.
- A menu wider than the window opens where its items start. It opened where it was scrolled when it closed, and right-to-left at the wrong end. No key brings the start back, so it was lost to keyboard users.

## Why

- Content that is cut off can't be read (WCAG 1.4.10).
- Ariakit, Base UI and Radix all keep a card open that is pressed: the first two give it the focus, Radix leaves the focus nowhere.

## How

- The card remembers the press, and the usual delay runs when the pointer leaves. It takes no focus: then leaving would not close it. A finger can come down a frame before its press: the card waits for that.
- Rows are laid out as wide as the list, as before, and the list looks at how wide each one in view became. If one is wider the list scrolls sideways too, and is laid out again before the frame is seen. Rows out of view are not measured.
- The widest row counts on when it is scrolled out of view. Otherwise a bar that takes room would come and go with it for ever. Such a bar comes out of the height of the list, and the current option stays in view when it appears.
- Left and Right do nothing else in a vertical list. In a toolbar they stay the toolbar's, and in a search field the text's.

## Tested

- `hover_card.rs` (HC7), `placement.rs` (PL10 to PL13). They check that nothing goes on repainting. The press on text in `popover_cases.rs` now covers the card too. Twenty planted bugs in `popover-cases` and `placement`; five older ones follow the changed lines.

## Learned

- `ScrollArea::min_scrolled_height` counts without the bar, `max_height` with it. The first version reserved the bar twice; no test saw it until one measured the list.
- egui remembers where a scroll area was, also sideways, for a popup that opens again.

## Follow-ups

- An option of a Combobox or Autocomplete that is wider than its list is still cut off. `ComboboxLook::option` only paints, so the list can't know how wide it is: that needs a new method in the trait. Left and Right are the text's there.
- A section heading wider than its list is still cut off.
- A menu scrolls sideways with the wheel only. Bringing the current item into view shows its start, which is there already, not its end. Left and Right open and close submenus and go along a menubar, so what is left of them differs from item to item. Text wraps; this is only for items with a width of their own.

## References

- Records 0053, 0090, 0091; Radix `hover-card.tsx`; Ariakit `hovercard.tsx`; Base UI `PreviewCardPopup.tsx`, `useFocus.ts`.
