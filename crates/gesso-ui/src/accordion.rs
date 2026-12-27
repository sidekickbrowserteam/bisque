//! What opens below its name: `accordion(ui, Accordion::new("Questions", &mut open), &items, |ui, key| …)`, or `disclosure` for one.

use super::select::end;
use super::separator::line;
use super::theme::{colors, current, off};
use bisque_ui::icon::Icon;
use bisque_ui::{plain, Accordion, AccordionItems, Disclosure, DisclosureState, Item, PointerType, Trigger};
use egui::{pos2, vec2, CornerRadius, Rect, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2, WidgetText};
use std::fmt::Debug;
use std::hash::Hash;

const ICON: f32 = 16.0;
const GAP: f32 = 12.0;

/// Shows `items` with lines between them, and `panel` below each that is open. The item that was opened or closed, and how.
pub fn accordion<K: Clone + PartialEq + Hash + Debug, R>(
    ui: &mut Ui,
    accordion: Accordion<'_, K>,
    items: &[Item<K>],
    mut panel: impl FnMut(&mut Ui, &K) -> R,
) -> Option<(K, bool, PointerType)> {
    let space = ui.spacing().item_spacing;
    let show = |all: &mut AccordionItems<'_, K>, ui: &mut Ui| {
        for item in items {
            let trigger = all.item(ui, item.key.clone(), item.label.as_str(), item.disabled, |ui, state| {
                paint(ui, state, item.label.as_str());
            });
            trigger.panel(ui, |ui| below(ui, space, |ui| panel(ui, &item.key)));
            line(ui, 1.0);
        }
    };
    let shown = ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        accordion.show(ui, show).1
    });
    shown.inner
}

/// Shows one name, and `panel` below it while it is open.
pub fn disclosure<R>(ui: &mut Ui, disclosure: Disclosure<'_>, panel: impl FnOnce(&mut Ui) -> R) -> (Trigger, Option<R>) {
    let name = disclosure.name().to_owned();
    let space = ui.spacing().item_spacing;
    let shown = ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let trigger = disclosure.trigger(ui, |ui, state| {
            paint(ui, state, name);
        });
        let inner = trigger.panel(ui, |ui| below(ui, space, panel));
        (trigger, inner)
    });
    shown.inner
}

/// Between a name and what opens: a line of text that can be marked is a target too, and mustn't touch the name.
const BELOW: f32 = 6.0;

/// What is open is close below its name, and has the usual `space` between its own parts.
fn below<R>(ui: &mut Ui, space: Vec2, add: impl FnOnce(&mut Ui) -> R) -> R {
    let shown = ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(BELOW);
        ui.spacing_mut().item_spacing = space;
        let out = add(ui);
        ui.add_space(GAP);
        out
    });
    shown.inner
}

/// Paints the name in this state, for `Disclosure::trigger` with a text of your own: a line under it while the pointer is on it.
pub fn paint(ui: &mut Ui, state: &DisclosureState, text: impl Into<WidgetText>) -> Rect {
    let (theme, c, control) = (current(ui.ctx()), colors(ui), &state.control);
    let room = (ui.available_width() - ICON - GAP).max(0.0);
    let galley = text.into().into_galley(ui, None, room, TextStyle::Button);
    let width = if ui.layout().is_vertical() { ui.available_width() } else { 0.0 };
    let size = vec2(width.max(galley.size().x + ICON + GAP), (galley.size().y + 14.0).max(theme.height));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let rtl = bisque_ui::locale(ui.ctx()).is_rtl();
    let left = if rtl { rect.right() - galley.size().x } else { rect.left() };
    let at = pos2(left, plain::level(ui, rect, &TextStyle::Button, galley.size().y));
    let ink = off(ui, c.foreground, control.disabled);
    if control.hovered && !control.disabled {
        for row in &galley.rows {
            let row = row.rect().translate(at.to_vec2());
            ui.painter().hline(row.x_range(), row.bottom(), Stroke::new(1.0, ink));
        }
    }
    ui.painter().galley_with_override_text_color(at, galley, ink);
    let weak = Stroke::new(1.5, off(ui, c.muted_foreground, control.disabled));
    let icon = match (state.open, rtl) {
        (true, _) => Icon::ChevronDown,
        (false, false) => Icon::ChevronRight,
        (false, true) => Icon::ChevronLeft,
    };
    icon.paint(ui.painter(), end(ui, rect), ICON, weak);
    if control.focus_visible {
        // Inside: the next one is right below.
        ui.painter().rect_stroke(rect, CornerRadius::same(theme.radius), Stroke::new(2.0, c.ring), StrokeKind::Inside);
    }
    rect
}
