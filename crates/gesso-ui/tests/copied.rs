//! The files as an app has them: in a folder of another crate. If one of them says `crate` or `gesso_ui`, this doesn't compile.

#[path = "../src"]
#[allow(dead_code, unused_imports)]
mod ui {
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

    pub use button::{button, Size, Variant};
    pub use checkbox::checkbox;
    pub use field::text_field;
    pub use select::select;
    pub use theme::{Colors, Theme};
}

#[test]
fn copied_files_work_in_an_app() {
    let mut on = false;
    let mut harness = egui_kittest::Harness::new_ui(|ui| {
        ui::theme::install(ui.ctx(), ui::Theme::default());
        ui::checkbox(ui, bisque_ui::Checkbox::new(&mut on, "Cheese"));
        ui::button(ui, bisque_ui::Button::new("Order"), ui::Variant::Primary);
    });
    harness.run();
    use egui_kittest::kittest::Queryable as _;
    harness.get_by_label("Cheese");
    harness.get_by_label("Order");
}
