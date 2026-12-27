//! How far something is, and how much of something there is: `progress(ui, ProgressBar::new("Upload", Some(40.0)))`.

use super::select::text;
use super::theme::{colors, mix};
use bisque_ui::{plain, Meter, MeterState, ProgressBar};
use egui::{pos2, vec2, CornerRadius, Rect, Response, TextStyle, Ui, Vec2};

const BAR: f32 = 8.0;
const GAP: f32 = 6.0;

/// Shows `bar` with its name above it, and at the end of that line how far it is.
pub fn progress(ui: &mut Ui, bar: ProgressBar<'_>) -> Response {
    let (name, size) = (bar.name().to_owned(), size(ui));
    bar.show(ui, size, |ui, state| paint(ui, &name, state))
}

/// Shows `meter` with its name above it, and at the end of that line how much it is.
pub fn meter(ui: &mut Ui, meter: Meter<'_>) -> Response {
    let (name, size) = (meter.name().to_owned(), size(ui));
    meter.show(ui, size, |ui, state| paint(ui, &name, state))
}

fn size(ui: &Ui) -> Vec2 {
    let width = ui.spacing().text_edit_width.min(ui.available_width());
    vec2(width, (ui.text_style_height(&TextStyle::Body) + GAP + BAR).ceil())
}

/// Paints the name, the value and the bar into the place of `state`.
pub fn paint(ui: &Ui, name: &str, state: &MeterState) {
    let (c, rtl) = (colors(ui), bisque_ui::locale(ui.ctx()).is_rtl());
    let row = state.rect.with_max_y(state.rect.bottom() - BAR - GAP);
    let value = state.text.as_deref().unwrap_or("");
    let wide = plain::text_width(ui, value, TextStyle::Body);
    text(ui, row, name, c.foreground, wide + 8.0);
    let end = if rtl { row.with_max_x(row.left() + wide + 1.0) } else { row.with_min_x(row.right() - wide - 1.0) };
    text(ui, end, value, c.muted_foreground, 0.0);

    let bar = state.rect.with_min_y(state.rect.bottom() - BAR);
    let round = CornerRadius::same(BAR as u8 / 2);
    // Seen as a whole, so that it can be told how much is missing.
    ui.painter().rect_filled(bar, round, mix(c.background, c.input, 0.6));
    if state.value.is_none() {
        // How far isn't known: dashes along all of it, which stand still.
        let count = (bar.width() / 24.0).floor().max(1.0);
        let step = bar.width() / count;
        for i in 0..count as usize {
            let at = pos2(bar.left() + (i as f32 + 0.5) * step, bar.center().y);
            ui.painter().rect_filled(Rect::from_center_size(at, vec2(step / 2.0, 4.0)), 2.0, c.primary);
        }
    } else if state.fraction > 0.0 {
        // Never less than round.
        let wide = (bar.width() * state.fraction as f32).max(BAR);
        let done = if rtl { bar.with_min_x(bar.right() - wide) } else { bar.with_max_x(bar.left() + wide) };
        ui.painter().rect_filled(done, round, c.primary);
    }
}
