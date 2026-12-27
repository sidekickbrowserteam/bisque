//! ButtonGroup: buttons that belong together (React Spectrum `ButtonGroup`, React Aria `Group`).
//!
//! - A named `group`, so a screen reader says what the buttons are about when it comes to them.
//! - In a row, or below each other when the row is wider than its room (React Spectrum).
//! - Each button stays a Tab stop. For one Tab stop and the arrows between them use
//!   [`crate::Toolbar`], also around this; for buttons that stay pressed [`crate::ToggleGroup`].

use egui::{accesskit, Align, Layout, Response, Sense, TextWrapMode, Ui, UiBuilder, Vec2};

use crate::Orientation;

/// What [`ButtonGroup::show`] returns.
pub struct ButtonGroupOutput<R> {
    /// The group's response.
    pub response: Response,
    /// The buttons are below each other, as asked or for want of room.
    pub vertical: bool,
    /// The content's return value.
    pub inner: R,
}

/// A group of buttons.
pub struct ButtonGroup {
    label: String,
    orientation: Orientation,
    stacks: bool,
    disabled: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct Mem {
    /// How wide the row is.
    row: Option<f32>,
    /// How large they are below each other: another size is another content, whose row isn't known.
    column: Option<Vec2>,
}

impl ButtonGroup {
    /// A group named `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), orientation: Orientation::Horizontal, stacks: true, disabled: false }
    }

    /// In a row (the default) or always below each other.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Put them below each other when the row is wider than its room (default on).
    pub fn stacks(mut self, stacks: bool) -> Self {
        self.stacks = stacks;
        self
    }

    /// Disable all of them.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Show it in the plain look: the buttons near each other. `content` adds them, each with its `ui`.
    pub fn ui<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> ButtonGroupOutput<R> {
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(4.0);
            self.show(ui, |ui, _| content(ui))
        })
        .inner
    }

    /// Lay out the buttons with `content`, which hears whether they are below each other. The space between
    /// them is the `item_spacing` of `ui`.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, bool) -> R) -> ButtonGroupOutput<R> {
        let ButtonGroup { label, orientation, stacks, disabled } = self;
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::button-group", &label));
        let mut mem: Mem = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let room = ui.available_width();
        let stacks = stacks && orientation == Orientation::Horizontal;
        let vertical = orientation == Orientation::Vertical || (stacks && mem.row.is_some_and(|row| row > room + 0.5));
        let layout = match (vertical, crate::locale(&ctx).is_rtl()) {
            (true, _) => crate::column(&ctx),
            (false, false) => Layout::left_to_right(Align::Center),
            (false, true) => Layout::right_to_left(Align::Center),
        };
        let shown = ui.scope_builder(UiBuilder::new().scope_id(id).sense(Sense::hover()), |ui| {
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::Group);
                n.set_label(label.as_str());
                if disabled {
                    n.set_disabled();
                }
            });
            if disabled && ui.is_enabled() {
                ui.disable();
            }
            // A row that is too wide goes below each other: its text doesn't wrap for that.
            if stacks && !vertical {
                ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
            }
            let size = Vec2::new(ui.available_width(), ui.spacing().interact_size.y);
            let shown = ui.allocate_ui_with_layout(size, layout, |ui| content(ui, vertical));
            (shown.inner, shown.response.rect.size())
        });
        let (inner, size) = shown.inner;
        if !ui.is_sizing_pass() && stacks {
            let again = if vertical {
                let other = mem.column.replace(size).is_some_and(|was| (was - size).abs().max_elem() > 0.5);
                if other {
                    mem = Mem::default();
                }
                other
            } else {
                mem = Mem { row: Some(size.x), column: None };
                size.x > room + 0.5
            };
            if again {
                ctx.request_discard("a row of buttons is too wide, or another one may fit");
                ctx.request_repaint();
            }
            ctx.data_mut(|d| d.insert_temp(id, mem));
        }
        let response = shown.response;
        crate::a11y(&ctx, id, |n| n.set_bounds(crate::bounds(response.rect)));
        ButtonGroupOutput { response, vertical, inner }
    }
}
