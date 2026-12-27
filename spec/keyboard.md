# Keyboard spec

Every key every Bisque component must handle, based on the WAI-ARIA APG patterns
(`../bisque-refs/aria-practices/content/patterns/`) and React Aria's behavior where APG leaves a choice.
A component is not done until every row for it is covered by a test (PLAN.md §7, Phase 2 "done").

Status: ✅ done and tested · 🔜 planned (phase)

## Rules for every component

| Key / rule | Behavior | Status |
|---|---|---|
| Tab / Shift+Tab | Move to the next / previous control. **One Tab stop per component**; composites (radio group, tabs, toolbar, listbox, menu, tree, grid) are entered once and navigated with arrows. Order = layout order (D6). | ✅ Button, Checkbox, Combobox · 🔜 composites (1–2) |
| Tab at the last control, Shift+Tab at the first | Go round to the other end. In a browser they leave the app for the page around it. | ✅ all, `bisque-web` (0141) |
| Arrow keys on a standalone control | Do nothing (egui's spatial arrow focus is blocked). | ✅ Button, Checkbox |
| The first key | Arrows and Escape are the component's from the first frame it has the focus, whatever gave it the focus. Between plain egui widgets arrows move the focus as egui does. | ✅ all (0103) |
| Focus ring | Shown after keyboard or assistive-technology input, hidden after a pointer press. | ✅ |
| Escape | Closes the top-most open layer only (popup, menu, dialog); otherwise passes through. Never drops focus from a control. | ✅ Combobox, Button, Checkbox · ✅ core layer stack (`layer`) · 🔜 egui wiring (1, step 5) |
| Return focus | Closing a popup/menu/dialog returns focus to what opened it. | ✅ core (`focus_scope`) · 🔜 egui wiring (1, step 5) |
| Disabled items in composites | Stay discoverable (in the tree, marked disabled); never activate. APG lets menu items, tabs and options stay focusable; egui can't focus a disabled widget, so arrows skip them, as React Aria and Radix do. | ✅ Combobox options, menu items, tabs (skipped by arrows) |
| Key repeat | Never activates repeatedly; navigation keys may repeat. | ✅ |
| RTL | Left/Right swap along rows in right-to-left layouts (`Locale::arrow_step`); Up/Down, Home/End never swap; "into" (open submenu, expand) is `inline_end`: Right in LTR, Left in RTL. | ✅ core + ui (0010); used by Phase 2 widgets |
| Typeahead | In lists, menus, trees and selects, typing letters moves to the next item starting with them (1 s buffer, same letter cycles). | ✅ core (`typeahead`) · ✅ Menu · 🔜 other components (2) |

## Per component

### Button ✅
Enter, Space: activate on **release**. Holding does not repeat. Unavailable or busy: takes the focus, the keys do nothing.

### Toggle button ✅
Enter, Space: toggle `pressed`.

### Toggle group ✅
One Tab stop: the pressed one, else the last focused (with several on: the last focused, else the first pressed), else the first. Arrows along the orientation move and press nothing (wrap by default; Left/Right swap in RTL); Home/End. Enter, Space: toggle. A button that goes, also while a popover or dialog opened from it has the focus, leaves it to the next one, or the one before. In a toolbar each button is the toolbar's.

### Link ✅
Enter only (not Space). Ctrl+Enter (Cmd on a Mac), Ctrl+click, middle click: asks the app for it in the background. A disabled link is not focusable.

### Checkbox ✅
Space: toggle (mixed → checked). Enter: does nothing (left for form submission). Read-only: focusable, never changes. "Select all" goes round: all, none, the mix before; disabled ones stay as they are. In a group, one that goes or is disabled, also while a popover or dialog opened from it has the focus, leaves it to the next one, or the one before.

### Switch ✅
Space and Enter: toggle on/off (APG, Radix, Base UI; React Aria leaves Enter to forms). Read-only: focusable, never changes.

### Radio group ✅
Tab: into the group, onto the checked radio (or the first; Shift+Tab too). Down/Right: next radio, **checks it**, wraps, skips disabled. Up/Left: previous, checks it, wraps. Left/Right swap in RTL. Both axes work in any orientation. Ctrl/Alt/Cmd+arrow: nothing; Shift+arrow: moves. Space: check the focused radio (on release). Enter: nothing. Read-only: arrows move focus without checking. A radio that goes, also while a popover or dialog opened from it has the focus, leaves it to the next one, or the one before; that checks nothing.

### Tabs ✅
Tab: into the tab list onto the selected tab (the first enabled one if the selection is disabled), then to the first control in the panel, or the panel itself if nothing in it takes the focus. Left/Right (swapped in RTL; Up/Down only if vertical): previous/next tab, wraps (can be turned off), skips disabled tabs. Home/End: first/last tab. Ctrl/Alt/Cmd+arrow, PageUp/PageDown: nothing. Automatic activation by default; manual mode activates on Enter/Space. A pointer selects on press (primary button, no Ctrl). Closing tabs is the app's (Delete, a close mark): the next tab takes the focus, or the one before the last. So it is while a popover or dialog opened from the tab has the focus; if it was the selected tab, its neighbour is selected too.

### Toolbar ✅
One Tab stop, re-entered on the item focused last. Left/Right (swapped in RTL; Up/Down if vertical): previous/next control, wraps (can be turned off), skips disabled controls. Home/End: first/last. A control that goes, also while a menu or dialog opened from it has the focus, leaves it to the next one, or the one before. Controls inside keep their own keys: a radio group takes the other axis, text fields keep their arrows.

### Disclosure / Accordion ✅
Enter, Space: expand/collapse (on release, once per press). A panel that closes with the focus in it gives it to its header. A screen reader's Expand/Collapse too. Accordion: Tab between headers and open panels; no arrow keys (APG removed them, Base UI deprecated them). Single mode: opening one closes the other; non-collapsible: the open header is announced disabled and stays focusable. A header that goes, also while a popover or dialog opened from it has the focus, leaves it to the next one, or the one before.

### Slider ✅
Right/Up: +step, Left/Down: −step, on any orientation; Left/Right swap in RTL, Up/Down never do. Page Up/Down and Shift+arrow: ± a tenth of the range in whole steps (at least one). Home/End: the thumb's own min/max (a neighbour stops it). Ctrl/Alt/Cmd+arrow: nothing. Held keys repeat. Each thumb is a Tab stop; thumbs never cross. Mouse: of thumbs on one spot, the one that can go the way of the drag moves. AT: Increment, Decrement, SetValue (number or text), Focus.

### Number field / Spin button ✅
Up/Down: ± step. Shift+Up/Down and Page Up/Down: ± a page (a tenth of the range in whole steps when bounded, else 10 steps). Home/End: min/max when there is one, else the caret. Ctrl/Alt+arrow: nothing. Held keys repeat. Typing: keys that can't make a number are refused (a minus only when the minimum allows it); Enter and leaving the field commit (snap to the step, clamp; garbage reverts; empty = no value). Keyboard focus selects the text. Buttons: not Tab stops, step on press (a finger: when lifted, not if it scrolled), repeat after 400 ms (touch 600) every 60 ms, disabled at the limits, also those of what is typed; a mouse press leaves the caret in the field. Wheel: only while focused and over it; Ctrl+wheel ignored. AT: Increment, Decrement, SetValue; Click on the buttons.

### Meter / ProgressBar ✅
No keys: not focusable (APG meter; ARIA progressbar). Read by a screen reader in reading order: name, role, value text (a percentage by default).

### Dialog / Alert dialog ✅
Tab/Shift+Tab: cycle **inside** the dialog (trap). Escape: close (alert dialogs too, as in APG, Radix, Base UI and Ariakit; a press outside closes a dialog but not an alert dialog, and a right click outside closes neither). On open, focus goes to the first focusable part (Radix, Base UI), the cancel part of an alert dialog (APG, Radix, Ariakit), or the dialog itself when nothing inside can take focus; so too when the focused part goes or is disabled. On close, focus returns where it came from, or to the trigger when nothing was focused (a screen reader's click). The trigger: `haspopup=dialog`, expanded, `controls` while open. Page Up/Page Down: scroll it when it is higher than the window and nothing inside used the key (popovers too).

### Popover ✅
Enter/Space on the trigger: toggle (a press on the trigger while open closes it). Focus moves to its first part. Escape: close, focus returns to the trigger. Tab: moves through its content; Tab past the end closes a non-modal popover and focus goes to what follows the trigger. A press outside closes it. If the control with the focus goes or is disabled, the popover itself has the focus: Tab goes on to its first part (out of it if there is none), Shift+Tab to what is before the trigger, Escape closes it. Modal popovers trap Tab like a dialog.

### Hover card ✅
Opens after 600 ms of hover, or of keyboard focus on its trigger; the focus stays. Tab goes into it, from its last part to what follows the trigger; Shift+Tab from its first part back to the trigger. If the control with the focus in it goes, the card has the focus and stays open. Escape closes it (the focus moves only if it was inside), and it stays closed until pointer and focus have left. Enter on the trigger does what the trigger does. Touch never opens it, so nothing may be reachable only there. A press on text in it leaves the focus nowhere; it then stays until the pointer leaves it, a press outside or Escape.

### Tooltip ✅
Shown at once when keyboard focus arrives on its trigger (not on focus from a click), and after 600 ms of hover (at once within 400 ms of another tooltip). Escape: hide it without moving focus; the Escape goes no further (a dialog around it stays open). Activating the trigger (click, Enter, Space) hides it. Hidden by Escape or a press, it stays hidden until the pointer and focus leave. Hoverable: the pointer can cross to it (WCAG 1.4.13). Touch never shows it. One at a time; of nested triggers the innermost shows its own. A key pressed after a click doesn't show it. A disabled trigger shows it only if asked to (`on_disabled`), and then has the text as its description at all times. Never focusable.

### Menu button / Menu / Submenu / Context menu ✅
On the button: Enter, Space, Down: open, focus the first item. Up: open, focus the last item. A mouse press opens at once with no item focused (focus stays on the button; Down/Up then go to the first/last item, letters search); pressing again closes. Press, drag onto an item and release: chooses it. A touch opens on release.
In the menu: Down/Up: next/previous item (wraps by default; `wrap(false)` stops). Home/End: first/last. Disabled items are skipped by keys and typeahead, as in React Aria and Radix (egui can't focus a disabled widget), and stay in the tree for screen readers. Letters: typeahead (1 s; same letter cycles; Space is part of a search in progress). The pointer moving onto an item focuses it, without a ring. Enter, a click or a screen reader's click: choose, close, focus back on the button. Space: the same, except that checkbox and radio items change and the menu stays open (APG). Escape: close, focus back on the button. Tab / Shift+Tab: close, and move on as if the menu followed its button. A press outside: close.
Escape closes only the innermost menu; choosing anywhere closes them all.
If the current item goes or is disabled, the next one becomes current (else the one before). A menu longer than the window scrolls to the current item. One with items wider than the window opens where they start; the wheel, not the keys, shows the rest.
With a search field (`MenuParts::search`) the field keeps the focus: Up/Down move through the items and stop at the field between the ends, Enter chooses, Home/End and keys with modifiers are the text's (without text and with a current item, Home/End go to the first/last). Right (Left in RTL) at the end of the text opens a submenu, Left (Right in RTL) at the start closes one. Tab closes it and moves on, Shift+Tab goes back to the button.
Submenu item: Right (Left in RTL), Enter, Space: open, focus its first item. A click opens with no item focused. Resting the pointer 100 ms opens it; moving towards it across other items keeps it open, and those items don't take focus (safe triangle). Pausing on the way (40 ms), turning away, or crawling closes it, and the item under the pointer becomes current. In the submenu: Left (Right in RTL) or Escape: close it, focus its item. Left in the top menu does nothing. Moving focus to another item of the parent closes it.
Context menu, on its target: a right-click (on release) or a long press opens it at the pointer with no item focused; Shift+F10, the Menu key or a screen reader's "show context menu" open it at the target on its first item. Down/Up from the target go in; then as Menu. Escape: close, focus back on the target.

### Menubar ✅
`Menubar::vertical`: Up/Down: previous/next menu. Right (Left in RTL): open the menu on its first item; the other arrow closes it, one level at a time.
One Tab stop (the last item used). Left/Right: previous/next menu, skipping disabled ones, wrapping by default (mirrored in RTL). Home/End: first/last. Down, Enter, Space: open the menu on its first item; Up: on its last. A click opens it with focus on the bar; moving the pointer along the bar while a menu is open switches to the menu under it (hovering alone opens nothing). With a menu open: Left/Right on the bar open the neighbouring menu; Left in a top menu and Right on an item without a submenu (also deep in a submenu) open the neighbouring menu on its first item; Right on a submenu item opens the submenu. Escape: close the menu (the innermost submenu first), focus its bar item. Choosing: close, focus the bar item. Tab: close, move on. A title that goes, also with its menu open, leaves the focus to the next one, or the one before, and opens nothing; an open menu stays when other titles come or go. Then everything under Menu.

### Listbox ✅
One Tab stop: the list. It enters on the selected option (single selection), else where it was, else on the first selected or first enabled option. The current option is the list's `aria-activedescendant`.

| Key | Behavior |
|---|---|
| Down / Up | Next / previous option; skips disabled, stops at the ends (`wrap` optional). Horizontal lists take Left / Right too, mirrored in RTL. |
| Home / End | First / last option. |
| Page Down / Page Up | By the number of options in view. |
| Left / Right | With an option wider than the list (`show_rows`): scroll sideways. In a toolbar they are the toolbar's. |
| Space | Select or deselect the current option; part of the search while one runs. |
| Enter | As Space; with `actions`, run the option's action. |
| Shift+arrow, Shift+Page | Extend the range (multiple). |
| Ctrl+Shift+Home / End | Extend the range to the first / last option (multiple). |
| Shift+Space | Select from the last selected option to the current one (multiple). |
| Ctrl+A | Select all (multiple; passes through otherwise). |
| Escape | Clear the selection; passes through when there is nothing to clear. |
| Typing | Next option starting with the text. |
| `follow_focus` | Moving selects only the option moved to; Ctrl+arrow moves without selecting, Ctrl+Space toggles. |
| AT actions | Click selects or deselects, Focus makes an option current. |

### Select ✅
| Key | Behavior |
|---|---|
| Closed: Enter, Space, Down, Alt+Down | Open on the chosen option, else the first. |
| Closed: Up, Alt+Up | Open on the chosen option, else the last. |
| Closed: Home / End | Open on the first / last option. |
| Closed: typing | Choose the next option starting with the text, without opening (single selection only). |
| Closed: Left / Right | Choose the option before / after (single selection only; the first when nothing is chosen). In a toolbar they are the toolbar's. |
| Closed: Delete, Backspace | Empty it, with `clear_button` and something to clear. |
| Open: arrows, Home, End, Page Down / Up, typing | As Listbox: move, choosing nothing. |
| Open: Left / Right | With an option wider than the list, and no search field: scroll sideways. |
| Open: Enter, Space | Choose and close; with multiple selection toggle and stay open. |
| Open: Alt+Up | As Enter. |
| Open: Tab / Shift+Tab | Choose the current option (single), close, move on. |
| Open: Escape | Close, choosing nothing. |
| Open, multiple: Shift+arrows, Shift+Space, Ctrl+A | As Listbox. |
| AT actions | Click, Expand, Collapse on the trigger; Click, Focus on options. |
| With a search field: typing, Left, Right, Home, End, Backspace, Ctrl+A, Space | The field's. The first match is current; without a search the chosen option. |
| With a search field: Up, Down, Page Up / Down, Enter, Alt+Up, Tab | The list's, as above. Choosing one of several empties the search. |
| With a search field: Escape | Close, dropping the search. During an IME composition all keys are the IME's. |

### Combobox ✅
| Key | Behavior |
|---|---|
| Down | Closed: open the full list, highlight the selected option or the first. Open: next option (skips disabled; stops at the end, wrap optional). |
| Up | Closed: open, highlight the selected option or the last. Open: previous option. |
| Alt+Down | Open without moving the highlight. |
| Alt+Up | Close. |
| Page Down / Page Up | Move the highlight by a page. |
| Enter | Choose the highlighted option and close. Closed list: passes through (form submit). With custom text and no highlight: close, keep the text and pass through. |
| Tab / Shift+Tab | Choose the highlighted option, then focus moves on as usual. |
| The button, with a mouse | Opens on the way down: press, drag to an option and release to choose it. Released elsewhere it closes; near the button it stays. |
| A press in the text while open | As a caret key: the highlight is dropped. |
| Escape | Open: close and restore the selected option's text. Closed: restore the text; passes through when there is nothing to undo. |
| Left / Right / Home / End | Move the text caret; the highlight is dropped. A list wider than the window scrolls sideways with the wheel only. |
| Typing | Filter and open the list (optionally highlight the first match). Emptying the text clears the selection. |
| AT actions | Expand/Collapse on the input, Click/Focus on options, Click on the trigger. |

With **multiple** selection (React Aria, Base UI) these differ:

| Key | Behavior |
|---|---|
| Enter | Choose the highlighted option, or drop it if it is chosen. The list stays open on it; the typed text is emptied. No highlight: close. |
| Tab / Shift+Tab | Choose nothing; close and move on. |
| Escape, Alt+Up, the trigger | Close and empty the text (custom values: keep it). The choice stays. |
| Down / Up on a closed list | Open on the first chosen option. |
| Typing | Emptying the text never changes the choice. |

With **chips** (Base UI). They are no Tab stop:

| Key | Behavior |
|---|---|
| Left at the start of the input's text (Right in RTL) | Go to the last chip; the list closes. |
| Backspace in the empty input | Remove the last chip. |
| On a chip: Left / Right, Home / End | Move among the chips; the arrow past the last one goes back to the input. |
| On a chip: Delete / Backspace | Remove it; go to the next chip, else the previous, else the input. |
| On a chip: Enter, Space, typing | Back to the input; a typed character lands there. |
| On a chip: Down / Up | Back to the input, and open the list. |
| A press on a chip or its button | Focus the input; an open list stays open. |

With these set (Combobox and Autocomplete):

- **`read_only`** (Base UI): the list opens and the arrows look through it. Enter, Tab, clicks and typing change nothing; Backspace and Left don't reach the chips.
- **`clearable`**: the button is no Tab stop; a press empties the value and focuses the input. Deleting the text does the same by keyboard.
- **`open_on_click`**: a press in the input opens the list; another one leaves it open.

## Autocomplete

A Combobox whose text is the value (Base UI, React Aria `SearchAutocomplete`). Only the differences:

| Key | Behavior |
|---|---|
| Enter | A suggestion is highlighted: fill it in and close. None: close, and the key goes on to the app (`submitted`). |
| Escape | Close and keep the typed text. On a closed list it goes on to the app. |
| Tab / Shift+Tab | Keep what the field shows; close and move on. Never chooses. |
| Down / Up on a closed list | Open the whole list on the suggestion the text names, else the first / last. |
| Down / Up / PageDown / PageUp, inline | Also show the suggestion in the field. The value stays the typed text until Enter, Tab, a caret key, an edit or leaving accepts it; Escape puts the typed text back. |
| Typing | The list shows only with a match; emptying the text closes it. |
| Typing, with `complete_typing` | Also completes the text with the first suggestion if it starts with it, and selects the rest, which the next letter replaces. Deleting completes nothing. Tab, a caret key or leaving takes the completion; Escape and hovering another suggestion put the typed text back. |

## SearchList ✅

A search field over a list that is always there. One Tab stop: the field. The first match is current.

| Key | Behavior |
|---|---|
| Typing, Backspace, paste, Space | The text's. The first match becomes current. |
| Down / Up | The next / previous option; stops at the ends, or goes around with `wrap`. |
| Home / End, Page Down / Page Up | In the list, not in the text: first / last, a page of the rows in view. |
| Left / Right | The text's, also right-to-left. The current option stays. |
| Enter | Run the current option (`chosen`), once while held. While `loading` it waits up to a second for the answer; any other key calls it off. With nothing to choose it is the app's. |
| Ctrl+Enter (Cmd on a Mac) | With `second_action`: its second action. Without: the app's. |
| Escape | Clears the text. Without a text it is the app's or the dialog's; held down it doesn't go on to that. |
| Tab / Shift+Tab | Leave. Nothing is chosen. |
| Other keys with modifiers | The text's or the app's. |

### Tree ✅
One Tab stop: the tree. It enters on the selected node, or the closed one around it (single selection), else as Listbox. The current node is the tree's `aria-activedescendant`. Only nodes whose parents are all open show.

| Key | Behavior |
|---|---|
| Down / Up, Home / End, Page Down / Up, typing | As Listbox, among the nodes that show. Nothing opens or closes. |
| Right (Left in RTL) | A closed parent: open it. An open one: go to its first child. An end node: passes through. |
| Left (Right in RTL) | An open parent: close it. Otherwise go to the parent; a closed or end root: passes through. |
| `*` | Open the current node and all its siblings; passes through when none is closed. |
| Space, Shift+Space, Shift+arrows, Ctrl+Shift+Home / End, Escape, `follow_focus` | As Listbox. A range runs over the nodes that show. |
| Ctrl+A | Select the whole tree, closed nodes too (multiple). |
| Enter | Select, or with `actions` run the node's action. Without selection and actions: open or close a parent, run any other node's action (Space too). |
| AT actions | Click, Focus, Expand and Collapse on nodes. |

- Closing a parent around the current node makes the parent current, also when the app closes it.
- The toggle opens and closes with the pointer. It is no Tab stop and isn't in the tree: the node says it is expanded.
- Controls in the current node are the next Tab stops; those in other nodes are none. Shift+Tab from the first of them, Escape, and Enter that ends a field go back to the node.
- `keep_on_escape(true)` leaves Escape for what is around the tree (also in Listbox, Grid and TagGroup).

### TagGroup ✅
React Aria; there is no APG pattern. The first Tab stop is the group, on the selected tag or the first; the second is the current tag's remove button. The current tag is the group's `aria-activedescendant`. An empty group is no Tab stop.

| Key | Behavior |
|---|---|
| Right / Left (swapped in RTL), Down / Up | The next / previous tag; round at the ends. |
| Home / End, typing | As Listbox. |
| Delete / Backspace | Remove the current tag; if it is selected, all selected ones. Holding it goes on. The tag in its place becomes current, else the one before; after the last one the group keeps focus. |
| Space, Enter, Ctrl+A, Escape, Shift with a move, `follow_focus` | As Listbox, if tags can be selected or have an action; otherwise they pass through. |
| Space, Enter on the remove button | Remove that tag only. The other keys work there as on the tag. |
| AT actions | Focus on tags, Click on the remove button; Click on tags that do something. |

### Grid ✅
One Tab stop: the grid. It enters on the selected row (single selection), else where it was, else on the first row; the column stays. The current cell is the grid's `aria-activedescendant`.

| Key | Behavior |
|---|---|
| Right / Left (swapped in RTL) | The next / previous cell; stops at the edges. |
| Down / Up, Page Down / Page Up, typing | As Listbox, by row; the column stays. Up from the first row goes to the header if a column sorts or can be resized; Down comes back. |
| Home / End | The first / last cell of the row. With Ctrl: of the grid's first / last row. |
| Space, Enter in the header | Sort by the column; again: the other way round. A column that doesn't sort: nothing. |
| Space, Shift+Space, Shift+Up / Down, Ctrl+Shift+Home / End, Ctrl+A, Escape, `follow_focus` | As Listbox, on rows. Moving sideways never selects. |
| Enter | A cell with controls or that can be edited: go into it. Otherwise select, or run the row's action (`actions`, or no selection). |
| F2 | Go into the cell; passes through when there is nothing in it. |
| AT actions | Click and Focus on cells and headers. |

In a cell:

| Key | Behavior |
|---|---|
| Tab / Shift+Tab | The cell's next / previous control; past the last one out of the grid, before the first one back to the cell. |
| F2 | Back to the cell; an edit is kept. |
| Escape | Back to the cell; an edit is given up. |
| Everything else | The control's. |

Resizing a column (`Column::resizable` with `Grid::widths`): F2 on its header goes to its handle, Enter too if the column doesn't sort. A header with controls of its own: to those first, Tab goes on to the handle. On the handle:

| Key | Behavior |
|---|---|
| Right / Left (swapped in RTL), Up / Down | The edge moves by 10 points; Up makes the column wider. |
| Shift with an arrow, Page Up / Page Down | By 50 points. |
| Home / End | The least / the most width; End does nothing if there is none. |
| Space | Fit the column to its header and the rows in view (and to `content_width`). |
| Enter, F2 | Back to the header; the width is kept. |
| Escape | Back to the header with the widths from before. During a drag: give the drag up. |
| Tab / Shift+Tab | The width is kept, the focus goes on. |
| AT actions | Focus, Increment, Decrement, SetValue; Click fits. |

### Calendar ✅
One Tab stop for the days, also of several months: the first month's grid. It enters on the chosen date, else where it was, else on today, or the nearest day within the limits. The current day is the grid's `aria-activedescendant`. The previous and next buttons are Buttons.

| Key | Behavior |
|---|---|
| Right / Left (swapped in RTL) | The next / previous day, across weeks and months. |
| Down / Up | The same day of the next / previous week. |
| Home / End | The first / last day of the week. With Ctrl: of the month. |
| Page Down / Page Up | The same day of the next / previous month; with Shift: year. In a shorter month its last day; the day comes back in a longer one. |
| Space, Enter | Choose the day. Held down: once. An unavailable day, or read-only: nothing. |
| All of them | Stop at the minimum and maximum. |
| Others, and with Alt or Ctrl | Pass through. |
| AT actions | Focus on days, Click on days that can be chosen. |

A range (`Calendar::range`), where that is different:

| Key | Behavior |
|---|---|
| Space, Enter | Begin a range on the current day and go to the next one, else the one before; the second time finish it. Held down: once. |
| The others above | Extend what was begun, up to the next unavailable day. |
| Escape | Give up what was begun, also on the calendar's buttons, with its repeats. Else: pass through. |
| Tab / Shift+Tab out of the calendar | Choose what is shown, or give it up (`give_up_on_leave`). |

### Text field ✅
The text's own keys are those of egui's `TextEdit`.

| Key | Behavior |
|---|---|
| Tab / Shift+Tab | Out of the field, also from several lines. Into a line: its text is selected. |
| Enter | One line: submit, once while it is held; a password that is shown is hidden. Several lines: a new line. |
| Escape | A search with text: empty it. Else: pass through; the focus stays. |
| Space, Enter on the button that shows a password | Show or hide it. The focus stays on the button; with the pointer it stays in the text. |

### Colour ✅
The area for two numbers is one Tab stop: the slider in it that had the focus last.

| Key, in the area | Behavior |
|---|---|
| Left / Right (swapped right-to-left) | The number across, by a step. |
| Up / Down | The number up, by a step. |
| Shift+arrow | By a page (10; hue 15; red, green and blue 17). |
| Page Up / Page Down | Up / down by a page. |
| Home / End | To the left / the right by a page. |

A colour slider has the keys of a slider, with the page of its number. On a wheel all arrows go round, from 359° on to 0°; Home and End go to 0° and 359°. In the field for `#hex`, Enter and leaving it take over what was typed; what is no colour goes back.

### Drag and drop ✅
While something is dragged by the keyboard, no other key does anything.

| Key | Behavior |
|---|---|
| Enter / Space, on something to drag | Picks it up, and goes to the place around it or the nearest. |
| Tab, Down / Shift+Tab, Up | To the next / previous place that takes it, by way of where it came from. |
| Home / End | To the first / last place. |
| Enter / Space, on a place | Drops it there. Where it came from: calls it off. |
| Escape | Calls it off. By mouse too. |

In a `Sortable` nothing picked up, Up, Down, Home and End go from row to row; it is one Tab stop.

### Code field ✅
One Tab stop. A box is marked, no further than the first empty one.

| Key | Behavior |
|---|---|
| A character | Goes into the box marked, over what is there; on to the next box. |
| Left / Right (in every language) | The box beside. With Ctrl: the first / the last. |
| Home, Up / End, Down | The first / the last box to fill. |
| Backspace | Take the character away and go back; in an empty box: the one before. With Ctrl: all. |
| Delete | Take the character away and stay. What follows moves up. |
| Ctrl+A | Mark all: the next character replaces it, Backspace takes it away. |
| Ctrl+C, X, V | The whole code (not a masked one). Pasting goes on from the box marked; a whole code replaces all. |
| Enter | Submit. |
| Escape, Tab | Pass through. |

### Button group ✅
Each button is a Tab stop with its own keys.

### Date field ✅
Each part, month, day and year in the order of the language, is a Tab stop and a spin button.

| Key | Behavior |
|---|---|
| Tab / Shift+Tab | The next / previous part, then out of the field. |
| Right / Left (swapped where the date is written from right to left, as in Arabic) | The part beside. At the ends: nothing. |
| Up / Down | One more / one less; from the last number to the first. An empty part becomes that of the placeholder. |
| Page Up / Page Down | Two months, seven days, or to the next year that can be divided by five. |
| Home / End | The smallest / the largest number. |
| Digits | Go in; to the next part when no further one fits. A separator goes there earlier. |
| Backspace, Delete | Take the last digit away; in an empty part, go to the one before. |
| Ctrl+C, X, V | The whole date. Digits are pasted into the part. |
| Enter, Escape, and with Alt or Ctrl | Pass through. |
| AT actions | Focus, Increment, Decrement, SetValue on each part; Click focuses it. |

### Date picker ✅
A Date field, then the button that opens the calendar. In the calendar the keys are those of Calendar.

| Key | Behavior |
|---|---|
| Alt+Down, Alt+Up in the field or on the button | Open the calendar, with the focus on the days. |
| Enter, Space on the button | Open it. |
| Enter, Space on a day | Choose it and close. The focus goes back to where it was. |
| Tab / Shift+Tab in the calendar | Round: the previous and next buttons, the days. |
| Escape | Close it. The next one is for a dialog around it. |

### Date range picker ✅
Two Date fields, then the button. The keys are those of Date picker, and in the calendar those of a range in Calendar.

| Key | Behavior |
|---|---|
| Left / Right, at the end of a field | Go on in the other field. |
| Digits, after the last part of the first day | Go on in the last day. |
| Backspace in the empty first part of the last day | Go back to the first day. |
| Enter, Space on a day | The first time it begins a range, the second time it chooses it and closes. |
| Escape in the calendar | Give up the range that was begun. The next one closes the calendar. |

### Toast ✅
Announced without taking focus: politely, or assertively for high priority. F6: move to the "Notifications" region; F6 inside it: the next group of toasts if there are several, then back where focus was (ignored with no toasts). Shift+F6: the same the other way round. Tab from the region: each toast (focusable), then its buttons. Escape: close the focused toast; focus moves to the toast now in its place, or back where it was when none is left (closed with the mouse: back at once). Shift+Tab from the region: back where F6 came from; Tab past the last part: on from there. All of it also while a modal dialog is open, whose own Tab passes the toasts. Timers pause while the pointer is over the toasts, focus is in them, or the window is in the background.

### Scroll area ✅
A Tab stop while there is something to scroll (as in Chromium and Base UI); if that ends while it has focus, it keeps it until Tab. While it has focus:

| Key | Behavior |
|---|---|
| Arrows | Scroll by a line (40 points unless the app says otherwise). |
| Page Down / Page Up, Space / Shift+Space | Scroll by a page: the view, less an eighth (at most 40 points). |
| Home / End, also with Ctrl | To the start / end. |

- An area that only scrolls sideways uses the page keys, Home and End along the line; they are mirrored in RTL. The arrows are not: Left is left.
- A key that can't move it any further goes on to the app.
- Tab to a control in it scrolls that control into view.
