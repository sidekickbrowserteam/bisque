//! Menu button and menu: a button that opens a list of actions, toggles and choices.
//!
//! - **Trigger** (APG Menu Button): a button with `haspopup=menu`, `expanded`, and `controls`
//!   while open. Enter, Space and Down open it on the first item, Up on the last. A mouse press
//!   opens it at once (on press, not release, so press-drag-release picks an item in one
//!   gesture, as on every desktop), with no item focused: focus stays on the trigger until the
//!   pointer moves onto an item or an arrow key is pressed (React Aria, Radix). A touch opens it
//!   on release. Pressing it again closes it.
//! - **Menu** (APG Menu): role `menu`, named by its trigger. Down/Up move (wrapping by default),
//!   Home/End go to the ends, letters jump to the next item starting with them (typeahead; Space
//!   is part of a search in progress). Disabled items are skipped by keys and can't be chosen,
//!   but stay in the tree for screen readers (React Aria, Radix). The pointer moving onto an item
//!   focuses it, without a focus ring.
//! - **Choosing** an item (Enter, Space, a click, a release after dragging from the trigger, a
//!   screen reader's click) closes the menu and gives focus back to the trigger. Space on a
//!   checkbox or radio item changes it and keeps the menu open (APG). Tab closes the menu and
//!   moves on as if the menu followed its trigger; Escape and a press outside close it.
//! - **Items**: actions (`menuitem`), checkboxes (`menuitemcheckbox`), radios (`menuitemradio`),
//!   labelled groups (`group`) and separators, each with its position in the set.

use bisque_core::layer::DismissReason;
use bisque_core::menu::{self, FocusStrategy, ItemKind};
use bisque_core::navigation::Wrap;
use bisque_core::position::Placement;
use bisque_core::press::PressConfig;
use bisque_core::roving::{Orientation, Roving};
use bisque_core::{FocusScopeConfig, PointerType, Typeahead};
use egui::{accesskit, Context, Event, Key, Modifiers, Response, Role, Ui, UiBuilder, Vec2, WidgetInfo};

use crate::rove::{self, Entry};
use crate::Overlay;

/// What a menu button looks like right now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuButtonState {
    /// Its menu is open.
    pub open: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// It is being pressed.
    pub pressed: bool,
    /// It has keyboard focus.
    pub focused: bool,
    /// Show a focus ring.
    pub focus_visible: bool,
    /// It can't be used.
    pub disabled: bool,
}

/// What a menu item looks like right now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuItemState {
    /// It is the current item (focused, by keys or by the pointer moving onto it): highlight it.
    pub highlighted: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// It is being pressed.
    pub pressed: bool,
    /// Focused from the keyboard or an assistive technology: show a focus ring if you draw one.
    pub focus_visible: bool,
    /// It can't be chosen.
    pub disabled: bool,
    /// A checkbox or radio item's state; `None` for an action.
    pub checked: Option<bool>,
}

/// The result of [`MenuButton::show`].
#[derive(Debug)]
pub struct MenuButtonOutput<R> {
    /// The trigger's response.
    pub response: Response,
    /// The menu is open (after this frame).
    pub open: bool,
    /// The menu content's return value, while it is shown.
    pub inner: Option<R>,
    /// The menu closed this frame because of this (Escape, a press outside, focus leaving).
    pub dismissed: Option<DismissReason>,
}

/// The result of an item.
#[derive(Debug)]
pub struct MenuItemOutput<R> {
    /// The item's response.
    pub response: Response,
    /// It was chosen this frame, and how. For checkbox and radio items your value is already
    /// changed.
    pub chosen: Option<PointerType>,
    /// The content's return value.
    pub inner: R,
}

/// A button that opens a menu. See the module docs.
pub struct MenuButton {
    label: String,
    disabled: bool,
    placement: Placement,
    gap: f32,
    wrap: bool,
    keep_open: bool,
}

#[derive(Clone, Debug, Default)]
struct Mem {
    open: bool,
    /// Where focus goes once the menu's items exist.
    pending: Option<FocusStrategy>,
    typeahead: Typeahead,
    /// Last frame's item labels, in the order of the roving scope's entries.
    labels: Vec<String>,
    /// The mouse press that opened the menu is still down: releasing it on an item chooses it.
    armed: bool,
}

impl MenuButton {
    /// A menu button named `label` (also the menu's name).
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), disabled: false, placement: Placement::BOTTOM_START, gap: 4.0, wrap: true, keep_open: false }
    }

    /// Can't be used.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Where the menu opens (default below, start-aligned), and the gap to the button.
    pub fn placement(mut self, placement: Placement, gap: f32) -> Self {
        self.placement = placement;
        self.gap = gap;
        self
    }

    /// Down on the last item goes to the first, Up on the first to the last (default on, as
    /// the APG examples; Radix and React Aria default off).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Choosing an item doesn't close the menu (React Aria `closeOnSelect={false}`).
    pub fn keep_open(mut self, keep_open: bool) -> Self {
        self.keep_open = keep_open;
        self
    }

    /// Show the trigger with `trigger`, and while it is open the menu with `menu`, which adds
    /// items through [`MenuParts`] (call every frame).
    pub fn show<R>(self, ui: &mut Ui, trigger: impl FnOnce(&mut Ui, &MenuButtonState), menu: impl FnOnce(&mut Ui, &mut MenuParts) -> R) -> MenuButtonOutput<R> {
        let MenuButton { label, disabled, placement, gap, wrap, keep_open } = self;
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::menu-button", &label));
        let mem_id = id.with("bisque::menu");
        let mut m: Mem = ctx.data(|d| d.get_temp(mem_id)).unwrap_or_default();
        let was_open = m.open;

        // The trigger.
        let state = |c: crate::ControlState, _| MenuButtonState {
            open: was_open,
            hovered: c.hovered,
            pressed: c.pressed,
            focused: c.focused,
            focus_visible: c.focus_visible,
            disabled: c.disabled,
        };
        let shown = crate::control::show_with_id(ui, id, disabled, true, PressConfig::BUTTON, state, trigger);
        let response = shown.response;
        let enabled = !disabled && response.enabled();
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &label));

        let mut open = m.open;
        if enabled {
            let touch = ctx.input(|i| i.any_touches());
            if crate::press::is_over(&response) && crate::press::primary_down_plain(&ctx) && !touch {
                // A mouse press toggles at once; its release must not toggle back.
                open = !open;
                m.pending = open.then_some(FocusStrategy::None);
                m.armed = open;
            } else if let Some(how) = shown.activated.filter(|p| !matches!(p, PointerType::Mouse | PointerType::Pen)) {
                open = !open;
                m.pending = open.then_some(FocusStrategy::for_pointer(how));
            }
            if response.has_focus() {
                for (key, strategy) in [(Key::ArrowDown, FocusStrategy::First), (Key::ArrowUp, FocusStrategy::Last)] {
                    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
                        open = true;
                        m.pending = Some(strategy);
                    }
                }
            }
        } else {
            open = false;
        }
        if open != m.open {
            m.typeahead.reset();
            ctx.request_repaint();
        }

        // The menu.
        let scope = id.with("bisque::menu-items");
        let mut close = false;
        let out = Overlay::popover(mem_id, &mut open)
            .role(Role::Menu)
            .label(label.clone())
            .trigger(&response)
            .anchor(response.rect, placement, gap)
            // Focus moves in by the strategy, once the items exist; not to the first focusable.
            .focus(FocusScopeConfig { auto_focus: false, ..FocusScopeConfig::POPUP })
            .show(&ctx, |ui, _state| {
                ui.style_mut().spacing.item_spacing = Vec2::ZERO;
                let now = ctx.input(|i| i.time);
                let prev = rove::previous(&ctx, scope);
                let focus_in_menu = rove::focused_in(&ctx, &prev);
                let typing_from = focus_in_menu.map(Some).or(response.has_focus().then_some(None));

                // Typeahead first: Space in a search must not choose the item.
                if let Some(from) = typing_from {
                    if let Some(target) = typeahead(&ctx, &mut m.typeahead, now, from, &prev, &m.labels) {
                        ctx.memory_mut(|mm| mm.request_focus(prev[target].focus));
                        m.pending = None;
                    }
                }

                rove::push_focused_only(&ctx, scope, Orientation::Vertical);
                let mut parts = MenuParts { ctx: ctx.clone(), labels: Vec::new(), close: false, keep_open, armed: m.armed, count: prev.len(), index: 0 };
                let r = menu(ui, &mut parts);
                let entries = rove::pop(&ctx);
                close = parts.close;
                m.labels = parts.labels;

                let rover =
                    Roving { orientation: Orientation::Vertical, wrap: if wrap { Wrap::Wrap } else { Wrap::Stop }, direction: crate::locale(&ctx).dir() };
                if let Some(t) = rove::navigate(&ctx, &entries, rover) {
                    ctx.memory_mut(|mm| mm.request_focus(entries[t].focus));
                    m.pending = None;
                }
                // Focus the first or last item once they exist (the first frame only sizes the menu).
                if let Some(strategy) = m.pending.filter(|_| ui.is_visible() && !entries.is_empty()) {
                    if let Some(t) = strategy.target(entries.len(), |i| entries[i].disabled) {
                        ctx.memory_mut(|mm| mm.request_focus(entries[t].focus));
                    }
                    m.pending = None;
                }
                r
            });
        if ctx.input(|i| i.pointer.any_released()) {
            m.armed = false;
        }
        if close && open {
            open = false;
            ctx.request_repaint();
        }
        if !open {
            m.pending = None;
            m.armed = false;
        }

        let controls = out.node_id.filter(|_| open);
        crate::a11y(&ctx, id, |n| {
            n.set_has_popup(accesskit::HasPopup::Menu);
            n.set_expanded(open);
            if let Some(c) = controls {
                n.push_controlled(c.accesskit_id());
            }
        });
        m.open = open;
        ctx.data_mut(|d| d.insert_temp(mem_id, m));
        MenuButtonOutput { response, open, inner: out.inner, dismissed: out.dismissed }
    }
}

/// Typeahead from `from` (an item, or `None` for the trigger) over last frame's items.
///
/// Space is decided on its key event, not its text: while a search is in progress a Space press
/// is part of it and never reaches the item's press machine. (A platform may deliver the key and
/// its text in different frames, so the text can't be what decides.) Text spaces are ignored.
fn typeahead(ctx: &Context, t: &mut Typeahead, now: f64, from: Option<usize>, prev: &[Entry], labels: &[String]) -> Option<usize> {
    if prev.len() != labels.len() {
        return None;
    }
    enum In {
        Char(char),
        Space,
    }
    let typed: Vec<In> = ctx.input(|i| {
        i.events
            .iter()
            .flat_map(|e| match e {
                Event::Text(s) => s.chars().filter(|c| *c != ' ').map(In::Char).collect(),
                Event::Key { key: Key::Space, pressed: true, repeat: false, modifiers, .. }
                    if !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd) =>
                {
                    vec![In::Space]
                }
                _ => Vec::new(),
            })
            .collect()
    });
    if ctx.input(|i| i.modifiers.ctrl || i.modifiers.alt || i.modifiers.command || i.modifiers.mac_cmd) {
        return None;
    }
    let mut found = None;
    let mut at = from;
    for input in typed {
        let ch = match input {
            In::Char(c) => c,
            In::Space if t.is_searching(now) => {
                // Part of the search: not a press (its release then finds no press to end).
                ctx.input_mut(|i| i.events.retain(|e| !matches!(e, Event::Key { key: Key::Space, pressed: true, .. })));
                ' '
            }
            In::Space => continue,
        };
        if let Some(i) = t.type_char(ch, now, at, prev.len(), |i| labels[i].as_str(), |i| prev[i].disabled) {
            found = Some(i);
            at = Some(i);
        }
    }
    found
}

/// Adds items to a menu.
pub struct MenuParts {
    ctx: Context,
    labels: Vec<String>,
    close: bool,
    keep_open: bool,
    armed: bool,
    /// Items last frame (the set size), and this item's index.
    count: usize,
    index: usize,
}

impl MenuParts {
    /// An action.
    pub fn item<R>(&mut self, ui: &mut Ui, label: impl Into<String>, disabled: bool, content: impl FnOnce(&mut Ui, &MenuItemState) -> R) -> MenuItemOutput<R> {
        self.add(ui, label.into(), disabled, ItemKind::Action, None, content)
    }

    /// A checkbox item bound to `checked`.
    pub fn checkbox<R>(
        &mut self,
        ui: &mut Ui,
        checked: &mut bool,
        label: impl Into<String>,
        disabled: bool,
        content: impl FnOnce(&mut Ui, &MenuItemState) -> R,
    ) -> MenuItemOutput<R> {
        let out = self.add(ui, label.into(), disabled, ItemKind::Checkbox, Some(*checked), content);
        if out.chosen.is_some() {
            *checked = !*checked;
        }
        out
    }

    /// A radio item: checked while `value` is `key`; choosing it sets `value` to `key`.
    pub fn radio<K: PartialEq + Clone, R>(
        &mut self,
        ui: &mut Ui,
        value: &mut K,
        key: K,
        label: impl Into<String>,
        disabled: bool,
        content: impl FnOnce(&mut Ui, &MenuItemState) -> R,
    ) -> MenuItemOutput<R> {
        let out = self.add(ui, label.into(), disabled, ItemKind::Radio, Some(*value == key), content);
        if out.chosen.is_some() {
            *value = key;
        }
        out
    }

    /// A labelled group of items (radio items that belong together, a section).
    pub fn group<R>(&mut self, ui: &mut Ui, label: impl Into<String>, add: impl FnOnce(&mut Ui, &mut Self) -> R) -> R {
        let label = label.into();
        let builder = UiBuilder::new().id_salt(("bisque::menu-group", &label)).accessibility_role(Role::Group).accessibility_label(label);
        ui.scope_builder(builder, |ui| add(ui, self)).inner
    }

    /// A separator between items (`content` draws it).
    pub fn separator(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
        crate::Separator::new().show(ui, content);
    }

    /// Close the menu (from your own content).
    pub fn close(&mut self) {
        self.close = true;
    }

    fn add<R>(
        &mut self,
        ui: &mut Ui,
        label: String,
        disabled: bool,
        kind: ItemKind,
        checked: Option<bool>,
        content: impl FnOnce(&mut Ui, &MenuItemState) -> R,
    ) -> MenuItemOutput<R> {
        let state = |c: crate::ControlState, _| MenuItemState {
            highlighted: c.focused,
            hovered: c.hovered,
            pressed: c.pressed,
            focus_visible: c.focus_visible,
            disabled: c.disabled,
            checked,
        };
        let shown = crate::control::show(ui, ("bisque::menu-item", &label), disabled, true, PressConfig::BUTTON, state, content);
        let response = shown.response;
        let enabled = !disabled && response.enabled();
        let ctx = &self.ctx;
        let mut chosen = shown.activated;
        let over = crate::press::is_over(&response);
        // Released here after pressing the trigger: the press-drag-release gesture.
        if chosen.is_none() && enabled && self.armed && over && ctx.input(|i| i.pointer.primary_released()) {
            chosen = Some(PointerType::Mouse);
        }
        // The pointer moving onto an item makes it current (not on a touch screen, and not while
        // the pointer rests where the menu opened).
        if enabled && over && !response.has_focus() && ctx.input(|i| i.pointer.delta() != Vec2::ZERO && !i.any_touches()) {
            response.request_focus();
        }
        if let Some(how) = chosen {
            let by_space = how == PointerType::Keyboard && ctx.input(|i| i.key_released(Key::Space));
            if menu::closes_on_choose(kind, by_space, self.keep_open) {
                self.close = true;
            }
        }

        let role = match kind {
            ItemKind::Action => Role::MenuItem,
            ItemKind::Checkbox => Role::MenuItemCheckBox,
            ItemKind::Radio => Role::MenuItemRadio,
        };
        response.widget_info(|| WidgetInfo::labeled(role, enabled, &label));
        let (index, count) = (self.index, self.count.max(self.index + 1));
        crate::a11y(ctx, response.id, |n| {
            n.set_role(role);
            if let Some(c) = checked {
                n.set_toggled(if c { accesskit::Toggled::True } else { accesskit::Toggled::False });
            }
            n.set_position_in_set(index + 1);
            n.set_size_of_set(count);
        });
        self.index += 1;
        self.labels.push(label);
        MenuItemOutput { response, chosen, inner: shown.inner }
    }
}
