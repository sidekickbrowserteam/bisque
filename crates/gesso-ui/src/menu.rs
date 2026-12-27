//! Menus: `menu_button(ui, MenuButton::new("File"), Variant::Outline, |ui, menu| item(ui, menu, "Open", "Ctrl+O"))`.

use super::button::{face, face_width, Size, Variant};
use super::select::{end, popup, start, text, ROW};
use super::theme::{colors, current, off};
use bisque_ui::icon::Icon;
use bisque_ui::{plain, ButtonState, ContextMenu, ContextMenuOutput, MenuButton, MenuButtonOutput, MenuButtonState, MenuItemState, MenuParts};
use bisque_ui::{Menubar, MenubarMenuOutput, MenubarOutput, MenubarParts, SubmenuOutput};
use egui::{pos2, vec2, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2};

const PAD: f32 = 8.0;
const ICON: f32 = 16.0;
const GAP: f32 = 6.0;

/// Shows a button that opens a menu. `add` adds what is in it: [`item`], [`check_item`], [`radio_item`], [`submenu`], [`separator`].
pub fn menu_button<R>(
    ui: &mut Ui,
    button: MenuButton<'_>,
    look: impl Into<(Variant, Size)>,
    add: impl FnOnce(&mut Ui, &mut MenuParts) -> R,
) -> MenuButtonOutput<R> {
    let (look, name) = (look.into(), button.name().to_owned());
    let width = face_width(ui, &name, look.1, true);
    plain::next_line(ui, width);
    let trigger = |ui: &mut Ui, state: &MenuButtonState| {
        face(ui, &pressed(state), name.into(), look, Some(Icon::ChevronDown));
    };
    button.show(ui, trigger, |ui, menu| inside(ui, |ui| add(ui, menu)))
}

/// The menu of a right click, a long press or the menu key on `target`.
pub fn context_menu<R>(target: &Response, menu: ContextMenu<'_>, add: impl FnOnce(&mut Ui, &mut MenuParts) -> R) -> ContextMenuOutput<R> {
    menu.show(target, |ui, menu| inside(ui, |ui| add(ui, menu)))
}

/// A row of menus, each added with [`bar_menu`].
pub fn menubar<R>(ui: &mut Ui, bar: Menubar, add: impl FnOnce(&mut Ui, &mut MenubarParts) -> R) -> MenubarOutput<R> {
    bar.show(ui, |ui, bar| {
        ui.spacing_mut().item_spacing = Vec2::splat(2.0);
        ui.horizontal_wrapped(|ui| add(ui, bar)).inner
    })
}

/// A menu called `name` in a [`menubar`].
pub fn bar_menu<R>(ui: &mut Ui, bar: &mut MenubarParts, name: &str, add: impl FnOnce(&mut Ui, &mut MenuParts) -> R) -> MenubarMenuOutput<R> {
    let width = face_width(ui, name, Size::Small, false);
    plain::next_line(ui, width);
    let trigger = |ui: &mut Ui, state: &MenuButtonState| {
        face(ui, &pressed(state), name.into(), (Variant::Ghost, Size::Small), None);
    };
    bar.menu(ui, name, false, trigger, |ui, menu| inside(ui, |ui| add(ui, menu)))
}

/// An action called `name`, with its `shortcut` at the end, or `""`. True when it is chosen.
pub fn item(ui: &mut Ui, menu: &mut MenuParts, name: &str, shortcut: &str) -> bool {
    menu.item(ui, name, false, |ui, state| paint(ui, state, name, shortcut)).chosen.is_some()
}

/// Something that is on or off. True when it is chosen.
pub fn check_item(ui: &mut Ui, menu: &mut MenuParts, on: &mut bool, name: &str) -> bool {
    menu.checkbox(ui, on, name, false, |ui, state| paint(ui, state, name, "")).chosen.is_some()
}

/// One of several: on while `value` is `key`. True when it is chosen.
pub fn radio_item<K: PartialEq + Clone>(ui: &mut Ui, menu: &mut MenuParts, value: &mut K, key: K, name: &str) -> bool {
    menu.radio(ui, value, key, name, false, |ui, state| paint(ui, state, name, "")).chosen.is_some()
}

/// An item that opens a menu beside it.
pub fn submenu<R>(ui: &mut Ui, menu: &mut MenuParts, name: &str, add: impl FnOnce(&mut Ui, &mut MenuParts) -> R) -> SubmenuOutput<R> {
    let row = |ui: &mut Ui, state: &MenuItemState| {
        paint(ui, state, name, "");
    };
    menu.submenu(ui, name, false, row, |ui, menu| inside(ui, |ui| add(ui, menu)))
}

/// A line between items.
pub fn separator(ui: &mut Ui, menu: &mut MenuParts) {
    menu.separator(ui, |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
        // To both edges of the menu.
        ui.painter().hline(rect.x_range().expand(4.0), rect.center().y, Stroke::new(1.0, colors(ui).border));
    });
}

fn inside<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let frame = popup(ui);
    plain::menu_in(ui, frame, add)
}

fn pressed(state: &MenuButtonState) -> ButtonState {
    let MenuButtonState { open, hovered, pressed, focused, focus_visible, disabled } = *state;
    ButtonState { hovered: hovered || open, pressed, focused, focus_visible, disabled, ..ButtonState::default() }
}

/// Paints an item in this state, for `MenuParts::item` with a look of your own.
pub fn paint(ui: &mut Ui, state: &MenuItemState, name: &str, shortcut: &str) -> Rect {
    let first = if state.checked.is_some() { ICON + GAP } else { 0.0 };
    let keys = plain::text_width(ui, shortcut, TextStyle::Small);
    let last = match (state.expanded, shortcut) {
        (Some(_), _) => ICON + GAP,
        (None, "") => 0.0,
        (None, _) => keys + 24.0,
    };
    let needs = 2.0 * PAD + first + plain::text_width(ui, name, TextStyle::Body) + last;
    let (rect, _) = ui.allocate_exact_size(vec2(needs.ceil().max(ui.available_width()), ROW), Sense::hover());
    let c = colors(ui);
    let corner = CornerRadius::same(current(ui.ctx()).radius.saturating_sub(2));
    let marked = (state.highlighted || state.hovered || state.pressed) && !state.disabled;
    if marked {
        ui.painter().rect_filled(rect, corner, c.accent);
    }
    let ink = off(ui, if marked { c.accent_foreground } else { c.popover_foreground }, state.disabled);
    let weak = off(ui, c.muted_foreground, state.disabled);
    let row = rect.shrink2(vec2(PAD, 0.0));
    let rtl = bisque_ui::locale(ui.ctx()).is_rtl();
    if state.checked == Some(true) {
        Icon::Check.paint(ui.painter(), start(ui, row), ICON, Stroke::new(1.75, ink));
    }
    let words = if rtl { row.with_max_x(row.right() - first) } else { row.with_min_x(row.left() + first) };
    text(ui, words, name, ink, last);
    if state.expanded.is_some() {
        let icon = if rtl { Icon::ChevronLeft } else { Icon::ChevronRight };
        icon.paint(ui.painter(), end(ui, row), ICON, Stroke::new(1.5, weak));
    } else if !shortcut.is_empty() {
        let galley = egui::WidgetText::from(shortcut).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, TextStyle::Small);
        let left = if rtl { row.left() } else { row.right() - keys };
        let at = pos2(left, plain::level(ui, row, &TextStyle::Small, galley.size().y));
        ui.painter().galley_with_override_text_color(at, galley, weak);
    }
    if state.focus_visible {
        // Inside: the next item would cover it.
        ui.painter().rect_stroke(rect, corner, Stroke::new(2.0, c.ring), StrokeKind::Inside);
    }
    rect
}
