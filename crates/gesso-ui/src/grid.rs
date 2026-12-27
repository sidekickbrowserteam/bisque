//! Tables: `grid(ui, Grid::single("Files", &columns, &files, &mut file), |file, column| …)`.

use super::theme::{colors, mix, off};
use bisque_ui::{Grid, GridCell, GridHeader, GridOutput, Item};
use egui::{vec2, Color32, CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};
use std::fmt::Debug;
use std::hash::Hash;

const PAD: f32 = 10.0;

/// Shows `grid`. `text` tells what a row says in a column, counted from 0.
pub fn grid<K>(ui: &mut Ui, grid: Grid<'_, K>, mut text: impl FnMut(&Item<K>, usize) -> String) -> GridOutput<K>
where
    K: Clone + Eq + Hash + Debug + Send + Sync + 'static,
{
    grid.show(ui, header, |ui, state| {
        let says = text(state.row, state.column);
        cell(ui, state, says);
    })
}

/// Paints the header of a column: its name, an arrow if the rows are sorted by it, and the line that makes it wider.
pub fn header(ui: &mut Ui, header: &GridHeader<'_>) {
    let (c, rect) = (colors(ui), ui.max_rect());
    let strong = header.hovered && header.sortable && !header.disabled;
    ui.painter().rect_filled(rect, 0.0, if strong { c.accent } else { Color32::TRANSPARENT });
    let line = Stroke::new(1.0, c.border);
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, line);
    ui.add_space(PAD);
    let ink = off(ui, if strong || header.sorted.is_some() { c.foreground } else { c.muted_foreground }, header.disabled);
    let title = header.text(ui, RichText::new(header.label).color(ink));
    if let Some(descending) = header.sorted {
        let (place, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
        let y = if descending { 2.0 } else { -2.0 };
        let arrow = [vec2(-4.0, -y), vec2(0.0, y), vec2(4.0, -y)].map(|p| place.center() + p);
        ui.painter().line(arrow.to_vec(), Stroke::new(1.5, ink));
        header.needs(PAD + title.intrinsic_size().map_or(0.0, |size| size.x) + 14.0 + 2.0 * ui.spacing().item_spacing.x);
    }
    if let Some(handle) = header.handle {
        let used = handle.hovered || handle.dragged || handle.focused;
        let x = if ui.layout().prefer_right_to_left() { rect.left() + 1.5 } else { rect.right() - 1.5 };
        ui.painter().vline(x, rect.y_range(), if used { Stroke::new(3.0, c.ring) } else { line });
    }
    focus(ui, rect, header.focus_visible);
}

/// Paints a cell with `text`, for `Grid::show` where other cells have more than text.
pub fn cell<K>(ui: &mut Ui, cell: &mut GridCell<'_, K>, text: impl Into<String>) {
    let (c, rect) = (colors(ui), ui.max_rect());
    let surface = match (cell.disabled, cell.selected, cell.hovered || cell.pressed) {
        (true, ..) | (_, false, false) => Color32::TRANSPARENT,
        // Darker than a row under the pointer.
        (_, true, _) => mix(c.background, c.foreground, 0.16),
        (_, _, true) => c.accent,
    };
    ui.painter().rect_filled(rect, 0.0, surface);
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, c.border));
    focus(ui, rect, cell.focus_visible);
    ui.add_space(PAD);
    ui.visuals_mut().override_text_color = Some(off(ui, c.foreground, cell.disabled));
    cell.text(ui, text);
}

/// Inside: the next cell is right beside it.
fn focus(ui: &Ui, rect: Rect, visible: bool) {
    if visible {
        ui.painter().rect_stroke(rect.shrink(1.0), CornerRadius::same(3), Stroke::new(2.0, colors(ui).ring), StrokeKind::Inside);
    }
}
