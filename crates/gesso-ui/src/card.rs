//! A box for what belongs together: `card(ui, |ui| …)`.

use super::theme::{colors, current};
use egui::{CornerRadius, Frame, Margin, RichText, Stroke, TextStyle, Ui};

/// A box as wide as there is room, with what `add` lays out in it.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let c = colors(ui);
    let corner = CornerRadius::same(current(ui.ctx()).radius + 4);
    let frame = Frame::new().fill(c.popover).stroke(Stroke::new(1.0, c.border)).corner_radius(corner).inner_margin(Margin::same(16));
    let shown = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    });
    shown.inner
}

/// The title of a card or a dialog.
pub fn title(ui: &mut Ui, text: &str) {
    let size = TextStyle::Body.resolve(ui.style()).size * 1.2;
    ui.label(RichText::new(text).size(size).color(colors(ui).foreground));
}
