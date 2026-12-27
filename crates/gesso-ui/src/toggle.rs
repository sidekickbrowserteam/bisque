//! Buttons that stay pressed: `toggle(ui, ToggleButton::new(&mut bold, "Bold"))`, and `toggle_group` for several.

use super::button::{face, face_width, Size, Variant};
use bisque_ui::{plain, ButtonState, Orientation, ToggleButton, ToggleGroup, ToggleGroupOutput, ToggleOutput, ToggleState};
use egui::{Rect, Ui, WidgetText};
use std::fmt::Debug;
use std::hash::Hash;

/// Between the buttons of a group.
const SPACE: f32 = 4.0;

/// Shows `toggle`, with its name as its text.
pub fn toggle(ui: &mut Ui, toggle: ToggleButton<'_>) -> ToggleOutput<Rect> {
    let name = toggle.name().to_owned();
    let width = face_width(ui, &name, Size::Medium, false);
    plain::next_line(ui, width);
    toggle.show(ui, |ui, state| paint(ui, state, name))
}

/// Shows `group` in a row, or one below the other if there is no room for that.
pub fn toggle_group<K: Clone + PartialEq + Hash + Debug>(ui: &mut Ui, group: ToggleGroup<'_, K>) -> ToggleGroupOutput<K> {
    let wide: f32 = group.items().iter().map(|item| face_width(ui, &item.label, Size::Medium, false) + SPACE).sum();
    let row = group.is_horizontal() && wide - SPACE <= ui.available_width();
    // The arrow keys too.
    let group = group.orientation(if row { Orientation::Horizontal } else { Orientation::Vertical });
    let show = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::splat(SPACE);
        group.show(ui, |ui, item, state| {
            paint(ui, state, item.label.as_str());
        })
    };
    if row {
        ui.horizontal(show).inner
    } else {
        ui.vertical(show).inner
    }
}

/// Paints a toggle in this state, for `ToggleButton::show` with a text of your own.
pub fn paint(ui: &mut Ui, state: &ToggleState, text: impl Into<WidgetText>) -> Rect {
    let control = state.control;
    let button = ButtonState {
        hovered: control.hovered,
        pressed: control.pressed,
        focused: control.focused,
        focus_visible: control.focus_visible,
        disabled: control.disabled,
        ..ButtonState::default()
    };
    let variant = if state.on { Variant::Primary } else { Variant::Outline };
    face(ui, &button, text.into(), (variant, Size::Medium), None)
}
