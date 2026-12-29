# Changes

What a new version brings to an app that uses it. How and why each thing was done is in `docs/changes`.

While the version begins with 0, a new middle number (0.1 to 0.2) may need changes in your code, and a new last number
(0.1.0 to 0.1.1) only has fixes.

## Unreleased

## 0.3.0 (2026-12-29)

- **Android.** New crate `bisque-android`: what is typed on the on-screen keyboard gets to the text field, Back closes what is open or leaves
  the app, the page can keep clear of the system's bars, and TalkBack doesn't read behind a dialog. egui does none of it by itself.
  `crates/bisque-android-lab` is a whole app to start from.
- **`bisque-web`:** Tab leaves the app at its last control and goes on in the page around it, Shift+Tab at its first. Before, a keyboard
  couldn't get out. `bisque_web::keep_tab` keeps it in, for a page that is nothing but the app.
- **Fixed in `bisque-web`:** headings and tree items said a level too high; items of a toolbar or menu that egui skips were stops for
  the browser's Tab; a disabled link was no link; empty parts of a date said nothing.
- **Fixed, touch screens:** scrolling the page with a finger pressed the button, checkbox or link that the finger was on. A tab is now
  chosen when the finger is lifted, not when it comes down.
- **Fixed in `bisque-web`:** a click or Tab on a long page scrolled the control to the middle, though it was in view.
- **Fixed, touch screens in a browser:** on a phone or tablet the first swipe after the start did nothing (with `bisque-web`). A finger
  that came down outside of a popup closed it at once, also when it only began to scroll; one that scrolled over a calendar for a range
  began one. A finger that the system took away left the stepper of a number field counting.
- **Tried in Firefox and Safari** as well as Chrome, with real keys and clicks. In Safari only on a Mac, without touch and without
  reading what screen readers get.

**If your app runs in a browser:** Tab leaves it now, see above. Nothing else has to be changed: no public function of 0.2 was taken away
or changed, and the files of Gesso are the same.

Not tried yet by a person: a real screen reader, on any system (#1); a real phone, as Android was tried on an emulator (#15); input
methods (#2).

## 0.2.0 (2026-12-27)

- **Gesso has a look for every component.** New: radio group, switch, tabs, menu button, context menu, menu bar, dialog, popover,
  tooltip, toasts, accordion, disclosure, slider, progress bar, meter, link, separator, card, combobox, autocomplete, list box, search
  list, tree, tags, toggles, number field, code field, grid, calendar, date field, date pickers and colour picker.
- **An example app** shows them together: `cargo run -p bisque-gallery --example tasks`.
- **`bisque-ui`:** what a look needs to know can be read (`name`, `about`, `is_invalid` and others), and `Calendar::fit`. Everything from
  0.1 works as before.
- **`bisque-test`:** a target that is too close to another says to which. What is behind a modal dialog isn't beside what is in it.
- **Fixed:** the same as in 0.1.1.

**If your app has files of Gesso from 0.1:** take all of them from this version, since `button::ring` has one more argument. Install
the new `cargo-gesso`, then name what you have, like `cargo gesso add button checkbox field select`. Files that you changed stay as
they are until you add `--overwrite`; `cargo gesso diff` shows what is different.

Not tried yet, as before: a real screen reader by a person (#1), touch screens and input methods (#2), Android (#15).

## 0.1.1 (2026-12-27)

- **Fixed:** the region of the toasts and groups in menus tell screen readers where they are (#72).

## 0.1.0 (2026-12-27)

The first version with a number. For egui 0.38, Rust 1.85 or newer.

- **`bisque-ui`:** more than 40 components without a look: buttons, choices, fields, dates, colours, lists, trees, grids, menus,
  dialogs, tabs, scroll areas, progress, dragging. Each works by mouse, keyboard, touch and screen reader interfaces.
- **The plain look:** `ui` instead of `show` draws a component in your app's own egui theme.
- **`gesso-ui` and `cargo gesso`:** a finished look, in files that are copied into your app. So far a theme, button, checkbox, text
  field and select.
- **`bisque-web`:** gives screen readers in a browser the elements of the app.

Not tried yet: a real screen reader by a person (#1), touch screens and input methods (#2), Android (#15).
