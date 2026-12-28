# 0145: Fingers in a browser

- **Date:** 2026-12-28
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0145-*`

## What

- `bisque-web`: on a phone or a tablet the first swipe after the start scrolls (#84).
- `bisque-web`: what gets the focus and is in view stays where it is.
- `bisque-web`: eframe hears of a finger's press once.
- `bisque-ui` puts the events of a finger in the same order on every system, before anything reads them.
- The stepper of a number field that is held stops when the system takes the finger away, and asks for no more frames.

## Why

- egui lets a page be dragged only once it has seen a finger, which is too late for that finger. On Android it was found by trying (0144).
- eframe in a browser tells of the press **before** the finger that makes it; `egui-winit` has it the other way round. What reads the
  events in their order took it for a mouse: a popup closed when a finger came down outside of it, not when it was lifted, and a finger
  that scrolled over a calendar for a range began one.
- eframe hears of a finger twice: `pointerdown`, for which it runs a frame at once, and `touchstart`. In that first frame nothing knew
  of a finger, so every component took it for a mouse.
- When the browser's focus follows egui's, `egui-web-accesskit` asks to scroll there, and egui puts the control in the middle of the
  page. The page jumped with a click or Tab on what was below the middle, and back to its old place after every swipe.
- For `touchcancel` eframe says only that, without the pointer being gone. egui has the button as down until the next press, so a held
  stepper went on counting. On other systems it stopped, but asked for a frame every 16 ms.

## How

- **`touch.rs`, in the input hook:** a press right before a finger that comes down changes places with it; after a cancelled finger
  the pointer is gone. One place, and the components stay as they are.
- **`pointerdown` of a finger is kept from eframe** where the browser has touch events. `pointerup` stays: only in it a browser lets a
  page copy or open something.
- **`view.rs` takes the request out if egui has the focus there already** and it came by pointer, or any of the control is in view.
  egui doesn't scroll to what Tab focuses, so out of view it stays.
- **`bisque-web` tells egui of a touch screen before the first frame** if the browser says that the finger is the main way to point
  (`pointer: coarse`).
- **Not on a laptop whose screen can be touched too, nor on Windows.** For egui a touch screen means that a mouse scrolls by dragging
  as well, and doesn't select the text of labels any more. A lost first swipe is the smaller harm there.

## Tested

- PR29, PR30: the tests with a finger for the page, the calendar and the stepper run in both orders (`User::in_a_browser`).
- WE13, off the browser and in Chrome with a mouse and Tab.
- WE12: in Chrome, with its touch screen emulated and real touch events: the first swipe scrolls and presses nothing, a tap presses once.
- Seven planted bugs.

## Learned

- The two halves of eframe differ in what they tell of the same finger. The driver of the tests knew only one of them.
- A first version was right in all tests and did nothing in Chrome. The page of the lab wrote down what the app got, frame by frame,
  and that showed both the second press and the jump. The lab had only clicked as a screen reader does, never with a mouse.

## Follow-ups

- On Windows, and in a browser on a laptop, the first swipe after the start still does nothing (see How).

## References

- `eframe` 0.38.1, `web/events.rs` (`install_touchstart`, `install_touchcancel`); `egui-winit` 0.38.1, `on_touch`.
- Media Queries 4, `pointer`; Pointer Events, `pointercancel`.
