//! The Bisque gallery: every component with its variants, to try by mouse, keyboard and screen
//! reader. Run it with `gallery.cmd` (its own build folder, so it never waits on other builds).

struct App(bisque_gallery::Gallery);

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.0.ui(ui);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("Bisque gallery").with_inner_size([1180.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Bisque gallery",
        options,
        Box::new(|cc| {
            bisque_ui::install(&cc.egui_ctx);
            Ok(Box::new(App(bisque_gallery::Gallery::default())))
        }),
    )
}
