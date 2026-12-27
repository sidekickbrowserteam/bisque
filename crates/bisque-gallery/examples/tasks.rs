//! The example app of Gesso in a window of its own: `cargo run -p bisque-gallery --example tasks`.

use bisque_gallery::tasks::Tasks;
use bisque_ui::core::Date;

struct App(Tasks);

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Frame::central_panel(ui.style()).inner_margin(16).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.0.show(ui, egui::Vec2::splat(-16.0)));
        });
    }
}

/// The day by the clock of the computer, in the time of Greenwich.
fn today() -> Option<Date> {
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    Some(Date::new(1970, 1, 1)?.plus_days(i32::try_from(seconds / 86_400).ok()?))
}

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default().with_title("Things to do").with_inner_size([460.0, 720.0]).with_min_inner_size([240.0, 320.0]);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "Things to do",
        options,
        Box::new(|cc| {
            bisque_ui::install(&cc.egui_ctx);
            gesso_ui::theme::install(&cc.egui_ctx, gesso_ui::Theme::default());
            let today = today().ok_or("the clock of this computer is wrong")?;
            Ok(Box::new(App(Tasks::new(today))))
        }),
    )
}
