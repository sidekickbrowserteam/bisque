# 0146: The web lab in Firefox

- **Date:** 2026-12-29
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0146-*`

## What

- `web-lab DIR firefox` makes the checks of the web lab in Firefox, and `web.yml` runs it wherever it runs Chrome.
- 34 of the 35 checks pass there. The one for an input method needs Chrome's own protocol.

## Why

Nothing of Bisque had ever run in Firefox. It has its own events for keys, focus and fingers, and its own accessibility tree.

## How

- **The same checks,** by WebDriver, which both browsers speak: keys, a mouse, a finger.
- **Firefox's own accessibility tree** (`firefox_tree.js`), read inside Firefox where screen readers get it, with its roles in the
  words of Chrome's. It is told of changes a little later than the page, so it is read until it stays the same.
- **A phone and another scale** are settings of Firefox.
- Without a graphics card it has no WebGL: on GitHub it gets Mesa's software renderer and a window on a virtual screen.
- The lab fails if more than two checks are left out.

## Tested

- By itself: no fault of `bisque-web` was found. What each check is worth is shown in Chrome, where the plain crate fails 25 of them.

## Learned

- `geckodriver` refuses a request whose `Host` has no port.

## Follow-ups

- Every component of the gallery is compared with egui's tree in Chrome only (0142).
- Safari.

## References

- W3C WebDriver, pointer actions; geckodriver, `moz/context`; Firefox, `nsIAccessibilityService`.
