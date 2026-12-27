//! Numbers: `number_field(ui, NumberField::new("Copies", &mut copies))`, with buttons for less and more.

use super::field::{edge, labelled};
use super::theme::{colors, current, mix, off};
use bisque_ui::icon::Icon;
use bisque_ui::{plain, NumberField, NumberFieldOutput, NumberFieldParts, StepperState};
use egui::{vec2, Align, CornerRadius, Frame, Layout, Margin, Rect, Sense, Stroke, Ui, UiBuilder, Vec2};

const PAD: f32 = 10.0;
const END: f32 = 4.0;
const BUTTON: f32 = 24.0;

/// Shows `field` with its name above it.
pub fn number_field(ui: &mut Ui, field: NumberField<'_>) -> NumberFieldOutput {
    let name = field.name().to_owned();
    let width = ui.spacing().text_edit_width.min(ui.available_width());
    labelled(ui, &name, "", false, width, |ui| {
        field.show(ui, |ui, parts| {
            paint(ui, parts, width);
        })
    })
}

/// Paints a number field `width` wide, for `NumberField::show`.
pub fn paint(ui: &mut Ui, parts: &mut NumberFieldParts<'_>, width: f32) -> Rect {
    let (theme, c, state) = (current(ui.ctx()), colors(ui), parts.state(ui));
    let inner = (width - PAD - END - 2.0 * BUTTON).max(BUTTON);
    let above = ((theme.height - BUTTON) / 2.0) as i8;
    let (left, right) = if bisque_ui::locale(ui.ctx()).is_rtl() { (END, PAD) } else { (PAD, END) };
    let margin = Margin { left: left as i8, right: right as i8, top: above, bottom: above };
    let frame = Frame::new().fill(off(ui, c.background, state.disabled)).corner_radius(theme.radius).inner_margin(margin);
    // Only the number goes down for its digits to be in the middle, not the buttons.
    let down = vec2(0.0, f32::from(plain::input_drop(ui)));
    let shown = frame.show(ui, |ui| {
        ui.spacing_mut().interact_size.y = BUTTON;
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.horizontal(|ui| {
            let (place, _) = ui.allocate_exact_size(vec2(inner, BUTTON), Sense::hover());
            let row = UiBuilder::new().max_rect(place.translate(down)).layout(Layout::left_to_right(Align::Center));
            parts.input(&mut ui.new_child(row), inner);
            parts.decrement(ui, |ui, state| step(ui, state, Icon::Minus));
            parts.increment(ui, |ui, state| step(ui, state, Icon::Plus));
        });
    });
    let rect = shown.response.rect;
    edge(ui, rect, state.focused, false, state.disabled);
    rect
}

fn step(ui: &mut Ui, state: &StepperState, icon: Icon) {
    let c = colors(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(BUTTON), Sense::hover());
    let marked = (state.hovered || state.pressed) && !state.disabled;
    if marked {
        let surface = if state.pressed { mix(c.accent, c.foreground, 0.1) } else { c.accent };
        ui.painter().rect_filled(rect, CornerRadius::same(4), surface);
    }
    let ink = if marked { c.accent_foreground } else { c.muted_foreground };
    icon.paint(ui.painter(), rect, 16.0, Stroke::new(1.5, off(ui, ink, state.disabled)));
}
