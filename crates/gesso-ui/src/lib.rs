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

pub mod accordion;
pub mod button;
pub mod card;
pub mod checkbox;
pub mod code;
pub mod color;
pub mod combobox;
pub mod date;
pub mod dialog;
pub mod field;
pub mod grid;
pub mod link;
pub mod list;
pub mod menu;
pub mod number;
pub mod progress;
pub mod radio;
pub mod select;
pub mod separator;
pub mod slider;
pub mod switch;
pub mod tabs;
pub mod tag;
pub mod theme;
pub mod toast;
pub mod toggle;
pub mod tooltip;
pub mod tree;

pub use accordion::{accordion, disclosure};
pub use button::{button, Size, Variant};
pub use card::card;
pub use checkbox::checkbox;
pub use code::code_field;
pub use color::{color_field, color_picker};
pub use combobox::{autocomplete, combobox};
pub use date::{calendar, calendar_range, date_field, date_picker, date_range_picker};
pub use dialog::dialog;
pub use field::text_field;
pub use grid::grid;
pub use link::link;
pub use list::{list_box, search_list};
pub use menu::{bar_menu, context_menu, menu_button, menubar};
pub use number::number_field;
pub use progress::{meter, progress};
pub use radio::radio_group;
pub use select::select;
pub use separator::separator;
pub use slider::slider;
pub use switch::switch;
pub use tabs::tabs;
pub use tag::tag_group;
pub use theme::{Colors, Theme};
pub use toast::toasts;
pub use toggle::{toggle, toggle_group};
pub use tooltip::tooltip;
pub use tree::tree;
