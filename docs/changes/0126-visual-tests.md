# 0126: Visual tests of every component

- **Date:** 2026-12-27
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0126-*`

## What

- `tests/scenes` of the gallery: every page at rest, with the keyboard on a control, and with each of its popups open.
- `tests/visual.rs`: rules for what an eye would find on a picture, for all scenes, dark, light, in a narrow window, in German and right to left.
- `pictures.yml` draws the same scenes and compares them with the last ones of `main`. The summary of the run lists what changed; the artifact `changed` has each before, after and the difference.
- `Gallery::on(today)`: the gallery on a given day.

## Why

The owner found cut words, blue text on blue and buttons out of line that no test had seen. The tests looked at behaviour, and a person at a few pictures.

## How

- **The popups find themselves.** What says in the accessibility tree that it opens something is pressed. Only tooltips, toasts, the context menu and a submenu are named.
- **The rules read the shapes egui paints**, with the controls of the accessibility tree: words cut short or cut off at the side, words that stand out less than WCAG asks for, one word over another, words wider than their control or not in its middle, popups out of the window. No pixels are needed, so they run with all other tests.
- **The approved pictures are those of `main`.** Files in the repository would grow it with every change of a look, and nobody would approve them more than a merge does. A change of a picture doesn't fail: it may be meant, and somebody looks at it.
- The pictures are filled in by our own few lines, without a graphics card: the same on every machine.

## Tested

VIS1–VIS3. `the_rules_find_what_is_wrong` breaks each rule once. Planted bugs: group `visual`.

## Learned

- The first run found red text at 3.7 to 1, hint texts that were too weak on an open select and a chosen row, and two pages that ran out of a narrow window. The pictures of the popups showed a menu as wide as the page, a calendar whose arrow wasn't at the end of its row, and a heading out of line. All were in the gallery's own look, and are fixed here.
- A row that is scrolled out of its list still has a place in the accessibility tree: the words there are those of the page.

## Follow-ups

- Between two values, such as while something is dragged, there are no scenes.

## References

- [WCAG 1.4.3 Contrast (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html)
- [Playwright: visual comparisons](https://playwright.dev/docs/test-snapshots)
