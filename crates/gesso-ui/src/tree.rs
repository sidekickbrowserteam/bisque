//! Trees: `tree(ui, Tree::single("Files", &files, &mut open, &mut file))`.

use super::field::labelled;
use super::list::{frame, HIGH};
use super::select::{row, start, ROW};
use bisque_ui::icon::Icon;
use bisque_ui::{Item, ListOptionState, Tree, TreeOutput, TreeRow};
use egui::{vec2, Rect, Sense, Stroke, Ui, UiBuilder, Vec2};
use std::fmt::Debug;
use std::hash::Hash;

/// From one level to the next.
const INDENT: f32 = 16.0;
const BUTTON: f32 = 24.0;

/// Shows `tree` in a frame, with its name above it.
pub fn tree<K>(ui: &mut Ui, tree: Tree<'_, K>) -> TreeOutput<K>
where
    K: Clone + Eq + Hash + Debug + Send + Sync + 'static,
{
    let name = tree.name().to_owned();
    let width = ui.spacing().text_edit_width.min(ui.available_width());
    let node = |ui: &mut Ui, item: &Item<K>, state: &mut TreeRow<'_>| {
        paint(ui, state, &item.label);
    };
    labelled(ui, &name, "", false, width, |ui| frame(ui, width, |ui| tree.show_rows(ui, ROW, HIGH, node)))
}

/// Paints a node of a tree: an arrow that opens it, and `text` after as much room as it is deep.
pub fn paint(ui: &mut Ui, node: &mut TreeRow<'_>, text: &str) -> Rect {
    let TreeRow { active, focus_visible, selected, hovered, pressed, disabled, .. } = *node;
    let state = ListOptionState { active, focus_visible, selected, hovered, pressed, disabled };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let deep = node.level as f32 * INDENT;
    let ink = row(ui, rect, &state, text, deep + BUTTON - 4.0);
    let rtl = bisque_ui::locale(ui.ctx()).is_rtl();
    let inside = rect.shrink2(vec2(6.0, 0.0));
    let inside = if rtl { inside.with_max_x(inside.right() - deep) } else { inside.with_min_x(inside.left() + deep) };
    let place = Rect::from_center_size(start(ui, inside).center(), Vec2::splat(BUTTON));
    let icon = match (node.expanded, rtl) {
        (None, _) => None,
        (Some(true), _) => Some(Icon::ChevronDown),
        (Some(false), false) => Some(Icon::ChevronRight),
        (Some(false), true) => Some(Icon::ChevronLeft),
    };
    ui.scope_builder(UiBuilder::new().max_rect(place), |ui| {
        node.toggle(ui, |ui, _| {
            let (rect, _) = ui.allocate_exact_size(place.size(), Sense::hover());
            if let Some(icon) = icon {
                icon.paint(ui.painter(), rect, 16.0, Stroke::new(1.5, ink));
            }
        });
    });
    rect
}
