//! Separator: a visual divider, exposed as a separator (React Aria, Radix, Base UI) or hidden
//! from assistive technology when decorative (Radix `decorative`). Not focusable; a splitter
//! that resizes is a different component.

use bisque_core::roving::Orientation;
use egui::{accesskit, Response, Sense, Ui, UiBuilder};

/// A headless separator: you paint it in `content`.
pub struct Separator {
    orientation: Orientation,
    decorative: bool,
    label: String,
}

impl Default for Separator {
    fn default() -> Self {
        Self::new()
    }
}

impl Separator {
    /// Is it a line down, for a look that paints it?
    pub fn is_vertical(&self) -> bool {
        self.orientation == Orientation::Vertical
    }

    /// A horizontal separator.
    pub fn new() -> Self {
        Self { orientation: Orientation::Horizontal, decorative: false, label: String::new() }
    }
    /// Vertical (announced as such).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }
    /// Only decoration: not in the accessibility tree.
    pub fn decorative(mut self, decorative: bool) -> Self {
        self.decorative = decorative;
        self
    }
    /// A name for screen readers (what begins after it).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
    /// Show it in the plain look: a thin line ([`crate::plain::separator`]).
    pub fn ui(self, ui: &mut Ui) -> Response {
        let down = self.orientation == Orientation::Vertical;
        self.show(ui, if down { crate::plain::separator_down } else { crate::plain::separator })
    }
    /// Lay out `content` (a line, some space) as the separator.
    pub fn show(self, ui: &mut Ui, content: impl FnOnce(&mut Ui)) -> Response {
        let inner = ui.scope_builder(UiBuilder::new().sense(Sense::hover()), |ui| {
            let id = ui.response().id;
            content(ui);
            id
        });
        let id = inner.inner;
        let rect = inner.response.rect;
        let (decorative, vertical) = (self.decorative, self.orientation == Orientation::Vertical);
        crate::a11y(ui.ctx(), id, |n| {
            if decorative {
                n.set_role(accesskit::Role::GenericContainer);
                n.set_hidden();
            } else {
                n.set_role(accesskit::Role::Splitter);
                // A static separator (ARIA: a non-focusable separator is structure, not a
                // widget). AccessKit has one role for both, and egui and kittest treat it as
                // an input needing a name unless it is read-only, which a static one is.
                n.set_read_only();
                // Only vertical is announced: horizontal is the default (React Aria, Radix).
                if !self.label.is_empty() {
                    n.set_label(self.label.as_str());
                }
                if vertical {
                    n.set_orientation(accesskit::Orientation::Vertical);
                }
                n.set_bounds(crate::bounds(rect));
            }
        });
        inner.response
    }
}
