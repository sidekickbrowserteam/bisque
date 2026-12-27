//! The plain look of the parts that choose a colour.

use super::*;
use crate::core::color::Channel;
use crate::{color32, color_gradient_rounded, Color, ColorAreaState, ColorSliderState, ColorWheelState};

const ROUND: f32 = 6.0;

/// The area of a colour picker: its gradient, and the thumb.
pub fn color_area(ui: &mut Ui, state: &ColorAreaState) {
    let pixel = 1.0 / ui.pixels_per_point();
    ui.painter().add(color_gradient_rounded(state.rect, ROUND, pixel, 16, 16, |at| state.color_at(at)));
    color_thumb(ui, state.thumb, &state.color, state.focus_visible);
}

/// The slider of one channel of a colour, in the colours it leads to.
pub fn color_slider(ui: &mut Ui, state: &ColorSliderState<'_>) {
    let track = state.slider.track;
    let pixel = 1.0 / ui.pixels_per_point();
    if state.channel == Channel::Alpha {
        checkered(ui, track);
    }
    let long = if track.width() >= track.height() { (24, 1) } else { (1, 24) };
    ui.painter().add(color_gradient_rounded(track, ROUND, pixel, long.0, long.1, |at| state.color_at(at)));
    for thumb in &state.slider.thumbs {
        color_thumb(ui, thumb.rect, &state.color_at(thumb.rect.center()), thumb.focus_visible);
    }
}

/// The wheel of hues.
pub fn color_wheel(ui: &mut Ui, state: &ColorWheelState) {
    ui.painter().add(state.gradient(96, 1.0 / ui.pixels_per_point()));
    color_thumb(ui, state.thumb, &state.color_of_ring(), state.focus_visible);
}

/// White in black, to be seen on any colour. It shows the colour as if it weren't transparent.
pub fn color_thumb(ui: &Ui, rect: Rect, color: &Color, ring: bool) {
    let (p, at) = (ui.painter(), rect.center());
    p.circle(at, 8.0, color32(&color.with(Channel::Alpha, 1.0)), Stroke::new(1.0, Color32::BLACK));
    p.circle_stroke(at, 6.5, Stroke::new(2.0, Color32::WHITE));
    if ring {
        p.circle_stroke(at, 10.0, Stroke::new(2.0, ui.visuals().selection.stroke.color));
    }
}

/// A colour in `rect`: on squares if it is transparent, with an edge if it is hardly seen on the page.
pub fn swatch(ui: &Ui, rect: Rect, fill: Color32) {
    if !fill.is_opaque() {
        checkered(ui, rect);
    }
    ui.painter().rect_filled(rect, ROUND, fill);
    if contrast(fill, ui.visuals().panel_fill) < 1.5 {
        ui.painter().rect_stroke(rect, ROUND, Stroke::new(1.0, edge(ui.visuals(), false)), StrokeKind::Inside);
    }
}

/// What a transparent colour is shown on: squares of about 6 points, whole ones up to every side.
pub fn checkered(ui: &Ui, rect: Rect) {
    // A pixel smaller than the colour on it: its white would show around that.
    let rect = rect.shrink(1.0 / ui.pixels_per_point());
    let p = ui.painter();
    p.rect_filled(rect, ROUND, Color32::WHITE);
    let count = (rect.size() / 6.0).round().max(Vec2::splat(1.0));
    let size = rect.size() / count;
    let (columns, rows) = (count.x as usize, count.y as usize);
    let at = |here: bool| if here { ROUND as u8 } else { 0 };
    for y in 0..rows {
        for x in (y % 2..columns).step_by(2) {
            let (left, right, top, bottom) = (x == 0, x + 1 == columns, y == 0, y + 1 == rows);
            let round = CornerRadius { nw: at(left && top), ne: at(right && top), sw: at(left && bottom), se: at(right && bottom) };
            p.rect_filled(Rect::from_min_size(rect.min + vec2(x as f32, y as f32) * size, size), round, Color32::from_gray(200));
        }
    }
}
