//! Which kind of input the user is using right now, and whether focus should be shown.
//!
//! Port of React Aria's `useFocusVisible` idea (R1 §2.3): one global tracker. A key press switches
//! to keyboard, a pointer press switches to pointer, an assistive-technology action switches to
//! virtual. The focus ring shows for every modality except pointer, so a mouse click doesn't light
//! up a ring but Tab, arrow keys and screen readers do. Focus moved by the app itself doesn't
//! change the modality.

/// How a press or interaction was made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PointerType {
    /// A mouse or touchpad.
    #[default]
    Mouse,
    /// A pen or stylus.
    Pen,
    /// A finger on a touch screen.
    Touch,
    /// Enter or Space on a focused element.
    Keyboard,
    /// An assistive technology (screen reader, voice control) acting through the accessibility tree.
    Virtual,
}

/// The input modality the user last used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Modality {
    /// Mouse, pen or touch.
    Pointer,
    /// The keyboard.
    Keyboard,
    /// An assistive technology.
    Virtual,
}

impl From<PointerType> for Modality {
    fn from(pointer: PointerType) -> Self {
        match pointer {
            PointerType::Mouse | PointerType::Pen | PointerType::Touch => Self::Pointer,
            PointerType::Keyboard => Self::Keyboard,
            PointerType::Virtual => Self::Virtual,
        }
    }
}

/// Tracks the last-used [`Modality`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModalityTracker {
    current: Option<Modality>,
}

impl ModalityTracker {
    /// A key was pressed. Modifier keys on their own don't count, and neither do shortcut chords
    /// (Ctrl/Cmd + key), which React Aria also ignores so that copy/paste doesn't light up rings.
    pub fn key(&mut self, is_modifier_only: bool, is_command_chord: bool) {
        if !is_modifier_only && !is_command_chord {
            self.current = Some(Modality::Keyboard);
        }
    }

    /// A mouse button, pen or finger went down.
    pub fn pointer(&mut self) {
        self.current = Some(Modality::Pointer);
    }

    /// An assistive technology acted on the UI.
    pub fn assistive(&mut self) {
        self.current = Some(Modality::Virtual);
    }

    /// The last modality, or `None` before any input.
    pub fn current(&self) -> Option<Modality> {
        self.current
    }

    /// Should a focused element show its focus ring? True for every modality except pointer,
    /// including before any input (so focus placed at startup is visible).
    pub fn focus_visible(&self) -> bool {
        self.current != Some(Modality::Pointer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_visible_before_any_input() {
        assert!(ModalityTracker::default().focus_visible());
    }

    #[test]
    fn pointer_hides_ring_keyboard_shows_it() {
        let mut m = ModalityTracker::default();
        m.pointer();
        assert!(!m.focus_visible());
        m.key(false, false);
        assert!(m.focus_visible());
        assert_eq!(m.current(), Some(Modality::Keyboard));
    }

    #[test]
    fn modifiers_and_shortcuts_dont_switch_to_keyboard() {
        let mut m = ModalityTracker::default();
        m.pointer();
        m.key(true, false); // Shift alone
        m.key(false, true); // Ctrl+C
        assert!(!m.focus_visible());
    }

    #[test]
    fn assistive_technology_shows_ring() {
        let mut m = ModalityTracker::default();
        m.pointer();
        m.assistive();
        assert!(m.focus_visible());
        assert_eq!(m.current(), Some(Modality::Virtual));
    }
}
