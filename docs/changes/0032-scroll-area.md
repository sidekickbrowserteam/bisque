# 0032: ScrollArea

- **Date:** 2026-12-22
- **Phase:** 2, group 7, step 1
- **Status:** done, except an NVDA/Narrator pass by the user
- **Commits:** see `git log -- docs/changes/0032-*`

## What

- **`ScrollArea`** (`vertical`, `horizontal`, `both`): content larger than its place, with bars you paint. `bars` (`Auto`, `Always`, `Hover`, `Scroll`), `max_height`, `max_width`, `thickness`, `min_thumb`, `line`, `focusable`, `scroll_to`; `show` and `show_rows`.
- It returns the offset, what is hidden beyond each edge, whether the user is scrolling, and whether to paint a focus ring.
- **Core:** `scroll::{Axis, Move, Bars, ShowBars}`.
- `Wireframe::scroll_bar`; a gallery page.

## Why

- egui's scroll area can't be scrolled by keyboard (WCAG 2.1.1), leaves a control focused with Tab out of view (2.4.11), has no name, and its bars can't be drawn by a design system.
- Tree and Grid come next and scroll.

## How

- **egui still scrolls.** Wheel, touch, momentum and chaining to the area around it are its own; its bars are hidden and ours are drawn beside the content.
- **Input is read before the content is laid out**, from last frame's geometry, so a drag or a key shows in the same frame.
- **Bars that stay have a strip of their own**, kept free without overflow (`scrollbar-gutter: stable`), so the content never jumps. Bars that come and go lie over the content.
- **A press on the track jumps there** (Radix, Base UI), not by a page.
- **Focus into view:** when keyboard focus lands on a widget drawn inside the area, it scrolls there once, so the user can scroll away again.
- **`max_height` holds like in CSS**, also where less room is left. Inside another scroll area egui counts only the visible part as room.

## Tested

- `tests/scroll_area.rs` (35), core tests with two property tests, every-frame, stress and gallery tests. Matrix: SA1–SA22, P31.
- Probe: 32 of 32 on Windows.
- Planted bugs: group `phase2-scroll-area` (38), all caught.
- Not covered: a real screen reader; momentum on a real touch screen.

## Learned

- egui takes focus from any widget that isn't under the pointer on a click (the release), some of it after the area ran, so a click on a bar has to hand it back, if need be in the next frame.
- **`egui_kittest` gives every queued event a frame of its own.** Tests that queue events don't show what a slow frame does; `User::one_frame` delivers them together. The first tests here missed two bugs that way: focus lost on a click, and only the first of several equal keys counting (`consume_key` removes them all).
- egui turns an assistive technology's scroll request into scrolling for whichever scroll area ends next, also a disabled one. The request is taken out first.
- AccessKit's Windows adapter offers no Scroll pattern for containers, only ScrollItem for what is in them, and egui never advertises that. The area does, for its content.

## Follow-ups

- Sticking to the bottom (chats, logs), and snapping.
- Scrolling keys while a control inside has focus and doesn't use them; passing keys on to the area around it.

## References

- Base UI `scroll-area/`; Radix `scroll-area.tsx`; Chromium's keyboard scrolling (a page is 87.5% of the view).
- `crates/bisque-core/src/scroll.rs`, `crates/bisque-ui/src/scroll_area.rs`.
