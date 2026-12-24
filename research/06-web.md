# 06 — Bisque in a browser: what a screen reader gets, and how to give it more

Research date: 2026-12-24. Versions: egui and eframe 0.38.1 (the newest, and what `Cargo.lock` has), accesskit 0.25.2, `egui-web-accesskit` 0.38.1 (commit `1d8108d`, 2026-12-17, read whole). Paths like `eframe/src/web/…` are relative to the crate. Issue 14, decision D7. This replaces R4 §7 for the web. The experiment is `crates/bisque-web-lab`, run by `.github/workflows/web.yml`.

## 0. Headline findings

1. **Today a screen reader gets nothing of an egui app in a browser**: a canvas without a name. eframe throws AccessKit's output away, AccessKit has no web adapter and no date for one.
2. **The way to do it is settled**: a hidden DOM over the canvas with real focus on its elements. All that draw widgets on a canvas and work with screen readers do that; only xterm.js, one text field, keeps the focus in that.
3. **`egui-web-accesskit` is that DOM for egui**, and good at the hard part: placing, comparing, focus, text. But it was made for egui's own widgets. Of 20 checks on five Bisque components in Chrome, it passes 5 alone. Nothing that needs an arrow key works, and a SearchList can't be typed into.
4. **A companion of 370 lines around it passes all 20.** It changes the tree before the crate and finishes the DOM after it, without a change to the crate.
5. **It is cheap enough to be always on** for an app of ordinary size: 0.2 ms for a frame where nothing changed with the five components, 1.6 ms with 1,000 buttons.
6. **Recommendation: adopt it, in a crate `bisque-web` that adds the rest**, and offer the general fixes upstream. Don't build our own DOM.
7. **No screen reader has read any of this.** The browser's accessibility tree is right; what NVDA, VoiceOver and TalkBack make of it only a person can say (section 9).

---

## 1. Where egui stands

- **eframe drops the tree.** `eframe/src/web/app_runner.rs:451`: `accesskit_update: _, // not currently implemented`. The same line is on egui's `main` on 2026-12-24.
- **What has the DOM's focus** is the `<canvas>`, or while a text field is edited the *text agent*: a hidden 1 px `<input>` beside the canvas that takes typing and input methods. A screen reader gets a nameless element from either.
- **Keys are heard only there.** `keydown` and `keyup` listeners sit on the canvas and the text agent, and are ignored while egui thinks it has no focus. An element beside the canvas that has the focus gets keys egui never sees. eframe always swallows Tab.
- It doesn't fight a mirror: it moves the focus to canvas or agent only while one of them has it.
- `web_screen_reader` speaks through the browser's speech synthesis. No braille, no browsing, not the user's voice, and it talks over a real screen reader.
- **AccessKit** lists the web as "planned" ("applications that render their own UI elements to a canvas"), without a date. I found no issue or pull request for it (2026-12-24); its newest adapters are of 2026-12-06.
- Bisque compiles for `wasm32-unknown-unknown`: `cargo check` passes for `bisque-core` and `bisque-ui` without a change (run 51620615511). They use no threads, files or clocks. The check now runs on every pull request that could break it.

## 2. `egui-web-accesskit`

MIT or Apache-2.0. First commit 2026-11-24, on crates.io since 2026-12-04; 9 releases for egui 0.35 to 0.38, 174 downloads, one star, one maintainer (2026-12-24). About 6,500 lines, with careful comments and tests in Chromium, Firefox and WebKit with Playwright and axe. Needs `accesskit_consumer`, `js-sys`, `wasm-bindgen`, `web-sys` (all MIT or Apache-2.0), Rust 1.95; Bisque says 1.85. R4 called it unreleased; that is out of date.

- An egui plugin: `ctx.add_plugin(WebAccessKitPlugin::new("canvas_id"))`. It turns AccessKit on, takes the update of each frame, compares it with the last through `accesskit_consumer`, and writes only what differs.
- One transparent `<div role="application">` lies over the canvas, `pointer-events: none`. In it are real `<button>`, `<input>`, `<a>` and `<div role>` elements, each where egui drew it. One CSS transform maps egui's pixels to the page's, so zoom and scrolling need no other work.
- DOM events come back as AccessKit actions: click, focus, `SetValue` for typed text, number steps. Behind a modal everything is `inert`.
- `new_lazy` shows an "enable accessibility" button first, as Flutter does.

It was written for egui's own widgets, and does those well. What Bisque writes beyond them, it leaves out (read in the source, then tried, section 6):

| | What happens | Where |
|---|---|---|
| Keys | Only Enter, Space, Escape and PageUp/PageDown get to egui. Arrow keys, Home, End and letters don't, so no list, menu, tab list, tree, grid or radio group can be used | `dom.rs`, key listeners |
| Active descendant | It asks the consumer for the focus, which answers with the active descendant. The focus goes to the option and leaves the text field | `accesskit_consumer/src/tree.rs:541` |
| `selected` | `aria-selected` comes from `toggled` alone | `attrs.rs`, `dom_attributes` |
| A button's text | egui gives a button its label as a child. The crate puts such children beside the `<button>` and says `aria-expanded="true"`, as for a popup | `attrs.rs`, `disclosure` |
| Scale | egui has it on the root node. When only that changes, the elements below keep their old place, until each changes itself | `mapper.rs`, `node_updated` |
| Set size | On the container, where AccessKit has it. ARIA wants it on each item | the same |
| Live regions | The message is in `aria-label`, the element has no text; under a modal the region is `inert` | `attrs.rs`, `text_content` |
| Others | `has_popup`, `controls`, `multiselectable`, `busy`, `aria_current`, `sort_direction`, language, text direction: no attribute. `hidden` only takes the bounds | `mapper.rs` |

## 3. How others do it

| | Tree for screen readers | On from the start | Focus | Text | Touch |
|---|---|---|---|---|---|
| Flutter | hidden DOM, one element per semantics node | no, a hidden button or `ensureSemantics()` | DOM focus on the element, sent back as an action | the real `<input>` belongs to that tree | `pointer-events` set per node |
| Compose Multiplatform | the same | yes since 1.9 | DOM focus, restored if lost | hidden text field | `pointer-events: none` is taken off after activation, for TalkBack |
| Qt for WebAssembly | the same | no, "Enable Screen Reader" | DOM focus in step with Qt since 2026-11-09 | shadow `<input>` | |
| Figma | "mirror DOM", placed by transforms | | both ways, with the selection | | |
| xterm.js | list of rows beside the canvas | no, `screenReaderMode` | stays in the textarea | the textarea | |
| Uno Platform | hidden DOM | no, an element reached with Tab | | | |
| Avalonia | "ARIA attributes, partial support" in its documents; I found no such code under `src/Browser` | | | | |
| Slint | none: "not available" on the web | | | | |
| Ruffle | none, issue open | | | | |

What they learned:

- **Flutter** ([docs](https://docs.flutter.dev/ui/accessibility/web-accessibility), 2026-10-23; engine `lib/web_ui/lib/src/engine/semantics`, 2026-12-16, BSD-3). Off by default for speed. A screen reader's own cursor can't be seen by a page, only the focus. 94 open issues with web and accessibility: autofill ([137148](https://github.com/flutter/flutter/issues/137148)), focus in forms with VoiceOver ([120894](https://github.com/flutter/flutter/issues/120894)), links inside text with TalkBack ([174712](https://github.com/flutter/flutter/issues/174712)), the enable button read though it is on ([98160](https://github.com/flutter/flutter/issues/98160)).
- **Compose** ([1.9](https://kotlinlang.org/docs/multiplatform/whats-new-compose-190.html); `ComposeWebSemanticsListener.kt`, 2026-11-30, Apache-2.0). Waits 100 ms for the tree to settle, 1000 ms at most. Never takes an unchanged element out of the page, because that loses the focus and the reader's place.
- **Qt** ([docs](https://doc.qt.io/qt-6/wasm.html), 6.12; `qwasmaccessibility.cpp`, GPL or commercial, so only to learn from). "Basic support". Focus, menus and dialogs came in November 2026.
- **Figma** ([2026-07-01](https://www.figma.com/blog/building-accessibility-into-a-canvas-based-product/)). Changes as few elements as it can. Its elements lie where the picture is, which also serves magnifiers and voice control.
- **xterm.js** ([design](https://github.com/xtermjs/xterm.js/wiki/Design-Document:-Screen-Reader-Mode), MIT). Only the rows in view exist, with `aria-posinset` and `aria-setsize`; the ends scroll when they get the focus. It writes once per frame. Its live region says at most 20 rows.
- **Slint** ([web guide](https://docs.slint.dev/latest/docs/slint/guide/platforms/web/), 2026) and **Ruffle** ([239](https://github.com/ruffle-rs/ruffle/issues/239)) have nothing. **Avalonia** has an open issue ([15453](https://github.com/AvaloniaUI/Avalonia/issues/15453)). Of **Uno** I read only the documents.
- **HTML in canvas** (Chrome's origin trial until 160) lets real elements be painted into a canvas, with their accessibility. Chromium only; look again in a year.

Every one of them that works with a screen reader has a hidden DOM, and all but xterm.js **real focus on its elements**. None uses the canvas with `aria-activedescendant` for the whole app.

## 4. The questions that decide it

**Who has the focus?** The mirrored element. A canvas with `aria-activedescendant` is valid only with `role="application"` or a composite role, can't be a text field, and VoiceOver was unreliable with it for years ([WebKit 167671](https://bugs.webkit.org/show_bug.cgi?id=167671): reported fixed in macOS 15, 2024-08-29; about iOS the reports contradict each other). It would also hide the controls from switch control, voice control and password managers. In a Combobox or SearchList the `<input>` keeps the focus and points at the option, as ARIA wants, with `aria-controls` naming the list. egui's focus stays the truth; the DOM follows it, and a screen reader that focuses an element sends `Action::Focus`.

**Who handles keys?** Bisque. An element of the mirror that has the focus passes its keys to egui: arrows, Home, End, letters, Enter, Space, Escape and Tab, with the browser's own answer prevented. Otherwise there are two sets of rules, the browser's and `spec/keyboard.md`, and Tab stops at each of 10,000 options. A text field keeps editing keys and gives away the ones of its list. Open: with Tab always ours, the page around the canvas can't be reached by keyboard (WCAG 2.1.2). eframe has that fault today; a fix has to let Tab go at the ends.

**Text?** The mirrored `<input>`, not eframe's agent. It has the name, the state and the value, and the browser runs the input method in it. The text arrives as `SetValue`, whole. The selection isn't mirrored, so egui's cursor and the reader's may differ.

**Which properties?** Counted over what the components write:

| Bisque writes | ARIA | `egui-web-accesskit` |
|---|---|---|
| role, label, disabled, read-only, required, invalid, value, numeric value/min/max/step, placeholder, level, orientation, expanded, modal, url, row and column index and count, auto-complete, described-by, position in set | yes | yes |
| toggled | `aria-checked`, `aria-pressed` | yes |
| description | `aria-description` | yes |
| labelled-by | `aria-labelledby` | the text, as `aria-label` |
| selected, multiselectable, controls, has-popup, busy, current, sort, language, direction | yes, one attribute each | no |
| size of set | on the items | on the container |
| active descendant | on the element with the focus, which needs `aria-controls` | the attribute, and the focus moves there too |
| live | the text must be content of the element | as a name |
| scroll position, clips children, numeric jump | none. Scrolling is the page's; PageUp/PageDown do the jump | PageUp/PageDown |
| bounds | CSS | yes |
| actions | events: click, focus, input, keys | click, focus, input |
| expand, collapse, increment, show context menu, scroll into view | none in the DOM. Click and keys do it | number steps |

Nothing Bisque needs is missing in ARIA.

**Live regions.** By ARIA (`aria-relevant`, default "additions text") what counts is an element added inside the region, or text or a name added to something *inside* it. The region's own name isn't that, and I found no source that says readers speak it. So the message must be text, in regions that exist before it and aren't inert: outside of the mirror.

**Browse mode.** NVDA ([guide](https://download.nvaccess.org/documentation/userGuide.html), 2026.3.3) reads pages with a cursor of its own and keeps the letters and arrows. It switches to focus mode by itself on a text field, list, menu, tab list or dialog, and Escape goes back. `role="application"` keeps focus mode on for all of the app: right for one that handles its keys, but text that can't have the focus is then hard to reach. VoiceOver's cursor walks the elements in the order of the tree, which for egui is the order of calls (from memory, not looked up). Only a person can say which root role is better.

**Touch.** A finger finds what is under it by hit testing. With `pointer-events: none` it finds the canvas. Compose found this with TalkBack and lets the elements take the pointer once a screen reader is on; then egui no longer gets the mouse directly, so it can't be always on.

**Zoom and scrolling.** The page may scroll: tried, right. After a change of the scale (browser zoom, another screen) the crate alone is wrong, see section 2.

**Always on, or by a button?** A page can't ask whether a screen reader runs. The button that Flutter and Qt have is one more thing to find, and Flutter users complain about it. By the cost (section 6) it can be always on; `new_lazy` stays for very large pages.

## 5. The experiment

`crates/bisque-web-lab` has its own lock file and isn't part of the workspace, so nothing of it is in the gate or in what Bisque ships.

- **A page**: Button, Checkbox, Select, SearchList with 10,000 entries, Dialog, in eframe. `?alone` has `egui-web-accesskit` as it is, `?companion` has two small plugins around it (`src/companion.rs`): one changes the tree before it, one finishes the DOM after it.
- **A program** opens it in the Chrome that GitHub's machine has, through WebDriver from Rust: keys are the browser's own, and the answers come from the browser's accessibility tree (`Accessibility.getFullAXTree`), which is what it hands to screen readers. No Node, no made-up events except where a screen reader's click or focus is played.

## 6. Results

Run 51620615511, 2026-12-24, Chrome 159.0.8154.58 without a window, on GitHub's Ubuntu machine. The 20 checks were chosen with section 2 known, so "alone" says what Bisque needs, not how good the crate is with egui's widgets.

| Check | Alone | With the companion |
|---|---|---|
| a button has its role and name, and no state | **no**: "expanded" | yes |
| Enter and Space press a button once each | yes | yes |
| a click by assistive technology presses it once | yes | yes |
| a checkbox says its state, and Space changes it | yes | yes |
| the first Tab brings the browser's focus to the first control | **no**: stays on the canvas | yes |
| Tab goes the way egui goes, past the options of a list | **no**: to "Apple 0" | yes |
| nothing without a name can have the focus | **no**: canvas, eframe's text agent | yes |
| a closed Select: value, collapsed, opens a listbox | **no**: "expanded" | yes |
| a Select by keyboard: opens, moves, chooses | **no** | yes |
| an open Select says which option is selected | **no**: none | yes |
| typing into a SearchList filters it, and the focus stays | **no** (1) | yes |
| arrow keys move its current option, which the field points at | **no** (1) | yes |
| its options say their place among all 10,000 | **no**: place, no size | yes |
| Enter chooses its current option | **no** (1) | yes |
| an input method's composition arrives as one text | **no** (1) | yes |
| the number of results is said in a live region | **no** (1) | yes |
| a dialog: modal, named, described, the page behind it gone | yes | yes |
| Tab stays in a dialog, Escape closes it, the focus returns | yes | yes |
| what a dialog announces isn't inert | **no**: inert, no text | yes |
| elements lie where egui draws, scrolled, and after the scale changes | **no**: after the scale changes | yes |

(1) One cause: focusing the field puts the focus on the first option. What comes after that wasn't tried alone.

Cost, on the same machine, in milliseconds. A frame where nothing changed is the median of 15; the browser's clock has steps of 0.1. Not in it: egui building the tree, and the browser laying out the elements later.

| Page | Nodes | Elements alone / companion | First update alone / companion | Nothing changed alone / companion |
|---|---|---|---|---|
| the five components, 10,000 entries | 55 | 54 / 46 | 2.0 / 2.0 | 0.1 / 0.2 |
| 100 buttons | 309 | 309 / 109 | 9.1 / 3.7 | 0.1 / 0.3 |
| 1,000 buttons | 3,009 | 3,009 / 1,009 | 80.6 / 24.8 | 1.6 / 1.6 |
| 3,000 buttons | 9,009 | 9,009 / 3,009 | 209 / 68 | 5.3 / 5.2 |

The companion's own work costs less than it saves, because a button's label is no longer an element. A long list must be virtualised, as Bisque's are.

The page is 6.0 MB of WebAssembly, not optimised by `wasm-opt` and not compressed; how much of it is the mirror wasn't measured.

**Not tried:** any screen reader; Firefox and Safari; touch; the other components (menu, tabs, tree, grid, slider, toast, …); right-to-left; text selection; passwords; two apps on one page; frames where many nodes change.

## 7. Recommendation

**Adopt `egui-web-accesskit`, and build `bisque-web` around it.**

| | For | Against |
|---|---|---|
| Adopt it alone | nothing to write | 15 of the 20 checks fail |
| **Adopt, with a companion** | works now; the general parts can move upstream and the companion shrinks | leans on its attribute names (`data-accesskit-id`, the ids of its elements), so its version must be pinned; one maintainer, a month old; Rust 1.95 |
| Contribute only | best for everyone using egui | not in our hands when; keys and active descendant change how it works |
| Build our own | full control, one listener for keys, AccessKit's own shape | 6,500 lines whose hard parts (focus races, zoom, input methods, password fields) it has already found and tested in three browsers |

If the crate is abandoned, its licence lets us take it over. If AccessKit makes a web adapter, the companion's knowledge of ARIA is what it will need.

**Proposed wording for D7:**

> **Web accessibility: adopt `egui-web-accesskit` (pinned) with a crate of our own, `bisque-web`, that gives it what Bisque's tree says and it leaves out: keys, active descendant, selected, set sizes, live regions. Offer the general fixes upstream; move to an AccessKit web adapter if there is one. "Supported" only after a person has tried it with NVDA, VoiceOver and TalkBack.** *(R6)*

## 8. Plan

Sizes are in lines, from the experiment. Each step can be merged alone.

| Step | What | Size |
|---|---|---|
| 1 | `bisque-web`: the companion as a crate, one call `bisque_web::install(&ctx, canvas)`; state per app instead of one for the page; tests of the tree half without a browser, the driver of the lab as its test | 600, half of it tests |
| 2 | Every component against the checks of this page: menus, tabs, tree, grid, slider, number field, toasts, tags; `aria-current`, `aria-sort`, key shortcuts, `aria-labelledby`; Shift+F10 | 500, most of it tests |
| 3 | Tab leaves the app at its ends (WCAG 2.1.2). Needs to know in egui that the focus would wrap | 100, and a decision |
| 4 | Firefox and Safari in the lab. Firefox by its WebDriver (`computedrole`, `computedlabel`); Safari needs a Mac machine | 150 |
| 5 | **A person tries it** with NVDA and VoiceOver. Before step 6, and before the word "supported" | |
| 6 | Touch: elements take the pointer while a screen reader is used, and hand it on | 200, uncertain |
| 7 | The gallery as a web page, for others to try | 100 |

Upstream, with the user's consent only (nothing was reported): `aria-expanded` on every button with a label; places after the scale changes; `selected`; set size on items; attributes that are missing; the text of live regions; focus and active descendant; keys, as an option.

**Risks.** egui changes about every two months, and the crate has to follow first. A private detail of the crate changes: the lab fails, as it is meant to. Screen readers don't behave as the browser's tree suggests. Two cursors in one text field: a reader may say another letter than egui shows.

## 9. What only a person with a screen reader can answer

1. NVDA and JAWS with Chrome and Firefox, Narrator with Edge: does focus mode come by itself in the app, and is `role="application"` around all of it help or harm? Can plain text be read?
2. Is the option spoken while the focus stays in the SearchList's field? VoiceOver on macOS and iOS above all.
3. Are the messages spoken, once, also from inside a dialog?
4. Typing with key echo, reading by letter, selecting: is what is spoken what is there?
5. VoiceOver and TalkBack: does a finger find the control under it, and does a double tap press it?
6. Does the reader's cursor stay where it was when a list filters?
7. Is a transparent layer in the way of magnifiers and high contrast?

## 10. Dependencies of the experiment

Only in `crates/bisque-web-lab`. In the page: `eframe`, `egui`, `egui-web-accesskit`, `js-sys`, `wasm-bindgen`, `wasm-bindgen-futures`, `web-sys`. In the program: `serde_json`. All MIT or Apache-2.0. Compared with the repository's own lock file four packages are new: `egui-web-accesskit`, `serde_json`, `itoa` (MIT or Apache-2.0) and `zmij` (MIT). The workflow installs `wasm-bindgen-cli` 0.2.130 (MIT or Apache-2.0). `bisque-web` would need the page's, without `eframe`.
