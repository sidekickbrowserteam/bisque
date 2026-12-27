# 0142: Every component in a browser

- **Date:** 2026-12-27
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0142-*`

## What

- `web-lab DIR components`: opens all 39 pages of the gallery in Chrome, and whatever can be opened on them. Each control must be in the
  browser's accessibility tree as egui has it: role, name, description, states, values, level and place. It runs with the lab.
- `bisque-web` tells four things that it didn't: see "Learned".
- The gallery runs in a browser, on a fixed day.

## Why

Until now five components were looked at in a browser (0105). The others were step 2 of `research/06-web.md` (#14).

## How

- **The gallery's own pages,** so a new component is looked at the next time the lab runs, without anybody thinking of it.
- **egui's tree before `bisque-web` changes it is the truth.** The elements have its ids, so nothing is matched by name.
- **A list of what is known to differ.** One more, or one less, and it fails.
- **Not compared:** what is only a text or a container, and what is behind a modal dialog.

## Tested

- Chrome: 39 pages, 151 scenes, 13,700 controls. One differs, and that is Chrome's: a list that is still loading has no options, and is
  no list there. It says that it is busy, as ARIA wants it.
- WE11, six planted bugs.
- **Not run:** a screen reader, Firefox, Safari. Popups are looked at one level deep, not a menu in a menu.

## Learned

| Fault | Why |
|---|---|
| Headings and tree items were a level too high | AccessKit counts from 0, ARIA from 1; `egui-web-accesskit` writes the number as it is |
| The browser's Tab stopped at items of toolbars and menus that egui skips | They are `<button>`s there, which are stops by themselves |
| A disabled link was no link | `<a>` without an address isn't one |
| An empty part of a date said nothing | `aria-valuetext` is only written beside a number |

A comparison can hide a fault: the first one expected AccessKit's levels in the browser, and all headings passed.

## Follow-ups

- Menus in menus.
- The gallery as a page for others to try: it needs the browser's date.

## References

- Records 0100, 0105, 0141; [ARIA, `aria-level`](https://www.w3.org/TR/wai-aria-1.2/#aria-level)
