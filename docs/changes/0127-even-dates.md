# 0127: Even space beside the parts of a date

- **Date:** 2026-12-27
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0127-*`

## What

Each part of a `DateField` has the same room beside its widest text. The box of two dates in the gallery has less between them, as it would be wider than its card.

## Why

A day was as wide as a target has to be, 24 points, with room to spare. A year is wider than that by itself and had one point on each side, so the last slash looked nearer to the year than to the day.

## How

What a two-digit part has left of the smallest size is given to every part. The places still don't depend on the numbers, so nothing moves while a date is typed.

## Tested

DF23, one planted bug.

## Learned

A smallest size makes narrow things roomy and leaves wide ones tight. That a card had become wider than the others was seen only on the pictures.

## Follow-ups

- "mm" is wider than two digits, so a month has a little more room than a day.

## References

- [WCAG 2.5.8 Target Size (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html)
