# 0020: MenuButton and Menu (Phase 2, group 5, step 1)

- **Date:** 2026-12-21
- **Phase:** 2, group 5, step 1 of 3 (step 2: submenus and ContextMenu; step 3: Menubar)
- **Status:** done in tests; a probe check and the manual screen-reader pass come with the group's last step
- **Commits:** see `git log -- docs/changes/0020-*`

## What

**`MenuButton`** (`bisque-ui`): a button that opens a menu.
- **Usage:** `MenuButton::new(label).show(ui, trigger, menu)`. `trigger` draws the button; `menu` adds items through `MenuParts`.
- **Options:**
  - `.placement(Placement, gap)`: where the menu opens (default below, start-aligned).
  - `.wrap(bool)`: whether arrows go round at the ends (default on).
  - `.keep_open(bool)`: choosing an item doesn't close the menu.
  - `.disabled(bool)`.
- **Output:** `MenuButtonOutput` with `open`, the menu's return value, and `dismissed`.
- **Trigger:** role `button`, `haspopup=menu`, `expanded`, and `controls` only while the menu is in the tree.

**`MenuParts`**:
- `item`: an action, role `menuitem`.
- `checkbox`: bound to a `bool`, role `menuitemcheckbox`.
- `radio`: bound to a value, role `menuitemradio`.
- `group`: a labelled `group`.
- `separator`.
- `close`: close the menu from your own content.

Each item reports `chosen: Option<PointerType>` and draws itself from `MenuItemState`: `highlighted`, `hovered`, `pressed`, `focus_visible`, `disabled`, and `checked` (`None` for an action). Items carry their position in the set.

**`bisque_core::menu`** (pure):
- `FocusStrategy`: none, first or last; where focus goes on open.
- `ItemKind`.
- `closes_on_choose`: whether choosing an item closes the menu.

**Behaviour** (`spec/keyboard.md`, Menu button / Menu):
- **Opening:** Enter, Space and Down open on the first item; Up opens on the last.
- **Mouse:** a press opens at once with no item focused, and pressing again closes. Press, drag and release on an item chooses it. A touch opens on release.
- **Moving:** arrows (wrapping), Home and End, and typeahead. The pointer moving onto an item focuses it, without a ring.
- **Choosing:** Enter, a click or a screen reader's click chooses and closes. Space does the same, except that it changes a checkbox or radio item and keeps the menu open.
- **Closing:** Escape, Tab, Shift+Tab or a press outside closes it. Focus comes back to the trigger, or moves on for Tab.

**Gallery:** a Menus page with four menus: plain items with shortcuts and a disabled item; checkbox and radio items in a group; a keep-open menu that doesn't wrap and opens above; and a disabled trigger.

## Why

Menus are the next group in Phase 2. A launcher and most desktop apps need a menu button, a context menu and a menubar. Submenus and context menus depend on this step.

## How

- **Built on `Overlay`** (0016, 0018), which already provides Escape, outside presses, focus return, Tab-out and nesting. The menu turns off the overlay's own initial focus and applies its focus strategy once the items exist: the menu's first frame is egui's invisible sizing pass.
- **Roving scope, only the focused item a Tab stop:** new `rove::push_focused_only`. Tab from the trigger of a mouse-opened menu doesn't land in the menu, and Tab from an item leaves it. The host's Tab-out (0018) then closes the menu and moves on from the trigger.
- **The trigger opens on a mouse press, not a release,** so one gesture can open the menu and choose an item. The trigger's own release is ignored for mouse and pen; keyboard, touch and screen-reader activations still toggle it. A release over an enabled item chooses it while the opening press is still down (the menu is "armed"). Any release disarms it.
- **Space during a search is decided on its key event.** While a search is in progress, the Space press is removed from egui's events before the items run. The press machine then never starts a press, and the release finds nothing to end. Text spaces are ignored, so a space isn't counted twice.
- **Hover focus needs pointer movement** (`pointer.delta() != 0`), as Radix's `pointermove`. A menu that opens under a resting pointer doesn't highlight what is under it.
- **Disabled items are skipped by arrows and typeahead** (React Aria, Radix). APG allows them to stay focusable, but egui can't focus a disabled widget. They stay in the tree, marked disabled.

## Tested

- **Core:** 3 unit tests (MC1–MC3) and 1 property (MC4) in `battle_overlays.rs`.
- **`tests/menu.rs`:** 27 tests (MN1–MN27). They cover:
  - semantics
  - every way of opening
  - arrows, wrap, Home and End
  - choosing by Enter, Space, click, drag and screen reader
  - checkbox and radio Space behaviour
  - hover focus, and the resting pointer
  - Escape, Tab, Shift+Tab and outside presses
  - typeahead (with Space mid-search)
  - roles, positions and groups
  - the disabled trigger and `keep_open`
  - screen-reader speech
  - 50 open/close rounds in five ways
  - a held key, and 300 random keys and clicks
- **`tests/battle_menu.rs`:** model tests over random menus (random length, disabled items and wrap):
  - MB1: 40 menus × 40 keys, focus, open state and choices against a model.
  - MB2: typeahead on 30 menus.
  - MB3: pointer sweeps on 20 menus.
- **`every_frame.rs` EF9:** each way of opening, moving and closing a menu, linted on every frame.
- **Gallery GA10:** the menus page.
- **Planted bugs:** group `phase2-menu`, 33 plants, all 33 caught (293 s).

## Learned

- **kittest delivers a key press, its text and its release in separate frames.** So the text of a Space can arrive a frame after the press reached a widget. Anything that must swallow a key has to decide on the key event, not the text. A real platform can split them too.
- **kittest's default frame step is long.** `settle` can run several frames and pass a 1 s typeahead timeout. Timing tests set `with_step_dt(1 / 60)`.
- **The overlay's first frame is an invisible sizing pass.** A focus strategy must wait for `ui.is_visible()` and for the items to exist, or the request goes to widgets that aren't there yet.

## Follow-ups

- **Submenus** (hover intent with the safe triangle, Right/Left, RTL) and **ContextMenu** (right click, long press, Shift+F10 and the Menu key; opens at the pointer): step 2.
- **Menubar** (Left/Right between menus, hover switching while one is open): step 3.
- **Typeahead while focus is on the trigger:** Space there still toggles the trigger, because the trigger runs before the menu. That's rare, as typeahead from the trigger only happens in a mouse-opened menu.
- **A probe check** that UIA reports `haspopup=menu` and the expanded state, and the manual screen-reader pass: at the end of group 5.

## References

- APG Menu Button pattern and Menu / Menubar pattern
- React Aria `useMenuTrigger`, `useMenu`, `useMenuItem`, `useTypeSelect` (`../bisque-refs/react-spectrum`)
- Radix `DropdownMenu` and `Menu` (`../bisque-refs/primitives`)
- Base UI `Menu` (`../bisque-refs/base-ui`)
- `crates/bisque-ui/src/menu.rs`, `crates/bisque-core/src/menu.rs`, `crates/bisque-ui/src/rove.rs`
