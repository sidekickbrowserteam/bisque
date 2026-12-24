//! Anchored positioning in egui terms: a thin wrapper over [`bisque_core::position`].

use bisque_core::geometry::Side;
use bisque_core::position::{self, Config, Position};
use egui::{Pos2, Rect, Vec2};

/// egui rect → core rect.
pub fn to_core(r: Rect) -> bisque_core::Rect {
    bisque_core::Rect::new(r.min.x, r.min.y, r.width(), r.height())
}

/// core rect → egui rect.
pub fn from_core(r: bisque_core::Rect) -> Rect {
    Rect::from_min_size(Pos2::new(r.x, r.y), Vec2::new(r.width, r.height))
}

/// Where a popup of natural `size` goes next to `anchor`. Take the rect from
/// [`Position::rect`] through [`from_core`], or use [`place_rect`].
pub fn place(anchor: Rect, size: Vec2, config: &Config) -> Position {
    position::compute(to_core(anchor), (size.x, size.y), config)
}

/// [`place`], returning just the popup's rectangle.
pub fn place_rect(anchor: Rect, size: Vec2, config: &Config) -> Rect {
    from_core(place(anchor, size, config).rect())
}

/// The largest a popup can be: the window without the space kept free at its edges.
pub(crate) fn room(ctx: &egui::Context) -> Vec2 {
    (ctx.content_rect().size() - Vec2::splat(2.0 * position::POPUP_PADDING)).max(Vec2::splat(1.0))
}

/// It is beside its anchor, left or right, and there is too little room there for its width.
pub(crate) fn too_wide(placed: &Position, inner: Rect) -> bool {
    match placed.placement.side {
        Side::Left => placed.x < inner.left() - 0.5,
        Side::Right => placed.x + placed.width > inner.right() + 0.5,
        Side::Top | Side::Bottom => false,
    }
}

/// The boundary popups must stay in: the window's content rect.
pub fn boundary(ctx: &egui::Context) -> bisque_core::Rect {
    to_core(ctx.content_rect())
}
