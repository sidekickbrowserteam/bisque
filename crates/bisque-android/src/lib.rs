//! Bisque on Android.
//!
//! eframe runs on Android, but some things don't get from Android to egui, or back. This crate brings them:
//!
//! - **the on-screen keyboard:** what is typed on it gets to the text field, and the keyboard knows the text that is
//!   there already, so it can correct it;
//! - **the bars of the system,** which lie over the app, and the keyboard: `Context::content_rect` is what they leave. What
//!   floats keeps to it by itself; put your page in it too;
//! - **the field that is written in** stays in sight when the keyboard comes up, if it is in a scroll area;
//! - **the finger** scrolls from the first swipe on;
//! - **the Back button** is Escape: it closes the menu or the dialog that is open. With nothing to close it leaves the app;
//! - **TalkBack** gets a tree at all, and in it nothing of the page behind a modal dialog.
//!
//! ```ignore
//! struct App { android: bisque_android::Bridge }
//!
//! impl eframe::App for App {
//!     fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
//!         self.android.before(ctx, input);
//!     }
//!     fn output_hook(&mut self, ctx: &egui::Context, output: &mut egui::FullOutput) {
//!         self.android.after(ctx, output);
//!     }
//!     // and `ui`, as everywhere
//! }
//! ```
//!
//! Start eframe with an event loop of your own and `WindowFirst` around it. Otherwise the app closes by itself when something
//! changes just while it starts, for example when the phone is turned:
//!
//! ```ignore
//! let events = EventLoop::with_user_event().with_android_app(app).build()?;
//! let app = eframe::create_native("Name", options, Box::new(|cc| Ok(Box::new(App::new(cc)))), &events);
//! events.run_app(&mut bisque_android::WindowFirst::new(app))?;
//! ```
//!
//! Android may throw the window of an app away and make another in the same process: when the app is not used for a while,
//! or some setting changes. winit can't have a second one, so nothing would ever be drawn in it. End the process with the
//! window, in your `Activity`, and Android starts the app anew. Give the activity `android:stateNotNeeded="true"` in the manifest
//! too, or else Android goes to the home screen when that happens in front of the user:
//!
//! ```java
//! @Override
//! protected void onDestroy() {
//!     if (isChangingConfigurations()) {
//!         getApplicationContext().startActivity(android.content.Intent.makeRestartActivityTask(getComponentName()));
//!     }
//!     android.os.Process.killProcess(android.os.Process.myPid());
//! }
//! ```
//!
//! The app needs `GameActivity`, eframe's feature `android-game-activity`: `NativeActivity` has no text and no TalkBack.
//! `crates/bisque-android-lab` is a whole app, with what belongs around it. It works without Bisque's components too.
//!
//! No person has tried it with TalkBack yet.

#[cfg(target_os = "android")]
mod bridge;
#[cfg(any(test, target_os = "android"))]
mod keys;
#[cfg(any(test, target_os = "android"))]
mod sight;
#[cfg(target_os = "android")]
mod start;
#[cfg(test)]
mod tests;
#[cfg(any(test, target_os = "android"))]
mod tree;
#[cfg(any(test, target_os = "android"))]
mod typing;

#[cfg(target_os = "android")]
pub use bridge::Bridge;
#[cfg(target_os = "android")]
pub use start::WindowFirst;
