//! Checkboxes: `checkbox(ui, Checkbox::new(&mut on, "Cheese"))`.

use super::button::ring;
use super::theme::{colors, current, mix, off};
use bisque_ui::core::toggle::Checked;
use bisque_ui::icon::Icon;
use bisque_ui::{plain, Checkbox, CheckboxOutput, CheckboxState};
use egui::{pos2, vec2, CornerRadius, Rect, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2, WidgetText};

const BOX: f32 = 16.0;
const GAP: f32 = 8.0;

/// Shows `checkbox`, with its name beside it.
pub fn checkbox(ui: &mut Ui, checkbox: Checkbox<'_>) -> CheckboxOutput<Rect> {
    let text = checkbox.name().to_owned();
    let width = BOX + GAP + plain::text_width(ui, &text, TextStyle::Body);
    plain::next_line(ui, width);
    checkbox.show(ui, |ui, state| paint(ui, state, text))
}

/// Paints a checkbox in this state, for `Checkbox::show` with a text of your own.
pub fn paint(ui: &mut Ui, state: &CheckboxState, text: impl Into<WidgetText>) -> Rect {
    beside(ui, Vec2::splat(BOX), text.into(), state.disabled, |ui, rect| tick_box(ui, rect, state))
}

/// Something `size` large with `text` beside it, in the middle of its first line. Radios and switches use it too.
pub fn beside(ui: &mut Ui, size: Vec2, text: WidgetText, disabled: bool, mark: impl FnOnce(&Ui, Rect)) -> Rect {
    let room = (ui.available_width() - size.x - GAP).max(0.0);
    let galley = text.into_galley(ui, None, room, TextStyle::Body);
    let whole = vec2(size.x + GAP + galley.size().x, galley.size().y).max(Vec2::splat(24.0));
    let (rect, _) = ui.allocate_exact_size(whole, Sense::hover());
    let top = plain::level(ui, rect, &TextStyle::Body, galley.size().y);
    let more = galley.size().y - ui.text_style_height(&TextStyle::Body).min(galley.size().y);
    let middle = rect.center().y - more / 2.0;
    let (at, left) = if bisque_ui::locale(ui.ctx()).is_rtl() {
        (rect.right() - size.x / 2.0, rect.right() - size.x - GAP - galley.size().x)
    } else {
        (rect.left() + size.x / 2.0, rect.left() + size.x + GAP)
    };
    mark(ui, Rect::from_center_size(pos2(at, middle), size));
    ui.painter().galley_with_override_text_color(pos2(left, top), galley, off(ui, colors(ui).foreground, disabled));
    rect
}

fn tick_box(ui: &Ui, rect: Rect, state: &CheckboxState) {
    let c = colors(ui);
    let on = state.checked != Checked::False;
    let surface = match (on, state.hovered && !state.disabled) {
        (true, false) => c.primary,
        (true, true) => mix(c.primary, c.background, 0.12),
        (false, false) => c.background,
        (false, true) => c.accent,
    };
    let line = match (state.invalid, on) {
        (true, _) => c.destructive,
        (_, true) => surface,
        _ => c.input,
    };
    let corner = CornerRadius::same(current(ui.ctx()).radius.min(4));
    let around = corner + CornerRadius::same(2);
    ui.painter().rect(rect, corner, off(ui, surface, state.disabled), Stroke::new(1.0, off(ui, line, state.disabled)), StrokeKind::Inside);
    let sign = match state.checked {
        Checked::True => Icon::Check,
        Checked::Mixed => Icon::Minus,
        Checked::False => return ring(ui, rect, around, state.focus_visible),
    };
    sign.paint(ui.painter(), rect, 14.0, Stroke::new(1.75, off(ui, c.primary_foreground, state.disabled)));
    ring(ui, rect, around, state.focus_visible);
}
