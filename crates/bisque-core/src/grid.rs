//! Grid: rows of cells moved through with the arrow keys, with a header that sorts (APG Grid;
//! React Aria `Table`).
//!
//! The rows are a [`crate::listbox`]: moving up and down, typeahead, ranges and the selection of
//! whole rows are its own. This module adds the column, and the header above the first row:
//!
//! - **Left and Right, Home and End** move along the row and select nothing. **Ctrl+Home and
//!   Ctrl+End** go to the first and last cell of the grid.
//! - **Up from the first row** goes to the column's header, if any column can be sorted or resized
//!   ([`resize`]). A header that does nothing needs no focus (APG).
//! - **Space or Enter on a header** sorts by its column; again, the other way round.

use std::hash::Hash;

use crate::collection::Collection;
use crate::listbox::{self, ListBox};
use crate::modality::PointerType;
use crate::navigation::{self, Wrap};
use crate::selection::{Modifiers, Selection, SelectionConfig};

pub mod resize;

pub use resize::ColumnWidths;

/// What the rows are sorted by. The app sorts them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    /// The column.
    pub column: usize,
    /// Largest first.
    pub descending: bool,
}

impl Sort {
    /// The sort after `column`'s header is pressed: ascending, or the other way round if it is
    /// already sorted by it.
    pub fn next(current: Option<Sort>, column: usize) -> Sort {
        Sort { column, descending: current.is_some_and(|s| s.column == column && !s.descending) }
    }
}

/// The grid as the caller shows it this frame.
#[derive(Clone, Copy, Debug)]
pub struct Props<'a, K> {
    /// The rows; a row's label is what typing finds.
    pub rows: &'a Collection<K>,
    /// For each column, whether its header sorts.
    pub sortable: &'a [bool],
    /// Headers do something else than sort, so they can be entered also if none sorts.
    pub enter_header: bool,
    /// How rows are selected.
    pub selection: SelectionConfig,
    /// How many rows Page Up and Page Down move by.
    pub page: usize,
    /// Enter and a double click run a row's action instead of selecting.
    pub actions: bool,
}

impl<K> Props<'_, K> {
    fn header(&self) -> bool {
        self.enter_header || self.sortable.contains(&true)
    }

    fn list(&self) -> listbox::Props<'_, K> {
        listbox::Props { items: self.rows, selection: self.selection, wrap: Wrap::Stop, page: self.page, actions: self.actions }
    }
}

/// A key the grid handles, already mirrored for right-to-left layouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// The cell after.
    Next,
    /// The cell before.
    Prev,
    /// The first cell of the row; of the grid with Ctrl.
    Home,
    /// The last cell of the row; of the grid with Ctrl.
    End,
    /// A key that moves between rows or selects them. Home and End have no place here.
    Row(listbox::Key),
}

/// What a key or a press did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome<K> {
    /// The grid used it.
    pub handled: bool,
    /// The selection changed.
    pub changed: bool,
    /// Bring the current cell into view.
    pub reveal: bool,
    /// Run this row's action.
    pub action: Option<K>,
    /// Sort by this column ([`Sort::next`]).
    pub sort: Option<usize>,
}

impl<K> Default for Outcome<K> {
    fn default() -> Self {
        Self { handled: false, changed: false, reveal: false, action: None, sort: None }
    }
}

impl<K> From<listbox::Outcome<K>> for Outcome<K> {
    fn from(o: listbox::Outcome<K>) -> Self {
        Self { handled: o.handled, changed: o.changed, reveal: o.reveal, action: o.action, sort: None }
    }
}

/// The current cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell<K> {
    /// Its row; `None` in the header.
    pub row: Option<K>,
    /// Its column.
    pub column: usize,
}

/// A grid's state between frames. Call [`Grid::sync`] first in every frame.
#[derive(Clone, Debug)]
pub struct Grid<K> {
    list: ListBox<K>,
    column: usize,
    in_header: bool,
}

impl<K> Default for Grid<K> {
    fn default() -> Self {
        Self { list: ListBox::default(), column: 0, in_header: false }
    }
}

impl<K: Clone + Eq + Hash> Grid<K> {
    /// The current cell. `None` before the grid first got focus, and when it has no usable cell.
    pub fn active(&self) -> Option<Cell<K>> {
        let row = if self.in_header { None } else { Some(self.list.active()?.clone()) };
        Some(Cell { row, column: self.column })
    }

    /// Follow this frame's rows and columns. Returns whether the current cell changed.
    pub fn sync(&mut self, props: &Props<'_, K>) -> bool {
        if props.sortable.is_empty() {
            let changed = self.active().is_some();
            *self = Self::default();
            return changed;
        }
        let before = self.column;
        self.column = self.column.min(props.sortable.len().saturating_sub(1));
        let mut changed = self.column != before;
        let had = self.list.active().is_some();
        changed |= self.list.sync(&props.list());
        if self.in_header && !props.header() {
            self.in_header = false;
            self.first_row(props);
            changed = true;
        } else if had && self.list.active().is_none() && props.header() && !self.in_header {
            // The last row went away.
            self.in_header = true;
        }
        changed
    }

    fn first_row(&mut self, props: &Props<'_, K>) {
        if self.list.active().is_none() {
            if let Some(i) = navigation::first(props.rows.len(), |i| props.rows.is_disabled(i)) {
                self.list.activate(&props.list(), &props.rows.items()[i].key);
            }
        }
    }

    /// The grid got keyboard focus: choose the current row as a list does; the column stays.
    pub fn focus_in(&mut self, props: &Props<'_, K>, selection: &Selection<K>) {
        if props.sortable.is_empty() || (self.in_header && props.header()) {
            return;
        }
        self.list.focus_in(&props.list(), selection);
        self.in_header = self.list.active().is_none() && props.header();
    }

    /// The grid lost keyboard focus.
    pub fn focus_out(&mut self) {
        self.list.focus_out();
    }

    /// Make a cell current without touching the selection.
    pub fn activate(&mut self, props: &Props<'_, K>, cell: &Cell<K>) -> bool {
        if cell.column >= props.sortable.len() {
            return false;
        }
        let there = match &cell.row {
            Some(row) => self.list.activate(&props.list(), row),
            None => props.header(),
        };
        if there {
            self.in_header = cell.row.is_none();
            self.column = cell.column;
        }
        there
    }

    /// A key was pressed while the grid has focus.
    pub fn key(&mut self, props: &Props<'_, K>, selection: &mut Selection<K>, key: Key, modifiers: Modifiers) -> Outcome<K> {
        let Some(last) = props.sortable.len().checked_sub(1).filter(|_| self.active().is_some()) else { return Outcome::default() };
        let moved = Outcome { handled: true, reveal: true, ..Outcome::default() };
        match key {
            Key::Next | Key::Prev | Key::Home | Key::End => {
                self.column = match key {
                    Key::Next => (self.column + 1).min(last),
                    Key::Prev => self.column.saturating_sub(1),
                    Key::Home => 0,
                    _ => last,
                };
                if !modifiers.toggle || matches!(key, Key::Next | Key::Prev) {
                    return moved;
                }
                let to = if key == Key::Home { listbox::Key::Home } else { listbox::Key::End };
                self.go_to_row(props, selection, to, modifiers).unwrap_or(moved)
            }
            Key::Row(key @ (listbox::Key::SelectAll | listbox::Key::Escape)) => self.list.key(&props.list(), selection, key, modifiers).into(),
            Key::Row(listbox::Key::Space | listbox::Key::Enter) if self.in_header => self.press_header(props, self.column),
            Key::Row(listbox::Key::Prev | listbox::Key::PageUp) if self.in_header => moved,
            // Into the rows: always the first one.
            Key::Row(listbox::Key::Next | listbox::Key::PageDown) if self.in_header => {
                self.go_to_row(props, selection, listbox::Key::Home, Modifiers { shift: false, ..modifiers }).unwrap_or(moved)
            }
            Key::Row(listbox::Key::Prev) if props.header() && !modifiers.shift => {
                let before = self.list.active().cloned();
                let out = self.list.key(&props.list(), selection, listbox::Key::Prev, modifiers);
                self.in_header = self.list.active() == before.as_ref();
                out.into()
            }
            Key::Row(key) => self.list.key(&props.list(), selection, key, modifiers).into(),
        }
    }

    /// Go to the first or last row. `None` if no row can be current.
    fn go_to_row(&mut self, props: &Props<'_, K>, selection: &mut Selection<K>, key: listbox::Key, modifiers: Modifiers) -> Option<Outcome<K>> {
        let out = self.list.key(&props.list(), selection, key, modifiers);
        out.handled.then(|| {
            self.in_header = false;
            out.into()
        })
    }

    /// Is a search in progress, so that Space is part of it?
    pub fn is_searching(&self, now: f64) -> bool {
        self.list.is_searching(now)
    }

    /// A character was typed: go to the next row starting with the search; the column stays.
    pub fn type_char(&mut self, props: &Props<'_, K>, selection: &mut Selection<K>, ch: char, now: f64) -> Outcome<K> {
        if props.sortable.is_empty() {
            return Outcome::default();
        }
        let out = self.list.type_char(&props.list(), selection, ch, now);
        self.in_header &= !out.handled;
        out.into()
    }

    /// A cell was pressed; `action` is Enter or the second click of a double click.
    #[allow(clippy::too_many_arguments)]
    pub fn press(
        &mut self,
        props: &Props<'_, K>,
        selection: &mut Selection<K>,
        row: &K,
        column: usize,
        pointer: PointerType,
        modifiers: Modifiers,
        action: bool,
    ) -> Outcome<K> {
        if !self.activate(props, &Cell { row: Some(row.clone()), column }) {
            return Outcome::default();
        }
        self.list.press(&props.list(), selection, row, pointer, modifiers, action).into()
    }

    /// A column's header was pressed. Returns the column to sort by, if it sorts.
    pub fn press_header(&mut self, props: &Props<'_, K>, column: usize) -> Outcome<K> {
        if !props.sortable.get(column).is_some_and(|s| *s) {
            return Outcome::default();
        }
        self.activate(props, &Cell { row: None, column });
        Outcome { handled: true, reveal: true, sort: Some(column), ..Outcome::default() }
    }
}

/// The width of each column in `room`: a column is as wide as `widths` says, the others share what
/// is left equally, each at least and at most as wide as its `(min, max)`. What one can't take or
/// give goes to the rest. Wider than `room` in all, if the least widths are.
pub fn column_widths(room: f32, columns: &[(Option<f32>, f32, f32)]) -> Vec<f32> {
    let clamp = |i: usize, w: f32| w.min(columns[i].2).max(columns[i].1);
    let mut out: Vec<Option<f32>> = columns.iter().enumerate().map(|(i, c)| c.0.map(|w| clamp(i, w))).collect();
    loop {
        let open: Vec<usize> = (0..out.len()).filter(|&i| out[i].is_none()).collect();
        if open.is_empty() {
            return out.into_iter().flatten().collect();
        }
        let share = (room - out.iter().flatten().sum::<f32>()) / open.len() as f32;
        // Those the share doesn't fit are settled first, the side that is off by more (as CSS
        // flexible lengths): the others then share what that leaves.
        let off: f32 = open.iter().map(|&i| clamp(i, share) - share).sum();
        let mut settled = false;
        for &i in &open {
            let w = clamp(i, share);
            if (w > share && off >= 0.0) || (w < share && off <= 0.0) {
                (out[i], settled) = (Some(w), true);
            }
        }
        if !settled {
            open.iter().for_each(|&i| out[i] = Some(share));
        }
    }
}

#[cfg(test)]
mod tests;
