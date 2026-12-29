# 0147: Menus in menus in a browser

- **Date:** 2026-12-29
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0147-*`

## What

`web-lab DIR components` opens what is in an open popup and opens something itself, however deep, and compares each control there with
egui's tree too.

## Why

It opened one thing on each page and looked no further (0142): never a menu in a menu, the month of a date picker, a question in another.

## How

- What can be opened is known by its AccessKit id, which is the same each time the page is loaded. What comes up with a popup and wasn't
  there before is opened next, on a new page, by the same way.
- It fails if nothing was opened inside of something open, so it can't pass by finding nothing.

## Tested

- Chrome: 175 scenes (151 before) and some 15,300 controls, three menus deep. No new difference.

## Learned

Nothing new.

## Follow-ups

None.

## References

- Record 0142.
