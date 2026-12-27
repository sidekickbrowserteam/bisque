//! Switches: `switch(ui, Switch::new(&mut on, "Wi-Fi"))`.

use super::button::ring;
use super::checkbox::beside;
use super::theme::{colors, mix, off};
use bisque_ui::{plain, Switch, ToggleOutput, ToggleState};
use egui::{pos2, vec2, CornerRadius, Rect, TextStyle, Ui, Vec2, WidgetText};

const TRACK: Vec2 = vec2(34.0, 20.0);
const GAP: f32 = 8.0;

/// Shows `switch`, with its name beside it.
pub fn switch(ui: &mut Ui, switch: Switch<'_>) -> ToggleOutput<Rect> {
    let text = switch.name().to_owned();
    let width = TRACK.x + GAP + plain::text_width(ui, &text, TextStyle::Body);
    plain::next_line(ui, width);
    switch.show(ui, |ui, state| paint(ui, state, text))
}

/// Paints a switch in this state, for `Switch::show` with a text of your own.
pub fn paint(ui: &mut Ui, state: &ToggleState, text: impl Into<WidgetText>) -> Rect {
    beside(ui, TRACK, text.into(), state.control.disabled, |ui, rect| track(ui, rect, state))
}

fn track(ui: &Ui, rect: Rect, state: &ToggleState) {
    let (c, disabled) = (colors(ui), state.control.disabled);
    let (surface, thumb) = if state.on { (c.primary, c.primary_foreground) } else { (c.input, c.background) };
    let surface = if state.control.hovered && !disabled { mix(surface, c.background, 0.12) } else { surface };
    let r = TRACK.y / 2.0;
    ui.painter().rect_filled(rect, CornerRadius::same(r as u8), off(ui, surface, disabled));
    // On is at the end, wherever the language begins.
    let right = state.on != bisque_ui::locale(ui.ctx()).is_rtl();
    let x = if right { rect.right() - r } else { rect.left() + r };
    ui.painter().circle_filled(pos2(x, rect.center().y), r - 2.0, thumb);
    ring(ui, rect, CornerRadius::same(r as u8 + 2), state.control.focus_visible);
}
