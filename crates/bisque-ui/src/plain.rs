//! The plain look: what a component looks like when the app doesn't paint it.
//!
//! Every component is painted by you: `show` hands you its state. If you don't want to, call `ui`, and it
//! looks like the rest of an egui app, in the app's own colours and sizes:
//!
//! ```no_run
//! # egui::__run_test_ui(|ui| {
//! # let mut agree = false;
//! use bisque_ui::{Button, Checkbox};
//! if Button::new("Save").ui(ui).pressed.is_some() { /* save */ }
//! Checkbox::new(&mut agree, "I agree").ui(ui);
//! # });
//! ```
//!
//! Between the two, the functions here paint one part each. Take the ones you like and paint the rest:
//!
//! ```no_run
//! # egui::__run_test_ui(|ui| {
//! use bisque_ui::{plain, Button};
//! Button::new("Save").show(ui, |ui, state| {
//!     plain::button(ui, state, "Save file");
//!     // and something of your own beside it
//! });
//! # });
//! ```
//!
//! The rules it keeps: colours come from [`egui::Visuals`]; the size never depends on the state; the
//! edge of what can be filled in or ticked, and the focus ring, stand out 3 to 1 with egui's own
//! themes (WCAG 1.4.11, 2.4.13); everything to press is at least 24 points high and wide (2.5.8).
//!
//! Nothing moves and nothing fades: a state shows at once. Nothing has a shadow: what floats above the page has an edge.

use bisque_core::toggle::Checked;
use egui::style::WidgetVisuals;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Frame, Galley, Margin, Pos2, Rect, Response, Sense, Stroke, StrokeKind};
use egui::{Align, Layout, TextEdit, TextStyle, Ui, UiBuilder, Vec2, Visuals, WidgetText};
use std::sync::Arc;

use crate::icon::Icon;
use crate::numberfield::{Parts as NumberFieldParts, StepperState};
use crate::textfield::TextFieldButton;
use crate::{ButtonState, CheckboxState, ListOptionState, RadioState, ScrollBar, SelectState, ShowBars, TextFieldParts, ToggleState};

mod colors;
mod dates;
mod lists;
mod parts;
mod tables;
pub use colors::{checkered, color_area, color_slider, color_thumb, color_wheel, swatch};
pub use dates::{calendar, calendar_bar, calendar_popup, calendar_word, date_field, date_parts, date_picker, date_range, day, day_name};
pub use lists::{card, dialog, list, tag, title, toast, tree_row, ComboboxPaint};
pub(crate) use lists::{LIST, ROW};
pub(crate) use parts::{below, measured, place_link, place_menu_button, separator_down};
pub use parts::{disclosure, link, link_color, menu, menu_button, menu_in, menu_item, meter, separator, slider, tab, toggle, tooltip};
pub(crate) use tables::place_bar_item;
pub use tables::{bar_item, code_field, grid_cell, grid_header};

/// The least height of a button, a field and a select. (More if the app's `interact_size` is higher.)
const HEIGHT: f32 = 32.0;
/// The least of anything to press.
const TARGET: f32 = 24.0;
/// The box of a checkbox and of a radio: nearly twice as high as the capital letters beside it.
const BOX: f32 = 18.0;
/// The track of a switch (Radix: 1.75 times as wide as high, or a little more).
const TRACK: Vec2 = Vec2::new(36.0, 20.0);
/// From the edge of a field to its text.
const PAD: f32 = 10.0;
/// The icons in a field, and their lines.
const ICON: f32 = 16.0;
const LINE: f32 = 1.5;
/// Between the glass of a search and its text.
const GLASS: f32 = 6.0;

fn height(ui: &Ui) -> f32 {
    ui.spacing().interact_size.y.max(HEIGHT)
}

fn radius(ui: &Ui) -> CornerRadius {
    ui.visuals().widgets.inactive.corner_radius
}

/// egui's colours for something in this state.
fn look(v: &Visuals, hovered: bool, pressed: bool, off: bool) -> &WidgetVisuals {
    match (off, pressed, hovered) {
        (true, ..) => &v.widgets.inactive,
        (_, true, _) => &v.widgets.active,
        (.., true) => &v.widgets.hovered,
        _ => &v.widgets.inactive,
    }
}

/// `color`, faded for something that can't be used. (egui fades what is in a disabled [`Ui`] by itself.)
pub fn faded(ui: &Ui, off: bool, color: Color32) -> Color32 {
    if off && ui.is_enabled() {
        color.gamma_multiply(ui.visuals().disabled_alpha())
    } else {
        color
    }
}

/// The edge of a field or a box: egui's own is hardly seen.
pub fn edge(v: &Visuals, hovered: bool) -> Color32 {
    v.panel_fill.lerp_to_gamma(v.strong_text_color(), if hovered { 0.7 } else { 0.45 })
}

/// The colour of what is wrong: egui's own red is hard to read in small letters.
pub fn wrong(v: &Visuals) -> Color32 {
    v.error_fg_color.lerp_to_gamma(v.strong_text_color(), 0.25)
}

/// How much two opaque colours stand out from each other, 1 to 21 (WCAG).
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let light = |c: Color32| {
        let [r, g, b, _] = egui::Rgba::from(c).to_array();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The colour of what is on: a box that is ticked, a radio, a switch. Nearly that of the text, so it suits any theme and
/// nothing on the page is louder than its words.
pub fn on(v: &Visuals) -> Color32 {
    v.override_text_color.unwrap_or(v.strong_text_color()).lerp_to_gamma(v.panel_fill, 0.1)
}

/// The colour of a tick or a dot on [`on`]: white, or black if white can't be seen there.
pub fn on_text(v: &Visuals) -> Color32 {
    if contrast(Color32::WHITE, on(v)) >= 4.5 {
        Color32::WHITE
    } else {
        Color32::BLACK
    }
}

/// The colour of what a field says while it is empty.
pub fn placeholder(v: &Visuals) -> Color32 {
    v.override_text_color.unwrap_or(v.widgets.inactive.text_color()).lerp_to_gamma(v.extreme_bg_color, 0.25)
}

/// A capital letter, laid out as the text of a widget is. egui does that otherwise than for the text of an input, which
/// can be a pixel higher or lower.
fn capital(ui: &Ui, style: &TextStyle) -> Arc<Galley> {
    WidgetText::from("H").into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, style.clone())
}

/// How high the line of `letter` is, and where the middle of the letter is in it. A line has room for what goes below it,
/// more in one font than in another, so letters in the middle of the line are not in the middle of a box.
fn middle(letter: &Galley) -> (f32, f32) {
    (letter.size().y, letter.mesh_bounds.center().y)
}

/// How far down text in the middle of its row has to go for its capital letters to be there.
fn lift(letter: &Galley) -> f32 {
    let (line, middle) = middle(letter);
    line / 2.0 - middle
}

/// How many points lower the text of an input has to be than in the middle of its row, for its capital letters to be there.
/// In whole points: egui's margins are.
pub fn input_drop(ui: &Ui) -> i8 {
    let font = TextStyle::Body.resolve(ui.style());
    lift(&ui.fonts_mut(|f| f.layout_no_wrap("H".to_owned(), font, Color32::BLACK))).round() as i8
}

/// The top of text that is `height` high, for its capital letters to be in the middle of `rect`. egui rounds the edges of
/// a box and the place of its text each for itself, which adds up to more than a pixel: so in whole pixels here.
pub fn level(ui: &Ui, rect: Rect, style: &TextStyle, height: f32) -> f32 {
    let (ppp, (line, middle)) = (ui.pixels_per_point(), middle(&capital(ui, style)));
    let center = ((rect.top() * ppp).round() + (rect.bottom() * ppp).round()) / 2.0;
    let more = (height - line).max(0.0) / 2.0;
    (center - (middle + more) * ppp).round() / ppp
}

/// Begins on a whole pixel: the edge of a box and its text are else rounded to different ones.
fn snap(ui: &mut Ui) {
    let (top, pixel) = (ui.cursor().top(), 1.0 / ui.pixels_per_point());
    let next = (top / pixel - 0.01).ceil() * pixel;
    if ui.layout().is_vertical() && next > top {
        ui.add_space(next - top);
    }
}

/// How wide a scroll bar is, always, and the strip at the edge that is kept free for it.
const BAR: f32 = 6.0;
const BAR_ROOM: f32 = 10.0;

/// egui's own scroll bars in the plain look, for the whole app:
/// `ctx.all_styles_mut(|s| s.spacing.scroll = plain::scroll_style(ShowBars::Hover))`. By default egui paints them over the
/// content, and they grow and go black under the pointer. These have a strip of their own beside it, and only get a bit
/// darker. Nothing changes unless the app sets this.
///
/// `bars`: when they show. egui knows two ways: while there is something to scroll ([`ShowBars::Auto`], and
/// [`ShowBars::Always`]), or while the pointer is over the area or it scrolls ([`ShowBars::Hover`], and
/// [`ShowBars::Scroll`]). A [`ScrollArea`](crate::ScrollArea) knows all four.
pub fn scroll_style(bars: ShowBars) -> egui::style::ScrollStyle {
    let at_rest = if bars.is_overlay() { 0.0 } else { 0.55 };
    egui::style::ScrollStyle {
        floating: true,
        bar_width: BAR,
        floating_width: BAR,
        floating_allocated_width: BAR_ROOM,
        bar_outer_margin: (BAR_ROOM - BAR) / 2.0,
        handle_min_length: 24.0,
        // The colour of an icon, as strong as the edge of a field.
        foreground_color: true,
        dormant_handle_opacity: at_rest,
        active_handle_opacity: 0.55,
        interact_handle_opacity: 0.7,
        // No track.
        dormant_background_opacity: 0.0,
        active_background_opacity: 0.0,
        interact_background_opacity: 0.0,
        // The bar says that there is more; fading what is at the edge would make it harder to read.
        fade: egui::style::ScrollFadeStyle { strength: 0.0, ..Default::default() },
        ..egui::style::ScrollStyle::floating()
    }
}

/// A bar of a [`ScrollArea`](crate::ScrollArea): its thumb, as wide whatever the pointer does.
pub fn scroll_bar(ui: &Ui, bar: &ScrollBar) {
    let Some(thumb) = bar.thumb else { return };
    let size = if bar.vertical { vec2(BAR, thumb.height()) } else { vec2(thumb.width(), BAR) };
    let color = edge(ui.visuals(), bar.hovered || bar.dragged);
    ui.painter().rect_filled(Rect::from_center_size(thumb.center(), size), CornerRadius::same(3), color);
}

/// The ring around what has the keyboard focus, with a gap between. It takes no room.
pub fn focus_ring(ui: &Ui, rect: Rect, visible: bool) {
    ring(ui, rect, radius(ui), visible);
}

fn ring(ui: &Ui, rect: Rect, corner: CornerRadius, visible: bool) {
    if visible {
        ui.painter().rect_stroke(rect.expand(2.0), corner + CornerRadius::same(2), Stroke::new(2.0, ui.visuals().selection.stroke.color), StrokeKind::Outside);
    }
}

/// Is this a row that goes on in the next line?
fn wraps(ui: &Ui) -> bool {
    ui.layout().is_horizontal() && ui.layout().main_wrap()
}

/// Goes to the next line of a row that wraps if something `width` wide has no room in this one. What a component lays
/// out is in a place of its own, which has only the rest of the line.
pub fn next_line(ui: &mut Ui, width: f32) {
    if wraps(ui) && ui.available_size_before_wrap().x + 0.5 < width.min(ui.max_rect().width()) {
        ui.end_row();
    }
}

/// [`next_line`] for a button that says `text`.
pub(crate) fn place_button(ui: &mut Ui, text: &str) {
    let width = text_width(ui, text, TextStyle::Button) + 2.0 * button_pad(ui).x;
    next_line(ui, width);
}

/// [`next_line`] for a checkbox or, with a `track`, a switch.
pub(crate) fn place_beside(ui: &mut Ui, track: bool, text: &str) {
    let width = if track { TRACK.x } else { BOX } + gap(ui) + text_width(ui, text, TextStyle::Body);
    next_line(ui, width);
}

/// Is there room for a radio with each of `texts` side by side, `space` apart?
pub(crate) fn radios_fit<'t>(ui: &Ui, texts: impl Iterator<Item = &'t str>, space: f32) -> bool {
    in_a_row(ui, texts.map(|t| BOX + gap(ui) + text_width(ui, t, TextStyle::Body)), space)
}

/// The same for buttons.
pub(crate) fn buttons_fit<'t>(ui: &Ui, texts: impl Iterator<Item = &'t str>) -> bool {
    let pad = 2.0 * button_pad(ui).x;
    in_a_row(ui, texts.map(|t| (text_width(ui, t, TextStyle::Button) + pad).max(TARGET)), ui.spacing().item_spacing.x)
}

fn in_a_row(ui: &Ui, widths: impl Iterator<Item = f32>, space: f32) -> bool {
    widths.map(|w| w + space).sum::<f32>() - space <= ui.available_width() + 0.5
}

/// How wide `text` is in one line.
pub fn text_width(ui: &Ui, text: &str, style: TextStyle) -> f32 {
    WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, style).size().x
}

fn button_pad(ui: &Ui) -> Vec2 {
    ui.spacing().button_padding.max(vec2(12.0, 4.0))
}

/// Between a box and its text.
fn gap(ui: &Ui) -> f32 {
    ui.spacing().icon_spacing.max(8.0)
}

/// `text` in the width there is, less `beside`.
fn galley(ui: &Ui, text: impl Into<WidgetText>, beside: f32, style: TextStyle) -> Arc<Galley> {
    text.into().into_galley(ui, None, (ui.available_width() - beside).max(0.0), style)
}

/// The frame of a popup: a list, a menu, a popover. An edge sets it off from the page, not a shadow.
pub fn popup(ui: &Ui) -> Frame {
    let v = ui.visuals();
    let line = v.window_fill.lerp_to_gamma(v.strong_text_color(), 0.3);
    Frame::new().fill(v.window_fill).stroke(Stroke::new(1.0, line)).corner_radius(v.menu_corner_radius).inner_margin(Margin::same(4))
}

/// A button that says `text`. While it is busy three dots take the place of the text.
pub fn button(ui: &mut Ui, state: &ButtonState, text: impl Into<WidgetText>) -> Rect {
    let pad = button_pad(ui);
    let galley = galley(ui, text, 2.0 * pad.x, TextStyle::Button);
    let size = (galley.size() + 2.0 * pad).max(vec2(TARGET, height(ui)));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let look = look(ui.visuals(), state.hovered, state.pressed, state.disabled);
    let text = ui.visuals().override_text_color.unwrap_or(look.text_color());
    let (fill, line, text) = (faded(ui, state.disabled, look.weak_bg_fill), look.bg_stroke, faded(ui, state.disabled, text));
    ui.painter().rect(rect, radius(ui), fill, line, StrokeKind::Inside);
    if state.busy {
        Icon::More.paint(ui.painter(), rect, 20.0, Stroke::new(3.0, text));
    } else {
        let left = rect.center().x - galley.size().x / 2.0;
        ui.painter().galley(pos2(left, level(ui, rect, &TextStyle::Button, galley.size().y)), galley, text);
    }
    focus_ring(ui, rect, state.focus_visible);
    rect
}

/// A checkbox: its box, and `text` beside it.
pub fn checkbox(ui: &mut Ui, state: &CheckboxState, text: impl Into<WidgetText>) -> Rect {
    beside(ui, Vec2::splat(BOX), text.into(), state.disabled, |ui, rect| check_box(ui, rect, state))
}

/// A switch: its track, and `text` beside it.
pub fn switch(ui: &mut Ui, state: &ToggleState, text: impl Into<WidgetText>) -> Rect {
    beside(ui, TRACK, text.into(), state.control.disabled, |ui, rect| track(ui, rect, state))
}

/// Only the track of a switch with its thumb, and the focus ring around it.
pub fn track(ui: &Ui, rect: Rect, state: &ToggleState) {
    let (v, c) = (ui.visuals(), state.control);
    let round = CornerRadius::same((rect.height() / 2.0) as u8);
    // The place of the thumb says it too, not only the colour.
    let fill = if state.on { on(v) } else { edge(v, c.hovered || c.pressed) };
    let thumb = if contrast(Color32::WHITE, fill) >= 3.0 { Color32::WHITE } else { Color32::BLACK };
    let end = state.on != crate::locale(ui.ctx()).is_rtl();
    let r = rect.height() / 2.0;
    let x = if end { rect.right() - r } else { rect.left() + r };
    ui.painter().rect_filled(rect, round, faded(ui, c.disabled, fill));
    ui.painter().circle_filled(pos2(x, rect.center().y), r - 2.0, thumb);
    ring(ui, rect, round, c.focus_visible);
}

/// A radio: its circle, and `text` beside it.
pub fn radio(ui: &mut Ui, state: &RadioState, text: impl Into<WidgetText>) -> Rect {
    beside(ui, Vec2::splat(BOX), text.into(), state.control.disabled, |ui, rect| circle(ui, rect, state))
}

/// Only the circle of a radio with its dot, and the focus ring around it.
pub fn circle(ui: &Ui, rect: Rect, state: &RadioState) {
    let (v, c, r) = (ui.visuals(), state.control, rect.height() / 2.0);
    let (fill, line) = match (state.checked, state.invalid) {
        (true, true) => (on(v), wrong(v)),
        (true, false) => (on(v), on(v)),
        (false, true) => (v.extreme_bg_color, wrong(v)),
        (false, false) => (v.extreme_bg_color, edge(v, c.hovered || c.pressed)),
    };
    let p = ui.painter();
    p.circle(rect.center(), r - 0.5, faded(ui, c.disabled, fill), Stroke::new(1.0, faded(ui, c.disabled, line)));
    if state.checked {
        p.circle_filled(rect.center(), r * 0.4, faded(ui, c.disabled, on_text(v)));
    }
    ring(ui, rect, CornerRadius::same(r as u8), c.focus_visible);
}

/// Something `size` large to press with `text` beside it, at the start of the row.
fn beside(ui: &mut Ui, size: Vec2, text: WidgetText, off: bool, paint: impl FnOnce(&Ui, Rect)) -> Rect {
    let gap = gap(ui);
    let galley = galley(ui, text, size.x + gap, TextStyle::Body);
    let more = if galley.is_empty() { 0.0 } else { gap + galley.size().x };
    let whole = vec2(size.x + more, galley.size().y).max(Vec2::splat(TARGET));
    let (rect, _) = ui.allocate_exact_size(whole, Sense::hover());
    // Beside the first line, if there are several.
    let top = rect.center().y - galley.size().y / 2.0;
    let line = ui.text_style_height(&TextStyle::Body).min(galley.size().y);
    let middle = if galley.is_empty() { rect.center().y } else { top + line / 2.0 };
    let (at, left) = if crate::locale(ui.ctx()).is_rtl() {
        (rect.right() - size.x / 2.0, rect.right() - size.x - gap - galley.size().x)
    } else {
        (rect.left() + size.x / 2.0, rect.left() + size.x + gap)
    };
    let place = Rect::from_center_size(pos2(at, middle), size);
    paint(ui, place);
    let color = faded(ui, off, ui.visuals().text_color());
    ui.painter().galley(pos2(left, level(ui, place, &TextStyle::Body, 0.0)), galley, color);
    rect
}

/// Only the box of a checkbox, with its tick or its line, and the focus ring around it.
pub fn check_box(ui: &Ui, rect: Rect, state: &CheckboxState) {
    let v = ui.visuals();
    let ticked = state.checked != Checked::False;
    let fill = if ticked { on(v) } else { v.extreme_bg_color };
    let line = match (state.invalid, ticked) {
        (true, _) => wrong(v),
        (_, true) => on(v),
        _ => edge(v, state.hovered || state.pressed),
    };
    let corner = CornerRadius::same(radius(ui).nw.min(3));
    ui.painter().rect(rect, corner, faded(ui, state.disabled, fill), Stroke::new(1.0, faded(ui, state.disabled, line)), StrokeKind::Inside);
    let ink = Stroke::new(1.5, faded(ui, state.disabled, on_text(v)));
    match state.checked {
        Checked::True => Icon::Check.paint(ui.painter(), rect, 14.0, ink),
        Checked::Mixed => Icon::Minus.paint(ui.painter(), rect, 14.0, ink),
        Checked::False => {}
    }
    ring(ui, rect, corner, state.focus_visible);
}

/// The box of a field or a select, which was laid out in `rect`. With the focus its edge has the colour of the ring.
fn field_edge(ui: &Ui, rect: Rect, off: bool, invalid: bool, focus: bool) {
    let v = ui.visuals();
    let (width, color) = match (invalid, focus) {
        (true, _) => (1.0, wrong(v)),
        (_, true) => (2.0, v.selection.stroke.color),
        _ => (1.0, edge(v, !off && ui.rect_contains_pointer(rect))),
    };
    ui.painter().rect_stroke(rect, radius(ui), Stroke::new(width, faded(ui, off, color)), StrokeKind::Inside);
    // What is wrong stays red.
    focus_ring(ui, rect, invalid && focus);
}

/// The input of a text field in a box `width` wide, with the button to empty a search or to show a password.
pub fn text_field(ui: &mut Ui, field: &mut TextFieldParts<'_>, width: f32) -> Rect {
    let state = field.state(ui);
    let beside = match field.button() {
        TextFieldButton::None => 0.0,
        TextFieldButton::Clear => TARGET + ICON + GLASS,
        TextFieldButton::Reveal => TARGET,
    };
    let inner = (width - 2.0 * PAD - beside).max(TARGET);
    let (above, down) = (((height(ui) - TARGET) / 2.0) as i8, input_drop(ui));
    let margin = Margin { left: PAD as i8, right: PAD as i8, top: above + down, bottom: above - down };
    let frame = Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(radius(ui)).inner_margin(margin);
    let shown = frame.show(ui, |ui| {
        // The row is as high as its button, so that the text is in the middle of it.
        ui.spacing_mut().interact_size.y = TARGET;
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.visuals_mut().weak_text_color = Some(placeholder(ui.visuals()));
        ui.horizontal(|ui| {
            if field.button() == TextFieldButton::Clear {
                let (place, _) = ui.allocate_exact_size(vec2(ICON, TARGET), Sense::hover());
                Icon::Search.paint(ui.painter(), place, ICON, sign(ui, false, state.disabled));
                ui.add_space(GLASS);
            }
            field.input(ui, inner);
            let place = |ui: &mut Ui| ui.allocate_exact_size(Vec2::splat(TARGET), Sense::hover()).0;
            match field.button() {
                TextFieldButton::Clear => field.clear(ui, |ui, b| {
                    let rect = place(ui);
                    if !state.empty {
                        Icon::Close.paint(ui.painter(), rect, ICON, sign(ui, b.hovered, false));
                    }
                }),
                TextFieldButton::Reveal => {
                    field.reveal(ui, |ui, b| {
                        let rect = place(ui);
                        // As the text is now: it can be read, or it can't.
                        let icon = if state.revealed { Icon::Eye } else { Icon::EyeOff };
                        icon.paint(ui.painter(), rect, ICON, sign(ui, b.hovered, b.disabled));
                        ring(ui, rect.shrink(4.0), CornerRadius::same(2), b.focus_visible);
                    });
                }
                TextFieldButton::None => {}
            }
        });
    });
    field.press_around(&shown.response);
    let rect = shown.response.rect;
    field_edge(ui, rect, state.disabled, state.invalid, state.focused);
    rect
}

/// A number field in a box `width` wide: the number, and at its end the buttons for less and more.
pub fn number_field(ui: &mut Ui, field: &mut NumberFieldParts<'_>, width: f32) -> Rect {
    const END: f32 = 4.0;
    let state = field.state(ui);
    let inner = (width - PAD - END - 2.0 * TARGET).max(TARGET);
    let (above, down) = (((height(ui) - TARGET) / 2.0) as i8, input_drop(ui));
    let (left, right) = if crate::locale(ui.ctx()).is_rtl() { (END, PAD) } else { (PAD, END) };
    let margin = Margin { left: left as i8, right: right as i8, top: above, bottom: above };
    let frame = Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(radius(ui)).inner_margin(margin);
    let shown = frame.show(ui, |ui| {
        ui.spacing_mut().interact_size.y = TARGET;
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.horizontal(|ui| {
            // Only the number goes down for its digits to be in the middle, not the buttons.
            let (place, _) = ui.allocate_exact_size(vec2(inner, TARGET), Sense::hover());
            let row = Layout::left_to_right(Align::Center);
            field.input(&mut ui.new_child(UiBuilder::new().max_rect(place.translate(vec2(0.0, f32::from(down)))).layout(row)), inner);
            let look = |ui: &mut Ui, b: &StepperState, icon: Icon| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(TARGET), Sense::hover());
                if b.hovered || b.pressed {
                    let fill = self::look(ui.visuals(), b.hovered, b.pressed, false).weak_bg_fill;
                    ui.painter().rect_filled(rect, CornerRadius::same(4), fill);
                }
                icon.paint(ui.painter(), rect, ICON, sign(ui, b.hovered, b.disabled));
            };
            field.decrement(ui, |ui, b| look(ui, b, Icon::Minus));
            field.increment(ui, |ui, b| look(ui, b, Icon::Plus));
        });
    });
    let rect = shown.response.rect;
    field_edge(ui, rect, state.disabled, false, state.focused);
    rect
}

/// The line of an icon in a field: more of it under the pointer.
fn sign(ui: &Ui, hovered: bool, off: bool) -> Stroke {
    Stroke::new(LINE, faded(ui, off, edge(ui.visuals(), hovered)))
}

/// The button of a select, `width` wide: what is chosen, cut short if it is long, and an arrow.
pub fn select(ui: &mut Ui, state: &SelectState, width: f32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(width.max(HEIGHT + 2.0 * PAD), height(ui)), Sense::hover());
    let v = ui.visuals();
    ui.painter().rect_filled(rect, radius(ui), faded(ui, state.disabled, v.extreme_bg_color));
    let color = if state.placeholder { placeholder(v) } else { v.override_text_color.unwrap_or(v.widgets.inactive.text_color()) };
    let color = faded(ui, state.disabled, color);
    let inside = rect.shrink2(vec2(PAD, 0.0));
    row_text(ui, inside, &state.text, color, ICON + 8.0);
    Icon::ChevronDown.paint(ui.painter(), at_end(ui, inside), ICON, sign(ui, state.hovered || state.open, state.disabled));
    field_edge(ui, rect, state.disabled, state.invalid, state.focus_visible);
    rect
}

/// The place of an icon at the end of a row.
fn at_end(ui: &Ui, row: Rect) -> Rect {
    let size = vec2(ICON, row.height());
    if crate::locale(ui.ctx()).is_rtl() {
        Rect::from_min_size(row.min, size)
    } else {
        Rect::from_min_size(row.right_top() - vec2(ICON, 0.0), size)
    }
}

/// One line of `text` from the start of `rect`, cut short so that `beside` points at its end stay free.
fn row_text(ui: &Ui, rect: Rect, text: &str, color: Color32, beside: f32) {
    let room = (rect.width() - beside).max(0.0);
    let galley = WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Truncate), room, TextStyle::Body);
    let align = if crate::locale(ui.ctx()).is_rtl() { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER };
    // Also where the theme has one colour for all text.
    let left = align.align_size_within_rect(galley.size(), rect).left();
    let at = pos2(left, level(ui, rect, &TextStyle::Body, galley.size().y));
    ui.painter().galley_with_override_text_color(at, galley, color);
}

/// An option of a list: `text`, and a tick if it is chosen. It is as wide as the list and `height` high.
pub fn option(ui: &mut Ui, state: &ListOptionState, text: &str, height: f32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    option_in(ui, rect, state, text, 0.0);
    rect
}

/// [`option`] in `rect`, with the text `before` further in. The colour of the text.
fn option_in(ui: &Ui, rect: Rect, state: &ListOptionState, text: &str, before: f32) -> Color32 {
    let v = ui.visuals();
    // The tick says what is chosen, the surface where one is.
    let look = match state {
        ListOptionState { disabled: true, .. } => None,
        ListOptionState { pressed: true, .. } => Some(&v.widgets.active),
        ListOptionState { hovered: true, .. } | ListOptionState { active: true, .. } => Some(&v.widgets.hovered),
        _ => None,
    };
    let color = v.override_text_color.unwrap_or(look.unwrap_or(&v.widgets.inactive).text_color());
    let color = faded(ui, state.disabled, color);
    let corner = CornerRadius::same(v.menu_corner_radius.nw.saturating_sub(3));
    if let Some(look) = look {
        ui.painter().rect_filled(rect, corner, look.weak_bg_fill);
    }
    let row = rect.shrink2(vec2(PAD - 2.0, 0.0));
    row_text(ui, parts::after_start(ui, row, before), text, color, ICON + 8.0);
    if state.selected {
        Icon::Check.paint(ui.painter(), at_end(ui, row), ICON, Stroke::new(1.75, color));
    }
    if state.focus_visible {
        // Inside: the next row would cover it.
        ui.painter().rect_stroke(rect, corner, Stroke::new(2.0, v.selection.stroke.color), StrokeKind::Inside);
    }
    color
}

/// How wide a popup has to be for [`option`] to show every one of `texts` whole: `Select::width(plain::list_width(…))`,
/// for a list behind a button that is narrower than its options. It measures all of them: not for thousands.
pub fn list_width<'t>(ui: &Ui, texts: impl IntoIterator<Item = &'t str>) -> f32 {
    let width = |text: &str| WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, TextStyle::Body).size().x;
    let widest = texts.into_iter().map(width).fold(0.0, f32::max);
    let around = popup(ui).total_margin().sum().x + ui.spacing().scroll.allocated_width();
    (widest + ICON + 8.0 + 2.0 * (PAD - 2.0) + around).ceil()
}

/// The search field above the options of a select: `Select::search(plain::search)`.
pub fn search(ui: &mut Ui, edit: TextEdit<'_>) -> Response {
    let (glass, rtl) = (ICON + GLASS, crate::locale(ui.ctx()).is_rtl());
    let side = |more: bool| (PAD - 2.0 + if more { glass } else { 0.0 }) as i8;
    let down = input_drop(ui);
    let margin = Margin { left: side(!rtl), right: side(rtl), top: 6 + down, bottom: 6 - down };
    let frame = Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(radius(ui)).inner_margin(margin);
    let field = ui.add(edit.align(Align2::LEFT_CENTER).frame(frame));
    let start = if rtl { field.rect.right_center() } else { field.rect.left_center() };
    let from = (PAD - 2.0 + ICON / 2.0) * if rtl { -1.0 } else { 1.0 };
    Icon::Search.paint(ui.painter(), Rect::from_center_size(start + vec2(from, 0.0), Vec2::splat(ICON)), ICON, sign(ui, false, false));
    field_edge(ui, field.rect, false, false, field.has_focus());
    ui.add_space(4.0);
    field
}

/// How wide a field is when the app doesn't say: the app's `text_edit_width`, or what there is.
pub(crate) fn field_width(ui: &mut Ui) -> f32 {
    let row = if wraps(ui) { ui.max_rect().width() } else { ui.available_width() };
    let width = ui.spacing().text_edit_width.min(row).max(HEIGHT + 2.0 * PAD);
    next_line(ui, width);
    width
}

/// A field with its `label` above it and what it `says` below, both only painted: screen readers have them from the
/// field itself.
pub(crate) fn labelled<R>(ui: &mut Ui, label: &str, says: &str, invalid: bool, width: f32, field: impl FnOnce(&mut Ui) -> R) -> R {
    checked(ui, label, width, |ui| (field(ui), says.to_owned(), invalid))
}

/// [`labelled`] for a field that says itself what is wrong with it: what it says, and whether that is an error.
pub(crate) fn checked<R>(ui: &mut Ui, label: &str, width: f32, field: impl FnOnce(&mut Ui) -> (R, String, bool)) -> R {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        snap(ui);
        line(ui, label, TextStyle::Body, ui.visuals().text_color(), width, None);
        let (out, says, invalid) = field(ui);
        let color = if invalid { wrong(ui.visuals()) } else { ui.visuals().text_color() };
        // Not only by its colour.
        let icon = invalid.then_some(Icon::Alert);
        line(ui, &says, TextStyle::Small, color, width, icon);
        out
    })
    .inner
}

fn line(ui: &mut Ui, text: &str, style: TextStyle, color: Color32, width: f32, icon: Option<Icon>) {
    if text.is_empty() {
        return;
    }
    let (size, first, down) = (14.0, ui.text_style_height(&style), lift(&capital(ui, &style)));
    let room = if icon.is_some() { size + 5.0 } else { 0.0 };
    let galley = WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Wrap), width - room, style);
    let (rect, _) = ui.allocate_exact_size(vec2(width, (galley.size().y * ui.pixels_per_point()).ceil() / ui.pixels_per_point()), Sense::hover());
    let (left, at) = if crate::locale(ui.ctx()).is_rtl() {
        (rect.right() - room - galley.size().x, rect.right() - size / 2.0)
    } else {
        (rect.left() + room, rect.left() + size / 2.0)
    };
    if let Some(icon) = icon {
        let place = Rect::from_center_size(pos2(at, rect.top() + first / 2.0 - down), Vec2::splat(size));
        icon.paint(ui.painter(), place, size, Stroke::new(1.25, color));
    }
    ui.painter().galley_with_override_text_color(Pos2::new(left, rect.top()), galley, color);
}
