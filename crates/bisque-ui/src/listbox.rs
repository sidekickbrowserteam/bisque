//! ListBox: a list of options to choose one or several from (APG Listbox; React Aria `ListBox`).
//!
//! Behavior is [`bisque_core::listbox`]; this module wires it to egui:
//!
//! - The **list** is the one Tab stop and holds keyboard focus. The current option is its
//!   `active_descendant` (APG), so options can be virtualized and never steal focus.
//! - **Single** selection binds an `Option<K>`, **multiple** a [`Selection<K>`]; [`ListBox::action`]
//!   makes a list whose options only do something.
//! - **Toggle** (default): a press or Space selects or deselects, arrows only move. **Replace**
//!   ([`ListBox::follow_focus`], as in file managers): moving selects, Ctrl moves without
//!   selecting, Ctrl+click toggles, Shift selects a range.
//! - A press selects on release (WCAG 2.5.2); a finger that scrolls the list selects nothing.
//! - [`ListBox::show`] lays every option out as you draw it; [`ListBox::show_rows`] scrolls rows of
//!   one height and lays out only those in view, for long lists.
//!
//! Give it a [`Collection`] you keep between frames: building one indexes every key.

use std::hash::Hash;

use bisque_core::listbox::{self as machine, Entry, Key as LKey, Outcome, Props};
use bisque_core::navigation::Wrap;
use bisque_core::press::PressConfig;
use bisque_core::selection::Modifiers as SelectModifiers;
use bisque_core::{Collection, Item, PointerType, Selection, SelectionBehavior, SelectionConfig, SelectionMode};
use egui::{accesskit, Context, Event, Id, Key, Modifiers, Pos2, Rect, Response, ScrollArea, Sense, Ui, UiBuilder, Vec2};

use crate::radio::Orientation;

/// What one option looks like right now, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListOptionState {
    /// It is the current option and the list has keyboard focus: keys act on it.
    pub active: bool,
    /// Show a focus ring on it.
    pub focus_visible: bool,
    /// It is selected.
    pub selected: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// It is being pressed.
    pub pressed: bool,
    /// It can't be chosen.
    pub disabled: bool,
}

/// What [`ListBox::show`] returns.
#[derive(Debug)]
pub struct ListBoxOutput<K> {
    /// The list's response (it holds the keyboard focus).
    pub response: Response,
    /// The selection changed this frame (already written to your value), and how.
    pub changed: Option<PointerType>,
    /// Run this option's action.
    pub action: Option<(K, PointerType)>,
    /// The current option.
    pub active: Option<K>,
    /// This option was pressed or chosen by key, also when that changed nothing.
    pub pressed: Option<(K, PointerType)>,
    /// The current option can be seen in the list.
    pub(crate) in_view: bool,
}

/// How a list behaves in a popup that opens for it ([`crate::Select`]), or under a field that is always
/// there ([`crate::SearchList`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct InPopup {
    /// It opened just now: start here.
    pub entry: Option<Entry>,
    /// Keyboard focus is still on the trigger: its keys are the list's already.
    pub home: bool,
    /// The mouse press that opened it is still down: releasing it on an option chooses it.
    pub armed: bool,
    /// A search field holds the keyboard focus for the list, and has the active descendant.
    pub field: Option<Id>,
    /// Bring the current option into view.
    pub reveal: bool,
    /// The choice can be looked at, not changed.
    pub read_only: bool,
    /// It is part of the page, which scrolls to it only when it has the focus.
    pub in_page: bool,
}

pub(crate) enum Value<'a, K: Eq + Hash> {
    None,
    Single(&'a mut Option<K>),
    Multiple(&'a mut Selection<K>),
}

impl<K: Clone + Eq + Hash> Value<'_, K> {
    pub(crate) fn mode(&self) -> SelectionMode {
        match self {
            Value::None => SelectionMode::None,
            Value::Single(_) => SelectionMode::Single,
            Value::Multiple(_) => SelectionMode::Multiple,
        }
    }

    pub(crate) fn take(&mut self) -> Selection<K> {
        match self {
            Value::None => Selection::new(),
            Value::Single(v) => Selection::from_keys((*v).clone()),
            Value::Multiple(s) => std::mem::take(*s),
        }
    }

    pub(crate) fn store(self, selection: Selection<K>, changed: bool, items: &Collection<K>, config: &SelectionConfig) {
        match self {
            Value::None => {}
            Value::Single(v) => {
                if changed {
                    *v = selection.first_selected(items, config).cloned();
                }
            }
            // Also when only the anchor moved: the next Shift range starts there.
            Value::Multiple(s) => *s = selection,
        }
    }
}

/// A row wider than its list.
#[derive(Clone, Copy, PartialEq)]
struct Wide {
    width: f32,
    row: usize,
}

/// Draws a section's heading from its title.
pub(crate) type Heading<'a> = Box<dyn FnMut(&mut Ui, &str) + 'a>;

/// A headless listbox. See the module docs.
pub struct ListBox<'a, K: Eq + Hash> {
    label: String,
    items: &'a Collection<K>,
    value: Value<'a, K>,
    behavior: SelectionBehavior,
    disallow_empty: bool,
    actions: bool,
    wrap: Wrap,
    disabled: bool,
    orientation: Orientation,
    keep_on_escape: bool,
    heading: Option<Heading<'a>>,
    popup: Option<InPopup>,
}

#[derive(Clone)]
struct Mem<K> {
    list: machine::ListBox<K>,
    focused: bool,
    page: usize,
    scroll: f32,
    /// The widest row, if it is wider than the list, and how far the list is scrolled sideways.
    wide: Option<Wide>,
    side: f32,
    /// Scroll there.
    to_side: bool,
    /// The bar for it comes or goes: the current option stays in view.
    keep: bool,
    /// See [`crate::hold_scroll`].
    hold: bool,
    /// The finger on the list moved: it scrolls, and lifting it selects nothing.
    dragged: bool,
}

/// egui decides a press is a drag beyond this many points (`InputOptions::max_click_dist`).
const TAP_SLOP: f32 = 6.0;

/// What the options report while they are laid out.
struct Pass<K> {
    pressed: Option<(K, PointerType)>,
    at_focus: Option<K>,
    hovered: Option<K>,
    /// The current option's rectangle, if it was laid out.
    active_rect: Option<Rect>,
    active_in_view: bool,
    /// How many options are in view.
    in_view: usize,
}

/// What every option needs to know.
struct Env<'e, K: Eq + Hash> {
    ctx: Context,
    /// The app's, for what it draws in a row; rows themselves have none between them.
    spacing: Vec2,
    id: Id,
    items: &'e Collection<K>,
    config: SelectionConfig,
    selection: &'e Selection<K>,
    active: Option<K>,
    focused: bool,
    ring: bool,
    disabled: bool,
    /// An option the mouse is released on is chosen, wherever it was pressed.
    armed: bool,
    /// It opens: the current option goes to the middle.
    opening: bool,
    /// Hovering moves the current option, and the pointer moved.
    follow_pointer: bool,
    /// Left and Right are free to scroll it sideways.
    sideways: bool,
    /// See [`InPopup::in_page`].
    in_page: bool,
}

impl<'a, K> ListBox<'a, K>
where
    K: Clone + Eq + Hash + std::fmt::Debug + Send + Sync + 'static,
{
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    fn of(label: impl Into<String>, items: &'a Collection<K>, value: Value<'a, K>) -> Self {
        Self {
            label: label.into(),
            items,
            value,
            behavior: SelectionBehavior::Toggle,
            disallow_empty: false,
            actions: false,
            wrap: Wrap::Stop,
            disabled: false,
            orientation: Orientation::Vertical,
            keep_on_escape: false,
            heading: None,
            popup: None,
        }
    }

    /// A list named `label` choosing at most one of `items`.
    pub fn single(label: impl Into<String>, items: &'a Collection<K>, value: &'a mut Option<K>) -> Self {
        Self::of(label, items, Value::Single(value))
    }

    /// A list named `label` choosing any number of `items`.
    pub fn multiple(label: impl Into<String>, items: &'a Collection<K>, value: &'a mut Selection<K>) -> Self {
        Self::of(label, items, Value::Multiple(value))
    }

    /// A list whose options can't be selected, only pressed: see [`ListBoxOutput::action`].
    pub fn action(label: impl Into<String>, items: &'a Collection<K>) -> Self {
        Self::of(label, items, Value::None)
    }

    /// Moving with the keyboard selects ("selection follows focus"), and in a multiple list a
    /// plain press selects only the pressed option (file managers). Off by default: the APG warns
    /// that it can get in the way of screen-reader users.
    pub fn follow_focus(mut self, follow: bool) -> Self {
        self.behavior = if follow { SelectionBehavior::Replace } else { SelectionBehavior::Toggle };
        self
    }

    /// Never let the last selected option be deselected.
    pub fn disallow_empty(mut self, disallow: bool) -> Self {
        self.disallow_empty = disallow;
        self
    }

    /// Options also have an action (open a file): Enter and a double click report it in
    /// [`ListBoxOutput::action`], and Enter no longer selects.
    pub fn actions(mut self, actions: bool) -> Self {
        self.actions = actions;
        self
    }

    /// Let the arrow keys go round at the ends (default off, as the APG).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = if wrap { Wrap::Wrap } else { Wrap::Stop };
        self
    }

    /// Disable the whole list.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Options laid out in a row (wrap the call in `ui.horizontal`): Left and Right move too,
    /// swapped in right-to-left layouts. Only for [`ListBox::show`].
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Escape doesn't clear the selection, and is left for what is around the list (default off).
    pub fn keep_on_escape(mut self, keep: bool) -> Self {
        self.keep_on_escape = keep;
        self
    }

    /// Draw the headings of a collection with sections (default: a weak label). Screen readers
    /// get the title as the name of the options' group. In [`ListBox::show_rows`] one that is wider
    /// than the list scrolls into view, as options do.
    pub fn heading(mut self, heading: impl FnMut(&mut Ui, &str) + 'a) -> Self {
        self.heading = Some(Box::new(heading));
        self
    }

    /// It is the list of a popup: hovering moves the current option, Escape is the popup's.
    pub(crate) fn in_popup(mut self, popup: InPopup) -> Self {
        self.popup = Some(popup);
        self
    }

    /// Show it in the plain look, with its name above it ([`crate::plain::list`], [`crate::plain::option`]). It scrolls when
    /// there are more than eight options.
    pub fn ui(self, ui: &mut Ui) -> ListBoxOutput<K> {
        let (label, width) = (self.label.clone(), crate::plain::field_width(ui));
        let option = |ui: &mut Ui, item: &Item<K>, state: &ListOptionState| _ = crate::plain::option(ui, state, &item.label, crate::plain::ROW);
        crate::plain::labelled(ui, &label, "", false, width, |ui| {
            crate::plain::list(ui, width, |ui| self.show_rows(ui, crate::plain::ROW, crate::plain::LIST, option))
        })
    }

    /// Lay out every option with `content`, in the current layout.
    pub fn show(self, ui: &mut Ui, mut content: impl FnMut(&mut Ui, &Item<K>, &ListOptionState)) -> ListBoxOutput<K> {
        self.run(ui, false, |ui, env, mem, reveal, heading| {
            let mut pass = Pass { pressed: None, at_focus: None, hovered: None, active_rect: None, active_in_view: false, in_view: 0 };
            let items = env.items;
            if items.sections().is_empty() {
                for at in 0..items.len() {
                    option(ui, env, &mut pass, at, None, &mut content);
                }
            }
            for (n, section) in items.sections().iter().enumerate() {
                group(ui, env, n, |ui| {
                    if !section.title.is_empty() {
                        draw_heading(ui, env, n, &section.title, false, heading);
                    }
                    for at in section.range.clone() {
                        option(ui, env, &mut pass, at, None, &mut content);
                    }
                });
            }
            mem.page = pass.in_view.max(1);
            if reveal {
                if let Some(rect) = pass.active_rect {
                    crate::show_rect(ui, rect);
                }
            }
            pass
        })
    }

    /// Lay out rows `row_height` high in a scroll area at most `max_height` high and as wide as
    /// the space there is. Only the rows in view are laid out and exposed; each still says where
    /// it is ("5 of 10000").
    pub fn show_rows(self, ui: &mut Ui, row_height: f32, max_height: f32, mut content: impl FnMut(&mut Ui, &Item<K>, &ListOptionState)) -> ListBoxOutput<K> {
        self.run(ui, true, |ui, env, mem, reveal, heading| {
            let mut pass = Pass { pressed: None, at_focus: None, hovered: None, active_rect: None, active_in_view: false, in_view: 0 };
            let items = env.items;
            let rows = Rows::new(items.sections(), items.len());
            let row_height = row_height.max(1.0);
            // Bars that take room take it from the rows.
            let (outside, bar_room) = (ui.available_width(), ui.spacing().scroll.allocated_width());
            let room = |most: f32| if rows.count as f32 * row_height > most.max(row_height) + 0.5 { (outside - bar_room).max(1.0) } else { outside };
            // A row with a width of its own, wider than the list: it scrolls sideways too. The rows are laid
            // out as wide as the list all the same. (A bar that takes room is below the last row in view.)
            let rtl = crate::locale(&env.ctx).is_rtl();
            let wide = mem.wide.map(|w| w.width).filter(|w| *w > room(max_height) + 0.5);
            let bar = if wide.is_some() { bar_room } else { 0.0 };
            let width = room(max_height - bar);
            let height = (max_height - bar).min(rows.count as f32 * row_height).max(row_height);
            mem.page = ((height / row_height) as usize).max(1);
            ui.spacing_mut().item_spacing.y = 0.0;
            // Its own height: egui would shrink it to what is left of the window or line here.
            let mut area = ScrollArea::new([wide.is_some(), true]).id_salt("bisque::rows").max_height(height + bar);
            area = area.auto_shrink([false, true]).min_scrolled_height(height);
            if let Some(wide) = wide {
                area = area.max_width(outside).min_scrolled_width(width);
                if env.opening || std::mem::take(&mut mem.to_side) {
                    // It starts where its text does.
                    let start = if rtl { wide - width } else { 0.0 };
                    area = area.horizontal_scroll_offset(if env.opening { start } else { mem.side });
                    crate::no_bounce(ui);
                }
            }
            let keys = env.sideways && wide.is_some();
            let in_list = std::mem::take(&mut mem.keep) || reveal;
            let mut widest: Option<Wide> = None;
            let mut note = |is: f32, row: usize| {
                if is > width + 0.5 && widest.is_none_or(|w| w.width < is) {
                    widest = Some(Wide { width: is, row });
                }
            };
            let mut in_view = 0..0;
            let active_at = env.active.as_ref().and_then(|k| items.index_of(k));
            if let Some(at) = active_at.filter(|_| in_list) {
                // The first option of a section brings its heading along.
                let row = rows.row_of(at);
                let top = if rows.heading_above(at) { row - 1 } else { row } as f32 * row_height;
                let bottom = (row + 1) as f32 * row_height;
                let target = if env.opening {
                    // With what is around it in view, as far as the list goes.
                    ((top + bottom - height) / 2.0).min(rows.count as f32 * row_height - height).max(0.0)
                } else if top < mem.scroll {
                    top
                } else {
                    mem.scroll.max(bottom - height)
                };
                if target != mem.scroll {
                    area = area.vertical_scroll_offset(target);
                    crate::no_bounce(ui);
                }
            }
            let out = area.show_rows(ui, row_height, rows.count, |ui, range| {
                if keys {
                    let press = |key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
                    let steps = f32::from(i8::from(press(Key::ArrowLeft)) - i8::from(press(Key::ArrowRight)));
                    if steps != 0.0 {
                        ui.scroll_with_delta(Vec2::new(steps * width * 0.25, 0.0));
                    }
                }
                let mut origin = ui.max_rect().min;
                let across = wide.map(|w| egui::Rangef::new(origin.x, origin.x + w));
                if let Some(wide) = wide.filter(|_| rtl) {
                    origin.x += wide - width;
                }
                in_view = range.clone();
                let first = range.start;
                let rect_of = |row: usize| {
                    Rect::from_min_size(
                        origin + Vec2::new(0.0, (row as f32 - first as f32) * row_height),
                        Vec2::new(width.min(ui.max_rect().width()), row_height),
                    )
                };
                let rects: Vec<Rect> = range.clone().map(rect_of).collect();
                // The current option stays in the tree when it is scrolled out of view: it is the
                // list's active descendant (React Aria's virtualizer keeps it too).
                let extra = active_at.map(|at| (at, rows.row_of(at))).filter(|(_, row)| !range.contains(row)).map(|(at, row)| (at, rect_of(row)));
                let mut wanted: Vec<(Option<usize>, Vec<_>)> = Vec::new();
                for (row, rect) in range.map(|r| rows.at(r)).zip(rects).chain(extra.map(|(at, r)| (Row::Option(at), r))) {
                    let section = match row {
                        Row::Heading(n) => Some(n),
                        Row::Option(at) => rows.section(at),
                    };
                    match wanted.iter_mut().find(|(s, _)| *s == section) {
                        Some((_, list)) => list.push((row, rect)),
                        None => wanted.push((section, vec![(row, rect)])),
                    }
                }
                for (section, list) in wanted {
                    let add = |ui: &mut Ui| {
                        for (row, rect) in list {
                            match row {
                                Row::Heading(n) => {
                                    let is = ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                                        ui.set_min_size(rect.size());
                                        let across = across.unwrap_or(rect.x_range());
                                        ui.expand_to_include_rect(Rect::from_x_y_ranges(across, rect.y_range()));
                                        crate::in_place_to(ui, rect, across, |ui| {
                                            draw_heading(ui, env, n, &items.sections()[n].title, true, heading);
                                            ui.min_rect().width()
                                        })
                                    });
                                    note(is.inner, rows.heading_row(n));
                                }
                                Row::Option(at) => {
                                    let is = option(ui, env, &mut pass, at, Some((rect, across.unwrap_or(rect.x_range()))), &mut content);
                                    let row = rows.row_of(at);
                                    if in_view.contains(&row) {
                                        note(is, row);
                                    }
                                }
                            }
                        }
                    };
                    match section {
                        Some(n) => group(ui, env, n, add),
                        None => add(ui),
                    }
                }
            });
            mem.scroll = out.state.clamped_offset().y;
            mem.side = out.state.clamped_offset().x;
            // One that was scrolled out of view counts on: the bar for it would come and go.
            let still = mem.wide.filter(|w| w.row < rows.count && !in_view.contains(&w.row) && widest.is_none_or(|is| is.width < w.width));
            let widest = still.or(widest);
            if widest != mem.wide {
                let by = |w: Option<Wide>| w.map_or(width, |w| w.width.max(width));
                if rtl {
                    // What is seen stays there.
                    (mem.side, mem.to_side) = (mem.side + by(widest) - by(mem.wide), true);
                }
                let other = (by(widest) - by(mem.wide)).abs() > 0.5;
                mem.keep = active_at.is_some_and(|at| {
                    let top = rows.row_of(at) as f32 * row_height;
                    top > mem.scroll - 0.5 && top + row_height < mem.scroll + height + 0.5
                });
                mem.wide = widest;
                if other && ui.is_visible() && env.ctx.current_pass_index() == 0 {
                    env.ctx.request_discard("a row is wider than its list");
                } else if other {
                    env.ctx.request_repaint();
                }
            }
            if let Some(at) = active_at.filter(|_| reveal && (env.focused || !env.in_page)) {
                let top = out.inner_rect.top() + rows.row_of(at) as f32 * row_height - mem.scroll;
                let row = Rect::from_min_size(egui::pos2(out.inner_rect.left(), top), Vec2::new(width, row_height));
                crate::reveal_outside(ui, row, out.inner_rect);
            }
            pass
        })
    }

    fn run(
        self,
        ui: &mut Ui,
        stacked: bool,
        layout: impl FnOnce(&mut Ui, &Env<'_, K>, &mut Mem<K>, bool, &mut Option<Heading<'a>>) -> Pass<K>,
    ) -> ListBoxOutput<K> {
        let ListBox { label, items, mut value, behavior, disallow_empty, actions, wrap, disabled, orientation, keep_on_escape, mut heading, popup } = self;
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::listbox", &label));
        let mem_id = id.with("memory");
        let disabled = disabled || !ui.is_enabled();
        let mut mem: Mem<K> = ctx.data(|d| d.get_temp(mem_id)).unwrap_or(Mem {
            list: Default::default(),
            focused: false,
            page: 10,
            scroll: 0.0,
            wide: None,
            side: 0.0,
            to_side: false,
            keep: false,
            hold: false,
            dragged: false,
        });

        let mode = value.mode();
        let config = SelectionConfig { mode, behavior, disallow_empty };
        let mut selection = value.take();
        let props = Props { items, selection: config, wrap, page: mem.page, actions };

        // Inside a toolbar the list is one item, a Tab stop only when the toolbar says so.
        let slot = crate::rove::begin_item(&ctx, disabled);
        let field = popup.and_then(|p| p.field);
        let focus_id = field.unwrap_or(id);
        let focusable = !disabled && field.is_none() && slot.is_none_or(|s| s.stop);
        let sense = if focusable { Sense::focusable_noninteractive() } else { Sense::hover() };
        crate::rove::suspend(&ctx);

        let mut changed = None;
        let mut action = None;
        let mut chosen = None;
        let mut keep_focus = false;
        let mut in_view = false;
        let mut builder = UiBuilder::new().scope_id(id).sense(sense);
        if stacked {
            builder = builder.layout(crate::column(&ctx));
        }
        if disabled && ui.is_enabled() {
            builder = builder.disabled();
        }
        let inner = ui.scope_builder(builder, |ui| {
            let mut response = ui.response();
            // Focus asked for the list goes to its search field.
            response.id = focus_id;
            if field.is_none() {
                crate::press::hold_focus(&response);
            }
            if !disabled && crate::AtActions::read(&ctx, id).focus {
                response.request_focus();
            }
            // The list's node before the options': AccessKit parents them to it.
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::ListBox);
                n.set_label(label.as_str());
                n.set_size_of_set(items.len());
                if mode == SelectionMode::Multiple {
                    n.set_multiselectable();
                }
                if orientation == Orientation::Horizontal {
                    n.set_orientation(accesskit::Orientation::Horizontal);
                }
                if disabled {
                    n.set_disabled();
                }
            });

            // A finger on an option brings up no on-screen keyboard for the search field.
            let finger = field.is_some() && !mem.focused && ctx.input(|i| i.any_touches());
            keep_focus = pointer_focus(&response, disabled || finger, mem.focused, &mut mem.dragged);
            let mut focused = !disabled && ctx.memory(|m| m.has_focus(focus_id));
            // An opening popup is laid out invisibly first: it can't take focus before it shows.
            if popup.is_some_and(|p| p.home) && !focused && ui.is_visible() {
                response.request_focus();
                focused = true;
            }
            let mut reveal = (mem.list.sync(&props) && focused) || popup.is_some_and(|p| p.reveal);
            if let Some(entry) = popup.and_then(|p| p.entry) {
                mem.list.open(&props, &selection, entry);
                reveal = true;
            } else if popup.is_some() {
                // Where it starts was said when it opened.
            } else if focused && !mem.focused {
                mem.list.focus_in(&props, &selection);
                // Not for a press: the option under the pointer must not move away.
                reveal = !ctx.input(|i| i.pointer.any_down() || i.pointer.any_released());
            } else if !focused && mem.focused {
                mem.list.focus_out();
            }
            mem.focused = focused;
            // Only input changes the choice: no copy of it on the other frames.
            let kept = (popup.is_some_and(|p| p.read_only) && ctx.input(|i| !i.events.is_empty())).then(|| selection.clone());
            let keyed = focused || popup.is_some_and(|p| p.home);
            if keyed {
                let rtl = crate::locale(&ctx).is_rtl();
                let out = keys(&ctx, &mut mem.list, &props, &mut selection, orientation, rtl, popup.is_some(), !keep_on_escape);
                reveal |= out.reveal;
                if out.changed {
                    changed = Some(PointerType::Keyboard);
                }
                action = out.action.map(|k| (k, PointerType::Keyboard));
                chosen = out.pressed.map(|k| (k, PointerType::Keyboard));
                if let Some(kept) = &kept {
                    selection.clone_from(kept);
                }
            }

            let env = Env {
                ctx: ctx.clone(),
                spacing: ui.spacing().item_spacing,
                id,
                items,
                config,
                selection: &selection,
                active: mem.list.active().cloned(),
                focused,
                ring: focused && crate::modality::focus_visible(&ctx),
                disabled,
                opening: popup.is_some_and(|p| p.entry.is_some()),
                armed: popup.is_some_and(|p| p.armed) && ctx.input(|i| i.pointer.primary_released()),
                sideways: focused && field.is_none() && slot.is_none() && orientation == Orientation::Vertical,
                in_page: popup.is_some_and(|p| p.in_page),
                follow_pointer: popup.is_some() && ctx.input(|i| i.pointer.delta() != Vec2::ZERO),
            };
            crate::hold_scroll(&ctx, &mut mem.hold, reveal);
            let pass = layout(ui, &env, &mut mem, reveal, &mut heading);
            let shown_active = env.active;

            note_drag(&ctx, &mut mem.dragged);
            in_view = pass.active_in_view;
            let active_exposed = pass.active_rect.is_some() && ui.is_visible() && !ui.is_sizing_pass();
            let mut to_list = false;
            if let Some(key) = pass.hovered {
                if mem.list.active() != Some(&key) && mem.list.activate(&props, &key) {
                    ctx.request_repaint();
                }
            }
            if let Some(key) = pass.at_focus {
                to_list = mem.list.activate(&props, &key);
            }
            if let Some((key, how)) = pass.pressed.filter(|(_, how)| *how != PointerType::Touch || !mem.dragged) {
                let (m, double) = release(&ctx);
                let out = mem.list.press(&props, &mut selection, &key, how, m, double && how != PointerType::Virtual);
                if out.changed {
                    changed = Some(how);
                }
                if let Some(k) = out.action {
                    action = Some((k, how));
                }
                chosen = out.pressed.map(|k| (k, how));
                to_list |= how == PointerType::Virtual;
            }
            if let Some(kept) = kept {
                (selection, changed, chosen) = (kept, None, None);
            }
            if to_list {
                ctx.memory_mut(|m| m.request_focus(focus_id));
                ctx.request_repaint();
            }
            // Only an option in this frame's tree: AccessKit panics on a missing one (0014).
            // `shown_active`, not the machine's: a press may just have moved that one.
            if let Some(key) = shown_active.as_ref().filter(|_| focused && active_exposed) {
                let option = option_id(id, key).accesskit_id();
                crate::a11y(&ctx, focus_id, |n| n.set_active_descendant(option));
            }
        });

        // The scope's end checks for clicks elsewhere once more.
        if keep_focus && ctx.memory(|m| m.focused().is_none()) {
            ctx.memory_mut(|m| m.request_focus(focus_id));
        }
        crate::rove::resume(&ctx);
        if slot.is_some() {
            crate::rove::end_item(&ctx, crate::rove::Entry { focus: id, ids: vec![id], disabled });
        }
        let mut response = inner.response;
        let rect = response.rect;
        crate::a11y(&ctx, id, |n| n.set_bounds(crate::bounds(rect)));
        value.store(selection, changed.is_some(), items, &config);
        if changed.is_some() {
            response.mark_changed();
            ctx.request_repaint();
        }
        let active = mem.list.active().cloned();
        ctx.data_mut(|d| d.insert_temp(mem_id, mem));
        ListBoxOutput { response, changed, action, active, pressed: chosen, in_view }
    }
}

fn option_id<K: Hash + std::fmt::Debug>(list: Id, key: &K) -> Id {
    list.with(("bisque::option", key))
}

/// A pointer going down anywhere in the list focuses it. egui takes the focus away again on the
/// click, as the option under the pointer isn't the list: give it back. Returns whether it did.
pub(crate) fn pointer_focus(response: &Response, disabled: bool, focused: bool, dragged: &mut bool) -> bool {
    let (down, up) = response.ctx.input(|i| (i.pointer.button_pressed(egui::PointerButton::Primary), i.pointer.any_released()));
    let over = crate::press::is_over(response);
    let keep_focus = !disabled && over && (down || (up && focused));
    if keep_focus {
        response.request_focus();
    }
    if down {
        *dragged = false;
    }
    keep_focus
}

/// Remember that the finger that is down moved: it scrolls.
pub(crate) fn note_drag(ctx: &Context, dragged: &mut bool) {
    let moved = |i: &egui::InputState| i.pointer.press_origin().zip(i.pointer.latest_pos()).is_some_and(|(a, b): (Pos2, Pos2)| a.distance(b) > TAP_SLOP);
    *dragged |= ctx.input(|i| i.any_touches() && moved(i));
}

/// The modifiers at the release of a click, and whether it was a double click.
pub(crate) fn release(ctx: &Context) -> (SelectModifiers, bool) {
    ctx.input(|i| {
        // As they were at the release, not at the end of the frame.
        let at_release = i.events.iter().rev().find_map(|e| match e {
            Event::PointerButton { button: egui::PointerButton::Primary, pressed: false, modifiers, .. } => Some(*modifiers),
            _ => None,
        });
        (modifiers(at_release.unwrap_or_default()), i.pointer.button_double_clicked(egui::PointerButton::Primary))
    })
}

pub(crate) fn modifiers(m: Modifiers) -> SelectModifiers {
    SelectModifiers { shift: m.shift, toggle: m.command }
}

/// This frame's keys, in the order they came. What the list uses is taken out of the input, so
/// an Escape it has no use for still closes the dialog around it.
#[allow(clippy::too_many_arguments)]
fn keys<K>(
    ctx: &Context,
    list: &mut machine::ListBox<K>,
    props: &Props<'_, K>,
    selection: &mut Selection<K>,
    orientation: Orientation,
    rtl: bool,
    popup: bool,
    escape: bool,
) -> Outcome<K>
where
    K: Clone + Eq + Hash,
{
    let (events, now) = ctx.input(|i| (i.events.clone(), i.time));
    let mut sum = Outcome::default();
    let mut used = vec![false; events.len()];
    let mut held = ctx.input(|i| i.modifiers);
    for (event, used) in events.iter().zip(&mut used) {
        let out = match event {
            Event::Key { key, pressed: true, repeat, modifiers: m, .. } => {
                held = *m;
                // Alt belongs to the window and the app (and AltGr types characters).
                // In a popup Alt+Up chooses and closes (APG select-only combobox).
                let choose = popup && *key == Key::ArrowUp && m.alt;
                if m.alt && !choose {
                    continue;
                }
                let across = orientation == Orientation::Horizontal;
                let k = match key {
                    _ if choose => LKey::Enter,
                    Key::ArrowDown => LKey::Next,
                    Key::ArrowUp => LKey::Prev,
                    Key::ArrowRight if across => [LKey::Next, LKey::Prev][usize::from(rtl)],
                    Key::ArrowLeft if across => [LKey::Prev, LKey::Next][usize::from(rtl)],
                    Key::Home => LKey::Home,
                    Key::End => LKey::End,
                    Key::PageDown => LKey::PageDown,
                    Key::PageUp => LKey::PageUp,
                    Key::Space if list.is_searching(now) && !m.command => {
                        // Part of the search. (Decided on the key: a platform may deliver its
                        // text in another frame.)
                        let out = list.type_char(props, selection, ' ', now);
                        sum.changed |= out.changed;
                        sum.reveal |= out.reveal;
                        *used = true;
                        continue;
                    }
                    Key::Space => LKey::Space,
                    Key::Enter => LKey::Enter,
                    Key::A if m.command && !m.shift => LKey::SelectAll,
                    Key::Escape if !popup && escape => LKey::Escape,
                    _ => continue,
                };
                if *repeat && matches!(k, LKey::Space | LKey::Enter | LKey::SelectAll | LKey::Escape) {
                    // Holding a key acts once; the repeats go nowhere else either.
                    *used = true;
                    continue;
                }
                list.key(props, selection, k, modifiers(*m))
            }
            Event::Text(text) if !(held.ctrl || held.alt || held.command || held.mac_cmd) => {
                let mut out = Outcome::default();
                for ch in text.chars().filter(|c| *c != ' ') {
                    let o = list.type_char(props, selection, ch, now);
                    out = Outcome { handled: out.handled | o.handled, changed: out.changed | o.changed, reveal: out.reveal | o.reveal, ..Outcome::default() };
                }
                out
            }
            _ => continue,
        };
        *used = out.handled;
        sum.handled |= out.handled;
        sum.changed |= out.changed;
        sum.reveal |= out.reveal;
        sum.action = out.action.or(sum.action);
        if out.pressed.is_some() {
            sum.pressed = out.pressed;
            if popup && props.selection.mode == SelectionMode::Single {
                // Chosen: the popup closes, and the keys after this one are not the list's.
                break;
            }
        }
    }
    if used.contains(&true) {
        let mut at = used.into_iter();
        ctx.input_mut(|i| i.events.retain(|_| !at.next().unwrap_or(false)));
    }
    sum
}

/// One option: a press target that isn't focusable, with its semantics. For a row its place, and from where
/// to where it can be seen and pressed when the list scrolls sideways. How wide its content is.
fn option<K>(
    ui: &mut Ui,
    env: &Env<'_, K>,
    pass: &mut Pass<K>,
    at: usize,
    row: Option<(Rect, egui::Rangef)>,
    content: &mut impl FnMut(&mut Ui, &Item<K>, &ListOptionState),
) -> f32
where
    K: Clone + Eq + Hash + std::fmt::Debug,
{
    let item = &env.items.items()[at];
    let id = option_id(env.id, &item.key);
    let disabled = env.disabled || item.disabled;
    let is_active = env.active.as_ref() == Some(&item.key);
    let selected = env.selection.is_selected(env.items, &env.config, &item.key);
    let mut builder = UiBuilder::new().scope_id(id).sense(Sense::CLICK);
    if let Some((rect, _)) = row {
        builder = builder.max_rect(rect);
    }
    let mut width = 0.0;
    if disabled && ui.is_enabled() {
        builder = builder.disabled();
    }
    let shown = ui.scope_builder(builder, |ui| {
        ui.style_mut().interaction.selectable_labels = false;
        ui.spacing_mut().item_spacing = env.spacing;
        if let Some((rect, across)) = row {
            ui.set_min_size(rect.size());
            ui.expand_to_include_rect(Rect::from_x_y_ranges(across, rect.y_range()));
        }
        let response = ui.response();
        let press = crate::press::drive(&response, PressConfig::BUTTON.disabled(disabled));
        let over = crate::press::is_over(&response);
        if env.armed && over && !disabled {
            pass.pressed = Some((item.key.clone(), PointerType::Mouse));
        }
        if env.follow_pointer && over && !disabled {
            pass.hovered = Some(item.key.clone());
        }
        if let Some(how) = press.activated {
            pass.pressed = Some((item.key.clone(), how));
        }
        if !disabled && crate::AtActions::read(&env.ctx, id).focus {
            pass.at_focus = Some(item.key.clone());
        }
        let state = ListOptionState {
            active: is_active && env.focused,
            focus_visible: is_active && env.ring,
            selected,
            hovered: over,
            pressed: press.is_pressed,
            disabled,
        };
        crate::a11y(&env.ctx, id, |n| {
            n.set_role(accesskit::Role::ListBoxOption);
            n.set_label(item.label.as_str());
            if !item.description.is_empty() {
                n.set_description(item.description.as_str());
            }
            if env.config.mode != SelectionMode::None {
                n.set_selected(selected);
            }
            n.set_position_in_set(at);
            if disabled {
                n.set_disabled();
            } else {
                n.add_action(accesskit::Action::Click);
                n.add_action(accesskit::Action::Focus);
            }
        });
        match row {
            Some((rect, across)) => {
                width = crate::in_place_to(ui, rect, across, |ui| {
                    content(ui, item, &state);
                    ui.min_rect().width()
                });
            }
            None => content(ui, item, &state),
        }
    });
    let drawn = shown.response.rect;
    crate::a11y(&env.ctx, id, |n| n.set_bounds(crate::bounds(drawn)));
    if is_active {
        pass.active_rect = Some(drawn);
        pass.active_in_view = ui.clip_rect().y_range().contains(drawn.center().y);
    }
    if ui.clip_rect().intersects(drawn) {
        pass.in_view += 1;
    }
    width
}

/// A section's group, named by its title (ARIA: options may sit in a `group` in the listbox).
fn group<K: Clone + Eq + Hash>(ui: &mut Ui, env: &Env<'_, K>, n: usize, add: impl FnOnce(&mut Ui)) {
    named_group(ui, env.id.with(("bisque::section", n)), &env.items.sections()[n].title, add);
}

pub(crate) fn named_group(ui: &mut Ui, id: Id, title: &str, add: impl FnOnce(&mut Ui)) {
    let ctx = ui.ctx().clone();
    let shown = ui.scope_builder(UiBuilder::new().scope_id(id).sense(Sense::hover()), |ui| {
        crate::a11y(&ctx, id, |node| {
            node.set_role(accesskit::Role::Group);
            if !title.is_empty() {
                node.set_label(title);
            }
        });
        add(ui);
    });
    let rect = shown.response.rect;
    crate::a11y(&ctx, id, |node| node.set_bounds(crate::bounds(rect)));
}

/// A heading is drawn for the eye only: the group's name says it to a screen reader. `in_row`: it
/// has a whole row, and by default stands at its end, next to its own options.
fn draw_heading<K: Eq + Hash>(ui: &mut Ui, env: &Env<'_, K>, n: usize, title: &str, in_row: bool, heading: &mut Option<Heading<'_>>) {
    let id = env.id.with(("bisque::heading", n));
    ui.scope_builder(UiBuilder::new().scope_id(id).sense(Sense::hover()), |ui| {
        crate::a11y(&env.ctx, id, |node| node.set_hidden());
        ui.spacing_mut().item_spacing = env.spacing;
        match heading {
            Some(draw) => draw(ui, title),
            None if in_row => {
                let side = ui.layout().horizontal_align();
                let title = egui::Label::new(egui::RichText::new(title).weak()).extend();
                ui.with_layout(egui::Layout::bottom_up(side), |ui| ui.add(title));
            }
            None => drop(ui.weak(title)),
        }
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    Heading(usize),
    Option(usize),
}

/// The rows of a list whose titled sections each start with a heading row.
pub(crate) struct Rows<'s> {
    sections: &'s [bisque_core::Section],
    /// The row each section starts at (its heading, if it has a title).
    starts: Vec<usize>,
    pub(crate) count: usize,
}

impl<'s> Rows<'s> {
    pub(crate) fn new(sections: &'s [bisque_core::Section], options: usize) -> Self {
        let mut titles = 0;
        let starts = sections
            .iter()
            .map(|s| {
                let start = s.range.start + titles;
                titles += usize::from(!s.title.is_empty());
                start
            })
            .collect();
        Self { sections, starts, count: options + titles }
    }

    /// The section holding option `at`.
    pub(crate) fn section(&self, at: usize) -> Option<usize> {
        // Empty sections share their start with the next one: take the one that contains it.
        let n = self.sections.partition_point(|s| s.range.end <= at);
        (n < self.sections.len()).then_some(n)
    }

    pub(crate) fn row_of(&self, at: usize) -> usize {
        match self.section(at) {
            Some(n) => self.starts[n] + usize::from(!self.sections[n].title.is_empty()) + at - self.sections[n].range.start,
            None => at,
        }
    }

    /// The row of a section's heading.
    fn heading_row(&self, n: usize) -> usize {
        self.starts[n]
    }

    pub(crate) fn heading_above(&self, at: usize) -> bool {
        self.section(at).is_some_and(|n| !self.sections[n].title.is_empty() && self.sections[n].range.start == at)
    }

    /// The options in these rows.
    pub(crate) fn options(&self, rows: &std::ops::Range<usize>) -> std::ops::Range<usize> {
        let mut at = rows.clone().filter_map(|row| match self.at(row) {
            Row::Option(at) => Some(at),
            Row::Heading(_) => None,
        });
        at.next().map_or(0..0, |first| first..at.next_back().unwrap_or(first) + 1)
    }

    pub(crate) fn at(&self, row: usize) -> Row {
        // The last section that starts at or before the row (untitled empty ones have no rows).
        let n = self.starts.partition_point(|&s| s <= row);
        if n == 0 {
            return Row::Option(row);
        }
        let n = (0..n).rev().find(|&n| !self.sections[n].title.is_empty() || !self.sections[n].range.is_empty()).unwrap_or(n - 1);
        let titled = usize::from(!self.sections[n].title.is_empty());
        match row - self.starts[n] {
            0 if titled == 1 => Row::Heading(n),
            offset => Row::Option(self.sections[n].range.start + offset - titled),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_and_options_map_both_ways_whatever_the_sections() {
        // Titled, untitled and empty sections in every arrangement of three.
        for code in 0..6usize.pow(3) {
            let mut key = 0u32;
            let sections: Vec<(String, Vec<Item<u32>>)> = (0..3)
                .map(|n| {
                    let c = code / 6usize.pow(n) % 6;
                    let items = (0..c / 2)
                        .map(|_| {
                            key += 1;
                            Item::new(key, "x")
                        })
                        .collect();
                    (if c % 2 == 1 { "T".to_owned() } else { String::new() }, items)
                })
                .collect();
            let c = Collection::with_sections(sections);
            let rows = Rows::new(c.sections(), c.len());
            let all: Vec<Row> = (0..rows.count).map(|r| rows.at(r)).collect();
            let options: Vec<usize> = all.iter().filter_map(|r| if let Row::Option(i) = r { Some(*i) } else { None }).collect();
            assert_eq!(options, (0..c.len()).collect::<Vec<_>>(), "{code}: every option once, in order");
            let headings: Vec<usize> = all.iter().filter_map(|r| if let Row::Heading(n) = r { Some(*n) } else { None }).collect();
            assert_eq!(headings, (0..3).filter(|&n| !c.sections()[n].title.is_empty()).collect::<Vec<_>>(), "{code}");
            for at in 0..c.len() {
                assert_eq!(all[rows.row_of(at)], Row::Option(at), "{code}");
                assert!(c.sections()[rows.section(at).unwrap()].range.contains(&at), "{code}");
                assert_eq!(
                    rows.heading_above(at),
                    rows.row_of(at) > 0 && matches!(all[rows.row_of(at) - 1], Row::Heading(n) if Some(n) == rows.section(at)),
                    "{code}"
                );
            }
        }
    }
}
