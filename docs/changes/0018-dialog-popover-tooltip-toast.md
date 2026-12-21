# 0018: Dialog, AlertDialog, Popover, Tooltip, Toast (Phase 2, group 4)

- **Date:** 2026-12-21
- **Phase:** 2, group 4
- **Status:** done in tests; probe checks P20–P21 and the manual screen-reader checklist need a user run
- **Commits:** see `git log -- docs/changes/0018-*`

## What

**`Dialog`** (`bisque-ui`): `Dialog::new` (modal), `Dialog::alert` and `Dialog::popover`. All three sit on the Phase 1 `Overlay`, which already does dismissal, the focus trap, focus return, nesting and animation. `Dialog` adds the parts around it:
- **Trigger:** `.trigger(&response)` gives it `haspopup=dialog` and `expanded`, plus `controls` only while the dialog is in the tree. Focus returns to it.
- **Parts** (`DialogParts`):
  - `title` names the dialog (labelled-by and name).
  - `description` describes it (described-by and description); there can be several.
  - `close` closes it.
  - `cancel` closes it and is the alert dialog's initial focus.
  - `request_close` closes it from your own code.
- **Options:**
  - `.label` names it when there is no title; without either, the trigger names it.
  - `.placement` sets where a popover sits.
  - `.modal` makes a popover modal or a dialog non-modal.
  - `.animation`, `.initial_focus`, `.final_focus` and `.prevent_dismiss` pass through to the overlay.
- **Output:** `DialogOutput` with `dismissed` (Escape, a press outside, focus leaving) and `closed` (a close part was pressed).

**`Tooltip`:**
- **Core** (`bisque_core::tooltip`, pure): the `Tooltip` machine and the `TooltipGroup`.
- **`bisque-ui`:** drives the machine from egui and draws the tooltip in egui's tooltip layer with role `tooltip`.
- While it shows, the trigger is described by it, both as a relation and as text.
- It is hoverable across the gap, and only one shows at a time.

**`Toasts<T>`:**
- **Core** (`bisque_core::toast::ToastQueue`, pure):
  - Newest first, with at most `max_visible` shown.
  - Timers run only while a toast is shown, pause and resume with the time left, and last at least 5 s.
- **`bisque-ui`:**
  - Announcements: polite, or assertive for `Priority::High`.
  - The "Notifications" region, and F6 into and out of it.
  - Each toast is a focusable, non-modal `dialog` (`alertdialog` for high priority).
  - Pause on hover, on focus inside, and while the window is in the background.
  - Escape closes the focused toast; focus then moves to the toast in its place, or back where it was.
  - Close and action parts.
  - Presses on toasts never close a popover.

**Shared overlay fixes:**
- `OverlayOutput::node_id` was `id.with("node")`, a node that never existed. Nothing used it. It is now the content node, and only on frames that node is in the tree.
- A right click (or Ctrl+click on a Mac) outside a modal layer no longer closes it.
- When nothing was focused at open (a screen reader's click doesn't move focus), focus came from the trigger and goes back there.
- The doc of `Overlay::alert_dialog` said Escape doesn't close it. The code was already right (Escape closes, a press outside doesn't); the doc is fixed.

**Strings:** `notifications()` ("Notifications") and `close()` ("Close") were added to `Strings`.

**Probe:**
- The fixture's dialogs now use `Dialog`. The alert lists Delete before Cancel, so P8 also checks that the cancel part takes focus.
- **P20:** the trigger's `haspopup` and expanded state.
- **P21:** the toast region and a toast.

## Why

PLAN.md Phase 2, group 4. A research pass collected the test cases of Radix, Base UI, React Aria and Spectrum, Ariakit and APG for these five components. Where the libraries disagree, we chose:

| Question | Libraries | Ours |
|---|---|---|
| Escape on an alert dialog | Radix, Base UI, APG, Ariakit: closes. (The overlay doc said otherwise.) | Closes; a press outside doesn't |
| Initial focus | Radix, Base UI: first tabbable. RA/S1: the dialog itself | First part; the alert's cancel part; the dialog itself if nothing is focusable |
| Dialog without a title | RAC: named by its trigger | Same |
| Descriptions | Radix/BU: always linked. RA: only for an alertdialog | Always |
| Tooltip delays | Radix 700/300, Base UI 600/400, RA 1500 + 500 | Base UI: 600 ms, warm for 400 ms; configurable |
| Tooltip semantics | Radix, RA: role and describedby. Base UI: neither | Role `tooltip`; the trigger is described while it shows |
| Hovered and focused tooltip | S1: whichever ends first closes it | Same |
| Toast hotkey | RA, Base UI: F6. Radix: F8 | F6 |
| Toast role | RA: alertdialog. Base UI: dialog (alertdialog for high). Radix: status | Base UI |
| Toast timeout | Base UI, Radix: 5 s by default. S1: at least 5 s. RA: none unless given | 5 s by default, at least 5 s; `None` stays |
| Window blur | Base UI, Radix: pause. RA: no | Pause |
| Focus after a focused toast closes | RA: the next toast, else back. Radix: the viewport | RA |
| Visible limit | Base UI 3; RA 1 or all | Caller's choice |

## How

**Dialog** builds an `Overlay` with what it was given, runs the content with `DialogParts`, then writes the parts' relations onto the overlay's content node.
- The cancel part's id is remembered from one frame to the next, because the overlay focuses on the frame after it opens.
- Close parts set `open` to false after the overlay has drawn. The overlay then closes on the next frame and gives focus back, as it does for any app-side close.

**Tooltip.** The pure machine takes one `TooltipFrame` each frame:
- **Inputs:** time; hover (mouse or pen over the trigger, the tooltip, or the strip between them); focus-visible; pressed; Escape; disabled; window focus; warm.
- **Rules:**
  - Focus *arriving* opens it. Focus that stays doesn't reopen it after another tooltip closed it; otherwise the two would take turns.
  - A press, or Escape while open, holds it closed until the pointer and focus have left.
  - Disabled or a background window closes it and holds nothing.
- **Escape** is consumed only while the tooltip shows, so a dialog around it stays open until the second Escape.
- **Group:** state lives in egui's memory (one per window). The tooltip that opens takes the group, and others close on their next frame.
- **Window focus** is read from `WindowFocused` events as well as `focused`, because not every integration updates the latter (kittest doesn't).
- **The trigger's description text** is set as well as `described_by`, because AccessKit doesn't derive one from the other and UIA reads `FullDescription`.

**Toasts.** The app owns `Toasts<T>`: it calls `add` when something happens and `show` every frame.
- **`show`** does the following:
  1. Speaks what was added.
  2. Tracks where focus was before it entered the region.
  3. Handles F6 and Escape.
  4. Pauses or resumes the timers.
  5. Closes the toasts whose time is up.
  6. Draws the region in a foreground `Area`, exempt from outside presses.
- **Escape focus:** egui drops focus on Escape before widgets run, so `show` falls back to the last frame's focus on that frame (the overlay already did this).
- **Waiting toasts:**
  - A toast pushed back into the queue stops its timer and keeps the time it had left.
  - A toast shown by a late tick starts at that tick, so it isn't closed before anyone saw it.

## Tested

**Core.**
- Toast queue: 7 unit tests.
- Tooltip machine: 13 unit tests.
- Two property tests, 2,000 cases each by default; a run at 50,000 per property passes:
  - The toast queue against a model of each toast's shown, unpaused time. It must close exactly when that time reaches the timeout, stay bounded, keep the newest first, and agree on the time left.
  - Tooltip invariants over any input.

**Components.**
- 19 dialog/popover tests, including a model test (6 seeds × 60 random keys, clicks and AT actions).
- 20 tooltip tests, with exact timing on egui's clock.
- 14 toast tests.
- One every-frame check (EF8) over animated dialogs and popovers, a tooltip and a toast.
- The 72 Phase 1 overlay tests still pass.

**Planted bugs:** `phase2-overlays` 33 of 33 caught.
- The first run caught 29 of 32, missing three tooltip plants. They showed three gaps:
  - A touch press masked the touch rule; the case that needs it is a finger dragged onto the trigger.
  - Tooltips closing on leave masked the one-at-a-time rule; the case that needs it is focus on one and hover on another.
  - The gap test's points were inside the trigger.
- Writing the second test found a real bug: focus that stays reopened a tooltip, so the two tooltips took turns. The fix has its own plant.

**The full run of every older plant**, before this group, caught 160 of 160.

**Real bugs found by the tests:**
- `controls` pointed at the dialog on its first, invisible frame. The accessibility lint caught it, and AccessKit panics on that.
- A right click outside closed a modal dialog.
- Focus was lost after a screen-reader click opened and closed a dialog.
- Escape didn't close a focused toast (egui drops focus first).
- The tooltip flip-flop described above.

**Test mistakes fixed:**
- Timing measured in frames while `hover`/`settle` ran an unknown number of them. Timing is now measured on egui's clock.
- One "outside" point landed on the next trigger.
- One model wrongly let a press on a disabled trigger count.

## Learned
- **Count time, not frames.** `settle` runs as many frames as egui asks for, and timers count them. Timing tests now read egui's clock and move the pointer with single events.
- **A missed plant points at a missing scenario as often as at dead code.** All three misses here were real behaviours no test reached. One of the new tests then found a bug.
- **egui's first frame of a new `Area` is invisible.** Anything that points at an overlay's node (`controls`, `described_by`) must wait until the node is in the tree. AccessKit panics on a dangling relation.
- **Relations aren't text.** A described-by relation doesn't give a description in AccessKit; set both.

## Follow-ups
- Toast swipe to dismiss (Base UI, Radix: 50 px), and an F6 alternative for platforms where F6 is taken.
- Popover open on hover (Base UI `openOnHover`, 300 ms; `HoverConfig::POPOVER` exists).
- Close a popover or tooltip when its trigger scrolls away (React Aria `useCloseOnScroll`).
- Tooltip warm-up across windows is per window.
- The probe has no tooltip check: it needs keyboard focus or hover, which UIA alone can't give. The manual NVDA/Narrator checklist covers it.
- The user runs the probe: P13–P21 are new since the last run.

## References
- APG: dialog-modal, alertdialog, tooltip patterns.
- Radix `dialog`, `alert-dialog`, `popover`, `tooltip`, `toast` tests; Base UI `dialog`, `alert-dialog`, `popover`, `tooltip`, `toast` tests and `popupConformanceTests`; React Aria `useDialog`, `useOverlayTrigger`, `useTooltipTriggerState`, `useToastRegion`; RAC `Dialog`, `Popover`, `Tooltip`, `Toast` tests; React Spectrum `DialogTrigger`, `AlertDialog`, `TooltipTrigger`, `ToastContainer` tests; Ariakit dialog and tooltip tests.
- WCAG 2.2: 1.4.13 Content on Hover or Focus, 2.2.1 Timing Adjustable.
