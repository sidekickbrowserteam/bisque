//! One "press" for every input: mouse, pen, touch, keyboard and assistive technology.
//!
//! Ported in spirit from React Aria's `usePress` (Apache-2.0, see NOTICE; R1 §2.1):
//!
//! - **Start** fires on pointer down, or on key down of an accepted key.
//! - **Press** (the activation) fires only when the pointer is released *over* the target, or when
//!   the key that started the press is released. Dragging off cancels; dragging back on re-starts.
//! - **Key repeat is ignored**, so holding Enter on a menu trigger doesn't open the menu and then
//!   pick an item.
//! - Which keys press depends on the role: buttons take Enter and Space, checkboxes only Space
//!   (Enter is left for submitting the form).
//! - An assistive-technology click is a complete press on its own (`PointerType::Virtual`).
//!
//! egui's own `Response::clicked()` fires on Space *down* and has none of the above, which is why
//! this machine exists.

use crate::modality::PointerType;

/// A key that can press.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PressKey {
    /// Enter / Return.
    Enter,
    /// The space bar.
    Space,
}

/// Which keys press the target. Buttons accept both; checkboxes and switches only Space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PressConfig {
    /// Enter presses.
    pub enter: bool,
    /// Space presses.
    pub space: bool,
    /// Ignore everything.
    pub disabled: bool,
}

impl PressConfig {
    /// Enter and Space press (buttons, links styled as buttons).
    pub const BUTTON: Self = Self { enter: true, space: true, disabled: false };
    /// Only Space presses (checkbox, switch, radio).
    pub const TOGGLE: Self = Self { enter: false, space: true, disabled: false };

    /// The same keys, disabled or not.
    pub fn disabled(self, disabled: bool) -> Self {
        Self { disabled, ..self }
    }

    fn accepts(&self, key: PressKey) -> bool {
        match key {
            PressKey::Enter => self.enter,
            PressKey::Space => self.space,
        }
    }
}

/// Raw input, already reduced to what a press cares about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressInput {
    /// A pointer went down on the target.
    PointerDown(PointerType),
    /// The pointer that is pressing moved; `inside` says whether it is over the target.
    PointerMove {
        /// Over the target?
        inside: bool,
    },
    /// The pointer that is pressing was released.
    PointerUp {
        /// Over the target?
        inside: bool,
    },
    /// The platform cancelled the pointer (scroll started, window lost the pointer).
    PointerCancel,
    /// A key went down while the target had focus.
    KeyDown {
        /// Which key.
        key: PressKey,
        /// Auto-repeat from holding the key.
        repeat: bool,
    },
    /// A key went up.
    KeyUp(PressKey),
    /// The target lost focus.
    Blur,
    /// An assistive technology clicked the target.
    Virtual,
}

/// What the press machine reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressEvent {
    /// A press started (or the pointer came back over the target while still down).
    Start(PointerType),
    /// The press ended, whether or not it activated.
    End(PointerType),
    /// The pointer or key was released over the target.
    Up(PointerType),
    /// The target was activated: this is the "click".
    Press(PointerType),
    /// The pressed look should turn on or off.
    Change(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Active {
    pointer: PointerType,
    key: Option<PressKey>,
    over: bool,
}

/// The press state machine. One per pressable target.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Press {
    active: Option<Active>,
}

impl Press {
    /// Is the target pressed right now (for the pressed look)?
    pub fn is_pressed(&self) -> bool {
        self.active.is_some_and(|a| a.over)
    }

    /// Feed one input. Returns `true` if the input was used, so the caller can consume it
    /// (a held Enter's repeats count as used, so they don't leak to other handlers).
    pub fn send(&mut self, config: &PressConfig, input: PressInput, out: &mut Vec<PressEvent>) -> bool {
        if config.disabled {
            // A press in progress when the target becomes disabled ends without activating.
            if let Some(a) = self.active.take() {
                if a.over {
                    out.extend([PressEvent::End(a.pointer), PressEvent::Change(false)]);
                }
            }
            return false;
        }
        match input {
            PressInput::PointerDown(pointer) => {
                if self.active.is_some() {
                    return false;
                }
                self.active = Some(Active { pointer, key: None, over: true });
                out.extend([PressEvent::Start(pointer), PressEvent::Change(true)]);
                true
            }
            PressInput::PointerMove { inside } => {
                let Some(a) = self.active.as_mut().filter(|a| a.key.is_none()) else { return false };
                if a.over != inside {
                    a.over = inside;
                    if inside {
                        out.extend([PressEvent::Start(a.pointer), PressEvent::Change(true)]);
                    } else {
                        out.extend([PressEvent::End(a.pointer), PressEvent::Change(false)]);
                    }
                }
                true
            }
            PressInput::PointerUp { inside } => {
                let Some(a) = self.active.filter(|a| a.key.is_none()) else { return false };
                self.active = None;
                if inside {
                    out.push(PressEvent::Up(a.pointer));
                }
                if a.over {
                    out.extend([PressEvent::End(a.pointer), PressEvent::Change(false)]);
                    if inside {
                        out.push(PressEvent::Press(a.pointer));
                    }
                }
                true
            }
            PressInput::PointerCancel => {
                let Some(a) = self.active.filter(|a| a.key.is_none()) else { return false };
                self.active = None;
                if a.over {
                    out.extend([PressEvent::End(a.pointer), PressEvent::Change(false)]);
                }
                true
            }
            PressInput::KeyDown { key, repeat } => {
                if !config.accepts(key) {
                    return false;
                }
                if repeat {
                    return self.active.is_some_and(|a| a.key == Some(key));
                }
                if self.active.is_some() {
                    return false;
                }
                self.active = Some(Active { pointer: PointerType::Keyboard, key: Some(key), over: true });
                out.extend([PressEvent::Start(PointerType::Keyboard), PressEvent::Change(true)]);
                true
            }
            PressInput::KeyUp(key) => {
                let Some(_) = self.active.filter(|a| a.key == Some(key)) else { return false };
                self.active = None;
                let k = PointerType::Keyboard;
                out.extend([PressEvent::Up(k), PressEvent::End(k), PressEvent::Change(false)]);
                // The config can change mid-press (a button re-shown as a checkbox): only a key
                // the target still accepts activates it.
                if config.accepts(key) {
                    out.push(PressEvent::Press(k));
                }
                true
            }
            PressInput::Blur => {
                // Losing focus cancels a keyboard press; a pointer press is unaffected.
                let Some(a) = self.active.filter(|a| a.key.is_some()) else { return false };
                self.active = None;
                out.extend([PressEvent::End(a.pointer), PressEvent::Change(false)]);
                true
            }
            PressInput::Virtual => {
                // An assistive-technology click during a pointer or key press replaces it: the
                // old press ends without activating, so one gesture never activates twice and
                // Start/End stay paired (found by `tests/fuzz.rs`).
                if let Some(a) = self.active.take() {
                    if a.over {
                        out.extend([PressEvent::End(a.pointer), PressEvent::Change(false)]);
                    }
                }
                let v = PointerType::Virtual;
                out.extend([PressEvent::Start(v), PressEvent::Up(v), PressEvent::End(v), PressEvent::Press(v)]);
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! Cases follow React Aria's usePress tests (see PORTED.md).
    use super::*;
    use PressEvent::*;
    use PointerType::*;

    fn run(config: PressConfig, inputs: &[PressInput]) -> (super::Press, Vec<PressEvent>) {
        let mut p = super::Press::default();
        let mut out = Vec::new();
        for &i in inputs {
            p.send(&config, i, &mut out);
        }
        (p, out)
    }

    fn presses(events: &[PressEvent]) -> usize {
        events.iter().filter(|e| matches!(e, Press(_))).count()
    }

    #[test]
    fn mouse_press_fires_start_up_end_press_in_order() {
        let (p, out) = run(PressConfig::BUTTON, &[PressInput::PointerDown(Mouse), PressInput::PointerUp { inside: true }]);
        assert_eq!(out, vec![Start(Mouse), Change(true), Up(Mouse), End(Mouse), Change(false), Press(Mouse)]);
        assert!(!p.is_pressed());
    }

    #[test]
    fn release_outside_cancels() {
        let (_, out) = run(
            PressConfig::BUTTON,
            &[PressInput::PointerDown(Touch), PressInput::PointerMove { inside: false }, PressInput::PointerUp { inside: false }],
        );
        assert_eq!(presses(&out), 0);
        assert_eq!(out, vec![Start(Touch), Change(true), End(Touch), Change(false)]);
    }

    #[test]
    fn dragging_back_over_restarts_and_presses() {
        let (_, out) = run(
            PressConfig::BUTTON,
            &[
                PressInput::PointerDown(Mouse),
                PressInput::PointerMove { inside: false },
                PressInput::PointerMove { inside: true },
                PressInput::PointerUp { inside: true },
            ],
        );
        assert_eq!(out.iter().filter(|e| matches!(e, Start(_))).count(), 2);
        assert_eq!(presses(&out), 1);
    }

    #[test]
    fn pressed_look_follows_the_pointer() {
        let mut p = super::Press::default();
        let mut out = Vec::new();
        p.send(&PressConfig::BUTTON, PressInput::PointerDown(Mouse), &mut out);
        assert!(p.is_pressed());
        p.send(&PressConfig::BUTTON, PressInput::PointerMove { inside: false }, &mut out);
        assert!(!p.is_pressed());
    }

    #[test]
    fn keyboard_press_fires_on_key_up() {
        let mut p = super::Press::default();
        let mut out = Vec::new();
        p.send(&PressConfig::BUTTON, PressInput::KeyDown { key: PressKey::Enter, repeat: false }, &mut out);
        assert_eq!(presses(&out), 0, "no activation on key down");
        assert!(p.is_pressed());
        p.send(&PressConfig::BUTTON, PressInput::KeyUp(PressKey::Enter), &mut out);
        assert_eq!(presses(&out), 1);
        assert_eq!(out.last(), Some(&Press(Keyboard)));
    }

    #[test]
    fn key_repeat_is_ignored_but_consumed() {
        let mut p = super::Press::default();
        let mut out = Vec::new();
        let cfg = PressConfig::BUTTON;
        p.send(&cfg, PressInput::KeyDown { key: PressKey::Space, repeat: false }, &mut out);
        let before = out.len();
        assert!(p.send(&cfg, PressInput::KeyDown { key: PressKey::Space, repeat: true }, &mut out));
        assert_eq!(out.len(), before);
        p.send(&cfg, PressInput::KeyUp(PressKey::Space), &mut out);
        assert_eq!(presses(&out), 1);
    }

    #[test]
    fn checkbox_ignores_enter() {
        let (p, out) = run(
            PressConfig::TOGGLE,
            &[PressInput::KeyDown { key: PressKey::Enter, repeat: false }, PressInput::KeyUp(PressKey::Enter)],
        );
        assert!(out.is_empty());
        assert!(!p.is_pressed());
        let (_, out) = run(
            PressConfig::TOGGLE,
            &[PressInput::KeyDown { key: PressKey::Space, repeat: false }, PressInput::KeyUp(PressKey::Space)],
        );
        assert_eq!(presses(&out), 1);
    }

    #[test]
    fn other_key_up_does_not_finish_press() {
        let (p, out) = run(
            PressConfig::BUTTON,
            &[PressInput::KeyDown { key: PressKey::Space, repeat: false }, PressInput::KeyUp(PressKey::Enter)],
        );
        assert_eq!(presses(&out), 0);
        assert!(p.is_pressed());
    }

    #[test]
    fn blur_cancels_keyboard_press() {
        let (p, out) = run(
            PressConfig::BUTTON,
            &[PressInput::KeyDown { key: PressKey::Space, repeat: false }, PressInput::Blur, PressInput::KeyUp(PressKey::Space)],
        );
        assert_eq!(presses(&out), 0);
        assert!(!p.is_pressed());
    }

    #[test]
    fn virtual_click_is_a_whole_press() {
        let (p, out) = run(PressConfig::BUTTON, &[PressInput::Virtual]);
        assert_eq!(out, vec![Start(Virtual), Up(Virtual), End(Virtual), Press(Virtual)]);
        assert!(!p.is_pressed());
    }

    #[test]
    fn disabled_ignores_everything_and_ends_a_running_press() {
        let (_, out) = run(PressConfig::BUTTON.disabled(true), &[PressInput::PointerDown(Mouse), PressInput::Virtual]);
        assert!(out.is_empty());

        let mut p = super::Press::default();
        let mut out = Vec::new();
        p.send(&PressConfig::BUTTON, PressInput::PointerDown(Mouse), &mut out);
        out.clear();
        p.send(&PressConfig::BUTTON.disabled(true), PressInput::PointerUp { inside: true }, &mut out);
        assert_eq!(out, vec![End(Mouse), Change(false)]);
    }

    #[test]
    fn second_pointer_down_while_pressed_is_ignored() {
        let (_, out) = run(
            PressConfig::BUTTON,
            &[PressInput::PointerDown(Mouse), PressInput::PointerDown(Touch), PressInput::PointerUp { inside: true }],
        );
        assert_eq!(presses(&out), 1);
        assert_eq!(out.last(), Some(&Press(Mouse)));
    }

    #[test]
    fn virtual_click_during_a_pointer_press_replaces_it() {
        let mut p = super::Press::default();
        let mut out = Vec::new();
        p.send(&PressConfig::BUTTON, PressInput::PointerDown(Mouse), &mut out);
        out.clear();
        p.send(&PressConfig::BUTTON, PressInput::Virtual, &mut out);
        assert_eq!(out[..2], [End(Mouse), Change(false)]);
        assert_eq!(presses(&out), 1);
        out.clear();
        p.send(&PressConfig::BUTTON, PressInput::PointerUp { inside: true }, &mut out);
        assert!(out.is_empty(), "the replaced press doesn't activate on release");
    }
}
