//! Fields with a list to choose from: `combobox(ui, Combobox::new("Fruit", &fruits, &mut fruit))`, and `autocomplete` for any text.

use super::field::{edge, labelled};
use super::select::{popup, row, text_in, ROW};
use super::tag::paint as chip;
use super::theme::{colors, current, off};
use bisque_ui::combobox::{ClearState, InputState, OptionState, TriggerState};
use bisque_ui::icon::Icon;
use bisque_ui::{plain, Autocomplete, AutocompleteOutput, Combobox, ComboboxLook, ComboboxOutput, Item, ListOptionState};
use egui::{vec2, CornerRadius, Rect, Stroke, StrokeKind, TextStyle, Ui, Vec2};
use std::fmt::Debug;
use std::hash::Hash;

const PAD: f32 = 10.0;
const ICON: f32 = 16.0;

/// Shows `combobox` with its name above it and its description below. With several values they are tags in the field.
pub fn combobox<K>(ui: &mut Ui, combobox: Combobox<'_, K>) -> ComboboxOutput<K>
where
    K: Clone + Eq + Hash + Debug + Send + Sync + 'static,
{
    let (name, says, invalid) = (combobox.name().to_owned(), combobox.about().to_owned(), combobox.is_invalid());
    let combobox = if combobox.is_multiple() { combobox.chips(chip) } else { combobox };
    let width = ui.spacing().text_edit_width.min(ui.available_width());
    labelled(ui, &name, &says, invalid, width, |ui| combobox.show(ui, &mut Paint { width }))
}

/// Shows `field` with its name above it and its description below.
pub fn autocomplete<K>(ui: &mut Ui, field: Autocomplete<'_, K>) -> AutocompleteOutput<K>
where
    K: Clone + Eq + Hash + Debug + Send + Sync + 'static,
{
    let (name, says, invalid) = (field.name().to_owned(), field.about().to_owned(), field.is_invalid());
    let width = ui.spacing().text_edit_width.min(ui.available_width());
    labelled(ui, &name, &says, invalid, width, |ui| field.show(ui, &mut Paint { width }))
}

/// The look, for `Combobox::show` and `Autocomplete::show`.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    /// How wide the field is. Its list is as wide, or wider if an option needs it.
    pub width: f32,
}

impl<K> ComboboxLook<K> for Paint {
    fn size(&self, ui: &Ui) -> Vec2 {
        vec2(self.width, current(ui.ctx()).height)
    }
    fn trigger_width(&self, _: &Ui) -> f32 {
        ICON + PAD + 4.0
    }
    fn clear_width(&self, _: &Ui) -> f32 {
        24.0
    }
    fn text_margin(&self) -> Vec2 {
        vec2(PAD, 4.0)
    }
    fn option_height(&self, _: &Ui) -> f32 {
        ROW
    }
    fn max_popup_height(&self) -> f32 {
        8.0 * ROW
    }
    fn option_width(&self, ui: &Ui, item: &Item<K>) -> Option<f32> {
        Some(plain::text_width(ui, &item.label, TextStyle::Body) + ICON + 8.0 + 2.0 * PAD)
    }
    fn input(&mut self, ui: &Ui, rect: Rect, state: &InputState) {
        let corner = CornerRadius::same(current(ui.ctx()).radius);
        ui.painter().rect_filled(rect, corner, off(ui, colors(ui).background, state.disabled));
        edge(ui, rect, state.focused, state.invalid, state.disabled);
    }
    fn trigger(&mut self, ui: &Ui, rect: Rect, state: &TriggerState) {
        sign(ui, rect, Icon::ChevronDown, state.hovered || state.open, state.disabled);
    }
    fn clear(&mut self, ui: &Ui, rect: Rect, state: &ClearState) {
        sign(ui, rect, Icon::Close, state.hovered, state.disabled);
    }
    fn popup(&mut self, ui: &Ui, rect: Rect) {
        let frame = popup(ui);
        ui.painter().rect(rect, frame.corner_radius, frame.fill, frame.stroke, StrokeKind::Outside);
    }
    fn option(&mut self, ui: &Ui, rect: Rect, item: &Item<K>, s: &OptionState) {
        let (active, selected, pressed, disabled) = (s.highlighted, s.selected, s.pressed, s.disabled);
        let state = ListOptionState { active, selected, pressed, disabled, focus_visible: false, hovered: false };
        row(ui, rect.shrink2(vec2(2.0, 0.0)), &state, &item.label, 0.0);
    }
    fn heading(&mut self, ui: &Ui, rect: Rect, title: &str) {
        // Low in its row: nearer to its own options than to those before.
        let place = rect.shrink2(vec2(PAD, 0.0)).with_min_y(rect.top() + 6.0);
        text_in(ui, place, title, TextStyle::Small, colors(ui).muted_foreground, 0.0);
    }
    fn empty(&mut self, ui: &Ui, rect: Rect, says: &str) {
        text_in(ui, rect.shrink2(vec2(PAD, 0.0)), says, TextStyle::Body, colors(ui).muted_foreground, 0.0);
    }
}

fn sign(ui: &Ui, rect: Rect, icon: Icon, strong: bool, disabled: bool) {
    let c = colors(ui);
    let ink = if strong { c.foreground } else { c.muted_foreground };
    icon.paint(ui.painter(), rect, ICON, Stroke::new(1.5, off(ui, ink, disabled)));
}
