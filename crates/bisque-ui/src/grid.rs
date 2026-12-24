//! Grid: rows of cells moved through with the arrow keys, with a header that sorts (APG Grid;
//! React Aria `Table`).
//!
//! Behavior is [`bisque_core::grid`]; this module wires it to egui:
//!
//! - The **grid** is the one Tab stop; the current cell is its `active_descendant`. Selection is
//!   by row.
//! - Only the rows in view are laid out, so all rows have one height ([`Grid::row_height`]). The
//!   header stays above them and scrolls sideways with them.
//! - You draw each cell and say its text ([`GridCell::text`] does both). A row's own look, such as
//!   a selected background, is painted cell by cell: the cells fill the row without gaps.
//! - **Buttons and switches in a cell** are out of the Tab order. Enter or F2 on the cell goes to
//!   the first one; Tab moves between those of the cell; Escape or F2 goes back to the cell.
//! - **To edit a cell**, draw a field instead of the text while [`GridCell::edit`] is true. Enter
//!   and F2 start it; F2 and Tab keep what was typed, Escape goes back. (A text field that is
//!   always there would be a Tab stop in every row.)
//! - AccessKit tells no platform which row and column a cell is in yet. So the current cell also
//!   has a description, as a screen reader reads tables: the column when you move along the row,
//!   the row when you move up or down.

use std::hash::Hash;

use bisque_core::announce::Politeness;
use bisque_core::grid::{self as machine, Cell, Key as GKey, Outcome, Props, Sort};
use bisque_core::listbox::Key as LKey;
use bisque_core::press::PressConfig;
use bisque_core::{Collection, Item, PointerType, Selection, SelectionBehavior, SelectionConfig, SelectionMode};
use egui::{accesskit, Context, Event, Id, Key, Rect, Response, ScrollArea, Sense, Ui, UiBuilder, Vec2};

use crate::listbox::{modifiers, note_drag, pointer_focus, release, Value};

/// A column of a [`Grid`].
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    label: String,
    width: Option<f32>,
    least: Option<f32>,
    most: f32,
    sortable: bool,
}

impl Column {
    /// A column with this title. It shares the room the others leave.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), width: None, least: None, most: f32::INFINITY, sortable: false }
    }

    /// Exactly this wide.
    pub fn width(mut self, points: f32) -> Self {
        self.width = Some(points.max(1.0));
        self
    }

    /// At least this wide (80 for a column without a width of its own). A grid whose columns are all
    /// at their least and still too wide scrolls sideways.
    pub fn at_least(mut self, points: f32) -> Self {
        self.least = Some(points);
        self
    }

    /// At most this wide: the columns without a limit share what it leaves.
    pub fn at_most(mut self, points: f32) -> Self {
        self.most = points;
        self
    }

    /// Its header sorts ([`Grid::sort`]).
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }
}

/// The least width of a column that has none given.
const MIN_WIDTH: f32 = 80.0;

/// A column's header while you draw it.
#[derive(Clone, Copy, Debug)]
pub struct GridHeader<'c> {
    /// The column.
    pub column: usize,
    /// Its title.
    pub label: &'c str,
    /// Its header sorts.
    pub sortable: bool,
    /// The rows are sorted by it: descending (`true`) or ascending.
    pub sorted: Option<bool>,
    /// It is the current cell and the grid has keyboard focus.
    pub active: bool,
    /// Show a focus ring on it.
    pub focus_visible: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// It is being pressed.
    pub pressed: bool,
    /// The grid is disabled.
    pub disabled: bool,
}

/// One cell while you draw it.
#[derive(Debug)]
pub struct GridCell<'c, K> {
    /// Its row.
    pub row: &'c Item<K>,
    /// Which row, from 0.
    pub index: usize,
    /// Its column.
    pub column: usize,
    /// It is the current cell and the grid has keyboard focus.
    pub active: bool,
    /// Show a focus ring on it.
    pub focus_visible: bool,
    /// A control in it has focus.
    pub entered: bool,
    /// Its row is selected.
    pub selected: bool,
    /// The pointer is over its row.
    pub hovered: bool,
    /// Its row is being pressed.
    pub pressed: bool,
    /// Its row can't be used.
    pub disabled: bool,
    name: String,
    editing: bool,
    editable: bool,
}

impl<K> GridCell<'_, K> {
    /// This cell can be edited: is it now? Then draw a field instead of the text; it gets focus.
    pub fn edit(&mut self) -> bool {
        self.editable = !self.disabled;
        self.editing && self.editable
    }

    /// Draw the cell's text, and say it to screen readers.
    pub fn text(&mut self, ui: &mut Ui, text: impl Into<String>) -> Response {
        self.name = text.into();
        ui.add(egui::Label::new(&self.name).truncate())
    }

    /// Say this to screen readers, for a cell you draw yourself.
    pub fn name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }
}

/// What [`Grid::show`] returns.
#[derive(Debug)]
pub struct GridOutput<K> {
    /// The grid's response (it holds the keyboard focus).
    pub response: Response,
    /// The selection changed this frame (already written to your value), and how.
    pub changed: Option<PointerType>,
    /// Run this row's action.
    pub action: Option<(K, PointerType)>,
    /// A header was pressed: sort the rows by your [`Sort`], which is already updated.
    pub sorted: bool,
    /// The current cell.
    pub active: Option<Cell<K>>,
}

/// A headless grid. See the module docs.
pub struct Grid<'a, K: Eq + Hash> {
    label: String,
    columns: &'a [Column],
    rows: &'a Collection<K>,
    value: Value<'a, K>,
    sort: Option<&'a mut Option<Sort>>,
    behavior: SelectionBehavior,
    disallow_empty: bool,
    actions: bool,
    disabled: bool,
    keep_on_escape: bool,
    row_height: f32,
    header_height: Option<f32>,
    max_height: f32,
}

/// How the current cell was last reached, which decides what its description says.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Said {
    row: bool,
    column: bool,
}

#[derive(Clone)]
struct Mem<K: Clone + Eq + Hash> {
    grid: machine::Grid<K>,
    focused: bool,
    page: usize,
    scroll: Vec2,
    hold: bool,
    dragged: bool,
    /// The cell a control has focus in.
    entered: Option<Cell<K>>,
    /// The cell it had focus in a frame ago: a field that is being left still has to be drawn, to
    /// keep what was typed.
    left: Option<Cell<K>>,
    /// The cells that can be entered, last frame.
    enterable: Vec<Id>,
    /// The controls in the cells, last frame.
    controls: Vec<Id>,
    last: Option<Cell<K>>,
    said: Said,
    /// The row that is being pressed.
    pressing: Option<K>,
    /// Right-to-left: it was put at its start, on the right.
    placed: bool,
}

struct Pass<K> {
    pressed: Option<(K, usize, PointerType)>,
    header: Option<(usize, PointerType, usize)>,
    at_focus: Option<Cell<K>>,
    active_exposed: bool,
    controls: Vec<Id>,
    enterable: Vec<Id>,
    entered: Option<Cell<K>>,
    pressing: Option<K>,
}

struct Env<'e, K: Clone + Eq + Hash> {
    ctx: Context,
    /// The app's, for what it draws in a cell.
    spacing: Vec2,
    id: Id,
    columns: &'e [Column],
    rows: &'e Collection<K>,
    /// Where each column starts, and the end of the last one.
    edges: Vec<f32>,
    rtl: bool,
    config: SelectionConfig,
    selection: &'e Selection<K>,
    sort: Option<Sort>,
    sortable: &'e [bool],
    active: Option<Cell<K>>,
    entered: Option<Cell<K>>,
    left: Option<Cell<K>>,
    /// Focus the first control of the entered cell.
    entering: bool,
    /// The pointer is over a control in a cell.
    on_control: bool,
    said: Said,
    pressing: Option<K>,
    header: bool,
    focused: bool,
    ring: bool,
    disabled: bool,
}

impl<K: Clone + Eq + Hash> Env<'_, K> {
    /// The part of a row from `min` that belongs to `column`.
    fn cell_rect(&self, row: Rect, column: usize) -> Rect {
        let (from, to) = (self.edges[column], self.edges[column + 1]);
        let (from, to) = if self.rtl { (row.width() - to, row.width() - from) } else { (from, to) };
        Rect::from_min_max(egui::pos2(row.min.x + from, row.min.y), egui::pos2(row.min.x + to, row.max.y))
    }

    fn is_active(&self, row: Option<&K>, column: usize) -> bool {
        self.active.as_ref().is_some_and(|a| a.row.as_ref() == row && a.column == column)
    }
}

impl<'a, K> Grid<'a, K>
where
    K: Clone + Eq + Hash + std::fmt::Debug + Send + Sync + 'static,
{
    fn of(label: impl Into<String>, columns: &'a [Column], rows: &'a Collection<K>, value: Value<'a, K>) -> Self {
        Self {
            label: label.into(),
            columns,
            rows,
            value,
            sort: None,
            behavior: SelectionBehavior::Toggle,
            disallow_empty: false,
            actions: false,
            disabled: false,
            keep_on_escape: false,
            row_height: 28.0,
            header_height: None,
            max_height: 320.0,
        }
    }

    /// A grid named `label` choosing at most one row. A row's label is what typing finds, and what
    /// screen readers call the row.
    pub fn single(label: impl Into<String>, columns: &'a [Column], rows: &'a Collection<K>, value: &'a mut Option<K>) -> Self {
        Self::of(label, columns, rows, Value::Single(value))
    }

    /// A grid named `label` choosing any number of rows.
    pub fn multiple(label: impl Into<String>, columns: &'a [Column], rows: &'a Collection<K>, value: &'a mut Selection<K>) -> Self {
        Self::of(label, columns, rows, Value::Multiple(value))
    }

    /// A grid without selection: pressing a row is reported in [`GridOutput::action`].
    pub fn action(label: impl Into<String>, columns: &'a [Column], rows: &'a Collection<K>) -> Self {
        Self::of(label, columns, rows, Value::None)
    }

    /// What the rows are sorted by. Pressing the header of a [`Column::sortable`] column changes
    /// it; sort the rows when [`GridOutput::sorted`] says so.
    pub fn sort(mut self, sort: &'a mut Option<Sort>) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Moving between rows with the keyboard selects, and a plain press selects only the pressed
    /// row (file managers). Off by default, as [`crate::ListBox::follow_focus`].
    pub fn follow_focus(mut self, follow: bool) -> Self {
        self.behavior = if follow { SelectionBehavior::Replace } else { SelectionBehavior::Toggle };
        self
    }

    /// Never let the last selected row be deselected.
    pub fn disallow_empty(mut self, disallow: bool) -> Self {
        self.disallow_empty = disallow;
        self
    }

    /// Rows have an action: Enter and a double click report it in [`GridOutput::action`].
    pub fn actions(mut self, actions: bool) -> Self {
        self.actions = actions;
        self
    }

    /// Escape doesn't clear the selection, and is left for what is around the grid (default off).
    pub fn keep_on_escape(mut self, keep: bool) -> Self {
        self.keep_on_escape = keep;
        self
    }

    /// Disable the whole grid.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// How high every row is (default 28).
    pub fn row_height(mut self, points: f32) -> Self {
        self.row_height = points.max(1.0);
        self
    }

    /// How high the header is (default: as a row).
    pub fn header_height(mut self, points: f32) -> Self {
        self.header_height = Some(points.max(1.0));
        self
    }

    /// The rows scroll when they are higher than this (default 320).
    pub fn max_height(mut self, points: f32) -> Self {
        self.max_height = points;
        self
    }

    /// Show it: `header` draws each column's header, `cell` each cell in view.
    pub fn show(self, ui: &mut Ui, mut header: impl FnMut(&mut Ui, &GridHeader<'_>), mut cell: impl FnMut(&mut Ui, &mut GridCell<'_, K>)) -> GridOutput<K> {
        let Grid { label, columns, rows, mut value, sort, behavior, disallow_empty, actions, disabled, keep_on_escape, row_height, header_height, max_height } =
            self;
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::grid", &label));
        let mem_id = id.with("memory");
        let disabled = disabled || !ui.is_enabled();
        let mut mem: Mem<K> = ctx.data(|d| d.get_temp(mem_id)).unwrap_or(Mem {
            grid: machine::Grid::default(),
            focused: false,
            page: 10,
            scroll: Vec2::ZERO,
            hold: false,
            dragged: false,
            entered: None,
            left: None,
            enterable: Vec::new(),
            controls: Vec::new(),
            last: None,
            said: Said::default(),
            pressing: None,
            placed: false,
        });
        let config = SelectionConfig { mode: value.mode(), behavior, disallow_empty };
        let mut selection = value.take();
        // Whether what the current cell says of itself tells all that a change does.
        let several = selection.is_several();
        let current = |mem: &Mem<K>, selection: &Selection<K>| {
            let row = mem.grid.active().and_then(|a| a.row);
            row.is_some_and(|k| selection.is_selected(rows, &config, &k))
        };
        let was_current = current(&mem, &selection);
        let sortable: Vec<bool> = columns.iter().map(|c| c.sortable && sort.is_some()).collect();
        let mut sorting = sort.as_deref().and_then(|s| *s);
        let props = Props { rows, sortable: &sortable, selection: config, page: mem.page, actions };
        let rtl = crate::locale(&ctx).is_rtl();

        let slot = crate::rove::begin_item(&ctx, disabled);
        // Also with focus in a cell: Shift+Tab from its first control goes back to the grid.
        let focusable = slot.is_none_or(|s| s.stop);
        let sense = if focusable { Sense::focusable_noninteractive() } else { Sense::hover() };
        crate::rove::suspend(&ctx);

        let mut sum = Outcome::default();
        let mut sorts = Vec::new();
        let mut how = PointerType::Keyboard;
        let mut keep_focus = false;
        let mut builder = UiBuilder::new().scope_id(id).sense(sense).layout(crate::column(&ctx));
        if disabled {
            builder = builder.disabled();
        }
        let inner = ui.scope_builder(builder, |ui| {
            let response = ui.response();
            crate::press::hold_focus(&response);
            if !disabled && crate::AtActions::read(&ctx, id).focus {
                response.request_focus();
            }
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::Grid);
                n.set_label(label.as_str());
                // The header is a row too (ARIA `aria-rowcount`).
                n.set_row_count(rows.len() + 1);
                n.set_column_count(columns.len());
                if config.mode == SelectionMode::Multiple {
                    n.set_multiselectable();
                }
                if disabled {
                    n.set_disabled();
                }
            });
            let mut to_grid = false;
            // A press on a control in a cell is that control's.
            let on_control = mem.controls.iter().any(|c| ctx.read_response(*c).is_some_and(|r| r.contains_pointer()));
            if !on_control {
                keep_focus = pointer_focus(&response, disabled, mem.focused, &mut mem.dragged);
            }
            let focused = !disabled && ctx.memory(|m| m.has_focus(id));
            let mut reveal = mem.grid.sync(&props) && focused;
            if focused && (!mem.focused || mem.grid.active().is_none()) {
                mem.grid.focus_in(&props, &selection);
                // Not for a press: the row under the pointer must not move away.
                reveal = !ctx.input(|i| i.pointer.any_down() || i.pointer.any_released());
            } else if !focused && mem.focused {
                mem.grid.focus_out();
            }
            mem.focused = focused;
            // Escape in a field: egui has dropped its focus already. Not drawing it once more is what
            // gives up the edit; a field keeps what was typed when it sees its focus go.
            if mem.entered.is_some() && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
                mem.entered = None;
                to_grid = true;
            }
            let mut entering = false;
            if focused {
                let enterable = |cell: &Cell<K>| mem.enterable.contains(&cell_id(id, cell.row.as_ref(), cell.column));
                entering = keys(&ctx, &mut mem.grid, &props, &mut selection, rtl, !keep_on_escape, &mut sum, &mut sorts, &enterable);
                reveal |= sum.reveal;
            }
            for column in sorts.drain(..) {
                sorting = Some(Sort::next(sorting, column));
                sum.sort = Some(column);
            }

            // What the description says: whatever changed since the last cell.
            let active = mem.grid.active();
            if entering {
                mem.entered.clone_from(&active);
            }
            if !focused && mem.entered.is_none() {
                mem.last = None;
            } else if active != mem.last {
                mem.said = match (&mem.last, &active) {
                    (Some(a), Some(b)) => Said { row: a.row != b.row, column: a.column != b.column },
                    _ => Said { row: true, column: true },
                };
                mem.last = active.clone();
            }

            // Columns: those with a width have it, the others share the rest.
            // A scroll bar that takes room (egui's solid ones) takes it from the columns.
            let height = max_height.min(rows.len() as f32 * row_height).max(row_height);
            let bar = if rows.len() as f32 * row_height > height + 0.5 { ui.spacing().scroll.allocated_width() } else { 0.0 };
            let width = (ui.available_width() - bar).max(1.0);
            let limits: Vec<_> =
                columns.iter().map(|c| (c.width, c.least.unwrap_or(if c.width.is_some() { 0.0 } else { MIN_WIDTH.min(c.most) }), c.most)).collect();
            let mut edges = vec![0.0];
            for w in machine::column_widths(width, &limits) {
                edges.push(edges[edges.len() - 1] + w);
            }
            let content = edges[columns.len()].max(width);

            let env = Env {
                ctx: ctx.clone(),
                spacing: ui.spacing().item_spacing,
                id,
                columns,
                rows,
                edges,
                rtl,
                config,
                selection: &selection,
                sort: sorting,
                sortable: &sortable,
                active,
                entered: mem.entered.clone(),
                left: mem.left.take(),
                entering,
                on_control,
                said: mem.said,
                pressing: mem.pressing.clone(),
                header: sortable.contains(&true),
                focused,
                ring: focused && crate::modality::focus_visible(&ctx),
                disabled,
            };
            let mut pass = Pass {
                pressed: None,
                header: None,
                at_focus: None,
                active_exposed: false,
                controls: Vec::new(),
                enterable: Vec::new(),
                entered: None,
                pressing: None,
            };
            crate::hold_scroll(&ctx, &mut mem.hold, reveal);
            ui.spacing_mut().item_spacing = Vec2::ZERO;

            // The header's row is first in the accessibility tree, but drawn after the rows, which
            // decide how far it is scrolled sideways.
            let header_size = Vec2::new(width, header_height.unwrap_or(row_height));
            let (header_rect, _) = ui.allocate_exact_size(header_size, Sense::hover());
            let header_row = id.with("bisque::header");
            ui.new_child(UiBuilder::new().scope_id(header_row).accessibility_parent(id));
            crate::a11y(&ctx, header_row, |n| {
                n.set_role(accesskit::Role::Row);
                n.set_row_index(0);
                n.set_bounds(crate::bounds(header_rect));
            });

            let scrolls_x = content > width + 0.5;
            mem.page = ((height / row_height) as usize).max(1);
            // Its own height: egui would shrink it to what is left of the window or line here.
            let mut area = ScrollArea::new([scrolls_x, true]).id_salt("bisque::rows").max_height(height).auto_shrink([false, true]).min_scrolled_height(height);
            let at = env.active.as_ref().and_then(|a| Some((rows.index_of(a.row.as_ref()?)?, a.column)));
            let mut to = [None; 2];
            if reveal {
                if let Some((row, _)) = at {
                    to[1] = into_view(mem.scroll.y, height, row as f32 * row_height, row_height);
                }
                if let Some(a) = &env.active {
                    let r = env.cell_rect(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(content, 1.0)), a.column);
                    to[0] = into_view(mem.scroll.x, width, r.min.x, r.width()).filter(|_| scrolls_x);
                }
            }
            if rtl && scrolls_x && !mem.placed {
                to[0] = to[0].or(Some(content - width));
                mem.placed = true;
            }
            if to != [None; 2] {
                crate::no_bounce(ui);
            }
            if let Some(x) = to[0] {
                area = area.horizontal_scroll_offset(x);
            }
            if let Some(y) = to[1] {
                area = area.vertical_scroll_offset(y);
            }
            let out = area.show_viewport(ui, |ui, view| {
                let total = Vec2::new(content, rows.len() as f32 * row_height);
                ui.set_min_size(total);
                let origin = ui.max_rect().min;
                let first = ((view.min.y / row_height).floor().max(0.0) as usize).min(rows.len());
                let last = ((view.max.y / row_height).ceil().max(0.0) as usize).min(rows.len()).max(first);
                // The current row stays when it is scrolled out of view.
                let active = at.map(|(row, _)| row);
                let before = active.filter(|&a| a < first);
                let after = active.filter(|&a| a >= last);
                for index in before.into_iter().chain(first..last).chain(after) {
                    let rect = Rect::from_min_size(origin + Vec2::new(0.0, index as f32 * row_height), Vec2::new(content, row_height));
                    row(ui, &env, &mut pass, index, rect, &mut cell);
                }
            });
            mem.scroll = out.state.clamped_offset();

            let line = Rect::from_min_size(header_rect.min - Vec2::new(mem.scroll.x, 0.0), Vec2::new(content, header_rect.height()));
            let mut top = ui.new_child(UiBuilder::new().max_rect(header_rect));
            top.set_clip_rect(ui.clip_rect().intersect(header_rect));
            for column in 0..columns.len() {
                header_cell(&mut top, &env, &mut pass, header_row, column, env.cell_rect(line, column), &mut header);
            }
            if let Some(a) = env.active.as_ref().filter(|_| reveal) {
                let cell = match at {
                    Some((row, column)) => {
                        let top = out.inner_rect.top() + row as f32 * row_height - mem.scroll.y;
                        let cell = env.cell_rect(Rect::from_min_size(egui::pos2(line.left(), top), Vec2::new(content, row_height)), column);
                        (cell, out.inner_rect)
                    }
                    None => (env.cell_rect(line, a.column), header_rect),
                };
                crate::reveal_outside(ui, cell.0, cell.1);
            }
            let active = env.active.clone();

            note_drag(&ctx, &mut mem.dragged);
            if let Some(cell) = pass.at_focus {
                to_grid |= mem.grid.activate(&props, &cell);
            }
            let scrolled = |by: PointerType| by == PointerType::Touch && mem.dragged;
            if let Some((key, column, by)) = pass.pressed.filter(|p| !scrolled(p.2)) {
                let (m, double) = release(&ctx);
                let out = mem.grid.press(&props, &mut selection, &key, column, by, m, double && by != PointerType::Virtual);
                if out.changed || out.action.is_some() {
                    how = by;
                }
                sum.changed |= out.changed;
                sum.action = out.action.or(sum.action.take());
                to_grid |= by == PointerType::Virtual;
            }
            if let Some((column, by, times)) = pass.header.filter(|p| !scrolled(p.1)) {
                if mem.grid.press_header(&props, column).sort.is_some() {
                    for _ in 0..times {
                        sorting = Some(Sort::next(sorting, column));
                    }
                    sum.sort = Some(column);
                }
                to_grid |= by == PointerType::Virtual;
            }

            // Focus in a cell: Escape and F2 give it back to the grid, unless the control used the
            // key. egui drops the focus on Escape by itself.
            // A control that had focus is gone, with its row or by itself: back to the grid.
            let lost = |f: &Id| mem.controls.contains(f) && !pass.controls.contains(f);
            to_grid |= mem.entered.is_some() && ctx.memory(|m| m.focused()).is_some_and(|f| lost(&f));
            crate::host::inherit_focus(&ctx, mem.controls.iter().copied().filter(|c| !pass.controls.contains(c)), id);
            mem.controls = pass.controls;
            mem.enterable = pass.enterable;
            mem.pressing = pass.pressing;
            let was = std::mem::replace(&mut mem.entered, pass.entered);
            if let Some(cell) = &mem.entered {
                mem.grid.activate(&props, cell);
            }
            if !entering && (mem.entered.is_some() || (was.is_some() && ctx.memory(|m| m.focused().is_none()))) {
                let none = egui::Modifiers::NONE;
                if ctx.input_mut(|i| i.consume_key(none, Key::Escape) || i.consume_key(none, Key::F2)) {
                    mem.entered = None;
                    to_grid = true;
                }
            }
            if was != mem.entered {
                mem.left = was;
                ctx.request_repaint();
            }
            if to_grid {
                ctx.memory_mut(|m| m.request_focus(id));
                ctx.request_repaint();
            }
            // Only a cell in this frame's accessibility tree: AccessKit panics on a missing one.
            let exposed = pass.active_exposed && ui.is_visible() && !ui.is_sizing_pass();
            if let Some(a) = active.filter(|_| focused && exposed) {
                let node = cell_id(id, a.row.as_ref(), a.column).accesskit_id();
                crate::a11y(&ctx, id, |n| n.set_active_descendant(node));
            }
        });

        // The scope's end checks for clicks elsewhere once more.
        if keep_focus && ctx.memory(|m| m.focused().is_none()) {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        crate::rove::resume(&ctx);
        if slot.is_some() {
            crate::rove::end_item(&ctx, crate::rove::Entry { focus: id, ids: vec![id], disabled });
        }
        let mut response = inner.response;
        let rect = response.rect;
        crate::a11y(&ctx, id, |n| n.set_bounds(crate::bounds(rect)));
        // Screen readers say that the current row is or isn't selected, not what happens to others.
        let others = several || selection.is_several() || (selection.is_empty() && !was_current);
        if sum.changed && config.mode == SelectionMode::Multiple && others {
            let all = selection.is_select_all(rows, &config);
            let words = crate::locale(&ctx).text().rows_selected(selection.keys_in_order(rows, &config).count(), all).into_owned();
            crate::announce(&ctx, words, Politeness::Polite);
        }
        value.store(selection, sum.changed, rows, &config);
        let sorted = sum.sort.is_some();
        if let Some((target, by)) = sort.zip(sorting).filter(|_| sorted) {
            *target = Some(by);
            // Screen readers aren't told that a column's sort direction changed.
            let words = crate::locale(&ctx).text().sorted_by(&columns[by.column].label, by.descending).into_owned();
            crate::announce(&ctx, words, Politeness::Assertive);
        }
        if sum.changed {
            response.mark_changed();
        }
        if sum.changed || sorted {
            ctx.request_repaint();
        }
        let active = mem.grid.active();
        ctx.data_mut(|d| d.insert_temp(mem_id, mem));
        GridOutput { response, changed: sum.changed.then_some(how), action: sum.action.map(|k| (k, how)), sorted, active }
    }
}

/// Where to scroll so that `size` points from `at` on show in `view` points, if they don't.
fn into_view(offset: f32, view: f32, at: f32, size: f32) -> Option<f32> {
    let to = if at < offset { at } else { offset.max((at + size - view).min(at)) };
    (to != offset).then_some(to)
}

fn cell_id<K: Hash + std::fmt::Debug>(grid: Id, row: Option<&K>, column: usize) -> Id {
    grid.with(("bisque::cell", row, column))
}

/// The scope of the controls in a cell.
fn controls_id(cell: Id) -> Id {
    cell.with("bisque::controls")
}

/// This frame's keys, in the order they came; what the grid uses is taken out of the input.
/// Returns whether a key enters the current cell.
#[allow(clippy::too_many_arguments)]
fn keys<K>(
    ctx: &Context,
    grid: &mut machine::Grid<K>,
    props: &Props<'_, K>,
    selection: &mut Selection<K>,
    rtl: bool,
    escape: bool,
    sum: &mut Outcome<K>,
    sorts: &mut Vec<usize>,
    enterable: &impl Fn(&Cell<K>) -> bool,
) -> bool
where
    K: Clone + Eq + Hash,
{
    let (mut events, now, mut held) = ctx.input(|i| (i.events.clone(), i.time, i.modifiers));
    let before = events.len();
    let mut enter = false;
    let mut add = |out: Outcome<K>| {
        sum.changed |= out.changed;
        sum.reveal |= out.reveal;
        sum.action = out.action.or(sum.action.take());
        sorts.extend(out.sort);
        !out.handled
    };
    events.retain(|event| match event {
        // The rest is for the control that gets focus.
        _ if enter => true,
        // Alt belongs to the window and the app (and AltGr types characters).
        Event::Key { key, pressed: true, repeat, modifiers: m, .. } => {
            held = *m;
            if m.alt {
                return true;
            }
            let k = match key {
                Key::Space if grid.is_searching(now) && !m.command => {
                    add(grid.type_char(props, selection, ' ', now));
                    return false;
                }
                Key::Enter | Key::F2 if !m.any() => {
                    enter = !*repeat && grid.active().is_some_and(|cell| enterable(&cell));
                    if enter {
                        return false;
                    }
                    if *key == Key::F2 {
                        return true;
                    }
                    GKey::Row(LKey::Enter)
                }
                Key::ArrowRight => [GKey::Next, GKey::Prev][usize::from(rtl)],
                Key::ArrowLeft => [GKey::Prev, GKey::Next][usize::from(rtl)],
                Key::Home => GKey::Home,
                Key::End => GKey::End,
                Key::ArrowDown => GKey::Row(LKey::Next),
                Key::ArrowUp => GKey::Row(LKey::Prev),
                Key::PageDown => GKey::Row(LKey::PageDown),
                Key::PageUp => GKey::Row(LKey::PageUp),
                Key::Space => GKey::Row(LKey::Space),
                Key::Enter => GKey::Row(LKey::Enter),
                Key::A if m.command && !m.shift => GKey::Row(LKey::SelectAll),
                Key::Escape if escape => GKey::Row(LKey::Escape),
                _ => return true,
            };
            if *repeat && matches!(k, GKey::Row(LKey::Space | LKey::Enter | LKey::SelectAll | LKey::Escape)) {
                // Holding a key acts once; the repeats go nowhere else either.
                return false;
            }
            add(grid.key(props, selection, k, modifiers(*m)))
        }
        Event::Text(text) if !(held.ctrl || held.alt || held.command || held.mac_cmd) => {
            let mut keep = true;
            for ch in text.chars().filter(|c| *c != ' ') {
                keep &= add(grid.type_char(props, selection, ch, now));
            }
            keep
        }
        _ => true,
    });
    if events.len() != before {
        ctx.input_mut(|i| i.events = events);
    }
    enter
}

/// Lay out what is in a cell. Its controls are Tab stops only while one of them has focus. `add`
/// returns whether the cell can be edited.
fn controls<K: Clone + Eq + Hash>(ui: &mut Ui, env: &Env<'_, K>, pass: &mut Pass<K>, id: Id, cell: Cell<K>, add: impl FnOnce(&mut Ui) -> bool) {
    let ctx = &env.ctx;
    let entered = env.entered.as_ref() == Some(&cell);
    let layer = ui.layer_id();
    let before = ctx.viewport(|v| v.this_pass.widgets.get_layer(layer).count());
    crate::rove::push_cell(ctx, controls_id(id), entered);
    let editable = add(ui);
    let entries = crate::rove::pop(ctx);
    let first = entries.iter().find(|e| !e.disabled).map(|e| e.focus);
    if editable || first.is_some() {
        pass.enterable.push(id);
    }
    // A field isn't one of the entries, so ask egui which widgets the cell has added.
    let added = |is: &dyn Fn(&egui::WidgetRect) -> bool| ctx.viewport(|v| v.this_pass.widgets.get_layer(layer).skip(before).find(|w| is(w)).map(|w| w.id));
    if entered && env.entering {
        if let Some(control) = first.or_else(|| added(&|w| w.enabled && w.sense.is_focusable())) {
            ctx.memory_mut(|m| m.request_focus(control));
        }
    }
    let focus = ctx.memory(|m| m.focused()).filter(|f| *f != env.id);
    if let Some(control) = focus.and_then(|f| added(&|w| w.id == f)) {
        pass.entered = Some(cell);
        pass.controls.push(control);
    }
    pass.controls.extend(entries.into_iter().flat_map(|e| e.ids));
}

#[allow(clippy::too_many_arguments)]
fn cell_ui(ui: &mut Ui, id: Id, parent: Id, rect: Rect, sense: Sense, disabled: bool, rtl: bool, spacing: Vec2, add: impl FnOnce(&mut Ui)) {
    let center = egui::Align::Center;
    let layout = if rtl { egui::Layout::right_to_left(center) } else { egui::Layout::left_to_right(center) };
    let mut builder = UiBuilder::new().scope_id(id).sense(sense).accessibility_parent(parent).max_rect(rect).layout(layout);
    if disabled {
        builder = builder.disabled();
    }
    ui.scope_builder(builder, |ui| {
        ui.set_min_size(rect.size());
        ui.set_clip_rect(ui.clip_rect().intersect(rect));
        ui.spacing_mut().item_spacing = spacing;
        ui.style_mut().interaction.selectable_labels = false;
        add(ui);
    });
}

/// One row in view, or the current one.
fn row<K>(ui: &mut Ui, env: &Env<'_, K>, pass: &mut Pass<K>, index: usize, rect: Rect, content: &mut impl FnMut(&mut Ui, &mut GridCell<'_, K>))
where
    K: Clone + Eq + Hash + std::fmt::Debug,
{
    let item = &env.rows.items()[index];
    let ctx = &env.ctx;
    let disabled = env.disabled || item.disabled;
    let selected = env.selection.is_selected(env.rows, &env.config, &item.key);
    let selectable = env.config.mode != SelectionMode::None;
    let row_id = env.id.with(("bisque::row", &item.key));
    let builder = UiBuilder::new().scope_id(row_id).sense(Sense::hover()).max_rect(rect).accessibility_parent(env.id);
    ui.scope_builder(builder, |ui| {
        ui.set_min_size(rect.size());
        let hovered = !disabled && crate::press::is_over(&ui.response());
        crate::a11y(ctx, row_id, |n| {
            n.set_role(accesskit::Role::Row);
            n.set_label(item.label.as_str());
            if !item.description.is_empty() {
                n.set_description(item.description.as_str());
            }
            n.set_row_index(index + 1);
            n.set_bounds(crate::bounds(rect));
            if selectable {
                n.set_selected(selected);
            }
            if disabled {
                n.set_disabled();
            }
        });
        for column in 0..env.columns.len() {
            let id = cell_id(env.id, Some(&item.key), column);
            let at = || Cell { row: Some(item.key.clone()), column };
            let is_active = env.is_active(Some(&item.key), column);
            let place = env.cell_rect(rect, column);
            let mut cell = GridCell {
                row: item,
                index,
                column,
                active: is_active && env.focused,
                focus_visible: is_active && env.ring,
                entered: env.entered.as_ref().is_some_and(|e| e.column == column && e.row.as_ref() == Some(&item.key)),
                selected,
                hovered,
                pressed: env.pressing.as_ref() == Some(&item.key),
                disabled,
                name: String::new(),
                editing: [&env.entered, &env.left].iter().any(|c| c.as_ref().is_some_and(|c| c.column == column && c.row.as_ref() == Some(&item.key))),
                editable: false,
            };
            cell_ui(ui, id, row_id, place, Sense::CLICK, disabled, env.rtl, env.spacing, |ui| {
                // A press on a control in it is the control's, but not a screen reader's click.
                let at_click = ctx.input(|i| i.has_accesskit_action_request(id, accesskit::Action::Click));
                let press = crate::press::drive(&ui.response(), PressConfig::BUTTON.disabled(disabled || (env.on_control && !at_click)));
                if let Some(how) = press.activated {
                    pass.pressed = Some((item.key.clone(), column, how));
                }
                if press.is_pressed {
                    pass.pressing = Some(item.key.clone());
                }
                if !disabled && crate::AtActions::read(ctx, id).focus {
                    pass.at_focus = Some(at());
                }
                crate::a11y(ctx, id, |n| {
                    n.set_role(accesskit::Role::GridCell);
                    n.set_column_index(column);
                    n.set_row_index(index + 1);
                    n.set_bounds(crate::bounds(place));
                    if selectable {
                        n.set_selected(selected);
                    }
                    if disabled {
                        n.set_disabled();
                    } else {
                        n.add_action(accesskit::Action::Click);
                        n.add_action(accesskit::Action::Focus);
                    }
                });
                controls(ui, env, pass, id, at(), |ui| {
                    crate::in_place(ui, place, |ui| content(ui, &mut cell));
                    cell.editable
                });
            });
            if cell.name.is_empty() && cell.editing {
                cell.name.clone_from(&env.columns[column].label);
            }
            let mut said = Vec::new();
            if is_active {
                if env.said.row && cell.name != item.label {
                    said.push(item.label.as_str());
                }
                if env.said.column {
                    said.push(env.columns[column].label.as_str());
                }
            }
            crate::a11y(ctx, id, |n| {
                if !cell.name.is_empty() {
                    n.set_label(cell.name.as_str());
                }
                if !said.is_empty() {
                    n.set_description(said.join(", "));
                }
            });
            pass.active_exposed |= is_active;
        }
    });
}

/// One column's header.
fn header_cell<K>(ui: &mut Ui, env: &Env<'_, K>, pass: &mut Pass<K>, row: Id, column: usize, rect: Rect, content: &mut impl FnMut(&mut Ui, &GridHeader<'_>))
where
    K: Clone + Eq + Hash + std::fmt::Debug,
{
    let ctx = &env.ctx;
    let id = cell_id(env.id, None::<&K>, column);
    let sortable = env.sortable[column];
    let sorted = env.sort.filter(|s| s.column == column).map(|s| s.descending);
    let is_active = env.is_active(None, column);
    let label = env.columns[column].label.as_str();
    let sense = if sortable { Sense::CLICK } else { Sense::hover() };
    cell_ui(ui, id, row, rect, sense, env.disabled, env.rtl, env.spacing, |ui| {
        let response = ui.response();
        let press = crate::press::drive(&response, PressConfig::BUTTON.disabled(env.disabled || !sortable));
        if let Some(how) = press.activated {
            pass.header = Some((column, how, press.times));
        }
        let focusable = env.header && !env.disabled;
        if focusable && crate::AtActions::read(ctx, id).focus {
            pass.at_focus = Some(Cell { row: None, column });
        }
        crate::a11y(ctx, id, |n| {
            n.set_role(accesskit::Role::ColumnHeader);
            n.set_label(label);
            n.set_column_index(column);
            n.set_row_index(0);
            n.set_bounds(crate::bounds(rect));
            if let Some(descending) = sorted {
                n.set_sort_direction(if descending { accesskit::SortDirection::Descending } else { accesskit::SortDirection::Ascending });
            }
            if env.disabled {
                n.set_disabled();
            }
            if focusable {
                n.add_action(accesskit::Action::Focus);
            }
            if focusable && sortable {
                n.add_action(accesskit::Action::Click);
            }
        });
        let look = GridHeader {
            column,
            label,
            sortable,
            sorted,
            active: is_active && env.focused,
            focus_visible: is_active && env.ring,
            hovered: sortable && crate::press::is_over(&response),
            pressed: press.is_pressed,
            disabled: env.disabled,
        };
        controls(ui, env, pass, id, Cell { row: None, column }, |ui| {
            crate::in_place(ui, rect, |ui| content(ui, &look));
            false
        });
    });
    pass.active_exposed |= is_active;
}
