//! Radios: `radio_group(ui, RadioGroup::new("Size", &sizes, &mut size))`.

use super::button::ring;
use super::checkbox::beside;
use super::field::labelled;
use super::theme::{colors, mix, off};
use bisque_ui::{plain, RadioGroup, RadioGroupOutput, RadioState};
use egui::{CornerRadius, Rect, Stroke, TextStyle, Ui, Vec2, WidgetText};
use std::fmt::Debug;
use std::hash::Hash;

const CIRCLE: f32 = 16.0;
const GAP: f32 = 8.0;
/// Between the radios of a row.
const SPACE: f32 = 16.0;

/// Shows `group` with its name above it and its description below. A horizontal one is a row if there is room.
pub fn radio_group<K: Clone + PartialEq + Hash + Debug>(ui: &mut Ui, group: RadioGroup<'_, K>) -> RadioGroupOutput<K> {
    let (name, says, invalid) = (group.name().to_owned(), group.about().to_owned(), group.is_invalid());
    let room = ui.available_width();
    let wide = |text: &str| CIRCLE + GAP + plain::text_width(ui, text, TextStyle::Body) + SPACE;
    let row = group.is_horizontal() && group.items().iter().map(|item| wide(&item.label)).sum::<f32>() - SPACE <= room;
    labelled(ui, &name, &says, invalid, room, |ui| {
        let show = |ui: &mut Ui| {
            group.show(ui, |ui, item, state| {
                paint(ui, state, item.label.as_str());
            })
        };
        if row {
            ui.spacing_mut().item_spacing.x = SPACE;
            ui.horizontal(show).inner
        } else {
            show(ui)
        }
    })
}

/// Paints a radio in this state, for `RadioGroup::show` with a text of your own.
pub fn paint(ui: &mut Ui, state: &RadioState, text: impl Into<WidgetText>) -> Rect {
    beside(ui, Vec2::splat(CIRCLE), text.into(), state.control.disabled, |ui, rect| circle(ui, rect, state))
}

fn circle(ui: &Ui, rect: Rect, state: &RadioState) {
    let (c, disabled) = (colors(ui), state.control.disabled);
    let surface = match (state.checked, state.control.hovered && !disabled) {
        (true, false) => c.primary,
        (true, true) => mix(c.primary, c.background, 0.12),
        (false, false) => c.background,
        (false, true) => c.accent,
    };
    let line = match (state.invalid, state.checked) {
        (true, _) => c.destructive,
        (_, true) => surface,
        _ => c.input,
    };
    let (middle, r) = (rect.center(), CIRCLE / 2.0);
    ui.painter().circle(middle, r - 0.5, off(ui, surface, disabled), Stroke::new(1.0, off(ui, line, disabled)));
    if state.checked {
        ui.painter().circle_filled(middle, 3.0, off(ui, c.primary_foreground, disabled));
    }
    ring(ui, rect, CornerRadius::same(r as u8 + 2), state.control.focus_visible);
}
