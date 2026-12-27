//! Fields: `text_field(ui, TextField::new("Name", &mut name))`. The label is above the field, what it says below it.

use super::theme::{colors, current, off};
use bisque_ui::icon::Icon;
use bisque_ui::{plain, TextField, TextFieldButton, TextFieldOutput, TextFieldParts};
use egui::{vec2, Color32, CornerRadius, Frame, Margin, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

/// Between the edge of a field and its text.
const PAD: f32 = 10.0;
const BUTTON: f32 = 24.0;

/// Shows `field` with its name above it and its description below, which is red when the field is invalid.
pub fn text_field(ui: &mut Ui, field: TextField<'_>) -> TextFieldOutput {
    let (name, says, invalid) = (field.name().to_owned(), field.about().to_owned(), field.is_invalid());
    let width = ui.spacing().text_edit_width.min(ui.available_width());
    labelled(ui, &name, &says, invalid, width, |ui| {
        field.show(ui, |ui, parts| {
            paint(ui, parts, width);
        })
    })
}

/// A field with its name above it and what it says below. Both are only painted: screen readers have them from the field.
pub fn labelled<R>(ui: &mut Ui, name: &str, says: &str, invalid: bool, width: f32, field: impl FnOnce(&mut Ui) -> R) -> R {
    checked(ui, name, width, |ui| (field(ui), says.to_owned(), invalid))
}

/// [`labelled`], for a field that knows only when it is shown what it says, and whether it is wrong.
pub fn checked<R>(ui: &mut Ui, name: &str, width: f32, field: impl FnOnce(&mut Ui) -> (R, String, bool)) -> R {
    let c = colors(ui);
    let line = |ui: &mut Ui, text: RichText, color: Color32| {
        let galley = egui::WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Wrap), width, egui::TextStyle::Body);
        let (rect, _) = ui.allocate_exact_size(vec2(width, galley.size().y), Sense::hover());
        let left = if bisque_ui::locale(ui.ctx()).is_rtl() { rect.right() - galley.size().x } else { rect.left() };
        ui.painter().galley_with_override_text_color(egui::pos2(left, rect.top()), galley, color);
    };
    let shown = ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        if !name.is_empty() {
            line(ui, RichText::new(name), c.foreground);
        }
        let (out, says, invalid) = field(ui);
        if !says.is_empty() {
            line(ui, RichText::new(says).small(), if invalid { c.destructive } else { c.muted_foreground });
        }
        out
    });
    shown.inner
}

/// The edge of a field, and the ring while it has the focus.
pub fn edge(ui: &Ui, rect: Rect, focused: bool, invalid: bool, disabled: bool) {
    let c = colors(ui);
    let line = if invalid { c.destructive } else { c.input };
    let corner = CornerRadius::same(current(ui.ctx()).radius);
    if focused {
        let ring = if invalid { c.destructive } else { c.ring };
        ui.painter().rect_stroke(rect, corner, Stroke::new(2.0, ring), StrokeKind::Inside);
    } else {
        ui.painter().rect_stroke(rect, corner, Stroke::new(1.0, off(ui, line, disabled)), StrokeKind::Inside);
    }
}

/// Paints a text field `width` wide, for `TextField::show`: with a glass and a cross in a search, an eye in a password.
pub fn paint(ui: &mut Ui, parts: &mut TextFieldParts<'_>, width: f32) -> Rect {
    let (theme, c, state) = (current(ui.ctx()), colors(ui), parts.state(ui));
    let button = parts.button();
    let beside = match button {
        TextFieldButton::None => 0.0,
        TextFieldButton::Clear => BUTTON + 22.0,
        TextFieldButton::Reveal => BUTTON,
    };
    // The text is in the middle by its capital letters, not by its line.
    let (above, down) = (((theme.height - BUTTON) / 2.0) as i8, plain::input_drop(ui));
    let margin = Margin { left: PAD as i8, right: PAD as i8, top: above + down, bottom: above - down };
    let frame = Frame::new().fill(off(ui, c.background, state.disabled)).corner_radius(theme.radius).inner_margin(margin);
    let [weak, strong] = [c.muted_foreground, c.foreground].map(|color| Stroke::new(1.5, off(ui, color, state.disabled)));
    let sign = |hovered: bool| if hovered { strong } else { weak };
    let shown = frame.show(ui, |ui| {
        ui.spacing_mut().interact_size.y = BUTTON;
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.horizontal(|ui| {
            if button == TextFieldButton::Clear {
                let (place, _) = ui.allocate_exact_size(vec2(16.0, BUTTON), Sense::hover());
                Icon::Search.paint(ui.painter(), place, 16.0, sign(false));
                ui.add_space(6.0);
            }
            parts.input(ui, (width - 2.0 * PAD - beside).max(BUTTON));
            let place = |ui: &mut Ui| ui.allocate_exact_size(Vec2::splat(BUTTON), Sense::hover()).0;
            match button {
                TextFieldButton::None => {}
                TextFieldButton::Clear => parts.clear(ui, |ui, b| {
                    let rect = place(ui);
                    if !state.empty {
                        Icon::Close.paint(ui.painter(), rect, 16.0, sign(b.hovered));
                    }
                }),
                TextFieldButton::Reveal => {
                    parts.reveal(ui, |ui, b| {
                        let rect = place(ui);
                        let icon = if state.revealed { Icon::Eye } else { Icon::EyeOff };
                        icon.paint(ui.painter(), rect, 16.0, sign(b.hovered));
                        if b.focus_visible {
                            ui.painter().rect_stroke(rect.shrink(2.0), 4.0, Stroke::new(2.0, c.ring), StrokeKind::Inside);
                        }
                    });
                }
            }
        });
    });
    parts.press_around(&shown.response);
    let rect = shown.response.rect;
    edge(ui, rect, state.focused, state.invalid, state.disabled);
    rect
}
