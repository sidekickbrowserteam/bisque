//! Tabs: `tabs(ui, Tabs::new("Settings", &mut tab), &items).panel(ui, |ui, tab| …)`.

use super::theme::{colors, current, off};
use bisque_ui::{plain, Item, TabState, Tabs, TabsOutput};
use egui::{pos2, vec2, CornerRadius, Rect, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui, Vec2, WidgetText};
use std::fmt::Debug;
use std::hash::Hash;

const PAD: f32 = 12.0;

/// Shows a tab for each of `items`: in a row with a line below it, or one below the other. Then call `panel` on what it returns.
pub fn tabs<K: Clone + PartialEq + Hash + Debug>(ui: &mut Ui, tabs: Tabs<'_, K>, items: &[Item<K>]) -> TabsOutput<K> {
    let row = tabs.is_horizontal();
    let width = ui.available_width();
    // The line is under the tabs, and painted when it is known where they end.
    let under = ui.painter().add(Shape::Noop);
    let show = |ui: &mut Ui| {
        tabs.show(ui, |list, ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for item in items {
                if row {
                    let width = plain::text_width(ui, &item.label, TextStyle::Button) + 2.0 * PAD;
                    plain::next_line(ui, width);
                }
                list.tab(ui, item.key.clone(), item.label.as_str(), item.disabled, |ui, state| {
                    paint(ui, state, item.label.as_str());
                });
            }
        })
    };
    let shown = if row { ui.horizontal_wrapped(show) } else { ui.vertical(show) };
    let (at, line) = (shown.response.rect, Stroke::new(1.0, colors(ui).border));
    if row {
        let left = if bisque_ui::locale(ui.ctx()).is_rtl() { at.right() - width } else { at.left() };
        ui.painter().set(under, Shape::hline(left..=left + width, at.bottom() - 0.5, line));
    }
    ui.add_space(8.0);
    shown.inner
}

/// Paints a tab in this state, for `TabList::tab` with a text of your own. The one that is shown has a line below it, or
/// beside it where they are one below the other.
pub fn paint(ui: &mut Ui, state: &TabState, text: impl Into<WidgetText>) -> Rect {
    let (theme, c, control) = (current(ui.ctx()), colors(ui), &state.control);
    let room = (ui.available_width() - 2.0 * PAD).max(0.0);
    let galley = text.into().into_galley(ui, None, room, TextStyle::Button);
    let size = vec2(galley.size().x + 2.0 * PAD, (galley.size().y + 10.0).max(theme.height));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let strong = state.selected || control.hovered && !control.disabled;
    let ink = off(ui, if strong { c.foreground } else { c.muted_foreground }, control.disabled);
    let at = pos2(rect.center().x - galley.size().x / 2.0, plain::level(ui, rect, &TextStyle::Button, galley.size().y));
    ui.painter().galley_with_override_text_color(at, galley, ink);
    if state.selected {
        let line = match (ui.layout().is_vertical(), bisque_ui::locale(ui.ctx()).is_rtl()) {
            (false, _) => rect.with_min_y(rect.bottom() - 2.0),
            (true, false) => rect.with_max_x(rect.left() + 2.0),
            (true, true) => rect.with_min_x(rect.right() - 2.0),
        };
        ui.painter().rect_filled(line, CornerRadius::ZERO, off(ui, c.primary, control.disabled));
    }
    if control.focus_visible {
        // Inside: the next tab is right beside it.
        ui.painter().rect_stroke(rect, CornerRadius::same(theme.radius), Stroke::new(2.0, c.ring), StrokeKind::Inside);
    }
    rect
}
