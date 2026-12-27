//! Toolbar: a row (or column) of controls with one Tab stop (APG toolbar; Radix, Base UI,
//! ariakit, React Aria `useToolbar`).
//!
//! - Tab enters on the item focused last (or the first enabled one) and leaves the toolbar.
//! - Arrows along the orientation move between items (Left/Right swap in RTL), wrapping by
//!   default (APG, Radix, Base UI, ariakit; React Aria doesn't wrap). Home/End: first/last.
//! - Disabled items are skipped (Radix, React Aria).
//! - Items keep their own keys: a radio group inside uses the other axis, text fields keep
//!   their arrows (focus in them isn't moved by the toolbar).
//!
//! Every Bisque control laid out inside is an item. Plain egui widgets stay in the Tab order.

use bisque_core::navigation::Wrap;
use bisque_core::roving::{Orientation, Roving};
use egui::{accesskit, Response, Sense, Ui, UiBuilder, Vec2};

/// What [`Toolbar::show`] returns.
pub struct ToolbarOutput<R> {
    pub response: Response,
    pub inner: R,
}

/// A headless toolbar.
pub struct Toolbar {
    label: String,
    orientation: Orientation,
    wrap: bool,
}

impl Toolbar {
    /// A toolbar named `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), orientation: Orientation::Horizontal, wrap: true }
    }
    /// Which arrows move (announced as `aria-orientation`). Lay the items out to match.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }
    /// Go round at the ends (default on).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Show it in the plain look: what `content` adds is in rows, or below each other if it is vertical.
    pub fn ui<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> ToolbarOutput<R> {
        let across = self.orientation == Orientation::Horizontal;
        self.show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(4.0);
            if across {
                ui.horizontal_wrapped(content).inner
            } else {
                ui.vertical(content).inner
            }
        })
    }

    /// Lay out the items with `content`.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> ToolbarOutput<R> {
        let Toolbar { label, orientation, wrap } = self;
        let ctx = ui.ctx().clone();
        // By name, not by place: what appears above must not take the focus from its controls.
        let id = crate::control::stable_id(ui, ("bisque::toolbar", &label));
        let inner = ui.scope_builder(UiBuilder::new().scope_id(id).sense(Sense::hover()), |ui| {
            let id = ui.response().id;
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::Toolbar);
                n.set_label(label.as_str());
                n.set_orientation(match orientation {
                    Orientation::Horizontal => accesskit::Orientation::Horizontal,
                    Orientation::Vertical => accesskit::Orientation::Vertical,
                });
            });
            let last_key = id.with("bisque::toolbar-last");
            let last: Option<usize> = ctx.data(|d| d.get_temp(last_key));
            let before = crate::rove::previous(&ctx, id);
            crate::rove::push(&ctx, id, orientation, |prev| last.filter(|&i| i < prev.len()));
            let r = content(ui);
            let entries = crate::rove::pop(&ctx);
            crate::rove::leave_heirs(&ctx, &before, &entries);
            let rover = Roving { orientation, wrap: if wrap { Wrap::Wrap } else { Wrap::Stop }, direction: crate::locale(&ctx).dir() };
            // The focused one is gone: the next one takes the focus.
            let heir = crate::rove::heir(&ctx, &before, &entries);
            if let Some(t) = heir.or_else(|| crate::rove::navigate(&ctx, &entries, rover)) {
                ctx.memory_mut(|m| m.request_focus(entries[t].focus));
                ctx.data_mut(|d| d.insert_temp(last_key, t));
            } else if let Some(f) = crate::rove::focused_in(&ctx, &entries) {
                ctx.data_mut(|d| d.insert_temp(last_key, f));
            }
            (id, r)
        });
        let response = inner.response;
        let rect = response.rect;
        crate::a11y(&ctx, inner.inner.0, |n| n.set_bounds(crate::bounds(rect)));
        ToolbarOutput { response, inner: inner.inner.1 }
    }
}
