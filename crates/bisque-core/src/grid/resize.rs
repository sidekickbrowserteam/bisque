//! Resizing the columns of a [`super::Grid`] (React Aria `useTableColumnResize` and
//! `TableColumnLayout`; APG window splitter).
//!
//! - **The app owns the widths** ([`ColumnWidths`]), by the columns' keys. A column that isn't in
//!   them is as wide as the app says, or shares what is left.
//! - **The edge that is moved stays where it is put:** the columns before it keep the width they
//!   have, those after it that share the rest go on sharing it.
//! - A [`Resizer`] is one resize from its start to its end, with a pointer or by keys. Until it
//!   ends the old widths can be given back.
//!
//! Places are measured from the start of the first column, whichever side that is on.

use std::collections::BTreeMap;

use super::column_widths;

/// How wide the part of a header is that resizes its column (WCAG 2.2, 2.5.8).
pub const HANDLE: f32 = 24.0;
/// How much of it is past the edge, over the next header: the rest of that one still sorts.
const PAST: f32 = 4.0;
/// How far an arrow key moves an edge (React Aria).
pub const STEP: f32 = 10.0;
/// How far it does with Shift, and Page Up and Page Down.
pub const LARGE_STEP: f32 = 50.0;

/// The widths the user gave to columns, by the columns' keys. Save it with [`ColumnWidths::iter`]
/// and collect it again from the same pairs. Widths of columns that aren't shown are kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColumnWidths(BTreeMap<String, f32>);

impl ColumnWidths {
    /// No column was resized.
    pub fn new() -> Self {
        Self::default()
    }

    /// The width given to this column.
    pub fn get(&self, key: &str) -> Option<f32> {
        self.0.get(key).copied()
    }

    /// Give this column a width. A number that is none is ignored.
    pub fn set(&mut self, key: impl Into<String>, points: f32) {
        if points.is_finite() {
            self.0.insert(key.into(), points.max(0.0));
        }
    }

    /// Let this column be as wide as the app says again.
    pub fn remove(&mut self, key: &str) {
        self.0.remove(key);
    }

    /// Let all columns be as wide as the app says again.
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// No column was resized.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The columns that have a width, in the order of their keys.
    pub fn iter(&self) -> impl Iterator<Item = (&str, f32)> {
        self.0.iter().map(|(key, points)| (key.as_str(), *points))
    }
}

impl<S: Into<String>> FromIterator<(S, f32)> for ColumnWidths {
    fn from_iter<I: IntoIterator<Item = (S, f32)>>(pairs: I) -> Self {
        let mut all = Self::new();
        pairs.into_iter().for_each(|(key, points)| all.set(key, points));
        all
    }
}

/// The columns as the app shows them this frame.
#[derive(Clone, Copy, Debug)]
pub struct Columns<'a> {
    /// Their keys, no two the same.
    pub keys: &'a [&'a str],
    /// Their own width, their least and their most, as for [`column_widths`].
    pub sizes: &'a [(Option<f32>, f32, f32)],
    /// Which of them can be resized.
    pub resizable: &'a [bool],
    /// The room they share.
    pub room: f32,
}

/// A step by a key or an assistive technology.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Wider by so much, or narrower.
    By(f32),
    /// As narrow as it may be.
    Least,
    /// As wide as it may be; nothing if there is no limit.
    Most,
}

impl Columns<'_> {
    /// How wide each column is.
    pub fn widths(&self, given: &ColumnWidths) -> Vec<f32> {
        let sizes: Vec<_> = self.sizes.iter().zip(self.keys).map(|(&(own, least, most), key)| (given.get(key).or(own), least, most)).collect();
        column_widths(self.room, &sizes)
    }

    /// Make `column` this wide, in whole points and within its limits. Returns whether that is
    /// another width than it has.
    pub fn resize(&self, given: &mut ColumnWidths, column: usize, points: f32) -> bool {
        let Some(&(_, least, most)) = self.sizes.get(column).filter(|_| !points.is_nan()) else { return false };
        let shown = self.widths(given);
        let to = points.round().min(most).max(least);
        if !to.is_finite() || to == shown[column] {
            return false;
        }
        // Those before it that share the rest would get another share, and move its start.
        for (before, &points) in shown.iter().enumerate().take(column) {
            if self.sizes[before].0.is_none() && given.get(self.keys[before]).is_none() {
                given.set(self.keys[before], points);
            }
        }
        given.set(self.keys[column], to);
        true
    }

    /// [`Columns::resize`] from the width it has.
    pub fn step(&self, given: &mut ColumnWidths, column: usize, step: Step) -> bool {
        let Some(&(_, least, most)) = self.sizes.get(column) else { return false };
        let to = match step {
            Step::By(points) => self.widths(given)[column] + points,
            Step::Least => least,
            Step::Most => most,
        };
        self.resize(given, column, to)
    }

    fn start(&self, given: &ColumnWidths, column: usize) -> f32 {
        self.widths(given)[..column].iter().sum()
    }
}

/// Where the handle of a column that ends at `edge` is, from and to. `end` is where everything ends:
/// the handle doesn't go past it, where it would be cut off.
pub fn handle(edge: f32, end: f32) -> (f32, f32) {
    let to = (edge + PAST).min(end).max(HANDLE);
    (to - HANDLE, to)
}

/// The column whose handle is at `x`: of several, that of the nearest edge, and of columns without
/// any width the last one, so that they can be made wider again. `edges` are where each column
/// starts, and the end of the last one.
pub fn handle_at(edges: &[f32], resizable: &[bool], end: f32, x: f32) -> Option<usize> {
    let on = |&column: &usize| {
        let (from, to) = handle(edges[column + 1], end);
        resizable[column] && (from..=to).contains(&x)
    };
    let off = |column: usize| (edges[column + 1] - x).abs();
    (0..resizable.len()).filter(on).min_by(|&a, &b| off(a).total_cmp(&off(b)).then(b.cmp(&a)))
}

/// One column from the start of a resize.
#[derive(Clone, Debug, PartialEq)]
struct Session {
    column: usize,
    key: String,
    before: ColumnWidths,
}

impl Session {
    fn new(columns: &Columns<'_>, given: &ColumnWidths, column: usize) -> Self {
        Self { column, key: columns.keys[column].to_owned(), before: given.clone() }
    }

    fn is_at(&self, columns: &Columns<'_>, column: usize) -> bool {
        columns.resizable.get(column) == Some(&true) && columns.keys[column] == self.key
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Drag {
    of: Session,
    /// Where it was pressed, and how far from the edge that is.
    from: f32,
    grab: f32,
    moved: bool,
}

/// A drag that ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Released {
    /// The column.
    pub column: usize,
    /// The widths are others than before.
    pub resized: bool,
}

/// The resizes in progress: at most one with a pointer and one by keys.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resizer {
    drag: Option<Drag>,
    keys: Option<Session>,
}

impl Resizer {
    /// The column whose edge is held.
    pub fn dragged(&self) -> Option<usize> {
        self.drag.as_ref().map(|d| d.of.column)
    }

    /// Follow this frame's columns: a column that is dragged and is elsewhere now is still the one
    /// that is dragged. If it is gone the drag is over; returns whether the widths changed by it.
    pub fn sync(&mut self, columns: &Columns<'_>, given: &ColumnWidths) -> bool {
        let Some(drag) = &mut self.drag else { return false };
        if !drag.of.is_at(columns, drag.of.column) {
            match (0..columns.keys.len()).find(|&c| drag.of.is_at(columns, c)) {
                Some(column) => drag.of.column = column,
                None => return self.release(given).is_some_and(|r| r.resized),
            }
        }
        false
    }

    /// The handle of `column` was pressed at `x`.
    pub fn press(&mut self, columns: &Columns<'_>, given: &ColumnWidths, column: usize, x: f32) {
        let edge = columns.start(given, column) + columns.widths(given)[column];
        self.drag = Some(Drag { of: Session::new(columns, given, column), from: x, grab: x - edge, moved: false });
    }

    /// The pointer is at `x`: the edge goes there. Returns whether the widths changed.
    pub fn drag(&mut self, columns: &Columns<'_>, given: &mut ColumnWidths, x: f32) -> bool {
        let Some(drag) = &mut self.drag else { return false };
        drag.moved |= x != drag.from;
        let to = x - drag.grab - columns.start(given, drag.of.column);
        drag.moved && columns.resize(given, drag.of.column, to)
    }

    /// The pointer was let go.
    pub fn release(&mut self, given: &ColumnWidths) -> Option<Released> {
        self.drag.take().map(|d| Released { column: d.of.column, resized: d.of.before != *given })
    }

    /// Stop the drag and give back the widths from before it.
    pub fn cancel(&mut self, given: &mut ColumnWidths) {
        if let Some(drag) = self.drag.take() {
            *given = drag.of.before;
        }
    }

    /// The keys act on the handle of `column` from now on. Returns whether they didn't before.
    pub fn enter(&mut self, columns: &Columns<'_>, given: &ColumnWidths, column: usize) -> bool {
        let new = !self.entered(columns, column);
        if new {
            self.keys = Some(Session::new(columns, given, column));
        }
        new
    }

    /// Do the keys act on the handle of `column`, and is that still the same column?
    pub fn entered(&self, columns: &Columns<'_>, column: usize) -> bool {
        self.keys.as_ref().is_some_and(|k| k.column == column && k.is_at(columns, column))
    }

    /// Do the keys act on a handle?
    pub fn is_entered(&self) -> bool {
        self.keys.is_some()
    }

    /// The handle was left. Returns whether the widths are others than before.
    pub fn leave(&mut self, given: &ColumnWidths) -> bool {
        self.keys.take().is_some_and(|k| k.before != *given)
    }

    /// The handle was left, and the widths from before are given back.
    pub fn give_up(&mut self, given: &mut ColumnWidths) {
        if let Some(keys) = self.keys.take() {
            *given = keys.before;
        }
    }
}

#[cfg(test)]
mod tests;
