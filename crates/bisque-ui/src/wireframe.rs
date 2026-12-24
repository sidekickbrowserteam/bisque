//! A bare outline look for demos, tests and debugging: just enough paint to see the parts and
//! their states, taken from egui's current visuals. Real looks come from your app (or, later, Gesso).

use bisque_core::Item;
use egui::{Align2, Color32, CornerRadius, FontId, Rect, Stroke, StrokeKind, Ui};

use crate::combobox::{ComboboxLook, InputState, OptionState, TriggerState};

/// The wireframe look.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wireframe;

const RADIUS: CornerRadius = CornerRadius::same(3);

/// A frame stroke for a control in the given states.
pub fn stroke(ui: &Ui, hovered: bool, focused: bool, focus_visible: bool, disabled: bool) -> Stroke {
    let v = ui.visuals();
    if focus_visible {
        Stroke::new(2.0, v.selection.stroke.color)
    } else if disabled {
        v.widgets.noninteractive.bg_stroke
    } else if focused {
        v.widgets.active.bg_stroke
    } else if hovered {
        v.widgets.hovered.bg_stroke
    } else {
        v.widgets.inactive.bg_stroke
    }
}

/// A fill for a pressable control.
pub fn fill(ui: &Ui, hovered: bool, pressed: bool, disabled: bool) -> Color32 {
    let v = ui.visuals();
    if disabled {
        v.widgets.noninteractive.weak_bg_fill
    } else if pressed {
        v.widgets.active.weak_bg_fill
    } else if hovered {
        v.widgets.hovered.weak_bg_fill
    } else {
        v.widgets.inactive.weak_bg_fill
    }
}

/// Points a distance in from where a line of `rect` starts and ends, and how text starts there.
fn ends(ui: &Ui, rect: Rect) -> (impl Fn(f32) -> egui::Pos2, impl Fn(f32) -> egui::Pos2, Align2) {
    let rtl = crate::locale(ui.ctx()).is_rtl();
    let (left, right) = (move |d: f32| rect.left_center() + egui::vec2(d, 0.0), move |d: f32| rect.right_center() - egui::vec2(d, 0.0));
    let side = move |d: f32, at_right: bool| if at_right { right(d) } else { left(d) };
    (move |d| side(d, rtl), move |d| side(d, !rtl), if rtl { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER })
}

impl Wireframe {
    /// A scroll bar, for [`crate::ScrollArea::show`].
    pub fn scroll_bar(ui: &Ui, bar: &crate::ScrollBar) {
        let v = ui.visuals();
        ui.painter().rect_filled(bar.rect, CornerRadius::ZERO, v.extreme_bg_color);
        if let Some(thumb) = bar.thumb {
            let look = if bar.dragged {
                &v.widgets.active
            } else if bar.hovered {
                &v.widgets.hovered
            } else {
                &v.widgets.inactive
            };
            ui.painter().rect_filled(thumb.shrink(2.0), RADIUS, look.fg_stroke.color);
        }
    }
}

impl<K> ComboboxLook<K> for Wireframe {
    fn input(&mut self, ui: &Ui, rect: Rect, s: &InputState) {
        let painter = ui.painter();
        painter.rect_filled(rect, RADIUS, ui.visuals().extreme_bg_color);
        let mut line = stroke(ui, s.hovered, s.focused, s.focus_visible, s.disabled);
        if s.invalid {
            line.color = ui.visuals().error_fg_color;
        }
        painter.rect_stroke(rect, RADIUS, line, StrokeKind::Inside);
    }

    fn trigger(&mut self, ui: &Ui, rect: Rect, s: &TriggerState) {
        let painter = ui.painter();
        let color = if s.disabled { ui.visuals().weak_text_color() } else { ui.visuals().text_color() };
        if s.hovered || s.pressed {
            painter.rect_filled(rect.shrink(2.0), RADIUS, fill(ui, s.hovered, s.pressed, s.disabled));
        }
        // A chevron: down when closed, up when open.
        let c = rect.center();
        let (w, h) = (4.0, 2.5);
        let (y0, y1) = if s.open { (c.y + h, c.y - h) } else { (c.y - h, c.y + h) };
        painter.line_segment([egui::pos2(c.x - w, y0), egui::pos2(c.x, y1)], Stroke::new(1.5, color));
        painter.line_segment([egui::pos2(c.x, y1), egui::pos2(c.x + w, y0)], Stroke::new(1.5, color));
    }

    fn popup(&mut self, ui: &Ui, rect: Rect) {
        let v = ui.visuals();
        ui.painter().rect(rect, RADIUS, v.window_fill, v.window_stroke, StrokeKind::Outside);
    }

    fn option_width(&self, ui: &Ui, item: &Item<K>) -> Option<f32> {
        // From the start of the text to after the mark at the end.
        Some(8.0 + crate::combobox::text_width(ui, &item.label, FontId::proportional(14.0)) + 20.0)
    }

    fn option(&mut self, ui: &Ui, rect: Rect, item: &Item<K>, s: &OptionState) {
        let v = ui.visuals();
        let painter = ui.painter();
        if s.highlighted {
            painter.rect_filled(rect.shrink(1.0), RADIUS, v.selection.bg_fill);
        }
        let color = if s.disabled {
            v.weak_text_color()
        } else if s.highlighted {
            v.selection.stroke.color
        } else {
            v.text_color()
        };
        let font = FontId::proportional(14.0);
        let (start, end, align) = ends(ui, rect);
        painter.text(start(8.0), align, &item.label, font, color);
        if s.selected {
            painter.circle_filled(end(12.0), 3.0, color);
        }
    }

    fn empty(&mut self, ui: &Ui, rect: Rect, text: &str) {
        let color = ui.visuals().weak_text_color();
        let (start, _, align) = ends(ui, rect);
        ui.painter().text(start(8.0), align, text, FontId::proportional(14.0), color);
    }
}
