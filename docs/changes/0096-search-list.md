# 0096: SearchList, a search field over a list that is always there

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0096-*`

## What

- `SearchList`: a search field over a list that is always there, for a command palette or a launcher (issue 7). Typing filters, the focus stays in the field, the arrows, Home, End and Page keys move in the list, Enter runs the current option.
- The app can search itself: `filtered(false)` shows its results in its order, `loading` says that they don't answer the text yet.
- A second action with Ctrl+Enter or Ctrl and a click (Cmd on a Mac), sections, disabled options, `no_match`.
- A gallery page, "Search list": a palette in a dialog, ten thousand rows in the page, results that come late.
- `Collection::version()`: a number that stands for the items a collection was built with.

## Why

- `Autocomplete` is a text field with suggestions in a popup, and its text is the value. A palette has no popup, and its text is only a search. Two things with one name would have confused both.
- An app could put a `ListBox` under a text field, but not join them: which keys are whose, `aria-activedescendant`, the current option while results change.

## How

- **A small front.** The list is `ListBox` with the field's keys, as in a Select with a search field. The field itself, its role and its links are the function that Select uses, moved out of it. Nothing in the public API of the others changed.
- **The current option.** The first one, the best match, and it stays the first when other results arrive, until the user moves with a key, the pointer or an assistive technology. Then the user's option stays current by its key, wherever it goes. If it goes away the option in its place is current, or the one before at the end. A new text starts at the first again.
- **Late results.** While `loading`, the old options stay and so does the current one. Enter then waits for the answer for up to a second, and any other key, a press or leaving calls it off. Without that a fast typist would run what was found for half a word.
- **Keys faster than frames.** Several keys and texts in one frame count in their order. Keys after a new text wait a frame for its results.
- **Escape** clears the text. Without one it is left for the dialog or the app. Held down it only clears.
- **It never moves.** The list has the height it was given, also with nothing in it. An option that is current without the user's doing doesn't scroll the page.
- **Speed.** The options are gone through only when the text or the collection's version is another one, and only rows in view are laid out.
- **Said.** The number of results, half a second after it last changed and only with the focus in the field.

Where the references differ from each other or from this:

- React Aria has no current option until something is typed, and drops it on Left, Right, Backspace and paste. cmdk and Ariakit start at the first. Here it is the first, always: Enter does what the eye sees.
- React Aria sets the active descendant half a second late while typing, so that a screen reader says the letter first. Here it is set at once.
- When the user's option goes away, cmdk goes to the first, React Aria to the next one. Here it is the next one.
- cmdk's Ctrl+N, P, J and K and Alt with an arrow are left to the text and the app.

## Tested

- `search_list.rs` (SLI1 to SLI17), `every_frame.rs`, the bench ("search list"), the gallery. The ledger `searchlist.tsv` has 127 tests of React Aria, cmdk and Ariakit; none is open. Fifteen planted bugs in `search-list`; each was seen to fail by hand. One older plant follows the changed line.
- One frame, accessibility on, in the quietest run: 0.12 ms at rest and 0.16 ms with an arrow held down, for 20 and for 10,000 options alike. While typing in 10,000 options 0.44 ms, in 100,000 4.6 ms.
- Not tried: a real screen reader, a touch screen, an input method of a real system.

## Learned

- egui's own frame around a text field is a point lower while it has the focus, by the rounding of its stroke. What is under it moves. The gallery draws a frame of its own.
- A list whose option is current from the start asks to be scrolled into view, and the page with it. A list in a page must do that only once the user is there.

## Follow-ups

- Left out on purpose: a score or an order by it (give your own results), a clear button (clear your text), a current option set by the app, no current option at first, a list as high as its rows, submenus, links and grids in the list, selection.
- The second action has no gesture for touch and no action for a screen reader. Say on the screen that Ctrl+Enter does it.
- Whether the active descendant should come later while typing is to be heard with a real screen reader.

## References

- Records 0031, 0044, 0094; React Aria `useAutocomplete.ts`; cmdk `index.tsx`; Ariakit `dialog-combobox-command-menu`, `combobox-active-id-3914`.
