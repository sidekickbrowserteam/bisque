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

use bisque_core::toggle::Checked;
use egui::epaint::CubicBezierShape;
use egui::style::WidgetVisuals;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Frame, Galley, Margin, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind};
use egui::{TextEdit, TextStyle, Ui, Vec2, Visuals, WidgetText};
use std::sync::Arc;

use crate::textfield::Side;
use crate::{ButtonState, CheckboxState, ListOptionState, SelectState, TextFieldParts};

/// The least height of a button, a field and a select. (More if the app's `interact_size` is higher.)
const HEIGHT: f32 = 28.0;
/// The least of anything to press.
const TARGET: f32 = 24.0;
/// The box of a checkbox.
const BOX: f32 = 16.0;
/// From the edge of a field to its text.
const PAD: f32 = 8.0;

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
fn faded(ui: &Ui, off: bool, color: Color32) -> Color32 {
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

/// The colour of text and of a tick on `selection.bg_fill`: the theme's, or white or black if that can't be read.
pub fn on_chosen(v: &Visuals) -> Color32 {
    let (own, fill) = (v.selection.stroke.color, v.selection.bg_fill);
    if contrast(own, fill) >= 4.5 {
        own
    } else if contrast(Color32::WHITE, fill) >= 4.5 {
        Color32::WHITE
    } else {
        Color32::BLACK
    }
}

/// The colour of what a field says while it is empty.
pub fn placeholder(v: &Visuals) -> Color32 {
    v.override_text_color.unwrap_or(v.widgets.inactive.text_color()).lerp_to_gamma(v.extreme_bg_color, 0.25)
}

/// The ring around what has the keyboard focus. It takes no room.
pub fn focus_ring(ui: &Ui, rect: Rect, visible: bool) {
    if visible {
        let color = ui.visuals().selection.stroke.color;
        ui.painter().rect_stroke(rect.expand(1.0), radius(ui), Stroke::new(2.0, color), StrokeKind::Outside);
    }
}

/// The width there is. In a row that wraps it is a whole row: what doesn't fit in the rest goes to the next one.
fn room(ui: &Ui) -> f32 {
    if ui.layout().is_horizontal() && ui.layout().main_wrap() {
        ui.max_rect().width()
    } else {
        ui.available_width()
    }
}

/// `text` in the width there is, less `beside`.
fn galley(ui: &Ui, text: impl Into<WidgetText>, beside: f32, style: TextStyle) -> Arc<Galley> {
    text.into().into_galley(ui, None, (room(ui) - beside).max(0.0), style)
}

/// The frame of a popup: a list, a menu, a popover.
pub fn popup(ui: &Ui) -> Frame {
    let v = ui.visuals();
    Frame::new().fill(v.window_fill).stroke(v.window_stroke).corner_radius(v.menu_corner_radius).inner_margin(Margin::same(4)).shadow(v.popup_shadow)
}

/// A button that says `text`. While it is busy a spinner takes the place of the text.
pub fn button(ui: &mut Ui, state: &ButtonState, text: impl Into<WidgetText>) -> Rect {
    let pad = ui.spacing().button_padding.max(vec2(10.0, 4.0));
    let galley = galley(ui, text, 2.0 * pad.x, TextStyle::Button);
    let size = (galley.size() + 2.0 * pad).max(vec2(TARGET, height(ui)));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let look = look(ui.visuals(), state.hovered, state.pressed, state.disabled);
    let text = ui.visuals().override_text_color.unwrap_or(look.text_color());
    let (fill, line, text) = (faded(ui, state.disabled, look.weak_bg_fill), look.bg_stroke, faded(ui, state.disabled, text));
    ui.painter().rect(rect, radius(ui), fill, line, StrokeKind::Inside);
    if state.busy {
        let side = (rect.height() - 2.0 * pad.y).min(18.0);
        egui::Spinner::new().color(text).paint_at(ui, Rect::from_center_size(rect.center(), Vec2::splat(side)));
    } else {
        ui.painter().galley(Align2::CENTER_CENTER.align_size_within_rect(galley.size(), rect).min, galley, text);
    }
    focus_ring(ui, rect, state.focus_visible);
    rect
}

/// A checkbox: its box, and `text` beside it.
pub fn checkbox(ui: &mut Ui, state: &CheckboxState, text: impl Into<WidgetText>) -> Rect {
    let gap = ui.spacing().icon_spacing.max(6.0);
    let galley = galley(ui, text, BOX + gap, TextStyle::Body);
    let beside = if galley.is_empty() { 0.0 } else { gap + galley.size().x };
    let size = vec2(BOX + beside, galley.size().y).max(Vec2::splat(TARGET));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    // Beside the first line, if there are several.
    let top = rect.center().y - galley.size().y / 2.0;
    let line = ui.text_style_height(&TextStyle::Body).min(galley.size().y);
    let middle = if galley.is_empty() { rect.center().y } else { top + line / 2.0 };
    let (at, text) = if crate::locale(ui.ctx()).is_rtl() {
        (rect.right() - BOX / 2.0, rect.right() - BOX - gap - galley.size().x)
    } else {
        (rect.left() + BOX / 2.0, rect.left() + BOX + gap)
    };
    check_box(ui, Rect::from_center_size(pos2(at, middle), Vec2::splat(BOX)), state);
    let color = faded(ui, state.disabled, ui.visuals().text_color());
    ui.painter().galley(pos2(text, top), galley, color);
    rect
}

/// Only the box of a checkbox, with its tick or its line, and the focus ring around it.
pub fn check_box(ui: &Ui, rect: Rect, state: &CheckboxState) {
    let v = ui.visuals();
    let on = state.checked != Checked::False;
    let fill = if on { v.selection.bg_fill } else { v.extreme_bg_color };
    let line = match (state.invalid, on) {
        (true, _) => wrong(v),
        (_, true) => v.selection.stroke.color,
        _ => edge(v, state.hovered || state.pressed),
    };
    let ink = Stroke::new(2.0, faded(ui, state.disabled, on_chosen(v)));
    let corner = CornerRadius::same(3);
    ui.painter().rect(rect, corner, faded(ui, state.disabled, fill), Stroke::new(1.0, faded(ui, state.disabled, line)), StrokeKind::Inside);
    match state.checked {
        Checked::True => tick(ui, rect, ink),
        Checked::Mixed => {
            ui.painter().line_segment([rect.center() - vec2(4.0, 0.0), rect.center() + vec2(4.0, 0.0)], ink);
        }
        Checked::False => {}
    }
    focus_ring(ui, rect, state.focus_visible);
}

fn tick(ui: &Ui, rect: Rect, ink: Stroke) {
    let c = rect.center();
    ui.painter().line(vec![c + vec2(-4.0, 0.0), c + vec2(-1.0, 3.0), c + vec2(4.0, -3.5)], ink);
}

/// The box of a field or a select, which was laid out in `rect`.
fn field_edge(ui: &Ui, rect: Rect, off: bool, invalid: bool, ring: bool) {
    let v = ui.visuals();
    let color = if invalid { wrong(v) } else { edge(v, !off && ui.rect_contains_pointer(rect)) };
    ui.painter().rect_stroke(rect, radius(ui), Stroke::new(1.0, faded(ui, off, color)), StrokeKind::Inside);
    focus_ring(ui, rect, ring);
}

/// The input of a text field in a box `width` wide, with the button to empty a search or to show a password.
pub fn text_field(ui: &mut Ui, field: &mut TextFieldParts<'_>, width: f32) -> Rect {
    let state = field.state(ui);
    let beside = if field.side() == Side::None { 0.0 } else { TARGET };
    let inner = (width - 2.0 * PAD - beside).max(TARGET);
    let margin = Margin::symmetric(PAD as i8, ((height(ui) - TARGET) / 2.0) as i8);
    let frame = Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(radius(ui)).inner_margin(margin);
    let shown = frame.show(ui, |ui| {
        // The row is as high as its button, so that the text is in the middle of it.
        ui.spacing_mut().interact_size.y = TARGET;
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.visuals_mut().weak_text_color = Some(placeholder(ui.visuals()));
        ui.horizontal(|ui| {
            field.input(ui, inner);
            let place = |ui: &mut Ui| ui.allocate_exact_size(Vec2::splat(TARGET), Sense::hover()).0;
            match field.side() {
                Side::Clear => field.clear(ui, |ui, b| {
                    let rect = place(ui);
                    if !state.empty {
                        cross(ui, rect, b);
                    }
                }),
                Side::Reveal => {
                    field.reveal(ui, |ui, b| {
                        let rect = place(ui);
                        eye(ui, rect, b, state.revealed);
                    });
                }
                Side::None => {}
            }
        });
    });
    field.press_around(&shown.response);
    let rect = shown.response.rect;
    field_edge(ui, rect, state.disabled, state.invalid, state.focused);
    rect
}

/// The colour of a small sign in a field: more of it under the pointer.
fn sign(ui: &Ui, hovered: bool, off: bool) -> Stroke {
    Stroke::new(1.5, faded(ui, off, edge(ui.visuals(), hovered)))
}

fn cross(ui: &Ui, rect: Rect, state: &ButtonState) {
    let line = sign(ui, state.hovered, false);
    for d in [vec2(4.0, 4.0), vec2(4.0, -4.0)] {
        ui.painter().line_segment([rect.center() - d, rect.center() + d], line);
    }
}

/// An eye, crossed out while the password is hidden.
fn eye(ui: &Ui, rect: Rect, state: &ButtonState, open: bool) {
    let (c, line) = (rect.center(), sign(ui, state.hovered, state.disabled));
    let lid = |by: f32| CubicBezierShape {
        points: [c - vec2(7.0, 0.0), c + vec2(-3.5, by), c + vec2(3.5, by), c + vec2(7.0, 0.0)],
        closed: false,
        fill: Color32::TRANSPARENT,
        stroke: line.into(),
    };
    ui.painter().extend([Shape::from(lid(-6.0)), lid(6.0).into(), Shape::circle_stroke(c, 2.0, line)]);
    if !open {
        ui.painter().line_segment([c + vec2(-5.5, 5.5), c + vec2(5.5, -5.5)], line);
    }
    focus_ring(ui, rect.shrink(3.0), state.focus_visible);
}

/// The button of a select, `width` wide: what is chosen, cut short if it is long, and an arrow.
pub fn select(ui: &mut Ui, state: &SelectState, width: f32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(width.max(HEIGHT + 2.0 * PAD), height(ui)), Sense::hover());
    let v = ui.visuals();
    ui.painter().rect_filled(rect, radius(ui), faded(ui, state.disabled, v.extreme_bg_color));
    let color = if state.placeholder { placeholder(v) } else { v.override_text_color.unwrap_or(v.widgets.inactive.text_color()) };
    let color = faded(ui, state.disabled, color);
    row_text(ui, rect.shrink2(vec2(PAD, 0.0)), &state.text, color, 20.0);
    let rtl = crate::locale(ui.ctx()).is_rtl();
    let c = if rtl { rect.left_center() + vec2(14.0, 0.0) } else { rect.right_center() - vec2(14.0, 0.0) };
    ui.painter().line(vec![c + vec2(-4.0, -2.0), c + vec2(0.0, 2.0), c + vec2(4.0, -2.0)], sign(ui, state.hovered || state.open, state.disabled));
    field_edge(ui, rect, state.disabled, state.invalid, state.focus_visible);
    rect
}

/// One line of `text` from the start of `rect`, cut short so that `beside` points at its end stay free.
fn row_text(ui: &Ui, rect: Rect, text: &str, color: Color32, beside: f32) {
    let room = (rect.width() - beside).max(0.0);
    let galley = WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Truncate), room, TextStyle::Body);
    let align = if crate::locale(ui.ctx()).is_rtl() { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER };
    // Also where the theme has one colour for all text.
    ui.painter().galley_with_override_text_color(align.align_size_within_rect(galley.size(), rect).min, galley, color);
}

/// An option of a list: `text`, and a tick if it is chosen. It is as wide as the list and `height` high.
pub fn option(ui: &mut Ui, state: &ListOptionState, text: &str, height: f32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let v = ui.visuals();
    let (fill, color) = match state {
        ListOptionState { selected: true, .. } => (v.selection.bg_fill, on_chosen(v)),
        ListOptionState { disabled: true, .. } => (Color32::TRANSPARENT, v.text_color()),
        ListOptionState { pressed: true, .. } => (v.widgets.active.weak_bg_fill, v.widgets.active.text_color()),
        ListOptionState { hovered: true, .. } | ListOptionState { active: true, .. } => (v.widgets.hovered.weak_bg_fill, v.widgets.hovered.text_color()),
        _ => (Color32::TRANSPARENT, v.widgets.inactive.text_color()),
    };
    let color = faded(ui, state.disabled, color);
    let corner = CornerRadius::same(3);
    ui.painter().rect_filled(rect, corner, faded(ui, state.disabled, fill));
    row_text(ui, rect.shrink2(vec2(PAD, 0.0)), text, color, 20.0);
    if state.selected {
        let x = if crate::locale(ui.ctx()).is_rtl() { rect.left() + 14.0 } else { rect.right() - 14.0 };
        tick(ui, Rect::from_center_size(pos2(x, rect.center().y), Vec2::splat(BOX)), Stroke::new(2.0, color));
    }
    if state.focus_visible {
        // Inside: the next row would cover it.
        ui.painter().rect_stroke(rect, corner, Stroke::new(2.0, v.selection.stroke.color), StrokeKind::Inside);
    }
    rect
}

/// The search field above the options of a select: `Select::search(plain::search)`.
pub fn search(ui: &mut Ui, edit: TextEdit<'_>) -> Response {
    let margin = Margin::symmetric(PAD as i8, 5);
    let frame = Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(radius(ui)).inner_margin(margin);
    let field = ui.add(edit.vertical_align(egui::Align::Center).frame(frame));
    // Inside: the popup ends right beside it.
    let (width, color) = if field.has_focus() { (2.0, ui.visuals().selection.stroke.color) } else { (1.0, edge(ui.visuals(), field.hovered())) };
    ui.painter().rect_stroke(field.rect, radius(ui), Stroke::new(width, color), StrokeKind::Inside);
    ui.add_space(4.0);
    field
}

/// How wide a field is when the app doesn't say: the app's `text_edit_width`, or what there is.
pub(crate) fn field_width(ui: &Ui) -> f32 {
    ui.spacing().text_edit_width.min(room(ui)).max(HEIGHT + 2.0 * PAD)
}

/// A field with its `label` above it and what it `says` below, both only painted: screen readers have them from the
/// field itself.
pub(crate) fn labelled<R>(ui: &mut Ui, label: &str, says: &str, invalid: bool, width: f32, field: impl FnOnce(&mut Ui) -> R) -> R {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        line(ui, label, TextStyle::Body, ui.visuals().text_color(), width);
        let out = field(ui);
        let color = if invalid { wrong(ui.visuals()) } else { ui.visuals().text_color() };
        line(ui, says, TextStyle::Small, color, width);
        out
    })
    .inner
}

fn line(ui: &mut Ui, text: &str, style: TextStyle, color: Color32, width: f32) {
    if text.is_empty() {
        return;
    }
    let galley = WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Wrap), width, style);
    let (rect, _) = ui.allocate_exact_size(vec2(width, galley.size().y), Sense::hover());
    let left = if crate::locale(ui.ctx()).is_rtl() { rect.right() - galley.size().x } else { rect.left() };
    ui.painter().galley_with_override_text_color(Pos2::new(left, rect.top()), galley, color);
}
