# 0141: In a browser Tab leaves the app

- **Date:** 2026-12-27
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0141-*`

## What

- `bisque-web`: Tab at the app's last control goes on in the page around it, Shift+Tab at the first goes back. From the page they come in
  at that end.
- `bisque_web::keep_tab(ctx, true)`: it goes round in the app, as before.
- The lab has a link before and after the app, and three checks more.

## Why

A keyboard couldn't get out of an egui app in a page (WCAG 2.1.2, level A). It was the first point of what was left in 0105 (#14).

## How

- **The browser does it.** At an end the key isn't taken: the focus goes to an empty element before or after the others, and the browser
  goes on from there. That element can only have the focus in that moment, so nobody finds it.
- **It needs no Bisque component,** other than 0105 proposed: egui tells which controls each layer has, in order.
- **egui doesn't tell in which order the layers are.** A window that is shown before the page comes first, though it lies later in the
  tree. A wrong guess would leave controls out. So with more than one layer Tab leaves when it has been at every control.
- **A dialog keeps it.** So does a text of several lines, until egui was seen to move on from it: it may write a tab, and egui doesn't
  tell that either.
- **The default is to leave,** as on every page. An app that is alone in its page leaves for the browser's own buttons.

## Tested

- WE10: 300 random apps with up to three layers, by egui's own Tab: each control is reached, then it leaves. Eight planted bugs.
- The lab in Chrome: out at both ends and in again, two apps, an app that keeps Tab.
- **Not run:** a screen reader, Firefox, Safari.

## Learned

- `egui-web-accesskit` alone lets Tab go. It was `bisque-web` that kept it, as it gives egui all keys.
- The first draft compared places in the tree. Reading how egui moves the focus showed that a window before the page breaks that.

## Follow-ups

- While something is carried by keyboard (drag and drop), Tab at the last target leaves the app too.
- A text of several lines at the end goes round once before Tab leaves it.

## References

- Records 0100, 0105; egui 0.38.1 `memory/mod.rs` (`interested_in_focus`), `widget_rect.rs`
- [WCAG 2.1.2, no keyboard trap](https://www.w3.org/WAI/WCAG22/Understanding/no-keyboard-trap)
