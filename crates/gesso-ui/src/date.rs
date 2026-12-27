//! Dates: `calendar(ui, Calendar::new("Day", &mut day, today))`, and `date_field`, `date_picker` and `date_range_picker`.

use super::button::ring;
use super::field::{checked, edge};
use super::select::{end, option, popup, text_in, ROW};
use super::theme::{colors, current, mix, off};
use bisque_ui::core::DateRange;
use bisque_ui::icon::Icon;
use bisque_ui::{
    plain, ButtonState, Calendar, CalendarDay, CalendarHeading, CalendarOutput, CalendarParts, CalendarPicker, DateField, DateFieldOutput, DateFieldParts,
    DatePicker, DatePickerOutput, DateRangePicker, DateRangePickerOutput, Select, SelectState,
};
use egui::{pos2, vec2, Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, RichText, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2, WidgetText};

/// The line above the days, and its buttons.
const BAR: f32 = 28.0;
/// With less room than this between the buttons, the month and the year have no arrows.
const ARROWS: f32 = 152.0;
/// Between two months.
const MONTHS: f32 = 20.0;
/// Less than in other fields: a number has room around it of its own.
const PAD: i8 = 4;
const BUTTON: f32 = 24.0;
/// How wide a date is, at most.
const DATE: f32 = 116.0;

/// Shows `calendar` in a frame.
pub fn calendar(ui: &mut Ui, calendar: Calendar<'_>) -> CalendarOutput<()> {
    framed(ui, |ui| calendar.fit(ui).show(ui, days))
}

/// Shows a calendar for a range of days, `Calendar::range`, in a frame.
pub fn calendar_range(ui: &mut Ui, calendar: Calendar<'_, DateRange>) -> CalendarOutput<(), DateRange> {
    framed(ui, |ui| calendar.fit(ui).show(ui, days))
}

fn framed<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let (c, corner) = (colors(ui), CornerRadius::same(current(ui.ctx()).radius + 2));
    Frame::new().fill(c.background).stroke(Stroke::new(1.0, c.border)).corner_radius(corner).inner_margin(Margin::same(7)).show(ui, add).inner
}

/// Shows `field` with its name above it, and what is wrong or its description below.
pub fn date_field(ui: &mut Ui, field: DateField<'_>) -> DateFieldOutput<()> {
    let (name, says, width) = (field.name().to_owned(), field.about().to_owned(), wide(ui));
    checked(ui, &name, width, |ui| {
        let out = field.show(ui, |ui, field| {
            let state = field.state();
            boxed(ui, width, state.disabled, |ui, inside| {
                row(ui, inside, |ui| parts(ui, field));
                (state.focused, state.invalid)
            });
        });
        let error = out.error.clone();
        let wrong = error.is_some();
        (out, error.unwrap_or(says), wrong)
    })
}

/// Shows `picker`: a field, and a button in it that opens a calendar.
pub fn date_picker(ui: &mut Ui, picker: DatePicker<'_>) -> DatePickerOutput<()> {
    let (name, width) = (picker.name().to_owned(), wide(ui));
    checked(ui, &name, width, |ui| {
        let field = |ui: &mut Ui, picker: &mut bisque_ui::DatePickerParts<'_, '_>| {
            let state = picker.field.state();
            boxed(ui, width, state.disabled, |ui, inside| {
                row(ui, inside, |ui| {
                    parts(ui, picker.field);
                    ui.add_space((ui.available_width() - BUTTON).max(0.0));
                    picker.button(ui, opener);
                });
                (state.focused, state.invalid)
            });
        };
        let out = picker.show(ui, field, over);
        let error = out.error.clone();
        let wrong = error.is_some();
        (out, error.unwrap_or_default(), wrong)
    })
}

/// Shows `picker`: the first and the last day in one field, below each other if they don't fit, and a button that opens a calendar.
pub fn date_range_picker(ui: &mut Ui, picker: DateRangePicker<'_>) -> DateRangePickerOutput<()> {
    let (name, width, disabled) = (picker.name().to_owned(), wide(ui), picker.is_disabled() || !ui.is_enabled());
    checked(ui, &name, width, |ui| {
        let field = |ui: &mut Ui, picker: &mut bisque_ui::DateRangePickerParts<'_>| {
            boxed(ui, width, disabled, |ui, inside| {
                let (mut focused, mut wrong) = (false, false);
                let mut one = |ui: &mut Ui, field: &mut DateFieldParts<'_>| {
                    let state = field.state();
                    (focused, wrong) = (focused || state.focused, wrong || state.invalid);
                    parts(ui, field);
                };
                let fits = inside >= 2.0 * DATE + BUTTON;
                row(ui, inside, |ui| {
                    picker.start(ui, &mut one);
                    if fits {
                        let (dash, _) = ui.allocate_exact_size(vec2(12.0, BUTTON), Sense::hover());
                        middle(ui, dash, "–", colors(ui).muted_foreground, TextStyle::Body);
                        picker.end(ui, &mut one);
                        ui.add_space((ui.available_width() - BUTTON).max(0.0));
                        picker.button(ui, opener);
                    }
                });
                if !fits {
                    row(ui, inside, |ui| {
                        picker.end(ui, &mut one);
                        ui.add_space((ui.available_width() - BUTTON).max(0.0));
                        picker.button(ui, opener);
                    });
                }
                (focused, wrong)
            });
        };
        let out = picker.show(ui, field, over);
        let error = out.errors.iter().flatten().next().cloned();
        let wrong = error.is_some();
        (out, error.unwrap_or_default(), wrong)
    })
}

fn wide(ui: &Ui) -> f32 {
    ui.spacing().text_edit_width.min(ui.available_width())
}

/// The box of a field `width` wide. `add` says whether it has the focus, and whether it is wrong.
fn boxed(ui: &mut Ui, width: f32, disabled: bool, add: impl FnOnce(&mut Ui, f32) -> (bool, bool)) {
    let theme = current(ui.ctx());
    let above = ((theme.height - BUTTON) / 2.0) as i8;
    let (left, right) = if rtl(ui) { (4, PAD) } else { (PAD, 4) };
    let margin = Margin { left, right, top: above, bottom: above };
    let inside = width - f32::from(left + right);
    let shown = Frame::new().fill(off(ui, colors(ui).background, disabled)).corner_radius(theme.radius).inner_margin(margin).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        add(ui, inside)
    });
    let (focused, wrong) = shown.inner;
    edge(ui, shown.response.rect, focused, wrong, disabled);
}

fn rtl(ui: &Ui) -> bool {
    bisque_ui::locale(ui.ctx()).is_rtl()
}

fn line(ui: &Ui) -> Layout {
    if rtl(ui) {
        Layout::right_to_left(Align::Center)
    } else {
        Layout::left_to_right(Align::Center)
    }
}

/// What `add` lays out in a row `width` wide, without space between.
fn row<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let layout = line(ui);
    let shown = ui.allocate_ui_with_layout(vec2(width, BUTTON), layout, |ui| {
        ui.set_min_width(width);
        ui.spacing_mut().interact_size.y = BUTTON;
        ui.spacing_mut().item_spacing.x = 0.0;
        add(ui)
    });
    shown.inner
}

/// The day, the month and the year of a date in a row, for `DateField::show`.
pub fn parts(ui: &mut Ui, field: &mut DateFieldParts<'_>) {
    let (c, disabled) = (colors(ui), field.state().disabled);
    let (usual, paler) = (off(ui, c.foreground, disabled), off(ui, c.muted_foreground, disabled));
    field.segments(
        ui,
        |ui, part| {
            let (surface, ink) = match (part.focused, part.hovered && !part.disabled, part.number) {
                (true, ..) => (c.primary, c.primary_foreground),
                (_, hovered, number) => (if hovered { c.accent } else { Color32::TRANSPARENT }, if number.is_some() { usual } else { paler }),
            };
            ui.painter().rect_filled(ui.max_rect(), 4.0, surface);
            ui.label(RichText::new(&*part.text).color(ink));
        },
        |ui, between| _ = ui.label(RichText::new(between).color(paler)),
    );
}

/// The button that opens a calendar.
fn opener(ui: &mut Ui, state: &ButtonState) {
    let c = colors(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(BUTTON), Sense::hover());
    let strong = state.hovered && !state.disabled;
    let stroke = Stroke::new(1.5, off(ui, if strong { c.foreground } else { c.muted_foreground }, state.disabled));
    let page = Rect::from_center_size(rect.center(), Vec2::splat(14.0));
    ui.painter().rect_stroke(page, 2.0, stroke, StrokeKind::Inside);
    ui.painter().hline(page.x_range(), page.top() + 5.0, stroke);
    ring(ui, rect, CornerRadius::same(4), state.focus_visible);
}

/// A calendar above the page.
fn over(ui: &mut Ui, calendar: &mut CalendarParts<'_>) {
    popup(ui).inner_margin(Margin::same(12)).show(ui, |ui| days(ui, calendar));
}

/// Paints a calendar, for `Calendar::show`. Several months are beside each other where there is room.
pub fn days(ui: &mut Ui, calendar: &mut CalendarParts<'_>) {
    let (count, width) = (calendar.months(), calendar.month_width());
    let columns = (((ui.available_width() + MONTHS) / (width + MONTHS)).floor().max(1.0) as usize).min(count);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        bar(ui, calendar, columns as f32 * (width + MONTHS) - MONTHS);
        if count == 1 {
            calendar.month(ui, 0, heading, day);
            return;
        }
        let layout = line(ui).with_cross_align(Align::Min);
        for first in (0..count).step_by(columns) {
            ui.with_layout(layout, |ui| {
                ui.spacing_mut().item_spacing.x = MONTHS;
                for index in first..(first + columns).min(count) {
                    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(width);
                        let (rect, _) = ui.allocate_exact_size(vec2(width, 20.0), Sense::hover());
                        middle(ui, rect, &calendar.month_title(index), colors(ui).foreground, TextStyle::Button);
                        calendar.month(ui, index, heading, day);
                    });
                }
            });
        }
    });
}

/// The buttons to the months before and after, and between them the month and the year to choose, or the title of several months.
fn bar(ui: &mut Ui, calendar: &mut CalendarParts<'_>, width: f32) {
    let (back, on) = if rtl(ui) { (Icon::ChevronRight, Icon::ChevronLeft) } else { (Icon::ChevronLeft, Icon::ChevronRight) };
    // The words need the room more.
    let button = if width < 7.5 * BAR { BUTTON } else { BAR };
    let inside = width - 2.0 * button;
    let turn = |ui: &mut Ui, state: &ButtonState, icon: Icon| {
        let (rect, _) = ui.allocate_exact_size(vec2(button, BAR), Sense::hover());
        let ink = surface(ui, rect, state.hovered || state.pressed, state.disabled);
        icon.paint(ui.painter(), rect, 16.0, Stroke::new(1.5, ink));
        ring(ui, rect.shrink(2.0), CornerRadius::same(4), state.focus_visible);
    };
    row(ui, width, |ui| {
        calendar.previous(ui, |ui, state| turn(ui, state, back));
        if calendar.months() == 1 {
            let arrow = inside >= ARROWS;
            let (part, more) = if arrow { (0.36, 20.0) } else { (0.32, 4.0) };
            let year = (inside * part).max(plain::text_width(ui, "2026", TextStyle::Body) + more).ceil();
            calendar.month_picker(|p| word(ui, p, inside - year, arrow));
            calendar.year_picker(20, |p| word(ui, p, year, arrow));
        } else {
            let (rect, _) = ui.allocate_exact_size(vec2(inside, BAR), Sense::hover());
            middle(ui, rect, &calendar.title(), colors(ui).foreground, TextStyle::Button);
        }
        calendar.next(ui, |ui, state| turn(ui, state, on));
    });
}

/// A surface only under the pointer. The colour for what is on it.
fn surface(ui: &Ui, rect: Rect, marked: bool, disabled: bool) -> Color32 {
    let c = colors(ui);
    if marked && !disabled {
        ui.painter().rect_filled(rect, current(ui.ctx()).radius.saturating_sub(2), c.accent);
    }
    off(ui, c.foreground, disabled)
}

/// The month or the year, `width` wide: a word that opens a list, with a small `arrow` if there is room.
fn word(ui: &mut Ui, picker: &mut CalendarPicker, width: f32, arrow: bool) {
    let (beside, gap) = if arrow { (16.0, 2.0) } else { (0.0, 0.0) };
    let widest = picker.items.items().iter().map(|item| plain::text_width(ui, &item.label, TextStyle::Body)).fold(0.0, f32::max);
    // Its tick, and the room for the scroll bar.
    let list = (widest + 72.0).max(width);
    let select = Select::single(&picker.label, &picker.items, &mut picker.value).disabled(picker.disabled);
    let select = select.rows(ROW, 7.0 * ROW).width(list).frame(popup(ui));
    let button = |ui: &mut Ui, state: &SelectState| {
        let (rect, _) = ui.allocate_exact_size(vec2(width, BAR), Sense::hover());
        let ink = surface(ui, rect, state.hovered || state.open, state.disabled);
        // The word and its arrow together are in the middle.
        let both = (plain::text_width(ui, &state.text, TextStyle::Body) + beside + gap).min(width);
        let both = Rect::from_center_size(rect.center(), vec2(both, rect.height()));
        text_in(ui, both, &state.text, TextStyle::Body, ink, beside);
        if arrow {
            Icon::ChevronDown.paint(ui.painter(), end(ui, both), 12.0, Stroke::new(1.5, ink));
        }
        ring(ui, rect.shrink(2.0), CornerRadius::same(4), state.focus_visible);
    };
    select.show(ui, button, |ui, item, state| {
        option(ui, state, &item.label);
    });
}

fn middle(ui: &Ui, rect: Rect, text: &str, color: Color32, style: TextStyle) {
    let galley = WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Truncate), rect.width(), style.clone());
    let at = pos2(rect.center().x - galley.size().x / 2.0, plain::level(ui, rect, &style, galley.size().y));
    ui.painter().galley_with_override_text_color(at, galley, color);
}

/// Paints the name of a weekday, or the number of a week.
pub fn heading(ui: &mut Ui, heading: &CalendarHeading<'_>) {
    ui.label(RichText::new(&*heading.text).small().color(colors(ui).muted_foreground));
}

/// Paints a day: chosen like the most important button, today with a line below it, struck out when it can't be chosen.
pub fn day(ui: &mut Ui, day: &CalendarDay) {
    let c = colors(ui);
    let ends = day.range_start || day.range_end;
    let (surface, ink) = match day {
        CalendarDay { disabled: true, .. } => (Color32::TRANSPARENT, off(ui, c.foreground, true)),
        _ if day.preview || (day.in_range && !ends) => (mix(c.background, c.foreground, 0.12), c.foreground),
        CalendarDay { selected: true, .. } => (c.primary, c.primary_foreground),
        CalendarDay { unavailable: true, .. } => (Color32::TRANSPARENT, c.muted_foreground),
        CalendarDay { pressed: true, .. } | CalendarDay { hovered: true, .. } => (c.accent, c.accent_foreground),
        CalendarDay { outside: true, .. } => (Color32::TRANSPARENT, c.muted_foreground),
        _ => (Color32::TRANSPARENT, c.foreground),
    };
    let rect = ui.max_rect().shrink(1.0);
    let corner = CornerRadius::same(current(ui.ctx()).radius.saturating_sub(2));
    ui.painter().rect_filled(rect, corner, surface);
    if day.today {
        ui.painter().hline(rect.center().x - 6.0..=rect.center().x + 6.0, rect.bottom() - 3.0, Stroke::new(2.0, ink));
    }
    if day.focus_visible {
        // Inside: the next day is right beside it.
        ui.painter().rect_stroke(rect, corner, Stroke::new(2.0, if surface == c.primary { c.background } else { c.ring }), StrokeKind::Inside);
        ui.painter().rect_stroke(rect, corner, Stroke::new(1.0, c.ring), StrokeKind::Outside);
    }
    let text = RichText::new(day.date.day().to_string()).color(ink);
    ui.label(if day.unavailable { text.strikethrough() } else { text });
}
