//! Menus: a menu button, submenus, and a context menu.
//!
//! - **Menu button** (APG Menu Button): a button with `haspopup=menu`, `expanded`, and
//!   `controls` while open. Enter, Space and Down open it on the first item, Up on the last. A
//!   mouse press opens it at once (on press, not release, so press-drag-release picks an item in
//!   one gesture, as on every desktop), with no item focused: focus stays on the trigger until
//!   the pointer moves onto an item or an arrow key is pressed (React Aria, Radix). A touch opens
//!   it on release. Pressing it again closes it.
//! - **Menu** (APG Menu): role `menu`, named by its trigger. Down/Up move (wrapping by default),
//!   Home/End go to the ends, letters jump to the next item starting with them (typeahead; Space
//!   is part of a search in progress). Disabled items are skipped by keys and can't be chosen,
//!   but stay in the tree for screen readers (React Aria, Radix). The pointer moving onto an item
//!   focuses it, without a focus ring.
//! - **Choosing** an item (Enter, Space, a click, a release after dragging from the trigger, a
//!   screen reader's click) closes every menu and gives focus back to where it was before the
//!   menu opened. Space on a checkbox or radio item changes it and keeps the menu open (APG).
//!   Tab closes the menus and moves on; Escape closes the innermost menu; a press outside closes
//!   them all.
//! - **Submenus** (APG Menu, Radix `Sub`): an item with `haspopup=menu` that opens a menu at its
//!   side. Right (Left in right-to-left layouts), Enter, Space and a click open it on its first
//!   item (a click: with none); Left (Right in RTL) or Escape close it and focus its item again.
//!   The pointer resting on it 100 ms opens it, and moving towards the open submenu across other
//!   items keeps it open (hover intent with a safe triangle, Floating UI `safePolygon`): those
//!   items don't take focus on the way. Focus moving to another item of the parent closes it.
//! - **Context menu** (Radix `ContextMenu`, React Aria): opens at the pointer on a right-click
//!   (on release, as on Windows) or a long press, and at the target on Shift+F10, the Menu key or
//!   a screen reader's "show context menu". Focus returns to where it was.
//! - **Menubar** (APG Menubar): role `menubar`, one Tab stop. Left/Right (mirrored in RTL),
//!   Home/End move between its menus; Down, Enter, Space open one on its first item, Up on its
//!   last; a click opens one. With a menu open, Left/Right (from the bar, from a menu, or from a
//!   submenu item without a submenu) open the neighbouring menu, and the pointer moving onto
//!   another menu of the bar switches to it. Escape closes the menu and focuses its bar item.
//! - **Items**: actions (`menuitem`), checkboxes (`menuitemcheckbox`), radios (`menuitemradio`),
//!   submenus, labelled groups (`group`) and separators, each with its position in the set.

use bisque_core::geometry::Side;
use bisque_core::hover::HoverConfig;
use bisque_core::layer::DismissReason;
use bisque_core::menu::{self, FocusStrategy, ItemKind};
use bisque_core::navigation::Wrap;
use bisque_core::position::Placement;
use bisque_core::press::PressConfig;
use bisque_core::roving::{Orientation, Roving};
use bisque_core::{FocusScopeConfig, PointerType, Typeahead};
use egui::{
    accesskit, Context, Event, EventFilter, Id, Key, LayerId, Modifiers, PointerButton, Rect, Response, Role, TextEdit, Ui, UiBuilder, Vec2, WidgetInfo,
};

use crate::rove::{self, Entry};
use crate::{Hover, Overlay, OverlayOutput};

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
    /// It is the current item (focused, by keys or by the pointer moving onto it), or its
    /// submenu is open: highlight it.
    pub highlighted: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// It is being pressed.
    pub pressed: bool,
    /// Focused from the keyboard or an assistive technology: show a focus ring if you draw one.
    pub focus_visible: bool,
    /// It can't be chosen.
    pub disabled: bool,
    /// A checkbox or radio item's state; `None` for others.
    pub checked: Option<bool>,
    /// A submenu item's state (its menu is open); `None` for others.
    pub expanded: Option<bool>,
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

/// The result of [`MenuParts::submenu`].
#[derive(Debug)]
pub struct SubmenuOutput<R> {
    /// The submenu item's response.
    pub response: Response,
    /// The submenu is open (after this frame).
    pub open: bool,
    /// The submenu content's return value, while it is shown.
    pub inner: Option<R>,
}

/// The result of [`ContextMenu::show`].
#[derive(Debug)]
pub struct ContextMenuOutput<R> {
    /// The menu is open (after this frame).
    pub open: bool,
    /// The menu content's return value, while it is shown.
    pub inner: Option<R>,
    /// The menu closed this frame because of this.
    pub dismissed: Option<DismissReason>,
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
    /// The pointer was on its way to an open submenu of this menu last frame: items don't take
    /// focus from hovering.
    traversing: bool,
    /// Its text is wider than the window: it wraps, until the menu closes.
    wraps: bool,
    /// It scrolls sideways since it opened.
    sideways: bool,
    /// Its items were held last frame: when the hold ends, the item under a resting pointer
    /// takes focus (the pointer paused on the way, or turned away).
    held: bool,
    /// The frame it was last shown (a menu not shown for a frame was closed with its parent).
    frame: u64,
    /// Where it is, its layer and side (for hover intent), and a submenu of it is open.
    rect: Option<Rect>,
    layer: Option<LayerId>,
    side: Option<Side>,
    child_open: bool,
    /// A context menu's anchor.
    anchor: Option<Rect>,
    /// The item that has the focus, or whose submenu has it.
    current: Option<Id>,
    /// Frames the focus has been outside this menu and its submenus.
    away: u8,
    /// The size of all its items, in view or not.
    natural: Option<Vec2>,
    /// The height of its highest item.
    row: f32,
    /// A key moved the focus last frame, and what is left of a wheel turn is held back.
    moved: bool,
    hold: bool,
    /// The pointer resting on its button opened it, then: leaving closes it again, and gives the
    /// focus back to what had it.
    hovered_at: Option<f64>,
    focus_before: Option<Id>,
    /// The focus is on its button while it is open.
    at_home: bool,
    /// A second finger came down: this touch is no long press.
    two_fingers: bool,
    /// A submenu the pointer opened: see [`Spec::quiet`].
    quiet: bool,
    /// It has a search field (known once it was open).
    searches: bool,
    find: Find,
}

/// A menu's search field ([`MenuParts::search`]). It keeps the focus; the current item is `active`.
#[derive(Clone, Debug, Default)]
struct Find {
    /// The field, once it was drawn.
    id: Option<Id>,
    query: String,
    active: Option<Id>,
    /// The query changed: the first match becomes current.
    first: bool,
    /// Enter, or the key that opens a submenu, was pressed on the active item.
    enter: bool,
    into: bool,
    /// The active item opens a submenu.
    active_opens: bool,
    composing: bool,
    /// What was typed before the field had the focus.
    later: Vec<Event>,
    /// The field was given the focus: it gets it back when a press takes it.
    held: bool,
    /// The pointer is on an item.
    over: bool,
    /// The field and the list as shown, and what the app draws around them (a frame's margins).
    height: f32,
    around: f32,
    /// The height of the field.
    field: f32,
    /// How much of the list doesn't fit (the menu's natural height is more by this).
    hidden: f32,
}

impl Mem {
    fn load(ctx: &Context, id: Id) -> Self {
        let mut m: Mem = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let frame = ctx.cumulative_frame_nr();
        if m.frame + 1 < frame || !m.open {
            // Closed: the next time it starts with an empty query.
            m.find = Find::default();
        }
        if m.frame + 1 < frame {
            // Not shown last frame: its parent closed, or the app stopped showing it.
            m.open = false;
            m.pending = None;
            m.armed = false;
        }
        m.frame = frame;
        m
    }

    fn store(self, ctx: &Context, id: Id) {
        ctx.data_mut(|d| d.insert_temp(id, self));
    }
}

/// How a menu is shown.
struct Spec<'a> {
    label: &'a str,
    anchor: Rect,
    placement: Placement,
    gap: f32,
    /// It stays on the side it opens on or the opposite one, as the menu of a button or bar does. (A
    /// submenu goes to any side with room, and a context menu beside the pointer.)
    dropdown: bool,
    trigger: Option<&'a Response>,
    /// It has no trigger: where the focus goes when it closes, if nothing had it.
    came_from: Option<Id>,
    wrap: bool,
    keep_open: bool,
    /// Keys and typeahead also work while focus is here (the trigger of a mouse-opened menu,
    /// the target of a context menu).
    home_focused: bool,
    armed: bool,
    /// The pointer left the menu it had opened: the focus is not for its button.
    left: bool,
    /// Hovering opened it, or the menu it is a submenu of.
    hovered: bool,
    /// Hovering opened this one: its search field waits for the pointer or a key.
    quiet: bool,
}

/// What [`run_menu`] reports.
struct Ran<R> {
    out: OverlayOutput<R>,
    /// An item was chosen: close every menu.
    close: bool,
    /// Left (Right in RTL) with focus in the menu: a submenu closes.
    back: bool,
}

/// The menu body shared by every kind of menu: the overlay, keys, typeahead, items, focus.
fn run_menu<R>(ctx: &Context, id: Id, m: &mut Mem, open: &mut bool, spec: Spec<'_>, menu: impl FnOnce(&mut Ui, &mut MenuParts) -> R) -> Ran<R> {
    let scope = id.with("bisque::menu-items");
    let (mut close, mut back) = (false, false);
    // Only this menu's own items are held: a submenu sits flush against the item that opened
    // it (2 pt away, spanning its row), so a straight move into it never crosses a grandparent's
    // items (checked in narrow windows, where submenus flip over their ancestors).
    let hold = m.traversing;
    let rtl = crate::locale(ctx).is_rtl();
    // Another window was opened or chosen: menus don't wait for it, as the system's own.
    if *open && ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::WindowFocused(false)))) {
        *open = false;
    }
    let mut overlay = Overlay::popover(id, open)
        // With a search field it is a dialog that holds the field and the menu.
        .role(if m.find.id.is_some() { Role::Dialog } else { Role::Menu })
        .label(spec.label)
        .keeps_focus(spec.left)
        .came_from(spec.came_from)
        // From the field, Shift+Tab goes back to the button, not past it.
        .back_to_trigger(m.find.id.is_some())
        // Focus moves in by the strategy, once the items exist; not to the first focusable.
        .focus(FocusScopeConfig { auto_focus: false, ..FocusScopeConfig::POPUP });
    if let Some(t) = spec.trigger {
        overlay = overlay.trigger(t);
    }
    overlay = overlay.anchor(spec.anchor, spec.placement, spec.gap);
    // Longer than the room at its side: it is as high as that, and scrolls.
    let mut height = crate::position::room(ctx).y;
    if let Some(natural) = m.natural {
        let mut config = bisque_core::position::Config::popup(spec.placement, crate::position::boundary(ctx), spec.gap);
        config.rtl = rtl;
        if spec.dropdown {
            config = crate::position::dropdown(config);
        }
        let size = Vec2::new(natural.x.min(crate::position::room(ctx).x), natural.y);
        let placed = crate::position::place_list(spec.anchor, size, config, m.row + m.find.field, f32::INFINITY);
        height = placed.available_height.unwrap_or(height);
        overlay = overlay.placed(crate::position::from_core(placed.rect()).min, placed.placement.side);
    }
    crate::hold_scroll(ctx, &mut m.hold, std::mem::take(&mut m.moved));
    let mut side = None;
    let mut traversing = false;
    let mut child_open = false;
    let out = overlay.show(ctx, |ui, state| {
        side = state.side;
        let spacing = std::mem::take(&mut ui.spacing_mut().item_spacing);
        // As wide as its longest item, also when that gets longer, but not wider than the window.
        m.wraps &= !ui.is_sizing_pass();
        let room = crate::position::room(ctx).x;
        if m.wraps {
            ui.set_max_width(room);
        } else {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        }
        let now = ctx.input(|i| i.time);
        let prev = rove::previous(ctx, scope);
        let focus_in_menu = rove::focused_in(ctx, &prev);
        if let Some(at) = focus_in_menu {
            // Noted before the items are drawn: egui drops the focus of one that is disabled now.
            m.current = Some(prev[at].focus);
        }
        let field = m.find.id;
        let typing_from = focus_in_menu.map(Some).or(spec.home_focused.then_some(None)).filter(|_| field.is_none());
        if let Some(field) = field.filter(|_| spec.home_focused) {
            // Typing on the button goes on in the field.
            let typed = |e: &Event| matches!(e, Event::Text(t) if t != " ");
            let find = &mut m.find;
            ctx.input_mut(|i| {
                if !i.modifiers.ctrl && !i.modifiers.alt && !i.modifiers.command {
                    find.later.extend(i.events.iter().filter(|e| typed(e)).cloned());
                    i.events.retain(|e| !typed(e));
                }
            });
            if !find.later.is_empty() {
                focus(ctx, field);
            }
        }

        // Typeahead first: Space in a search must not choose the item.
        if let Some(from) = typing_from {
            if let Some(target) = typeahead(ctx, &mut m.typeahead, now, from, &prev, &m.labels) {
                focus(ctx, prev[target].focus);
                by_pointer(ctx, Some(false));
                m.pending = None;
                m.moved = true;
            }
        }

        rove::push_focused_only(ctx, scope, Orientation::Vertical);
        let mut parts = MenuParts {
            ctx: ctx.clone(),
            spacing,
            labels: Vec::new(),
            close: false,
            keep_open: spec.keep_open,
            armed: spec.armed,
            hovered: spec.hovered,
            index: 0,
            hold_hover: hold,
            resume_hover: m.held && !hold,
            traversing: false,
            child_open: false,
            find: std::mem::take(&mut m.find),
            prev: prev.clone(),
            limit: height,
            row: 0.0,
            label: spec.label.to_owned(),
            back: false,
        };
        let limit = if ui.is_sizing_pass() { f32::INFINITY } else { height };
        // Its own height: egui would shrink it to what is left of the window here.
        // Items with a width of their own, wider than the window: sideways too.
        let wide = m.wraps && m.natural.is_some_and(|n| n.x > room + 0.5);
        let mut area = egui::ScrollArea::new([wide, true]).id_salt("bisque::menu-rows").max_height(limit).min_scrolled_height(limit);
        if wide {
            area = area.max_width(room).min_scrolled_width(room);
            if !m.sideways {
                // It starts where the text of its items does, not where it was when it closed.
                let wide = m.natural.map_or(0.0, |n| n.x);
                area = area.horizontal_scroll_offset(if rtl { wide - room } else { 0.0 });
                crate::no_bounce(ui);
            }
        }
        m.sideways = wide;
        let shown = area.show(ui, |ui| menu(ui, &mut parts));
        m.find = parts.find;
        m.row = parts.row;
        m.searches = m.find.id.is_some();
        m.find.around = (shown.content_size.y - m.find.height).max(0.0);
        let natural = shown.content_size + Vec2::new(0.0, m.find.hidden);
        let other = m.natural.replace(natural).is_none_or(|was| (was - natural).abs().max_elem() > 0.01);
        if other && ui.is_visible() && ctx.current_pass_index() == 0 {
            // Placed for other items: again before it is seen, as overlays are.
            ctx.request_discard("a menu has another size than it was placed with");
        }
        let r = shown.inner;
        crate::a11y(ctx, ui.unique_id(), |n| n.set_size_of_set(parts.index));
        let entries = rove::pop(ctx);
        close = parts.close;
        traversing = parts.traversing;
        child_open = parts.child_open;
        m.labels = parts.labels;
        back |= parts.back;
        if let Some(field) = m.find.id {
            m.find.settle(ctx, field, &prev, &entries);
            let focused = ctx.memory(|mm| mm.focused());
            m.find.held |= focused == Some(field);
            if m.find.held && ui.is_visible() && (focused.is_none() || focused.is_some() && focused == spec.trigger.map(|t| t.id) && !child_open) {
                focus(ctx, field);
            }
            // The pointer left the item it had made current.
            let left = !std::mem::take(&mut m.find.over) && ctx.input(|i| i.pointer.delta() != Vec2::ZERO && !i.any_touches());
            if left && !child_open && by_pointer(ctx, None) && m.find.active.take().is_some() {
                ctx.request_repaint();
            }
        }

        if rove::focused_in(ctx, &entries).is_some() {
            let inline_start = if rtl { Key::ArrowRight } else { Key::ArrowLeft };
            back = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, inline_start));
        }
        let rover = Roving { orientation: Orientation::Vertical, wrap: if spec.wrap { Wrap::Wrap } else { Wrap::Stop }, direction: crate::locale(ctx).dir() };
        if let Some(t) = rove::navigate(ctx, &entries, rover) {
            focus(ctx, entries[t].focus);
            by_pointer(ctx, Some(false));
            m.pending = None;
            m.moved = true;
        }
        m.at_home |= spec.home_focused;
        if ui.is_visible() {
            keep_focus(ctx, m, &prev, &entries, child_open, spec.trigger.map(|t| t.id));
        }
        // Focus the first or last item once they exist (the first frame only sizes the menu), and
        // while there is none to use, when the first one comes.
        if let (Some(field), Some(strategy)) = (m.find.id, m.pending.filter(|_| ui.is_visible())) {
            // The field takes the focus, however the menu opened but by touch or hovering.
            if !(spec.quiet && strategy == FocusStrategy::None) {
                focus(ctx, field);
                m.find.held = true;
            }
            m.find.active = strategy.target(entries.len(), |i| entries[i].disabled).map(|t| entries[t].focus);
            m.pending = None;
            m.moved = true;
        } else if let Some(strategy) = m.pending.filter(|_| ui.is_visible() && !entries.is_empty()) {
            if let Some(t) = strategy.target(entries.len(), |i| entries[i].disabled) {
                focus(ctx, entries[t].focus);
                by_pointer(ctx, Some(false));
                m.pending = None;
                m.moved = true;
            } else if strategy == FocusStrategy::None {
                m.pending = None;
            }
        }
        if !m.wraps && ui.min_rect().width() > room + 0.5 {
            m.wraps = true;
            ctx.request_discard("a menu wider than the window wraps its text");
        }
        r
    });
    m.side = side;
    m.sideways &= out.inner.is_some();
    m.held = hold;
    m.traversing = traversing;
    m.child_open = child_open;
    m.rect = out.rect;
    m.layer = Some(out.layer);
    Ran { out, close, back }
}

/// The menu keeps the focus while its items come, go and change: when the current one goes or is
/// disabled its neighbour takes over, and without any to use, focus is back `home` until one comes.
fn keep_focus(ctx: &Context, m: &mut Mem, before: &[rove::Entry], now: &[rove::Entry], child_open: bool, home: Option<Id>) {
    let focused = ctx.memory(|mm| mm.focused());
    if let Some(at) = rove::focused_in(ctx, now).filter(|&i| !now[i].disabled) {
        (m.current, m.away) = (Some(now[at].focus), 0);
        return;
    }
    if focused.is_some() && focused != home {
        m.at_home = false;
    }
    let Some(current) = m.current else {
        // A press on something in the menu that takes no focus (a disabled item, a line) took it
        // from the button.
        if let Some(home) = home.filter(|_| m.at_home && focused.is_none()) {
            focus(ctx, home);
        }
        return;
    };
    let usable = now.iter().any(|e| e.focus == current && !e.disabled);
    if usable && child_open {
        m.away = 0;
        return;
    }
    if focused.is_some_and(|f| f != current) {
        // Gone elsewhere; or what had it, in a submenu, just went: egui drops it next frame.
        m.away += 1;
        if m.away > 1 {
            m.current = None;
            return;
        }
    }
    if !usable {
        let ids = |entries: &[rove::Entry]| entries.iter().map(|e| e.focus).collect::<Vec<_>>();
        let at = before.iter().position(|e| e.focus == current).unwrap_or(0);
        m.current = menu::successor(&ids(before), at, &ids(now), |i| now[i].disabled).map(|i| now[i].focus);
        ctx.request_repaint();
    }
    if focused.is_none_or(|f| f == current) {
        if m.current.is_none() {
            m.pending = Some(FocusStrategy::First);
        }
        if let Some(to) = m.current.or(home) {
            focus(ctx, to);
            m.moved = true;
        }
    }
}

/// Did the pointer, not a key, put the focus where it is in the menus? `set` says it did or didn't.
fn by_pointer(ctx: &Context, set: Option<bool>) -> bool {
    ctx.data_mut(|d| {
        let at = d.get_temp_mut_or_default::<bool>(Id::unique("bisque::menu-by-pointer"));
        *at = set.unwrap_or(*at);
        *at
    })
}

/// Move the focus to `id`, and draw once more: it may be drawn already, without the focus.
fn focus(ctx: &Context, id: Id) {
    ctx.memory_mut(|mm| mm.request_focus(id));
    ctx.request_repaint();
}

/// How a menu's trigger was activated, other than by a mouse press (which acts on the way down):
/// its key, a tap, or a screen reader's click, expand or collapse.
fn opened_by(ctx: &Context, id: Id, activated: Option<PointerType>, open: bool) -> Option<PointerType> {
    let pressed = activated.filter(|p| !matches!(p, PointerType::Mouse | PointerType::Pen));
    pressed.or_else(|| crate::expand_requested(ctx, id, open).then_some(PointerType::Virtual))
}

/// Down/Up while focus is "home" (the trigger, a context menu's target) and the menu is open:
/// move into it.
fn home_keys(ctx: &Context, m: &mut Mem, open: &mut bool) {
    for (key, strategy) in [(Key::ArrowDown, FocusStrategy::First), (Key::ArrowUp, FocusStrategy::Last)] {
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
            *open = true;
            m.pending = Some(strategy);
        }
    }
}

/// A button that opens a menu. See the module docs.
pub struct MenuButton<'a> {
    label: String,
    disabled: bool,
    placement: Placement,
    gap: f32,
    wrap: bool,
    keep_open: bool,
    open: Option<&'a mut bool>,
    hover: Option<HoverConfig>,
}

/// A press this soon after the pointer opened the menu keeps it open (Base UI: 500 ms).
const IMPATIENT: f64 = 0.5;

impl<'a> MenuButton<'a> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// A menu button named `label` (also the menu's name).
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), disabled: false, placement: Placement::BOTTOM_START, gap: 4.0, wrap: true, keep_open: false, open: None, hover: None }
    }

    /// Bind whether it is open: set it to open the menu, on its first item, or to close it.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Resting the pointer on the button opens the menu too, and leaving both closes it
    /// ([`HoverConfig::SUBMENU`] opens as fast as a submenu). A press soon after keeps it open.
    pub fn open_on_hover(mut self, config: HoverConfig) -> Self {
        self.hover = Some(HoverConfig { mouse_only: true, ..config });
        self
    }

    /// Can't be used.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Where the menu opens (default below, start-aligned), and the gap to the button. Without room
    /// there it goes to the opposite side; from above or below it never goes beside the button.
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

    /// Show it in the plain look ([`crate::plain::menu_button`], [`crate::plain::menu`]). `menu` adds the items, with
    /// [`MenuParts::add`], or with [`crate::plain::menu_item`] what has a tick, a shortcut or a submenu.
    pub fn ui<R>(self, ui: &mut Ui, menu: impl FnOnce(&mut Ui, &mut MenuParts) -> R) -> MenuButtonOutput<R> {
        let text = self.label.clone();
        crate::plain::place_menu_button(ui, &text);
        let trigger = |ui: &mut Ui, state: &MenuButtonState| _ = crate::plain::menu_button(ui, state, text);
        self.show(ui, trigger, |ui, parts| crate::plain::menu(ui, |ui| menu(ui, parts)))
    }

    /// Show the trigger with `trigger`, and while it is open the menu with `menu`, which adds
    /// items through [`MenuParts`] (call every frame).
    pub fn show<R>(self, ui: &mut Ui, trigger: impl FnOnce(&mut Ui, &MenuButtonState), menu: impl FnOnce(&mut Ui, &mut MenuParts) -> R) -> MenuButtonOutput<R> {
        let MenuButton { label, disabled, placement, gap, wrap, keep_open, open: bound, hover } = self;
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::menu-button", &label));
        let mem_id = id.with("bisque::menu");
        let mut m = Mem::load(&ctx, mem_id);
        let asked = bound.as_deref().copied().filter(|b| *b != m.open);
        let was_open = asked.unwrap_or(m.open);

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

        let mut open = was_open;
        if asked == Some(true) {
            m.pending = Some(FocusStrategy::First);
        }
        let hover = hover.map(|config| Hover::new(id.with("bisque::menu-hover"), config));
        let mut left = false;
        if enabled {
            let (touch, now) = ctx.input(|i| (i.any_touches(), i.time));
            if crate::press::is_over(&response) && crate::press::primary_down_plain(&ctx) && !touch {
                // A mouse press toggles at once; its release must not toggle back. The pointer just
                // opened it: the press was meant to, and it stays.
                open = !open || m.hovered_at.is_some_and(|t| now - t < IMPATIENT);
                m.pending = open.then_some(FocusStrategy::None);
                m.armed = open;
                m.hovered_at = None;
                m.quiet = false;
                if let Some(h) = &hover {
                    h.set_open(&ctx, open);
                }
            } else if let Some(how) = opened_by(&ctx, id, shown.activated, open) {
                // One the pointer opened is gone into, not closed.
                open = !open || m.hovered_at.take().is_some();
                m.pending = open.then_some(FocusStrategy::for_pointer(how));
                // No on-screen keyboard until the field is tapped or a key is pressed.
                m.quiet = how == PointerType::Touch;
            }
            if response.has_focus() {
                home_keys(&ctx, &mut m, &mut open);
            }
            if let Some(h) = &hover {
                let floating = m.rect.zip(m.layer).filter(|_| open);
                let h = h.update(&ctx, &response, floating, m.side.unwrap_or(Side::Bottom), m.child_open);
                let focused = ctx.memory(|mm| mm.focused());
                if h.opened && !open {
                    open = true;
                    m.pending = Some(FocusStrategy::None);
                    (m.hovered_at, m.focus_before) = (Some(now), focused);
                } else if h.closed && open && m.hovered_at.is_some() {
                    // With the keys in use in it, the pointer wandering off doesn't close it.
                    let in_use = focused.is_some_and(|f| f != id && Some(f) != m.focus_before) && !by_pointer(&ctx, None);
                    m.hovered_at = None;
                    (open, left) = (in_use, !in_use);
                }
            }
        } else {
            open = false;
        }
        if open != m.open {
            m.typeahead.reset();
            ctx.request_repaint();
        }

        let spec = Spec {
            label: &label,
            anchor: response.rect,
            placement,
            gap,
            dropdown: true,
            trigger: Some(&response),
            came_from: None,
            wrap,
            keep_open,
            home_focused: response.has_focus(),
            armed: m.armed,
            left,
            hovered: m.hovered_at.is_some(),
            quiet: m.quiet || m.hovered_at.is_some(),
        };
        let ran = run_menu(&ctx, mem_id, &mut m, &mut open, spec, menu);
        if ctx.input(|i| i.pointer.any_released()) {
            m.armed = false;
        }
        if ran.close && open {
            open = false;
            ctx.request_repaint();
        }
        if left {
            ctx.memory_mut(|mm| match (m.focus_before, mm.focused()) {
                (Some(before), _) => mm.request_focus(before),
                (None, Some(now)) => mm.surrender_focus(now),
                (None, None) => {}
            });
        }
        if !open {
            m.pending = None;
            m.armed = false;
            m.hovered_at = None;
            if let Some(h) = hover.filter(|_| was_open) {
                h.set_open(&ctx, false);
            }
        }
        if let Some(b) = bound {
            *b = open;
        }

        let controls = ran.out.node_id.filter(|_| open);
        crate::a11y(&ctx, id, |n| {
            n.set_has_popup(if m.searches { accesskit::HasPopup::Dialog } else { accesskit::HasPopup::Menu });
            crate::write_expanded(n, open, enabled);
            if let Some(c) = controls {
                n.push_controlled(c.accesskit_id());
            }
        });
        m.open = open;
        m.store(&ctx, mem_id);
        MenuButtonOutput { response, open, inner: ran.out.inner, dismissed: ran.out.dismissed }
    }
}

/// A menu that opens on a right-click, a long press, Shift+F10 or the Menu key on a target. See
/// the module docs.
pub struct ContextMenu<'a> {
    label: String,
    disabled: bool,
    wrap: bool,
    keep_open: bool,
    open: Option<&'a mut bool>,
}

impl<'a> ContextMenu<'a> {
    /// A context menu named `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), disabled: false, wrap: true, keep_open: false, open: None }
    }

    /// Bind whether it is open: set it to open the menu at the target, on its first item, or to
    /// close it.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Never opens.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// As [`MenuButton::wrap`].
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// As [`MenuButton::keep_open`].
    pub fn keep_open(mut self, keep_open: bool) -> Self {
        self.keep_open = keep_open;
        self
    }

    /// Attach it to `target` in the plain look ([`crate::plain::menu`]). `menu` adds the items, see [`MenuParts::add`].
    pub fn ui<R>(self, target: &Response, menu: impl FnOnce(&mut Ui, &mut MenuParts) -> R) -> ContextMenuOutput<R> {
        self.show(target, |ui, parts| crate::plain::menu(ui, |ui| menu(ui, parts)))
    }

    /// Attach it to `target` (call every frame, after showing the target). A long press needs
    /// the target to sense clicks; the keys need it focusable.
    pub fn show<R>(self, target: &Response, menu: impl FnOnce(&mut Ui, &mut MenuParts) -> R) -> ContextMenuOutput<R> {
        let ContextMenu { label, disabled, wrap, keep_open, open: bound } = self;
        let ctx = target.ctx.clone();
        let mem_id = target.id.with("bisque::context-menu");
        let mut m = Mem::load(&ctx, mem_id);
        let asked = bound.as_deref().copied().filter(|b| *b != m.open);
        let mut open = asked.unwrap_or(m.open) && !disabled;
        if asked == Some(true) {
            m.anchor = Some(target.rect);
            m.pending = Some(FocusStrategy::First);
            m.typeahead.reset();
        }

        // The target offers the action to assistive technologies.
        crate::a11y(&ctx, target.id, |n| n.add_action(accesskit::Action::ShowContextMenu));
        if !disabled {
            let on_target = |p: egui::Pos2| target.interact_rect.contains(p) && ctx.layer_id_at(p).is_none_or(|l| l == target.layer_id);
            let right_click = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    Event::PointerButton { pos, button: PointerButton::Secondary, pressed: false, .. } => Some(*pos),
                    _ => None,
                })
            });
            let right_click = right_click.filter(|p| on_target(*p));
            // (Also on something inside the target.)
            let (fingers, touch) = ctx.input(|i| (i.multi_touch().is_some(), i.any_touches()));
            m.two_fingers = touch && (m.two_fingers || fingers);
            let held = target.long_touched() || ctx.interaction_snapshot(|s| s.long_touched.is_some());
            let long_press = ctx.input(|i| i.pointer.interact_pos()).filter(|p| held && !m.two_fingers && on_target(*p));
            let key = target.has_focus() && ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F10) || i.consume_key(Modifiers::NONE, Key::Menu));
            let at_action = crate::AtActions::read(&ctx, target.id).show_context_menu;
            // One inside the other: the inner one, which was shown first, takes it.
            if let Some(pos) = right_click.or(long_press).filter(|_| take(&ctx)) {
                open = true;
                m.anchor = Some(Rect::from_min_size(pos, Vec2::ZERO));
                m.pending = Some(FocusStrategy::None);
                m.typeahead.reset();
            } else if key || at_action {
                open = true;
                m.anchor = Some(target.rect);
                m.pending = Some(FocusStrategy::First);
                m.typeahead.reset();
            }
        }
        let home = target.has_focus() || ctx.memory(|mm| mm.focused()).is_none();
        if open && m.open && home {
            home_keys(&ctx, &mut m, &mut open);
        }
        if open != m.open {
            ctx.request_repaint();
        }

        let anchor = m.anchor.unwrap_or(target.rect);
        let spec = Spec {
            label: &label,
            anchor,
            placement: Placement::BOTTOM_START,
            gap: 2.0,
            dropdown: false,
            trigger: None,
            // A screen reader and the app move no focus, and a right press takes it from what had it.
            came_from: Some(target.id),
            wrap,
            keep_open,
            home_focused: open && home,
            armed: false,
            left: false,
            hovered: false,
            quiet: false,
        };
        let ran = run_menu(&ctx, mem_id, &mut m, &mut open, spec, menu);
        if ran.close && open {
            open = false;
            ctx.request_repaint();
        }
        if !open {
            m.pending = None;
        }
        if let Some(b) = bound {
            *b = open;
        }
        m.open = open;
        m.store(&ctx, mem_id);
        ContextMenuOutput { open, inner: ran.out.inner, dismissed: ran.out.dismissed }
    }
}

/// Take this frame's right-click or long press: false if a context menu did already.
fn take(ctx: &Context) -> bool {
    let frame = ctx.cumulative_frame_nr();
    let pass = ctx.current_pass_index();
    ctx.data_mut(|d| {
        let taken = d.get_temp_mut_or_default::<Option<(u64, usize)>>(Id::unique("bisque::context-taken"));
        taken.replace((frame, pass)) != Some((frame, pass))
    })
}

/// A row of menus (APG Menubar), such as an app's File, Edit, View. See the module docs.
pub struct Menubar {
    label: String,
    wrap: bool,
    vertical: bool,
    disabled: bool,
}

/// The result of [`Menubar::show`].
#[derive(Debug)]
pub struct MenubarOutput<R> {
    /// The bar's response.
    pub response: Response,
    /// Which menu is open (by its index), after this frame.
    pub open: Option<usize>,
    /// The content's return value.
    pub inner: R,
}

/// The result of [`MenubarParts::menu`].
#[derive(Debug)]
pub struct MenubarMenuOutput<R> {
    /// The menubar item's response.
    pub response: Response,
    /// Its menu is open (after this frame).
    pub open: bool,
    /// The menu content's return value, while it is shown.
    pub inner: Option<R>,
}

#[derive(Clone, Debug, Default)]
struct BarMem {
    /// The open menu's index, and its title: others may come or go before it.
    open: Option<usize>,
    title: Option<Id>,
    /// The mouse press that opened a menu is still down.
    armed: bool,
    /// The item that is the bar's Tab stop.
    last: Option<usize>,
    /// Open this menu next frame with this focus (Left/Right from inside a menu).
    switch: Option<(usize, FocusStrategy)>,
    frame: u64,
}

/// Adds menus to a menubar.
pub struct MenubarParts {
    ctx: Context,
    bar_layer: LayerId,
    mem: BarMem,
    index: usize,
    /// Left (-1) or Right (+1) from inside the open menu.
    step: Option<i32>,
    vertical: bool,
    disabled: bool,
}

impl Menubar {
    /// A menubar named `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), wrap: true, vertical: false, disabled: false }
    }

    /// One menu above the other, opening beside the bar: Up and Down move along it, Right (Left in
    /// right-to-left layouts) opens a menu and the other arrow closes it.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// None of its menus can be opened.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Left on the first menu goes to the last and Right on the last to the first (default on,
    /// as the APG).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Show it in the plain look, in a row. `content` adds the menus with [`MenubarParts::add`].
    pub fn ui<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &mut MenubarParts) -> R) -> MenubarOutput<R> {
        let across = !self.vertical;
        self.show(ui, |ui, bar| {
            ui.spacing_mut().item_spacing = Vec2::splat(2.0);
            if across {
                ui.horizontal_wrapped(|ui| content(ui, bar)).inner
            } else {
                ui.vertical(|ui| content(ui, bar)).inner
            }
        })
    }

    /// Lay out the menus with `content` (call every frame).
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &mut MenubarParts) -> R) -> MenubarOutput<R> {
        let Menubar { label, wrap, vertical, disabled } = self;
        let orientation = if vertical { Orientation::Vertical } else { Orientation::Horizontal };
        let ctx = ui.ctx().clone();
        // By name, not by place: what appears above must not take the focus from it.
        let id = crate::control::stable_id(ui, ("bisque::menubar", &label));
        let builder = UiBuilder::new().scope_id(id).sense(egui::Sense::hover());
        let inner = ui.scope_builder(builder, |ui| {
            let id = ui.response().id;
            let mem_id = id.with("bisque::menubar");
            let mut mem: BarMem = ctx.data(|d| d.get_temp(mem_id)).unwrap_or_default();
            let frame = ctx.cumulative_frame_nr();
            if mem.frame + 1 < frame {
                mem.open = None;
                mem.armed = false;
                mem.switch = None;
            }
            mem.frame = frame;
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::MenuBar);
                n.set_label(label.as_str());
                n.set_orientation(if vertical { accesskit::Orientation::Vertical } else { accesskit::Orientation::Horizontal });
            });
            let last = mem.last;
            let before = crate::rove::previous(&ctx, id);
            crate::rove::push(&ctx, id, orientation, |prev| last.filter(|&i| i < prev.len()));
            let mut parts = MenubarParts { ctx: ctx.clone(), bar_layer: ui.layer_id(), mem, index: 0, step: None, vertical, disabled };
            let r = if vertical { ui.vertical(|ui| content(ui, &mut parts)).inner } else { ui.horizontal(|ui| content(ui, &mut parts)).inner };
            let entries = crate::rove::pop(&ctx);
            let mut mem = parts.mem;
            let count = entries.len();
            let flags: Vec<bool> = entries.iter().map(|e| e.disabled).collect();

            // The one with the focus, or whose menu has it, is gone: the next one takes the focus. (The menu
            // would give it back to where it was when it opened: another title, after Left or Right.)
            crate::rove::leave_heirs(&ctx, &before, &entries);
            let mut heir = crate::rove::heir(&ctx, &before, &entries);
            if mem.open.is_some() && !entries.iter().any(|e| Some(e.focus) == mem.title) {
                mem.open = None;
                let off_bar = ctx.memory(|m| m.focused()).and_then(|f| crate::host::layer_of(&ctx, f)).is_some_and(|l| l != parts.bar_layer);
                let gone = before.iter().position(|e| Some(e.focus) == mem.title).filter(|_| off_bar);
                heir = heir.or(gone.and_then(|g| crate::rove::neighbour(&before, g, &entries)));
            }
            if let Some(t) = heir {
                ctx.memory_mut(|m| m.request_focus(entries[t].focus));
                mem.last = Some(t);
                ctx.request_repaint();
            }

            // Arrows on the bar: move; with a menu open, open the one moved to (APG).
            let rover = Roving { orientation, wrap: if wrap { Wrap::Wrap } else { Wrap::Stop }, direction: crate::locale(&ctx).dir() };
            if let Some(t) = crate::rove::navigate(&ctx, &entries, rover) {
                ctx.memory_mut(|m| m.request_focus(entries[t].focus));
                mem.last = Some(t);
                if mem.open.is_some() {
                    mem.open = None;
                    mem.switch = Some((t, FocusStrategy::None));
                }
            } else if let Some(f) = crate::rove::focused_in(&ctx, &entries) {
                mem.last = Some(f);
            }
            // Left/Right from inside the open menu: the neighbouring menu, on its first item.
            if let (Some(step), Some(from)) = (parts.step, mem.open) {
                if let Some(to) = neighbour(from, step, count, wrap, |i| flags[i]) {
                    mem.open = None;
                    mem.last = Some(to);
                    mem.switch = Some((to, FocusStrategy::First));
                    ctx.request_repaint();
                }
            }
            if ctx.input(|i| i.pointer.any_released()) {
                mem.armed = false;
            }
            let open = mem.open.or(mem.switch.map(|(i, _)| i));
            ctx.data_mut(|d| d.insert_temp(mem_id, mem));
            (id, open, r)
        });
        let response = inner.response;
        let (id, open, r) = inner.inner;
        let rect = response.rect;
        crate::a11y(&ctx, id, |n| n.set_bounds(crate::bounds(rect)));
        MenubarOutput { response, open, inner: r }
    }
}

/// The next enabled index from `from` by `step`, wrapping or not.
fn neighbour(from: usize, step: i32, count: usize, wrap: bool, disabled: impl Fn(usize) -> bool) -> Option<usize> {
    let mut at = from as i64;
    for _ in 0..count {
        at += step as i64;
        if at < 0 || at >= count as i64 {
            if !wrap {
                return None;
            }
            at = at.rem_euclid(count as i64);
        }
        let i = at as usize;
        if i == from {
            return None;
        }
        if !disabled(i) {
            return Some(i);
        }
    }
    None
}

impl MenubarParts {
    /// A menu in the plain look ([`crate::plain::bar_item`], [`crate::plain::menu`]).
    pub fn add<R>(&mut self, ui: &mut Ui, label: &str, menu: impl FnOnce(&mut Ui, &mut MenuParts) -> R) -> MenubarMenuOutput<R> {
        crate::plain::place_bar_item(ui, label);
        let item = |ui: &mut Ui, state: &MenuButtonState| _ = crate::plain::bar_item(ui, state, label);
        self.menu(ui, label, false, item, |ui, parts| crate::plain::menu(ui, |ui| menu(ui, parts)))
    }

    /// A menu in the bar: `trigger` draws its item, `menu` adds its items.
    pub fn menu<R>(
        &mut self,
        ui: &mut Ui,
        label: impl Into<String>,
        disabled: bool,
        trigger: impl FnOnce(&mut Ui, &MenuButtonState),
        menu: impl FnOnce(&mut Ui, &mut MenuParts) -> R,
    ) -> MenubarMenuOutput<R> {
        let label = label.into();
        let disabled = disabled || self.disabled;
        let ctx = self.ctx.clone();
        let index = self.index;
        self.index += 1;
        let id = crate::control::stable_id(ui, ("bisque::menubar-item", &label));
        let mem_id = id.with("bisque::menu");
        let mut m = Mem::load(&ctx, mem_id);
        let rtl = crate::locale(&ctx).is_rtl();
        let inline_end = if rtl { Key::ArrowLeft } else { Key::ArrowRight };
        if let Some((i, strategy)) = self.mem.switch.filter(|(i, _)| *i == index) {
            (self.mem.open, self.mem.title) = (Some(i), Some(id));
            self.mem.switch = None;
            m.pending = Some(strategy);
            m.typeahead.reset();
            if strategy == FocusStrategy::None {
                ctx.memory_mut(|mm| mm.request_focus(id));
            }
        }
        let is_open = |mem: &BarMem| mem.open.is_some() && mem.title == Some(id);
        let was_open = is_open(&self.mem);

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
        response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, enabled, &label));

        let mut open = was_open;
        if enabled {
            let (touch, moved) = ctx.input(|i| (i.any_touches(), i.pointer.delta() != Vec2::ZERO));
            let over = crate::press::is_over(&response);
            if over && crate::press::primary_down_plain(&ctx) && !touch {
                open = !open;
                m.pending = open.then_some(FocusStrategy::None);
                self.mem.armed = open;
            } else if let Some(how) = opened_by(&ctx, id, shown.activated, open) {
                open = !open;
                m.pending = open.then_some(FocusStrategy::for_pointer(how));
            } else if over && moved && !touch && !open && self.mem.open.is_some() {
                // A menu of the bar is open: the pointer moving onto another item switches to it.
                open = true;
                m.pending = Some(FocusStrategy::None);
                response.request_focus();
            }
            if response.has_focus() {
                if !self.vertical {
                    home_keys(&ctx, &mut m, &mut open);
                } else if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, inline_end)) {
                    open = true;
                    m.pending = Some(FocusStrategy::First);
                }
            }
        } else {
            open = false;
        }
        if open {
            (self.mem.open, self.mem.title) = (Some(index), Some(id));
        } else if is_open(&self.mem) {
            self.mem.open = None;
        }
        if open != was_open {
            m.typeahead.reset();
            ctx.request_repaint();
        }

        let spec = Spec {
            label: &label,
            anchor: response.rect,
            placement: match (self.vertical, rtl) {
                (false, _) => Placement::BOTTOM_START,
                (true, false) => Placement::RIGHT_START,
                (true, true) => Placement::LEFT_START,
            },
            gap: 2.0,
            dropdown: true,
            trigger: Some(&response),
            came_from: None,
            wrap: true,
            keep_open: false,
            home_focused: response.has_focus(),
            armed: self.mem.armed,
            left: false,
            hovered: false,
            quiet: false,
        };
        let ran = run_menu(&ctx, mem_id, &mut m, &mut open, spec, menu);
        if ran.close && open {
            open = false;
            ctx.request_repaint();
        }
        let back = open && ran.back && self.vertical;
        if back {
            open = false;
            ctx.request_repaint();
        } else if open && ran.back {
            self.step = Some(-1);
        }
        // Right on an item without a submenu (anywhere in this menu's chain) goes to the next
        // menu; a submenu item has already taken it.
        let focus_off_bar = ctx.memory(|mm| mm.focused()).and_then(|f| crate::host::layer_of(&ctx, f)).is_some_and(|l| l != self.bar_layer);
        if open && focus_off_bar && !self.vertical && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, inline_end)) {
            self.step = Some(1);
        }
        if !open {
            m.pending = None;
            if is_open(&self.mem) {
                self.mem.open = None;
            }
        }
        // Closed by a choice or Escape: focus goes to this menu's bar item, not to where it was
        // when the menu opened (another menu's item when it came by Left/Right). Tab and a press
        // outside send focus elsewhere on purpose.
        if was_open && !open && (back || ran.close || ran.out.dismissed == Some(DismissReason::Escape)) {
            ctx.memory_mut(|mm| mm.request_focus(id));
        }

        let controls = ran.out.node_id.filter(|_| open);
        crate::a11y(&ctx, id, |n| {
            n.set_has_popup(if m.searches { accesskit::HasPopup::Dialog } else { accesskit::HasPopup::Menu });
            crate::write_expanded(n, open, enabled);
            if let Some(c) = controls {
                n.push_controlled(c.accesskit_id());
            }
        });
        m.open = open;
        m.store(&ctx, mem_id);
        MenubarMenuOutput { response, open, inner: ran.out.inner }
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
    /// The app's, for what it draws in an item; items have none between them.
    spacing: Vec2,
    labels: Vec<String>,
    close: bool,
    keep_open: bool,
    armed: bool,
    hovered: bool,
    /// The next item's index; after the last one, the set size.
    index: usize,
    /// The pointer was on its way to an open submenu last frame (items above the submenu's
    /// item are drawn before it knows this frame): items don't take focus from hovering.
    hold_hover: bool,
    /// The pointer just stopped heading for a submenu (it rested, or turned away): the item
    /// under it takes focus without waiting for it to move again.
    resume_hover: bool,
    /// Reported up: the pointer is on its way to a submenu of this menu; one is open.
    traversing: bool,
    child_open: bool,
    find: Find,
    /// The items, last frame.
    prev: Vec<Entry>,
    /// The highest the menu can be.
    limit: f32,
    /// The height of the highest item.
    row: f32,
    label: String,
    back: bool,
}

impl Find {
    /// The current item after the items were drawn: the first match after typing, and a neighbour
    /// when it went or was disabled.
    fn settle(&mut self, ctx: &Context, field: Id, before: &[Entry], now: &[Entry]) {
        let first = now.iter().find(|e| !e.disabled).map(|e| e.focus);
        if std::mem::take(&mut self.first) {
            self.active = first;
            ctx.request_repaint();
        } else if let Some(active) = self.active.filter(|a| !now.iter().any(|e| e.focus == *a && !e.disabled)) {
            let ids = |entries: &[Entry]| entries.iter().map(|e| e.focus).collect::<Vec<_>>();
            let at = before.iter().position(|e| e.focus == active).unwrap_or(0);
            self.active = menu::successor(&ids(before), at, &ids(now), |i| now[i].disabled).map(|i| now[i].focus);
            ctx.request_repaint();
        }
        (self.enter, self.into) = (false, false);
        let active = self.active;
        crate::a11y(ctx, field, |n| match active {
            Some(a) => n.set_active_descendant(a.accesskit_id()),
            None => n.clear_active_descendant(),
        });
    }

    /// The keys the menu takes before the field sees them. Returns whether a submenu closes.
    fn keys(&mut self, ctx: &Context, field: Id, prev: &[Entry]) -> bool {
        let rtl = crate::locale(ctx).is_rtl();
        let (end, start) = if rtl { (Key::ArrowLeft, Key::ArrowRight) } else { (Key::ArrowRight, Key::ArrowLeft) };
        let mut back = false;
        // Exactly: with Shift they select text (egui's `consume_key` lets Shift through).
        let take = |key| take_exact(ctx, Modifiers::NONE, key);
        for (key, step) in [(Key::ArrowDown, 1), (Key::ArrowUp, -1)] {
            while take(key) {
                self.active = step_from(self.active, step, prev);
                by_pointer(ctx, Some(false));
            }
        }
        self.enter = take(Key::Enter) && self.active.is_some();
        if self.query.is_empty() && self.active.is_some() {
            if take(Key::Home) {
                self.active = step_from(None, 1, prev);
            }
            if take(Key::End) {
                self.active = step_from(None, -1, prev);
            }
        }
        let count = self.query.chars().count();
        if self.active.is_some() && self.active_opens && crate::combobox::caret_at(ctx, field, count) && take(end) {
            self.into = true;
        }
        if crate::combobox::caret_at(ctx, field, 0) && take(start) {
            back = true;
        }
        back
    }
}

/// Take a press of `key` with exactly these modifiers.
fn take_exact(ctx: &Context, with: Modifiers, key: Key) -> bool {
    ctx.input_mut(|i| {
        let at = i.events.iter().position(|e| matches!(e, Event::Key { key: k, pressed: true, modifiers, .. } if *k == key && modifiers.matches_exact(with)));
        at.map(|at| i.events.remove(at)).is_some()
    })
}

/// The next item that can be used, from `active` or from the field (before the first, after the
/// last); past the end it is the field again.
fn step_from(active: Option<Id>, step: isize, items: &[Entry]) -> Option<Id> {
    let len = items.len() as isize;
    let from = active.and_then(|a| items.iter().position(|e| e.focus == a)).map(|i| i as isize);
    let mut at = from.unwrap_or(if step > 0 { -1 } else { len }) + step;
    while (0..len).contains(&at) {
        let e = &items[at as usize];
        if !e.disabled {
            return Some(e.focus);
        }
        at += step;
    }
    None
}

/// One item's control, before it is an action or a submenu.
struct Shown<R> {
    response: Response,
    activated: Option<PointerType>,
    released_here: bool,
    inner: R,
}

impl MenuParts {
    /// An action in the plain look ([`crate::plain::menu_item`]). True when it is chosen.
    pub fn add(&mut self, ui: &mut Ui, label: &str) -> bool {
        self.item(ui, label, false, |ui, state| crate::plain::menu_item(ui, state, label, "")).chosen.is_some()
    }

    /// An item that is on or off, in the plain look. True when it is chosen.
    pub fn add_checkbox(&mut self, ui: &mut Ui, checked: &mut bool, label: &str) -> bool {
        self.checkbox(ui, checked, label, false, |ui, state| crate::plain::menu_item(ui, state, label, "")).chosen.is_some()
    }

    /// One item of several of which one is on, in the plain look: on while `value` is `key`. True when it is chosen.
    pub fn add_radio<K: PartialEq + Clone>(&mut self, ui: &mut Ui, value: &mut K, key: K, label: &str) -> bool {
        self.radio(ui, value, key, label, false, |ui, state| crate::plain::menu_item(ui, state, label, "")).chosen.is_some()
    }

    /// An item that opens a menu beside it, in the plain look.
    pub fn add_menu<R>(&mut self, ui: &mut Ui, label: &str, menu: impl FnOnce(&mut Ui, &mut MenuParts) -> R) -> SubmenuOutput<R> {
        let item = |ui: &mut Ui, state: &MenuItemState| _ = crate::plain::menu_item(ui, state, label, "");
        self.submenu(ui, label, false, item, |ui, parts| crate::plain::menu(ui, |ui| menu(ui, parts)))
    }

    /// A line between items, in the plain look.
    pub fn add_separator(&mut self, ui: &mut Ui) {
        self.separator(ui, crate::plain::separator);
    }

    /// An action.
    pub fn item<R>(&mut self, ui: &mut Ui, label: impl Into<String>, disabled: bool, content: impl FnOnce(&mut Ui, &MenuItemState) -> R) -> MenuItemOutput<R> {
        self.choice(ui, label.into(), disabled, ItemKind::Action, None, content)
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
        let out = self.choice(ui, label.into(), disabled, ItemKind::Checkbox, Some(*checked), content);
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
        let out = self.choice(ui, label.into(), disabled, ItemKind::Radio, Some(*value == key), content);
        if out.chosen.is_some() {
            *value = key;
        }
        out
    }

    /// An item that opens a submenu at its side: `content` draws the item, `menu` adds the
    /// submenu's items.
    pub fn submenu<R>(
        &mut self,
        ui: &mut Ui,
        label: impl Into<String>,
        disabled: bool,
        content: impl FnOnce(&mut Ui, &MenuItemState),
        menu: impl FnOnce(&mut Ui, &mut MenuParts) -> R,
    ) -> SubmenuOutput<R> {
        let label = label.into();
        let ctx = self.ctx.clone();
        let item_id = crate::control::stable_id(ui, ("bisque::menu-item", &label));
        let mem_id = item_id.with("bisque::submenu");
        let mut m = Mem::load(&ctx, mem_id);
        let was_open = m.open;
        let shown = self.control(ui, item_id, &label, disabled, None, Some(was_open), content);
        let response = shown.response;
        let enabled = !disabled && response.enabled();
        let rtl = crate::locale(&ctx).is_rtl();
        let hover = Hover::new(item_id, HoverConfig::SUBMENU);

        let mut open = m.open;
        if enabled {
            let asked = crate::expand_requested(&ctx, item_id, was_open);
            if let Some(how) = shown.activated.or((asked && !was_open).then_some(PointerType::Virtual)) {
                // Enter, Space, a click: open (not choose). A click leaves focus on the item.
                open = true;
                if let Some(field) = self.find.id {
                    self.find.active = Some(item_id);
                    if self.find.held && ctx.memory(|mm| mm.focused().is_none()) {
                        // The press took it: back before the submenu opens, which would close if
                        // the focus came to the field after that.
                        focus(&ctx, field);
                    }
                } else if !response.has_focus() {
                    // A screen reader can open it from anywhere: closing it comes back here.
                    response.request_focus();
                }
                m.quiet = how == PointerType::Touch;
                m.pending = Some(FocusStrategy::for_pointer(how));
                hover.set_open(&ctx, true);
            }
            let inline_end = if rtl { Key::ArrowLeft } else { Key::ArrowRight };
            let into = self.find.active == Some(item_id) && std::mem::take(&mut self.find.into);
            if into || response.has_focus() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, inline_end)) {
                open = true;
                m.pending = Some(FocusStrategy::First);
                hover.set_open(&ctx, true);
            }
            let floating = m.rect.zip(m.layer).filter(|_| open);
            let side = m.side.unwrap_or(if rtl { Side::Left } else { Side::Right });
            let h = hover.update(&ctx, &response, floating, side, m.child_open);
            if h.opened && !open {
                open = true;
                m.pending = Some(FocusStrategy::None);
                m.quiet = true;
                // The pointer opened it: the item is current.
                if self.find.id.is_some() {
                    self.find.active = Some(item_id);
                } else if !response.has_focus() {
                    response.request_focus();
                }
            }
            let focus_inside = m.layer.is_some_and(|l| ctx.memory(|mm| mm.focused()).and_then(|f| crate::host::layer_of(&ctx, f)) == Some(l));
            if h.closed && open {
                if focus_inside && !(self.hovered && by_pointer(&ctx, None)) {
                    // The keyboard is in it: the pointer wandering off doesn't close it.
                    hover.set_open(&ctx, true);
                } else {
                    open = false;
                }
            }
            if asked && was_open {
                open = false;
                hover.set_open(&ctx, false);
            }
            self.traversing |= h.traversing && open;
        } else {
            open = false;
        }
        if open != m.open {
            m.typeahead.reset();
            ctx.request_repaint();
        }

        let placement = if rtl { Placement::LEFT_START } else { Placement::RIGHT_START };
        let spec = Spec {
            label: &label,
            anchor: response.rect,
            placement,
            gap: 2.0,
            dropdown: false,
            trigger: Some(&response),
            came_from: None,
            wrap: true,
            keep_open: self.keep_open,
            home_focused: false,
            armed: self.armed,
            left: false,
            hovered: self.hovered,
            quiet: m.quiet,
        };
        let ran = run_menu(&ctx, mem_id, &mut m, &mut open, spec, menu);
        if ran.close && open {
            // An item inside was chosen: every menu closes.
            open = false;
            self.close = true;
        }
        if ran.back && open {
            open = false;
            hover.set_open(&ctx, false);
        }
        if !open {
            m.pending = None;
            if was_open {
                hover.set_open(&ctx, false);
            }
        }
        self.child_open |= open;

        let controls = ran.out.node_id.filter(|_| open);
        crate::a11y(&ctx, item_id, |n| {
            n.set_has_popup(if m.searches { accesskit::HasPopup::Dialog } else { accesskit::HasPopup::Menu });
            crate::write_expanded(n, open, enabled);
            if let Some(c) = controls {
                n.push_controlled(c.accesskit_id());
            }
        });
        m.open = open;
        m.store(&ctx, mem_id);
        SubmenuOutput { response, open, inner: ran.out.inner }
    }

    /// A search field above the items, which `items` adds: skip the ones [`MenuParts::matches`]
    /// says no to. The field has the focus while Up and Down move through the items, Enter chooses
    /// the current one, and typing makes the first match current. `field` lays out the
    /// [`TextEdit`] it gets: give it your hint, frame and font, not another id.
    pub fn search<R>(&mut self, ui: &mut Ui, field: impl FnOnce(&mut Ui, TextEdit<'_>) -> Response, items: impl FnOnce(&mut Ui, &mut Self) -> R) -> R {
        let ctx = self.ctx.clone();
        let id = crate::control::stable_id(ui, "bisque::menu-search");
        let top = ui.cursor().top();
        self.find.id = Some(id);
        let focused = ctx.memory(|m| m.has_focus(id));
        let busy = crate::composing(&ctx, &mut self.find.composing);
        if focused {
            let later = std::mem::take(&mut self.find.later);
            ctx.input_mut(|i| drop(i.events.splice(0..0, later)));
            if busy {
                // They choose among the candidates.
                ctx.input_mut(|i| i.events.retain(|e| !matches!(e, Event::Key { pressed: true, .. })));
            } else {
                self.back |= self.find.keys(&ctx, id, &self.prev);
            }
        }
        let before = self.find.query.trim().to_owned();
        let in_text = focused && !crate::combobox::caret_at(&ctx, id, self.find.query.chars().count());
        let keys = EventFilter { horizontal_arrows: true, vertical_arrows: true, escape: true, ..Default::default() };
        crate::host::keep_keys(&ctx, id, keys);
        let edit = TextEdit::singleline(&mut self.find.query)
            .align(egui::Align2::LEFT_CENTER)
            .id(id)
            .return_key(None::<egui::KeyboardShortcut>)
            .desired_width(f32::INFINITY)
            .event_filter(keys);
        let response = field(ui, edit);
        if in_text {
            // It moved the caret: not on to the next menu of a menubar as well.
            let end = if crate::locale(&ctx).is_rtl() { Key::ArrowLeft } else { Key::ArrowRight };
            while take_exact(&ctx, Modifiers::NONE, end) {}
        }
        let query = self.find.query.trim();
        if query != before {
            self.find.active = None;
            self.find.first = !query.is_empty();
            by_pointer(&ctx, Some(false));
        }
        let name = crate::locale(&ctx).text().search().into_owned();
        crate::a11y(&ctx, id, |n| {
            n.set_role(Role::SearchInput);
            n.set_label(name);
            n.set_auto_complete(accesskit::AutoComplete::List);
            n.set_bounds(crate::bounds(response.rect));
        });
        // The field stays in view: only the items scroll.
        let used = ui.cursor().top() - top;
        let limit = if ui.is_sizing_pass() { f32::INFINITY } else { (self.limit - used - self.find.around).max(0.0) };
        let area = egui::ScrollArea::vertical().id_salt("bisque::menu-found").max_height(limit).min_scrolled_height(limit);
        let label = self.label.clone();
        let builder = UiBuilder::new().id_salt("bisque::menu-list").accessibility_role(Role::Menu).accessibility_label(label);
        let shown = area.show(ui, |ui| {
            let list = ui.scope_builder(builder, |ui| {
                let inner = items(ui, self);
                crate::place_of(ui);
                inner
            });
            list.inner
        });
        self.find.field = used;
        self.find.height = used + shown.inner_rect.height();
        self.find.hidden = (shown.content_size.y - shown.inner_rect.height()).max(0.0);
        shown.inner
    }

    /// Does an item with this label match what was typed (every word of it, in any case, with or
    /// without accents)? Always, without a search field or a query.
    pub fn matches(&self, label: &str) -> bool {
        let query = self.find.query.trim();
        query.is_empty() || bisque_core::collection::contains_words(label, query)
    }

    /// What was typed in the search field, for a matching of your own.
    pub fn query(&self) -> &str {
        self.find.query.trim()
    }

    /// A labelled group of items (radio items that belong together, a section).
    pub fn group<R>(&mut self, ui: &mut Ui, label: impl Into<String>, add: impl FnOnce(&mut Ui, &mut Self) -> R) -> R {
        let label = label.into();
        let builder = UiBuilder::new().id_salt(("bisque::menu-group", &label)).accessibility_role(Role::Group).accessibility_label(label);
        let shown = ui.scope_builder(builder, |ui| {
            let inner = add(ui, self);
            crate::place_of(ui);
            inner
        });
        shown.inner
    }

    /// A separator between items (`content` draws it).
    pub fn separator(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
        crate::Separator::new().show(ui, content);
    }

    /// Close the menu (from your own content).
    pub fn close(&mut self) {
        self.close = true;
    }

    fn choice<R>(
        &mut self,
        ui: &mut Ui,
        label: String,
        disabled: bool,
        kind: ItemKind,
        checked: Option<bool>,
        content: impl FnOnce(&mut Ui, &MenuItemState) -> R,
    ) -> MenuItemOutput<R> {
        let id = crate::control::stable_id(ui, ("bisque::menu-item", &label));
        let role = match kind {
            ItemKind::Action => Role::MenuItem,
            ItemKind::Checkbox => Role::MenuItemCheckBox,
            ItemKind::Radio => Role::MenuItemRadio,
        };
        let shown = self.control(ui, id, &label, disabled, checked, None, content);
        let ctx = &self.ctx;
        let mut chosen = shown.activated;
        // Released here after pressing the trigger: the press-drag-release gesture.
        if chosen.is_none() && shown.released_here {
            chosen = Some(PointerType::Mouse);
        }
        if let Some(how) = chosen {
            let by_space = how == PointerType::Keyboard && ctx.input(|i| i.key_released(Key::Space));
            if menu::closes_on_choose(kind, by_space, self.keep_open) {
                self.close = true;
            }
        }
        crate::a11y(ctx, shown.response.id, |n| {
            n.set_role(role);
            if let Some(c) = checked {
                n.set_toggled(if c { accesskit::Toggled::True } else { accesskit::Toggled::False });
            }
        });
        MenuItemOutput { response: shown.response, chosen, inner: shown.inner }
    }

    /// The control every item is: press machine, hover focus, the drag release, the name and
    /// the position in the set.
    #[allow(clippy::too_many_arguments)]
    fn control<R>(
        &mut self,
        ui: &mut Ui,
        id: Id,
        label: &str,
        disabled: bool,
        checked: Option<bool>,
        expanded: Option<bool>,
        content: impl FnOnce(&mut Ui, &MenuItemState) -> R,
    ) -> Shown<R> {
        let field = self.find.id;
        let active = field.is_some() && self.find.active == Some(id);
        let state = |c: crate::ControlState, _| MenuItemState {
            highlighted: c.focused || active || expanded == Some(true),
            hovered: c.hovered,
            pressed: c.pressed,
            focus_visible: c.focus_visible,
            disabled: c.disabled,
            checked,
            expanded,
        };
        let spacing = self.spacing;
        let content = |ui: &mut Ui, state: &MenuItemState| {
            ui.spacing_mut().item_spacing = spacing;
            content(ui, state)
        };
        let shown = crate::control::show_with_id(ui, id, disabled, true, PressConfig::BUTTON, state, content);
        let response = shown.response;
        let enabled = !disabled && response.enabled();
        let ctx = &self.ctx;
        let over = crate::press::is_over(&response);
        let released_here = enabled && self.armed && over && ctx.input(|i| i.pointer.primary_released());
        // The pointer moving onto an item makes it current (not on a touch screen, not while the
        // pointer rests where the menu opened, and not on its way to an open submenu).
        if enabled
            && over
            && !self.hold_hover
            && !self.traversing
            && !response.has_focus()
            && !active
            && ctx.input(|i| (i.pointer.delta() != Vec2::ZERO || self.resume_hover) && !i.any_touches())
        {
            response.request_focus();
            by_pointer(ctx, Some(true));
        }
        self.find.over |= over;
        if active && over && ctx.input(|i| i.pointer.delta() != Vec2::ZERO && !i.any_touches()) {
            // Typing made it current; now it is the pointer's, which clears it when it leaves.
            by_pointer(ctx, Some(true));
        }
        let mut activated = shown.activated;
        if let Some(field) = field.filter(|_| enabled) {
            // The field keeps the focus: whatever gives it to an item makes that one current.
            if ctx.memory(|m| m.has_focus(id)) {
                self.find.active = Some(id);
                focus(ctx, field);
            }
            if self.find.active == Some(id) {
                self.find.active_opens = expanded.is_some();
            }
            if active && std::mem::take(&mut self.find.enter) {
                activated = Some(PointerType::Keyboard);
            }
            if self.find.active == Some(id) {
                crate::reveal_item(ui, field, id, response.rect);
            }
        }
        response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, enabled, label));
        let index = self.index;
        crate::a11y(ctx, response.id, |n| n.set_position_in_set(index));
        self.index += 1;
        self.labels.push(label.to_owned());
        self.row = self.row.max(response.rect.height());
        Shown { response, activated, released_here, inner: shown.inner }
    }
}
