# 0144: Android

- **Date:** 2026-12-27
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0144-*`

## What

- **`bisque-android`:** a crate that an app calls before and after each frame. It brings the on-screen keyboard's text to the field, the size
  of the system's bars to egui, makes Back Escape, and hides from TalkBack what is behind a modal dialog.
- **`crates/bisque-android-lab`:** the example app "Things to do" as an Android app, and a program that uses it in an emulator.
- **`android.yml`:** builds it for the emulator and for phones and runs that program. The app can be downloaded from the run.

## Why

Plan D8 and #15. The first run in the emulator showed that Bisque compiles and looks right as it is, and that an egui app on Android can't
be used: nothing that was typed arrived, the toolbar was below the status bar, Back did nothing, and TalkBack read the page behind a dialog.

## How

- **The keyboard has a copy of the text,** changes it, and says what the text is now. winit drops that. After each frame the copy is made to
  be the text of the field in focus; before each frame, what changed in it is done in the field by the events a keyboard with keys would
  have caused. So no component knows of Android.
- **The field's text is read from AccessKit's tree,** the only place where egui tells it, so that is switched on with the first text field.
- **A new copy is only given when the field isn't what the keyboard thinks,** because it ends the word the keyboard is at.
- **Android takes a new copy later,** on a thread of its own. Until then the old one is read, and must not count as typed.
- **Enter:** for a field of one line Android sends an "action", which winit drops. So the keyboard is told that all fields have several lines;
  then Enter is a character, and becomes the key.
- **Back** leaves the app when nothing took the Escape out of the input. Android would do that by itself, if winit didn't say it was used.
- **A field under the keyboard** is asked into sight once, as a screen reader does it, when the field or the room changes.
- **The keyboard stays from field to field:** egui wants the word ended that is being written, for which `egui-winit` closes the keyboard
  and opens it again. The bridge takes that wish out; the text of the new field ends the word as well.
- **A second window:** winit can have one event loop in a process. So the process ends with its window. When a setting changed, the activity
  starts the app anew first: Android alone gives up when that happens twice in a minute. `stateNotNeeded` in the manifest is needed for it.
- **`WindowFirst`:** eframe closes the app when it hears of a window before it has one. That happens when something changes in the tenths
  of a second in which the app starts. The wrapper holds such events back.
- **The first swipe:** the bridge tells egui of a touch screen before there is a finger.
- **Behind a dialog** is what egui's modal layer makes inert. AccessKit tells Android nothing of `modal`.

Not done: a field of our own in Java. It would be a second text field beside egui's, as on the web, and an app would need our Java.

## Tested

- AD1 to AD5, AD7 and AD11 without a phone, with a keyboard that is late by some frames; 21 planted bugs.
- All of it in an emulator with Android 14, by the system's own taps and keys, 24 checks, one with TalkBack. Pictures looked at.
- **Not run:** a person who uses TalkBack, a real phone, writing systems that compose (Chinese, Japanese), other keyboards than Google's.

## Learned

- `eframe`'s feature `accesskit` does nothing on Android without `accesskit_winit/accesskit_android`, and nothing says so.
- egui's root `Ui` covers the whole window, whatever its documentation says of `content_rect`. That is good for a background, but the page has
  to keep to `content_rect` itself.
- A check can pass because it looks at nothing: AccessKit offers a click as an action and never says `clickable`, so "all that is clickable is
  large enough" was true of no control at all. It counts them now.

- To close the keyboard and open it again at once leaves it closed.
- `input tap` comes in behind TalkBack. Only a touch on the emulator's glass (`adb emu event mouse`) is one that TalkBack sees.
- egui lets a page be dragged by finger only once it has seen a finger, so the first swipe after the start was lost. It took a log of
  every touch to see it: the check had been blamed on a slow emulator.

## Follow-ups

- On other systems with a touch screen (Windows, the web) the first swipe is still lost.
- The keyboard is asked for news 30 times a second while a text field has the focus, because winit tells of none.
- The box around a text field isn't in its bounds: TalkBack's frame is around the text only.
- What is being composed isn't underlined.
- A date opens the keyboard with letters: egui has no word for one with digits.

## References

- `research/04-egui-accesskit.md` section 8, `research/05-testing.md` 1.6
- [GameTextInput](https://developer.android.com/games/agdk/add-support-for-text-input)
