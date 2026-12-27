//! Tooltips: `tooltip(&button.response, Tooltip::new("Saves it"))`, every frame, after what it belongs to.

use super::theme::{colors, current};
use bisque_ui::{Tooltip, TooltipOutput};
use egui::{Frame, Margin, Response, RichText, Ui};

/// Shows `tooltip` for `trigger`: while the pointer rests on it, and while it has the keyboard focus.
pub fn tooltip(trigger: &Response, tooltip: Tooltip) -> TooltipOutput {
    let text = tooltip.text().to_owned();
    tooltip.show(&trigger.ctx, trigger, |ui, _| paint(ui, &text))
}

/// The box of a tooltip, light on dark and dark on light so that it isn't taken for a part of the page.
pub fn paint(ui: &mut Ui, text: &str) {
    let c = colors(ui);
    let frame = Frame::new().fill(c.primary).corner_radius(current(ui.ctx()).radius).inner_margin(Margin::symmetric(10, 5));
    frame.show(ui, |ui| {
        ui.set_max_width(280.0);
        ui.label(RichText::new(text).color(c.primary_foreground));
    });
}
