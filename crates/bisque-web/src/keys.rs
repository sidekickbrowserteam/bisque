//! Which keys a hidden text field keeps, and which go to egui.

use egui::{Key, Modifiers};

/// What has the browser's focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    /// Not a text field: egui gets all keys.
    No,
    /// One line of text, `list` if its Up and Down belong to a list of suggestions.
    Line { list: bool },
    /// Several lines.
    Lines,
}

/// The field edits its text itself, and egui gets the text. So these keys must not go to egui as well.
pub(crate) fn field_keeps(field: Field, key: Option<Key>, m: Modifiers) -> bool {
    let list = match field {
        Field::No => return false,
        Field::Line { list } => list,
        Field::Lines => false,
    };
    // Without a key: letters of other scripts, dead keys, an input method.
    let Some(key) = key else { return true };
    // AltGr is Ctrl+Alt on Windows, and Option on a Mac: both write.
    if m.alt && !matches!(key, Key::ArrowUp | Key::ArrowDown) {
        return true;
    }
    match key {
        Key::Tab | Key::Escape => false,
        Key::Enter => field == Field::Lines && !m.command,
        Key::ArrowUp | Key::ArrowDown | Key::PageUp | Key::PageDown => !list && !m.alt,
        _ if is_function_key(key) => false,
        _ if !m.command => true,
        // Shortcuts are the app's, except those that edit.
        Key::A | Key::C | Key::V | Key::X | Key::Y | Key::Z => true,
        Key::ArrowLeft | Key::ArrowRight | Key::Home | Key::End | Key::Backspace | Key::Delete | Key::Insert => true,
        _ => false,
    }
}

/// Must the browser not act on a key that went to egui? It would click a button, scroll the page, or move the focus.
/// Its own shortcuts stay: reload, back, copy.
pub(crate) fn is_ours_alone(key: Option<Key>, m: Modifiers) -> bool {
    match key {
        Some(key) if is_function_key(key) => false,
        Some(Key::ArrowUp | Key::ArrowDown) => !m.command,
        _ => !m.command && !m.alt,
    }
}

fn is_function_key(key: Key) -> bool {
    let name = key.name();
    name.len() > 1 && name.strip_prefix('F').is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
}
