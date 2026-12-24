# What each component must pass

The plan for finding gaps before users do. Written 2026-12-23, after the layout audit (record 0039). It lists what to test and where each case comes from. Step 1, the test bench, is done (record 0040). "Open" means no test exists.

## What the libraries test, and where the gaps were

- The unit tests of Base UI, React Aria, Radix, Ariakit and Zag cover behaviour, keyboard and semantics. We ported from them.
- They have few layout tests, as the browser's CSS does that work. Porting them all would not have found the bugs of 0039.
- Their layout cases are in other places, which we had not used:
  - React Spectrum: visual stories (`s2/chromatic`), looked at in English and Arabic, with stories for long labels, long words, narrow and custom widths, truncating and wrapping, empty and loading.
  - Floating UI: about 30 screenshot suites (`dom/test/functional`), for example decimal sizes, zoom, scroll bars and scaled roots.
  - Ariakit: browser layout tests. Base UI: tests that run only in a real browser.
  - egui: `tests/egui_tests/tests/test_widgets.rs` puts each widget in many layouts.
- `PORTED.md` records sources per file, not per test. So nobody can say which reference tests are missing. That is the largest gap.

## 1. A ledger of reference tests

About 11,600 tests in the reference libraries are for components we have (counted by a script from file names, so approximate). Many are the same case in several libraries, or about React and the DOM. Each one gets a line in `spec/ported/<component>.tsv`: source, test name, and one of:

- `test <name>`: our test for it.
- `n/a <reason>`: for example "React ref".
- `differs <reason>`: we chose otherwise, with the source.
- `open`: to do.

`cargo xtask check` fails on a named test that doesn't exist, and prints how many are open. A component is done at 0 open.

## 2. The parameters

Every component goes through all of these that apply to it.

| | Parameter | Values | From | Now |
|---|---|---|---|---|
| P1 | Place | alone, narrow, in a line, wrapping line, scroll area, right-to-left, solid scroll bars | egui, 0039 | tested |
| P2 | Place, more | centred, justified, endless width, no room at all, inside a table cell, a dialog | egui | tested |
| P3 | Text | empty, one letter, long sentence, one long word, several lines | S2 stories, Zag toast | tested |
| P4 | Script | Arabic, Hebrew, Chinese, emoji, combining marks, mixed directions | S2 (`ar-AE`) | tested with stand-in letters, no real fonts |
| P5 | State | every state and pair: size and place stay | user report, 0039 | tested for focus, hover, press, choice, disabled, invalid and busy or loading |
| P6 | Text size | 100, 150 and 200% | WCAG 1.4.4, 1.4.12 | tested |
| P7 | Screen scale | 1, 1.25, 1.5, 2 and changed while open | Floating UI `zoom`, `decimal-size` | tested |
| P8 | Width | 320 points: nothing cut off | WCAG 1.4.10 | tested |
| P9 | Target | at least 24 by 24 points, or room around it | WCAG 2.5.8 | tested in the gallery, on every page and in what opens there |
| P10 | Focus | the focused part is in view, and its ring isn't cut off | WCAG 2.4.11 | tested |
| P11 | Time | first frame, during an animation, slow frames | Base UI | tested |
| P12 | Change | content grows, shrinks or is replaced while shown or open | Base UI tabs, toast, select | tested |
| P13 | Amount | 0, 1, 2 and 100,000 items | React Aria | tested in lists |
| P14 | Popup room | each side and alignment, too little room on all sides, larger than the window | Floating UI | tested |
| P15 | Popup anchor | moves, scrolls away, disappears, window resized | Floating UI `autoUpdate`, `hide` | tested |
| P16 | Look | high contrast, no motion, dark and light | S2 | Phase 3 |

P1 to P15 are one shared test bench: a component is added once and gets every case. A new component without an entry fails the check.

## 3. Component by component

On top of the parameters and the ledger. Reference tests are counted across all libraries.

| Component | Reference tests | Its own cases |
|---|---|---|
| Button, ToggleButton | 389 | icon only; long label cut or wrapped; same height with and without an icon |
| Link | 60 | inside a sentence that wraps over two lines |
| Checkbox, Switch | 664 | box beside the first line of a long label; mixed state the same size |
| RadioGroup | 363 | as Checkbox; group in a line and wrapping |
| Tabs | 469 | more tabs than room; the selected one in view; a tab changes width; vertical |
| Toolbar | 73 | more items than room; vertical |
| Separator | 24 | in a line and in a column; full length |
| Disclosure, Accordion | 340 | long title; panel grows while open; what is above doesn't move |
| Slider | 526 | thumb inside the track at both ends; right-to-left; vertical; resized while dragging |
| NumberField | 750 | text longer than the field; buttons keep their size; right-to-left |
| Meter, ProgressBar | 140 | 0, full and past full; no range; very narrow |
| ScrollArea | 128 | content grows and shrinks; both bars and the corner; bars that come and go move nothing |
| ListBox | 374 | long options; rows of different heights; empty; option removed while current |
| Tree | 401 | deep nesting in a narrow place; long names; right-to-left indent |
| Grid | 715 | column widths fixed, shared and at least; long cells; header stays in line with cells when scrolled; empty |
| Select | 1,081 | value longer than the trigger; the trigger keeps its width when the value changes; popup at least as wide |
| Combobox, chips | 1,401 | long text and Home or End; a chip wider than the field; chips that wrap move the popup along |
| Autocomplete | 259 | as Combobox; results that change while open |
| SearchList | (new, 0096) | results that change or come late; nothing found; in a dialog and in the page |
| Calendar | 409 | months of 4, 5 and 6 weeks take the same room; the title doesn't move the days; in a scroll area |
| TagGroup | 149 | one tag wider than the group; resized; the remove button stays in the tag |
| Menu, Menubar, ContextMenu | 1,494 | long items; more items than the window; submenu without room at either side; shortcut text lines up |
| Dialog, AlertDialog | 649 | content taller than the window: buttons still reachable; grows while open |
| Popover | 390 | P14 and P15 in full |
| Tooltip | 357 | long text wraps; trigger at each edge |
| Toast | 412 | long content, a long word; several; stack stays in the window |

## 4. Order

1. The test bench with P1 to P15 for all components. It finds most surprises soonest.
2. The ledger, in the order of risk: Combobox and Select, Menu, Grid, NumberField, overlays, then the rest.
3. The own cases of section 3, with each component's ledger.
4. Phase 3 after that. The styled layer uses the same bench, plus P16.

## What this can't promise

- No list finds every bug. Each bug found by hand becomes a parameter or a case here, so that kind doesn't come back.
- Screen readers read by a person (NVDA, Narrator) stay untested until someone does that pass.
