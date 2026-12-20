# 04 — The Rust side: what egui + AccessKit give us, and their limits

Research date: 2026-12-21. **Source read locally:** `egui-0.36.2`, `eframe-0.36.2`, `egui-winit-0.36.2`, `accesskit-0.24.1`, `accesskit_winit-0.32.2` from `~/.cargo/registry/src/index.crates.io-*/`. Paths below like `egui/src/context.rs:600` are relative to those crate roots. **Upstream is already at egui 0.38.1** (released 2026-12-14), so I checked the egui CHANGELOG and PRs for what changed after 0.36. Several of those changes matter a lot for accessibility.

---

## 0. Headline findings (read this first)

1. **egui's AccessKit integration is a per-frame, full-tree rebuild.** You get an `accesskit::Node` per `Id` through `Context::accesskit_node_builder(id, |node| …)`. You can set *any* AccessKit property on it (expanded, active_descendant, controls, live, has_popup, orientation, selected, numeric range…). egui itself only fills a small subset. So a headless layer **can express full ARIA-equivalent semantics today, without upstream changes.** What it can't easily do is control tree *structure* (parenting and ordering) beyond `UiBuilder::accessibility_parent` / `Area::accessibility_parent`.
2. **AccessKit is lazy in eframe.** egui builds the tree only after the platform adapter sends `InitialTreeRequested`, which happens when an assistive technology (AT) connects. It stops on `AccessibilityDeactivated`. In tests and custom integrations you must call `ctx.enable_accesskit()`. Code that only writes a11y data inside `accesskit_node_builder` therefore costs nothing when no AT is running. That is a nice property to keep.
3. **Focus is single-slot, per-viewport, with built-in Tab, Shift+Tab, Escape and arrow-key behaviour.** egui moves focus *spatially* on arrow keys by default (`FocusDirection::Up/Down/Left/Right`), and there is no global option to turn that off. The only escape hatch is a per-widget `EventFilter` set through `Memory::set_focus_lock_filter`. Roving focus, focus traps, scopes and `aria-activedescendant` all have to be built by us on top of `request_focus` / `interested_in_focus` / `set_modal_layer` / `consume_key`.
4. **Web (wasm) has no AccessKit output in eframe.** `eframe/src/web/app_runner.rs:394` reads `accesskit_update: _, // not currently implemented`. AccessKit has no released web adapter; its README still lists web as "planned". The only built-in option is `web_screen_reader`, which uses the speech-synthesis API to speak events (`eframe/src/web/screen_reader.rs`) and is not a real screen-reader integration. One third-party crate, **`egui-web-accesskit`** (Spodeian), mirrors the AccessKit tree into a hidden ARIA DOM overlay. It is promising but has no adoption yet (0 stars).
5. **Android a11y is opt-in, fragile and not wired by eframe.** `accesskit_winit` has an Android adapter behind its implicit `accesskit_android` feature, and it only works with **GameActivity** (it reads `mSurfaceView` of `GameActivity`). egui-winit does not forward that feature. Third-party projects report crashes after activation (`IllegalStateException`). On top of that, the Android soft keyboard / IME is weak in winit+egui.
6. **egui breaks APIs every ~2–3 months.** There were 6 minor releases from 0.33 (2025-10) to 0.38 (2026-12). 0.37 alone replaced `WidgetType` with `accesskit::Role`, deprecated `Id::new`, renamed `Ui::id`→`Ui::scope_id`, split `AtomLayout`, and changed popup sizing passes. A library on top of egui must pin `egui = "0.X"` and plan for a release per egui minor.
7. **egui_kittest is a strong test base.** It is Testing-Library-style: query by role, label or value, click by synthesized pointer *or* by AccessKit action, press keys, take snapshots. Since 0.37 it fails tests when an input has no accessible name. What's missing: no real-AT or platform-adapter testing, no focus-order assertion helpers, no "announcement" (live region) capture helpers, and no wasm/Android runners.

**Strategic recommendation:** build against **egui 0.38** rather than 0.36. 0.37 brought most of the a11y improvements (roles from `UiKind`, popups parented under their anchors, `Response::accessible_name`, `Area::role`, `UiBuilder::accessibility_role`, invisible widgets hidden from the tree, TextEdit `SetValue`, the kittest name check). The launcher app can upgrade separately.

---

## 1. egui ↔ AccessKit integration

### 1.1 Lifecycle

- **Opt-in flag.** `Context::enable_accesskit()` / `disable_accesskit()` (`egui/src/context.rs:3701-3708`) set `ContextImpl::is_accesskit_enabled`.
- **Begin pass.** If enabled, `begin_pass` creates an `AccessKitPassState` with a root node `Role::Window`, whose transform is scaled by `pixels_per_point` (`context.rs:520-533`).
- **End pass.** It takes all nodes and emits a **complete** `accesskit::TreeUpdate { nodes, tree: Some(Tree::new(root)), tree_id: TreeId::ROOT, focus }` (`context.rs:2695-2716`). `focus` is `memory.focused()`, or the root if nothing is focused. Every frame sends the *whole* tree, not a diff. The adapters (accesskit_consumer) diff it. That costs CPU proportional to the number of nodes, only while an AT is active.
- **eframe native.** `eframe/src/native/winit_integration.rs:176-203` handles three events:
  - `InitialTreeRequested` → `enable_accesskit()` + `RepaintNow`.
  - `ActionRequested(req)` → `egui_winit.on_accesskit_action_request(req)`, which pushes `egui::Event::AccessKitActionRequest(req)` into `RawInput.events` (`egui-winit/src/lib.rs:793`). Then `RepaintNext`.
  - `AccessibilityDeactivated` → `disable_accesskit()`.
- **Output to the adapter.** `egui-winit/src/lib.rs:1192-1198` calls `accesskit.update_if_active(|| update)`.
- **Forcing it on.** Call `cc.egui_ctx.enable_accesskit()` in the app creator. Tests and kittest do this. The adapter still only consumes updates when active, but the tree gets built, so you can inspect `FullOutput.platform_output.accesskit_update`. That is useful for debug overlays and for our own "a11y inspector".
- **Dependency.** `accesskit` is a **hard** dependency of `egui` 0.36 (`egui/Cargo.toml: [dependencies.accesskit] version = "0.24.1"`). The `accesskit` *feature* on eframe/egui-winit only controls the platform adapter. So our headless crate can depend on `egui` and use `egui::accesskit::*` without feature gymnastics.

### 1.2 Node creation and parenting

`ContextImpl::accesskit_node_builder(id)` (`context.rs:600-634`) looks up or creates the node. On first creation it walks `parent_map` (filled by `register_accesskit_parent`) up to the first ancestor that already has a node, falling back to the root, and `push_child`es the new id. Consequences:

- **Child order is insertion order** (the order widgets are first touched in the frame). There is no API to reorder. For listboxes and menus, document order equals call order, which is usually right.
- **Parenting comes from the `Ui` hierarchy.** `Ui::new`/`new_child` register `unique_id → accessibility_parent | parent.unique_id` (`ui.rs:165,293`). Every widget registers `id → ui.unique_id` (`ui.rs:919`). A `Ui` only gets a node when something calls the builder for it. Otherwise its children attach to the nearest ancestor that has one.
- **Overriding the parent.** `UiBuilder::accessibility_parent(id)` (`ui_builder.rs:193`). Areas use `.accessibility_parent(self.move_response.id)` (`containers/area.rs:619`). Since **0.37 (#8581)**, popups and tooltips hang under their anchor widget via `Popup::anchor_widget` → `Area::accessibility_parent`. Before that they floated at the root. Roles now come from `UiKind`: Pane, Dialog, Menu, Tooltip, ListBox for combo popups. #8612 added `Area::role` and `UiBuilder::accessibility_role` (e.g. `Role::Alert` for toasts). #8607 names Areas, Popups and Uis.
- **Caveat.** `accesskit_node_builder` holds the **Context write lock** while your closure runs (`context.rs:3681`). Don't call back into `ctx` inside it, or you deadlock.

### 1.3 How `WidgetInfo` maps to roles (0.36)

`Response::fill_accesskit_node_from_widget_info` (`egui/src/response.rs:926-995`):

- **Roles:** Label→`Label`, Link→`Link`, TextEdit→`TextInput`, Button/CollapsingHeader/SelectableLabel→`Button`, Image→`Image`, Checkbox→`CheckBox`, RadioButton→`RadioButton`, RadioGroup→`RadioGroup`, ComboBox→`ComboBox`, Slider→`Slider`, DragValue→`SpinButton`, ColorButton→`ColorWell`, Panel→`Pane`, ProgressIndicator→`ProgressIndicator`, Window→`Window`, ResizeHandle→`Splitter`, ScrollBar→`ScrollBar`, Other→`Unknown`.
- **Label text:** `label` → `set_label`, except for `Role::Label`, where it becomes `set_value`.
- **Values:** `current_text_value` → `set_value`. `value: Option<f64>` → `set_numeric_value`.
- **Selected state:** `selected: Some(b)` → **`set_toggled(True/False)`**, and a Checkbox with `None` → `Toggled::Mixed`. Note that egui maps *selected* to *toggled*, which reads as a pressed toggle button rather than `aria-selected`. Our listbox options, tabs and grid cells must call `node.set_selected(true)` themselves.
- **Hint:** `hint_text` → `set_placeholder`.
- **Common fields:** `fill_accesskit_node_common` (`response.rs:908-924`) sets bounds and `disabled`, adds `Action::Focus` if focusable and `Action::Click` if it senses clicks.
- Any focusable widget gets a node automatically, from `Context::create_widget` (`context.rs:1293-1297`).

**In 0.37 (#8555), `WidgetType` was removed and `accesskit::Role` is re-exported as `egui::Role`.** You now write `WidgetInfo::labeled(Role::Tab, enabled, "Settings")`. CollapsingHeader became `Role::DisclosureTriangle`. That removes the coarse mapping layer, so our widgets can declare the exact role.

### 1.4 Setting arbitrary properties (works today)

All of these are plain `accesskit::Node` setters (verified in `accesskit-0.24.1/src/lib.rs`):

| ARIA concept | AccessKit call |
|---|---|
| aria-expanded | `node.set_expanded(bool)` |
| aria-activedescendant | `node.set_active_descendant(id.accesskit_id())` |
| aria-controls | `node.set_controls(vec)` / `push_controlled(id)` (line 1882) |
| aria-owns | `push_owned` (line 1892) |
| aria-labelledby | `push_labelled_by` (egui wraps it: `Response::labelled_by`, `response.rs:1003`) |
| aria-describedby | `push_described_by` |
| aria-live | `set_live(Live::Polite/Assertive)` |
| aria-busy | `set_busy` |
| value / range | `set_numeric_value`, `set_min_numeric_value`, `set_max_numeric_value`, `set_numeric_value_step`, `set_numeric_value_jump` |
| aria-selected | `set_selected(bool)` |
| aria-checked / pressed | `set_toggled(Toggled::{True,False,Mixed})` |
| aria-orientation | `set_orientation(Orientation::{Horizontal,Vertical})` |
| aria-haspopup | `set_has_popup(HasPopup::{Menu,Listbox,Tree,Grid,Dialog})` |
| aria-modal | `set_modal()` |
| aria-hidden | `set_hidden()` |
| aria-posinset / setsize | `set_position_in_set`, `set_size_of_set` |
| aria-level | `set_level` |
| readonly / required / invalid | `set_read_only`, `set_required`, `set_invalid(Invalid::True)` |
| aria-errormessage | `set_error_message` |
| keyshortcuts | `set_keyboard_shortcut` |
| roledescription | `set_role_description` |
| accesskey | `set_access_key` |
| other | `set_description`, `set_tooltip`, `set_row_index`/`set_column_count` for grids |

Pattern for our headless layer:

```rust
let resp = ui.interact(rect, id, Sense::click());           // or allocate_rect
resp.widget_info(|| WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), label));
ui.ctx().accesskit_node_builder(resp.id, |n| {
    n.set_expanded(open);
    n.set_has_popup(HasPopup::Listbox);
    n.set_controls(vec![listbox_id.accesskit_id()]);
    if let Some(a) = active { n.set_active_descendant(a.accesskit_id()); }
});
```

**Order matters.** `widget_info` calls `fill_accesskit_node_from_widget_info`, which overwrites role, label and toggled. Write custom properties *after* `widget_info`. There is a TODO in `context.rs:1293` saying some info is written twice.

**Nodes for non-widgets.** For option rows that are *not* focusable (the active-descendant pattern), call `accesskit_node_builder(option_id, …)` with an explicit role, label, bounds and `selected`, and register the parent with `UiBuilder::accessibility_parent(listbox_id)` around their `Ui`. `register_accesskit_parent` is `pub(crate)`, so parenting has to go through `Ui`/`UiBuilder`.

### 1.5 Action requests → egui

- **Click.** `context.rs:1476-1481`: if enabled, sensing clicks, and `has_accesskit_action_request(id, Action::Click)`, it sets `FAKE_PRIMARY_CLICKED`. `Response::clicked()` returns true. `clicked_by(Primary)` does **not** (`response.rs:184-199`). So always use `clicked()` for activation. That is also what makes Space/Enter work.
- **Focus.** `Memory` `Focus::begin_pass` records `id_requested_by_accesskit` (`memory/mod.rs:611-619`). It is applied when that id next calls `interested_in_focus` (`memory/mod.rs:647-652`). A widget that is not rendered that frame cannot receive AT focus.
- **ScrollIntoView / ScrollUp / Down / Left / Right.** Handled generically in `create_widget` (`context.rs:1305-1340`), with a hard-coded 100 pt scroll and a TODO about scroll units.
- **Increment / Decrement / SetValue.** Handled only by `Slider` (`widgets/slider.rs:715-760`) and `DragValue` (`drag_value.rs:519-530`) through `input.num_accesskit_action_requests` / `accesskit_action_requests`. Since 0.37 TextEdit handles `SetValue` and `ReplaceSelectedText` (#8701). `SetTextSelection` is handled by text selection (`text_selection/cursor_range.rs:188`).
- **Expand, Collapse, ShowContextMenu, Blur, ShowTooltip, HideTooltip, SetScrollOffset, CustomAction** are *not* handled generically. Our components must read them with `ui.input(|i| i.accesskit_action_requests(id, Action::Expand))` (`input_state/mod.rs:861-902`) and advertise them with `node.add_action(Action::Expand)`.
- **Matching rule.** Requests are matched by `target_node == id.accesskit_id()` and `target_tree == TreeId::ROOT`.

### 1.6 Known gaps and issues

- **Full tree every frame** (no incremental updates). Reported slowness with Orca on Linux (codeberg cheese-paper #321). Watch node counts in virtualized lists.
- **No text runs for Labels in 0.36**, beyond what `text_selection/accesskit_text.rs` creates for selectable text. Rich and hyper text are unsupported in the adapters themselves (AccessKit README: "don't yet support rich text or hypertext").
- **selected→toggled conflation** (§1.3).
- **No live-region helper.** You have to keep a persistent hidden node with `set_live` and change its value. egui has no "announce" API. The web `screen_reader` feature speaks `events_description()`, which is a different mechanism.
- **Invisible / sizing-pass widgets** leaked into the tree until 0.37 (#8621, "Hide invisible widgets from accessibility").
- **Hit-testing for AT** (e.g. touch exploration) relies on bounds only.

**Implications for our library**
- Own the semantics layer: our headless components must always write role and states explicitly through `accesskit_node_builder`, after `widget_info`.
- Provide an `A11y` builder (`.expanded()`, `.controls()`, `.active_descendant()`, `.live()`, …) that is a no-op when accesskit is off. That works for free, because the builder returns `None`.
- Provide an `announce(ctx, msg, politeness)` utility that uses a persistent live-region node.
- Handle Expand, Collapse, Increment, Decrement, SetValue and ShowContextMenu actions in each component's input adapter, and feed them into the core state machine as events, the same as keyboard events.

**Upstream PR candidates**
- A public `Context::register_accesskit_parent` / `Response::accessibility_parent`, or a node-ordering API.
- A `Response::accesskit(|node| …)` convenience that runs after `widget_info`, with a guaranteed write order.
- Generic handling of `Expand`/`Collapse`, or at least documented patterns for it.
- A live-region / announce API.
- Incremental tree updates, or skipping unchanged nodes.
- Scroll units for `ScrollUp`/`ScrollDown`.

---

## 2. Focus model

**Data.** `Memory.focus: ViewportIdMap<Focus>` (`memory/mod.rs:109`), so focus is **per viewport**. `Focus` holds:
- `focused_widget: Option<FocusWidget{id, filter: EventFilter}>`
- `id_previous_frame`, `id_next_frame`
- `give_to_next`, `last_interested`, `focus_direction`
- `top_modal_layer` (+ `_current_frame`)
- `focus_widgets_cache: IdMap<Rect>`

(`memory/mod.rs:520-545`)

**Begin pass** (`memory/mod.rs:567-620`). For each key event *not* matched by the focused widget's `EventFilter`:
- Arrow keys without modifiers → `FocusDirection::Up/Right/Down/Left`.
- Tab → `Next`; Shift+Tab → `Previous`.
- **Escape → clears focus entirely** (`focused_widget = None`).

**Tab order is call order.** `Focus::interested_in_focus` (`memory/mod.rs:647-690`) runs once per focusable widget in the order widgets are laid out. With `Next` set, it hands focus to the *next caller* through `give_to_next`. With `Previous`, it hands focus to `last_interested`, delayed one frame through `id_next_frame`. There is no tabindex. To reorder you must change call order, or intercept Tab yourself.

**Arrow keys use a spatial search.** `find_widget_in_direction` (`memory/mod.rs:703+`) runs at `end_pass` and picks the nearest focusable rect in the cone of the direction. It is global across the viewport and not scoped to a container ("There is a lot of room for improvement here"). This is the opposite of APG roving-tabindex semantics. Inside a radio group or tablist you **must** set `EventFilter { horizontal_arrows: true, vertical_arrows: true, .. }` on the focused item. If you don't, egui will also move focus spatially while you handle the arrows.

**Lock filter.** `Memory::set_focus_lock_filter(id, EventFilter{tab, horizontal_arrows, vertical_arrows, escape})` (`memory/mod.rs:903-911`, `data/input/event_filter.rs`) only applies if the widget **had focus last frame and has it now**, so it has to be set *every frame* while focused. TextEdit does this.

**Dead-man's switch.** If the focused id isn't seen in a frame and focus wasn't just gained, focus is dropped (`end_pass`, `memory/mod.rs:640-648`). Unmounting the focused element therefore loses focus with **no restore**. Our layer must implement "return focus to trigger" for popovers, dialogs and menus.

**Modal.** `Memory::set_modal_layer(layer)` (`memory/mod.rs:981`) restricts `interested_in_focus` and interaction to that layer and above, taking effect from the previous frame's value (`is_above_modal_layer`, `allows_interaction`). `Modal::show` uses it (`containers/modal.rs:85`). It acts as an **interaction and focus barrier, not a focus trap**. Tab still walks the modal's widgets and then falls off to "nothing focused" before wrapping, because `give_to_next` waits for the next caller.

**Other APIs**
- `Response::request_focus`, `surrender_focus`, `has_focus`, `gained_focus`, `lost_focus`.
- `Memory::move_focus(FocusDirection)`, `interested_in_focus(id, layer)` (pre-register), `focused()`, `had_focus_last_frame`.
- `ctx.memory(|m| m.focused())`.
- 0.38 adds `focused_via` (#8878), which tells which `FocusDirection` gave focus. That gives us a `:focus-visible` heuristic without our own tracking.
- 0.38 also stops interrupting IME when an already-focused widget re-requests focus (#8885).

**Building our primitives**

- **Roving tabindex (toolbar, radio group, tabs).** Only the active item registers interest (`Sense::focusable_noninteractive` or click), so the others use `Sense::hover()`/`click` without focusability. Note that `Sense::click()` implies focusable, so we need `Sense::CLICK` without `FOCUSABLE`, which egui ≥0.30 supports via bitflags. The focused item sets the arrow `EventFilter` and on arrow keys calls `request_focus` on the sibling. Home/End/typeahead come from the core state machine.
- **Active descendant (combobox, listbox with input focus).** Keep focus on the input, filter vertical arrows, `consume_key` ArrowUp/Down/Home/End/Enter. The core holds `highlighted`. Write `set_active_descendant` and make option nodes non-focusable but present in the tree. The AT never moves real focus to an option. If it sends `Action::Focus` to an option, map that to "highlight".
- **Focus trap / scope.** Keep a list of focusable ids registered in the scope this frame, with order and rect. Filter `tab` on whatever is focused inside the scope. On Tab or Shift+Tab compute next/prev with wrap and `request_focus`. Combine with `set_modal_layer` to block the rest. Restore focus to the stored trigger id on close. The one-frame lag (`set_modal_layer` uses last frame's value) means the first frame of a newly opened dialog isn't modal. Request focus into the dialog on open and accept that frame.
- **Escape handling.** egui *clears focus* on Escape unless `EventFilter.escape` is set. Popups close on `key_pressed(Escape)` *without consuming it* (`containers/popup.rs:625`), whereas `Modal` consumes it (`modal.rs:156`). Our dismissable layer should `consume_key(NONE, Escape)` in **top-most-first** order. egui runs UI in call order, so the dismissable-layer stack has to be stored in `ctx.data` and resolved one frame late, or the outer layers have to check "am I top-most" from the stack.

**Known issues to watch.** Spatial arrow focus surprises users in lists. Tab can land on "nothing" at the end of the cycle. Focus is lost when a widget disappears. Menu keyboard navigation was improved in 0.37 (#8548), and `menu_focus.rs` tests exist.

**Implications for our library**
- We need our own `FocusScope`/`FocusManager` in `ctx.data`, keyed by scope Id. It records registration order and rects per frame and implements trap, loop, restore and roving.
- Always set the lock filter on focused composite widgets.
- Decide in the core spec that Tab order follows call order (document this).

**Upstream PR candidates**
- An `Options` flag to disable spatial arrow-key focus globally.
- Persistent focus-lock filter (not per-frame).
- Focus scopes and trap in core.
- Focus restore on unmount.
- `tab_index`-like ordering.
- A way to consume Escape before egui's focus clearing.

---

## 3. Input

**Events** (`egui/src/data/input/event.rs:17-181`):
- Copy, Cut, Paste, Text, Key{key, physical_key, pressed, repeat, modifiers}, ModifiersChanged
- PointerMoved, MouseMoved, PointerButton{pos, button, pressed, modifiers}, PointerGone
- Zoom, Rotate, Ime(ImeEvent), Touch{device_id, id, phase, pos, force}, MouseWheel{unit, delta, modifiers}
- WindowFocused, AccessKitActionRequest, Screenshot

**There is no pen/stylus event type** with tilt or pressure, apart from touch `force`. Touch is also converted to pointer events (primary-touch emulation). `PointerType` (mouse vs touch vs pen, as in React Aria's `usePress`) is not exposed per event. `InputState::any_touches()` / `multi_touch()` are the closest.

**Press vs click** (`response.rs`):
- `clicked()` = pointer click, **or** AccessKit Click, **or** Space/Enter while focused (`FAKE_PRIMARY_CLICKED`, `context.rs:1466-1481`). Space fires on *press* (key_pressed), unlike browsers, where Space fires on keyup and Enter on keydown.
- `clicked_by(btn)` = pointer only.
- `is_pointer_button_down_on()` = pressed state from the press frame onwards, with no click-vs-drag window. This is our "pressed" visual state.
- `drag_started` / `dragged` / `drag_stopped`, with a click-vs-drag threshold and delay.
- `long_touched()` for touch press-and-hold.
- `secondary_clicked()` includes long-touch.
- `double_clicked` / `triple_clicked`, `clicked_elsewhere()` (used for outside-click dismissal).

Gaps compared with React Aria `usePress`: no press-cancel-on-scroll for touch, no `onPressUp` outside the target, no pointer type, and Space-on-press. The core machine should own press semantics and treat egui as a raw event source (`is_pointer_button_down_on` + `contains_pointer` + `clicked`).

**Keyboard consumption.** `InputState::consume_key(mods, key)` and `consume_shortcut` remove the event so later code in the same frame doesn't see it (`input_state/mod.rs:691-745`). `key_pressed` does not consume. Consumption is order-dependent: whoever runs first wins. Parents run before children for code before the children's closure, after for code after it. Focus navigation (§2) reads the raw events at *begin_pass*, before any widget, so consuming Tab or arrows in a widget does **not** stop egui's focus move. Only `EventFilter` does. `filtered_events(&EventFilter)` exists (`:905`).

**IME.** `ImeEvent::{Enabled, Preedit, Commit, Disabled}`. 0.34 brought "Much improved IME" (#7967). 0.35 delegated IME interruption to integrations. `Memory::owns_ime_events`, `interrupt_ime`. Widgets set `PlatformOutput.ime = Some(IMEOutput{rect, cursor_rect, purpose})` to ask the platform for IME. Custom text inputs need to replicate what `TextEdit` does. Strong advice: wrap `TextEdit` and don't reimplement text input.

**Screen-reader "virtual clicks".** These arrive as `Event::AccessKitActionRequest{action: Click}` → `clicked()`. There is no pointer position, so `interact_pointer_pos()` is `None`. Code that reads the pointer position on click (e.g. positioning a context menu) must fall back to the widget rect. A Focus action goes through §1.5. On Windows, Narrator and NVDA in browse mode may also synthesize *real* mouse clicks at the bounds centre, so bounds must be correct (Areas apply `to_global` transforms. Check that scaled `Scene` content reports correct bounds).

**Implications for our library**
- Define an `InputEvent` enum in the core: PressStart, PressEnd, Press(pointer_type), Key, A11yAction, FocusIn, FocusOut. The egui adapter translates `Response` flags and `InputState` into it.
- Decide whether to emulate browser Space-on-keyup. Recommendation: match APG/browser behaviour (Space activates on release, Enter on press) in our own key handling. That means suppressing egui's fake click: sense click but drive activation from our own key logic, or filter.

**Upstream PR candidates**
- Expose pointer type (mouse/touch/pen) on pointer events.
- Pen events.
- Configurable Space-on-release.

---

## 4. Layering and popups

**Order and LayerId.** `Order::{Background, Middle, Foreground, Tooltip, Debug}`. `LayerId{order, id}`. Areas within an order are z-sorted by `move_to_top`. `Areas::set_sublayer(parent, child)` (`memory/mod.rs:1313`) keeps a child directly above its parent: nested popups, sub-menus. Use `ctx.layer_id_at(pos)` for hit testing.

**Popup API (0.32+)** (`containers/popup.rs`). `Popup::new(id, ctx, anchor, layer_id)`, `from_response`, `from_toggle_button_response`, `menu`, `context_menu`. Builder:
- `kind(PopupKind::{Popup, Tooltip, Menu})`
- `align(RectAlign)` + `align_alternatives` (flip logic in `get_best_align`)
- `gap`, `width`
- `open` / `open_memory(SetOpenCommand)` / `open_bool(&mut bool)`
- `close_behavior(CloseOnClick | CloseOnClickOutside | IgnoreClicks)`
- `at_pointer`, `at_pointer_fixed`, `at_position`
- `frame`, `style`, `sense`, `layout`

Static helpers: `is_id_open`, `open_id`, `toggle_id`, `close_all`, `close_id`. **Only one memory-managed popup per viewport** (`Memory.popups: ViewportIdMap<OpenPopup>`), so nested menus go through `MenuState`. `Popup::show` closes on any Escape `key_pressed`. `Tooltip` lives in `containers/tooltip.rs`. 0.37 added `CompletionPopup` (#8529) and "explicit popup sizing passes" (#8407).

**`PopupAnchor`** is `ParentRect(Rect)`, `Pointer`, `PointerFixed` or `Position(Pos2)`. There is no virtual-element or collision padding API like Floating UI. Flip is limited to the `RectAlign` alternatives. There is no shift or size middleware, no arrow positioning and no `max-height = available space`. The constrain rect is the viewport content rect.

**One-frame-late sizing.** `Area::show` (`containers/area.rs:440-470,600-690`): if there is no stored state, or `sizing_pass(true)`, it runs an **invisible sizing pass** (`ui_builder.sizing_pass().invisible()`, `interactable = false`), stores `content_ui.min_size()`, and calls `ctx.request_repaint()`. The popup becomes visible in the *next frame* at the right position. `Popup::show` forces a sizing pass on the frame it opens (`popup.rs:587`, `sizing_pass(!was_open_last_frame)`). So every popup opens **one frame late** and is not interactable on its first frame. A11y nodes from the sizing pass were leaking until #8621.
- `Context::request_discard(reason)` (`context.rs:1992`) re-runs the whole pass instantly, up to `Options::max_passes` (default 2). `Grid` uses it. Popups don't, but we could for a flicker-free open (cost: a second UI pass).
- Content whose size changes (filtered list) keeps the old size until next frame. `CompletionPopup` fixed resizing in 0.38 (#8932).

**Multi-viewport.** Each viewport has its own focus, popups and accesskit tree (each window has its own `accesskit_winit::Adapter`). Popups are clipped to their window (`ui.set_clip_rect(self.constrain_rect)`, `area.rs:628`). Native child-window popups aren't used for menus, and multi-viewport is unsupported on web and Android.

**Atoms (0.32+).** `atomics/`: `Atom`, `AtomKind` (Text, Image, Custom, plus `Paint` in 0.37), `AtomLayout`, `IntoAtoms`. Button, Checkbox, ComboBox (0.37) and CollapsingHeader (0.38) are built from atoms. 0.37 split `AtomLayout` into `WidgetAtom`/`ContainerAtom` (#8222) and added `AtomLayoutStyle` (#8465). Atoms are a *content-layout* abstraction (icon + text + shortcut), which is useful for the styled layer later. They are **still churning**, so the headless core should not expose atom types in public APIs yet.

**Implications for our library**
- Implement our own `Positioner`, a pure function (anchor rect, content size, viewport, side, align, offset, flip, shift, collision padding, arrow), as a Floating-UI port in the core. Use egui `Area` only as a "layer host" with `fixed_pos`, `order`, `sublayer`.
- Handle the sizing frame: either `request_discard` on open, or render invisible with `interactable(false)` and keep a11y nodes out until the size is known.
- Build our own DismissableLayer stack (Escape, outside press, focus outside) in `ctx.data`.

**Upstream PR candidates**
- Positioning middleware hooks (shift, size, arrow).
- `Popup` multi-instance memory.
- Escape consumption.
- A "sizing pass via request_discard" option.

---

## 5. Ids and state

- `Id` is a 64-bit hash. Ui ids derive from parent id + salt (`ui.make_persistent_id`, `ui.id().with(...)`). `Id::accesskit_id()` maps it to an `accesskit::NodeId`.
- **0.37 changes:** `Id::new`, `From<&str> for Id` and `AsId` are deprecated or removed. Use `Id::unique` (#8534) and `IdSalt` for local salts. `Ui::id` was renamed `Ui::scope_id` (#8542), which is stable across frames but not unique among siblings. `Ui::unique_id` is globally unique but positional, so don't store state under it.
- **State storage:** `ctx.data_mut(|d| d.get_temp_mut_or_default::<T>(id))`, `insert_temp`, `get_temp`, `remove`, and `insert_persisted` / `get_persisted` (needs `serde` + eframe `persistence`). `IdTypeMap` is keyed by `(Id, TypeId)`, so two components may share an `Id` with different state types. Temp data is never garbage-collected automatically unless removed. `Memory.caches` exists for frame caches.
- **Clashes:** `check_for_id_clash` only runs in debug builds (`context.rs:1280`) and paints a red warning on screen. In 0.37 nested `AtomLayout`s got unique ids (#8556).

**Implications for our library**
- Every component takes `id_salt: impl Into<IdSalt>` and derives sub-ids (`trigger`, `content`, `item(i)`, `live_region`) deterministically with `Id::with`.
- Collections keep item ids keyed by *user key*, not by index, so focus and highlight survive reordering.
- Keep state in one `ComponentState` struct per root id via `data_mut` temp storage. Remove it on unmount by keeping a "seen this frame" set and GC'ing unseen ones in `end_pass` (plugin, §6).
- Use `egui::Plugin` (0.33+, exists in 0.36: `egui/src/plugin.rs`) for frame-level work: focus-scope resolution, dismiss-stack, live-region flush. That is the official hook. egui-web-accesskit uses it too.

---

## 6. Testing with egui_kittest

**Harness (0.38.1).**
- Constructors: `Harness::new_ui(|ui|…)`, `new_ui_state(app, state)`, `new_eframe`, `builder()` (size, ppp, max_steps, `with_accessibility_check(false)`).
- Stepping: `step()`, `run()` (until settled; panics after max steps), `try_run()`, `run_steps(n)`, `try_run_realtime()`.
- Keys: `key_press`, `key_down`, `key_up`, `key_press_modifiers`, `key_combination(_modifiers)`.
- Pointer and raw: `event(Event)`, `hover_at`, `drag_at`, `drop_at`, `remove_cursor`.
- Context: `input_mut()`, `output()` (the full `FullOutput`, including `accesskit_update` and `events`), `state`/`state_mut`, `ctx`.
- A11y: `root()`, `check_accessibility()`, `unnamed_widgets()`.
- Rendering: `snapshot(name)` / `try_snapshot` / `snapshot_options` (features `snapshot` + `wgpu`), `mask(rect)`, recording to MP4 (`recording` feature, ffmpeg).

Source: https://docs.rs/egui_kittest/latest/egui_kittest/struct.Harness.html.

**Queries.** The `kittest::Queryable` trait (kittest 0.5, built on `accesskit_consumer`) offers `get_/query_` × `_all_` × `by_label`, `by_label_contains`, `by_role`, `by_role_and_label`, `by_value`, plus generic `by(|node| …)` predicates and the `By` filter. `get_*` panics on zero or multiple matches (https://docs.rs/kittest/latest/kittest/trait.Queryable.html).

**Node actions** (https://docs.rs/egui_kittest/latest/egui_kittest/struct.Node.html):
- Pointer: `click` (synthesized pointer at the centre), `click_secondary`, `click_modifiers`, `hover`.
- AccessKit: `click_accesskit`, `increment_accesskit`, `decrement_accesskit`, `set_value_accesskit`, `set_text_value_accesskit`, `replace_selected_text_accesskit`.
- Other: `focus`, `type_text`, `scroll_to_me`, `scroll_*`, `rect`, `value`, `is_focused`.
- Read any property via `accesskit_node()` (`toggled()`, `is_expanded()`, `active_descendant()`, …).

**Real tests in egui to learn from** (`crates/egui_kittest/tests/`): `accesskit.rs`, `accessibility_check.rs`, `menu.rs`, `menu_focus.rs`, `popup.rs`, `multipass.rs`, `discard_invisible_accessibility.rs`, `regression_tests.rs`.
- `menu_focus.rs` checks table-driven arrow navigation: `("Menu", Key::ArrowDown, "First item")`, skipping disabled items and wrapping. It also covers submenu open/close on arrows, Enter, and "stationary pointer doesn't close keyboard-opened submenu".
- `accesskit.rs` uses three styles: raw `TreeUpdate` inspection, parent/child structure (skipping the first sizing frame), and harness queries plus AccessKit actions (`resizable_panel_can_be_resized_via_accesskit_actions`, `text_edit_value_can_be_set_via_accesskit_without_focus`, `combo_box_popup_is_a_list_box`, `tooltip_hangs_under_its_widget`).
- Also see `crates/egui_demo_lib` tests and `tests/` with snapshot images.

**What's missing**
- No real-AT tests. The adapters' mapping (UIA/NSAccessibility/AT-SPI) is not exercised. `accesskit_consumer` is what kittest reads, and it is the same layer the adapters use, which gives decent but not complete confidence.
- No helpers for focus-order assertions ("tab sequence equals [...]"), for live-region announcements, or for touch gestures (`Event::Touch` has to be sent by hand) and pointer types.
- Snapshot tests need wgpu, and on CI that usually means lavapipe/llvmpipe or a software adapter. Thresholds are per-OS in `kittest.toml`.
- No wasm or Android harness. Tests run on the host only.
- Time-based behaviour (tooltip delays, typeahead timeout) needs `input_mut().time` manipulation or `try_run_realtime`.

**Implications for our library**
- Write the core state machines with plain `#[test]` + property tests (proptest), independent of egui.
- Build a thin `testkit` crate on top of kittest: `assert_tab_order`, `press_sequence`, `assert_announced`, `with_time(t)`, touch helpers, and a "conformance" macro that runs each APG/React-Aria scenario against the harness.
- Use `get_by_role_and_label` everywhere. It doubles as an a11y check.
- Keep snapshot tests to the styled layer only, since the headless layer draws nothing.
- Add a manual/CI-optional layer with platform tools: Accessibility Insights / `inspect.exe` (UIA tree), Accerciser (AT-SPI), and Xcode Accessibility Inspector, using AccessKit's `platforms/*/examples` as reference.

**Upstream / kittest PR candidates**
- Focus-order helper.
- Tab-sequence query.
- `Node::press_key` while focused.
- Touch helpers.
- An "announcements" capture.

---

## 7. AccessKit platform adapters (honest status, Dec 2026)

From the AccessKit README (https://github.com/AccessKit/accesskit): "currently available" adapters are **Android** (Java accessibility API), **iOS** (UIAccessibility), **macOS** (NSAccessibility), **Unix** (AT-SPI over zbus) and **Windows** (UI Automation). **Web is planned** ("for applications that render their own UI elements to a canvas"), with no date. The adapters are "at rough feature parity" but "don't yet support all types of UI elements or all of the properties in the schema" and "don't yet support rich text or hypertext". Recent releases (https://github.com/AccessKit/accesskit/releases, 2026-12-06): accesskit_winit 0.34.3, windows 0.35.3 (0.35.2 stopped disclosing password content), unix 0.24.2, macos 0.27.3, **ios 0.3.0** (text input, focusable containers' children exposed), **android 0.10.0** (jni 0.22, breaking), and a new `accesskit_xplat` (winit-free adapter wrapper, 2026-01).

| Platform | egui/eframe path | Status for us |
|---|---|---|
| Windows (UIA) | `accesskit_winit` → `accesskit_windows`, on by default in eframe | **Good.** Narrator and NVDA work. Most mature. |
| macOS | `accesskit_macos` | **Good.** VoiceOver. |
| Linux | `accesskit_unix` (AT-SPI, async-io default) | **Works** with Orca. Performance complaints. Needs a D-Bus session. |
| Android | `accesskit_android` via `accesskit_winit` feature `accesskit_android` (`accesskit_winit-0.32.2/src/platform_impl/mod.rs:30`) | **Not on by default.** egui-winit doesn't enable the feature (`egui-winit/Cargo.toml: accesskit = ["dep:accesskit_winit"]`). Our app must add `accesskit_winit = { features = ["accesskit_android"] }` so the feature unifies. Hard-requires **GameActivity** (`platform_impl/android.rs` reads `mSurfaceView: GameActivity$InputEnabledSurfaceView`). Reported crash after activation in the wild (eframe 0.33.3 / accesskit_android 0.4.2: `IllegalStateException`, https://github.com/Fandhe-AI/fandhe-multi-platform/issues/2). Treat as **experimental**. |
| iOS | `accesskit_ios` 0.3 | Adapter exists, but eframe doesn't officially target iOS (0.38 has an iOS entry #8840, so it's moving). Out of scope initially. |
| Web (wasm) | eframe web ignores `accesskit_update` (`eframe/src/web/app_runner.rs:394`) and never calls `enable_accesskit`. Optional `web_screen_reader` feature speaks `events_description()` through `speechSynthesis` (`eframe/src/web/screen_reader.rs`) | **Effectively inaccessible.** The canvas is opaque to screen readers. The only DOM is the hidden text agent (`eframe/src/web/text_agent.rs`) for IME and keyboard. |

**Web options**
1. **`egui-web-accesskit`** (https://github.com/Spodeian/egui-web-accesskit) is an `egui::Plugin`. It enables accesskit, mounts a `role="application"` overlay div over the canvas, diffs `TreeUpdate`s into ARIA DOM nodes (positioned with fixed coordinates + one CSS transform), and translates DOM events (click, Enter/Space, Escape, text input, selection, PageUp/Down) back into `RawInput`. It does modal `inert` trapping, focus sync and restore, a lazy activation toggle, and password masking. It covers a broad role set: buttons, checkbox, switch, radio, tabs, menus, combobox + listbox, grid, tree, slider, spinbutton, textbox, dialog, alert, headings, lists, plus aria-required/invalid/describedby/posinset. Branches exist for egui 0.35–0.38. Playwright-tested on Chromium, Firefox and WebKit. Weaknesses: 0 stars, no adoption, manual NVDA/VoiceOver checks only, `pointer-events:none` (no iOS touch exploration via hit-test).
2. A fork's issue (https://github.com/TheDancingDeveloper-org/fluent2-egui/issues/108) surveys the same gap and confirms there is no released AccessKit web adapter.
3. Write our own **AccessKit→DOM adapter** as a crate in our workspace (`*-web-a11y`), using egui-web-accesskit as a reference or contributing to it. This is the one area where our library could add real value to the ecosystem. Long-term it should become (or align with) AccessKit's official web adapter, so talk to AccessKit maintainers (mwcampbell, DataTriny) early.

**Implications for our library**
- Our a11y contract is "correct AccessKit tree". Platform coverage then follows AccessKit. For web we ship or depend on a DOM-mirror plugin and test it with Playwright + axe-core against the mirrored DOM. That is the one place we *can* run axe and real browser a11y-tree assertions.
- Android: document the GameActivity + feature requirement, provide a sample app, and test with TalkBack manually. Mark Android a11y "experimental" in the support matrix.

---

## 8. egui on Android

- eframe Android support landed in PR #5318 (https://github.com/emilk/egui/pull/5318), described as experimental. It builds on winit 0.30 `android-activity`. Features: `eframe/android-game-activity` or `android-native-activity` (`eframe/Cargo.toml:58-59`). For accessibility you must pick **game-activity** (§7).
- Rendering: glow (GLES) or wgpu. Suspend and resume destroy the surface. eframe handles this, but app state must survive. The old black-screen issue is #1951.
- **Soft keyboard / IME is the weakest point.** egui sets `window.set_ime_allowed(true)` when a TextEdit is focused (`egui-winit/src/lib.rs:1152`). On Android, winit's IME / soft-input support is limited. Community crates `egui_keyboard` and `egui_virtual_keyboard` exist precisely because "support for native Android keyboards is not yet implemented in Winit/Egui stack" (docs.rs/egui_keyboard). Expect to call `InputMethodManager.showSoftInput` through JNI yourself, and to handle IME insets (`safe_area.rs` in egui-winit 0.36 handles safe areas).
- **Touch.** egui converts touch to pointer and multi-touch for zoom and rotate. `long_touched` exists. Default `Style::interaction` sizes are desktop-small, so the styled layer must enlarge hit targets (≥48dp). Scrolling by touch drag inside ScrollAreas works, but "press" vs "scroll" disambiguation is basic.
- **TalkBack quirks.** TalkBack uses explore-by-touch, which needs accurate bounds plus the adapter's hit-testing, and double-tap-to-activate, which arrives as AccessKit `Click`. Text input under TalkBack depends on the adapter, plus IME issues. There is no field data for egui+TalkBack beyond the crash reports above.

**Implications for our library:** keep the core platform-agnostic (no `cfg(android)`). Expose `pointer_type`-aware press logic and bigger target guidance. Run an Android smoke test manually per release.

---

## 9. Release cadence and breaking-change history

Releases (CHANGELOG, https://github.com/emilk/egui/blob/main/CHANGELOG.md): 0.29.0 (2024-09-26), 0.30 (2024-12-16), 0.31 (2025-02-04), 0.32 (2025-07-10), 0.33 (2025-10-09), 0.34 (2026-03-26), 0.35 (2026-06-25), 0.36 (2026-08-05), 0.37 (2026-10-15), 0.38 (2026-12-01), 0.38.1 (2026-12-14). That is about **5 breaking minors a year**, with patch releases in between.

API churn that touches our layer:

- **0.29:** `Sense`/`Response` rework, multipass (`request_discard`) introduced.
- **0.30–0.31:** `Sense` became bitflags (FOCUSABLE split), `UiBuilder` everywhere, `Scene`.
- **0.32:** new `Popup`/`Tooltip` API (old `popup_*` fns deprecated), **Atoms**, `Plugin` work, `MenuBar` rework.
- **0.33:** `egui::Plugin` trait, kittest snapshot changes.
- **0.34:** IME overhaul.
- **0.35:** IME interruption delegated.
- **0.37:** `WidgetType`→`Role` (#8555), `Id::new` deprecated (#8534), `AsId` removed, `Ui::id`→`scope_id` (#8542), `AtomLayout` split (#8222), `ComboBox` takes atoms, `Panel` constructors take `impl AsIdSalt`, popup a11y tree rework (#8581), explicit popup sizing passes (#8407), "popups no longer close on mouse release" (#7624), kittest a11y check on by default (#8589).
- **0.38:** `CollapsingHeader` atoms, `focused_via` (#8878), `CompletionPopup` fixes.

**Implications**
- Pin `egui = "0.38"` exactly at the minor level and release our crate in lockstep (`ourlib 0.38.x` ↔ egui 0.38, like egui-web-accesskit and most egui-ecosystem crates).
- Keep the egui-touching surface thin: one `adapter` module per concern (input, focus, a11y, layer). The core crates (`*-core`) have **zero** egui dependency, so they never break on egui bumps.
- Avoid depending on churny APIs (Atoms, `Popup` internals, `MenuState`). Use `Area`, `Response`, `InputState`, `Memory` focus and `accesskit_node_builder`, which have been the most stable.
- Track egui `main` in CI (a nightly job against git main) to catch breaks early, and upstream fixes.

---

## 10. Other Rust toolkits: lessons

- **Masonry / Xilem (Linebender).** Masonry's `Widget` trait has `accessibility_role()` and `accessibility(&mut AccessCtx, &mut Node)` methods. It builds AccessKit nodes in a dedicated **accessibility pass**, with incremental updates that only rebuild widgets flagged `request_accessibility_update`. It retains a widget tree, so the tree is stable and parenting is structural. It has a `TestHarness` with snapshot tests and AccessKit-driven actions. Lesson: an explicit a11y pass with dirty-tracking beats full rebuilds. We can mimic it in our layer by caching node contents per id and only re-setting them when state changes, though egui still emits the full tree. Masonry is also the best reference for focus handling in Rust (`FocusChain` computed from tree order, with `accepts_focus` per widget). Source: https://github.com/linebender/xilem/tree/main/masonry (`src/passes/accessibility.rs`, `src/testing/harness.rs`). The Linebender AccessKit authors are the AccessKit maintainers.
- **Slint.** A declarative `accessible-role` + `accessible-label` / `-value` / `-checked` / `-expanded` / `-item-selected` / `-item-index` / `-item-count` … properties on elements. `accessible-role` must be set first (https://docs.slint.dev/latest/docs/slint/reference/common/). It has an AccessKit backend via `i-slint-backend-winit/accesskit.rs` (full item tree mapped), and earlier a Qt accessibility path. Lesson: a **property-bag API** for a11y is easy to teach. Mirror it in our `A11y` builder. Slint's `testing` crate also queries by accessible role and label (https://testing.slint.dev).
- **iced.** Upstream still has no merged AccessKit integration (long-running issue iced-rs/iced#552). Forks (`toddy-iced`, Plushie's `0.14.0-a11y-accesskit` branch) carry it. Lesson: retrofitting a11y into an existing widget API is slow. Designing it into the core contract from day one, as we plan, is the right call.
- **GPUI (Zed).** Added AccessKit (macOS NSAccessibility first, then AT-SPI and UIA). Its *web platform does not use AccessKit*. Forks (`open-gpui`, `rgpui`) carry `window/a11y.rs`. Lesson: even large retained toolkits treat web a11y as separate.
- **Floem / Vizia / KAS.** Vizia and KAS have AccessKit integrations. KAS's `Role` enum includes `None` (presentational, children kept) as distinct from `Unknown`. That is a good model for our "presentation" role.
- **Azul** maps its DOM to AccessKit (`azul-core/src/a11y.rs`). It is the reverse of what a web adapter needs, but useful as a property-mapping reference.
- **egui ecosystem.** `egui_extras` (TableBuilder: no grid a11y semantics), `egui_dock`, `egui-notify`, `egui_virtual_keyboard`, `egui-web-accesskit` (§7). There are a few shadcn-flavoured styled crates (mostly themes over egui widgets). **I found no established "headless egui" crate.** That gap is ours to fill.

---

## 11. Consolidated list: upstream egui / AccessKit / kittest PRs we may need

1. Option to disable spatial arrow-key focus navigation; persistent focus-lock filter; focus scopes, traps and restore-on-unmount (§2).
2. Public accessibility-parent / ordering API (`Response::accessibility_parent`, `ctx.register_accesskit_parent` made pub) (§1.2).
3. A `Response` a11y hook that runs after `widget_info` with defined write order; stop mapping `selected` to `toggled` for non-toggle roles (§1.3).
4. Generic Expand/Collapse/ShowContextMenu handling, or documentation for it; scroll units (§1.5).
5. Live-region / announce API (§1.6).
6. Incremental AccessKit tree updates (perf with Orca and large lists).
7. Pointer type on pointer events; pen events; Space-activates-on-release option (§3).
8. `Popup` positioning middleware (shift/size/arrow), multiple concurrent memory popups, Escape consumption order, `request_discard`-based sizing option (§4).
9. eframe web: wire `accesskit_update` to a DOM adapter (upstream `egui-web-accesskit`-like logic, or AccessKit's future web adapter) (§7).
10. egui-winit: forward an `accesskit_android` feature (§7).
11. kittest: tab-order helper, announcement capture, touch helpers, `press_key` on focused node (§6).

---

## 12. Summary of architecture implications

- **Layer 1 (core, no egui):** state machines (toggle, selection manager, collection plus keys, typeahead, list navigation with wrap/skip-disabled/Home/End/PageUp/PageDown, focus-scope model, dismiss stack, positioner math, press state with pointer type, slider value math, date math later). Events in, state + effects out. Tested with proptest and table-driven tests ported from React Aria / Base UI / APG.
- **Layer 2 (egui headless):** adapters that
  (a) translate `Response`/`InputState`/AccessKit actions into core events,
  (b) manage focus through `request_focus` + `EventFilter` + our FocusScope plugin,
  (c) host overlays with `Area` + `Order` + sublayers, using our positioner,
  (d) write the full ARIA-equivalent AccessKit node set for every part, and
  (e) expose parts' rects, states and ids to the caller for drawing.

  Use the `egui::Plugin` for frame-level resolution. Tested with egui_kittest by role and label, plus our testkit helpers.
- **Platform matrix to publish honestly:** Windows/macOS/Linux = supported (AccessKit). Android = experimental (GameActivity + feature flag + manual TalkBack checks). Web = through a DOM-mirror plugin (ours or egui-web-accesskit), Playwright + axe tested. iOS = future.
