//! The plain look of calendars and of fields for dates.

use super::parts::from_start;
use super::*;
use crate::{ButtonState, CalendarDay, CalendarHeading, CalendarParts, CalendarPicker, DateFieldParts, DatePickerParts, DateRangePickerParts, Select};

/// The line above the days, and its parts.
const BAR_HEIGHT: f32 = 28.0;
/// The arrow beside a month and a year, and the room before it.
const ARROW: f32 = 12.0;
const NEAR: f32 = 4.0;
/// Between two months.
const MONTHS: f32 = 16.0;

/// From the start of the line, in the middle of it.
fn row(ui: &Ui) -> Layout {
    if crate::locale(ui.ctx()).is_rtl() {
        Layout::right_to_left(Align::Center)
    } else {
        Layout::left_to_right(Align::Center)
    }
}

/// What `add` lays out in a row `width` wide and `height` high.
fn in_row<R>(ui: &mut Ui, width: f32, height: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let layout = row(ui);
    let shown = ui.allocate_ui_with_layout(vec2(width, height), layout, |ui| {
        ui.set_min_width(width);
        ui.spacing_mut().interact_size.y = height;
        ui.spacing_mut().item_spacing.x = 0.0;
        add(ui)
    });
    shown.inner
}

/// The day, the month and the year of a date field in a row, without a box. The one with the focus is in the colour of what is on.
pub fn date_parts(ui: &mut Ui, field: &mut DateFieldParts<'_>) {
    let v = ui.visuals().clone();
    let off = field.state().disabled;
    let usual = faded(ui, off, parts::text_color(&v));
    let paler = faded(ui, off, placeholder(&v));
    field.segments(
        ui,
        |ui, part| {
            let rect = ui.max_rect();
            if part.focused {
                ui.painter().rect_filled(rect, 4.0, on(&v));
            } else if part.hovered && !part.disabled {
                ui.painter().rect_filled(rect, 4.0, v.widgets.hovered.weak_bg_fill);
            }
            let color = if part.focused {
                on_text(&v)
            } else if part.number.is_some() {
                usual
            } else {
                paler
            };
            ui.label(egui::RichText::new(&*part.text).color(color));
        },
        |ui, between| _ = ui.label(egui::RichText::new(between).color(paler)),
    );
}

/// A box around the parts of a date, at least `width` wide. `add` says whether what is in it is wrong.
fn date_box(ui: &mut Ui, width: f32, off: bool, focus: bool, add: impl FnOnce(&mut Ui, f32) -> bool) -> Rect {
    let frame = Frame::new().fill(faded(ui, off, ui.visuals().extreme_bg_color)).corner_radius(radius(ui)).inner_margin(Margin::symmetric(6, 4));
    let inside = width - 12.0;
    let shown = frame.show(ui, |ui| add(ui, inside));
    let rect = shown.response.rect;
    field_edge(ui, rect, off, shown.inner, focus);
    rect
}

/// A date field in a box `width` wide.
pub fn date_field(ui: &mut Ui, field: &mut DateFieldParts<'_>, width: f32) -> Rect {
    let state = field.state();
    date_box(ui, width, state.disabled, state.focused, |ui, inside| {
        in_row(ui, inside, TARGET, |ui| date_parts(ui, field));
        state.invalid
    })
}

/// A date field in a box `width` wide, with the button that opens the calendar at its end.
pub fn date_picker(ui: &mut Ui, picker: &mut DatePickerParts<'_, '_>, width: f32) -> Rect {
    let state = picker.field.state();
    date_box(ui, width, state.disabled, state.focused, |ui, inside| {
        in_row(ui, inside, TARGET, |ui| {
            date_parts(ui, picker.field);
            ui.add_space((ui.available_width() - TARGET).max(0.0));
            picker.button(ui, calendar_sign);
        });
        state.invalid
    })
}

/// The two date fields of a range in one box `width` wide, below each other if they don't fit in a line, with the button
/// that opens the calendar.
pub fn date_range(ui: &mut Ui, picker: &mut DateRangePickerParts<'_>, width: f32) -> Rect {
    let (mut off, mut focus) = (false, false);
    let frame = Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(radius(ui)).inner_margin(Margin::symmetric(6, 4));
    let inside = width - 12.0;
    let shown = frame.show(ui, |ui| {
        let mut wrong = false;
        let mut field = |ui: &mut Ui, field: &mut DateFieldParts<'_>| {
            let state = field.state();
            (off, focus, wrong) = (state.disabled, focus || state.focused, wrong || state.invalid);
            date_parts(ui, field);
        };
        let button = |ui: &mut Ui, picker: &mut DateRangePickerParts<'_>| {
            ui.add_space((ui.available_width() - TARGET).max(0.0));
            picker.button(ui, calendar_sign);
        };
        if inside < 2.0 * DATE + TARGET {
            ui.spacing_mut().item_spacing.y = 2.0;
            in_row(ui, inside, TARGET, |ui| picker.start(ui, &mut field));
            in_row(ui, inside, TARGET, |ui| {
                picker.end(ui, &mut field);
                button(ui, picker);
            });
        } else {
            in_row(ui, inside, TARGET, |ui| {
                picker.start(ui, &mut field);
                // Only painted: text of egui can be selected, which makes it something to press.
                let (dash, _) = ui.allocate_exact_size(vec2(12.0, TARGET), Sense::hover());
                middle_text(ui, dash, "–", placeholder(ui.visuals()), TextStyle::Body);
                picker.end(ui, &mut field);
                button(ui, picker);
            });
        }
        wrong
    });
    let rect = shown.response.rect;
    field_edge(ui, rect, off, shown.inner, focus);
    rect
}

/// How wide a date is, at most.
const DATE: f32 = 116.0;

/// The button that opens a calendar, in a field.
fn calendar_sign(ui: &mut Ui, state: &ButtonState) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(TARGET), Sense::hover());
    let line = sign(ui, state.hovered, state.disabled);
    let page = Rect::from_center_size(rect.center(), Vec2::splat(13.0));
    ui.painter().rect_stroke(page, 2.0, line, StrokeKind::Inside);
    ui.painter().hline(page.x_range(), page.top() + 4.5, line);
    ring(ui, rect.shrink(2.0), CornerRadius::same(3), state.focus_visible);
}

/// A calendar: a line with the month and the year to choose and the buttons to the months before and after, and the days.
/// Several months are beside each other where there is room.
pub fn calendar(ui: &mut Ui, cal: &mut CalendarParts<'_>) {
    let (count, width) = (cal.months(), cal.month_width());
    let columns = if count == 1 { 1 } else { ((ui.available_width() + MONTHS) / (width + MONTHS)).floor().clamp(1.0, count as f32) as usize };
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        calendar_bar(ui, cal, columns as f32 * (width + MONTHS) - MONTHS);
        if count == 1 {
            cal.month(ui, 0, day_name, day);
            return;
        }
        let layout = row(ui).with_cross_align(Align::Min);
        for first in (0..count).step_by(columns) {
            ui.with_layout(layout, |ui| {
                ui.spacing_mut().item_spacing.x = MONTHS;
                for index in first..(first + columns).min(count) {
                    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(width);
                        let (rect, _) = ui.allocate_exact_size(vec2(width, 20.0), Sense::hover());
                        middle_text(ui, rect, &cal.month_title(index), ui.visuals().strong_text_color(), TextStyle::Body);
                        cal.month(ui, index, day_name, day);
                    });
                }
            });
        }
    });
}

/// [`calendar`] in a box, for what opens above the page.
pub fn calendar_popup(ui: &mut Ui, cal: &mut CalendarParts<'_>) {
    popup(ui).inner_margin(Margin::same(12)).show(ui, |ui| calendar(ui, cal));
}

fn middle_text(ui: &Ui, rect: Rect, text: &str, color: Color32, style: TextStyle) {
    let galley = WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Truncate), rect.width(), style.clone());
    let at = pos2(rect.center().x - galley.size().x / 2.0, level(ui, rect, &style, galley.size().y));
    ui.painter().galley_with_override_text_color(at, galley, color);
}

/// The line above the days, `width` wide: the buttons at its ends, and between them the month and the year to choose, or the
/// title of several months.
pub fn calendar_bar(ui: &mut Ui, cal: &mut CalendarParts<'_>, width: f32) {
    let (rtl, one) = (crate::locale(ui.ctx()).is_rtl(), cal.months() == 1);
    let (back, on) = if rtl { (Icon::ChevronRight, Icon::ChevronLeft) } else { (Icon::ChevronLeft, Icon::ChevronRight) };
    let width = width.min(ui.available_width());
    // The words need the room more.
    let button = if width < 7.5 * BAR_HEIGHT { TARGET } else { BAR_HEIGHT };
    let turn = |ui: &mut Ui, state: &ButtonState, icon: Icon| {
        let (rect, _) = ui.allocate_exact_size(vec2(button, BAR_HEIGHT), Sense::hover());
        icon.paint(ui.painter(), rect, ICON, quiet(ui, rect, state.hovered, state.pressed, state.disabled));
        focus_ring(ui, rect.shrink(2.0), state.focus_visible);
    };
    in_row(ui, width, BAR_HEIGHT, |ui| {
        let inside = width - 2.0 * button;
        cal.previous(ui, |ui, state| turn(ui, state, back));
        if one {
            let least = text_width(ui, "2026", TextStyle::Body) + ARROW + NEAR + 6.0;
            let year = (inside * 0.4).max(least).ceil();
            cal.month_picker(|p| calendar_word(ui, p, inside - year));
            cal.year_picker(20, |p| calendar_word(ui, p, year));
        } else {
            let (rect, _) = ui.allocate_exact_size(vec2(inside, BAR_HEIGHT), Sense::hover());
            middle_text(ui, rect, &cal.title(), ui.visuals().strong_text_color(), TextStyle::Body);
        }
        cal.next(ui, |ui, state| turn(ui, state, on));
    });
}

/// A surface only under the pointer; the line for what is on it.
fn quiet(ui: &Ui, rect: Rect, hovered: bool, pressed: bool, off: bool) -> Stroke {
    let v = ui.visuals();
    if (hovered || pressed) && !off {
        ui.painter().rect_filled(rect, radius(ui), look(v, hovered, pressed, off).weak_bg_fill);
    }
    Stroke::new(LINE, faded(ui, off, parts::text_color(v)))
}

/// The month or the year of a calendar, `width` wide: a word with a small arrow, that opens a list.
pub fn calendar_word(ui: &mut Ui, p: &mut CalendarPicker, width: f32) {
    let wide = list_width(ui, p.items.items().iter().map(|i| &*i.label)).max(width);
    let select = Select::single(&p.label, &p.items, &mut p.value).disabled(p.disabled).rows(lists::ROW, 7.0 * lists::ROW).width(wide).frame(popup(ui));
    let word = |ui: &mut Ui, state: &SelectState| {
        let (rect, _) = ui.allocate_exact_size(vec2(width, BAR_HEIGHT), Sense::hover());
        let line = quiet(ui, rect, state.hovered || state.open, false, state.disabled);
        let room = (width - ARROW - NEAR - 2.0).max(0.0);
        let galley = WidgetText::from(state.text.as_str()).into_galley(ui, Some(egui::TextWrapMode::Truncate), room, TextStyle::Body);
        // The word and its arrow together are in the middle.
        let both = Rect::from_center_size(rect.center(), vec2(galley.size().x + NEAR + ARROW, rect.height()));
        let words = from_start(ui, both, galley.size().x);
        Icon::ChevronDown.paint(ui.painter(), from_end(ui, both, ARROW), ARROW, line);
        let at = pos2(words.left(), level(ui, rect, &TextStyle::Body, galley.size().y));
        ui.painter().galley_with_override_text_color(at, galley, line.color);
        focus_ring(ui, rect.shrink(2.0), state.focus_visible);
    };
    select.show(ui, word, |ui, item, state| _ = option(ui, state, &item.label, lists::ROW));
}

/// The last `width` points of `rect`, in the way the text goes.
fn from_end(ui: &Ui, rect: Rect, width: f32) -> Rect {
    parts::after_start(ui, rect, rect.width() - width)
}

/// The name of a weekday, or the number of a week.
pub fn day_name(ui: &mut Ui, heading: &CalendarHeading<'_>) {
    ui.label(egui::RichText::new(&*heading.text).small().color(placeholder(ui.visuals())));
}

/// A day of a calendar: in the colour of what is on when it is chosen, paler between the ends of a range, with a line below
/// it for today, struck out when it can't be chosen.
pub fn day(ui: &mut Ui, day: &CalendarDay) {
    let v = ui.visuals();
    let usual = parts::text_color(v);
    let end = day.range_start || day.range_end;
    let (fill, color) = match day {
        CalendarDay { disabled: true, .. } => (Color32::TRANSPARENT, faded(ui, true, usual)),
        _ if day.preview || (day.in_range && !end) => (on(v).gamma_multiply(0.2), usual),
        CalendarDay { selected: true, .. } => (on(v), on_text(v)),
        CalendarDay { unavailable: true, .. } => (Color32::TRANSPARENT, placeholder(v)),
        CalendarDay { pressed: true, .. } => (v.widgets.active.weak_bg_fill, usual),
        CalendarDay { hovered: true, .. } => (v.widgets.hovered.weak_bg_fill, usual),
        CalendarDay { outside: true, .. } => (Color32::TRANSPARENT, placeholder(v)),
        _ => (Color32::TRANSPARENT, usual),
    };
    let rect = ui.max_rect().shrink(1.0);
    ui.painter().rect_filled(rect, radius(ui), fill);
    if day.today {
        ui.painter().hline(rect.center().x - 6.0..=rect.center().x + 6.0, rect.bottom() - 3.0, Stroke::new(2.0, color));
    }
    focus_ring(ui, rect.shrink(1.0), day.focus_visible);
    let text = egui::RichText::new(day.date.day().to_string()).color(color);
    ui.label(if day.unavailable { text.strikethrough() } else { text });
}
