//! Short messages in a corner: `toasts(&ctx, &mut self.toasts)`, every frame.

use super::button::{face, face_width, ring, Size, Variant};
use super::select::{popup, start};
use super::theme::colors;
use bisque_ui::icon::Icon;
use bisque_ui::{plain, Priority, ToastParts, Toasts};
use egui::{pos2, vec2, Align2, Context, CornerRadius, Margin, Sense, Stroke, TextStyle, TextWrapMode, Ui, Vec2, WidgetText};

const CLOSE: f32 = 24.0;

/// Shows `toasts` at the bottom right. The keys of those that were closed.
pub fn toasts<T>(ctx: &Context, toasts: &mut Toasts<T>) -> Vec<u64> {
    toasts.show(ctx, Align2::RIGHT_BOTTOM, Vec2::splat(-16.0), paint)
}

/// Paints a toast, for `Toasts::show` in another corner: a sign before it if it is urgent, and a cross that closes it.
pub fn paint<T>(ui: &mut Ui, parts: &mut ToastParts<'_, T>) {
    with_action(ui, parts, "");
}

/// [`paint`] with a button called `action`, as "Undo", before the cross. True when it is pressed, which closes the toast too.
pub fn with_action<T>(ui: &mut Ui, parts: &mut ToastParts<'_, T>, action: &str) -> bool {
    let look = Variant::Outline.size(Size::Small);
    let more = if action.is_empty() { 0.0 } else { face_width(ui, action, Size::Small, false) + ui.spacing().item_spacing.x };
    let mut pressed = false;
    let c = colors(ui);
    let urgent = parts.priority == Priority::High;
    let (ink, sign) = if urgent { (c.destructive, 24.0) } else { (c.popover_foreground, 0.0) };
    let words = WidgetText::from(parts.text);
    popup(ui).inner_margin(Margin { left: 14, right: 10, top: 10, bottom: 10 }).show(ui, |ui| {
        let galley = words.into_galley(ui, Some(TextWrapMode::Wrap), 280.0 - sign - more, TextStyle::Body);
        ui.horizontal(|ui| {
            let size = vec2(galley.size().x + sign, galley.size().y.max(CLOSE));
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            if urgent {
                Icon::Alert.paint(ui.painter(), start(ui, rect), 16.0, Stroke::new(1.5, ink));
            }
            let rtl = bisque_ui::locale(ui.ctx()).is_rtl();
            let left = if rtl { rect.right() - sign - galley.size().x } else { rect.left() + sign };
            let top = plain::level(ui, rect, &TextStyle::Body, galley.size().y);
            ui.painter().galley_with_override_text_color(pos2(left, top), galley, ink);
            if !action.is_empty() {
                pressed = parts.action(ui, action, |ui, state| face(ui, state, action.into(), look, None)).pressed.is_some();
            }
            parts.close(ui, |ui, state| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(CLOSE), Sense::hover());
                let ink = if state.hovered { c.popover_foreground } else { c.muted_foreground };
                Icon::Close.paint(ui.painter(), rect, 16.0, Stroke::new(1.5, ink));
                ring(ui, rect.shrink(4.0), CornerRadius::same(4), state.focus_visible);
            });
        });
    });
    pressed
}
