//! The plain look of lists, and of what floats above the page.

use super::parts::{after_start, from_start, text_color};
use super::*;
use crate::combobox::{ClearState, ComboboxLook, InputState, OptionState, TriggerState};
use crate::{Item, Tag, ToastParts, TreeRow};

/// A row of a list.
pub(crate) const ROW: f32 = 28.0;
/// How high a list is before it scrolls.
pub(crate) const LIST: f32 = 8.0 * ROW;
/// From one level of a tree to the next.
const INDENT: f32 = 16.0;

/// The frame of a list on the page, `width` wide, with what `add` lays out in it.
pub fn list<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let v = ui.visuals();
    let frame = Frame::new().fill(v.extreme_bg_color).stroke(Stroke::new(1.0, edge(v, false))).corner_radius(radius(ui)).inner_margin(Margin::same(4));
    let inside = width - frame.total_margin().sum().x;
    let shown = frame.show(ui, |ui| {
        ui.set_width(inside);
        ui.spacing_mut().item_spacing.y = 0.0;
        add(ui)
    });
    shown.inner
}

/// A node of a tree: an arrow that opens it, `text` after as much room as it is deep, and a tick if it is chosen.
pub fn tree_row(ui: &mut Ui, row: &mut TreeRow<'_>, text: &str) -> Rect {
    let state = ListOptionState {
        active: row.active,
        focus_visible: row.focus_visible,
        selected: row.selected,
        hovered: row.hovered,
        pressed: row.pressed,
        disabled: row.disabled,
    };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let before = row.level as f32 * INDENT + TARGET - 4.0;
    let color = option_in(ui, rect, &state, text, before);
    let whole = after_start(ui, rect, row.level as f32 * INDENT);
    let place = Rect::from_center_size(from_start(ui, whole, TARGET + 4.0).center(), Vec2::splat(TARGET));
    let icon = match (row.expanded, crate::locale(ui.ctx()).is_rtl()) {
        (None, _) => None,
        (Some(true), _) => Some(Icon::ChevronDown),
        (Some(false), false) => Some(Icon::ChevronRight),
        (Some(false), true) => Some(Icon::ChevronLeft),
    };
    ui.scope_builder(UiBuilder::new().max_rect(place), |ui| {
        row.toggle(ui, |ui, _| {
            let (rect, _) = ui.allocate_exact_size(place.size(), Sense::hover());
            if let Some(icon) = icon {
                icon.paint(ui.painter(), rect, ICON, Stroke::new(LINE, color));
            }
        });
    });
    rect
}

/// A tag: its name, and a cross if it can be removed. One that is chosen has the colour of what is on.
pub fn tag<K>(ui: &mut Ui, item: &Item<K>, tag: &mut Tag) {
    let removable = tag.removable;
    let v = ui.visuals();
    let look = look(v, tag.hovered, tag.pressed, tag.disabled);
    let (fill, color) = if tag.selected { (on(v), on_text(v)) } else { (look.weak_bg_fill, v.override_text_color.unwrap_or(look.text_color())) };
    let (fill, color) = (faded(ui, tag.disabled, fill), faded(ui, tag.disabled, color));
    let (start, end) = (8, if removable { 2 } else { 8 });
    let (left, right) = if crate::locale(ui.ctx()).is_rtl() { (end, start) } else { (start, end) };
    let frame = Frame::new().fill(fill).corner_radius(radius(ui)).inner_margin(Margin { left, right, top: 2, bottom: 2 });
    let shown = frame.show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.horizontal(|ui| {
            let beside = if removable { TARGET + 2.0 } else { 0.0 };
            let galley = galley(ui, item.label.as_str(), beside, TextStyle::Body);
            let (rect, _) = ui.allocate_exact_size(galley.size().max(vec2(TARGET - 16.0, TARGET)), Sense::hover());
            let at = pos2(rect.left(), level(ui, rect, &TextStyle::Body, galley.size().y));
            ui.painter().galley_with_override_text_color(at, galley, color);
            tag.remove(ui, |ui, _| cross(ui, color));
        });
    });
    focus_ring(ui, shown.response.rect, tag.focus_visible);
}

/// A cross to press.
fn cross(ui: &mut Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(TARGET), Sense::hover());
    Icon::Close.paint(ui.painter(), rect, 14.0, Stroke::new(LINE, color));
}

/// The look of a combobox and an autocomplete, for their `show`: `Combobox::show(ui, &mut plain::ComboboxPaint::new(200.0))`.
#[derive(Clone, Copy, Debug)]
pub struct ComboboxPaint {
    width: f32,
}

impl ComboboxPaint {
    /// A field `width` wide. Its list is as wide, or wider if an option needs it.
    pub fn new(width: f32) -> Self {
        Self { width }
    }
}

impl<K> ComboboxLook<K> for ComboboxPaint {
    fn size(&self, ui: &Ui) -> Vec2 {
        vec2(self.width, height(ui))
    }
    fn trigger_width(&self, _: &Ui) -> f32 {
        ICON + PAD + 4.0
    }
    fn clear_width(&self, _: &Ui) -> f32 {
        TARGET
    }
    fn text_margin(&self) -> Vec2 {
        vec2(PAD, 4.0)
    }
    fn option_height(&self, _: &Ui) -> f32 {
        ROW
    }
    fn max_popup_height(&self) -> f32 {
        // Whole rows.
        LIST
    }
    fn option_width(&self, ui: &Ui, item: &Item<K>) -> Option<f32> {
        Some(text_width(ui, &item.label, TextStyle::Body) + ICON + 8.0 + 2.0 * PAD)
    }
    fn input(&mut self, ui: &Ui, rect: Rect, state: &InputState) {
        ui.painter().rect_filled(rect, radius(ui), faded(ui, state.disabled, ui.visuals().extreme_bg_color));
        field_edge(ui, rect, state.disabled, state.invalid, state.focused);
    }
    fn trigger(&mut self, ui: &Ui, rect: Rect, state: &TriggerState) {
        Icon::ChevronDown.paint(ui.painter(), rect, ICON, sign(ui, state.hovered || state.open, state.disabled));
    }
    fn clear(&mut self, ui: &Ui, rect: Rect, state: &ClearState) {
        Icon::Close.paint(ui.painter(), rect, ICON, sign(ui, state.hovered, state.disabled));
    }
    fn popup(&mut self, ui: &Ui, rect: Rect) {
        let frame = popup(ui);
        ui.painter().rect(rect, frame.corner_radius, frame.fill, frame.stroke, StrokeKind::Outside);
    }
    fn option(&mut self, ui: &Ui, rect: Rect, item: &Item<K>, s: &OptionState) {
        let state =
            ListOptionState { active: s.highlighted, focus_visible: false, selected: s.selected, hovered: false, pressed: s.pressed, disabled: s.disabled };
        option_in(ui, rect.shrink2(vec2(2.0, 0.0)), &state, &item.label, 0.0);
    }
    fn heading(&mut self, ui: &Ui, rect: Rect, title: &str) {
        // Low in its row: nearer to its own options than to those before.
        let row = rect.shrink2(vec2(PAD, 0.0)).with_min_y(rect.top() + 6.0);
        let style = TextStyle::Small;
        let galley = WidgetText::from(title).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, style.clone());
        let left = from_start(ui, row, galley.size().x).left();
        ui.painter().galley_with_override_text_color(pos2(left, level(ui, row, &style, galley.size().y)), galley, placeholder(ui.visuals()));
    }
    fn empty(&mut self, ui: &Ui, rect: Rect, text: &str) {
        row_text(ui, rect.shrink2(vec2(PAD, 0.0)), text, placeholder(ui.visuals()), 0.0);
    }
}

/// The box of a dialog, with what `add` lays out in it.
pub fn dialog<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    floating(ui, 20, 360.0, 12.0, add)
}

/// The box of a popover or a hover card: smaller than that of a dialog.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    floating(ui, 12, 280.0, 6.0, add)
}

fn floating<R>(ui: &mut Ui, margin: i8, width: f32, space: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let room = ui.ctx().content_rect().width() - 2.0 * f32::from(margin) - 16.0;
    let frame = popup(ui).inner_margin(Margin::same(margin));
    let shown = frame.show(ui, |ui| {
        ui.set_max_width(width.min(room).max(TARGET));
        ui.spacing_mut().item_spacing.y = space;
        add(ui)
    });
    shown.inner
}

/// The title of a dialog.
pub fn title(ui: &mut Ui, text: &str) {
    let size = TextStyle::Body.resolve(ui.style()).size * 1.25;
    ui.label(egui::RichText::new(text).size(size).color(ui.visuals().strong_text_color()));
}

/// A toast: what it says, a sign before it if it is urgent, and a cross that closes it.
pub fn toast<T>(ui: &mut Ui, parts: &mut ToastParts<'_, T>) {
    let v = ui.visuals();
    let urgent = parts.priority == crate::Priority::High;
    let color = if urgent { wrong(v) } else { text_color(v) };
    let text = parts.text.to_owned();
    let first = if urgent { ICON + 8.0 } else { 0.0 };
    let frame = popup(ui).inner_margin(Margin::symmetric(12, 8));
    frame.show(ui, |ui| {
        let galley = WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Wrap), 260.0 - first, TextStyle::Body);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(galley.size().x + first, galley.size().y.max(TARGET)), Sense::hover());
            if urgent {
                Icon::Alert.paint(ui.painter(), from_start(ui, rect, ICON), ICON, Stroke::new(LINE, color));
            }
            let words = after_start(ui, rect, first);
            ui.painter().galley_with_override_text_color(pos2(words.left(), level(ui, rect, &TextStyle::Body, galley.size().y)), galley, color);
            let plain = text_color(ui.visuals());
            parts.close(ui, |ui, state| {
                cross(ui, plain);
                focus_ring(ui, ui.min_rect().shrink(2.0), state.focus_visible);
            });
        });
    });
}
