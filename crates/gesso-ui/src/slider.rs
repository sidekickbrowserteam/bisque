//! Sliders: `slider(ui, Slider::single("Volume", &mut volume))`.

use super::button::ring;
use super::field::labelled;
use super::theme::{colors, mix, off};
use bisque_ui::{Slider, SliderOutput, SliderState};
use egui::{vec2, CornerRadius, Pos2, Rect, Stroke, Ui, Vec2};

const THUMB: f32 = 16.0;
const LINE: f32 = 6.0;

/// Shows `slider` with its name above it.
pub fn slider(ui: &mut Ui, slider: Slider<'_>) -> SliderOutput {
    let name = slider.name().to_owned();
    let width = ui.spacing().text_edit_width.min(ui.available_width());
    let size = if slider.is_vertical() { vec2(24.0, 160.0) } else { vec2(width, 24.0) };
    // A thumb takes 24 points for a finger, and stops before the ends.
    labelled(ui, &name, "", false, width, |ui| slider.thumb_size(24.0).thumbs_inside(true).show(ui, size, paint))
}

/// Paints a slider in this state, for `Slider::show` in a size of your own.
pub fn paint(ui: &mut Ui, state: &SliderState) {
    let c = colors(ui);
    let color = |color| off(ui, color, state.disabled);
    let bar = |from: Pos2, to: Pos2| Rect::from_two_pos(from, to).expand(LINE / 2.0);
    let round = CornerRadius::same(3);
    // The line is as long as the track.
    let (first, last) = (state.point_at(0.0), state.point_at(1.0));
    let way = (last - first).normalized();
    let over = way * (((state.track.size() - (last - first).abs()).dot(way.abs()) - LINE) / 2.0).max(0.0);
    let (first, last) = (first - over, last + over);
    ui.painter().rect_filled(bar(first, last), round, color(c.input));
    if let (Some(low), Some(high)) = (state.thumbs.first(), state.thumbs.last()) {
        let from = if state.thumbs.len() > 1 { state.point_at(low.fraction) } else { first };
        ui.painter().rect_filled(bar(from, state.point_at(high.fraction)), round, color(c.primary));
    }
    for thumb in &state.thumbs {
        let at = thumb.rect.center();
        let inside = if thumb.hovered || thumb.dragging { mix(c.background, c.foreground, 0.12) } else { c.background };
        // Not faded: the line would be seen through it.
        ui.painter().circle_filled(at, THUMB / 2.0, c.background);
        ui.painter().circle(at, THUMB / 2.0 - 1.0, color(inside), Stroke::new(2.0, color(c.primary)));
        let around = Rect::from_center_size(at, Vec2::splat(THUMB));
        ring(ui, around, CornerRadius::same(THUMB as u8 / 2 + 2), thumb.focus_visible);
    }
}
