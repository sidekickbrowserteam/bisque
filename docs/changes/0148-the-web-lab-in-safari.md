# 0148: The web lab in Safari

- **Date:** 2026-12-29
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0148-*`

## What

- `web-lab DIR safari` makes the checks of the web lab in Safari, on one of GitHub's Macs. By hand only: `gh workflow run web.yml`.
- 24 of the 36 checks can be made there, and pass: keys, Tab, clicks, typing, a Select, a SearchList, a dialog, two apps on a page.
- A new check for all browsers: 28 letters typed at once into an app that takes 80 ms for a frame all arrive.

## Why

Nothing of Bisque had ever run in Safari.

## How

- `safaridriver`, which speaks WebDriver as the others do. It has no way to read the accessibility tree and no fingers: what needs them
  is left out, 12 checks. The lab fails if it is one more.
- From the page around the app, Safari's Tab goes to text fields only, unless the user wants it otherwise. The check of Tab expects so.
- `&record` in the address of the lab's page writes down what happens to its text fields.
- The page is handed to the Mac before the checks in Chrome, so one that fails there doesn't keep it.

## Tested

- By itself: no fault of `bisque-web` was found.
- **Not tested in Safari:** what VoiceOver gets, fingers, an iPhone.

## Learned

**The first text typed in Safari on a Mac that has just started can lose its first letters.** "grape 12" arrives as "pe 12". Bisque has no
part in it: a plain field of the page loses them as well.

- Six Macs, each fresh: three typed into the plain field first and three into a SearchList first. All six lost "gra", and only the first
  time. A seventh, where the plain field came before all checks, lost nothing: so it isn't every fresh Mac, and what else it takes isn't known.
- Written down there: after "gra" comes an `input` event without text that empties the field. No script set its value.
- Whether it is Safari, macOS or `safaridriver` isn't known, nor whether it happens to a person who types.
- The lab types into the plain field once before the checks, and prints what became of it.

It took nine runs to find, because it happens once on each machine: 408 tries on two machines looked like proof that it was gone, and a slow
server of the lab was blamed for it. Such a count needs a fresh machine for each try, and a try without Bisque from the start.

The lab's server did have a fault: Safari opens connections ahead that it may never use, and it waited for each, up to 30 seconds.

## Follow-ups

- Every component of the gallery is compared with egui's tree in Chrome only (0142).

## References

- W3C WebDriver; `safaridriver(1)`; record 0146.
