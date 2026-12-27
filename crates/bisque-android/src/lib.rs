//! "Things to do", the example app of Gesso, on Android.
//!
//! What an app needs there beside its own code:
//! - `GameActivity` and AccessKit's part for Android (`Cargo.toml`), or TalkBack finds nothing;
//! - room for the status bar and the buttons below, which lie over the app: egui says how much;
//! - larger controls: 48 points is Android's own size for what is touched.
#![cfg(target_os = "android")]

use bisque_gallery::tasks::Tasks;
use bisque_ui::core::Date;
use winit::platform::android::activity::AndroidApp;

struct App(Tasks);

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Frame::central_panel(ui.style()).inner_margin(16).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.0.show(ui, egui::Vec2::splat(-16.0)));
        });
    }
}

/// The day by the clock of the phone, in the time of Greenwich.
fn today() -> Option<Date> {
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    Some(Date::new(1970, 1, 1)?.plus_days(i32::try_from(seconds / 86_400).ok()?))
}

/// Android calls this, by its name.
#[no_mangle]
fn android_main(app: AndroidApp) {
    let options = eframe::NativeOptions { android_app: Some(app), renderer: eframe::Renderer::Glow, ..Default::default() };
    let ran = eframe::run_native(
        "Things to do",
        options,
        Box::new(|cc| {
            bisque_ui::install(&cc.egui_ctx);
            gesso_ui::theme::install(&cc.egui_ctx, gesso_ui::Theme { height: 48.0, ..gesso_ui::Theme::default() });
            let today = today().ok_or("the clock of this phone is wrong")?;
            Ok(Box::new(App(Tasks::new(today))))
        }),
    );
    if let Err(e) = ran {
        // Goes to Android's log.
        eprintln!("bisque: {e}");
    }
}
