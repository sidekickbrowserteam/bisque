//! Dialogs and popovers: `dialog(&ctx, Dialog::new("edit", &mut open), "Edit it", |ui, d| …)`.

use super::button::{face_width, paint, Size, Variant};
use super::card::title;
use super::select::popup;
use super::theme::{colors, current};
use bisque_ui::{plain, Dialog, DialogOutput, DialogParts};
use egui::{Context, CornerRadius, Margin, RichText, Ui};

/// Shows `dialog` under a title, or `""` if it has a `Dialog::label`. Call it every frame, open or not. A popover is smaller.
pub fn dialog<R>(ctx: &Context, dialog: Dialog<'_>, name: &str, add: impl FnOnce(&mut Ui, &mut DialogParts) -> R) -> DialogOutput<R> {
    let (margin, width, space): (i8, f32, f32) = if dialog.is_popover() { (12, 280.0, 6.0) } else { (24, 400.0, 12.0) };
    dialog.show(ctx, |ui, parts| {
        let room = ui.ctx().content_rect().width() - 2.0 * f32::from(margin) - 16.0;
        let corner = CornerRadius::same(current(ui.ctx()).radius + 4);
        let shown = popup(ui).corner_radius(corner).inner_margin(Margin::same(margin)).show(ui, |ui| {
            ui.set_max_width(width.min(room).max(24.0));
            ui.spacing_mut().item_spacing.y = space;
            if !name.is_empty() {
                parts.title(ui, name, |ui| title(ui, name));
            }
            add(ui, parts)
        });
        shown.inner
    })
}

/// What a dialog says: screen readers read it when it opens.
pub fn text(ui: &mut Ui, dialog: &mut DialogParts, text: &str) {
    dialog.description(ui, text, |ui| {
        ui.label(RichText::new(text).color(colors(ui).muted_foreground));
    });
}

/// A button that closes the dialog. True when it is pressed.
pub fn close(ui: &mut Ui, dialog: &mut DialogParts, name: &str, variant: Variant) -> bool {
    place(ui, name);
    dialog.close(ui, name, |ui, state| paint(ui, state, name, variant)).pressed.is_some()
}

/// The button that changes nothing: it closes the dialog too, and has the focus when it opens. True when it is pressed.
pub fn cancel(ui: &mut Ui, dialog: &mut DialogParts, name: &str) -> bool {
    place(ui, name);
    dialog.cancel(ui, name, |ui, state| paint(ui, state, name, Variant::Outline)).pressed.is_some()
}

fn place(ui: &mut Ui, name: &str) {
    let width = face_width(ui, name, Size::Medium, false);
    plain::next_line(ui, width);
}
