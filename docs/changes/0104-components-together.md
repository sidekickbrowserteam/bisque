# 0104: Components used together

- **Date:** 2026-12-25
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0104-*`

## What

- Tests of components used together: `tests/combined.rs` has small cases, and a storm of random input on a small app with most components on its page and in a dialog.
- `storms.yml`, a workflow started by hand, runs many more storms than the gate has time for.
- Bugs these found, fixed:
  1. **The page under a modal dialog reacted to the pointer where egui's own widgets are.** A button of egui's was pressed, a text field took the focus, also with the press outside that closed the dialog.
  2. The same for what a screen reader asks: it could press a checkbox of egui's under a dialog.
  3. A drag that began before a dialog opened went on under it: a Slider's thumb, a scroll bar, text in a field.
  4. Of two dialogs the app opened, neither from the other, none had the focus: each took it from the other, on every frame for ever.
  5. After a dialog closed the app could go on painting for ever.
  6. Two tooltips under the pointer, one over the other's trigger, opened in turns for ever.
  7. A toast's button that closed the dialog under it lost the focus; it now goes to what opened the dialog. A toast reached with Tab lost it too.
  8. An open Combobox list stayed when its field was disabled, when the focus went elsewhere or when a dialog opened, if the pointer was over the list. Nothing closed it then.
  9. The right button on an option took the focus from the Combobox, whose list stayed open without keys.
  10. Expand from a screen reader opened a Combobox without the focus, so its keys did nothing.
  11. A Select that was open, or pressed, in the frame a dialog appeared stayed open above it, and Tab chose an option.
  12. A dialog that opened in the frame of the press that opened it was painted below the popover it was opened from, and its backdrop too.
  13. A NumberField's buttons told screen readers where they were a frame ago. At rest that stayed wrong.

## Why

- Each component was tested by itself, in many places and with much input. What one does while another opens, closes or goes was tested for dialogs with popovers and for menus, and hardly elsewhere.

Together in tests before: a dialog with a popover, an alert and a Combobox; dialogs and toasts; dialogs from menu items, menus in a dialog and in a toolbar; every component alone in a dialog, a popover and a card. Not together: a toast that closes the dialog; two dialogs of the app; a dialog opened from a popover by key; a menu that removes its node; tooltips in a grid; a drag, an open list or a press held while a dialog opens; egui's own widgets under a dialog.

## How

- **The dialog has a surface as large as the window**, in its own layer and below its content, as egui's own `Modal` has. egui's modal layer keeps only the keys from the page. Record 0011 took it to block the pointer too; Bisque's own controls ask which layer is on top, so no test saw it. A layer of its own for the surface was the other way; then the order of the two is one more thing that can go wrong.
- **What a screen reader asks of the page under a dialog is dropped in one place,** the input hook, before any widget sees it. The three checks in the components are gone.
- **Of the overlays that keep the focus inside, only the one that opened last pulls it back.**
- A focus that is given back to something remembers the layer that was in. If that closes in the same frame, what opened it is next in line, as it was for overlays.

The storm: each seed chooses what the page and the dialog hold, then what happens next from what is on the screen: keys, clicks, a finger, the wheel, an input method, a screen reader's requests, the window's size, scale and focus, and an app that removes, disables, moves, opens and closes. Some steps follow each other after one frame. A step names its control, so a list of steps can be played again and shortened: a fault is printed as the fewest steps that show it, as code for a small case.

After every frame: no panic, the lints of `bisque-test`, no id twice, nothing under a dialog changed. At rest: nothing paints; the focus is on something that is there, enabled and not under a dialog; with a dialog open it is somewhere; a key doesn't lose it, and what it moves it to is in view; what is open is controlled by something, and what says it is open has something to control. At the end all is closed and put back, nothing looks pressed, and everything is where it is in a new app.

## Tested

- `combined.rs`, matrix CO1 to CO19. The gate plays 100 storms of 50 steps. 8,000 of them, 1.95 million frames, still had one fault: the first follow-up, met by a right click on another item of a tree whose menu a screen reader had opened (seed 7026).
- 18 planted bugs in `combined`. Five older ones went with the checks in the components that they were about, which the host does for all now.
- 100 storms cost the gate about three seconds: 8,000 took 200 on a GitHub machine.
- Only on GitHub. `storms.yml` itself was not run: GitHub starts a workflow by hand only once it is on `main`. The storms were run by the gate with a larger number for a time.

## Learned

Tried as rules, and no promises:

- *A key never loses the focus.* Not Escape and Enter in egui's own text fields, which let go of it. Not if nothing had the focus before: a dialog the app opened, or a menu a screen reader opened, has nothing to give it back to. Not if the choice removed all that could take it.
- *The focus is in view.* Not after the user scrolled away, nor while a button of the mouse is held in a list, nor in egui's own fields, which don't ask to be scrolled to. An empty TagGroup keeps the focus and has no size if the look paints nothing for it.
- *At rest within two seconds.* egui lets a list a finger threw coast for three seconds, also at its end.
- *Nothing under a dialog changes.* A field that loses the focus to the dialog still takes what was typed. Toasts are above dialogs and may act on the page.

`warn_on_id_clash` and a picture of the text it writes find ids used twice without a hook into egui.

## Follow-ups

- A context menu a screen reader opens on a control without the focus gives it to nothing when it closes; with the mouse the control has it.
- What an egui widget was pressed on before a dialog opened hears of the release under the dialog. egui has no call that ends a press.
- A ScrollArea with the focus that has nothing to scroll any more loses it with the next arrow key.

## References

- Records 0009, 0011, 0055, 0078, 0086, 0095; egui `containers/modal.rs`, `hit_test.rs`, `interaction.rs`; ARIA `aria-modal`, HTML `inert`.
