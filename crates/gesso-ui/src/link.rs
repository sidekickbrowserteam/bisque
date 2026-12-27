//! Links: `link(ui, Link::new("Read more").url("https://…")).followed`.

use super::button::ring;
use super::theme::{colors, current, off};
use bisque_ui::{plain, ControlState, Link, LinkOutput};
use egui::{pos2, vec2, CornerRadius, Rect, Sense, Stroke, TextStyle, Ui, WidgetText};

/// Shows `link`, with its name as its text.
pub fn link(ui: &mut Ui, link: Link) -> LinkOutput<Rect> {
    let name = link.name().to_owned();
    let width = plain::text_width(ui, &name, TextStyle::Body);
    plain::next_line(ui, width);
    link.show(ui, |ui, state| paint(ui, state, name))
}

/// Paints a link in this state, for `Link::show` with a text of your own. The line under it is stronger under the pointer.
pub fn paint(ui: &mut Ui, state: &ControlState, text: impl Into<WidgetText>) -> Rect {
    let c = colors(ui);
    let room = ui.available_width();
    let galley = text.into().into_galley(ui, None, room, TextStyle::Body);
    let (rect, _) = ui.allocate_exact_size(galley.size().max(vec2(24.0, 24.0)), Sense::hover());
    let ink = off(ui, c.foreground, state.disabled);
    let line = if state.hovered && !state.disabled { c.foreground } else { c.input };
    let left = if bisque_ui::locale(ui.ctx()).is_rtl() { rect.right() - galley.size().x } else { rect.left() };
    let at = pos2(left, plain::level(ui, rect, &TextStyle::Body, galley.size().y));
    for row in &galley.rows {
        let row = row.rect().translate(at.to_vec2());
        ui.painter().hline(row.x_range(), row.bottom(), Stroke::new(1.0, off(ui, line, state.disabled)));
    }
    ui.painter().galley_with_override_text_color(at, galley, ink);
    ring(ui, rect, CornerRadius::same(current(ui.ctx()).radius), state.focus_visible);
    rect
}
