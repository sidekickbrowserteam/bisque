//! The moment between the start and the window.

use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

/// eframe's app for the event loop, which hears nothing of a window before there is one.
///
/// When something changes while the app starts (it is turned round, it gets dark, a setting), winit tells it at once, and
/// eframe takes what comes without a window for the end: the app would close by itself.
#[derive(Debug)]
pub struct WindowFirst<A> {
    app: A,
    there: bool,
}

impl<A> WindowFirst<A> {
    /// `app` is what `eframe::create_native` gives.
    pub const fn new(app: A) -> Self {
        Self { app, there: false }
    }
}

impl<T: 'static, A: ApplicationHandler<T>> ApplicationHandler<T> for WindowFirst<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.there = true;
        self.app.resumed(event_loop);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window: WindowId, event: WindowEvent) {
        if self.there {
            self.app.window_event(event_loop, window, event);
        }
    }

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        self.app.new_events(event_loop, cause);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: T) {
        self.app.user_event(event_loop, event);
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, device: DeviceId, event: DeviceEvent) {
        self.app.device_event(event_loop, device, event);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.app.about_to_wait(event_loop);
    }

    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        self.app.suspended(event_loop);
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        self.app.exiting(event_loop);
    }

    fn memory_warning(&mut self, event_loop: &ActiveEventLoop) {
        self.app.memory_warning(event_loop);
    }
}
