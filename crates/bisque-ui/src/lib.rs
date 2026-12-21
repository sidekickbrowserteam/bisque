//! # bisque-ui
//!
//! Headless, accessible components for egui. Each component handles behavior (keyboard, pointer,
//! touch, screen-reader actions, focus, popups) and writes full AccessKit semantics, but draws
//! nothing of its own: you get each part's rectangle and state and paint it any way you like.
//!
//! The logic lives in [`bisque_core`]; this crate turns egui input into core events and carries
//! out the core's effects. See `PLAN.md` §4.3.

#![forbid(unsafe_code)]

pub mod a11y;
pub mod button;
pub mod checkbox;
pub mod combobox;
pub mod control;
pub mod host;
pub mod hover;
pub mod link;
pub mod locale;
pub mod modality;
pub mod overlay;
pub mod position;
pub mod press;
pub mod radio;
pub mod toggle;
pub mod wireframe;

pub use a11y::{A11y, AtActions, SetValue};
pub use bisque_core as core;
pub use bisque_core::announce::Politeness;
pub use bisque_core::{Change, Item, PointerType};
pub use button::{Button, ButtonState};
pub use checkbox::{Checkbox, CheckboxState};
pub use combobox::{Combobox, ComboboxLook, ComboboxOutput};
pub use control::ControlState;
pub use host::{announce, install};
pub use hover::{Hover, HoverOutput};
pub use link::{Link, LinkOutput};
pub use locale::{locale, set_locale, Locale};
pub use overlay::{Overlay, OverlayOutput, OverlayState};
pub use radio::{Orientation, RadioGroup, RadioGroupOutput, RadioState};
pub use toggle::{Switch, ToggleButton, ToggleOutput, ToggleState};

/// Write the AccessKit node of `id`, if accessibility is on this frame (no cost otherwise).
pub(crate) fn a11y(ctx: &egui::Context, id: egui::Id, write: impl FnOnce(&mut egui::accesskit::Node)) {
    ctx.accesskit_node_builder(id, write);
}

/// AccessKit bounds from an egui rectangle (egui stores bounds in points, as egui itself does).
pub(crate) fn bounds(rect: egui::Rect) -> egui::accesskit::Rect {
    egui::accesskit::Rect { x0: rect.min.x.into(), y0: rect.min.y.into(), x1: rect.max.x.into(), y1: rect.max.y.into() }
}
