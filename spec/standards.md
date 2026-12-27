# Standards conformance: requirement by requirement

What each standard asks of the parts built so far, where Bisque meets it, and the test that proves
it. Test IDs are rows in `spec/test-matrix.md`.

- **Status:**
  - ✅ met and tested
  - ⚠️ met with a documented deviation
  - 🔜 belongs to a component not built yet (Phase 2)
  - ➖ the app's responsibility
- **Kept in step:** when a component lands, its section moves from 🔜 to ✅ with test IDs.
- **Sources:**
  - WCAG 2.2 (w3.org/TR/WCAG22)
  - WAI-ARIA 1.2 (w3.org/TR/wai-aria-1.2)
  - ARIA Authoring Practices Guide (APG), with the regression tests in `bisque-refs/aria-practices/test/tests`
  - React Aria, Radix, Base UI, Floating UI and Ariakit test suites, cloned in `bisque-refs`

## WCAG 2.2 success criteria

| SC | Requirement | Status | Where / tests |
|---|---|---|---|
| 1.3.1 Info and Relationships | Roles, names, states and relations in the tree (`controls`, `active_descendant`, `described_by`, position in set) | ✅ | A11y builder (U1–U5); lint on every battle-test frame; C15, C21, O7, O27 |
| 1.4.13 Content on Hover or Focus | Dismissable (Escape), hoverable, persistent | ✅ | H12, H13; matrix "Tooltip" (0018), HC1 to HC4 (0053) |
| 2.1.1 Keyboard | Everything works by keyboard | ✅ | P*, C*, O1–O3, O17, SA9, FK* |
| 2.1.2 No Keyboard Trap | Escape and Tab leave every non-modal layer; a modal releases on close | ✅ | O3, O9, O17, O23 (storms: never stuck), WE10 (out of the app, in a browser) |
| 2.4.3 Focus Order | Focus moves into overlays, wraps in a modal, returns to the trigger; a popover sits after its trigger in Tab order | ✅ | O1, O2, O3, O13, O17, O29–O33 |
| 2.4.7 Focus Visible | Restored focus shows the ring after keyboard use, not after the mouse | ✅ | O28 |
| 2.4.11 Focus Not Obscured (Minimum) | Focus is never left on the page under a modal; a focused control scrolls into view; a popup that stays without its anchor stays in the window; every row of a popup with too little room comes into view | ✅ | O5, O25, O26, SA12, AN6, PL6 |
| 1.4.10 Reflow | In 320 by 256 points popups are in the window; text in them wraps, and content that is wider scrolls sideways | ✅ but a menu, and a Combobox or Autocomplete list wider than the window, scroll sideways with the wheel only (they open where the text starts), and a Combobox look that says no `option_width` cuts wide options off | OL1, OL2, PL3, PL6, PL9 to PL13, WO1 to WO9 |
| 2.5.7 Dragging Movements | What is dragged can also be done without: a column is resized by keys and by an assistive technology, and fitted by a double press | ⚠️ a single pointer that can't drag or press twice has only what the app offers (`ColumnWidths::set`); other widgets are not listed here yet | COL2, COL9, COL11 to COL13, COL17 |
| 2.5.8 Target Size (Minimum) | Hit targets of at least 24×24, or spaced so the 24 circles don't intersect | ✅ lint rule (opt-in: `Lint::target_size(24.0)`) · ✅ every target in the gallery · ➖ sizes are the app's (later Gesso's) | LT7–LT11, GA15–GA17 |
| 3.1.2 Language of Parts | Announcements carry their language | ✅ | L9 |
| 4.1.2 Name, Role, Value | Dialogs named; alert dialogs described; combobox and listbox semantics | ✅ | O7, O27, C15, lint |
| 4.1.3 Status Messages | Live regions present before use, polite/assertive, cleared, repeats spoken, still exposed under a modal | ✅ | A1–A7, O40; heard through the virtual screen reader: SR8, SS5, SS7 |

## WAI-ARIA 1.2 rules we enforce

| Rule | Status | Where |
|---|---|---|
| `dialog` and `alertdialog` need an accessible name | ✅ | lint (LT1), O7 |
| `aria-modal` only on dialogs, and only while the page is really inert | ✅ | lint (LT3), O5, O21 |
| `aria-posinset` within 1..`aria-setsize` | ✅ | A11y builder (U4), lint |
| `aria-valuenow` and the range are numbers (never NaN), min ≤ max, step > 0 | ✅ | A11y builder (U5) |
| `aria-activedescendant` refers to an existing, enabled descendant | ✅ | lint, C21 |
| `aria-controls` refers to existing nodes | ✅ | lint |
| Live regions are not hidden | ✅ | lint (LT4) |
| `aria-expanded` things offer Expand / Collapse (Windows gives them no Invoke) | ✅ | lint (LT12), AE1–AE7 |
| Inert content takes no AT actions (`aria-modal` / `inert`) | ✅ | O26, O38 (click, focus, increment are dropped) |

## APG: Dialog (Modal)

| Requirement | Status | Tests |
|---|---|---|
| On open, focus moves to an element inside | ✅ | O1, O29 (also when opened with the mouse) |
| Focus goes to the element that suits the content (`initial_focus`) | ✅ | O30 |
| With nothing focusable, the dialog itself takes focus | ✅ | O25 |
| Tab / Shift+Tab cycle inside and wrap; disabled widgets are skipped | ✅ | O2, O31 |
| Escape closes | ✅ | O3, O9 |
| On close, focus returns to the invoking element (Escape, close button, app close, outside press) | ✅ | O3, O13, O32 |
| If the invoking element is gone, focus goes to a logical place (the chain of overlays, the grid or tree whose row it was in, its neighbour in a toolbar, menubar, tab list, toggle group, radio group, checkbox group or accordion, the tag group or popover it was in, or nowhere, without breaking anything) | ✅ | O33, O34, AN8, AN10 to AN13, BR3, PP8 |
| Focus doesn't fall onto the page when the focused element inside goes away; a popover that isn't modal takes it itself | ✅ | O35, DG20, PP5 to PP7 |
| `role=dialog`, name, `aria-modal` | ✅ | O7 |
| Optional `aria-describedby` (`Overlay::description`) | ✅ | O27 |
| The page below is inert to pointer, keyboard, wheel and assistive technology, egui's own widgets on it too | ✅ but what egui's widget was pressed on before the dialog opened hears of the release | O5, O26, O38, O39, CO3, CO15, CO16 |

## APG: Alert Dialog

| Requirement | Status | Tests |
|---|---|---|
| Everything a modal dialog requires | ✅ | as above |
| `role=alertdialog` | ✅ | O8 |
| **`aria-describedby` on the alert message (required)** | ✅ | O27; lint (LT2) fails without it |
| Escape closes it (APG's alert dialog uses the modal dialog's keyboard rules; Radix and React Spectrum agree) | ✅ | O8 |
| An outside press doesn't close it (Radix AlertDialog) | ✅ | O8 |
| Focus starts on the least destructive action | ➖ app: `initial_focus` | O30 shows how |

## APG: Combobox with list autocomplete

| Requirement | Status | Tests |
|---|---|---|
| `role=combobox` (editable), `aria-expanded`, `aria-autocomplete=list`, `aria-haspopup=listbox` | ✅ | C15 |
| `aria-controls` on the input while open | ⚠️ only while open (ARIA 1.2 allows it; the APG example sets it always) | lint |
| `aria-activedescendant` on the highlighted option | ✅ | C21 |
| The button is out of the Tab order, named, has `aria-expanded`, and controls the list | ✅ | C5, O41 |
| Down / Alt+Down / Up / Enter / Escape (twice) / PageUp / PageDown | ✅ | C1, C3, C4 |
| Left / Right / Home / End / editing keys stay in the input | ✅ | C2, C6, C7 |
| An outside click closes the list; inside a dialog, clicking an option is inside the dialog | ✅ | C8, O15 |
| The option count is announced, translated, with correct plurals | ✅ | L8 |
| `aria-selected` on the highlighted option | ⚠️ we mark the chosen value (React Aria does the same); the highlight is announced through `aria-activedescendant` | — |
| `aria-readonly`, `aria-required`, `aria-invalid`, `aria-describedby`; `aria-busy` on the list while loading | ✅ | CBS3, CBS8 |
| Multiple selection (not in the APG): `aria-multiselectable`, `aria-selected`, the choice as the input's description | ✅ | CM1, P29 |
| Grouped options: `role=group` with a name | ✅ | CM9 |
| `aria-autocomplete` = `list`, `both`, `inline` or none, as the Autocomplete works | ✅ `both` and `inline` fill in the highlighted suggestion (Base UI); with `complete_typing` also while typing, with the rest selected (APG) | AC2, CR14 |
| Autocomplete: suggestions have no `aria-selected` (nothing is selected; optional in ARIA 1.2) | ✅ | AC1, P30 |

## APG: Listbox

| Requirement | Status | Tests |
|---|---|---|
| `role=listbox`, named; `role=option` with `aria-selected`; `aria-multiselectable` | ✅ | LB1, P27 |
| Focus on the list, `aria-activedescendant` on the current option | ✅ | LB4, P27 |
| Entering: the selected option, else the first; entering selects nothing | ✅ | LB4 |
| Down, Up, Home, End, typeahead | ✅ | LB5, LB12 |
| Multiple, recommended model: Space toggles, Shift+arrow, Shift+Space, Ctrl+Shift+Home/End, Ctrl+A | ✅ | LB8, LB9 |
| Multiple, alternative model: moving selects, Ctrl+arrow moves only, Ctrl+Space toggles | ✅ | LB10 |
| Ctrl+A again deselects all | ⚠️ optional; Escape does it (React Aria) | LB8 |
| Grouped options: `role=group` with a name; `aria-posinset`, `aria-setsize` when not all are in the tree | ✅ | LB2, LB25 |
| Horizontal lists: `aria-orientation`, Left / Right | ✅ | LB13 |
| Disabled options stay in the tree and can't become current | ⚠️ the APG lets them take focus; React Aria and Radix skip them | LB1, LB5 |
| No controls inside options | ➖ app: options are read by their label only | — |

## APG: Tree View

| Requirement | Status | Tests |
|---|---|---|
| `role=tree`, named; `role=treeitem`; children in a `role=group` inside their parent | ✅ | TR1, TR2, P32 |
| `aria-expanded` on parents only | ✅ | TR1, P32 |
| `aria-selected` on every node that can be selected; `aria-multiselectable` | ✅ | TR1 |
| `aria-level`, `aria-posinset`, `aria-setsize`, right also when not all nodes are in the tree | ✅ | TR1, TR22, P32 |
| Focus on the tree, `aria-activedescendant` on the current node | ✅ | TR3 |
| Entering: the selected node, else the first | ✅ or the closed node around the selected one | TR3 |
| Right, Left, Down, Up, Home, End, typeahead, `*` | ✅ | TR4–TR8 |
| Enter performs the default action | ✅ | TR9–TR11 |
| Multiple selection, both models | ✅ | TR12, TR13 |
| Ctrl+A selects all nodes, closed ones too | ✅ | TR12 |
| Horizontal trees: `aria-orientation` | ➖ not offered | — |
| No controls inside nodes (that is a treegrid) | ➖ app: nodes are read by their label only | — |

## APG: Grid (data grids) and Sortable Table

| Requirement | Status | Tests |
|---|---|---|
| `role=grid`, named; `row`, `columnheader`, `gridcell` | ✅ | GR1, GR2, P33 |
| `aria-rowcount`, `aria-colcount`, `aria-rowindex`, `aria-colindex`, right also when not all rows are in the tree | ⚠️ set, but AccessKit passes none of them on; the current cell's description names its row and column | GR1, GR3 |
| `aria-selected` on what can be selected; `aria-multiselectable` | ✅ on rows and their cells | GR1 |
| `aria-sort` on the sorted column only | ✅ and a change is announced | GR1, GR3, P33 |
| Focus on the grid, `aria-activedescendant` on the current cell | ✅ | GR4 |
| Arrows stop at the edges; Home, End, with Ctrl; Page Up / Down | ✅ | GR5–GR7 |
| Headers can get focus only if they do something | ✅ | GR8 |
| Enter or F2 goes into a cell, Escape or F2 leaves; Escape may undo | ✅ | GR14, GR15 |
| Controls in cells are not in the page's Tab order | ✅ Bisque's buttons, switches, toggles; ➖ other widgets are the app's (use `edit`) | GR13 |
| Shift+Space selects the row, Ctrl+A all | ✅ and how many are selected is announced | GR9, GC1, GC2, GC11 |
| Ctrl+Space selects the column; selecting cells | ➖ not offered | — |
| Window splitter for a column's edge: arrows move it, Home and End go to its limits; focusable, named, with value, least and most | ✅ a `slider` as in React Aria, so that it can be set too; no limit is given as 9007199254740991, as there | COL11, COL17 |
| Window splitter: Enter collapses and restores | ➖ Enter keeps the width and goes back (React Aria) | COL11 |
| `aria-readonly` on cells that can't be edited | ➖ not set | — |

## APG: Date Picker Dialog, its date grid (Calendar)

| Requirement | Status | Tests |
|---|---|---|
| `role=grid`, named by the month; `row`, `columnheader`, `gridcell` | ✅ | CAL1 |
| Column headers with the full name of the weekday (`abbr`) | ✅ | CAL1 |
| `aria-selected` on the chosen date; `aria-current=date` on today | ✅ | CAL1, CAL6 |
| One Tab stop, on the chosen date or today | ✅ an active descendant, not a roving `tabindex` | CAL5 |
| Arrows, Home, End, Page Up / Down, with Shift | ✅ | CAL5 |
| Space and Enter choose | ✅ | CAL6 |
| The heading is a live region | ✅ the month is announced when a button or the app turns the page; with keys the day's name says it | CAL9 |
| Days of other months are disabled | ➖ pressing one goes there; screen readers don't get it, as it is in its own month | CAL2, CAL8 |
| A range of dates (not in the APG) | ✅ as React Aria; the grid is `aria-multiselectable` | RCA1–RCA19 |
| The dialog and its button, which says the date | ✅ DatePicker | DP1, DP8 |
| OK and Cancel | ➖ choosing a day closes it, as in React Aria; an app can build it with Calendar in Dialog | CAL17 |

## APG: Date Picker Spin Button (DateField)

| Requirement | Status | Tests |
|---|---|---|
| `role=group` with a name around the spin buttons | ✅ its first part is described by the date in full | DF1 |
| `role=spinbutton` with `aria-valuenow`, `-valuemin`, `-valuemax`, `-valuetext` | ✅ a month also with its name | DF1 |
| Up, Down, Page Up, Page Down, Home, End | ✅ Page Up and Page Down by React Aria's steps, not the APG's five | DF5 |
| The buttons to go up and down are not Tab stops | ➖ there are none; an app can add them | — |
| Digits can be typed (not in the APG) | ✅ as React Aria | DF6 |

## TagGroup (React Aria; no APG pattern)

| Requirement | Status | Tests |
|---|---|---|
| `role=grid` of rows with one `gridcell`; `role=group` when empty | ✅ | TG1, TG6, P34 |
| Each remove button is named "Remove" and the tag's name | ✅ | TG1 |
| A tag is described by how to remove it, after its own description | ✅ | TG2 |
| Focus on the current tag | ✅ as the group's active descendant; React Aria moves focus itself | TG4 |
| The remove button is reachable with Tab | ✅ the current tag's only | TG4 |
| Focus is never lost when a tag goes | ✅ | TG6, TG7, TG12 |
| Chips of a combobox: `role=toolbar` (Base UI) | ⚠️ a grid, as every TagGroup | CH11 |

## APG: Select-only combobox (Select)

| Requirement | Status | Tests |
|---|---|---|
| `role=combobox`, named, with its value; `aria-haspopup=listbox`, `aria-expanded` | ✅ | SE1, P28 |
| `aria-controls` on the trigger | ⚠️ only while open (never points at a missing node) | SE1, SE28 |
| Focus stays on the combobox, `aria-activedescendant` there | ⚠️ focus moves to the listbox, which has the active descendant (Base UI, Radix and React Aria move it too) | SE4 |
| Closed: Down, Alt+Down, Up, Enter, Space, Home, End open | ✅ Up without a value starts at the last option (React Aria), not the first | SE4 |
| Closed: printable characters | ⚠️ choose without opening, as native selects and React Aria; the APG opens | SE8 |
| Open: Enter, Space, Alt+Up and Tab choose; Escape doesn't | ✅ | SE4, SE5, SE7 |
| `aria-required`, `aria-invalid`, `aria-readonly` (on the list too), `aria-busy` while loading, `aria-description` | ✅ | SO1, SO7 |
| Page Up / Page Down | ✅ by the options in view (the APG's example: 10) | LB14 |
| An assistive technology can open, choose and close | ✅ | SE20, P28 |

With `Select::search` (Base UI's Combobox with its input in the popup):

| Requirement | Status | Tests |
|---|---|---|
| The popup is a named `dialog`; the trigger has `aria-haspopup=dialog` and controls it | ✅ | SSF1 |
| The field has the focus and `aria-activedescendant`, and controls the list | ✅ its role is `searchbox` (Base UI: `combobox`) | SSF1, SSF2 |
| The number of matches, or that there are none, is said | ✅ | SSF7 |

## SearchList: a search field over a list (React Aria `Autocomplete`)

The APG has no pattern for it. A combobox needs a popup, and this has none, so the field is a `searchbox`.

| Requirement | Status | Tests |
|---|---|---|
| A named `searchbox` that controls a `listbox` and names the current option in `aria-activedescendant` | ✅ | SLI1 |
| Options have their position in all results, not in the rows laid out | ✅ | SLI1, SLI17 |
| 4.1.3 Status Messages: the number of results, or that there are none, once the typing stops | ✅ | SLI14, SLI15 |
| `aria-busy` while loading | ✅ | SLI15 |
| 2.1.1 Keyboard: all of it, the second action too | ✅ but how to reach the second action is for the app to say | SLI6, SLI11 |

## APG: Menu Button

| Requirement | Status | Tests |
|---|---|---|
| `role=button`, `aria-haspopup=menu`, `aria-expanded` | ✅ | MN1 |
| `aria-controls` on the button | ⚠️ only while open (optional in the APG; it never points at a missing node) | MN1, lint |
| Enter, Space: open, focus the first item | ✅ | `apg_menu_button_session`, MB1 |
| Down (optional): open on the first item; Up (optional): on the last | ✅ | MB1 |
| The menu is labelled by its button | ✅ | MN1, `tree_of_an_open_menu` |
| An assistive technology can open and close it: Click, Expand, Collapse | ✅ | AE1, P22 |

## APG: Menu, submenus

| Requirement | Status | Tests |
|---|---|---|
| Roles `menu`, `menuitem`, `menuitemcheckbox`, `menuitemradio` (in a named `group`), `separator` | ✅ | `tree_of_an_open_menu` |
| `aria-checked` on checkbox and radio items | ✅ | MN8, `apg_menu_button_session` |
| `aria-disabled` items stay in the tree | ⚠️ arrows skip them (React Aria, Radix); the APG lets them take focus | `tree_of_an_open_menu`, MB1 |
| Down, Up (wrapping), Home, End; a printable character | ✅ | MB1, MB2 |
| Enter chooses and closes; Space on a checkbox or radio item changes it and stays open | ✅ | MN7, MN8 |
| A parent item: `aria-haspopup=menu`, `aria-expanded` | ✅ | SM1, P24 |
| Right, Enter, Space open a submenu on its first item; Left, Escape close it and focus its item; mirrored in RTL | ✅ | SM3, SM4, SM7 |
| Escape closes one level; Tab closes every menu | ✅ | SM14, MN15 |
| Focus returns to what opened it | ✅ | MN7, SM5, AE2 |
| Position on each item, set size on its menu | ✅ | SM16 |
| Keyboard focus stays on an item while items change (WCAG 2.4.3, 2.4.7) and is in view in a long menu (2.4.11) | ✅ | MX1–MX7 |

## Context menu (no APG pattern: Radix, React Aria, platform conventions)

| Requirement | Status | Tests |
|---|---|---|
| Right-click, at the pointer | ✅ | CX1 |
| Shift+F10 and the Menu key, on the first item; Escape gives focus back (WCAG 2.1.1) | ✅ | CX2 |
| A long press opens it; lifting the finger neither chooses nor closes; a tap or drag doesn't open it | ✅ | CX7–CX10 |
| `ShowContextMenu` is offered to assistive technology | ⚠️ met in the tree; AccessKit's Windows adapter doesn't pass it on, so there the keys are the way in | CX3, P25 |

## APG: Menubar

| Requirement | Status | Tests |
|---|---|---|
| `role=menubar`, named, horizontal; items are `menuitem` with `aria-haspopup=menu` and `aria-expanded` | ✅ | MBR1, P26 |
| One Tab stop; Left, Right (wrapping, mirrored in RTL), Home, End | ✅ | MBR13, MBB1 |
| Down, Enter, Space open on the first item; Up on the last | ✅ | `apg_menubar_session`, MBB1 |
| Left / Right inside a menu open the neighbouring one; Right on a parent item opens its submenu | ✅ | MBR5, MBR6 |
| Escape closes and focuses the bar item | ✅ | MBR7 |
| Bar items carry position and set size | ⚠️ not set: optional when every item is in the tree (ARIA 1.2) | — |

## APG: Tooltip, Tabs, Toolbar, Radio Group, Slider

| Requirement | Status | Tests |
|---|---|---|
| Tooltip: `role=tooltip`, `described_by`, opens on focus at once, Escape and blur close it, doesn't reopen on window focus | ✅ | matrix "Tooltip" (0018) |
| Tabs, Toolbar, RadioGroup: Left/Right swap in RTL | ✅ | matrix "Tabs", "Toolbar", "RadioGroup" (0015, 0016) |
| Slider: Left/Right swap in RTL; Home/End and PageUp/PageDown never swap | ✅ | matrix "Slider" (0017) |

## Scroll area (no APG pattern: browsers, Radix, Base UI)

| Requirement | Status | Tests |
|---|---|---|
| Scrollable content can be focused and scrolled by keyboard | ✅ | SA9–SA11 |
| It has a name, a position and only the scroll actions that do something | ✅ | SA17, SA18 |
| A screen reader can bring an item beyond the edge into view (UIA ScrollItem) | ✅ | SA19, P31 |
| UIA Scroll pattern on the area itself | ⚠️ AccessKit's Windows adapter has none; keys and ScrollItem work | — |
| The bars aren't in the tree (`aria-hidden` in Base UI) and take no focus | ✅ | SA6, SA17 |

## Behaviour from the battle-tested libraries

| Behaviour | Source | Status | Tests |
|---|---|---|---|
| Escape goes to the top layer only, after its content had the key | Radix DismissableLayer, Floating UI `capture` | ✅ | O4, O9, O14 |
| Mouse and pen dismiss on press; touch waits for the tap and cancels if released inside | Radix | ✅ | O42, O43 |
| A modal backdrop closes on release; a drag out of a layer never closes it | Base UI, Radix Dialog | ✅ | O44–O47 |
| Right and middle presses outside dismiss too | Radix | ✅ | O48 |
| A press on a page closes a dialog and its non-modal child; a modal child closes alone | Radix | ✅ | O49, core X5 |
| The trigger toggles; it is not an outside press | Radix, React Aria | ✅ | O16 |
| Areas that float above everything (toasts) can be exempted, for presses and for focus | Floating UI, Ariakit | ✅ | O50 |
| Dismissals can be vetoed (unsaved changes) | Ariakit, Floating UI | ✅ | O51 |
| Escape during an IME composition belongs to the input method | Floating UI, Radix | ✅ | O52 |
| Window blur and refocus don't dismiss; focus returns inside a dialog | Radix, React Aria | ✅ | O53, O54 |
| An overlay opened by hover doesn't take focus | Base UI, Floating UI | ✅ | O55 |
| `final_focus` | Base UI, Floating UI | ✅ | O56 |
| A dialog opened from a popover item gives focus back along the chain | React Aria FocusScope | ✅ | O33 |
| Tab skips an overlay that is animating out | Base UI | ✅ | O57 |
| An overlay open on the first frame, or opened while nothing has focus, behaves | React Aria | ✅ | O58, O59 |
| Two modals closed out of order: the page stays inert until both are gone | React Aria ariaHideOutside | ✅ | O60 |
| A popup overlapping its trigger doesn't flicker; leaving the window cancels a pending open | Floating UI | ✅ | H20, H21 |
| Every side and alignment of every popup, with its gap; without room there it flips, or slides along its trigger | Floating UI, Base UI | ✅ | PL1–PL5 |
| A popup follows its anchor, and closes when that is scrolled out of view or gone | React Aria, Floating UI | ✅ | CL8, CL9, AN1–AN5 |

## What is heard (virtual screen reader)

ARIA-AT asserts what a screen reader conveys for each APG pattern: role, name, state, position. The virtual screen reader (`bisque_test::sr`) checks those for every component, in NVDA's words:
- the dialog sessions: SS1, SS2, SS6
- the popover: SS3
- the checkbox: SS4
- the combobox: SS5
- menus, submenus, context menus, the menubar: MS1–MS4

The next hop is the platform. `bisque-probe` (rows P0–P36) checks what Windows UI Automation exposes: control types, ARIA roles, toggle, expand and modal state, live settings, descriptions, focus, and inertness under a modal, driven through UIA patterns as a screen reader would. On Linux the same checks go through AT-SPI (0099), which shows less; the report lists what. A probe for NSAccessibility (macOS) comes later.

The virtual screen reader is not a real screen reader. The platform adapters and each reader's verbosity settings are outside it, so the manual NVDA/Narrator pass in `SPIKE.md` stays.

## Deliberate deviations

- **`ku` (Kurdish) is LTR:** CLDR and browsers say Latin script; React Aria's fallback list says RTL. See 0010.
- **The safe hover area** is a convex hull around the exit point, not Base UI's quadrilateral: every straight path into the popup is safe. See 0008.
- **Unrelated non-modal popups all close on an outside press**, as in Radix and Floating UI; React Aria closes only the top one. See X5.
- **Calendar, Home and End** go along the week, as in the APG; React Aria goes along the month, here Ctrl+Home and Ctrl+End. See 0101.
- **Calendar, a range:** a day that an unavailable one is in front of is disabled only while a range is being chosen, and a range that is given up is said to be; the first is React Aria's, the second our own. See 0106.
- **Calendar, the previous and next buttons** keep the focus at the ends of what can be shown, disabled only for assistive technology; React Aria moves the focus to the days. See 0101.
- **Date field:** the years are 1 to 9999 and go round, React Aria goes on to the years before Christ. Digits are shown in ASCII, whatever was typed. A field that is left half filled is invalid; React Aria leaves that to the form. See 0107.
- **Drag and drop:** by the keyboard Down, Up, Home and End work for all places, as in the lists of React Aria. The rest of the page is not hidden from a screen reader meanwhile; what it asks of it does nothing. A press of the mouse calls the drag off. See 0117.
- **WCAG 2.5.7 Dragging Movements:** the keyboard and a screen reader need no dragging. A pointer does, so the app gives another way, such as "Move up" in a menu. See 0117.
- **The plain look, WCAG 1.4.3, 1.4.11, 2.5.8:** with egui's own themes text stands out 4.5 to 1, edges and the focus ring 3 to 1, and everything to press is 24 points or more. With an app's own colours that is up to the app. What is disabled is faded, as the standard allows. See 0119.
- **Colour field:** the arrows are the text's. React Aria's count the hex number up and down, which changes the blue. The one number of a channel is a `NumberField` of the app. See 0116.
- **Colour area:** Left and Right speak of one slider and Up and Down of the other, each with its own name; React Aria calls both "Color picker". See 0116.
- **Combobox `aria-controls`** is set only while the list is open, so it never points at a node that doesn't exist.
