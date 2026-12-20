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
    /// Show the pressed look.
    pub is_pressed: bool,
}

/// Run the press machine for `response` this frame.
pub fn drive(response: &Response, config: PressConfig) -> PressResult {
    let ctx = &response.ctx;
    let id = response.id.with("bisque::press");
    let mut press: Press = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    let mut out = Vec::new();

    let mut inputs: Vec<PressInput> = Vec::new();
    let inside = response.contains_pointer();
    // Read outside `ctx.input`: egui's context lock is not re-entrant.
    let focused = response.has_focus();
    let lost_focus = response.lost_focus();
    ctx.input(|i| {
        let touch = i.any_touches();
        for event in &i.events {
            match event {
                Event::PointerButton { button: egui::PointerButton::Primary, pressed: true, .. } if inside => {
                    inputs.push(PressInput::PointerDown(if touch { PointerType::Touch } else { PointerType::Mouse }));
                }
                Event::PointerMoved(_) if press.is_pressed() || !inside => inputs.push(PressInput::PointerMove { inside }),
                Event::PointerButton { button: egui::PointerButton::Primary, pressed: false, .. } => {
                    inputs.push(PressInput::PointerMove { inside });
                    inputs.push(PressInput::PointerUp { inside });
                }
                Event::PointerGone => inputs.push(PressInput::PointerCancel),
                Event::Key { key, pressed, repeat, modifiers, .. } if focused && modifiers.is_none() => {
                    let key = match key {
                        Key::Enter => PressKey::Enter,
                        Key::Space => PressKey::Space,
                        _ => continue,
                    };
                    inputs.push(if *pressed {
                        PressInput::KeyDown { key, repeat: *repeat }
                    } else {
                        PressInput::KeyUp(key)
                    });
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
    for input in inputs {
        press.send(&config, input, &mut out);
    }
    ctx.data_mut(|d| d.insert_temp(id, press));

    PressResult {
        activated: out.iter().rev().find_map(|e| match e {
            PressEvent::Press(p) => Some(*p),
            _ => None,
        }),
        is_pressed: press.is_pressed(),
    }
}
