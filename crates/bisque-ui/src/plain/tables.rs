//! The plain look of grids, codes, bars and rows of buttons.

use super::parts::{from_start, link_color, text_color};
use super::*;
use crate::{CodeFieldParts, GridCell, GridHeader, MenuButtonState};

/// One box of a code.
const SLOT: f32 = 30.0;

/// The boxes of a code field, each with one character, in rows no wider than there is room.
pub fn code_field(ui: &mut Ui, field: &mut CodeFieldParts) {
    let state = field.state();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(4.0);
        for index in 0..field.length() {
            field.slot(ui, index, |ui, slot| {
                let (rect, _) = ui.allocate_exact_size(vec2(SLOT, height(ui)), Sense::hover());
                ui.painter().rect_filled(rect, radius(ui), faded(ui, state.disabled, ui.visuals().extreme_bg_color));
                field_edge(ui, rect, state.disabled, state.invalid, slot.active);
                if let Some(c) = slot.character {
                    let galley = WidgetText::from(c.to_string()).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, TextStyle::Body);
                    let at = pos2(rect.center().x - galley.size().x / 2.0, level(ui, rect, &TextStyle::Body, galley.size().y));
                    ui.painter().galley_with_override_text_color(at, galley, faded(ui, state.disabled, text_color(ui.visuals())));
                }
            });
        }
    });
}

/// The header of a column of a grid: its name, an arrow if the rows are sorted by it, and the line that makes it wider.
pub fn grid_header(ui: &mut Ui, header: &GridHeader<'_>) {
    let v = ui.visuals().clone();
    let rect = ui.max_rect();
    let fill = if header.hovered && header.sortable { v.widgets.hovered.weak_bg_fill } else { v.faint_bg_color };
    ui.painter().rect_filled(rect, 0.0, fill);
    let line = v.widgets.noninteractive.bg_stroke;
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, line);
    ui.add_space(8.0);
    let color = faded(ui, header.disabled, v.strong_text_color());
    let title = header.text(ui, egui::RichText::new(header.label).color(color));
    if let Some(descending) = header.sorted {
        let (place, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
        let (y, c) = (if descending { 2.0 } else { -2.0 }, place.center());
        ui.painter().line([vec2(-4.0, -y), vec2(0.0, y), vec2(4.0, -y)].map(|p| c + p).to_vec(), Stroke::new(LINE, color));
        header.needs(8.0 + title.intrinsic_size().map_or(0.0, |size| size.x) + 14.0 + 2.0 * ui.spacing().item_spacing.x);
    }
    if let Some(handle) = header.handle {
        let used = handle.hovered || handle.dragged || handle.focused;
        let x = if ui.layout().prefer_right_to_left() { rect.left() + 1.5 } else { rect.right() - 1.5 };
        ui.painter().vline(x, rect.y_range(), if used { Stroke::new(3.0, link_color(&v)) } else { line });
    }
    ring(ui, rect.shrink(2.0), CornerRadius::same(3), header.focus_visible);
}

/// A cell of a grid with `text`. The cells of a row that is chosen have the colour of what is on, paler.
pub fn grid_cell<K>(ui: &mut Ui, cell: &mut GridCell<'_, K>, text: impl Into<String>) {
    let v = ui.visuals().clone();
    let fill = match cell {
        GridCell { disabled: true, .. } => Color32::TRANSPARENT,
        GridCell { selected: true, .. } => on(&v).gamma_multiply(0.2),
        GridCell { pressed: true, .. } => v.widgets.active.weak_bg_fill,
        GridCell { hovered: true, .. } => v.widgets.hovered.weak_bg_fill,
        _ => Color32::TRANSPARENT,
    };
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0.0, fill);
    ring(ui, rect.shrink(2.0), CornerRadius::same(3), cell.focus_visible);
    ui.add_space(8.0);
    ui.visuals_mut().override_text_color = Some(faded(ui, cell.disabled, text_color(&v)));
    cell.text(ui, text);
}

/// The name of a menu in a menu bar: a surface only while it is open or under the pointer.
pub fn bar_item(ui: &mut Ui, state: &MenuButtonState, text: &str) -> Rect {
    let size = vec2(text_width(ui, text, TextStyle::Body).ceil() + 2.0 * PAD, height(ui) - 4.0);
    let (rect, _) = ui.allocate_exact_size(size.max(Vec2::splat(TARGET)), Sense::hover());
    let v = ui.visuals();
    if (state.open || state.hovered || state.pressed) && !state.disabled {
        ui.painter().rect_filled(rect, radius(ui), v.widgets.hovered.weak_bg_fill);
    }
    let color = faded(ui, state.disabled, text_color(v));
    let inside = rect.shrink2(vec2(PAD, 0.0));
    row_text(ui, from_start(ui, inside, inside.width() + 1.0), text, color, 0.0);
    focus_ring(ui, rect, state.focus_visible);
    rect
}

pub(crate) fn place_bar_item(ui: &mut Ui, text: &str) {
    let width = text_width(ui, text, TextStyle::Body).ceil() + 2.0 * PAD;
    next_line(ui, width);
}
