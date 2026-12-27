//! "Things to do", the example app of Gesso, on Android.
//!
//! What an app needs there beside its own code:
//! - `GameActivity`, eframe's feature `android-game-activity`;
//! - `bisque_android::WindowFirst` around the app, for what changes while it starts;
//! - `bisque_android::Bridge` for the keyboard, Back, the bars of the system and TalkBack: two lines;
//! - its content inside `Context::content_rect`, which is what those bars and the keyboard leave;
//! - larger controls: 48 points is Android's own size for what is touched.
#![cfg(target_os = "android")]

use bisque_android::{Bridge, WindowFirst};
use bisque_gallery::tasks::Tasks;
use bisque_ui::core::Date;
use winit::event_loop::EventLoop;
use winit::platform::android::activity::AndroidApp;
use winit::platform::android::EventLoopBuilderExtAndroid as _;

struct App {
    tasks: Tasks,
    android: Bridge,
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        self.android.before(ctx, input);
    }

    fn output_hook(&mut self, ctx: &egui::Context, output: &mut egui::FullOutput) {
        self.android.after(ctx, output);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // The page's colour goes below the bars of the system, what is on it doesn't.
        ui.painter().rect_filled(ui.max_rect(), 0, ui.visuals().panel_fill);
        let clear = ui.ctx().content_rect().shrink(16.0);
        ui.scope_builder(egui::UiBuilder::new().max_rect(clear), |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.tasks.show(ui, egui::Vec2::splat(-16.0)));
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
    if let Err(e) = run(app) {
        // Goes to Android's log.
        eprintln!("bisque: {e}");
    }
}

fn run(app: AndroidApp) -> eframe::Result {
    let android = Bridge::new(app.clone());
    let options = eframe::NativeOptions { renderer: eframe::Renderer::Glow, ..Default::default() };
    let events = EventLoop::with_user_event().with_android_app(app).build()?;
    let app = eframe::create_native(
        "Things to do",
        options,
        Box::new(move |cc| {
            bisque_ui::install(&cc.egui_ctx);
            gesso_ui::theme::install(&cc.egui_ctx, gesso_ui::Theme { height: 48.0, ..gesso_ui::Theme::default() });
            let today = today().ok_or("the clock of this phone is wrong")?;
            Ok(Box::new(App { tasks: Tasks::new(today), android }))
        }),
        &events,
    );
    events.run_app(&mut WindowFirst::new(app))?;
    Ok(())
}
