//! Tags: `tag_group(ui, TagGroup::new("Colours", &colours))`.

use super::button::ring;
use super::field::labelled;
use super::theme::{colors, mix, off};
use bisque_ui::icon::Icon;
use bisque_ui::{plain, Item, Tag, TagGroup, TagGroupOutput};
use egui::{pos2, vec2, CornerRadius, Frame, Margin, Sense, Stroke, TextStyle, Ui, Vec2, WidgetText};
use std::fmt::Debug;
use std::hash::Hash;

const BUTTON: f32 = 24.0;

/// Shows `tags` with their name above them and their description below.
pub fn tag_group<K>(ui: &mut Ui, tags: TagGroup<'_, K>) -> TagGroupOutput<K>
where
    K: Clone + Eq + Hash + Debug + Send + Sync + 'static,
{
    let (name, says, width) = (tags.name().to_owned(), tags.about().to_owned(), ui.available_width());
    labelled(ui, &name, &says, false, width, |ui| tags.show(ui, paint))
}

/// Paints a tag, for `TagGroup::show` and `Combobox::chips`: its name, and a cross if it can be removed.
pub fn paint<K>(ui: &mut Ui, item: &Item<K>, tag: &mut Tag) {
    let c = colors(ui);
    let (surface, ink) = if tag.selected { (c.primary, c.primary_foreground) } else { (c.secondary, c.secondary_foreground) };
    let strength = match (tag.disabled, tag.pressed, tag.hovered) {
        (true, ..) | (_, false, false) => 0.0,
        (_, true, _) => 0.16,
        _ => 0.08,
    };
    let (surface, ink) = (off(ui, mix(surface, ink, strength), tag.disabled), off(ui, ink, tag.disabled));
    let removable = tag.removable;
    let end = if removable { 2 } else { 8 };
    let (left, right) = if bisque_ui::locale(ui.ctx()).is_rtl() { (end, 8) } else { (8, end) };
    let corner = CornerRadius::same(4);
    let shown = Frame::new().fill(surface).corner_radius(corner).inner_margin(Margin { left, right, top: 1, bottom: 1 }).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.horizontal(|ui| {
            let room = (ui.available_width() - if removable { BUTTON + 2.0 } else { 0.0 }).max(0.0);
            let galley = WidgetText::from(item.label.as_str()).into_galley(ui, None, room, TextStyle::Body);
            let (rect, _) = ui.allocate_exact_size(galley.size().max(vec2(8.0, BUTTON)), Sense::hover());
            let at = pos2(rect.left(), plain::level(ui, rect, &TextStyle::Body, galley.size().y));
            ui.painter().galley_with_override_text_color(at, galley, ink);
            tag.remove(ui, |ui, _| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(BUTTON), Sense::hover());
                Icon::Close.paint(ui.painter(), rect, 14.0, Stroke::new(1.5, ink));
            });
        });
    });
    ring(ui, shown.response.rect, CornerRadius::same(6), tag.focus_visible);
}
