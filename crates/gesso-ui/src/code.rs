//! Codes, one box for each character: `code_field(ui, CodeField::new("Code", &mut code, 6))`.

use super::field::{edge, labelled};
use super::theme::{colors, current, off};
use bisque_ui::{plain, CodeField, CodeFieldOutput, CodeFieldParts};
use egui::{pos2, vec2, Sense, TextStyle, TextWrapMode, Ui, Vec2, WidgetText};

/// Shows `field` with its name above it and its description below.
pub fn code_field(ui: &mut Ui, field: CodeField<'_>) -> CodeFieldOutput {
    let (name, says, invalid) = (field.name().to_owned(), field.about().to_owned(), field.is_invalid());
    let width = ui.spacing().text_edit_width.min(ui.available_width());
    labelled(ui, &name, &says, invalid, width, |ui| field.show(ui, paint))
}

/// Paints the boxes, in rows no wider than there is room, for `CodeField::show`.
pub fn paint(ui: &mut Ui, parts: &mut CodeFieldParts) {
    let (theme, c, state) = (current(ui.ctx()), colors(ui), parts.state());
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(6.0);
        for index in 0..parts.length() {
            // egui itself wraps only what is one widget.
            plain::next_line(ui, theme.height);
            parts.slot(ui, index, |ui, slot| {
                let (rect, _) = ui.allocate_exact_size(vec2(theme.height, theme.height), Sense::hover());
                ui.painter().rect_filled(rect, theme.radius, off(ui, c.background, state.disabled));
                edge(ui, rect, slot.active, state.invalid, state.disabled);
                if let Some(character) = slot.character {
                    let text = WidgetText::from(character.to_string());
                    let galley = text.into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, TextStyle::Body);
                    let at = pos2(rect.center().x - galley.size().x / 2.0, plain::level(ui, rect, &TextStyle::Body, galley.size().y));
                    ui.painter().galley_with_override_text_color(at, galley, off(ui, c.foreground, state.disabled));
                }
            });
        }
    });
}
