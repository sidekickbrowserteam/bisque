# 0123: The colour picker of the gallery in line

- **Date:** 2026-12-27
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0123-*`

## What

- In the gallery's colour picker the area, the sliders and the row below are equally wide. The swatch is as high as the field, and all have the same round corners.
- `color_gradient_rounded` paints a gradient with round corners and a smooth edge.

## Why

The owner saw it: the field stuck out to the right, the swatch was lower than the field, and white showed around its corners.

## How

- **The white was the checkerboard** for transparent colours: a sharp square under a round one. It is round now too, made of whole squares, and left out under a full colour.
- **A gradient is a mesh,** which egui can't clip to a round shape. So the net itself follows the corners. Around it goes a ring that fades over one pixel, as egui does for its own shapes. The first version had a thin line there instead; the owner found it ugly, and the white below still showed at a corner. So the checkerboard is a pixel smaller now.
- A swatch has an edge only if its colour is hardly seen on the page.
- The field has the plain look, which takes a width.

## Tested

CP13: how much the corners cut off, for an area, a slider and a circle; the field ends where the area ends. Two planted bugs in group `color`.

## Learned

Nothing new.

## Follow-ups

None.

## References

None.
