//! Lines between parts of a page: `separator(ui, Separator::new())`.

use super::theme::colors;
use bisque_ui::Separator;
use egui::{vec2, Response, Sense, Stroke, Ui};

/// Shows a line across, or one down for a vertical `separator`.
pub fn separator(ui: &mut Ui, separator: Separator) -> Response {
    let down = separator.is_vertical();
    separator.show(ui, |ui| {
        if down {
            let (rect, _) = ui.allocate_exact_size(vec2(9.0, 24.0), Sense::hover());
            ui.painter().vline(rect.center().x, rect.y_range(), Stroke::new(1.0, colors(ui).border));
        } else {
            line(ui, 17.0);
        }
    })
}

/// A line across in the middle of `height`, only painted.
pub fn line(ui: &mut Ui, height: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(1.0, colors(ui).border));
}
