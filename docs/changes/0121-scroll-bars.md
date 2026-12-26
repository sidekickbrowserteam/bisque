# 0121: Scroll bars of the plain look

- **Date:** 2026-12-26
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0121-*`

## What

- `ScrollArea::ui` shows a scroll area with bars of the plain look; `plain::scroll_bar` paints one, for use with `show`.
- `plain::scroll_style` gives egui's own scroll bars the same look, for the whole app: `ctx.all_styles_mut(|s| s.spacing.scroll = plain::scroll_style())`.
- The gallery uses both. The bars of its three panes are at the edge of the pane, and the place for them is kept free also when there is none.

## Why

The owner saw the gallery's list of pages with a black bar five times as wide as before over its items, as soon as the pointer came near. It was egui's: that lies on the content, and grows from 2 to 10 points and to full black under the pointer.

## How

- **As the others do it.** shadcn/ui has a strip of 10 pixels with a thin thumb in the colour of an edge, Radix Themes a bar of 4, 8 or 12 with 4 around it, Mantine one of 12 for which room can be kept, Base UI 16 with the content kept 20 away. None of them changes its width under the pointer.
- **6 wide in a strip of 10,** so 2 are free on either side. It gets darker under the pointer, at once.
- **It stands out about as the edge of a field does.** The thumb of shadcn/ui is paler than that and hard to find.
- **A pane keeps the place free.** A bar that comes with a longer page would else move everything on it.
- `animation_time` is 0 in the gallery: egui would fade the darker colour in.

## Tested

PK11, for egui's own bars and for those of `ScrollArea`: beside the content, and the same place and width when pointed at and when held. Two planted bugs in group `plain`.

## Learned

Pictures don't show what is under the pointer. This one was seen by the owner, in use.

## Follow-ups

- In a layout from right to left egui's own bars stay on the right. Those of `ScrollArea` are on the left, as they should be.

## References

- [shadcn/ui: scroll area](https://ui.shadcn.com/docs/components/radix/scroll-area), [Radix Themes: scroll-area.css](https://github.com/radix-ui/themes/blob/main/packages/radix-ui-themes/src/components/scroll-area.css)
- [Base UI: scroll area](https://base-ui.com/react/components/scroll-area), [Mantine: ScrollArea](https://mantine.dev/core/scroll-area/)
