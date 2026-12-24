# 0084: Invalid, busy, in a dialog, and animating

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0084-*`

## What

Tests on the bench for the open rows of the coverage plan: components that are invalid or busy (P5), in a dialog (P2), and in a dialog, popover or hover card that animates (P11).

Fixed, found that way: a dialog, popover or hover card was in the wrong place on the first frame it was seen.

## Why

- These were the last states and places in P2, P5 and P11 without a test.

## How

- The bench's scene can set invalid, busy and the number of options, and has three more places: a dialog, a popover and a hover card, with or without an animation.
- Invalid and busy are switched on and off while the component is focused, hovered, pressed or disabled. Every node, popup and neighbour is compared on every frame, not only the whole component when it is settled.
- An overlay that animates is compared frame by frame with one that doesn't, so a jump that both have doesn't count as the animation's.
- An overlay is placed by the size it had last frame. When it turns out to have another, the frame is laid out again before anyone sees it. The size is compared with the one it really had, not with the room it may take: a dialog that scrolls never has that, and would be laid out twice for ever.
- Measuring (0080) starts only in the first pass of a frame, as the second is the one that is seen.
- No component animates its own size. Only overlays have an animation time.

## Tested

- `bench.rs`: matrix BN18 to BN25, eight planted bugs in `bench`, `overlay-layout` and `anchor-cases`.
- Without the state, so not tried in it: invalid in Switch, ToggleButton, NumberField and Slider; busy in all but Button, Select, Combobox and Autocomplete.

## Learned

- Overlays show one frame away from where they stayed (BN25):
  - Opened again, a dialog or hover card with any component, a popover only near the window's edge: up to half its width to the side, as its size was forgotten when it closed. A dialog 39 points wide starts 19 points off, one 390 wide 195 points.
  - Opened the first time, when egui's sizing pass measures another size than the real one: 1 point mostly, 3 with a menubar, 10 with chips.

## Follow-ups

- Chips know their height only on their second frame: a dialog with chips still moves by 10 points when it opens for the first time.
