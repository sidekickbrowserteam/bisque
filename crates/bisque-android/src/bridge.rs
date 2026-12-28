//! The half that talks to Android.

use std::sync::atomic::{AtomicBool, Ordering};

use egui::{Context, Event, FullOutput, IMEPurpose, RawInput, SafeAreaInsets};
use winit::platform::android::activity::input::{ImeOptions, InputType, TextInputAction, TextInputState, TextSpan};
use winit::platform::android::activity::{AndroidApp, InsetType};

use crate::sight::Sight;
use crate::typing::{Buffer, Typing};

/// While a text field has the focus the keyboard is asked for news so often: winit doesn't tell of them.
const ASK: std::time::Duration = std::time::Duration::from_millis(33);

/// Between Android and egui. Call [`before`](Self::before) in `eframe::App::raw_input_hook` and [`after`](Self::after) in
/// `eframe::App::output_hook`.
pub struct Bridge {
    app: AndroidApp,
    typing: Typing,
    sight: Sight,
    /// For the next frame.
    next: Option<Event>,
    /// The kind of text the keyboard was told.
    purpose: Option<IMEPurpose>,
}

impl Bridge {
    /// With the `AndroidApp` that `android_main` gets. In a second window of the same process it ends the process, as
    /// nothing could be drawn there: see the crate's page.
    #[must_use]
    pub fn new(app: AndroidApp) -> Self {
        static BEFORE: AtomicBool = AtomicBool::new(false);
        if BEFORE.swap(true, Ordering::Relaxed) {
            eprintln!("bisque-android: a second window in one process. End the process in `onDestroy`.");
            std::process::exit(0);
        }
        Self { app, typing: Typing::default(), sight: Sight::default(), next: Some(crate::keys::there_is_a_touch_screen()), purpose: None }
    }

    /// Before each frame.
    pub fn before(&mut self, ctx: &Context, input: &mut RawInput) {
        input.safe_area_insets = Some(self.insets(ctx, input));
        crate::keys::back_is_escape(&mut input.events);
        self.typing.before(ctx, self.buffer(), &mut input.events);
        input.events.extend(self.next.take());
    }

    /// After each frame.
    pub fn after(&mut self, ctx: &Context, output: &mut FullOutput) {
        let out = &mut output.platform_output;
        if let Some(ime) = &mut out.ime {
            // To end the word that is being written when the focus goes to another field, `egui-winit` would close the
            // keyboard and open it again. Android leaves it closed then. The new field's text ends the word too.
            ime.should_interrupt_composition = false;
            if self.purpose != Some(ime.purpose) {
                self.purpose = Some(ime.purpose);
                self.tell_purpose(ime.purpose);
            }
            // Tapped again after the keyboard was closed: egui says nothing, as the field had the focus all the time.
            if ctx.input(|i| i.pointer.any_click()) {
                self.app.show_soft_input(true);
            }
            if let Some(new) = self.typing.after(ctx, out, &self.buffer()) {
                let (start, end) = new.selection;
                self.app.set_text_input_state(TextInputState { text: new.text, selection: TextSpan { start, end }, compose_region: None });
            }
            self.next = self.sight.after(ctx);
            ctx.request_repaint_after(ASK);
        } else {
            self.purpose = None;
            self.typing = Typing::default();
            self.sight = Sight::default();
        }
        if let Some(update) = &mut out.accesskit_update {
            crate::tree::hide_what_is_behind(ctx, update);
        }
        if crate::keys::nobody_took_back(ctx) {
            leave(&self.app);
        }
    }

    fn buffer(&self) -> Buffer {
        let state = self.app.text_input_state();
        Buffer { text: state.text, selection: (state.selection.start, state.selection.end) }
    }

    fn insets(&self, ctx: &Context, input: &RawInput) -> SafeAreaInsets {
        let scale = input.viewport().native_pixels_per_point.unwrap_or(1.0) * ctx.zoom_factor();
        let mut most = [0; 4];
        for kind in [InsetType::SystemBars, InsetType::DisplayCutout, InsetType::Ime] {
            if let Some(r) = self.app.window_insets(kind) {
                for (most, one) in most.iter_mut().zip([r.left, r.top, r.right, r.bottom]) {
                    *most = one.max(*most);
                }
            }
        }
        let [left, top, right, bottom] = most.map(|pixels| pixels as f32 / scale);
        SafeAreaInsets(egui::epaint::MarginF32 { left, right, top, bottom })
    }

    fn tell_purpose(&self, purpose: IMEPurpose) {
        // Several lines, although most fields have one: only then is Enter a part of the text, and not an "action" that
        // winit drops. The field gets it as the key and does what it does.
        let lines = InputType::TYPE_CLASS_TEXT | InputType::TYPE_TEXT_FLAG_MULTI_LINE;
        let kind = match purpose {
            IMEPurpose::Password => lines | InputType::TYPE_TEXT_VARIATION_PASSWORD | InputType::TYPE_TEXT_FLAG_NO_SUGGESTIONS,
            IMEPurpose::Terminal => lines | InputType::TYPE_TEXT_FLAG_NO_SUGGESTIONS,
            IMEPurpose::Normal => lines | InputType::TYPE_TEXT_FLAG_CAP_SENTENCES | InputType::TYPE_TEXT_FLAG_AUTO_CORRECT,
        };
        // On its side, a keyboard would else cover the whole app with a field of its own.
        self.app.set_ime_editor_info(kind, TextInputAction::None, ImeOptions::IME_FLAG_NO_FULLSCREEN | ImeOptions::IME_FLAG_NO_ENTER_ACTION);
    }
}

/// To where the user came from, as Android does when an app doesn't want Back. The app stays as it is.
fn leave(app: &AndroidApp) {
    use jni::{jni_sig, jni_str, objects::JObject, JavaVM};
    // SAFETY: both are given by Android for this process, and are there as long as the activity is; `android_main`, in
    // which this runs, ends before it.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let asked = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        // SAFETY: as above.
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr().cast()) };
        env.call_method(&activity, jni_str!("moveTaskToBack"), jni_sig!("(Z)Z"), &[true.into()])?;
        Ok(())
    });
    // Then the app just stays in front.
    drop(asked);
}
