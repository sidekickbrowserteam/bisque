//! A list whose rows the user puts in another order (React Aria `useDraggableCollection` with `onReorder`): each row is a
//! [`Draggable`], and between the rows are the places to drop it.
//!
//! - One Tab stop; Up and Down go from row to row, Home and End to the first and the last.
//! - Enter or Space picks a row up; then Down, Up, Tab and Shift+Tab go from place to place, Enter puts it there. The
//!   focus goes along with the row.
//! - A row that would stay where it is has no place there.
//! - Dragging is hard for some: give them another way too, such as "Move up" in a menu (WCAG 2.5.7).

use bisque_core::navigation::Wrap;
use bisque_core::roving::{Orientation, Roving};
use egui::{accesskit, Id, Rect, Response, Sense, Ui, UiBuilder};

use crate::drag::{DragState, Draggable, Place};

/// What is dragged: a row of one list, and which one.
struct Row {
    list: Id,
    index: usize,
}

/// What happened this frame.
#[derive(Clone, Debug)]
pub struct SortableOutput {
    /// The list's response.
    pub response: Response,
    /// A row went from here to there (already done in the list of the app).
    pub moved: Option<(usize, usize)>,
    /// The row is dropped here on release: a line between two rows, to paint. It has no height.
    pub line: Option<Rect>,
    /// A row was clicked, not dragged.
    pub clicked: Option<usize>,
}

/// A list named `label` whose rows can be put in another order.
pub struct Sortable {
    label: String,
    disabled: bool,
}

impl Sortable {
    /// A list named `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), disabled: false }
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Lay out `rows` below each other, each with `row`. `name` names one, for a screen reader; it should differ from the
    /// others, and stay the same when the row moves.
    pub fn show<T>(self, ui: &mut Ui, rows: &mut Vec<T>, name: impl Fn(&T) -> String, mut row: impl FnMut(&mut Ui, &T, &DragState)) -> SortableOutput {
        let Self { label, disabled } = self;
        let ctx = ui.ctx().clone();
        let disabled = disabled || !ui.is_enabled();
        let id = crate::control::stable_id(ui, ("bisque::sortable", &label));
        let names: Vec<String> = rows.iter().map(name).collect();
        let (mut clicked, mut moved, mut line) = (None, None, None);
        let builder = UiBuilder::new().scope_id(id).sense(Sense::hover()).layout(crate::column(&ctx));
        let shown = ui.scope_builder(builder, |ui| {
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::Group);
                n.set_label(label);
                n.set_size_of_set(rows.len());
                if disabled {
                    n.set_disabled();
                }
            });
            let last_key = id.with("last");
            let last: Option<usize> = ctx.data(|d| d.get_temp(last_key));
            let before = crate::rove::previous(&ctx, id);
            crate::rove::push(&ctx, id, Orientation::Vertical, |prev| last.filter(|&i| i < prev.len()));
            let mut at = Vec::with_capacity(rows.len());
            for (index, item) in rows.iter().enumerate() {
                let out = Draggable::new(names[index].as_str(), Row { list: id, index }).disabled(disabled).show(ui, |ui, st| row(ui, item, st));
                crate::a11y(&ctx, out.response.id, |n| n.set_position_in_set(index));
                crate::reveal_focus(ui, out.response.id, out.response.rect);
                clicked = clicked.or(out.clicked.then_some(index));
                at.push(out.response);
            }
            let entries = crate::rove::pop(&ctx);
            crate::rove::leave_heirs(&ctx, &before, &entries);
            let rover = Roving { orientation: Orientation::Vertical, wrap: Wrap::Stop, direction: crate::locale(&ctx).dir() };
            let heir = crate::rove::heir(&ctx, &before, &entries);
            if let Some(t) = heir.or_else(|| crate::rove::navigate(&ctx, &entries, rover)) {
                ctx.memory_mut(|m| m.request_focus(entries[t].focus));
                ctx.data_mut(|d| d.insert_temp(last_key, t));
            } else if let Some(f) = crate::rove::focused_in(&ctx, &entries) {
                ctx.data_mut(|d| d.insert_temp(last_key, f));
            }

            if !crate::drag::is_dropping(&ctx) {
                return;
            }
            // The places, from the middle of a row to the middle of the next.
            let all = at.iter().fold(Rect::NOTHING, |all, r| all.union(r.rect));
            for gap in 0..=at.len() {
                let (above, below) = (gap.checked_sub(1).map(|i| at[i].rect), at.get(gap).map(|r| r.rect));
                let y = match (above, below) {
                    (Some(a), Some(b)) => (a.bottom() + b.top()) / 2.0,
                    (None, Some(b)) => b.top(),
                    (Some(a), None) => a.bottom(),
                    (None, None) => break,
                };
                let half = |r: Option<Rect>| r.map_or(y, |r| r.center().y);
                let rect = Rect::from_x_y_ranges(all.x_range(), half(above)..=half(below));
                let place_id = id.with(("place", gap));
                let place = Place::<Row>::begin(ui, place_id, disabled, |r| r.list == id && gap != r.index && gap != r.index + 1);
                if !place.state.possible && place.dropped().is_none() {
                    continue;
                }
                if place.state.over {
                    line = Some(Rect::from_x_y_ranges(all.x_range(), y..=y));
                }
                // (Asked before: in the pass it is dropped the place takes no focus any more.)
                let by_keys = ctx.memory(|m| m.has_focus(place_id));
                ui.interact(rect, place_id, place.sense(false));
                let name = |i: usize| names.get(i).map(String::as_str);
                let label = crate::locale(&ctx).text().insert_between(gap.checked_sub(1).and_then(name), name(gap)).into_owned();
                if let (Some(from), _) = place.end(ui, place_id, label, rect) {
                    let from = from.index;
                    if from < rows.len() {
                        let to = if gap > from { gap - 1 } else { gap };
                        moved = Some((from, to));
                        // (The focus of the keyboard went to the place. It goes along with the row.)
                        if by_keys {
                            ctx.memory_mut(|m| m.request_focus(at[from].id));
                        }
                    }
                }
            }
        });
        if let Some((from, to)) = moved {
            let row = rows.remove(from);
            rows.insert(to, row);
            ctx.request_repaint();
        }
        SortableOutput { response: shown.response, moved, line, clicked }
    }
}
