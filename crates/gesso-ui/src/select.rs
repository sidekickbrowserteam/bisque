//! Selects: `select(ui, Select::single("Fruit", &fruits, &mut fruit))`.

use super::field::{edge, labelled};
use super::theme::{colors, current, off};
use bisque_ui::icon::Icon;
use bisque_ui::{plain, ListOptionState, Select, SelectOutput, SelectState};
use egui::{pos2, vec2, Color32, CornerRadius, Frame, Margin, Rect, Sense, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, WidgetText};
use std::hash::Hash;

const PAD: f32 = 10.0;
const ICON: f32 = 16.0;
/// How high an option is.
pub const ROW: f32 = 28.0;

/// Shows `select` with its name above it and its description below.
pub fn select<K>(ui: &mut Ui, select: Select<'_, K>) -> SelectOutput<K>
where
    K: Clone + Eq + Hash + std::fmt::Debug + Send + Sync + 'static,
{
    let (name, says, invalid) = (select.name().to_owned(), select.about().to_owned(), select.is_invalid());
    let width = ui.spacing().text_edit_width.min(ui.available_width());
    let select = select.rows(ROW, 8.0 * ROW).frame(popup(ui));
    labelled(ui, &name, &says, invalid, width, |ui| {
        let button = |ui: &mut Ui, state: &SelectState| {
            trigger(ui, state, width);
        };
        select.show(ui, button, |ui, item, state| {
            option(ui, state, &item.label);
        })
    })
}

/// The box of what opens above the page.
pub fn popup(ui: &Ui) -> Frame {
    let c = colors(ui);
    let corner = CornerRadius::same(current(ui.ctx()).radius + 2);
    Frame::new().fill(c.popover).stroke(Stroke::new(1.0, c.border)).corner_radius(corner).inner_margin(Margin::same(4))
}

/// One line of `text` in `rect` from its start, cut short so that `beside` points at its end stay free.
pub fn text(ui: &Ui, rect: Rect, text: &str, color: Color32, beside: f32) {
    text_in(ui, rect, text, TextStyle::Body, color, beside);
}

/// [`text`] in another size.
pub fn text_in(ui: &Ui, rect: Rect, text: &str, style: TextStyle, color: Color32, beside: f32) {
    let galley = WidgetText::from(text).into_galley(ui, Some(TextWrapMode::Truncate), (rect.width() - beside).max(0.0), style.clone());
    let left = if rtl(ui) { rect.right() - galley.size().x } else { rect.left() };
    let top = plain::level(ui, rect, &style, galley.size().y);
    ui.painter().galley_with_override_text_color(pos2(left, top), galley, color);
}

fn rtl(ui: &Ui) -> bool {
    bisque_ui::locale(ui.ctx()).is_rtl()
}

/// The place of an icon at the start of `rect`.
pub fn start(ui: &Ui, rect: Rect) -> Rect {
    let x = if rtl(ui) { rect.right() - ICON } else { rect.left() };
    Rect::from_min_size(pos2(x, rect.top()), vec2(ICON, rect.height()))
}

/// The place of an icon at the end of `rect`.
pub fn end(ui: &Ui, rect: Rect) -> Rect {
    let x = if rtl(ui) { rect.left() } else { rect.right() - ICON };
    Rect::from_min_size(pos2(x, rect.top()), vec2(ICON, rect.height()))
}

/// Paints the button of a select `width` wide, for `Select::show`.
pub fn trigger(ui: &mut Ui, state: &SelectState, width: f32) -> Rect {
    let (theme, c) = (current(ui.ctx()), colors(ui));
    let (rect, _) = ui.allocate_exact_size(vec2(width, theme.height), Sense::hover());
    let surface = if (state.hovered || state.open) && !state.disabled { c.accent } else { c.background };
    ui.painter().rect_filled(rect, CornerRadius::same(theme.radius), off(ui, surface, state.disabled));
    let inside = rect.shrink2(vec2(PAD, 0.0));
    let color = if state.placeholder { c.muted_foreground } else { c.foreground };
    text(ui, inside, &state.text, off(ui, color, state.disabled), ICON + 8.0);
    Icon::ChevronDown.paint(ui.painter(), end(ui, inside), ICON, Stroke::new(1.5, off(ui, c.muted_foreground, state.disabled)));
    edge(ui, rect, state.focus_visible, state.invalid, state.disabled);
    rect
}

/// Paints an option of a list: a tick at its end if it is chosen.
pub fn option(ui: &mut Ui, state: &ListOptionState, name: &str) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    row(ui, rect, state, name, 0.0);
    rect
}

/// [`option`] in `rect`, with its name `before` points further in. The colour of the name.
pub fn row(ui: &Ui, rect: Rect, state: &ListOptionState, name: &str, before: f32) -> Color32 {
    let c = colors(ui);
    let corner = CornerRadius::same(current(ui.ctx()).radius.saturating_sub(2));
    let marked = (state.hovered || state.active || state.pressed) && !state.disabled;
    if marked {
        ui.painter().rect_filled(rect, corner, c.accent);
    }
    let color = off(ui, if marked { c.accent_foreground } else { c.popover_foreground }, state.disabled);
    let inside = rect.shrink2(vec2(PAD - 2.0, 0.0));
    let words = if rtl(ui) { inside.with_max_x(inside.right() - before) } else { inside.with_min_x(inside.left() + before) };
    text(ui, words, name, color, ICON + 8.0);
    if state.selected {
        Icon::Check.paint(ui.painter(), end(ui, inside), ICON, Stroke::new(1.75, color));
    }
    if state.focus_visible {
        // Inside: the next option would cover it.
        ui.painter().rect_stroke(rect, corner, Stroke::new(2.0, c.ring), StrokeKind::Inside);
    }
    color
}
