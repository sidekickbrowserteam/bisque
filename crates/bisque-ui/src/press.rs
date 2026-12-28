//! Feed one egui [`Response`] into a [`bisque_core::press::Press`] machine.
//!
//! The machine's state is kept in egui memory under the response's id. Input is read without
//! consuming it: pointer down/up over the target, Enter/Space while focused, focus loss, and
//! AccessKit `Click` requests (which become [`PointerType::Virtual`] presses).

use bisque_core::press::{Press, PressConfig, PressEvent, PressInput, PressKey};
use bisque_core::PointerType;
use egui::{accesskit, Event, Key, Response};

/// The result of driving a press for one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PressResult {
    /// The target was activated this frame, and how.
    pub activated: Option<PointerType>,
    /// How many times: a slow frame can hold several clicks.
    pub times: usize,
    /// Show the pressed look.
    pub is_pressed: bool,
}

/// Is the pointer over `response`'s rectangle, with nothing from a higher layer (a popup, a window)
/// in between? Child widgets of the same layer don't count.
pub fn is_over(response: &Response) -> bool {
    response.enabled() && response.ctx.rect_contains_pointer(response.layer_id, response.interact_rect)
}

/// Is the primary button held, for a drag of something in `layer`? Not once the window loses the focus:
/// the release may happen in another window and never reach us. Nor under a modal dialog that opened
/// meanwhile: the page below it is inert.
pub(crate) fn primary_held(ctx: &egui::Context, layer: egui::LayerId) -> bool {
    let allowed = crate::host::at_actions_allowed(ctx, layer);
    allowed && ctx.input(|i| i.pointer.primary_down() && !i.events.iter().any(|e| matches!(e, Event::WindowFocused(false))))
}

/// Is the pointer on something inside `response` that takes clicks or drags itself (a close mark in a
/// tab, a slider in a cell)? A
/// press there is not a press on what is around it (React Aria `usePress` stops it there).
pub(crate) fn on_part(response: &Response) -> bool {
    response.ctx.viewport(|v| {
        let mut hits = [&v.hits.click, &v.hits.drag].into_iter().flatten();
        hits.any(|w| w.id != response.id && w.layer_id == response.layer_id && w.enabled && response.rect.contains_rect(w.interact_rect))
    })
}

/// Keep focus on a standalone control: egui would otherwise move focus to the nearest widget on an
/// arrow key (APG: arrows do nothing on a lone button or checkbox; one Tab stop each) and drop it
/// on Escape (browsers keep it; a dialog may still close on that Escape). Call every frame, also
/// without the focus: so it holds from the first key on (0103).
pub fn hold_focus(response: &Response) {
    let filter = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, escape: true, tab: false };
    crate::host::keep_keys(&response.ctx, response.id, filter);
    if response.has_focus() {
        response.ctx.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
    }
}

/// A text field that is disabled while the pointer holds it, or that a modal dialog opens over, is let go: egui's
/// would take the focus again in every pass.
pub(crate) fn let_go_disabled(ctx: &egui::Context, field: egui::Id, disabled: bool) {
    let covered = || crate::host::layer_of(ctx, field).is_some_and(|l| !crate::host::at_actions_allowed(ctx, l));
    let disabled = disabled || covered();
    if disabled && ctx.is_being_dragged(field) {
        ctx.stop_dragging();
    }
}

/// A press on a button that opened something, let go this near to it, was only a click with a shaky
/// hand (Base UI: 5 px).
pub(crate) const NEAR: f32 = 5.0;

/// A finger that moved farther than this is no tap any more.
pub(crate) const TAP_SLOP: f32 = 6.0;

/// Where the finger that presses went down.
#[derive(Clone, Copy, Default, PartialEq)]
struct Finger(Option<egui::Pos2>);

/// Run the press machine for `response` this frame.
pub fn drive(response: &Response, config: PressConfig) -> PressResult {
    let ctx = &response.ctx;
    let id = response.id.with("bisque::press");
    let mut press: Press = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    let mut out = Vec::new();

    let mut inputs: Vec<PressInput> = Vec::new();
    // Geometric, not `response.hovered()`: text or icons laid out inside the target sit on top of
    // it in egui's hit testing and would otherwise make the pointer look "outside".
    let inside = is_over(response);
    let down_here = inside && !on_part(response);
    // Read outside `ctx.input`: egui's context lock is not re-entrant.
    let focused = response.has_focus();
    // What is under the finger moves along with it when it scrolls, so it is still inside when it is lifted. A
    // browser cancels the press as soon as the page takes the finger.
    let taken = ctx.dragged_id().or_else(|| ctx.drag_stopped_id()).is_some_and(|by| by != response.id);
    let finger_before: Finger = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    let mut finger = finger_before;
    let lost_focus = response.lost_focus();
    ctx.input(|i| {
        let touch = i.any_touches();
        for event in &i.events {
            if let Event::PointerMoved(pos) | Event::PointerButton { pos, pressed: false, .. } = event {
                if taken && finger.0.is_some_and(|from| from.distance(*pos) > TAP_SLOP) {
                    inputs.push(PressInput::PointerCancel);
                }
            }
            match event {
                Event::PointerButton { button: egui::PointerButton::Primary, pressed: true, pos, .. } if down_here => {
                    finger.0 = touch.then_some(*pos);
                    inputs.push(PressInput::PointerDown(if touch { PointerType::Touch } else { PointerType::Mouse }));
                }
                // Every move: the machine ignores it unless a pointer press is active, and needs it
                // to notice the pointer coming back in (React Aria: pressed again on re-entry).
                Event::PointerMoved(_) => inputs.push(PressInput::PointerMove { inside }),
                Event::PointerButton { button: egui::PointerButton::Primary, pressed: false, .. } => {
                    inputs.push(PressInput::PointerMove { inside });
                    inputs.push(PressInput::PointerUp { inside });
                }
                Event::PointerGone => inputs.push(PressInput::PointerCancel),
                // The release may happen in another window and never reach us: end any press.
                Event::WindowFocused(false) => {
                    inputs.push(PressInput::Blur);
                    inputs.push(PressInput::PointerCancel);
                }
                Event::Key { key, pressed, repeat, modifiers, .. } if focused => {
                    let key = match key {
                        Key::Enter => PressKey::Enter,
                        Key::Space => PressKey::Space,
                        _ => continue,
                    };
                    if !*pressed {
                        // Always honor the release, whatever modifiers are held by then.
                        inputs.push(PressInput::KeyUp(key));
                    } else if !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd) {
                        // Shift+Space / Shift+Enter still press (as in browsers); Ctrl/Alt/Cmd
                        // combinations are shortcuts and belong to the app.
                        inputs.push(PressInput::KeyDown { key, repeat: *repeat });
                    }
                }
                _ => {}
            }
        }
        if i.has_accesskit_action_request(response.id, accesskit::Action::Click) {
            inputs.push(PressInput::Virtual);
        }
    });
    if lost_focus {
        inputs.push(PressInput::Blur);
    }

    let config = config.disabled(config.disabled || !response.enabled());
    // React Aria usePress: a pointer press focuses its target (Windows and Chrome do the same).
    // Only focusable targets: combobox options and triggers keep focus in the input.
    if !config.disabled && response.sense.is_focusable() && !focused && inputs.iter().any(|i| matches!(i, PressInput::PointerDown(_))) {
        response.request_focus();
    }
    if config.disabled && press.is_pressed() {
        // Disabled while it is held: over at once, not only at the next input.
        inputs.insert(0, PressInput::PointerCancel);
        inputs.insert(1, PressInput::Blur);
    }
    for input in inputs {
        press.send(&config, input, &mut out);
    }
    ctx.data_mut(|d| {
        d.insert_temp(id, press);
        if finger != finger_before {
            d.insert_temp(id, finger);
        }
    });

    PressResult {
        activated: out.iter().rev().find_map(|e| match e {
            PressEvent::Press(p) => Some(*p),
            _ => None,
        }),
        times: out.iter().filter(|e| matches!(e, PressEvent::Press(_))).count(),
        is_pressed: press.is_pressed(),
    }
}

/// The primary button went down this frame without Ctrl or Cmd held (a plain press: Ctrl+click
/// opens things elsewhere, Radix tabs ignore it).
pub(crate) fn primary_down_plain(ctx: &egui::Context) -> bool {
    ctx.input(|i| {
        i.events.iter().any(|e| {
            matches!(e, Event::PointerButton { button: egui::PointerButton::Primary, pressed: true, modifiers, .. } if !(modifiers.ctrl || modifiers.command || modifiers.mac_cmd))
        })
    })
}
