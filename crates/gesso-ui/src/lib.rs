//! Gesso: a finished look for the components of [`bisque_ui`], in files that are copied into an app and changed there.
//!
//! This crate is where they are written and tested. Each file needs only `theme.rs` and the ones it names at its top.
//!
//! ```no_run
//! # fn app(ctx: &egui::Context, ui: &mut egui::Ui) {
//! use bisque_ui::{Button, Checkbox};
//! use gesso_ui::{button, checkbox, theme, Variant};
//! theme::install(ctx, theme::Theme::default()); // once, at the start
//! let mut agree = false;
//! checkbox(ui, Checkbox::new(&mut agree, "I agree"));
//! if button(ui, Button::new("Delete"), Variant::Destructive).pressed.is_some() { /* … */ }
//! # }
//! ```

pub mod button;
pub mod checkbox;
pub mod field;
pub mod menu;
pub mod radio;
pub mod select;
pub mod switch;
pub mod tabs;
pub mod theme;

pub use button::{button, Size, Variant};
pub use checkbox::checkbox;
pub use field::text_field;
pub use menu::{bar_menu, context_menu, menu_button, menubar};
pub use radio::radio_group;
pub use select::select;
pub use switch::switch;
pub use tabs::tabs;
pub use theme::{Colors, Theme};
