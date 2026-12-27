//! Colours: `color_picker(ui, ["Colour", "Hex code"], &mut color, false)`, and `color_field` for its hex code alone.

use super::field::{labelled, paint};
use bisque_ui::{plain, Channel, Color, ColorArea, ColorField, ColorFieldOutput, ColorSlider};
use egui::{vec2, Ui};

/// How high the area is.
const AREA: f32 = 140.0;

/// Shows `field` with its name above it.
pub fn color_field(ui: &mut Ui, field: ColorField<'_>) -> ColorFieldOutput {
    let name = field.name().to_owned();
    let width = ui.spacing().text_edit_width.min(ui.available_width());
    labelled(ui, &name, "", false, width, |ui| {
        field.show(ui, |ui, parts| {
            paint(ui, parts, width);
        })
    })
}

/// An area for how strong and how light `color` is, a slider for its hue, one for how opaque it is if `alpha`, and its hex
/// code. `area` and `hex` name the area and the field. Was it changed?
pub fn color_picker(ui: &mut Ui, [area, hex]: [&str; 2], color: &mut Color, alpha: bool) -> bool {
    let width = ui.spacing().text_edit_width.min(ui.available_width());
    let shown = ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        let mut changed = ColorArea::new(area, color).show(ui, vec2(width, AREA), plain::color_area).changed.is_some();
        let channels = if alpha { [Some(Channel::Hue), Some(Channel::Alpha)] } else { [Some(Channel::Hue), None] };
        for channel in channels.into_iter().flatten() {
            changed |= ColorSlider::new(channel, color).ui(ui, width).changed.is_some();
        }
        changed | color_field(ui, ColorField::new(hex, color).alpha(alpha)).changed
    });
    shown.inner
}
