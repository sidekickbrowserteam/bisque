# 02 — Radix Primitives, Base UI, Floating UI: lessons for a headless egui library

Scope: what Radix UI Primitives (https://github.com/radix-ui/primitives), Base UI (https://github.com/mui/base-ui, https://base-ui.com) and Floating UI (https://floating-ui.com) do, why, where they went wrong, and how they test. Every section ends with **→ egui/Rust port** notes.

Confidence: **[V]** = checked against a primary source while writing this; **[K]** = from prior knowledge of the code and docs (accurate as of 2025–26, but re-check before copying exact numbers).

---

## 0. TL;DR for the port

1. **Pick parts-based anatomy and require explicit parts** (`Root / Trigger / Portal / Positioner / Popup / Arrow / Backdrop`). Base UI added a separate **Positioner** part between Portal and Popup. That split works well for us: the positioner does geometry and the popup handles semantics, focus and styling.
2. **Every stateful prop is controllable**, with a single `useControllableState` primitive. Change callbacks carry a **reason and an event details object that can be cancelled** (Base UI `onOpenChange(open, eventDetails)` with `eventDetails.reason`, `eventDetails.cancel()`).
3. **Styling comes from exposed state, not from the library drawing anything.** On the web that means data attributes and CSS variables. In egui it means a read-only `State` struct returned or passed to the caller's paint closure.
4. **Layering is a stack** (Radix DismissableLayer). Escape goes only to the top layer. Outside press uses "inside the logical tree", not geometric containment. Branches cover triggers that live outside the layer.
5. **Floating UI's algorithm is small, pure and portable**: computePosition plus a middleware pipeline plus detectOverflow. Port it as a pure `no_std`-friendly crate with no egui dependency (Layer 1).
6. **Testing**: Base UI runs the *same* unit tests in JSDOM and in real Chromium/Firefox/WebKit (vitest browser mode + Playwright), shared **conformance suites** (popup/dismiss/focus/list/positioner/portal), visual regression (Argos), and **screen-reader tests via Guidepup**. Copy the conformance-suite idea: one generic test module per behaviour family, parameterised over components.

---

## 1. Lineage and why Base UI exists

- **Radix Primitives** (Modulz, then WorkOS from 2022): ~30 unstyled React primitives. They set the "compound parts + asChild + data-state" style that shadcn/ui made famous. Creators included Colm Tuite, Benoît Grélard and Andy Hook. Chance Strickland and others maintain it at WorkOS today ([SE Daily, Radix UI with Chance Strickland](https://softwareengineeringdaily.com/2025/11/18/radix-ui-with-chance-strickland/)). License **MIT** [K].
- **Floating UI** (James Nelson, "atomiks"; successor to Popper.js): positioning plus interaction hooks. License **MIT** [K].
- **Base UI** (MUI): grew out of MUI Base / `@mui/base`. It was then rebuilt by a team that includes Colm Tuite (Radix), atomiks (Floating UI) and the MUI core team. The About page says "from the creators of Radix, Material UI, and Floating UI" ([about](https://unpkg.com/@base-ui/react@1.6.0/docs/react/overview/about.md)) [V]. **v1.0.0 stable shipped on 2025-12-11** with 35 components, and the package was renamed `@base-ui-components/react` → `@base-ui/react` ([v1.0.0 notes](https://base-ui.com/react/overview/releases/v1-0-0)) [V]. License **MIT** [K].

### Why a successor (what went wrong in Radix)
Taken from the InfoQ v1 coverage ([InfoQ](https://www.infoq.com/news/2026/02/baseui-v1-accessible)) [V], the maintenance debate ([dev.to](https://dev.to/mashuktamim/is-your-shadcn-ui-project-at-risk-a-deep-dive-into-radixs-future-45ei)), the MUI plans post ([Base UI 2024 plans](https://mui.com/blog/base-ui-2024-plans/)) and issue history:

- **Maintenance gap.** After the WorkOS acquisition, the original authors moved on. Open issues and PRs piled up, and public statements from Radix's co-creator in 2024–25 told people not to start long-lived projects on it [K, paraphrased]. WorkOS later reinvested. Base UI's pitch is "dedicated full-time team + long-term commitment" (InfoQ).
- **Missing components.** Radix never shipped **Combobox/Autocomplete**, **NumberField**, **Field/Form validation integration**, **Meter** or a multi-select Select. Combobox was the most requested issue for years. Base UI ships Combobox, Autocomplete, NumberField, Field, Fieldset, Form, Meter, Toast and Menubar [K].
- **`asChild` friction** (see §2.2): implicit prop merging that is hard to type, ref forwarding that fails on function components without `forwardRef`, and the "exactly one child" requirement. Base UI replaced it with an explicit `render` prop.
- **Positioning and animation**: Radix bundled Floating UI inside `Popper` with a fixed set of CSS vars, and exit animations relied on `Presence` watching `animationend`. That caused bugs with transitions (as opposed to keyframe animations) and with interrupted animations. Base UI added `data-starting-style` / `data-ending-style`, which work with CSS **transitions**, plus `onOpenChangeComplete` [K].
- **Focus and dismiss edge cases.** There are many Radix issues: Dialog inside a DropdownMenu losing focus, `pointer-events: none` left stuck on `body` after a modal closes during an animation (fixed in source, see §4.1), Select scroll-lock fighting page layout, nested-portal outside-click. Base UI rebuilt these on Floating UI's `FloatingTree` and `FloatingFocusManager`, which already model nesting [K].
- **Differentiators Base UI cites**: an API that is "much more similar to Radix and Ariakit" (than React Aria), and **detached triggers**: a trigger rendered anywhere, connected by a handle, so one popup can be shared by many triggers ([InfoQ](https://www.infoq.com/news/2026/02/baseui-v1-accessible)) [V].

**→ egui/Rust port:** Ship the hard components early (Combobox, Select with typeahead, Menu with submenus, NumberField). Their absence is what pushed people off Radix. Build every overlay on **one shared floating/tree/dismiss/focus core** instead of per-component logic. Radix's per-component code duplication is exactly what produced inconsistent bugs.

---

## 2. Component anatomy and API philosophy

### 2.1 Parts
Radix Popover: `Root, Trigger, Anchor, Portal, Content, Arrow, Close`. Base UI Popover: `Root, Trigger, Portal, Backdrop, Positioner, Popup, Arrow, Title, Description, Close, Viewport` [K]. The key differences:
- **Positioner vs Popup** (Base UI). The positioner is a wrapper that gets `position/top/left` and the side/align attributes. The popup is the semantic element (`role=dialog|menu|listbox`) that animates. This keeps transform animations (scale-in) from fighting the positioning transform.
- **Portal is explicit and required** in Base UI. Radix let content render inline.
- **Title/Description** parts wire up `aria-labelledby/aria-describedby` automatically.
- Base UI generalised **Field** (`Field.Root/Label/Control/Description/Error/Validity`) so every input component shares labelling and validation.

**→ port:** Model parts as **builder calls inside one closure scope**, not as separate widgets that must find each other by context. For example, `popover::Root::new(id).show(ui, |p| { p.trigger(ui, |ui, st| ...); p.popup(|ui, st| ...) })`. egui has no React context, so the `Root` owns a state handle (stored in `egui::Memory`/`ctx.data` keyed by `Id`) and passes it explicitly to its parts. ID wiring (`aria-labelledby`) becomes AccessKit `labelled_by` / `described_by` relations between `NodeId`s derived from the parts' `egui::Id`s.

### 2.2 `asChild`/Slot vs `render`
- Radix `asChild`: `<Tooltip.Trigger asChild><MyButton/></Tooltip.Trigger>`. `Slot` clones the single child and merges props, with handlers composed **child first, then slot**, the slot's handler skipped if `defaultPrevented`. `className` is concatenated, style shallow-merged, and refs composed. Problems: the child must forward refs and spread props, it is invisible in types, nested asChild chains are confusing, and it allows only one child element.
- Base UI `render`: `render={<MyButton/>}` or `render={(props, state) => <MyButton {...props} data-x={state.open}/>}`. Merge rules ([composition handbook](https://base-ui.com/react/handbook/composition)) [V]: classes combined, styles merged with the render element winning, **both handlers run with the render element's first**, and `event.preventBaseUIHandler()` skips Base UI's handler. All refs are kept. For other shared attributes the render element's value wins. The function form gives full control and the component **state** as a second argument. `className` and `style` can also be functions of state.

**→ port:** egui has no DOM to merge into, so "composition" means **the caller owns painting and the library owns interaction and semantics**. Provide both:
1. *Element-style:* the headless part allocates a `Response` (via `ui.interact(rect, id, sense)` or by wrapping a caller-provided `Response`) and the caller paints from `state`.
2. *Render-fn style:* `trigger.render(ui, |ui, props: &TriggerProps, state: &TriggerState| -> Response)`. The caller builds *any* widget and returns its `Response`, and the library attaches behaviour (focus, keyboard, AccessKit role and attributes) to that response's id. This is the egui equivalent of `render`. Add an escape hatch like `preventBaseUIHandler`: the caller can consume the key event before the library sees it (egui `ui.input_mut(|i| i.consume_key(..))` ordering).

### 2.3 Controlled vs uncontrolled
Radix `useControllableState({ prop, defaultProp, onChange })`. If `prop !== undefined` it is controlled, otherwise internal state is used, and `onChange` fires on every change request. It warns when switching between controlled and uncontrolled [K]. Base UI's `useControlled` does the same and warns in dev when the `default*` prop changes after mount [K]. Base UI change callbacks take an `eventDetails` object `{ reason, event, cancel(), allowPropagation(), isCanceled }`. Reasons include `'trigger-press' | 'trigger-hover' | 'outside-press' | 'escape-key' | 'focus-out' | 'list-navigation' | 'item-press' | 'close-press' | 'imperative-action'` [K, names approximate]. Calling `cancel()` keeps the state as it is.

**→ port:** A generic `Controllable<T>` enum `{ Controlled(&mut T) | Uncontrolled(default T, stored in ctx memory) }`, plus a `ChangeEvent<T> { next: T, reason: Reason, canceled: bool }` returned to the caller, or an `on_change: impl FnMut(&mut ChangeEvent<T>)`. Immediate mode makes "controlled" natural (the caller passes `&mut bool`), but uncontrolled still needs `ctx.data_mut` persistence keyed by `Id`. Make `Reason` a closed enum shared by all components.

### 2.4 Data attributes (styling hooks)
- Radix: `data-state="open|closed|checked|unchecked|indeterminate|active|inactive|delayed-open|instant-open"`, `data-highlighted`, `data-disabled`, `data-side="top|right|bottom|left"`, `data-align="start|center|end"`, `data-orientation`, `data-placeholder` (Select), `data-swipe` (Toast), `data-motion="from-start|to-end"` (NavigationMenu) [K].
- Base UI: booleans as present/absent attributes instead of `data-state`: `data-open`, `data-closed`, `data-checked`, `data-unchecked`, `data-indeterminate`, `data-highlighted`, `data-selected`, `data-pressed`, `data-popup-open` (on trigger), `data-disabled`, `data-readonly`, `data-required`, `data-valid/invalid`, `data-touched`, `data-dirty`, `data-filled`, `data-focused`, `data-side`, `data-align`, `data-instant` (skip animation, e.g. when hovering between tooltips), `data-nested`, `data-starting-style`, `data-ending-style`, `data-anchor-hidden` [K].

**→ port:** One `#[derive(Clone, Copy)] struct PartState { open, highlighted, pressed, focused, focus_visible, disabled, side, align, transition: TransitionPhase, instant, ... }` per part. `focus_visible` matters: egui has no `:focus-visible`, so the library must track input modality (last input keyboard vs pointer). React Aria does the same with `useFocusVisible`.

### 2.5 CSS variables (geometry exposed to styling)
- Radix Popper: `--radix-popper-available-width/height`, `--radix-popper-anchor-width/height`, `--radix-popper-transform-origin`. Per-component aliases include `--radix-popover-content-available-height` and `--radix-select-trigger-width`. Others: `--radix-accordion-content-height/width` (for collapsing animations) and `--radix-toast-swipe-move-x` [K].
- Base UI: `--anchor-width`, `--anchor-height`, `--available-width`, `--available-height`, `--transform-origin`, `--positioner-width/height`, `--popup-width/height` (NavigationMenu/Popover viewport size animation), `--collapsible-panel-height/width`, `--accordion-panel-height`, `--scroll-area-overflow-y-start/end`, `--slider-*`, `--toast-index`, `--toast-offset-y`, `--toast-swipe-movement-x` [K].

**→ port:** Expose these as typed fields on a `FloatingLayout { rect, side, align, anchor_rect, available: Vec2, transform_origin: Pos2, arrow: Option<ArrowData>, reference_hidden, escaped }`. `transform_origin` is the arrow tip or the anchor-facing edge centre, which the styled layer needs for scale-from-origin animations. The Collapsible/Accordion "measured content height" needs a *measure pass*. In egui, cache the last frame's content size and animate a clip rect (egui's `CollapsingHeader` already does a version of this).

### 2.6 Presence and exit animations
- Radix `Presence`: keeps the node mounted while `present=false` *if* a CSS animation is running. It reads `getComputedStyle(node).animationName` on state change. If the name changed, it waits for `animationend` and then unmounts. This fails for CSS *transitions*, for `display:none` parents and for interrupted animations, and it needs `forceMount` for JS animation libraries [K].
- Base UI `useTransitionStatus` plus `useOpenChangeComplete`: on open, the element mounts with `data-starting-style` for one frame and then removes it, so a CSS transition runs from the starting style. On close it sets `data-ending-style` and waits on `element.getAnimations()` to finish before unmounting. `onOpenChangeComplete(open)` fires afterwards. `keepMounted` props are available. Callers can opt into JS animation with `actionsRef.unmount()` [K].

**→ port:** Immediate mode makes this simple and more reliable than the DOM. Keep `TransitionPhase { Starting, Open, Ending, Closed }` and a progress `f32` (driven by `ctx.animate_value_with_time` or the caller's own spring). The *library* decides mounted-ness: `mounted = phase != Closed`. Keep the AccessKit node `hidden`/removed while Ending, so screen readers don't read a closing popup. Disable input to an Ending popup. Report `on_open_change_complete`. Honour reduced motion: egui has no OS query, so expose a setting and read the platform value where available.

---

## 3. Floating UI — algorithms to reimplement

Source of truth: `@floating-ui/core` (pure, platform-agnostic), `@floating-ui/dom` (DOM platform + autoUpdate), `@floating-ui/react` (interactions). Docs: [computePosition](https://floating-ui.com/docs/computePosition) [V].

### 3.1 `computePosition(reference, floating, {placement, strategy, middleware, platform})`
1. `rects = platform.getElementRects()` → `{reference: Rect, floating: Rect}`. The reference rect is relative to the floating element's offset parent.
2. `{x, y} = computeCoordsFromPlacement(rects, placement, rtl)`:
   - `side`, `alignment` from placement (`'bottom-start'`).
   - Main axis = `x` for top/bottom, `y` for left/right. Cross ("alignment") axis is the other one.
   - Base: `bottom: y = ref.y + ref.h; x = ref.x + ref.w/2 - fl.w/2`, and similarly for each side.
   - Alignment: `start` shifts the cross coordinate by `-(ref.len/2 - fl.len/2)`, `end` by `+`. The sign flips in RTL for vertical placements.
3. **Middleware loop**: for each middleware `fn({x, y, initialPlacement, placement, strategy, middlewareData, rects, platform, elements}) → {x?, y?, data?, reset?}`. Update x/y, merge `data` into `middlewareData[name]`. If `reset` is returned and `resetCount < 50` [K]: if `reset.placement` is set, change the placement. If `reset.rects` is `true`, re-measure. Recompute coords from the placement and **restart the loop from index 0** (`i = -1`). This is how `flip` and `autoPlacement` work: they request a reset with a new placement.
4. Return `{x, y, placement, strategy, middlewareData}`.

### 3.2 `detectOverflow(state, {boundary='clippingAncestors', rootBoundary='viewport', elementContext='floating', altBoundary, padding})`
Computes the **clipping rect** (intersection of all overflow-clipping ancestors and the viewport) and returns `SideObject {top, right, bottom, left}` = how far the element rect sticks out past each edge of that rect (positive = overflow), with padding subtracted. Every visibility middleware is built on this.

### 3.3 Middleware (order matters: `offset → flip → shift → size → arrow → hide`; `inline` first)
- **offset(v | {mainAxis, crossAxis, alignmentAxis} | fn(state))**: adds `mainAxis` along the side direction (a negative sign for top/left), and `crossAxis` (an `alignmentAxis` override for aligned placements, negated for `end`).
- **flip({mainAxis=true, crossAxis=true, fallbackPlacements, fallbackStrategy='bestFit'|'initialPlacement', fallbackAxisSideDirection='none'|'start'|'end', flipAlignment=true, padding})**: compute overflow for the current placement. Checks `[overflow[side]]`, plus alignment-side overflow when `crossAxis`. If none are > 0, done. Otherwise record `{placement, overflows}` in `middlewareData.flip.overflows` and **reset to the next fallback placement** (default list: opposite side, plus opposite alignment variants if `flipAlignment`). When every option overflows: `bestFit` = pick the placement with the smallest sum of positive overflows, `initialPlacement` = go back to the first [K].
- **autoPlacement({allowedPlacements, alignment, autoAlignment})**: try each candidate and pick the one with the **most available space** (least main-axis overflow). Mutually exclusive with flip.
- **shift({mainAxis=true, crossAxis=false, limiter=limitShift(), padding})**: clamp the coordinate on the *alignment axis* into `[min, max]`, where `min = coord + overflow.start`, `max = coord - overflow.end`. `limitShift({offset, mainAxis, crossAxis})` stops shifting once the floating element would detach from the reference (it stays attached while any part overlaps, minus the offset).
- **size({apply({availableWidth, availableHeight, elements, rects}), padding})**: available height = clipping height − top/bottom overflow along the side. The caller applies `max-height`. Must come *after* flip/shift. A typical `apply` sets `maxHeight = availableHeight` and `minWidth = rects.reference.width`.
- **arrow({element, padding})**: centre of the arrow on the alignment axis = `ref.start + ref.len/2 − arrowLen/2`, clamped to `[padding, fl.len − arrowLen − padding]`. Returns `data {x | y, centerOffset}`. A non-zero `centerOffset` means the arrow can't point at the anchor centre (and can trigger a reset with `alignmentOffset`). Radix hides the arrow when `centerOffset !== 0` (`shouldHideArrow`) [K].
- **hide({strategy:'referenceHidden'|'escaped'})**: `referenceHidden` = the reference is fully clipped by its clipping ancestors (all side offsets ≥ 0), which tells you to hide the popup. `escaped` = the floating element is fully outside the reference's clipping context.
- **inline()**: for multi-line inline references (a link that wraps). Uses `getClientRects()` and chooses the rect closest to the pointer or the right line for the placement.

### 3.4 `autoUpdate(reference, floating, update, {ancestorScroll, ancestorResize, elementResize, layoutShift, animationFrame})`
Listens to scroll/resize on all overflow ancestors, a ResizeObserver on both elements, and an IntersectionObserver "layoutShift" trick to detect the reference moving. `animationFrame: true` polls the rect every frame (for transformed or animated anchors) [K].

### 3.5 Platform interface
`getElementRects, getClippingRect, getDimensions, getOffsetParent?, isElement?, getDocumentElement?, getClientRects?, isRTL?, getScale?, convertOffsetParentRelativeRectToViewportRelativeRect?` [K]. Core never touches the DOM. That is what makes React Native and canvas platforms possible.

**→ egui/Rust port (high value, low risk):** Write a `floating-core` crate: `fn compute_position(reference: Rect, floating: Vec2, boundary: Rect, opts: &Options, middleware: &mut [&mut dyn Middleware]) -> Placement`. All in `f32` logical points, no allocation, deterministic, so property-testable (proptest: "the result is inside the boundary whenever it fits", "flip never picks a side with more overflow than the initial"). **autoUpdate is unnecessary.** egui re-runs every frame, so position is recomputed each frame from the anchor's *current* `Response.rect`. You still need **one-frame latency handling**: the popup size is only known after the first layout pass. Lay out invisibly (`ui.set_invisible()` or `Area` with `sizing_pass`; egui's own `Area` uses a sizing pass on first show) and position on frame 2, or cache the size from the previous frame. "Clipping ancestors" = `ui.clip_rect()` of the anchor plus `ctx.screen_rect()`. On Android, subtract the soft keyboard / safe-area insets (from winit/egui `SafeAreaInsets`, if available). Use `hide::reference_hidden` to close or hide popups whose anchor scrolled out of a ScrollArea.

### 3.6 Interaction hooks (@floating-ui/react)
`useFloating` returns `context` with `open, onOpenChange, refs, dataRef, events (emitter), nodeId`. Interactions are composable prop-getters merged by `useInteractions([...])` into `getReferenceProps / getFloatingProps / getItemProps`.

- **useClick** (`event: 'click'|'mousedown'`, `toggle`, `ignoreMouse`, `keyboardHandlers`): for non-button references it synthesises Enter/Space handling.
- **useFocus** (`visibleOnly`): opens on `:focus-visible` only, and ignores focus that comes back after Escape or a window blur.
- **useHover** ([docs](https://floating-ui.com/docs/useHover)) [V]: `delay` (number or `{open, close}`), `restMs` (open only after the pointer rests, pair with a fallback delay), `move` (mousemove counts as hover), `mouseOnly`, `handleClose: safePolygon({buffer=0.5, blockPointerEvents=false, requireIntent=true})`.
  - **safePolygon algorithm** [K, matches source]: on `mouseleave` of the reference, record the exit point `(x, y)`. On each mousemove: if the pointer is inside the floating rect, stay open (and mark "has landed"). If it left the floating element *after* landing, close. Build (a) a **rectangular trough** bridging the reference and floating rects along the placement side (filling the gap/offset), and (b) a **triangle** from the cursor to the two near corners of the floating element (for side `bottom`: `[cursor, floating.top-left, floating.top-right]`, with the cursor point extended by `buffer` px). Close if the point is in neither. With `requireIntent`, also compute the pointer speed from consecutive moves and close if it is moving too slowly (< ~0.1 px/ms, user idling in the triangle) or moving *away*. A ~40 ms timeout closes if no movement arrives [K]. Point-in-polygon uses ray casting. `blockPointerEvents` sets `pointer-events:none` on the body (with the floating element `auto`) so siblings don't receive hover while crossing.
  - Radix Menu's submenu "pointer grace" does the same thing more simply [K]: on pointer leave of a SubTrigger, `pointerGraceIntent = { area: [exitPoint±5px (bleed), contentNearEdge corners...], side }`. While `isPointerMovingToSubmenu` (point in polygon), item `pointermove` focus changes are ignored. The grace is cleared after a 300 ms timeout. Radix Tooltip builds a **convex hull** of the trigger rect, content rect and exit point (`getHull`, Andrew's monotone chain) and closes when the pointer leaves the hull.
- **useDismiss** (`escapeKey`, `outsidePress` (bool or predicate), `outsidePressEvent: 'pointerdown'|'mousedown'|'click'`, `referencePress`, `ancestorScroll`, `bubbles: {escapeKey, outsidePress}`): with **bubbling via FloatingTree**, an Escape inside a child closes only the child unless `bubbles` is true. Outside press checks "is the target inside any *descendant* floating element of this tree node" (portals!). It ignores presses on scrollbars (target is an element and `offsetX > clientWidth`) and presses that *start* inside and end outside (drag-select from an input) [K].
- **useRole** (`'dialog'|'alertdialog'|'tooltip'|'menu'|'listbox'|'select'|'combobox'|'label'`): sets aria-haspopup/expanded/controls/role and item roles.
- **useListNavigation** ([docs](https://floating-ui.com/docs/useListNavigation)) [V]: `activeIndex` (highlighted) is separate from `selectedIndex`. Options: `loop`, `virtual` (aria-activedescendant, focus stays in the input, items need unique ids), `orientation: vertical|horizontal|both`, `cols` (grid), `focusItemOnOpen: 'auto'` (keyboard open → focus first/selected item, pointer open → don't), `disabledIndices`, `nested` (ArrowRight opens and ArrowLeft closes a submenu), `rtl`, `openOnArrowKeyDown`, `scrollItemIntoView`, `allowEscape` (with loop, there is a "nothing highlighted" slot past the end, so the combobox returns to the input). It also handles `Home/End`, and pointer hover sets activeIndex only after real pointer movement (`mousemove`, not `mouseenter`), so scrolling under a still pointer doesn't steal the highlight.
- **useTypeahead** (`listRef` of labels, `activeIndex`, `onMatch`, `resetMs=750`, `ignoreKeys`, `selectedIndex`, `findMatch`): accumulate printable chars into a string, reset after `resetMs`, search starting *after* the current index and wrap. **Repeated single char cycles** ("a", "a", "a" moves to the next item starting with a). Space is a typeahead char only while a string is in progress; otherwise it selects [K].
- **FloatingFocusManager** (`initialFocus` (index/ref, -1 = none), `returnFocus`, `modal` (trap + hide others), `guards`, `closeOnFocusOut`, `visuallyHiddenDismiss`, `order: ['reference','floating','content']`, `restoreFocus` when the focused node is removed): implemented with **focus guards**, invisible tabbable spans before and after the floating element that redirect focus. `markOthers` (aria-hidden or `inert` on siblings, ref-counted, like the `aria-hidden` package's `hideOthers`). Non-modal mode keeps the tab order "as if rendered after the reference" via guards in the portal.
- **FloatingTree / FloatingNode / useFloatingParentNodeId**: a logical tree of open floating elements, so nested menus and dialogs know their ancestors for dismiss bubbling, outside-press containment and hover "keep parent open".
- **FloatingList / useListItem / Composite**: index registration for items, ordered by DOM position (`compareDocumentPosition`), so indices stay correct when items mount out of order.
- **FloatingDelayGroup / useDelayGroup**: tooltip groups. After one tooltip has shown, neighbouring tooltips open instantly (`data-instant`) within a timeout window.

**→ port:** These map almost one to one onto a headless egui layer:
- `FloatingTree` → a per-frame `Vec<LayerNode {id, parent, rect(s), modal, dismiss_opts}>` stored in ctx memory and rebuilt each frame. Its order = egui `Order::Foreground` z-order plus open order.
- Outside press → on `pointer.any_pressed()`, hit-test the press position against the rects of this node and all its descendants **plus registered branches (the trigger)**. This is easier than the DOM because there are no portals. Defer to `any_released()` for touch (Android) to imitate Radix's click deferral. Ignore when the press began inside (drag-out).
- Focus guards → egui focus is a single `Id`. Implement trap by intercepting Tab/Shift+Tab when a modal layer is top. Compute the tabbable list from the layer's registered focusables (`ctx.memory().focused()`, `request_focus`). Hide others → do **not** emit AccessKit nodes outside the modal, or mark them `hidden`. Better still, make the modal the only child the root exposes. Check how egui builds the accesskit tree (`ctx.accesskit_node_builder`).
- Typeahead and list navigation → **pure state machines in Layer 1**: `ListNav::on_key(Key, &ItemMeta[]) -> Option<usize>`, `Typeahead::push(char, now) -> Option<usize>`. Unit-testable without egui.
- `virtual` focus → AccessKit `active_descendant` on the combobox input node.
- safePolygon / grace area / hull → a pure geometry module (point-in-polygon, convex hull, intent velocity) driven by `PointerSample {pos, time}`.

---

## 4. Radix core utilities in detail

### 4.1 DismissableLayer (source: [dismissable-layer.tsx](https://github.com/radix-ui/primitives/blob/main/packages/react/dismissable-layer/src/dismissable-layer.tsx)) [V]
- A global context holds `layers: Set`, `layersWithOutsidePointerEventsDisabled: Set`, `branches: Set` (current source also has `dismissableSurfaces` and a `parentLayerRefs` WeakMap, so nested layers stay above parents even if they register first).
- `isPointerEventsEnabled = index >= highestLayerWithOutsidePointerEventsDisabledIndex`. Layers below the top modal get `pointer-events:none`. The first modal layer saves `body.style.pointerEvents` and sets `'none'`, and it is restored when the set empties. *The cleanup runs when the prop turns false, not only on unmount.* That fixes the famous "page stuck unclickable after closing dialog with exit animation" bug.
- **Escape**: only the highest layer listens (capture-phase keydown). It **ignores IME composition** (`event.isComposing || keyCode === 229`), calls `onEscapeKeyDown`, and if not `defaultPrevented` calls `onDismiss`.
- **Pointer-down outside**: React-tree containment via `onPointerDownCapture` sets a flag (portals are included because React synthetic events bubble through the React tree). The document listener is registered in `setTimeout(0)`, so the opening click doesn't immediately dismiss. Touch/primary clicks are deferred until `click`, so third-party `stopPropagation` can cancel. Programmatic clicks are handled in a microtask.
- **Focus outside**: `focusin` outside the tree dismisses. It ignores focus moving into an ancestor layer during mount, and remembers focus across window blur and focus so a tab switch doesn't dismiss.
- Contract: specific handler → `onInteractOutside` → `onDismiss` unless prevented.

**→ port:** Same model: a `LayerStack` resource in `ctx.data`. Each frame, open layers register `(id, parent, rects, branches, disable_outside_pointer)`. Next frame, the *top* layer consumes Escape (`consume_key`) and the stack resolves outside presses. Blocking pointer to lower layers = egui already gives `Order::Foreground` areas hit-test priority. For modal, add a full-screen invisible `Area` below the modal that `Sense::click()`s to swallow input (and acts as the "backdrop"/dismissable surface). IME: check `egui::Event::Ime` / `ime` state before treating Escape as dismiss. Provide cancellable callbacks: `on_escape(&mut DismissEvent)`, `on_outside_press(&mut DismissEvent)`.

### 4.2 FocusScope [K]
Props `loop`, `trapped`, `onMountAutoFocus`, `onUnmountAutoFocus` (both preventable). On mount it focuses the first tabbable, skipping links (`removeLinks`), or the container itself (tabIndex -1). Trapped mode refocuses the last focused element inside on `focusout` to outside. A `MutationObserver` refocuses the container if the focused element is removed. A **focusScopesStack** pauses the outer scope when an inner scope mounts. On unmount it returns focus to the previously focused element, or `body`. Tab looping finds the first and last *tabbable* elements (visible, not disabled, tabindex ≥ 0) and wraps.

**→ port:** `FocusScope { trapped, loop_, restore_to: Option<Id>, stack }`. egui gives `memory.focused()`, `request_focus`, `surrender_focus`, and `Memory::focus_direction` handling. Tabbable order = registration order within the scope for the frame (egui's own focus order is the widget creation order). **Return focus** must handle the trigger having been removed; fall back to the nearest layer's root.

### 4.3 RovingFocusGroup [K]
One tab stop for the group (`tabIndex=0` on the active item, `-1` on the others). Arrow keys move per `orientation` and `dir`, with `loop`. Home/End go to the ends. The group remembers the last focused item when tabbing back in (`currentTabStopId`). `onEntryFocus` focuses the active item or the first one. Items have `focusable` (disabled items skipped) and `active`. **Collection** supplies DOM-ordered items (`querySelectorAll('[data-radix-collection-item]')` sorted by `compareDocumentPosition`, since React render order ≠ DOM order).

**→ port:** Rust has no DOM-order problem. Items register in a per-frame `Vec` in call order, which *is* visual order. The one exception is virtualised lists, where items must register a stable `index`. `RovingFocus` = Layer-1 state `{ tab_stop: Option<ItemKey> }` plus Layer-2 that sets `focusable` only on the tab stop. In egui, a widget that isn't `Sense::focusable` is skipped by Tab. Toolbar, RadioGroup, Tabs, ToggleGroup and Menubar all reuse it.

### 4.4 Menu specifics [K]
Typeahead over item `textValue`. A pointer move highlights the item (focus follows pointer), and pointer leave of content clears the highlight. **Submenu** opens on ArrowRight (ArrowLeft in RTL), Enter, Space and hover (with a 100 ms delay). ArrowLeft closes the submenu and refocuses the SubTrigger. The pointer grace intent is described in §3.6. `onSelect` is preventable (keeps the menu open). CheckboxItem and RadioItem have `ItemIndicator`. A **pointerup-select**: the menu can be opened with pointerdown, dragged to an item and released to select it (macOS behaviour). Base UI implements this with `openOnHover`/`delay` plus "release to select after drag" [K]. A Menu outside press while a submenu is open closes the whole tree.

### 4.5 Scroll lock (`react-remove-scroll`) [K]
Radix uses `react-remove-scroll`. It blocks wheel and touchmove outside allowed "shards", **compensates the scrollbar width** (adds `padding-right` / sets `--removed-body-scroll-bar-size`) so the layout doesn't jump, and lets scroll happen inside the scroll lock (it checks whether the target can scroll in that direction to prevent scroll chaining). Base UI wrote its own `useScrollLock` (an iOS-specific `position:fixed` hack, `scrollbar-gutter: stable` where supported) [K]. Known Radix pain: Select/DropdownMenu with `modal` shifts the page, and nested locks get confused.

**→ port:** In egui "scroll lock" = when a modal layer is on top, the lower `ScrollArea`s must ignore wheel and drag input. Achieve this by routing wheel input to the topmost layer under the pointer (egui already routes scroll to the hovered area in the top layer; verify that `Order::Foreground` blocks scroll to background areas). No layout-shift compensation is needed, because egui scrollbars are drawn and don't remove layout width (unless the styled layer chooses so).

### 4.6 hideOthers (`aria-hidden` package) [K]
It walks up from the modal and sets `aria-hidden=true` on every *sibling* along the path to body, ref-counted per element (a WeakMap counter) so nested modals unhide correctly. It skips `aria-live` regions and `script`s, and uses `inert` where available (Floating UI `markOthers` supports `inert`).

**→ port:** AccessKit tree: when a modal is open, set the root's children to only [modal subtree, live regions], or set `hidden` on other top-level nodes. Ref-count across nested modals via the LayerStack. **Toast/live regions must stay exposed.**

### 4.7 Portal [K]
Radix renders into `document.body` (configurable `container`). Base UI requires the Portal part and wraps it in a `FloatingPortal` with focus guards for tab order.
**→ port:** Portal = `egui::Area::new(id).order(Order::Foreground)` (or `Tooltip` order) plus **AccessKit parenting**. Decide whether the popup's accesskit node is a child of the window root (like a portal) or of the trigger. Screen readers on web expect the DOM position. For AccessKit, parent it under the root, and link it with `controls`. Preserve **logical tab order**: after the trigger, Tab should enter the non-modal popup and then continue past the trigger.

---

## 5. Pitfalls and issue themes (Radix + Base UI trackers) [K]

1. **Body `pointer-events:none` stuck** after closing a modal dropdown or dialog (especially Dialog opened from DropdownMenu.Item). Fixed via prop-based cleanup. *Port: never mutate global state without RAII/ref-counting tied to the layer's open flag, not its mount.*
2. **Opening click dismisses immediately** (the press that opens is seen as outside). *Port: ignore the press that opened the layer (record its frame number).*
3. **Dialog from Menu**: focus returns to a menu item that no longer exists → focus lands on body. *Port: return-focus fallback chain.*
4. **Touch**: pointerdown-outside fires on scroll-start on mobile; long-press context menus; 300 ms ghost clicks; Select opening on touchstart then selecting the item under the finger on release. Radix Select deliberately opens on `pointerdown` for mouse but on `click` for touch/pen [K]. *Port (Android!): distinguish `PointerType`. egui `Event::Touch` exists, but `PointerButton` events don't carry the device; track it from `Event::Touch` presence.*
5. **Select item-aligned positioning** (macOS-style, selected item over the trigger) is complex and buggy near viewport edges. Base UI keeps `alignItemWithTrigger` but falls back to normal popper positioning when there isn't room, and on touch [K].
6. **Typeahead + Space**: Space starting a search vs selecting.
7. **IME**: Escape/Enter during composition must not dismiss or select. Combobox input must not filter on intermediate composition text in some languages.
8. **Hover on touch devices**: tooltips shouldn't open on touch. Hover-open menus need click fallback.
9. **Scrollbar click counted as outside click** (Floating UI checks this).
10. **Nested portals/iframes**: outside detection across shadow DOM.
11. **Controlled `open` with no `onOpenChange`** → the user can't close; warn in dev.
12. **React 19 stale closures** (DismissableLayer comment). Irrelevant to Rust, but the general lesson stands: callbacks must read the *latest* props. In immediate mode they naturally do.
13. **Base UI Combobox fixes in 1.0**: `itemToStringValue` for form submission, `null` values allowed. Menu: submenu open delay and Escape focus return ([InfoQ](https://www.infoq.com/news/2026/02/baseui-v1-accessible)) [V]. *Port: separate the item value type `T` from its display label and its "form string".*
14. **Arrow with large border-radius** clipped or misaligned; use arrow `padding`.
15. **Hidden native inputs for forms** (Radix `BubbleInput`, Base UI hidden inputs with `hiddenInputSizeTests/TypeTests`) so `form` submission and browser autofill work. *Port: not needed on native. On web/wasm, egui renders to canvas, so there are no native forms; skip.*

---

## 6. Testing — how they do it

### 6.1 Base UI ([package.json](https://github.com/mui/base-ui/blob/master/package.json)) [V]
- **Vitest everywhere.** `test:jsdom` and `test:chromium` / `test:firefox` / `test:webkit` / `test:browsers` run **the same unit suites** under `VITEST_ENV=jsdom|chromium|firefox|webkit|all-browsers` (vitest browser mode via `@vitest/browser-playwright`). Default `test` = chromium. `TZ=UTC` is pinned. Tests that need real layout (positioning, scroll, animations) are skipped in JSDOM with guards like `isJSDOM`.
- **E2E**: a vite-built fixture app served statically, driven by `vitest --project e2e` with Playwright.
- **Visual regressions**: `test:regressions` renders fixture pages, screenshots them in Chrome, and pushes to **Argos** (`code-infra argos-push`).
- **Screen-reader tests**: `test:screen-reader` = Playwright plus **Guidepup** (`@guidepup/playwright`), driving real VoiceOver/NVDA (with `guidepup setup` in CI).
- **Benchmarks**: `test:benchmark`.
- **Shared helpers** in `packages/react/test/` ([tree](https://github.com/mui/base-ui/tree/master/packages/react/test)) [V]: `describeConformance`, `popupConformanceTests`, `popupDismissConformanceTests`, `popupFocusConformanceTests`, `popupListConformanceTests`, `positionerConformanceTests`, `portalConformanceTests`, `viewportConformanceTests`, `detachedTriggersConformanceTests`, `fieldControlConformanceTests`, `filterablePopupConformanceTests`, `dialogPopupKeyTests`, `dialogRootSharedTests`, `createRenderer` (wraps testing-library render with fake-clock control), `pointer.ts` (synthetic pointer sequences), `waitForPositioned`, `advanceReactClock`, `scrollLock`, `formData`, plus a `floating-ui-tests` folder porting Floating UI's own interaction tests.
- `describeConformance(element, () => ({ render, refInstanceof }))` checks for every part that it: forwards `ref` to the right DOM type, spreads unknown props, merges `className` (string and function of state), merges `style`, supports `render` (element and function forms, prop merging, ref merging), and calls event handlers. [K]
- Popup conformance families (inferred from names + [K]): open/close via trigger, `defaultOpen`/controlled `open`, `onOpenChange` reasons, `onOpenChangeComplete`, keepMounted, `data-open/closed/starting/ending-style`; **dismiss**: Escape, outside press, outside press on a nested popup not dismissing the parent, `cancel()` in eventDetails, focus-out; **focus**: initial focus, `finalFocus` (return focus), modal trap, Tab out of non-modal; **list**: arrow nav, loop, Home/End, typeahead, disabled skipping, highlight on hover; **positioner**: side/align/offset props, collision avoidance, `data-side`, CSS variables set.
- Radix: Jest + `@testing-library/react` + `jest-axe` (axe accessibility checks in unit tests) + Storybook stories with **Chromatic** visual tests; Cypress e2e for some components [K]. Coverage is thinner. Base UI's conformance approach is the better model.

### 6.2 What this means for our test environments
| Web env | Our equivalent |
|---|---|
| JSDOM unit (logic, ARIA attrs) | **Layer-1 pure unit tests + proptest** (state machines, geometry) |
| Real-browser unit (layout) | **`egui_kittest` harness** (headless egui with AccessKit queries: find by role/label, simulate key/pointer, step frames). Use it for Layer 2. |
| testing-library `getByRole` | kittest `harness.get_by_role(Role::Button)` / `get_by_label` (accesskit_consumer queries) |
| Argos screenshots | kittest snapshot images (wgpu render), `insta` for accesskit tree snapshots (serialize the TreeUpdate) |
| Guidepup SR tests | Manual plus scripted NVDA (Windows) / VoiceOver (macOS) / TalkBack (Android); later, automated Guidepup on the **wasm build** (AccessKit web adapter is limited; verify) |
| e2e cross-browser | wasm build in Playwright (canvas, so assert via the accessibility tree / AccessKit web adapter) |
| Fake timers (`advanceReactClock`) | Inject a `Clock` into Layer 1. Drive egui `RawInput.time` in kittest |

A **conformance-suite pattern in Rust**: `fn popup_dismiss_conformance<C: PopupComponent>(make: impl Fn(&mut Ui, &mut C::Props))`, instantiated as a test macro per component.

---

## 7. Representative test cases to port

(Composed from Radix/Base UI test files, WAI-ARIA APG, and the conformance families above. [K] unless noted.)

**Combobox / Autocomplete**
1. Typing opens the popup and filters items; input keeps DOM focus; the highlight moves with arrows via `aria-activedescendant`.
2. ArrowDown on a closed input opens it and highlights the first item (or the selected one); ArrowUp opens with the last one.
3. Enter selects the highlighted item, sets input text to `itemToString(value)`, closes. Escape closes; second Escape clears input (configurable).
4. Blur with free text: reverts to the selected value (strict) or keeps it (freeSolo/Autocomplete).
5. `allowEscape`/loop: arrowing past the last item returns highlight to "none" (input).
6. Empty state rendered; disabled items skipped; groups and separators not focusable.
7. IME composition: Enter during composition doesn't select.
8. Multiple selection: chips, Backspace on empty input removes the last chip.
9. Pointer: hover highlights only after real movement; click selects; outside press closes without selecting.
10. Form value uses `itemToStringValue`; `null` value supported ([InfoQ](https://www.infoq.com/news/2026/02/baseui-v1-accessible)) [V].
11. Async items: highlight index stays valid when the list changes (reset or clamp).
12. Virtualised list: activedescendant points at a rendered item; scrollIntoView.

**Select**
1. Trigger has `aria-haspopup=listbox`, `aria-expanded`, value text, placeholder when empty.
2. Space/Enter/ArrowDown/ArrowUp open it; on open, focus or highlight goes to the *selected* item.
3. Typeahead on the closed trigger changes the selection directly (native-select behaviour); typeahead in the open list moves the highlight; repeated letter cycles; `resetMs` timeout.
4. Enter/Space selects and closes; focus returns to the trigger. Tab closes it (selecting the highlighted item in some implementations; decide).
5. Mouse: pointerdown opens; drag and release on an item selects (mouse only); touch opens on click.
6. `alignItemWithTrigger` places the selected item over the trigger; falls back near edges.
7. Scroll arrows (ScrollUp/DownButton) appear when overflowing and scroll on hover.
8. Disabled select/items; `required`; `name` form value; `multiple`.

**Menu / DropdownMenu / ContextMenu / Menubar**
1. Trigger Enter/Space/ArrowDown opens with the first item focused; ArrowUp → last item; click opens with no item focused (focus on the popup).
2. Arrow nav with loop option; Home/End; typeahead; disabled items skipped (but focusable if `focusableWhenDisabled`).
3. Item select closes the whole menu tree and returns focus to the trigger; `onSelect` preventDefault keeps it open.
4. CheckboxItem toggles `aria-checked`; RadioGroup exclusivity.
5. Submenu: ArrowRight/Enter opens it and focuses its first item; ArrowLeft closes and refocuses the SubTrigger; hover opens after a delay; **diagonal move toward the submenu through a sibling item doesn't switch submenus** (grace area); moving away closes.
6. Escape closes only the deepest submenu (or the whole tree, per config); outside press closes all.
7. ContextMenu: opens at pointer coordinates on right-click / long-press (touch, ~700 ms), and on Shift+F10/ContextMenu key.
8. Menubar: Left/Right moves between menus; when one is open, hovering another top item opens it.
9. Pointerdown-drag-release selection.
10. Modal menu: outside content inert, scroll locked.

**Dialog / AlertDialog**
1. Opens on trigger; `role=dialog`, `aria-modal`, labelled by Title, described by Description.
2. Initial focus: the first tabbable or the `initialFocus` target; AlertDialog focuses the Cancel/least-destructive action.
3. Tab/Shift+Tab trapped and looping; focus can't reach the background; background hidden from AT.
4. Escape closes (preventable); outside press/backdrop closes (AlertDialog: does not).
5. Close returns focus to the trigger (or `finalFocus`); a removed trigger falls back.
6. Nested dialogs: Escape closes only the top one; the parent remains modal; outside press on the parent closes only the child.
7. Scroll lock while open; released after close and after the exit animation.
8. Exit animation keeps it mounted until done; `onOpenChangeComplete` fires; no global state leaks if it unmounts mid-animation.

**Popover**
1. Non-modal by default: Tab from the trigger enters the popover; Tab out of the popover closes it or continues (configurable); outside press closes.
2. `aria-expanded`/`aria-controls` on the trigger; focus returns on Escape but *not* on outside press to another focusable.
3. Positioning: side/align/offset; flips when there's no room; `data-side` updates; arrow centred and hidden when it can't point.
4. Anchor scrolled out of view → hidden (`hide` middleware).
5. Hover-open popover (`openOnHover`) with delay and safe polygon.
6. Detached triggers: multiple triggers, one popup re-anchors.

**Tooltip**
1. Opens on hover after `delay` (Radix 700 ms default; Base UI uses a provider delay); opens immediately on keyboard focus (focus-visible only, not on mouse focus).
2. Closes on pointer leave (with grace to the content if `hoverable`), Escape, pointerdown on the trigger, scroll.
3. Delay group: moving to the next tooltip within the skip window opens instantly (`data-instant`).
4. `aria-describedby` on the trigger only while open; `role=tooltip`; not shown on touch.
5. Disabled trigger still shows (wrapper needed).

**Tabs**
1. `role=tablist/tab/tabpanel`, `aria-selected`, `aria-controls`/`labelledby`.
2. Arrow keys move focus (roving); `activateOnFocus` true = automatic activation, false = manual (Enter/Space).
3. Home/End; loop; RTL flips Left/Right; vertical orientation uses Up/Down.
4. Disabled tabs skipped; only the active tab is in the tab order; Tab from the tablist goes into the panel.
5. Indicator part exposes the active tab's rect (`--active-tab-left/width`) for animated underlines.

**Slider**
1. `role=slider`, `aria-valuemin/max/now`, `aria-valuetext` (formatted), `aria-orientation`.
2. Arrow ±step; PageUp/PageDown ±largeStep; Home/End to min/max; Shift+Arrow = largeStep (Base UI).
3. Pointer down on the track jumps the nearest thumb and starts a drag; drag beyond the ends clamps; RTL and vertical inverted.
4. Range: thumbs can't cross (or swap; `minStepsBetweenValues`); the focused thumb follows the pointer.
5. `onValueChange` while dragging vs `onValueCommitted` on release/keyup.
6. Float step precision (0.1 + 0.2), and `step` not dividing the range.
7. Disabled; touch drag doesn't scroll the page (Android!).

**Checkbox (+ CheckboxGroup, Switch, Radio)**
1. Space toggles (Enter does not for checkbox); `aria-checked` true/false/mixed.
2. Indeterminate → checked on click; controlled indeterminate.
3. Label click toggles; disabled/readOnly don't toggle and stay focusable (readOnly).
4. Group: parent checkbox reflects all/some/none of the children and toggles all.
5. Radio group: arrows move *and* select; Tab enters at the checked radio (or the first one).

**ScrollArea**
1. Native scroll still works (wheel, touch, keyboard PgUp/PgDn when focused); custom scrollbars mirror the position.
2. Thumb size = viewport/content ratio with a min size; drag the thumb; click the track pages toward it.
3. Scrollbars hidden when there is no overflow; `type: hover|scroll|auto|always` visibility rules and hide delay.
4. `data-overflow-x-start/end` and `--scroll-area-overflow-*` for edge fades.
5. RTL horizontal; nested scroll areas chain correctly; content resize updates the thumb.
6. Corner part when both axes scroll.

**→ port:** Each bullet becomes a kittest test (Layer 2) or a pure test (Layer 1: nav/typeahead/slider math/positioning). Keep a `TEST_MATRIX.md` mapping each case → source (Radix/Base UI/APG/React Aria) → our test fn → status.

---

## 8. Licenses
- Radix Primitives: **MIT** (WorkOS) [K].
- Base UI: **MIT** (MUI) [K].
- Floating UI: **MIT** [K].
- Porting algorithms and test *cases* is fine. If code is closely translated, keep the MIT copyright notices in a `THIRD_PARTY_NOTICES` file and in file headers. MIT is compatible with an MIT/Apache-2.0 dual-licensed Rust crate.

---

## 9. Concrete decisions this suggests

1. **Crate split**: `*-floating` (pure positioning, port of @floating-ui/core) · `*-core` (state machines: controllable, transition, list-nav, typeahead, roving, slider math, dismiss/layer logic, geometry: hull/polygon/intent) · `*-egui` (headless parts, LayerStack, FocusScope, AccessKit wiring) · later `*-styled`.
2. **API style**: Base UI over Radix: explicit Positioner/Popup split, a `render`-style closure that receives `(props, state)`, cancellable `ChangeEvent { reason }`, `on_open_change_complete`.
3. **One overlay engine** (tree + dismiss + focus manager + positioning) shared by Popover/Menu/Select/Combobox/Tooltip/Dialog/ContextMenu/NavigationMenu.
4. **Input modality tracking** (keyboard vs pointer vs touch) as a first-class context. Focus-visible, `focusItemOnOpen: auto`, tooltip-on-focus and touch deferral all depend on it.
5. **Testing**: Layer 1 = unit + proptest (+ fuzz for typeahead/list-nav sequences); Layer 2 = egui_kittest with shared conformance suites keyed on AccessKit roles; snapshot both pixels and the AccessKit tree; manual SR passes on NVDA/VoiceOver/TalkBack per release.

Sources (primary): https://github.com/radix-ui/primitives · https://github.com/mui/base-ui · https://base-ui.com/react/handbook/composition · https://base-ui.com/react/overview/releases/v1-0-0 · https://floating-ui.com/docs/computePosition · https://floating-ui.com/docs/useHover · https://floating-ui.com/docs/useListNavigation · https://www.infoq.com/news/2026/02/baseui-v1-accessible · https://mui.com/blog/base-ui-2024-plans/ · https://softwareengineeringdaily.com/2025/11/18/radix-ui-with-chance-strickland/
