//! Lists on the page: `list_box(ui, ListBox::single("Fruit", &fruits, &mut fruit))`, and `search_list` with a field above it.

use super::field::{edge, labelled};
use super::select::{option, start, ROW};
use super::theme::{colors, current};
use bisque_ui::icon::Icon;
use bisque_ui::{plain, Item, ListBox, ListBoxOutput, ListOptionState, SearchList, SearchListOutput};
use egui::{vec2, Align2, CornerRadius, Frame, Margin, Response, Stroke, TextEdit, Ui};
use std::fmt::Debug;
use std::hash::Hash;

/// How high a list is before it scrolls.
pub const HIGH: f32 = 8.0 * ROW;
const PAD: f32 = 10.0;

/// Shows `list` in a frame, with its name above it.
pub fn list_box<K>(ui: &mut Ui, list: ListBox<'_, K>) -> ListBoxOutput<K>
where
    K: Clone + Eq + Hash + Debug + Send + Sync + 'static,
{
    let name = list.name().to_owned();
    let width = ui.spacing().text_edit_width.min(ui.available_width());
    let row = |ui: &mut Ui, item: &Item<K>, state: &ListOptionState| {
        option(ui, state, &item.label);
    };
    labelled(ui, &name, "", false, width, |ui| frame(ui, width, |ui| list.show_rows(ui, ROW, HIGH, row)))
}

/// Shows `list`: a field, and below it what matches the text in it.
pub fn search_list<K>(ui: &mut Ui, list: SearchList<'_, K>) -> SearchListOutput<K>
where
    K: Clone + Eq + Hash + Debug + Send + Sync + 'static,
{
    let name = list.name().to_owned();
    let width = ui.spacing().text_edit_width.min(ui.available_width());
    let row = |ui: &mut Ui, item: &Item<K>, state: &ListOptionState| {
        option(ui, state, &item.label);
    };
    labelled(ui, &name, "", false, width, |ui| {
        ui.set_max_width(width);
        list.rows(ROW, HIGH).show(ui, search, row)
    })
}

/// The frame of a list, `width` wide, with what `add` lays out in it.
pub fn frame<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let (c, corner) = (colors(ui), CornerRadius::same(current(ui.ctx()).radius));
    let frame = Frame::new().fill(c.background).stroke(Stroke::new(1.0, c.input)).corner_radius(corner).inner_margin(Margin::same(4));
    let inside = width - frame.total_margin().sum().x;
    let shown = frame.show(ui, |ui| {
        ui.set_width(inside);
        ui.spacing_mut().item_spacing.y = 0.0;
        add(ui)
    });
    shown.inner
}

/// The field with a glass above a list, also for `Select::search`.
pub fn search(ui: &mut Ui, edit: TextEdit<'_>) -> Response {
    let (c, theme) = (colors(ui), current(ui.ctx()));
    let rtl = bisque_ui::locale(ui.ctx()).is_rtl();
    let side = |glass: bool| (PAD + if glass { 22.0 } else { 0.0 }) as i8;
    let down = plain::input_drop(ui);
    let above = ((theme.height - ui.text_style_height(&egui::TextStyle::Body)) / 2.0).round() as i8;
    let margin = Margin { left: side(!rtl), right: side(rtl), top: above + down, bottom: above - down };
    let field = ui.add(edit.align(Align2::LEFT_CENTER).frame(Frame::new().fill(c.background).corner_radius(theme.radius).inner_margin(margin)));
    let place = start(ui, field.rect.shrink2(vec2(PAD, 0.0)));
    Icon::Search.paint(ui.painter(), place, 16.0, Stroke::new(1.5, c.muted_foreground));
    edge(ui, field.rect, field.has_focus(), false, false);
    ui.add_space(4.0);
    field
}
