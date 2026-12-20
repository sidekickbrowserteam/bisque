# 01 — React Aria / React Stately / React Aria Components: deep research for a headless egui + AccessKit port

Researched 2026-12-21 against `adobe/react-spectrum@main`. All source/test paths below are from the live repo tree. **The repo was restructured in 2025–26.** Per the 2025 dependencies RFC, all hook code now lives inside the monopackages (`packages/react-aria/src/*`, `packages/react-stately/src/*`, `packages/react-aria-components/src/*`). The old `@react-aria/*` package folders still exist for compatibility. Older blog posts and links therefore point to paths like `packages/@react-aria/interactions/src/usePress.ts`, which now live at `packages/react-aria/src/interactions/usePress.ts`.

Repo root: https://github.com/adobe/react-spectrum (license **Apache-2.0**: https://github.com/adobe/react-spectrum/blob/main/LICENSE, plus https://github.com/adobe/react-spectrum/blob/main/NOTICE.txt).

---

## 0. TL;DR — the ten things to copy

1. **Three layers, and the state layer never touches the platform.** State hooks hold controlled and uncontrolled state with no UI. Behavior hooks map platform events to state and return accessibility props. The themed component only renders. ([2019 v3 architecture RFC](https://github.com/adobe/react-spectrum/blob/main/rfcs/2019-v3-architecture.md)) → Our crates should be `core` (no egui), then `egui-headless`, then `styled`.
2. **One semantic "press" event replaces click.** It carries a `pointerType` of `mouse | pen | touch | keyboard | virtual`. Press start, end, change and up are fired, and a press cancels if the pointer is released off the target. ([building a button pt 1](https://react-aria.adobe.com/blog/building-a-button-part-1), [usePress.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/interactions/usePress.ts))
3. **A global input-modality tracker** (`keyboard | pointer | virtual`) drives focus-visible. Programmatic focus does not change the modality. A focus event with no preceding user input means `virtual` (screen reader, or iOS next/prev buttons). ([useFocusVisible.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/interactions/useFocusVisible.ts))
4. **Collections are addressed by stable `Key`, never by index.** A `KeyboardDelegate` (`getKeyBelow/Above/LeftOf/RightOf/PageBelow/PageAbove/First/Last/ForSearch`) separates navigation from layout. A `SelectionManager` separates selection from navigation.
5. **Selection behavior is modality-aware.** With touch or virtual input, `replace` behavior silently becomes `toggle`, because those users have no modifier keys. ([useSelectableItem.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/selection/useSelectableItem.ts))
6. **Overlays live on one global stack.** Only the top-most overlay reacts to Escape or an outside interaction, and the outside interaction is consumed so it does not also click what is underneath. ([useOverlay.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/overlays/useOverlay.ts))
7. **Modal = contain focus + restore focus + hide everything else from AT + prevent scroll.** Each is a separate primitive: FocusScope, `ariaHideOutside`, `usePreventScroll`.
8. **Live announcer**: one global pair of polite and assertive regions, with a 100 ms delay before the first message (Safari) and a 7 s auto-clear. ([LiveAnnouncer.tsx](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/live-announcer/LiveAnnouncer.tsx))
9. **i18n is built in.** The locale decides LTR or RTL, and arrow keys flip under RTL. Typeahead and filtering use a locale collator (`usage: 'search', sensitivity: 'base'`, NFC-normalized).
10. **Tests are written from the user's side.** Each behavior test runs once per input type (`describe.each(['mouse','keyboard','touch'])`). The suite has per-pattern "tester" classes (`@react-aria/test-utils`), jsdom unit tests, real-browser tests in Chromium, Firefox and WebKit, SSR tests, tests across React versions, and Chromatic visual snapshots. It is backed by manual screen-reader × browser matrices.

---

## 1. Layering / modularization

### 1.1 The original split (2019)

The v3 architecture RFC by Devon Govett splits every component into at most three parts ([RFC](https://github.com/adobe/react-spectrum/blob/main/rfcs/2019-v3-architecture.md)):

- **State hook (`@react-stately/*`, now `react-stately`)**: "shared across platforms… Supports controlled and uncontrolled modes. No UI is rendered here." The RFC explicitly targets reuse on React Native, UXP and "AR/VR". Examples: `useComboBoxState`, `useListState`, `useMultipleSelectionState`, `SelectionManager`, `useControlledState`.
- **Behavior hook (`@react-aria/*`, now `react-aria`)**: "provides props to be passed to certain children by the component for a particular platform, e.g. web or native. Implements event handling, focus management, accessibility, internationalization." It returns *prop bags* such as `{inputProps, buttonProps, listBoxProps}` that the caller spreads on its own elements.
- **Themed component (`@react-spectrum/*`, now `@adobe/react-spectrum` and S2)**: DOM structure and classes only.

**Why this split:** design systems wanted to reuse the hard part (interactions, accessibility, i18n) and own the look. The state layer is pure so that non-DOM renderers can reuse it.

### 1.2 What they changed later (the "what we'd do differently" evidence)

1. **Hooks were too hard.** In 2023 they added **React Aria Components (RAC)** on top of the hooks. The RFC says the hooks have "a very steep learning curve… APIs are complex and hard to put together for simple use cases… setting up context to send state between components, wiring refs and props to the right elements, ensuring the DOM structure is correct" ([RAC RFC](https://github.com/adobe/react-spectrum/blob/main/rfcs/2023-react-aria-components.md)). RAC's rules:
   - Each component maps **1:1 to a single DOM element**.
   - Parts are **reused across patterns**: the same `<ListBox>` serves ComboBox and Select. There is no `ComboBoxListBox`.
   - Parts talk through context and **slots**.
   - Styling goes through `className`/`style` *render props* that receive states (`isHovered`, `isPressed`, `isFocusVisible`, `isSelected`…) plus `data-*` attributes.
2. **Per-package versioning was a mistake.** The [2025 dependencies RFC](https://github.com/adobe/react-spectrum/blob/main/rfcs/2025-dependencies.md) gives the reasons:
   - More than 200 individually versioned packages produced duplicate installs and broken private APIs when versions drifted.
   - RAC "adds over 100 transitive dependencies".
   - "we have never exercised" the ability to break one component independently.
   - The fix was to consolidate into a few monopackages with sub-path exports.
3. **The collection API was rewritten.** It went from statically walking `<Item>`/`<Section>` JSX children (react-stately `CollectionBuilder`) to rendering the tree into a **fake DOM** ([Document.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/collections/Document.ts)). This was needed to support composition, context and custom wrapper components inside collections:
   - The real React tree renders "into a Portal to a fake DOM implementation".
   - Each mutable fake node owns an **immutable, copy-on-write** collection node, and updates queue a second render.
   - The finished collection is **frozen**.
   - This gives "the full set of elements before we render into the real DOM", which enables virtualization, item counts, keyboard navigation and selection.
4. **Window/document correctness (iframes, portals) and Shadow DOM** were retrofitted later ([2023 window/document RFC](https://github.com/adobe/react-spectrum/blob/main/rfcs/2023-correct-window-and-document.md), [2025 Shadow DOM RFC](https://github.com/adobe/react-spectrum/blob/main/rfcs/2025-shadow-dom-support.md)). Almost every interaction test file now has an "Owner document and window" or "Shadow DOM" `describe` block; see the usePress and FocusScope test lists below.

**What this means for an egui/Rust port**

- Use a **Cargo workspace with few crates** from day one, not one crate per component. For example: `xxx-core` (no egui, no accesskit), `xxx-egui` (headless widgets), later `xxx-styled`, plus `xxx-test`. Expose per-component modules and feature flags instead of separate crates. This avoids the duplicate-version trap described in the 2025 RFC.
- Ship **both levels from the start**: low-level "hooks" (functions that take `&mut State`, an `egui::Response` and input, and emit AccessKit node props) **and** RAC-style "components" that do the wiring. RAC exists because hooks alone were judged too hard.
- **Reuse parts across patterns** (a single `ListBox` for Select, ComboBox and Menu-like popups).
- **Collections**: egui is immediate mode, so we don't need the fake-DOM trick. We do need the same *output*: a **frozen, key-indexed collection snapshot built before layout**, so that keyboard navigation, item counts (`aria-setsize`/`posinset` → AccessKit `size_of_set`/`position_in_set`) and virtualization can see all items. Proposed design: a builder closure registers items (key, text_value, disabled, section) into a `Collection` (persistent map; consider `im`/`rpds` or `Arc<[Node]>` with key→index `HashMap`), and rendering is a second pass.
- Plan for **multi-viewport / multi-window** (egui viewports ≈ iframes/windows) early. React Aria bolted this on late.

---

## 2. The secret sauce

### 2.1 Press normalization (`usePress`)

Source: [usePress.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/interactions/usePress.ts) (~1.2k lines; portions derive from React's experimental `react-interactions`). Blog: [Building a button part 1](https://react-aria.adobe.com/blog/building-a-button-part-1).

**Semantics**

- `onPressStart` fires on pointer down, or on key down for Enter/Space.
- `onPressEnd` fires when the pointer is lifted *or dragged off* the target.
- `onPress` fires **only if released over the target**.
- `onPressChange(bool)` drives the pressed visual.
- `onPressUp` fires on release over the target even if the press started elsewhere (used for "drag from trigger into menu item and release").
- If the pointer re-enters the target while still held, `onPressStart` fires again.
- `PressEvent` carries `pointerType`, the modifier keys, coordinates relative to the target (for keyboard presses it is the element centre, per test "should return the center of the element when keyboard pressed"), and `continuePropagation()`. Propagation is **stopped by default** (test "should stop propagation by default").

**Normalizations, each with the platform reason**

- **Emulated mouse after touch.** A tap fires `touchstart, touchend, mousemove, mouseenter, mousedown, mouseup, click`. Without suppression, handlers run twice (blog pt 1).
- **Keyboard repeat is ignored.** Holding Enter on a menu trigger would open the menu and then select an item (blog pt 1; test "should ignore repeating keyboard events").
- **Links**:
  - Real links activate only on **Enter**.
  - `role=button` gets Space as well.
  - If a role-overridden link is activated by another key, usePress opens the URL itself ("should explicitly call click method when Space key is triggered on a link with href and role").
- **Checkboxes and radios**:
  - Only Space toggles.
  - Enter must perform an *implicit form submit* without toggling ([source](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/interactions/usePress.ts) near lines 1190–1220; test "should support implicit form submission from a focused checkbox on Enter").
- **Key-up target moves.** Focus may move between keydown and keyup, so keyup is listened for on the *document* in the capture phase (test "should handle when focus moves between keydown and keyup").
- **macOS Meta-key bug.** No `keyup` fires for other keys while ⌘ is held. usePress records those keydowns and synthesizes keyups when Meta is released (Chromium 1393524, WebKit 55291, Mozilla 1299553).
- **Control+Enter on macOS** must not be prevented, because it opens the context menu.
- **iOS VoiceOver pointer events** carry wrong coordinates and target, so they are ignored and the `click` path is used instead (WebKit bugs 222627 and 223202).
- **Press firing moved from pointerup to the `click` event.** Firing `onPress` waits for `click`. This avoids bugs when the DOM is mutated between pointerup and click ([#1513](https://github.com/adobe/react-spectrum/issues/1513)).
- **No click after a long press on iOS/Android.** usePress fires a fallback click after a timer of ≥ 32 ms, because Safari delays click on non-form elements for hover emulation.
- **Pointer capture is released on touch** so that pointerleave and pointerenter fire and "drag off cancels" works.
- **iOS `pointerup` may fire when the finger is no longer over the target**, so usePress hit-tests itself using the touch *contact rectangle* (radiusX/radiusY), not a point. Tests: "should fire press event when pointerup close to the target", "…touchup close to the target".
- **Safari fires no `pointercancel` when a drag starts**, so usePress listens for `dragstart` ("should cancel press on dragstart").
- **Scrolling cancels a touch press.** Scrolling an *unrelated* scroll region does not ("should not cancel press after scroll events in unrelated scrollable regions").
- **iOS long press starts text selection on neighbouring elements.**
  - usePress sets `user-select: none` on the *whole page* during touch presses and removes it after a delay (iOS selects slightly after touch up).
  - On other platforms it sets the style on the element only.
  - The press-down state must be reference-counted across multiple simultaneous presses ("should not remove user-select: none when pressing two different elements quickly (iOS)").
- **`touch-action: manipulation` is avoided** for double-tap-zoom delay. In Safari it stops `pointercancel` firing on scroll (WebKit 240917).
- **Focus on press.**
  - Safari does not focus buttons on click (open since 2008), so usePress focuses on press start unless `preventFocusOnPress` is set.
  - iOS asynchronously blurs after click, so default actions are prevented and re-implemented ([blog pt 3](https://react-aria.adobe.com/blog/building-a-button-part-3)).
- **Virtual click detection** ([isVirtualEvent.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/utils/isVirtualEvent.ts)):
  - `click.detail === 0` with no pointerType.
  - NVDA/JAWS + Firefox: `pointerType === ''` and `isTrusted`.
  - Android TalkBack: `buttons === 1` on click; pointer `width==1 && height==1 && pressure==0 && detail==0 && pointerType=='mouse'`.
  - A zero-size pointer means a screen reader everywhere except Android. `pressure` alone can't be used, because Safari always reports 0 (WebKit 206216).

**What this means for an egui/Rust port**

- **The virtual-click problem mostly disappears.** AccessKit delivers screen-reader activation as an explicit `ActionRequest { action: Action::Click, target }`, which egui forwards. Model it as `PointerType::Virtual` *explicitly*. The heuristics above exist only because the DOM hides this. Still apply the **semantics** to virtual presses: no hover, toggle-not-replace selection, and focus-visible switched to `virtual`.
- egui's `Response::clicked()` fires on release and is `true` for keyboard Space/Enter on the focused widget. It does **not** model press start/end/change/up, cancel-on-leave as a state machine, "re-enter re-presses", key-repeat suppression, or the Enter/Space split by role. Build `PressState` in **core** as a pure state machine:
  - `fn on_pointer_down(&mut self, id, pos, pointer_type, modifiers) -> Vec<PressEvent>`, plus `on_pointer_move`, `on_pointer_up`, `on_cancel`, `on_key_down(key, repeat)`, `on_key_up`, `on_virtual_click`.
  - Feed it from egui's `InputState`.
  - This makes every usePress test portable as a pure unit test.
- Port the **contact-rectangle hit test** (touch radius). egui touch events carry `force` but no radius, so use a configurable slop (for example 8–12 pt) for touch on Android.
- Android (egui via winit/android-activity) has **no emulated-mouse duplication** in the same way, but winit can emit both `Touch` and synthetic cursor events depending on the backend. Write a dedupe test early.
- On web (eframe wasm), egui receives browser pointer and touch events through its own canvas handler. The iOS text-selection and scroll-cancel quirks still matter for wasm. Keep a `Platform` enum in core and branch quirks on it.

### 2.2 Hover (`useHover`)

[Building a button part 2](https://react-aria.adobe.com/blog/building-a-button-part-2); [useHover tests](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/test/interactions/useHover.test.js).

- Hover is **mouse/pen only**. Touch must never produce a hover state.
- iOS fires `pointerenter` twice: once as touch and once as **mouse** after `pointerup` (WebKit 214609).
  - Fix: a **global** `pointerup` listener. If it is a touch, ignore the next mouse `pointerenter` for **50 ms**.
  - It must be global because iOS can dispatch a tap to a *nearby* element.
- `:hover` and `@media (hover:hover)` are useless on hybrid devices (touch laptops, iPad with trackpad).
- Hover must **end when the element is disabled or removed** ("should trigger onHoverEnd after an element is removed"), and when a touch begins elsewhere.

**Port note:** expose `hovered` only when `last_pointer_type ∈ {Mouse, Pen}`. egui's `Response::hovered()` is true for touch as well, on the frame of contact. Gate it and test "touch does not hover". Emit hover-end when the widget disappears (immediate mode: a widget not rendered this frame means hover-end).

### 2.3 Focus-visible / input modality

[useFocusVisible.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/interactions/useFocusVisible.ts); [blog pt 3](https://react-aria.adobe.com/blog/building-a-button-part-3).

- Global `currentModality: 'keyboard' | 'pointer' | 'virtual' | null`.
- **Keyboard** modality is set by any key *except* modifier-only presses, Cmd/Ctrl/Alt shortcuts, and (when returning to the tab) Ctrl/Shift.
- **Text inputs:** in a text field, only **Tab and Escape** switch to keyboard. Typing after clicking keeps the pointer style.
- **Programmatic `focus()` does not change modality.** They monkeypatch `HTMLElement.prototype.focus` to know this.
- **Focus with no preceding input means `virtual`** (screen reader, or iOS form next/prev), and the ring is shown.
- Window blur resets state. Safari fires the window/element focus pair twice when returning to a tab. Firefox fires extra focus events when the user first clicks into an iframe.
- A form `invalid` event followed by focus moving is treated as keyboard (forms libraries focusing the first invalid field).
- Tests in [useFocusVisible.test.js](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/test/interactions/useFocusVisible.test.js):
  - "returns positive isFocusVisible result after toggling browser tabs after keyboard navigation", and the negative case.
  - Safari variants, window toggling, iframe focus, and listener teardown per window.

**Port note:** keep the modality as a `Context`-level singleton (in egui `ctx.data_mut` with a fixed `Id`). Classify each frame's raw `egui::Event`s:

- `Key` (non-modifier, not a shortcut) → Keyboard
- `PointerButton`/`Touch` → Pointer
- `AccessKitActionRequest` → Virtual
- A focus change with none of these → Virtual

egui calls such as `memory.request_focus()` are "programmatic" and must not flip the modality. Give the API a `focus_programmatic(id)` path for that. `focus_visible = has_focus && modality != Pointer`.

### 2.4 Focus scopes (containment, restore, auto-focus, FocusManager)

[FocusScope.tsx](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/focus/FocusScope.tsx); [tests](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/test/focus/FocusScope.test.js).

- **contain**: Tab and Shift+Tab wrap inside the scope. Focus leaving the scope (focusin elsewhere) is pulled back to the last focused element inside.
- **restoreFocus**: on unmount, focus returns to the element focused before mount.
  - If that element is gone, Tab moves "after the previously focused node" in DOM order, as if the scope were inserted there.
  - Tests: "should move focus after the previously focused node when tabbing away from a scope with autoFocus".
- **autoFocus**: the first tabbable element.
- **Nested scopes form a tree.** The child scope is active "regardless of DOM structure" (portals). Restore goes to the correct scope.
- **FocusManager**: `focusNext/Previous({wrap, tabbable, accept})`, and it skips non-selected radios in a group.
- **Android Chrome TalkBack bug:** containment causes an infinite focus-coercion loop, so restore is skipped when modality is virtual on Android Chrome ([source comment](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/focus/FocusScope.tsx) ~L450, Chrome issue 384844019). Containment is therefore *not absolute* for TalkBack.

**Port note:** egui has a single global Tab order (rendering order) plus `Memory::set_focus_lock_filter` and the `Response::interact` focus API. Implement `FocusScope` as:

- A per-frame registry of focusable `Id`s pushed in render order between `scope.begin()` and `scope.end()`.
- A scope stack.
- Interception of Tab and Shift+Tab before egui's default focus traversal (consume the key event, or use `EventFilter`).
- `restore_to: Option<Id>` saved on open. When restoring, check that the Id was rendered last frame; otherwise compute the "next after" position from the recorded order.

This is pure logic over an ordered `Vec<Id>` and is fully unit-testable in core.

### 2.5 Collections, keys, typeahead, virtualization

- **Node model** (react-stately collections):
  - `key`, `type` (`item | section | header | separator | loader`), `textValue` (used for typeahead and announcements when the rendered content isn't text), `index`, `level`.
  - `parentKey`, `prevKey`, `nextKey`, `firstChildKey`, `lastChildKey`, `hasChildNodes`, `props`.
  - `Key = string | number`. Falsy keys like `0` must work: there are dedicated tests "selection with falsy keys", "should support arrow key navigation to a falsy key", "should support falsy (0) as a valid default value".
- **disabledKeys + disabledBehavior** (`'all'` vs `'selection'`, where the second keeps items focusable and actionable). Navigation skips disabled items. "Select all" excludes disabled keys ([SelectionManager tests](https://github.com/adobe/react-spectrum/blob/main/packages/react-stately/test/selection/SelectionManager.test.js): "skips disabled items when all items are selected").
- **KeyboardDelegate**: `ListKeyboardDelegate` handles vertical, horizontal and **grid** layouts. Left/right **swap under RTL** ([ListKeyboardDelegate.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/selection/ListKeyboardDelegate.ts)). A `LayoutDelegate` supplies geometry for PageUp/PageDown.
- **Typeahead** ([useTypeSelect.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/selection/useTypeSelect.ts)):
  - The buffer clears after **1000 ms**.
  - The search starts *after* the focused key and wraps to the top.
  - Typing the **same letter repeatedly cycles** through items with that initial (native `<select>` behavior).
  - Space counts as a search character only *during* a search (handled in the capture phase).
  - Matching uses a collator (`usage:'search', sensitivity:'base'`).
  - Tests: "can select an option via typeahead", "should cycle to the next matching item when the same letter is typed twice quickly", "should wrap if typeahead is not found after the current key", "supports the space character in a search", "resets the search text after a timeout".
- **Virtualizer** ([react-stately/virtualizer](https://github.com/adobe/react-spectrum/tree/main/packages/react-stately/src/virtualizer)):
  - `Layout → LayoutInfo(rect)` per key, `ReusableView` pooling, `OverscanManager`.
  - **`persistedKeys`**: the focused key is always rendered even when scrolled out, so DOM focus and `aria-activedescendant` targets stay alive.
  - Items in a virtual list need `aria-setsize`/`aria-posinset`.
  - Lists use a "load more" sentinel (`useLoadMoreSentinel`).
- **Focus strategy** inside collections:
  - Either *real focus* on items (roving tabindex: only the last-focused item has `tabIndex=0`), or *virtual focus* (`aria-activedescendant`, for ComboBox).
  - Under virtual focus no tabIndex is set, because iOS 14 VoiceOver would otherwise move real focus ([useSelectableItem.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/selection/useSelectableItem.ts) L213).
  - On entering a list, focus goes to the **first selected** item, otherwise the first item ("focuses first/last selected item on focus enter and does not change the selection").

**Port note:**

- `Key` should be a newtype over `u64`, `SmolStr` or a user `Hash + Eq` type. Never use `usize` index. Accept `0`.
- Make `Collection` a trait with `get(key)`, `key_after/before`, `first/last`, `children(key)` and `size`. Provide `ListKeyboardDelegate { direction: Ltr | Rtl, orientation, layout: Option<&dyn LayoutDelegate> }` in core. egui gives us rects after layout, so the PageUp/PageDown delegate uses last frame's rects.
- AccessKit supports `active_descendant`, `size_of_set` and `position_in_set` directly. Virtual-focus combobox maps onto them.
- For virtualization in egui (`ScrollArea::show_rows`), make sure the focused key is always laid out. Otherwise egui focus and AccessKit focus point at a node that doesn't exist.

### 2.6 Selection behaviors

From [useSelectableItem.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/selection/useSelectableItem.ts) and [SelectionManager.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-stately/src/selection/SelectionManager.ts):

- `selectionMode`: `none | single | multiple`, plus `disallowEmptySelection`.
- `selectionBehavior`:
  - `toggle`: checkbox-like, each click toggles.
  - `replace`: file-manager "highlight" mode. A click replaces, Ctrl/Cmd+click toggles, Shift+click extends from the **anchor**.
  - Under `replace`, **arrow keys move selection with focus**. **Ctrl+arrows (Windows) or Alt+arrows (macOS)** move focus without selecting, and Space then toggles ([RAC ListBox tests "keyboard modifier keys" mac/windows](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria-components/test/ListBox.test.js)).
  - Shift+Home/End extend; Mod+A selects all only in multiple mode.
- Decision tree in `onSelect`:
  - keyboard + non-contiguous modifier → toggle
  - single mode → replace, or toggle if already selected and empty selection is allowed
  - Shift → `extendSelection(key)` (range from anchor, collection order)
  - toggle behavior, Ctrl, or `pointerType` touch/**virtual** → toggle
  - otherwise → replace
- Selection is **`Set<Key> | 'all'`**. "All" stays symbolic until it has to be materialized, which handles async or filtered lists ("returns collection boundaries when all items are selected").
- **onAction vs selection**:
  - In replace mode, a single click selects and a **double click** runs onAction.
  - In toggle/checkbox mode, a single click runs onAction.
  - On touch, a tap runs onAction and a **long press enters selection mode** ("should trigger selection on long press if both onAction and selection exist (touch only)").
  - `shouldSelectOnPressUp` exists for menus, where selection on pointer down would close the menu mid-gesture.
  - `escapeKeyBehavior: 'clearSelection' | 'none'`. Inside a modal, the first Esc clears the selection and the second closes the modal.
- **Links** in collections have `linkBehavior: action | selection | override | none`.

**Port note:** port `SelectionManager` almost verbatim into core: a pure struct holding a `Selection` enum (`All | Keys(IndexSet<Key>)`), `anchor_key`, `focused_key`, behavior and mode. Its tests are pure input → output and map 1:1 to Rust `#[test]`s. Platform modifier semantics (Ctrl on Windows/Linux vs Cmd on macOS, plus Alt-on-mac for non-contiguous focus moves) belong in a `Platform`/`Modifiers` helper. egui has `Modifiers::command` for the Cmd/Ctrl split; Alt-on-mac is extra.

### 2.7 Overlays: stack, dismiss rules, positioning, modality

- **Stack:** module-global `visibleOverlays`. Escape and outside interactions only call `onClose` on the **top** overlay. An outside pointer-down on the top overlay has `stopPropagation` called on it, so it does not also activate what is underneath ([useOverlay.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/overlays/useOverlay.ts)).
  - Tests: "should only hide the top-most overlay", "should still hide the overlay when pressing the escape key if isDismissable is false" (Esc and outside-click are separate flags: `isDismissable` and `isKeyboardDismissDisabled`), "shouldCloseOnInteractOutside returns false".
- **Close on blur**, but *not* when `relatedTarget` is null. That happens on tab switch, and with a VoiceOver/Chrome bug on Ctrl+Opt+Arrow ([#4130](https://github.com/adobe/react-spectrum/issues/4130), [#4922](https://github.com/adobe/react-spectrum/issues/4922)). It also does not close when focus moves into a *child* scope (menu inside a dialog).
- **Outside interaction** (`useInteractOutside`) fires on pointer **down** to start and pointer **up** to commit. Both must be outside. A right-click outside a context menu closes it (RAC Menu test "should close a context menu when right clicking outside").
- **ariaHideOutside** ([source](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/overlays/ariaHideOutside.ts), [combobox blog](https://react-aria.adobe.com/blog/building-a-combobox)):
  - A TreeWalker sets `aria-hidden` on everything except the targets.
  - It keeps live-announcer and top-layer elements (toasts) visible.
  - A MutationObserver hides nodes added later.
  - It ref-counts so multiple calls restore out of order correctly.
  - It never overwrites an existing `aria-hidden`.
  - It hides `role=row` cells individually because of an iOS VoiceOver bug (WebKit 222623).
- **usePreventScroll**:
  - Ref-counted `overflow:hidden` plus scrollbar-gutter compensation.
  - On iOS Safari, a set of touchmove and `overscroll-behavior` hacks, re-applied for iOS 26 via an injected `<style>` ([usePreventScroll.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/overlays/usePreventScroll.ts) comment block).
- **Positioning** ([calculatePosition.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/overlays/calculatePosition.ts)):
  - Placement is `axis + crossAxis` (`bottom start`, …), with **start/end resolving through RTL**.
  - Flip when there is not enough space. Shift along the cross axis inside the boundary with padding.
  - `maxHeight` is clamped to available space, and the arrow offset is computed.
  - It uses the **visual viewport** (pinch-zoom and on-screen keyboard; Safari reports odd scrollTop when zoomed).
  - The test file is a large `test.each` table over placements × flip × offsets ([calculatePosition.test.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/test/overlays/calculatePosition.test.ts)).
- **Close on scroll** of the trigger's scroll parent for popovers, but **not** for scrolling the input itself ("should not close on input scrolling for cursor placement").
- **DismissButton**: a visually hidden button at the start and end of popovers, so that screen-reader users on mobile (who have no Esc key) can close them.
- **Dialog focus**: the dialog itself is focused on mount unless a child auto-focuses. iOS VoiceOver doesn't move its cursor to the dialog until render, so the dialog is blurred and re-focused after 500 ms ([useDialog.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/dialog/useDialog.ts) L75).

**Port note:**

- egui has `Area`/`Order::Foreground` and `Popup`, but no dismissal stack with "consume the outside click".
- Build an `OverlayStack` in core (ids, flags, z-order) and have the egui layer:
  1. On pointer-down outside the top layer, mark the event consumed so widgets underneath don't get `clicked()`. This needs an input pre-pass before widgets run: read `ctx.input` and use egui's layer hit-testing.
  2. On Esc, close only the top overlay and consume the key.
- AccessKit has a `modal` flag on `Dialog` nodes. Its platform adapters (UIA, AX, AT-SPI, Android, web) handle "hide outside" differently, and some ignore it.
- Equivalent of ariaHideOutside: when a modal is open, either skip emitting AccessKit nodes outside the modal subtree, or mark them `hidden`. Test both approaches with NVDA, VoiceOver and Orca.
- `calculatePosition` is pure math and ports directly to core (`Rect` in, `Placement` + `max_size` out). Port its test table verbatim.
- egui on Android and web needs a "visual viewport" equivalent (soft keyboard insets). Plan an `insets` input.

### 2.8 Live announcements

[LiveAnnouncer.tsx](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/live-announcer/LiveAnnouncer.tsx):

- `announce(message, 'polite' | 'assertive', timeout = 7000)`.
- One singleton with two visually-hidden `role=log` regions.
- Waits **100 ms** after creating the regions before the first announcement ("Safari won't announce the message if it's added too quickly"). In tests (`IS_REACT_ACT_ENVIRONMENT`) it announces synchronously.
- Messages can be `{'aria-labelledby': id}`.
- Clears with `replaceChildren` (Trusted Types).

ComboBox **only announces on Apple platforms**, to avoid double speech from NVDA and JAWS, which read the information natively ([combobox blog](https://react-aria.adobe.com/blog/building-a-combobox); [useComboBox.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/combobox/useComboBox.ts) ~L400–470). It announces:

- the section name and count only when entering a new section;
- the option count when it changes or when opening with no focused item;
- "selected" after selection, because VoiceOver doesn't say it.

Toasts need a visibility flip after mount for NVDA to announce them ([useToast.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/toast/useToast.ts) L68).

**Port note:** AccessKit supports `live: Live::Polite | Assertive` on nodes. Implement `Announcer` as a hidden AccessKit node (not drawn) whose label changes. Copy the "skip on non-Apple" heuristic as a *policy*, not hard-coded logic. Keep an inspectable announcement log in test mode so tests can assert `announced("3 options available")`, as the ComboBox tests do with "should announce the number of options available when filtering".

### 2.9 i18n / RTL

- `I18nProvider` gives `{locale, direction}`; direction comes from `Intl.Locale.textInfo` or a fallback `RTL_LANGS` set ([i18n/utils.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/i18n/utils.ts)).
- Arrow keys flip for horizontal lists, tabs, sliders and grids under RTL. Tests exist, e.g. "allows user to change tab item select via arrow keys with horizontal tabs (rtl)" and "the hidden input covers the component in RTL".
- `useFilter`: `startsWith`, `contains` and `endsWith` over a collator with NFC normalization ([useFilter.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/i18n/useFilter.ts)).
- All built-in strings ("Clear", "N options available", drag-and-drop instructions) are localized into 30+ languages through `@internationalized/string`. Number, date and calendar logic lives in `@internationalized/{number,date}`.

**Port note:** core needs `Direction` and a `Locale` handle. Use `icu4x` (`icu_collator`, `icu_locid`) behind a feature flag. Default to a simple case-folding + NFC (`unicode-normalization`) filter so wasm stays small. Bundle localized strings with Fluent or a `phf` map. Copy their message *keys* and English strings (Apache-2.0), and consider their translations as well.

---

## 3. Platform / screen-reader pitfalls (concrete catalogue)

All from source comments or blogs. Use this as the manual-test checklist seed.

| AT / platform | Issue | Where |
|---|---|---|
| NVDA | Auto-focusing the first option via `aria-activedescendant` made NVDA stop announcing deletions and cursor moves in the input. Fix: clear activedescendant on text change and on Left/Right arrows. Test "clears aria-activedescendant when user presses left/right arrow (NVDA fix)". | [combobox blog](https://react-aria.adobe.com/blog/building-a-combobox), [useAutocomplete.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/autocomplete/useAutocomplete.ts) L437 |
| NVDA | Toasts are not announced unless they become visible after mount | [useToast.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/toast/useToast.ts) |
| NVDA/JAWS + Firefox | Virtual click has `pointerType === ''` | [isVirtualEvent.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/utils/isVirtualEvent.ts) |
| NVDA/JAWS browse mode | No keyboard events at all for drag start, so it needs a click-based path | [useDrag.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/dnd/useDrag.ts) L404 |
| VoiceOver / NVDA | `aria-errormessage` unsupported, so `aria-describedby` is used for errors | [useField.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/label/useField.ts) L55, [#1346](https://github.com/adobe/react-spectrum/issues/1346) |
| VoiceOver macOS | activedescendant changes not announced in Safari when the input is empty. In Chrome, announced only if the item is `aria-selected`. Focused items inside `role=group` are not announced. Option count, section and "selected" are not announced, so the live announcer is used. | [combobox blog](https://react-aria.adobe.com/blog/building-a-combobox) |
| VoiceOver macOS | Ctrl+Opt+Arrow causes blur with null relatedTarget; overlays must not close on it | [useOverlay.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/overlays/useOverlay.ts) |
| VoiceOver macOS | Context menu via Ctrl+Opt+Shift+M. Ctrl+Enter doesn't fire `contextmenu` in some WebKit/Chrome versions. | [useContextMenu.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/interactions/useContextMenu.ts) |
| VoiceOver iOS | Pointer events with wrong coordinates/target; can fire two touchends in quick succession (ComboBox) | usePress L569; [useComboBox.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/combobox/useComboBox.ts) L385 |
| VoiceOver iOS | Doesn't move its cursor to a newly opened dialog; 500 ms blur/refocus workaround | [useDialog.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/dialog/useDialog.ts) |
| VoiceOver iOS | Focus moved while an element is transitioning in scrolls the page; `focusSafely` waits for transitions when modality is virtual | [focusSafely.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/src/interactions/focusSafely.ts) |
| VoiceOver iOS | `aria-hidden` on `role=row` is ignored, so cells are hidden too; spinbuttons can't be focused; groups aren't announced; a slider label `for` the first thumb is problematic | ariaHideOutside L106, useDateSegment L341/364, useSlider L198 |
| VoiceOver iOS 14 | Items with tabIndex under virtual focus pull real focus | useSelectableItem L214 |
| TalkBack (Android Chrome) | FocusScope containment causes an infinite focus-coercion loop, so containment is relaxed | FocusScope L450, Chrome 384844019 |
| TalkBack | Double-tap click has `detail=1`, pointer w/h = 1, pressure 0; `aria-sort` unsupported (put it in the description); loaders need `tabIndex=-1` | isVirtualEvent, DragManager L367, useTableColumnHeader L92, RAC ListBox L772 |
| Mobile combobox | `role=combobox` in the tray input made screen readers say "double tap to close". The tray input became `role=searchbox` and the trigger a button. | [combobox blog](https://react-aria.adobe.com/blog/building-a-combobox) |
| iOS Safari | Keyboard doesn't resize the layout viewport (use `visualViewport`); the page scrolls under modals | combobox blog; usePreventScroll |
| Safari macOS | Doesn't focus buttons on click; tab-to-buttons is controlled by a system setting | [blog pt 3](https://react-aria.adobe.com/blog/building-a-button-part-3) |
| Drag & drop | Native HTML DnD has "at least 13 browser bugs" they normalize. Keyboard and screen-reader DnD: Enter starts, Tab cycles **only valid drop targets**, everything else is aria-hidden, drop indicators are labelled "Insert between A and B", and instructions are localized | [DnD blog](https://react-aria.adobe.com/blog/drag-and-drop) |

**Port note:** many DOM bugs won't apply to us. AccessKit adapters have their *own* platform bugs (UIA/NVDA/JAWS/Narrator on Windows, NSAccessibility/VoiceOver on macOS, AT-SPI/Orca on Linux, Android TalkBack via `accesskit_android`, and on web through egui's wasm a11y story). The *categories* carry over, though:

- activedescendant reliability
- announcements on open and select
- modal hiding
- focus coercion loops under TalkBack
- "double-tap" semantics on mobile
- error-message relations

Keep a `quirks` module keyed by `(Platform, AT)` and a manual test matrix (section 5.4).

---

## 4. Testing: how React Aria tests

### 4.1 Philosophy and tooling

- The [2019 testing RFC](https://github.com/adobe/react-spectrum/blob/main/rfcs/2019-v3-testing.md) moved from Enzyme shallow tests to **Jest + React Testing Library mount tests**. Goals: "Functionality tests should not break if implementation details change. Tests are more effective the more closely they simulate end user experience." Interactions use simulated events, not direct function calls.
- **Queries by role and label** (`getByRole('option')`) rather than DOM structure ([testing docs](https://react-aria.adobe.com/testing)).
- **`@testing-library/user-event` v14** with a custom `pointerMap` ([userEventMaps.ts](https://github.com/adobe/react-spectrum/blob/main/packages/@react-aria/test-utils/src/userEventMaps.ts)): `MouseLeft/Right/Middle` and **`TouchA/B/C`**. This lets the same `user.pointer(...)` API drive touch.
- **Fake timers** are used everywhere (`jest.useFakeTimers()`, then `act(() => jest.runAllTimers())` after opening or closing for transitions).
- **jsdom shims** ([testSetup.ts](https://github.com/adobe/react-spectrum/blob/main/packages/@react-aria/test-utils/src/testSetup.ts)):
  - `installPointerEvent()` adds a fake `PointerEvent`, since jsdom has none; note "this fallback branch is entirely used by unit tests" in usePress.
  - `installMouseEvent()` adds pageX/pageY.
  - Mocks of `clientWidth`/`clientHeight`/`scrollHeight` so virtualizers render, and of `getBoundingClientRect` for sliders and DnD.
  - `triggerLongPress` and `triggerPress`.
- **Run modes** (root [package.json](https://github.com/adobe/react-spectrum/blob/main/package.json), [CircleCI config](https://github.com/adobe/react-spectrum/blob/main/.circleci/config.yml)):
  - `yarn test` = `STRICT_MODE=1 VIRT_ON=1 jest`: every test runs under React StrictMode with virtualization enabled.
  - `test:ssr`: separate `*.ssr.test.js` files render on the server and hydrate.
  - CI matrix jobs `test-16`, `test-17`, `test-18`, `test-canary` (React versions), each with an SSR twin.
  - `test:browser`: **Vitest browser mode + Playwright** on `chromium-desktop`, `firefox-desktop` and `webkit-desktop` for `*.browser.test.tsx` ([vitest.browser.config.ts](https://github.com/adobe/react-spectrum/blob/main/vitest.browser.config.ts)), in the CircleCI `test-browser` job using the Playwright docker image.
  - Also: lint and typecheck, API-diff (`ts-diff`), bundler smoke tests via Verdaccio (`v-webpack-4`, `v-nextjs`, `v-s2-vite`…).
- **Storybook + Chromatic** visual regression: `.chromatic/`, `.chromatic-fc/` (forced colors / Windows High Contrast!), and a weekly Chromatic workflow ([.github/workflows](https://github.com/adobe/react-spectrum/tree/main/.github/workflows)). Animations are disabled for snapshots.
- **Manual testing**: a screen-reader × browser × device matrix, used for each complex component. The combobox blog states "automated accessibility tools are useful for baseline checks but cannot replace manual testing". `specs/accessibility/*.mdx` hold per-component accessibility specs (Autocomplete, Menu, MenuTrigger, Select, Table, List…) in the [specs folder](https://github.com/adobe/react-spectrum/tree/main/specs/accessibility).

### 4.2 Interaction-type parametrization

- Component tests wrap behavior in `describe.each(['mouse','keyboard','touch'])`. Example: [RSP MenuTrigger.test.js](https://github.com/adobe/react-spectrum/blob/main/packages/@adobe/react-spectrum/test/menu/MenuTrigger.test.js) and ListBox tests use `describe.each(['mouse','keyboard'])`.
- usePress has separate `describe` blocks for **pointer events, mouse events, touch events, keyboard events, virtual click events**, plus **Shadow DOM**, **owner document/window** (iframes) and **portal event bubbling**.

### 4.3 `@react-aria/test-utils` — pattern testers

[RFC](https://github.com/adobe/react-spectrum/blob/main/rfcs/2023-rsp-testing-utils.md); [source](https://github.com/adobe/react-spectrum/tree/main/packages/@react-aria/test-utils/src). The package exposes a `User({interactionType, advanceTimer})` and `user.createTester('Select', {root})`. Testers exist for **CheckboxGroup, ComboBox, Dialog, GridList, ListBox, Menu, RadioGroup, Select, Table, Tabs, Tree**.

Each tester method takes an `interactionType` (`mouse | keyboard | touch`) and performs the whole user flow: `open()`, `selectOption({option})`, `toggleOptionSelection`, `close()`, `keyboardNavigateToOption`. Example: [select.ts](https://github.com/adobe/react-spectrum/blob/main/packages/@react-aria/test-utils/src/select.ts) opens with a click for mouse, Enter/ArrowDown for keyboard, and a touch pointer for touch.

Why it exists: "Sometimes using user-event backfires and the order/timing of the underlying events fired doesn't match browser behavior, resulting in a test-env only failing test that is extremely hard to debug."

**Port note — the single most valuable thing to copy:**

- Build a `Harness` around `egui::Context` (or `egui_kittest`, the official egui testing crate built on AccessKit queries). Drive it with **raw `egui::Event`s** per modality:
  - Mouse: `PointerMoved`, `PointerButton`.
  - Touch: `Touch { phase }`.
  - Keyboard: `Key`, `Text`.
  - Virtual: `AccessKitActionRequest`.
- Query results through the **AccessKit tree** (`role`, `label`, `selected`, `expanded`, `active_descendant`, `focus`). This is the Rust analogue of `getByRole`. `egui_kittest` already supports this; verify its current API.
- Then write **pattern testers** (`SelectTester::open(Interaction::Touch)`) and run every behavioral test under `#[rstest] #[case(Mouse)] #[case(Keyboard)] #[case(Touch)] #[case(Virtual)]`.
- Add the matrices React Aria has, mapped to our world:
  - StrictMode ≈ render each frame twice (idempotence).
  - SSR ≈ first-frame correctness (no state relies on the previous frame).
  - React versions ≈ egui versions in CI, pinned plus latest.
  - Browsers ≈ wasm in Chromium/Firefox/WebKit via `wasm-bindgen-test` + Playwright.
  - Chromatic ≈ snapshot tests (`egui_kittest` has wgpu snapshots).
  - Forced colors ≈ a high-contrast theme check (later, in styled).

### 4.4 Test inventories (what to port)

Counts are `it(`/`test(` occurrences in the file (table-driven `.each` expands further).

#### Interactions / primitives

- **usePress** (89) — [file](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/test/interactions/usePress.test.js)
  - Pointer: "should fire press events based on pointer events with pointerType=mouse/touch", "…on long press even if onClick is not fired by the browser", "should cancel press if onClick propagation is stopped", "should fire press change events when moving pointer outside target", "should handle pointer cancel events", "should cancel press on dragstart", "should cancel press when moving outside and the shouldCancelOnPointerExit option is set", "should handle modifier keys", "should only handle left clicks", "should not focus the target on click if preventFocusOnPress is true", "should ignore virtual pointer events", "should not ignore virtual pointer events on android", "should detect Android TalkBack double tap", "should not fire press/click events for disabled elements", "should fire press event when pointerup close to the target".
  - Touch: "should ignore emulated mouse events", "should cancel press after scroll events", "should not cancel press after scroll events in unrelated scrollable regions".
  - Keyboard: "fire press events when the element is a link", "on Enter when role is link", "Space on a link with role=button calls click", "Meta key held (macOS bug)", "prevent default on Enter on macOS", "not prevent default on Control+Enter on macOS", "focus moves between keydown and keyup", "ignore repeating keyboard events", "fire press events on checkboxes but not prevent default".
  - Virtual: "fire press events for virtual click events from screen readers", "ignore synthetic events fired during an onPressUp event".
  - user-select (iOS vs non-iOS, ref-counting, unmount cleanup); event bubbling ("stop propagation by default", "continuePropagation"); portal bubbling; Shadow DOM; coordinates.
- **useHover** (22): pointer/mouse/touch; "should not fire hover events when pointerType is touch"; "ignores emulated mouse events following touch events"; "…after a delay"; "should end hover when disabled"; "should trigger onHoverEnd after an element is removed"; "mixed mouse and touch: should end mouse hover after touching another element"; "should extend emulated mouse event suppression on repeated touches".
- **useLongPress** (10): "should perform a long press", "should cancel if pointer ends before timeout", "should cancel other press events", "allows changing the threshold" (default **500 ms**), "supports accessibilityDescription" (an aria-description like "Long press to open menu"), "prevents context menu events on touch", "should not fire any events for keyboard interactions".
- **useMove** (16): mouse, touch and pointer; "ends with touchcancel/pointercancel"; "ignores additional touches/pointers"; "adds and removes user-select: none to the body (iOS)"; "allows handling other key events" (arrow keys produce `deltaX`/`deltaY`).
- **useFocusVisible** (20): browser-tab and window toggling (positive/negative, Safari), iframes, listener teardown per window, `useFocusVisibleListener` emitting on modality change for text vs non-text inputs.
- **FocusScope** (67): containment (nested, skip non-tabbable, modifier keys, multiple scopes, restore on re-entering the browser, iframes, select-all text when tabbing); restoration (unmount, autoFocus child unmounted, Tab and Shift+Tab after the previously focused node, children change); "focusable first in scope"; restore-target overrides; auto focus; focus manager (forward/backward, wrap, tabbable-only, accept filter, radio-group skipping); nested scopes (portal child scope locks, restore to the correct scope); node-to-restore edge cases; Shadow DOM; "should not leak request animation frames".
- **useOverlay** (8), **ariaHideOutside** (24, listed in §2.7), **usePreventScroll** (4: nested modals and unmount order), **calculatePosition** (table-driven).
- **useSelectableCollection** (7): "selects the first item it focuses if selectOnFocus", "does not change the selection when autofocusing an already selected collection", "can navigate without replacing the selection in multiple selection selectOnFocus", "wraps focus with ArrowUp and ArrowDown when shouldFocusWrap is set", "navigates by page with PageDown and PageUp", "uses toggle mode when the interaction is touch", "focuses first/last selected item on focus enter…".
- **SelectionManager** (3, pure), **useComboBoxState** (pure state: open reasons `onOpenChange(isOpen, reason)`, controlled and uncontrolled, async items "should not re-open after user dismisses with Escape (revert)").
- **LiveAnnouncer**.

#### Components (RAC = react-aria-components/test, RSP = @adobe/react-spectrum/test)

- **Button** — [RAC Button.test.js](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria-components/test/Button.test.js) (24), [useButton.test.js](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/test/button/useButton.test.js)
  - hover, focus ring, press state, disabled, `aria-disabled` passthrough.
  - **isPending**: shows a spinner, removes href, prevents explicit mouse, keyboard and implicit form submission, and disables press through context.
  - non-button elements (`span` with role=button and tabIndex), anchors with `rel`, input elements.
- **Checkbox** — [RAC](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria-components/test/Checkbox.test.js) (27), [RSP](https://github.com/adobe/react-spectrum/blob/main/packages/@adobe/react-spectrum/test/checkbox/Checkbox.test.js), [sr-focus browser test](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria-components/test/Checkbox.sr-focus.browser.test.tsx)
  - hover, focus ring, focus events, press state (mouse and keyboard), disabled, selected, **indeterminate**, read-only, invalid, description (aria-describedby updates), required.
  - form reset, validation (native vs aria; `validate` function; server errors).
  - "should not trigger onBlur/onFocus on sequential presses"; "implicit form submission on Enter".
  - **Browser test**: the hidden native input must *cover* the visual component so that screen-reader touch exploration finds it, including in RTL.
- **Slider** — [RAC](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria-components/test/Slider.test.js) (32), [useSlider](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/test/slider/useSlider.test.js), [useSliderThumb](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/test/slider/useSliderThumb.test.js), [RSP](https://github.com/adobe/react-spectrum/blob/main/packages/@adobe/react-spectrum/test/slider/Slider.test.tsx)
  - Labels (slider-level vs thumb-level vs aria-label).
  - Drag by pointer and mouse, horizontal and vertical.
  - Keys at the start, middle and end; vertical keys; PageUp/PageDown repeat.
  - Click the track to move the **closest thumb**; stacked thumbs pick before or after by direction.
  - 2 and 3 thumbs, controlled.
  - "clicking on the label should focus the first thumb", "should show the focus ring on the thumb when clicking the label".
  - formatOptions (value label, plus sign), form reset, disabled; composed NumberField.
- **Tabs** — [RAC](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria-components/test/Tabs.test.js) (42), [RSP](https://github.com/adobe/react-spectrum/blob/main/packages/@adobe/react-spectrum/test/tabs/Tabs.test.js) (36)
  - Arrow keys horizontal, vertical and **RTL**; wraps by default; `shouldFocusWrap=false`; PageUp/PageDown do nothing; Home/End.
  - **keyboardActivation=manual** (arrows move focus, Enter/Space select).
  - Disabled: on all tabs, on single tabs, "finds the first non-disabled tab", "skips disabled tabs when wrapping", "selects first tab if all tabs are disabled", "finds the first non-disabled tab if the currently selected one is removed".
  - "should focus the selected tab when tabbing in for the first time".
  - Tabpanel `tabIndex=0` only when it has no focusable content.
  - `shouldForceMount`; links (navigate on click, not mouse down); nested tabs; adding tabs keeps selection; "fires onSelectionChange when clicking on the current tab"; programmatic change updates tabIndex; overlays inside tabs.
- **ListBox** — [RAC](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria-components/test/ListBox.test.js) (92), [RSP](https://github.com/adobe/react-spectrum/blob/main/packages/@adobe/react-spectrum/test/listbox/ListBox.test.js) (37)
  - aria attributes; separators not exposed as options; sections; dynamic collections; moving items between sections; autoFocus; hover only when interactive.
  - Focus ring, press, selection and disabled states.
  - selectionBehavior=replace: toggle with modifiers, replace without; onAction on double click; long press selects on touch.
  - Empty state; horizontal, grid and horizontal-grid keyboard navigation (with no TypeError at the boundaries); virtualizer.
  - escapeKeyBehavior; inside modals ("clear selection on first Escape, then close modal on second").
  - DnD (drop indicators, "should not skip drop positions before/after a disabled item"); links.
  - **Falsy keys** (keyboard and mouse); shouldSelectOnPressUp; shouldFocusOnHover; async loading sentinel.
  - **mac vs windows modifier tables**: Alt vs Ctrl for non-contiguous moves, Shift extends, Home/End replace, Mod+A, Mod+Shift+Home/End, unsupported modifiers don't navigate.
  - Type-to-select (letters in rapid succession, space in a search, Space selects after the timeout, wrap-around).
  - "When focused item is removed: should move focus to the next item that is not disabled".
- **Menu** — [RAC Menu.test.tsx](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria-components/test/Menu.test.tsx) (57), [RSP MenuTrigger](https://github.com/adobe/react-spectrum/blob/main/packages/@adobe/react-spectrum/test/menu/MenuTrigger.test.js), [useMenuTrigger](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/test/menu/useMenuTrigger.test.js)
  - Separators, sections, section-level selection, onAction, empty state, shouldCloseOnSelect (per menu, item and section), escapeKeyBehavior.
  - **Context-menu trigger** (and right-click outside closes it).
  - **Submenus**: nested; close all on outside interaction; Escape restores focus to the submenu trigger; clicking inside the tree doesn't close.
  - **Subdialogs** (contain focus, nested, close all).
  - "contains focus within the menu".
  - Press on items: mouse, keyboard, and **"when dragging and releasing"** (press on the trigger, drag, release on an item — this is `onPressUp`).
  - Trigger `longPress` mode: opens on long press, not on click, short press, Enter or Space; Alt+ArrowUp/Down opens.
  - Focus on open: the selected item, else the last item for Alt+ArrowUp or the first for ArrowDown.
  - Auto-focus the popover only in keyboard modality.
- **Select** — [RAC Select.test.js](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria-components/test/Select.test.js) (40)
  - Placeholder, custom value, empty state; shouldCloseOnSelect × single/multiple; hidden native `<select>` for forms (disabled passes through; required blocks submit).
  - Arrow key to a falsy key; repeat keydown; typeahead block (§2.5); autoFocus.
  - "should show the focus ring on the trigger when clicking the label"; multiple selection, shift+click range, shift+ArrowDown, controlled.
- **ComboBox** — [RAC](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria-components/test/ComboBox.test.js) (52), **[RSP ComboBox.test.js](https://github.com/adobe/react-spectrum/blob/main/packages/@adobe/react-spectrum/test/combobox/ComboBox.test.js) (177 — the richest spec in the repo)**
  - **Opening** (menuTrigger input/focus/manual): open on ArrowDown/ArrowUp/typing; don't open on a no-match; the button keeps focus in the textfield; opens for touch.
  - **Showing**: moves to the selected key; navigate with arrows; Enter selects; reselecting resets the text; Enter with `allowsCustomValue` and no focus closes; close on scroll; show all items when opened by button or arrows vs filtered when typing.
  - **Typing**: contains-filter; a space alone matches nothing; "should clear the focused item when typing".
  - **Blur/commit**: Tab commits the focused item; blur by click commits; custom value; retain the key if the text matches; clear the text if it matches nothing or a disabled option; "propagates blur event outside".
  - **Clearing** selection by deleting the text.
  - **Controlled matrices**: selectedKey only, inputValue only, both, and controlled items. "does not fire onSelectionChange if both controlled".
  - **Sections**: not selectable.
  - Escape resets the input and closes.
  - **Loading state**: a 500 ms delayed spinner; the timer resets on input change.
  - **Mobile tray** (~25 tests: button labelled by the external label, autofocus of the tray input, focus restore to the button, fixed height, arrow traversal, the input blurs on touch scroll, the tray stays open on blur).
  - **Accessibility**: "clears aria-activedescendant when user presses left/right arrow (NVDA fix)".
  - **Announcements**: entering a section with multiple, single or selected items; option count when filtering and when opening; on selection.
  - **Hiding surrounding content**: aria-hidden outside; doesn't hide the live announcer; dynamic additions.
  - **Forms**: reset, validation native/aria, server validation; "only commits on blur if the value changed".
  - RAC adds: multi-select combobox (Tab doesn't select the focused option; Ctrl+A in input; keyboard deselect), and the async re-open rules ("should not open if dismissed with Escape while initially-empty async load is pending").
- **Dialog** — [RAC](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria-components/test/Dialog.test.js) (30), [useDialog](https://github.com/adobe/react-spectrum/blob/main/packages/react-aria/test/dialog/useDialog.test.js), [RSP DialogTrigger](https://github.com/adobe/react-spectrum/blob/main/packages/@adobe/react-spectrum/test/dialog/DialogTrigger.test.js)
  - role dialog/alertdialog; focus the overlay on mount unless a child is auto-focused; alertdialog auto `aria-describedby`; **dev warning when there is no accessible title**.
  - Default aria-label from the trigger; dismiss button when dismissable.
  - **Enter/exit animation lifecycle** (remains mounted until the exit promise resolves; cancellation).
  - Restore focus to the trigger (also when closed by a hidden dismiss button).
  - Dismissable modals close on outside click; non-dismissable ones don't; non-modals always do; Esc can be disabled.
  - "should not try to restore focus to the outer dialog when the inner dialog opens"; "input in nested popover should be interactive with a click"; "ensure Input autoFocus works when opening Modal from MenuItem via keyboard"; aria-hidden on parents while open.

**Port note — the categories to adopt for every component:**

1. Baseline accessibility tree (role, name, description, states).
2. Each interaction × each modality.
3. Disabled, read-only and invalid states.
4. Controlled vs uncontrolled matrix.
5. Focus entry, exit and restore.
6. Keyboard map including RTL and the mac/windows modifier differences.
7. Dynamic collection changes (removing the focused item, adding items, falsy keys).
8. Overlay stacking and nesting.
9. Announcements.
10. Forms/validation, adapted to our app context.
11. Lifecycle: animations, unmount mid-interaction.
12. Platform-specific blocks.

---

## 5. Concrete recommendations for our library

### 5.1 Crate/API shape (mirrors stately / aria / RAC)

- `core::interactions`: `PressMachine`, `HoverMachine`, `LongPress` (500 ms default, plus an accessibility description), `MoveMachine` (keyboard deltas), `Modality` tracker.
- `core::collection`: `Key`, `Node`, `Collection`, `KeyboardDelegate`, `TypeSelect` (1000 ms buffer, same-letter cycling), `SelectionManager`, `Filter` (collator).
- `core::overlay`: `OverlayStack`, `calculate_position`.
- `core::focus`: `FocusScopeTree` over ordered ids.
- `core::i18n`: Direction, strings.
- `core::announce`: a queue with polite and assertive channels.
- `core::state::*`: per-pattern state (`ComboBoxState` with open *reasons*, `SliderState` with multiple thumbs and step/page snapping, `TabsState`, `ToggleState` with indeterminate, `MenuTriggerState` with a submenu stack).
- `egui::*` headless widgets return a `XxxOutput { response, state: &XxxState, parts: PartResponses }`. Callers paint using `is_hovered/is_pressed/is_focus_visible/is_selected/is_disabled`, the analogue of RAC render props and data attributes.

### 5.2 Generic controlled/uncontrolled

Port `useControlledState` semantics ([useControlledState.ts](https://github.com/adobe/react-spectrum/blob/main/packages/react-stately/src/utils/useControlledState.ts)):

- A value is either owned by the widget or passed in as `&mut T` / `Option<T>` plus an `on_change` callback.
- `on_change` fires only when the value actually changes.

In immediate mode, "controlled" is natural (`&mut T`). "Uncontrolled" means the state lives in `ctx.data` keyed by `Id`. Provide both.

### 5.3 Automated test environments

- **Unit (core):** pure `cargo test`; port SelectionManager, calculatePosition, typeahead, FocusScope order logic, ComboBoxState.
- **Headless egui (`egui_kittest` or our own harness):** per-modality event injection plus AccessKit tree assertions. Pattern testers. Run each test twice-per-frame to catch frame-order bugs (the StrictMode analogue).
- **Cross-target CI:** Windows, macOS and Linux runners (native AccessKit adapters can at least be smoke-tested: build the tree and query it with platform APIs where feasible); `wasm32` tests in headless Chromium, Firefox and WebKit via Playwright; Android emulator smoke tests (an `cargo apk`/`xbuild` app plus `adb` + UIAutomator dump of the accessibility tree to verify roles and labels).
- **Snapshot tests** (for the later styled layer, and for focus-ring visibility per modality).

### 5.4 Manual test matrix (copy their discipline)

| Platform | Screen reader / input |
|---|---|
| Windows | NVDA, JAWS, Narrator |
| macOS | VoiceOver, keyboard with Full Keyboard Access |
| Linux | Orca |
| Android | TalkBack, plus a hardware keyboard |
| Web (wasm) | NVDA+Firefox/Chrome, VoiceOver+Safari |

For each cell, check:

- Announcing role, name and state.
- Activation by double tap or Enter.
- Arrow navigation.
- Opening and closing overlays, including focus landing and restore.
- Announcements (option count, selection).
- Modal containment, including the TalkBack loop issue.
- High-contrast mode.

### 5.5 License / porting attribution

- The repo is **Apache-2.0** ([LICENSE](https://github.com/adobe/react-spectrum/blob/main/LICENSE)). Every file carries the header "Copyright 20xx Adobe. All rights reserved. This file is licensed to you under the Apache License, Version 2.0".
- Some files (usePress, useFocusVisible, isVirtualEvent) also include code derived from **React (MIT)**, noted in [NOTICE.txt](https://github.com/adobe/react-spectrum/blob/main/NOTICE.txt).
- When porting tests or logic:
  - Keep an Apache-2.0-compatible license. Dual **MIT OR Apache-2.0** is the Rust norm and is compatible for our own code. Ported files must retain the Adobe notice.
  - Add a `NOTICE` file reproducing Adobe's NOTICE content.
  - Mark modified files ("Ported from adobe/react-spectrum <path>@<sha>, modified").
  - Keep a `PORTED.md` index mapping each Rust test to its source test name, so the suites can be re-synced later.

---

## 6. Key URLs

- Repo: https://github.com/adobe/react-spectrum
- RFCs: https://github.com/adobe/react-spectrum/tree/main/rfcs (architecture, testing, RAC, test-utils, dependencies, shadow DOM, window/document)
- Blogs: https://react-aria.adobe.com/blog/building-a-button-part-1, https://react-aria.adobe.com/blog/building-a-button-part-2, https://react-aria.adobe.com/blog/building-a-button-part-3, https://react-aria.adobe.com/blog/building-a-combobox, https://react-aria.adobe.com/blog/drag-and-drop
- Testing docs: https://react-aria.adobe.com/testing
- Source hubs:
  - https://github.com/adobe/react-spectrum/tree/main/packages/react-aria/src/interactions
  - https://github.com/adobe/react-spectrum/tree/main/packages/react-aria/src/focus
  - https://github.com/adobe/react-spectrum/tree/main/packages/react-aria/src/overlays
  - https://github.com/adobe/react-spectrum/tree/main/packages/react-aria/src/selection
  - https://github.com/adobe/react-spectrum/tree/main/packages/react-stately/src/selection
  - https://github.com/adobe/react-spectrum/tree/main/packages/react-stately/src/virtualizer
  - https://github.com/adobe/react-spectrum/tree/main/packages/@react-aria/test-utils/src
- Tests:
  - https://github.com/adobe/react-spectrum/tree/main/packages/react-aria/test
  - https://github.com/adobe/react-spectrum/tree/main/packages/react-stately/test
  - https://github.com/adobe/react-spectrum/tree/main/packages/react-aria-components/test
  - https://github.com/adobe/react-spectrum/tree/main/packages/@adobe/react-spectrum/test
