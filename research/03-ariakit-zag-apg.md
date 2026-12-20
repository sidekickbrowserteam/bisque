# 03 — Ariakit, Zag.js / Ark UI, WAI-ARIA APG, Headless UI & Downshift

Research input for a headless, accessible component library on top of **egui 0.36 + AccessKit**, targeting desktop, Android and wasm. Planned layers:

- **L1:** a pure-Rust core of state machines with no egui dependency.
- **L2:** a headless egui layer for input, focus, AccessKit nodes and overlays. It draws nothing.
- **L3:** a styled layer, later.

This file covers the four sources whose *architecture* matters most for L1/L2, plus the APG keyboard and ARIA tables that become our behavioral spec.

> Note on sources: some claims are confirmed from fetched source or docs, and URLs are given for those. Others come from my prior knowledge of these projects, which are well known, and are marked *(from knowledge; verify)*. Check the marked ones before writing them into specs.

---

## Part A — Ariakit

Repo: https://github.com/ariakit/ariakit. Docs moved from ariakit.org to **https://ariakit.com**, and ariakit.org now returns a 301. Author: Diego Haz, the former Reakit author. Packages:

- `@ariakit/core`: framework-agnostic stores and utilities, with no React.
- `@ariakit/react-core`: the React components and hooks.
- `@ariakit/react`: the public re-export.
- `@ariakit/test`: testing utilities.

### A.1 Store architecture

Every widget has a **store**, a plain observable state container, created in `@ariakit/core` (e.g. `createComboboxStore`, `createCompositeStore`). React wraps it with `useXStore()` hooks. Key properties, from https://ariakit.com/guide/component-stores:

- **Uncontrolled vs controlled by naming convention.** `defaultValue`/`defaultOpen` set only the initial state. Passing `value` together with `setValue` makes the property controlled: "You can take full control of the state by passing the exact property, without prefixes, to the store." The store then only *calls the setter* and does not mutate the value itself.
- **Every setter is also a method.** `store.setOpen()`, `store.show()`, `store.hide()`, `store.toggle()`, `store.setState(key, valueOrUpdater)` and `store.getState()`. The last one reads state without subscribing, for use in event handlers.
- **Selective subscription.** `useStoreState(store)` gives the whole state. `useStoreState(store, "value")` gives one key. `useStoreState(store, s => ...)` takes a selector and re-renders only when the selected value changes.
- **Store composition.** Stores are layered: a Combobox store *extends* the Composite store, which extends the Collection store, and a Popover store extends the Disclosure store *(from knowledge; verify in `packages/ariakit-core/src/*/...-store.ts`)*. One store can also be passed to another to *sync* them. Examples: a `SelectStore` can take a `combobox` store, so Select and Combobox share an active item, and a `MenuStore` can take a parent `menu` or `menubar` store. That is how a searchable select or nested menus are built without new widgets *(from knowledge; verify)*.
- **Collection store.** Items *register themselves* (`id`, `element`, `disabled`, `rowId`, `value`) on mount. The store keeps `renderedItems` sorted by **DOM order** using `compareDocumentPosition`, not by registration order *(from knowledge)*. Navigation therefore always follows the visual order, even when items are conditionally rendered.

**What this means for an egui/Rust port**

- Copy the **default/controlled convention** exactly. Each state field is a `Controllable<T> { value: Option<T>, default: T }` plus an `on_change` callback, or, more idiomatically for egui, a returned `Changed<T>` event.
- Store composition maps well onto Rust *trait composition*. `CompositeState` is embedded inside `ListboxState`, `MenuState` and `ComboboxState`, and keyboard navigation is written once over a `Collection` trait.
- egui has no DOM order. Items get "rendered order" from their **call order in the current frame**, which is deterministic in immediate mode. That is simpler than Ariakit's `compareDocumentPosition`, but it requires each frame to register items into a frame-local list *before* navigation runs, which means a one-frame lag on keyboard nav. The alternative is a caller-provided collection, the Zag/React-Aria approach. **Recommendation:** support both, a `Collection` given up front for virtualized lists and an implicit registration fallback.

### A.2 Composite / CompositeItem: roving tabindex vs virtual focus

Ariakit's `Composite` provides "a single tab stop on the page and navigate[s] through the focusable descendants with arrow keys" (https://ariakit.com/components/composite). Parts: `Composite`, `CompositeGroup`, `CompositeGroupLabel`, `CompositeRow`, `CompositeItem`, `CompositeSeparator`, `CompositeTypeahead`, `CompositeHover`.

Two focus modes, set by the store option `virtualFocus`:

1. **Roving tabindex** (default). The active item has `tabindex=0` and all others `-1`. DOM focus *really moves* to each item. This is the most robust option for screen readers.
2. **Virtual focus** (`virtualFocus: true`). DOM focus stays on the composite base element, or on the input for a combobox. The active item is exposed through `aria-activedescendant` and gets a `data-active-item` attribute. Some item props have "no effect when the virtualFocus option" is on ([composite-item.d.ts](https://cdn.jsdelivr.net/npm/@ariakit/react-core@0.4.25/cjs/composite/composite-item.d.ts)). Combobox *must* use this mode, because the caret has to stay in the input.

Composite store options *(from knowledge; verify against [composite-store.d.ts](https://unpkg.com/@ariakit/core@0.4.18/cjs/composite/composite-store.d.ts))*:

| Option | Meaning |
|---|---|
| `activeId` / `defaultActiveId` / `setActiveId` | The roving item. `null` means the composite itself is focused. |
| `orientation` | `horizontal`, `vertical` or `both`. Decides which arrows move. |
| `rtl` | Swaps Left and Right. |
| `focusLoop` | `true`, `"horizontal"` or `"vertical"`: wrap at the ends. |
| `focusWrap` | In 2D grids, moving past the end of a row goes to the next row. |
| `focusShift` | In 2D grids, moving into a shorter row picks the nearest item. |
| `includesBaseElement` | Treat the composite container as a stop with `activeId = null`. Used by combobox so that arrowing past the top returns to the input. |
| `virtualFocus` | Use `aria-activedescendant` instead of moving DOM focus. |

Store methods: `next()`, `previous()`, `up()`, `down()`, `first()`, `last()` and `move(id)`. `next/previous/up/down` take overrides for that call, per the [@ariakit/core changelog](https://unpkg.com/@ariakit/core@0.4.18/CHANGELOG.md). As of 0.4.32 they scan rendered items without copying arrays, per the [@ariakit/react changelog](https://app.unpkg.com/@ariakit/react@0.4.32/files/CHANGELOG.md).

**Hard-won details Ariakit handles** *(from knowledge)*:

- **Disabled items.** They are skipped by default, but `accessibleWhenDisabled` keeps them focusable so screen-reader users can *discover* them. APG recommends this for menu items.
- **Typeahead.** It accumulates characters with a timeout, about 500 ms. Repeating the same letter cycles through the matches. Space is ignored while a typeahead is in progress, because it belongs to the search string.
- **Remembered position.** The `activeId` is remembered after leaving the composite and restored when Tab comes back. This is APG's "focus returns to last focused item" recommendation for listbox, tabs and toolbar.
- **Virtual focus and blur.** Under virtual focus, an item still receives synthetic `focus`/`blur` handling, so item-level onFocus code keeps working. Clicking an item with the mouse must not steal DOM focus from the input; `preventDefault` on mousedown achieves that.

**What this means for egui/AccessKit**

- AccessKit supports both models. Real focus is `TreeUpdate.focus = item_id`. Virtual focus is `Node::set_active_descendant(item_id)` on the focused node. egui itself has a single `Memory::focused()` id. So:
  - Roving mode means calling `ui.memory_mut(|m| m.request_focus(item_id))` for the active item. Tab-order exclusion is done by *not* making inactive items focusable, i.e. not calling `interested_in_focus` / using `Sense::click()` without focus *(verify the egui 0.36 API)*.
  - Virtual mode keeps egui focus on the input/container and emits `active_descendant` on its AccessKit node. **Risk:** check that AccessKit's platform adapters fully map `active_descendant`. Windows UIA, macOS NSAccessibility, AT-SPI and the Android adapter each need checking. The web/wasm build has no DOM accessibility tree, so egui's web a11y is a weak point.
- Build an L1 `CompositeNav` module that is a pure function: `(items: &[ItemMeta], active, key, opts) -> NavResult`. It has no state of its own and is 100% unit-testable. Every list-like widget reuses it: listbox, menu, tabs, radio group, toolbar, grid, tree and the combobox popup.

### A.3 Focusable / Clickable / Command primitives

Ariakit layers behavior through *compositional primitives*, where each component is built from the one below it:

- **Focusable.** It normalizes focus across browsers: Safari and Firefox on macOS don't focus buttons on click, so it patches that. It tracks **focus-visible**, meaning focus that came from the keyboard rather than the pointer, and exposes `data-focus-visible`. It also handles `disabled` vs `accessibleWhenDisabled` *(from knowledge)*.
- **Clickable** (extends Focusable). It makes Enter and Space fire click on non-native elements. Enter fires on keydown, Space on keyup, which matches native buttons. Options `clickOnEnter` and `clickOnSpace`. It adds `data-active` while pressed.
- **Command** (extends Clickable). It is button semantics on any element.
- **Higher widgets** are built from these. `CompositeItem` = Command + collection registration + roving. `MenuItem` = CompositeItem + hide-on-click. `ComboboxItem` = CompositeItem + set-value-on-click.

**For egui:** this is the right decomposition for L2. Write a `pressable(ui, id, rect) -> PressResponse` helper once. It handles pointer down/up/cancel, keyboard Enter-on-down and Space-on-up, `press_start` vs `press_up` vs click, focus-visible modality and touch-vs-mouse. Every button-like widget consumes it. egui's `Response::clicked()` already exists, but it lacks keyboard-vs-pointer modality, press-cancel semantics (drag-off), long-press and the Space-on-keyup nuance. React Aria's `usePress` is the gold-standard spec here and is covered in another research file.

### A.4 Combobox, Menu, Dialog in Ariakit

- **Combobox** *(from knowledge)*. It uses virtual focus, and `includesBaseElement` is true, so Up from the first item returns to the input. Options:
  - `autoSelect`: auto-highlight the first match.
  - `autoComplete` (`"list"`, `"inline"`, `"both"`, `"none"`): maps to `aria-autocomplete`.
  - `resetValueOnHide` and `resetValueOnSelect`.
  - The popover opens on typing; `showOnChange`, `showOnClick` and `showOnKeyPress` are configurable.

  Selection is synced with an optional `SelectStore` for "select with search", and a multi-select uses `selectedValue: string[]`. Ariakit documents that Home and End stay in the input (caret) and do not move the active item when `virtualFocus` is on.
- **Menu.** `MenuButton` + `Menu` + `MenuItem` / `MenuItemCheckbox` / `MenuItemRadio`, plus `Menubar`. Submenus are composed through store parents. It handles hover-intent (the pointer moving diagonally toward a submenu should not close it) and typeahead. Focus returns to the button on Esc and stays inside the menu on Tab (Tab closes the menu and moves on).
- **Dialog** *(from knowledge)*.
  - Rendered through a portal.
  - Modal mode makes the outside **inert**: `inert`, or `aria-hidden` plus focus guards where `inert` is unsupported.
  - Supports **nested dialogs**: a child dialog makes its parent inert, but outside-click on the child does not close the parent.
  - `hideOnInteractOutside` and `hideOnEscape`, both of which can be functions.
  - `getPersistentElements`: elements that remain interactive, such as toasts.
  - `autoFocusOnShow`/`initialFocus` and `autoFocusOnHide`/`finalFocus`.
  - `preventBodyScroll`.
  - `backdrop`.
  - `unmountOnHide`: keep it mounted for exit animations.
  - Uses an **"open" vs "mounted" vs "animating"** distinction to let CSS transitions finish before unmounting. Zag's `presence` machine and Base UI's `transitionStatus` solve the same problem.

**For egui:**

- Modality maps to an L2 "layer stack". While a modal is on top, input outside it is ignored by not passing hit tests below it. Focus is restricted to the modal's subtree, and Tab cycles inside it. AccessKit gets `Node::set_modal()` on the dialog node.
- egui `Area`/`Order::Foreground` gives z-order. You still need a *focus-scope stack* and an *outside-click / escape dismissal stack*. Escape closes only the topmost layer, and outside-click must not dismiss a parent when the click lands in a child popover.
- Keep the "present" state separate from the "open" state in L1 so that L3 can animate exits.

### A.5 Testing: `@ariakit/test`

From the package readme (https://github.com/ariakit/ariakit/tree/main/packages/ariakit-test and https://cdn.jsdelivr.net/npm/@ariakit/test@0.7.1/readme.md). It is experimental and not semver.

- **Entry points:** the root (interaction helpers), `/react` (render) and `/playwright` (queries). It expects a DOM with `PointerEvent`: happy-dom, jsdom 27+ or a real browser.
- **`click(el)`** runs the *full* sequence a browser runs:
  1. hover;
  2. `pointerdown` → `mousedown` → **focus** (falling back to the closest focusable ancestor; disabled elements get pointer events but no mouse events);
  3. `pointerup` → `mouseup` → `click`.

  A non-primary button fires `auxclick`.
- **`press(key)`** fires keydown and keyup *and applies the default browser action*: Tab moves focus, Enter activates buttons and Space clicks checkboxes. `press.down` and `press.up` split the two halves.
- **`type(text)`** sends per-key keydown, keypress, `input` (updating the value *and caret*) and keyup. `\b` maps to Backspace and `\n` to Enter.
- **`hover(el)`** sends `enter`/`over`/`move` to the new element and `leave` to the previously hovered one.
- **`select`** performs a text selection. **`dispatch`** fires a single raw event, re-routing pointer events from `pointer-events:none` elements to an ancestor, the way a browser does.
- **Pending `change` events flush before focus moves.** Pointer events carry realistic defaults (width/height 1, pressure 0.5).
- **`sleep()`** waits two animation frames plus a timeout, and the helpers call it internally. That catches bugs that only show up when effects run asynchronously.
- **Visibility shims.** A `getClientRects` shim makes hidden elements behave as in browsers, and happy-dom polyfills make it match jsdom and browsers ([changelog](https://cdn.jsdelivr.net/npm/@ariakit/test@0.7.1/CHANGELOG.md)).
- **Why.** Testing Library's `fireEvent` "is a lightweight wrapper around the browser's low-level dispatchEvent API… the browser usually does more than just trigger one event for one interaction" (user-event README). Ariakit goes further than user-event: its helpers emulate browser *default actions* (focus moves, label activation, hidden-element skipping), so component tests fail the same way a real browser would. **The same test file runs in jsdom/happy-dom AND under Playwright**, and every example on ariakit.com is itself a test fixture (`examples/*/test.ts` and `test-browser.ts`) *(from knowledge; verify)*.

**For egui — the single most important testing lesson**

Build an **`egui_kittest`-based driver that emits *realistic event sequences*, not just "set state"**. egui 0.29+ ships `egui_kittest`, which drives a `Harness` and queries the **AccessKit tree** by role and label. That is our testing-library equivalent. On top of it, write a `@ariakit/test`-style layer with these properties:

- `click(node)` sends `PointerMoved` → `PointerButton{pressed:true}` → frame → `PointerButton{pressed:false}` → frame, and asserts focus moved as the platform would.
- `press(Key::Tab)` sends the egui key event *and* checks that egui's own focus traversal ran. Run 2+ frames, because egui defers focus changes by one frame.
- `type_text("abc")` sends `Event::Text` and `Event::Key` per character, including IME composition variants: `Ime::Preedit` and `Ime::Commit` for CJK and Android.
- `hover` and `leave` emit pointer movement into and out of rects. A `touch_*` family uses `Event::Touch`, so the Android paths are covered.
- **`sleep`/`settle`** runs frames until `ctx.has_requested_repaint()` is false or a timeout is reached, to flush animations and delayed effects (tooltip delay, typeahead timeout). It needs a **mockable clock**, so L1 must take time as input (`now: Instant`/`f64`) and never call `Instant::now()` itself.
- Every example in the docs/gallery doubles as a test fixture, the Ariakit/Zag practice.

---

## Part B — Zag.js / Ark UI

Repo: https://github.com/chakra-ui/zag. Docs: https://zagjs.com. Ark UI (https://ark-ui.com) is the set of React/Vue/Solid/Svelte component wrappers over Zag. Chakra UI v3 and Park UI are styled on top of Ark. This is **exactly our planned layering**, and it is the closest analogue to our pure-Rust core.

### B.1 The model: machine + connect

Every component is two files plus DOM helpers:

- `xxx.machine.ts` holds the state machine (logic, effects, transitions).
- `xxx.connect.ts` is a pure function `connect(service, normalize) → api`. The api exposes state getters, imperative methods and **prop getters** for each part: `getRootProps()`, `getTriggerProps()`, `getItemProps({value})` and so on. Each returns ARIA attributes, `data-*` state attributes and event handlers.
- `xxx.dom.ts` holds ID and element lookups (`getTriggerId(scope)`).
- `xxx.anatomy.ts` lists the part names (`root`, `trigger`, `content`, `item`…), shared with the styling layer for slot recipes.
- `xxx.types.ts` declares the schema: props, context, refs, computed, events, states, actions, guards and effects.

The framework adapters `@zag-js/react`, `@zag-js/vue`, `@zag-js/solid` and `@zag-js/svelte` each implement only `useMachine` and `normalizeProps`. `normalizeProps` converts the generic JSX-ish prop names into the framework's conventions, e.g. `onClick` vs `onclick`, `htmlFor` vs `for`, `style` objects vs strings. **One logic core, N thin renderers.**

### B.2 Concrete machine format (Zag v1)

This is the real Toggle machine, fetched from [`toggle.machine.ts`](https://raw.githubusercontent.com/chakra-ui/zag/main/packages/machines/toggle/src/toggle.machine.ts):

```ts
export const machine = createMachine<ToggleSchema>({
  props({ props }) { return { defaultPressed: false, ...props } },
  context({ prop, bindable }) {
    return {
      pressed: bindable<boolean>(() => ({
        value: prop("pressed"),               // controlled if defined
        defaultValue: prop("defaultPressed"), // uncontrolled seed
        onChange(value) { prop("onPressedChange")?.(value) },
      })),
    }
  },
  initialState() { return "idle" },
  on: {
    "PRESS.TOGGLE": { actions: ["togglePressed"] },
    "PRESS.SET":    { actions: ["setPressed"] },
  },
  states: { idle: {} },
  implementations: {
    actions: {
      togglePressed({ context }) { context.set("pressed", !context.get("pressed")) },
      setPressed({ context, event }) { context.set("pressed", event.value) },
    },
  },
})
```

The connect side, summarized from [`toggle.connect.ts`](https://raw.githubusercontent.com/chakra-ui/zag/main/packages/machines/toggle/src/toggle.connect.ts):

- It reads `pressed` from context and `disabled` from props.
- `setPressed(v)` sends `PRESS.SET`.
- `getRootProps()` returns a `button` with `aria-pressed`, `data-state="on|off"`, `data-pressed` and `data-disabled`, plus an `onClick` that ignores `defaultPrevented` events and disabled state before sending `PRESS.TOGGLE`.

The Menu machine shows the full vocabulary ([`menu.machine.ts`](https://raw.githubusercontent.com/chakra-ui/zag/main/packages/machines/menu/src/menu.machine.ts), about 1,000 lines):

- **`props({props})`**: defaults merged with user props, e.g. `closeOnSelect: true`, `typeahead: true`, `loopFocus: false` and `positioning: {placement: "bottom-start", gutter: 8}`.
- **`context({prop, bindable, scope})`**: each reactive field is a **`bindable`** with `value` (controlled), `defaultValue`, `onChange` and an optional `hash` for equality. Examples: `highlightedValue`, `triggerValue`, `anchorPoint`, `currentPlacement` and `intentPolygon` (the submenu hover-intent triangle).
- **`refs()`**: non-reactive mutable data, such as the parent/children menu links, typeahead buffer state, animation-frame handles and `returnFocusEl`.
- **`computed`**: derived values such as `isRtl`, `isTypingAhead` and `highlightedId`.
- **`watch({track, action})`**: reactions to prop or context changes. Example: `track([() => prop("open")], () => action(["toggleVisibility"]))`, where `toggleVisibility` sends `CONTROLLED.OPEN` or `CONTROLLED.CLOSE`.
- **`initialState({prop})`**: `prop("open") || prop("defaultOpen") ? "open" : "idle"`.
- **`on`**: root-level transitions valid in any state.
- **`states`**: `idle`, `opening`, `"opening:contextmenu"`, `closing`, `closed` and `open`. Each state has:
  - `tags` (e.g. `["closed"]`, queried by connect as `state.hasTag("open")`);
  - `entry` and `exit` action lists;
  - `effects`, which are long-running subscriptions with cleanup;
  - `on`, mapping an event to a transition or an *array* of guarded transitions, where the first guard that passes wins.
- **Transitions**: `{ guard?, target?, actions? }`. Guards are composable: `const { not, and, or } = createGuards()`, and `guard: not("isSubmenu")`.
- **`implementations: { guards, actions, effects }`**. Effects return a cleanup function:

```ts
waitForOpenDelay({ send }) {
  const timer = setTimeout(() => send({ type: "DELAY.OPEN" }), 200)
  return () => clearTimeout(timer)
},
```

  The real effects include `waitForCloseDelay` (100 ms), `waitForLongPress` (700 ms), `trackInteractOutside`, `trackFocusVisible`, `trackPositioning` and `scrollToHighlightedItem`. An effect is active only *while the machine is in the state that lists it*, and leaving the state runs its cleanup. That is the old XState "activities" concept, renamed.

**The controlled-state pattern (very important).** Zag's menu declares transitions like this:

```ts
const openTransitions = [
  { guard: "isOpenControlled", actions: ["setTriggerValue", "invokeOnOpen"] }, // don't move!
  { target: "open",            actions: ["setTriggerValue", "invokeOnOpen"] },
]
```

When `open` is controlled, the machine **does not change state**; it only calls `onOpenChange`. The parent then updates the `open` prop, `watch` notices and sends `CONTROLLED.OPEN`, and only then does the machine enter `open`. This keeps the finite state and the controlled prop from diverging, which was a big source of bugs in v0.

**The e2e harness.** Zag tests per-component behavior with a Page-Object model, fetched from [`e2e/menu.e2e.ts`](https://raw.githubusercontent.com/chakra-ui/zag/main/e2e/menu.e2e.ts):

```ts
test("should have no accessibility violation", async () => { await I.checkAccessibility() }) // axe
test("a disabled trigger ignores keyboard activation", ...)   // Enter/Space/ArrowDown/ArrowUp
test("on typeahead, highlight matching item", ...)            // "E" → Edit, "E" → Export
test("on arrow keys, skip an item the page hides", ...)
```

The `e2e/` directory has about 80 spec files. They include *variant* specs that are a goldmine of edge cases:

- `menu-nested`, `menu-multiple-trigger`, `menu-initial-final-focus`, `menu-presence`;
- `dialog-non-modal`, `dialog-no-initial-focus`, `dialog-set-open`;
- `select-nested-dialog`, `tooltip-scroll`, `tabs-scrollable` and `popover-siblings`.

Each spec runs against an example app in each framework (`examples/next-ts`, `vue-ts`, `solid-ts`, `svelte-ts`) using a shared `models/*.model.ts` page object. That is how they prove all the framework adapters behave identically. `checkAccessibility()` runs `@axe-core/playwright` *(from knowledge; verify)*.

### B.3 Why v1 changed: lessons from the v0 → v1 migration

From https://zagjs.com/api/mdx/guides/migration:

- In v0, initial values lived in the machine and controlled values in `context`, and some components needed an `"open.controlled"` flag. That "can be initially confusing to users and is error prone." v1 has **just props**: `value`/`defaultValue` and `open`/`defaultOpen`, handled by `bindable`.
- `createMachine` became an identity function. `useMachine` returns a single `service` instead of a `[state, send]` tuple, and `activities` was renamed `effects`. `prop`, `context` and `refs` are passed separately instead of in one context object.
- The setter APIs `api.setCollection` and `api.setCount` were *removed* in favor of passing `collection` and `count` as **props**. Lesson: data that the parent owns should be props, not imperative sends.
- **Performance:** v1 moved "from an external store to native reactive primitives provided by each framework." The `bindable` is backed by `useState` in React, `ref` in Vue and signals in Solid and Svelte. They report a **1.5×–4× speedup** in 10k-instance stress tests, and **core shrank from 13.78 KB to 1.52 KB**.
- **On XState:** Zag started with an XState-inspired custom interpreter. The XState in the Wild podcast with Segun Adebayo (https://xstate-in-the-wild.transistor.fm/episodes/state-machines-in-zag-js-w-segun-adebayo/transcript) discusses why. They wanted statecharts for modeling complex interactions such as hover delays, long press and nested menus, but a full actor runtime was too heavy and too framework-coupled. So Zag kept the *statechart vocabulary* (states, events, guards, actions, entry/exit, effects, tags) and dropped hierarchical/parallel states, actors and the external store. Machines are **flat with string sub-state names** like `"opening:contextmenu"`. Inter-machine communication uses plain refs, e.g. menu `parent`/`children` refs with `PARENT.SET` and `CHILD.SET` events.

### B.4 Ark UI layering

- Ark wraps each `connect()` api into compound components: `<Menu.Root>`, `<Menu.Trigger>`, `<Menu.Content>`, `<Menu.Item>`.
- **`asChild`** merges props onto a child element.
- **`data-scope="menu" data-part="item"`** attributes, plus `data-state`, `data-highlighted` and `data-disabled`, are the *styling contract*. Chakra v3 "slot recipes" target the anatomy parts.
- `Presence` and `lazyMount`/`unmountOnExit` handle exit animations.
- **Lesson:** the headless layer exposes a *stable vocabulary of part names and state attributes*. The styled layer is purely a function of `(part, state) → style`.

### B.5 What this means for an egui/Rust port

This is the blueprint for L1. A concrete Rust shape:

```rust
// L1 (no egui): crate `xxx-core`
pub trait Machine {
    type Props;            // user config, incl. Option<T> controlled values
    type State: Copy + Eq; // finite state enum (Idle, Open, Opening, …)
    type Ctx;              // extended state: highlighted, typeahead buf, …
    type Event;            // Input events (semantic, NOT raw egui events)
    type Effect;           // Outputs: FocusItem(id), StartTimer{id,ms}, CancelTimer, Emit(Change), ScrollIntoView(id)…
    fn transition(&mut self, props: &Self::Props, ev: Self::Event, now: Time) -> SmallVec<[Self::Effect; 4]>;
}
```

Key decisions inspired by Zag:

1. **Effects as returned data, not closures.** Zag effects run `setTimeout` and DOM listeners. In Rust, `transition` should *return* `Effect` values, the Elm architecture and "sans-IO" style. L2 executes them: request focus, `ctx.request_repaint_after(ms)`, scroll. Then L1 needs no timers or allocation-heavy callbacks, and tests just assert the effect lists. Timers are modeled as "deadline in Ctx; L2 sends `Event::Tick(now)`". That fits egui's per-frame loop perfectly.
2. **`bindable` maps to `Controllable<T>`.** Copy the controlled rule exactly. When a value is controlled, the machine emits `Effect::RequestChange(new)` and does **not** mutate. The next frame's props carry the new value, and a "watch" step diffs the props and fires `Controlled*` events. egui's immediate mode makes this *natural*: props arrive every frame, so "watch" is just comparing with last frame's props.
3. **Flat states plus tags.** Use a Rust enum without hierarchy, and derive tags with `fn is_open(&self) -> bool` or a match.
4. **`connect()` maps to a per-frame "api" struct.** L2 calls `let api = menu::connect(&machine, &props)`. It exposes `api.trigger_a11y()` → `accesskit::Node` fields (role, expanded, controls, active_descendant…), plus state flags for the caller's painter (`api.item_state(i) -> ItemState { highlighted, disabled, checked }`). The `data-*` equivalent is a plain `struct PartState` that L3 maps to styles.
5. **Anatomy.** A `Part` enum per component, used by the L3 theming API in the style of slot recipes.
6. **Testing like Zag.**
   - L1 unit tests check transitions and effect outputs.
   - L2 integration tests use `egui_kittest` with page-object helpers modeled on Zag's `models/*.model.ts`, e.g. `MenuModel::press_key`, `see_item_highlighted("Edit")`.
   - An a11y-lint pass replaces axe: walk the AccessKit tree and assert invariants (every focusable node has a name; `aria-controls` targets exist; a listbox contains only options; and so on).
   - **Port the scenario list of Zag's e2e directory** (about 80 specs) as a starter test catalogue.
7. **Collections as props.** Zag v1 removed `setCollection` in favor of a `collection` prop. The list of items is *data passed in*, with `item_to_value`, `item_to_string` and `is_item_disabled` functions. Do the same; it also enables virtualization.
8. **Sub-machines.** Zag composes reusable modules: `@zag-js/dismissable` (outside interaction plus Esc layering), `@zag-js/focus-visible`, `@zag-js/popper` (positioning), `@zag-js/interact-outside`, `@zag-js/aria-hidden`, `@zag-js/focus-trap`, `@zag-js/remove-scroll`, `@zag-js/collection`, `@zag-js/dom-query` (typeahead `getByTypeahead`) and `@zag-js/rect-utils` (hover-intent polygons). We need Rust equivalents as small crates or modules: `dismiss_stack`, `focus_scope`, `typeahead`, `place` (Floating-UI-style placement: flip, shift, size, arrow), `hover_intent` and `collection`.

---

## Part C — WAI-ARIA Authoring Practices Guide (APG): the spec

Index: https://www.w3.org/WAI/ARIA/apg/patterns/. The **30 patterns** on the index are:

Accordion · Alert · Alert and Message Dialogs · Breadcrumb · Button · Carousel · Checkbox · Combobox · Dialog (Modal) · Disclosure · Feed · Grid · Landmarks · Link · Listbox · Menu and Menubar · Menu Button · Meter · Radio Group · Slider · Slider (Multi-Thumb) · Spinbutton · Switch · Table · Tabs · Toolbar · Tooltip · Tree View · Treegrid · Window Splitter.

Practice guides (https://www.w3.org/WAI/ARIA/apg/practices/) cover:

- Landmark Regions;
- Providing Accessible Names and Descriptions;
- Developing a Keyboard Interface (roving tabindex vs aria-activedescendant, focus visibility, keyboard shortcuts);
- Grid and Table Properties;
- Communicating Value and Limits for Range Widgets;
- Structural Roles;
- Hiding Semantics with the presentation Role.

**Read Me First** (https://www.w3.org/WAI/ARIA/apg/practices/read-me-first/) carries these caveats:

- "No ARIA is better than bad ARIA." A role is a *promise* of keyboard behavior.
- Examples are tested only on current Chrome, Firefox and Safari and contain no workarounds for AT bugs.
- **APG says nothing about mobile or touch.** Some ARIA is unsupported on mobile, and there is no standard touch interaction model. We must define our own Android behavior, presumably following TalkBack conventions.

**AT support data:**

- The APG pattern pages carry an "Assistive Technology Support" section fed by the **ARIA-AT project** (https://aria-at.w3.org). ARIA-AT runs standardized test plans for JAWS, NVDA and VoiceOver (macOS) against the APG examples.
- Known problem areas *(from knowledge; verify the per-plan ARIA-AT reports)*:
  - `aria-activedescendant` comboboxes on VoiceOver/Safari, where the active option is sometimes not announced;
  - menubar and menu-button behavior differences;
  - spinbutton value announcements;
  - `aria-haspopup` values other than `true`/`menu` being announced inconsistently;
  - grid/treegrid mode switching.
- **Takeaway:** prefer *real focus* (roving) wherever possible, and use activedescendant only where the caret must stay put, i.e. combobox.

The tables below use these abbreviations: `exp` = `aria-expanded`, `sel` = `aria-selected`, `ctl` = `aria-controls`, `lab` = `aria-labelledby`/`aria-label`, `ad` = `aria-activedescendant`. "Rec" means recommended and "Opt" optional. AccessKit equivalents follow in Part C.3.

### C.1 Pattern-by-pattern spec (patterns that matter)

**Accordion** (https://www.w3.org/WAI/ARIA/apg/patterns/accordion/)

- **Keys:**
  - Enter/Space on a header toggles its panel. In single-expand mode, a panel that may not be collapsed has `aria-disabled=true` on its header.
  - Tab and Shift+Tab use normal order.
  - Opt: Down/Up move to the next/previous header, wrapping is optional; Home/End go to the first/last header.
- **Roles:** each header is a `button` inside an element with role `heading` and an `aria-level`. The button has `exp` and `ctl` pointing to its panel. Opt: the panel is a `region` labelled by the button. Avoid `region` when there are more than about 6 panels, because of landmark proliferation.

**Alert** (https://www.w3.org/WAI/ARIA/apg/patterns/alert/)

- **Role:** `alert`, which implies `aria-live=assertive` and `aria-atomic=true`.
- **Behavior:** no keyboard interaction, and it must *not* move focus. Avoid alerts that disappear automatically.
- **AccessKit:** `Role::Alert` + `Live::Assertive`.

**Alert dialog** (https://www.w3.org/WAI/ARIA/apg/patterns/alertdialog/)

- Same as Dialog, but role `alertdialog`, and it is labelled *and* described: `aria-describedby` points to the message.
- Initial focus usually goes to the least destructive action.

**Breadcrumb** (https://www.w3.org/WAI/ARIA/apg/patterns/breadcrumb/)

- **Structure:** a `nav` landmark with `lab` "Breadcrumb", containing a list of links.
- The current page's link has `aria-current="page"`.
- Separators are decorative and not exposed (CSS or `aria-hidden`).
- **Keys:** none beyond links.

**Button / Toggle button** (https://www.w3.org/WAI/ARIA/apg/patterns/button/)

- **Keys:** Enter and Space activate. After activation, focus follows context: it stays put, or moves into or after a dialog.
- **Roles:** `button`. A toggle button has `aria-pressed` set to `true`, `false` or `mixed`, and **its label must not change** when the state changes. A menu button has `aria-haspopup`. A disabled button has `aria-disabled`.

**Carousel** (https://www.w3.org/WAI/ARIA/apg/patterns/carousel/)

- **Rotation:**
  - Auto-rotation **stops while keyboard focus or hover** is anywhere in the carousel.
  - A rotation control (play/pause) is the first focusable element.
  - Next/prev slide buttons.
- **Roles:**
  - The container is `region` or `group` with `aria-roledescription="carousel"` and a label.
  - Each slide is `group` with `aria-roledescription="slide"` and a label such as "3 of 6".
  - The live region is `aria-live="off"` while rotating and `polite` when stopped.
- **Tabbed variant:** the slide picker uses the Tabs pattern.

**Checkbox** (https://www.w3.org/WAI/ARIA/apg/patterns/checkbox/)

- **Keys:** Space toggles. Enter does nothing by default.
- **Roles:** `checkbox` with `aria-checked` set to `true`, `false` or `mixed`.
- **Tri-state:** a parent checkbox cycles mixed → checked → unchecked → mixed, restoring the previous mixed selection.
- A group uses `group` with a label.

**Combobox** (https://www.w3.org/WAI/ARIA/apg/patterns/combobox/). This is the hardest pattern, so it gets the most detail.

- **Roles:**
  - The input has role `combobox`, plus `exp`, `ctl` pointing to the popup, `aria-haspopup` (`listbox` is the default, or `grid`, `tree`, `dialog`), `aria-autocomplete` (`none`, `list` or `both`) and **`ad`** pointing to the highlighted option while DOM focus stays in the input.
  - Popup options have `sel=true` on the *highlighted* option in single-select listboxes.
- **Keys with focus in the input:**
  - Down opens the popup and moves to the first or selected option. Alt+Down only opens it.
  - Up opens and goes to the last option (Opt).
  - Enter accepts the highlighted option and closes the popup.
  - Escape closes the popup, or clears the input if it is already closed (Opt).
  - Alt+Up accepts and closes.
  - Printable characters type into the input.
  - Left and Right move the caret and return focus to the input from the popup.
  - Home and End go to the start/end of the input text.
- **Keys with the listbox popup "focused"** (virtually):
  - Down and Up move with Opt wrap.
  - Enter accepts.
  - Escape closes and returns to the input.
  - Right/Left return to the input, moving the caret.
  - Home and End move *the caret* (Opt: the first/last option).
  - Printable characters type into the input.
- **Variants:**
  - "select-only" combobox: no text, the trigger itself has role `combobox`, and typeahead works on the options.
  - `aria-autocomplete=list` with automatic selection: the first match is highlighted and Enter accepts it.
  - `both`: an inline completion is selected in the input.
- **Grid popup:** Up and Down move rows, Left and Right move cells.
- **ARIA 1.2 changed the structure.** The combobox role is on the input itself, not on a wrapper; that wrapper structure was ARIA 1.1. Many old libraries are wrong.

**Dialog (modal)** (https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/)

- **Keys:**
  - Tab and Shift+Tab cycle *within* the dialog, wrapping from the last element to the first and vice versa.
  - Escape closes it.
- **Focus:**
  - On open, focus goes to the first focusable element. If that would scroll the content, focus goes to static content at the top instead, using `tabindex=-1`. For destructive dialogs it goes to the least destructive action.
  - On close, focus returns to the invoking element, unless that element is gone or the workflow dictates otherwise.
- **Roles:** `dialog` with `aria-modal=true`, a label (`lab`, usually the title) and an Opt `aria-describedby`. Content outside the dialog is inert.

**Disclosure** (https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/)

- **Structure:** a `button` with `exp` and Opt `ctl`.
- **Keys:** Enter and Space toggle.

**Feed** (https://www.w3.org/WAI/ARIA/apg/patterns/feed/)

- **Roles:**
  - The container is `feed`.
  - Each item is an `article` with a label, `aria-posinset`, and `aria-setsize`; the set size is −1 if unknown.
  - The feed sets `aria-busy=true` while loading.
- **Keys** with focus on an article:
  - PageDown and PageUp move to the next/previous article.
  - Ctrl+End moves to the first focusable element after the feed.
  - Ctrl+Home moves to the first focusable element before it.
- **Relevance:** important for our virtualized and infinite lists.

**Grid** (https://www.w3.org/WAI/ARIA/apg/patterns/grid/)

- **Roles:** `grid` contains `row`s, which contain `gridcell`, `columnheader` and `rowheader`. Optional properties: `aria-rowcount`/`aria-colcount` and `aria-rowindex`/`aria-colindex` for virtualized grids, `sel` and `aria-readonly`, and `aria-multiselectable`.
- **Keys:**
  - Arrows move one cell; there is no wrap by default.
  - PageDown and PageUp move by an author-defined number of rows.
  - Home and End go to the first/last cell in the row.
  - Ctrl+Home and Ctrl+End go to the first/last cell in the grid.
- **Selection (Opt):**
  - Ctrl+Space selects the column; Shift+Space selects the row.
  - Ctrl+A selects all.
  - Shift+Arrow extends the selection.
- **Cells with widgets:** Enter or F2 enters "edit/interaction mode" inside the cell, and Escape exits it.
- **Layout grids** use the same keys but may wrap.

**Link** (https://www.w3.org/WAI/ARIA/apg/patterns/link/)

- **Role:** `link`.
- **Keys:** Enter activates. Shift+F10 opens the context menu (Opt).
- **AccessKit:** `Role::Link` with a URL. egui's `Hyperlink` already exists.

**Listbox** (https://www.w3.org/WAI/ARIA/apg/patterns/listbox/)

- **Roles:** `listbox` with a label and Opt `aria-multiselectable` and `aria-orientation`. It contains `option`s, grouped by Opt `group`. Options have `sel` or `aria-checked`, and `aria-setsize`/`aria-posinset` when not all options are present.
- **Keys:**
  - Down and Up move.
  - Home and End go to the first/last option (Opt).
  - Typeahead: a single character goes to the next item starting with it; rapidly typed characters match a multi-character prefix (Rec when there are more than 7 options).
  - On focus entry with no selection, the first option is focused (single-select may auto-select it).
- **Multi-select, recommended model:**
  - Space toggles the focused option.
  - Shift+Down and Shift+Up move and toggle.
  - Shift+Space selects a contiguous range from the last selected option.
  - Ctrl+Shift+Home and Ctrl+Shift+End select up to the first/last option.
  - Ctrl+A selects all.
- **Alternative multi-select model:** moving focus without modifiers does not select. Ctrl+arrows move without selecting, and Ctrl+Space toggles.

**Menu / Menubar** (https://www.w3.org/WAI/ARIA/apg/patterns/menubar/)

- **Roles:** `menu` or `menubar` (horizontal by default) contains `menuitem`, `menuitemcheckbox` (`aria-checked`) and `menuitemradio` (`aria-checked`, grouped with `group`), plus `separator`. An item that opens a submenu has `aria-haspopup=menu` and `exp`. A menu is labelled by its button or parent item. Opt `aria-orientation`.
- **Keys inside a menu:**
  - Enter activates. On a parent item, it opens the submenu and focuses its first item.
  - Space toggles a checkbox or radio item (Opt: activates other items too).
  - Down and Up move with wrap (Opt).
  - Right on a parent item opens its submenu. Otherwise, inside a submenu of a menubar, it closes the submenu and moves to the next menubar item, opening that item's menu if it has one.
  - Left closes a submenu and returns to its parent item. In a top-level menu of a menubar, it moves to the previous menubar item.
  - Home and End go to the first/last item.
  - Escape closes the menu and returns focus to the parent item or button.
  - Typeahead moves to the next item starting with the character.
  - **Tab** closes all menus and moves focus out; menus are not tab stops inside.
- **Keys in a menubar:**
  - Right and Left move between items with wrap.
  - Down opens the submenu and goes to its first item; Up opens it and goes to its last item (Opt).
  - Enter and Space open the submenu.
- **Focus:** only the menubar has a tab stop, with roving between its items. Disabled items stay focusable and are announced as disabled.

**Menu Button** (https://www.w3.org/WAI/ARIA/apg/patterns/menu-button/)

- **Roles:** a `button` with `aria-haspopup` (`true`/`menu`), `exp` while open, and Opt `ctl`.
- **Keys:**
  - Enter, Space and Down open the menu and focus the first item.
  - Up (Opt) opens it and focuses the last item.
- **Variants:** the "Actions" example uses roving focus and the "Actions (activedescendant)" example uses `ad`.

**Meter** (https://www.w3.org/WAI/ARIA/apg/patterns/meter/)

- **Role:** `meter` with `aria-valuenow`, `aria-valuemin` and `aria-valuemax`, Opt `aria-valuetext`, and a label.
- **Behavior:** not interactive. Do not use it for progress; use `progressbar` for that.

**Radio Group** (https://www.w3.org/WAI/ARIA/apg/patterns/radio/)

- **Roles:** `radiogroup` with a label, containing `radio`s with `aria-checked`.
- **Keys:**
  - Tab moves to the checked radio, or to the first one if none is checked; the group is one tab stop.
  - Space checks the focused radio if it is unchecked.
  - Right/Down move to the next radio *and check it*, with wrap. Left/Up do the same toward the previous radio.
- **Toolbar variant:** in a toolbar, arrows move without checking.

**Slider** (https://www.w3.org/WAI/ARIA/apg/patterns/slider/)

- **Roles:** the thumb has role `slider`, with `aria-valuenow`/`min`/`max`, `aria-valuetext` when the number alone is not meaningful, `aria-orientation` (horizontal by default) and a label.
- **Keys:**
  - Right/Up increase by one step; Left/Down decrease by one step.
  - PageUp and PageDown change by a larger step (Opt).
  - Home and End go to the min/max.
- **RTL:** a horizontal slider in RTL is commonly inverted.
- **Multi-thumb** (https://www.w3.org/WAI/ARIA/apg/patterns/slider-multithumb/): each thumb is its own slider. Each thumb's min/max reflect the neighboring thumbs. Tab order stays constant even when thumbs cross or are blocked.

**Spinbutton** (https://www.w3.org/WAI/ARIA/apg/patterns/spinbutton/)

- **Roles:** `spinbutton` with `aria-valuenow`, `min`, `max`, `aria-valuetext` and `aria-invalid`. It is usually an editable text input.
- **Keys:**
  - Up and Down step by one.
  - Home and End go to the min/max (only if defined).
  - PageUp and PageDown take a large step (Opt).
- **Inc/dec buttons:** they are Opt and should usually be `tabindex=-1`, i.e. not in the tab order.

**Switch** (https://www.w3.org/WAI/ARIA/apg/patterns/switch/)

- **Roles:** `switch` with `aria-checked` set to `true` or `false` only (no mixed). The label must not change with the state.
- **Keys:** Space toggles; Enter toggles (Opt).

**Tabs** (https://www.w3.org/WAI/ARIA/apg/patterns/tabs/)

- **Roles:**
  - `tablist` with a label and `aria-orientation`.
  - Each `tab` has `sel=true` when active, `ctl` pointing to its panel, and Opt `aria-haspopup` for a deletable tab with a menu.
  - Each `tabpanel` is labelled by its tab. A tabpanel gets `tabindex=0` only if it has no focusable content.
- **Keys:**
  - Tab enters the tablist on the *active* tab; the next Tab goes to the panel.
  - Left and Right move with wrap (Up and Down when vertical).
  - Home and End go to the first/last tab.
  - Space and Enter activate in manual mode.
  - Delete removes a deletable tab (Opt).
  - Shift+F10 opens an associated popup (Opt).
- **Activation:** *automatic* activation (the panel shows on focus) is Rec only when showing a panel is instant. Otherwise use *manual* activation.

**Toolbar** (https://www.w3.org/WAI/ARIA/apg/patterns/toolbar/)

- **Roles:** `toolbar` with a label (Rec when there is more than one toolbar) and `aria-orientation`.
- **Keys:**
  - Tab enters the toolbar, landing on the last focused control or the first one.
  - Left and Right move between controls, with Opt wrap.
  - Home and End go to the first/last control.
- **Controls inside:** inner widgets that use arrows themselves (a text input or radio group) keep their own arrows. A single-line text input should be the last control, or should only react to arrows when its caret is at an edge.

**Tooltip** (https://www.w3.org/WAI/ARIA/apg/patterns/tooltip/)

- **Roles:** `tooltip`. The trigger has `aria-describedby` pointing to the tooltip.
- **Keys:** Escape dismisses it.
- **Behavior:**
  - It shows on focus *and* on hover after a delay, and hides on blur or mouse leave.
  - It must not receive focus and contains no interactive content; use a non-modal dialog for that.
- **Status:** the pattern page is still marked "work in progress" by APG.
- **WCAG 1.4.13** (hover/focus content) adds three requirements:
  - *Dismissible* (Escape) without moving the pointer.
  - *Hoverable*: the pointer can move onto the tooltip without it closing.
  - *Persistent* until dismissed.

**Tree View** (https://www.w3.org/WAI/ARIA/apg/patterns/treeview/)

- **Roles:** `tree` (Opt `aria-multiselectable`) contains `treeitem`s, with child `group`s. A parent node has `exp`. Nodes have `aria-level`, `aria-setsize` and `aria-posinset`, which are needed if not all nodes are present (lazy or virtual). Selection uses `sel` or `aria-checked`.
- **Keys:**
  - Down and Up move to the next/previous *visible* node, with no wrap.
  - Right on a closed node opens it. On an open node it moves to the first child. On an end node it does nothing.
  - Left on an open node closes it. On a child node it moves to the parent. On a closed root it does nothing.
  - Home and End go to the first/last visible node.
  - Enter performs the default action.
  - Typeahead goes to the next visible node starting with the character.
  - `*` expands all siblings (Opt).
- **Multi-select:** same as listbox, including Shift+arrows, Ctrl+A and Shift+Space ranges.
- **Treegrid:** combines these keys with grid cell navigation (https://www.w3.org/WAI/ARIA/apg/patterns/treegrid/).

**Window Splitter** (https://www.w3.org/WAI/ARIA/apg/patterns/windowsplitter/)

- **Role:** `separator`, focusable, with `aria-valuenow`, `min`, `max` and `ctl` pointing to the primary pane.
- **Keys:**
  - Left/Right (vertical splitter) or Up/Down (horizontal splitter) move the splitter.
  - Enter collapses or restores it.
  - Home and End go to the min/max (Opt).
  - F6 cycles panes (Opt).
- **Relevance:** important for desktop apps.

**Others, briefly:** Landmarks (`banner`, `main`, `navigation`, `complementary`, `contentinfo`, `region`, `search`, `form`) · Table (static `table`/`row`/`cell`, no keyboard interaction) · Button already covered.

### C.2 Cross-cutting keyboard rules (practice "Developing a Keyboard Interface")

https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/

1. **One tab stop per composite widget.** Arrows navigate inside it. Implement this with roving tabindex or aria-activedescendant.
2. **Focus must always be visible.** Do not move focus on hover. Keep the last position when re-entering a composite (listbox, tree, tabs, grid).
3. **Disabled elements.** They are *not focusable* in general, **except** that inside composites (menu items, tabs, listbox options, tree items) they *should remain focusable* so users can discover them.
4. **Reserved OS and AT keys.** Avoid shortcuts that conflict with AT and OS keys, e.g. the NVDA and JAWS modifiers, and VoiceOver's Ctrl+Option.
5. **Use `aria-keyshortcuts`** to expose shortcuts, which AccessKit supports as `keyboard_shortcut`.
6. **Page Up/Down, Home/End.** Their meanings are standardized per widget, as in the tables above.

### C.3 AccessKit mapping notes

Each APG requirement needs an AccessKit equivalent:

- **Roles:** `accesskit::Role::{Button, CheckBox, Switch, RadioButton, RadioGroup, ComboBox, ListBox, ListBoxOption, Menu, MenuBar, MenuItem, MenuItemCheckBox, MenuItemRadio, Tab, TabList, TabPanel, Tree, TreeItem, Grid, Row, Cell(GridCell), Slider, SpinButton, Meter, Tooltip, Dialog, AlertDialog, Alert, Toolbar, Feed, Article, Splitter, Link, Navigation, Group, Heading, ProgressIndicator}`.
- **Properties:** `toggled` (aria-checked/pressed: `True`, `False` or `Mixed`), `expanded`, `selected`, `controls`, `labelled_by`, `described_by`, `active_descendant`, `has_popup`, `modal`, `numeric_value`, `min_numeric_value`, `max_numeric_value`, `numeric_value_step`, `value` (valuetext), `orientation`, `level`, `size_of_set`, `position_in_set`, `row_count`/`column_count`/`row_index`/`column_index`, `live`, `busy`, `keyboard_shortcut`, `disabled`, `read_only`, `invalid` and `role_description`.

  **Verify each against the current `accesskit` crate version pinned by egui 0.36.**
- **Actions.** AT can *drive* widgets, so the headless layer must handle incoming `ActionRequest`s, not just keyboard input. Without this, TalkBack and VoiceOver users can't operate sliders or menus. The actions are:
  - `Action::Click`
  - `Focus`
  - `Expand` and `Collapse`
  - `Increment` and `Decrement` (slider, spinbutton)
  - `SetValue`
  - `ScrollIntoView`
  - `ShowContextMenu`
  - `SetTextSelection`
- **egui today.** egui's `Response::widget_info` covers only a subset; there is no `active_descendant`, `controls` or `labelled_by` in its high-level API. L2 must use `ctx.accesskit_node_builder(id, |node| …)` directly *(verify the 0.36 API name)*.

---

## Part D — Headless UI (Tailwind) and Downshift

### D.1 Headless UI

https://headlessui.com, repo https://github.com/tailwindlabs/headlessui.

- **What it is:** a small component set: Menu, Listbox, Combobox, Dialog, Popover, Disclosure, RadioGroup, Switch, Tabs, Transition, plus Field, Label, Description, Fieldset, Input, Checkbox and Select.
- **Render props** expose state, e.g. `{({ open, active, selected, disabled }) => …}`. Since v2 there are also **`data-*` attributes** (`data-open`, `data-focus`, `data-hover`, `data-active`, `data-selected`, `data-disabled`, `data-checked`) so plain Tailwind variants can style it.
- **`as` prop** chooses the element.
- **v2 integrated Floating UI** (`anchor="bottom start"`) and React Aria's interaction hooks (`useFocusRing`, `useHover`, `usePress`). Notably, Tailwind chose *to depend on React Aria* for interaction correctness rather than reimplement it *(from knowledge; verify in the Headless UI v2 release post at https://tailwindcss.com/blog/headless-ui-v2)*. That says a lot about how hard press, hover and focus-visible are.
- **Virtualized Combobox** (`virtual={{ options }}`, v2) uses TanStack Virtual. Lesson: virtualization must be designed into the collection API.
- **Transition model:** data attributes `data-closed`, `data-enter`, `data-leave` and `data-transition`, which mirror the "present vs open" split.
- **Lesson for us:** the `data-*` state-attribute contract corresponds to our `PartState` struct. A tiny, well-chosen component set beats breadth at first.

### D.2 Downshift

https://github.com/downshift-js/downshift, by Kent C. Dodds, now maintained by Silviu Alexandru Avram.

- **Prop getters.** Hooks `useCombobox`, `useSelect` and `useMultipleSelection` return `getToggleButtonProps()`, `getLabelProps()`, `getMenuProps()`, `getInputProps()` and `getItemProps({item, index})`.
  - The user *passes their own props through the getter*, e.g. `getItemProps({ onClick: mine, item, index })`.
  - The getter **composes** handlers: it calls the user's handler first, and the library's handler runs only if the user didn't call `event.preventDownshiftDefault` or `preventDefault`.
  - It also merges refs (`refKey`) and ARIA attributes.

  Zag's `getXProps` and React Aria's `mergeProps` descend from this.
- **`stateReducer(state, {type, changes})`.** Every internal state transition passes through a user-supplied reducer *before* it is committed:
  - `type` is a named change type, e.g. `useCombobox.stateChangeTypes.InputKeyDownEnter`, `ItemClick`, `InputBlur` or `FunctionSelectItem`.
  - `changes` is what the library proposes.
  - The user returns modified changes. Examples: keep the menu open after selecting (a multi-select pattern) or don't clear the input on blur.

  This is the most powerful *escape hatch* in the headless world. It lets users change behavior without forking, and without the library adding a boolean prop for every request.
- **`onStateChange` and per-field `onXChange`** callbacks, plus fully controlled props (`isOpen`, `highlightedIndex`, `inputValue`, `selectedItem`).
- **a11y status messages.** Downshift historically managed its own `aria-live` region ("5 results available, use up and down arrow keys…") through `getA11yStatusMessage`. That compensated for weak combobox AT support, and the v9 changes dropped the default.
- **Collections:** `items` are passed as a prop, and the user maps them with `itemToString` and `itemToKey`. This is the same "collection as data" lesson as Zag v1.

**For egui/Rust:**

- **stateReducer translates directly** and is cheap to add to L1. Every machine exposes an optional `reducer: Option<&dyn Fn(&State, ChangeType, Proposed) -> Proposed>`, or a trait hook. Because L1 already returns proposed changes as data (Part B.5 #1), inserting a reducer is trivial. **Strongly recommend adopting this.** It ends most "can you add a prop for X" requests.
- **Prop-getter composition** becomes "user handler first, can veto". In egui that maps to the caller inspecting the `Response`/events *before* calling `widget.handle(ui)`, or to an `on_key` hook that returns `Handled`/`Continue`. Define a `Propagation` enum early.
- **Named change types** double as a test vocabulary and a debugging log: `trace!("{:?}", change_type)`.

---

## Part E — Synthesis: decisions to take into the plan

1. **L1 = Zag-style flat machines, but sans-IO.**
   - Each machine takes `(props, event, now)` and returns `Vec<Effect>`.
   - Inputs are semantic events: `ArrowDown`, `PointerDownOn(Part, idx)`, `Tick`, `Ax(ActionRequest)`.
   - Outputs: focus, timer, emit-change, scroll, announce.
   - No egui, no clocks, no allocation in the hot path.
2. **Controlled/uncontrolled via `Controllable<T>`**, with the Zag rule: when a value is controlled, request the change and wait for props.
3. **A Downshift-style `reducer` hook** plus named change types on every machine.
4. **A shared `composite` navigation module.**
   - It is a pure function covering 1D, 2D and tree, with loop/wrap/shift, RTL, orientation and disabled-but-focusable handling. Typeahead is a separate tiny state machine with an injectable clock.
   - Both **roving (real egui focus)** and **virtual (`active_descendant`)** modes are supported. Roving is the default; virtual is used for combobox only. Validate virtual focus on every AccessKit adapter.
5. **L2 utility crates or modules mirroring Zag's packages:** `press`, `focus_visible`, `focus_scope`/trap, `dismiss_stack` (Esc and outside-click layering), `presence` (open vs mounted), `place` (anchor positioning), `hover_intent`, `live_announcer` and `collection` (including virtualization).
6. **`connect()` equivalent.**
   - Per component, a per-frame `Api` builds AccessKit node properties for each anatomy `Part` and exposes `PartState` flags.
   - The caller paints. L3 maps `(Part, PartState)` to visuals, like `data-scope`/`data-part` in Ark and Chakra.
7. **Handle AccessKit `ActionRequest`s in every component.** This is mandatory for Android TalkBack and for VoiceOver.
8. **Spec = APG tables above.** The ARIA-AT results decide defaults (prefer real focus). Write our own touch/TalkBack spec, since APG is silent on it.
9. **Testing stack** (mirrors Ariakit and Zag):
   - (a) L1 property and unit tests on transitions and effects, with proptest for random event sequences and invariants such as "highlighted is never a disabled item when skip-disabled is set".
   - (b) An L2 `egui_kittest` harness with an **`@ariakit/test`-style realistic event driver**: click is a full pointer sequence, `press` applies egui default actions, `type` includes IME, `settle` uses a mock clock.
   - (c) Page-object models per component, porting **Zag's ~80 e2e scenario files** and **APG's keyboard tables** as test checklists.
   - (d) An **AccessKit-tree lint**, our "axe": names present, controls targets exist, role parent/child rules, value ranges valid.
   - (e) Real-AT manual matrices per release: NVDA+Windows, Narrator, VoiceOver macOS, Orca, TalkBack. Follow the ARIA-AT methodology.
   - (f) Snapshot tests of the AccessKit tree, kept as a stable textual dump.

### Key URLs

- Ariakit: https://github.com/ariakit/ariakit · https://ariakit.com/guide/component-stores · https://ariakit.com/components/composite · https://github.com/ariakit/ariakit/tree/main/packages/ariakit-test
- Zag: https://github.com/chakra-ui/zag · https://zagjs.com/api/mdx/guides/migration · `packages/machines/*/src/*.machine.ts` · `e2e/*.e2e.ts` · Ark UI: https://ark-ui.com · XState-in-the-wild interview: https://xstate-in-the-wild.transistor.fm/episodes/state-machines-in-zag-js-w-segun-adebayo/transcript
- APG: https://www.w3.org/WAI/ARIA/apg/patterns/ · https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/ · https://www.w3.org/WAI/ARIA/apg/practices/read-me-first/ · ARIA-AT: https://aria-at.w3.org
- Headless UI: https://headlessui.com · Downshift: https://github.com/downshift-js/downshift (README sections "stateReducer", "prop getters")
- Testing Library user-event rationale: https://testing-library.com/user-event
