# 0120: Pictures of the gallery

- **Date:** 2026-12-26
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0120-*`

## What

- The example `pictures` of the gallery draws its pages to PNG files, dark and light. The page "Plain look" is also drawn with the focus in a field and with a list open.
- The workflow `pictures.yml` does it on GitHub, for a pull request that changes the gallery or the plain look, or by hand for any branch, and keeps the files for two weeks.

## Why

All checks are done on GitHub, where nobody sees anything. Tests find what somebody thought of. The first pictures of the plain look showed four faults at once that 14 planted bugs and their tests had let through.

## How

- **No window and no graphics card.** `egui_kittest` runs the gallery; the triangles egui makes of a frame are filled by a small loop in the example. The machines have no display, and a software graphics driver would be one more thing to install and to blame.
- **At 1.5 times the size,** as on many a laptop: text and thin lines are rounded there, which is where they go wrong.
- **For looking at, not for comparing.** Pictures kept in the repository and compared pixel by pixel would fail with every change of a font or of egui, and would be renewed without a look. What a picture shows to be wrong becomes a test that measures it (0119: letters in the middle, faded once).
- It isn't a required check.

## Tested

By use: the pictures of 0119 were looked at after every step, and distances measured in them. The run fails if no page has the name asked for.

## Learned

Text that is a pixel and a half too high was seen by the owner in the first picture and passed a test that allowed for 1.5 points.

## Follow-ups

- None.

## References

- [egui_kittest](https://docs.rs/egui_kittest), [png](https://docs.rs/png)
