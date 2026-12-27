//! The plain look of menus, tabs, sliders, meters and what else is pressed or shown.

use super::*;
use crate::{ControlState, DisclosureState, MenuButtonState, MenuItemState, MeterState, SliderState, TabState};

/// A row of a menu.
const ROW: f32 = 28.0;
/// The least width of a menu.
const MENU: f32 = 160.0;
/// The line of a slider, and of what a meter fills.
const LINE_OF_SLIDER: f32 = 4.0;
const LINE_OF_METER: f32 = 8.0;
/// Between a text and the icon beside it.
const NEAR: f32 = 6.0;

pub(super) fn text_color(v: &Visuals) -> Color32 {
    v.override_text_color.unwrap_or(v.widgets.inactive.text_color())
}

/// A thin line that only divides.
fn divider(v: &Visuals) -> Color32 {
    v.panel_fill.lerp_to_gamma(v.strong_text_color(), 0.2)
}

/// The colour of a link: egui's own can't be read on its light page.
pub fn link_color(v: &Visuals) -> Color32 {
    v.hyperlink_color.lerp_to_gamma(v.strong_text_color(), 0.3)
}

/// `width` long from the start of `rect`, wherever the language begins.
pub(super) fn from_start(ui: &Ui, rect: Rect, width: f32) -> Rect {
    if crate::locale(ui.ctx()).is_rtl() {
        rect.with_min_x(rect.right() - width)
    } else {
        rect.with_max_x(rect.left() + width)
    }
}

/// `rect` without what is `width` long at its start.
pub(super) fn after_start(ui: &Ui, rect: Rect, width: f32) -> Rect {
    if crate::locale(ui.ctx()).is_rtl() {
        rect.with_max_x(rect.right() - width)
    } else {
        rect.with_min_x(rect.left() + width)
    }
}

/// [`next_line`] for a button that says `text` with an icon after it.
pub(crate) fn place_menu_button(ui: &mut Ui, text: &str) {
    let width = text_width(ui, text, TextStyle::Button) + 2.0 * button_pad(ui).x + ICON + NEAR;
    next_line(ui, width);
}

/// [`next_line`] for a link.
pub(crate) fn place_link(ui: &mut Ui, text: &str) {
    let width = text_width(ui, text, TextStyle::Body);
    next_line(ui, width);
}

fn push(ui: &mut Ui, c: &ControlState, on: bool, text: WidgetText, icon: Option<Icon>) -> Rect {
    let pad = button_pad(ui);
    let more = if icon.is_some() { ICON + NEAR } else { 0.0 };
    let galley = galley(ui, text, 2.0 * pad.x + more, TextStyle::Button);
    let size = (galley.size() + 2.0 * pad + vec2(more, 0.0)).max(vec2(TARGET, height(ui)));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let v = ui.visuals();
    let look = look(v, c.hovered, c.pressed, c.disabled);
    let (fill, color) = if on { (self::on(v), on_text(v)) } else { (look.weak_bg_fill, v.override_text_color.unwrap_or(look.text_color())) };
    let color = faded(ui, c.disabled, color);
    ui.painter().rect(rect, radius(ui), faded(ui, c.disabled, fill), look.bg_stroke, StrokeKind::Inside);
    let inside = rect.shrink2(vec2(pad.x, 0.0));
    let words = from_start(ui, inside, inside.width() - more);
    let at = pos2(words.center().x - galley.size().x / 2.0, level(ui, rect, &TextStyle::Button, galley.size().y));
    // Also where the theme has one colour for all text.
    ui.painter().galley_with_override_text_color(at, galley, color);
    if let Some(icon) = icon {
        icon.paint(ui.painter(), at_end(ui, inside), ICON, Stroke::new(LINE, color));
    }
    focus_ring(ui, rect, c.focus_visible);
    rect
}

/// A button that stays on: in the colour of what is ticked while it is.
pub fn toggle(ui: &mut Ui, state: &ToggleState, text: impl Into<WidgetText>) -> Rect {
    push(ui, &state.control, state.on, text.into(), None)
}

/// A button that opens a menu: `text`, and an arrow.
pub fn menu_button(ui: &mut Ui, state: &MenuButtonState, text: impl Into<WidgetText>) -> Rect {
    let MenuButtonState { open, hovered, pressed, focused, focus_visible, disabled } = *state;
    push(ui, &ControlState { hovered: hovered || open, pressed, focused, focus_visible, disabled }, false, text.into(), Some(Icon::ChevronDown))
}

/// The box of a menu, as wide as its widest row. What `add` lays out goes in it.
pub fn menu<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let frame = popup(ui);
    menu_in(ui, frame, add)
}

/// [`menu`] in a box of your own.
pub fn menu_in<R>(ui: &mut Ui, frame: Frame, add: impl FnOnce(&mut Ui) -> R) -> R {
    let shown = frame.show(ui, |ui| {
        let (ctx, id) = (ui.ctx().clone(), ui.scope_id().with("bisque::plain-menu"));
        let now = ctx.cumulative_frame_nr();
        // How wide its widest row was, unless it was closed since.
        let was = ctx.data(|d| d.get_temp::<(f32, u64)>(id)).filter(|w| w.1 + 1 >= now).map_or(MENU, |w| w.0);
        ui.set_width(was);
        ui.spacing_mut().item_spacing.y = 0.0;
        let out = add(ui);
        let is = ui.min_rect().width();
        ctx.data_mut(|d| d.insert_temp(id, (is, now)));
        if is > was + 0.5 {
            // The rows before the widest one are too narrow.
            ctx.request_discard("a menu is as wide as its widest row");
        }
        out
    });
    shown.inner
}

/// A row of a menu: a tick if it is checked, `text`, and at its end the `shortcut` (or nothing: `""`) or the arrow of a
/// submenu.
pub fn menu_item(ui: &mut Ui, state: &MenuItemState, text: &str, shortcut: &str) -> Rect {
    let first = if state.checked.is_some() { ICON + NEAR } else { 0.0 };
    let last = match (state.expanded, shortcut) {
        (Some(_), _) => ICON + NEAR,
        (None, "") => 0.0,
        (None, keys) => text_width(ui, keys, TextStyle::Small) + 24.0,
    };
    let needs = first + text_width(ui, text, TextStyle::Body) + last + 2.0 * (PAD - 2.0);
    let (rect, _) = ui.allocate_exact_size(vec2(needs.ceil().max(ui.available_width()), ROW), Sense::hover());
    let v = ui.visuals();
    let look = match state {
        MenuItemState { disabled: true, .. } => None,
        MenuItemState { pressed: true, .. } => Some(&v.widgets.active),
        MenuItemState { highlighted: true, .. } | MenuItemState { hovered: true, .. } => Some(&v.widgets.hovered),
        _ => None,
    };
    let color = v.override_text_color.unwrap_or(look.unwrap_or(&v.widgets.inactive).text_color());
    let color = faded(ui, state.disabled, color);
    let corner = CornerRadius::same(v.menu_corner_radius.nw.saturating_sub(3));
    if let Some(look) = look {
        ui.painter().rect_filled(rect, corner, look.weak_bg_fill);
    }
    let row = rect.shrink2(vec2(PAD - 2.0, 0.0));
    if state.checked == Some(true) {
        Icon::Check.paint(ui.painter(), from_start(ui, row, ICON), ICON, Stroke::new(1.75, color));
    }
    row_text(ui, after_start(ui, row, first), text, color, last);
    if state.expanded.is_some() {
        let icon = if crate::locale(ui.ctx()).is_rtl() { Icon::ChevronLeft } else { Icon::ChevronRight };
        icon.paint(ui.painter(), at_end(ui, row), ICON, Stroke::new(LINE, color));
    } else if !shortcut.is_empty() {
        end_text(ui, row, shortcut, TextStyle::Small, color);
    }
    if state.focus_visible {
        // Inside: the next row would cover it.
        ui.painter().rect_stroke(rect, corner, Stroke::new(2.0, v.selection.stroke.color), StrokeKind::Inside);
    }
    rect
}

/// One line of `text` at the end of `row`.
fn end_text(ui: &Ui, row: Rect, text: &str, style: TextStyle, color: Color32) {
    let galley = WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, style.clone());
    let left = if crate::locale(ui.ctx()).is_rtl() { row.left() } else { row.right() - galley.size().x };
    let at = pos2(left, level(ui, row, &style, galley.size().y));
    ui.painter().galley_with_override_text_color(at, galley, color);
}

/// A line across, between the rows of a menu or the parts of a page: `menu.separator(ui, plain::separator)`.
pub fn separator(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
    ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(1.0, divider(ui.visuals())));
}

/// A line down, between things in a row.
pub(crate) fn separator_down(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(9.0, TARGET), Sense::hover());
    ui.painter().vline(rect.center().x, rect.y_range(), Stroke::new(1.0, divider(ui.visuals())));
}

/// A tab: the one that is shown has a line below it, or beside it where they are one below the other.
pub fn tab(ui: &mut Ui, state: &TabState, text: impl Into<WidgetText>) -> Rect {
    let c = &state.control;
    let pad = button_pad(ui);
    let galley = galley(ui, text, 2.0 * pad.x, TextStyle::Button);
    let size = (galley.size() + 2.0 * pad).max(vec2(TARGET, height(ui)));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let v = ui.visuals();
    let color = if state.selected || c.hovered && !c.disabled { v.strong_text_color() } else { text_color(v).lerp_to_gamma(v.panel_fill, 0.2) };
    let at = pos2(rect.center().x - galley.size().x / 2.0, level(ui, rect, &TextStyle::Button, galley.size().y));
    ui.painter().galley_with_override_text_color(at, galley, faded(ui, c.disabled, color));
    if state.selected {
        let line = if ui.layout().is_vertical() { from_start(ui, rect, 2.0) } else { rect.with_min_y(rect.bottom() - 2.0) };
        ui.painter().rect_filled(line, CornerRadius::ZERO, faded(ui, c.disabled, on(v)));
    }
    if c.focus_visible {
        // Inside: tabs are side by side.
        ui.painter().rect_stroke(rect, radius(ui), Stroke::new(2.0, v.selection.stroke.color), StrokeKind::Inside);
    }
    rect
}

/// The box of a tooltip that says `text`, in several lines if it is long.
pub fn tooltip(ui: &mut Ui, text: &str) -> Rect {
    let frame = popup(ui).inner_margin(Margin::symmetric(8, 5));
    let shown = frame.show(ui, |ui| {
        ui.set_max_width(ui.spacing().tooltip_width.min(280.0));
        ui.label(text);
    });
    shown.response.rect
}

/// A slider: its line, darker up to the thumb (with several, between the first and the last), and the thumbs.
pub fn slider(ui: &mut Ui, state: &SliderState) {
    let v = ui.visuals();
    let (page, dark) = (v.panel_fill, on(v));
    let across = |from: Pos2, to: Pos2| Rect::from_two_pos(from, to).expand(LINE_OF_SLIDER / 2.0);
    let round = CornerRadius::same(LINE_OF_SLIDER as u8 / 2);
    // The line is as long as the track, so that it ends where the text above it does. A thumb stops before its end.
    let (start, end) = (state.point_at(0.0), state.point_at(1.0));
    let way = (end - start).normalized();
    let over = ((state.track.size() - (end - start).abs()).dot(way.abs()) / 2.0 - LINE_OF_SLIDER / 2.0).max(0.0);
    let (start, end) = (start - over * way, end + over * way);
    ui.painter().rect_filled(across(start, end), round, faded(ui, state.disabled, edge(v, false)));
    if let (Some(first), Some(last)) = (state.thumbs.first(), state.thumbs.last()) {
        let from = if state.thumbs.len() > 1 { state.point_at(first.fraction) } else { start };
        ui.painter().rect_filled(across(from, state.point_at(last.fraction)), round, faded(ui, state.disabled, dark));
    }
    for thumb in &state.thumbs {
        let r = BOX / 2.0;
        // Whole under the faded edge too: the line doesn't show through it.
        ui.painter().circle_filled(thumb.rect.center(), r, page);
        let line = faded(ui, state.disabled, dark);
        let inside = if thumb.hovered || thumb.dragging { faded(ui, state.disabled, v.widgets.hovered.weak_bg_fill) } else { page };
        ui.painter().circle(thumb.rect.center(), r - 1.0, inside, Stroke::new(2.0, line));
        ring(ui, Rect::from_center_size(thumb.rect.center(), Vec2::splat(BOX)), CornerRadius::same(r as u8), thumb.focus_visible);
    }
}

/// The bar of a meter or a progress bar in `rect`. How far it is isn't known: dashes along all of it, which stand still.
pub fn meter(ui: &Ui, rect: Rect, state: &MeterState) {
    let v = ui.visuals();
    let bar = Rect::from_center_size(rect.center(), vec2(rect.width(), LINE_OF_METER.min(rect.height())));
    let round = CornerRadius::same((bar.height() / 2.0) as u8);
    let p = ui.painter();
    p.rect(bar, round, v.extreme_bg_color, Stroke::new(1.0, edge(v, false)), StrokeKind::Inside);
    if state.value.is_none() {
        let step = 2.0 * LINE_OF_METER;
        let count = (bar.width() / step).floor().max(1.0);
        let first = bar.left() + (bar.width() - (count - 0.5) * step) / 2.0;
        for i in 0..count as usize {
            let dash = Rect::from_min_size(pos2(first + i as f32 * step, bar.top()), vec2(step / 2.0, bar.height()));
            p.rect_filled(dash.shrink2(vec2(0.0, 2.5)), CornerRadius::same(1), on(v));
        }
    } else if state.fraction > 0.0 {
        // Never less than round.
        let width = (bar.width() * state.fraction as f32).max(bar.height());
        p.rect_filled(from_start(ui, bar, width), round, on(v));
    }
}

/// A bar with its name above it, and at the end of that line its value. Both are only painted.
pub(crate) fn measured(ui: &mut Ui, label: &str, show: impl FnOnce(&mut Ui, Vec2, &mut dyn FnMut(&mut Ui, &MeterState)) -> Response) -> Response {
    let line = ui.text_style_height(&TextStyle::Body);
    let size = vec2(field_width(ui), (line + 6.0 + LINE_OF_METER).ceil());
    show(ui, size, &mut |ui, state| {
        let row = state.rect.with_max_y(state.rect.top() + line);
        let color = ui.visuals().text_color();
        let value = state.text.as_deref().unwrap_or("");
        let room = if value.is_empty() { 0.0 } else { text_width(ui, value, TextStyle::Body) + 8.0 };
        row_text(ui, row, label, color, room);
        end_text(ui, row, value, TextStyle::Body, color);
        meter(ui, state.rect.with_min_y(state.rect.bottom() - LINE_OF_METER), state);
    })
}

/// What opens and closes something below it: an arrow, and `text`. As wide as there is room, except in a row.
pub fn disclosure(ui: &mut Ui, state: &DisclosureState, text: impl Into<WidgetText>) -> Rect {
    let c = &state.control;
    let pad = vec2(PAD - 2.0, 4.0);
    let first = ICON + NEAR;
    let galley = galley(ui, text, 2.0 * pad.x + first, TextStyle::Button);
    let mut size = (galley.size() + 2.0 * pad + vec2(first, 0.0)).max(vec2(TARGET, height(ui)));
    if ui.layout().is_vertical() {
        size.x = size.x.max(ui.available_width());
    }
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let v = ui.visuals();
    if (c.hovered || c.pressed) && !c.disabled {
        ui.painter().rect_filled(rect, radius(ui), look(v, c.hovered, c.pressed, false).weak_bg_fill);
    }
    let rtl = crate::locale(ui.ctx()).is_rtl();
    let color = faded(ui, c.disabled, text_color(v));
    let icon = match (state.open, rtl) {
        (true, _) => Icon::ChevronDown,
        (false, false) => Icon::ChevronRight,
        (false, true) => Icon::ChevronLeft,
    };
    let row = rect.shrink2(vec2(pad.x, 0.0));
    icon.paint(ui.painter(), from_start(ui, row, ICON), ICON, Stroke::new(LINE, color));
    let left = if rtl { row.right() - first - galley.size().x } else { row.left() + first };
    let at = pos2(left, level(ui, rect, &TextStyle::Button, galley.size().y));
    ui.painter().galley_with_override_text_color(at, galley, color);
    if c.focus_visible {
        // Inside: the next one is right below.
        ui.painter().rect_stroke(rect, radius(ui), Stroke::new(2.0, v.selection.stroke.color), StrokeKind::Inside);
    }
    rect
}

/// What a disclosure shows, in line with its text.
pub(crate) fn below<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let (start, end) = ((PAD - 2.0 + ICON + NEAR) as i8, (PAD - 2.0) as i8);
    let (left, right) = if crate::locale(ui.ctx()).is_rtl() { (end, start) } else { (start, end) };
    Frame::new().inner_margin(Margin { left, right, top: 4, bottom: 8 }).show(ui, add).inner
}

/// A link: `text` with a line under it, so that not only its colour says so.
pub fn link(ui: &mut Ui, state: &ControlState, text: impl Into<WidgetText>) -> Rect {
    let galley = galley(ui, text, 0.0, TextStyle::Body);
    let (rect, _) = ui.allocate_exact_size(galley.size().max(vec2(TARGET, TARGET)), Sense::hover());
    let v = ui.visuals();
    let color = if state.hovered && !state.disabled { v.strong_text_color() } else { link_color(v) };
    let color = faded(ui, state.disabled, color);
    let at = pos2(from_start(ui, rect, galley.size().x).left(), level(ui, rect, &TextStyle::Body, galley.size().y));
    for row in &galley.rows {
        let row = row.rect().translate(at.to_vec2());
        ui.painter().hline(row.x_range(), row.bottom() - 1.0, Stroke::new(1.0, color));
    }
    ui.painter().galley_with_override_text_color(at, galley, color);
    focus_ring(ui, rect, state.focus_visible);
    rect
}
