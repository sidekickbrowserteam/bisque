//! The on-screen keyboard.
//!
//! An Android keyboard doesn't press keys. It has a copy of the text, changes it - a letter, a whole word it corrected, a
//! word swiped - and says what the text is now. winit drops that. So after each frame the copy is made to be the text of
//! the field that has the focus, and before each frame it is looked at: what changed in it is done in the field, by the
//! events that a keyboard with keys would have caused, so a component can't tell the difference.

use egui::text::{CCursor, CCursorRange, CharIndex};
use egui::text_edit::TextEditState;
use egui::{Context, Event, Id, Key, Modifiers, PlatformOutput};

/// Android takes a new copy at its own time. Until then the old one is read, which nobody typed. After so many frames it
/// is given once more.
const LOST: u8 = 30;

/// The keyboard's copy: a text, and the start and the end of what is selected, in UTF-16 units as in Java.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Buffer {
    pub text: String,
    pub selection: (usize, usize),
}

/// One that takes keys and has no text of its own, a part of a date for example. Its copy is a space, so that the
/// keyboard has something to delete.
fn no_text() -> Buffer {
    Buffer { text: " ".into(), selection: (1, 1) }
}

struct Field {
    id: Id,
    /// The copy, as last given or read.
    known: Buffer,
    /// What was read before a new copy was given, and for how many frames.
    old: Option<(Buffer, u8)>,
}

#[derive(Default)]
pub(crate) struct Typing {
    field: Option<Field>,
    /// Where the keyboard wants the cursor after this frame, in characters.
    cursor: Option<(usize, usize)>,
}

impl Typing {
    /// Before a frame. `now` is the keyboard's copy.
    pub fn before(&mut self, ctx: &Context, now: Buffer, events: &mut Vec<Event>) {
        let Some(field) = &mut self.field else { return };
        if ctx.memory(|m| m.focused()) != Some(field.id) {
            return;
        }
        if field.old.as_ref().is_some_and(|(old, _)| *old == now) {
            return;
        }
        field.old = None;
        if now == field.known {
            return;
        }
        let state = TextEditState::load(ctx, field.id);
        let selection = (chars(&now.text, now.selection.0), chars(&now.text, now.selection.1));
        if now.text != field.known.text {
            let (from, to, new) = change(&field.known.text, &now.text);
            if let Some(mut state) = state {
                state.cursor.set_char_range(Some(range(from, to)));
                state.store(ctx, field.id);
                if new.is_empty() {
                    press(events, Key::Backspace);
                }
            } else {
                (from..to).for_each(|_| press(events, Key::Backspace));
            }
            for (i, line) in new.split('\n').enumerate() {
                if i > 0 {
                    press(events, Key::Enter);
                }
                if !line.is_empty() {
                    events.push(Event::Text(line.to_owned()));
                }
            }
            self.cursor = Some(selection);
        } else if let Some(mut state) = state {
            // Moved with the keyboard, by swiping over the space bar.
            state.cursor.set_char_range(Some(range(selection.0, selection.1)));
            state.store(ctx, field.id);
        }
        field.known = now;
    }

    /// After a frame. `now` is the keyboard's copy; what comes back is to be its new one.
    pub fn after(&mut self, ctx: &Context, out: &PlatformOutput, now: &Buffer) -> Option<Buffer> {
        let cursor = self.cursor.take();
        let Some(id) = ctx.memory(|m| m.focused()).filter(|_| out.ime.is_some()) else {
            self.field = None;
            return None;
        };
        let is = match TextEditState::load(ctx, id) {
            None => no_text(),
            Some(mut state) => {
                let Some(update) = &out.accesskit_update else {
                    // The only place where egui tells the text of a field. It stays on: somebody else may want it too.
                    ctx.enable_accesskit();
                    ctx.request_repaint();
                    return None;
                };
                let node = update.nodes.iter().find(|(n, _)| *n == id.accesskit_id());
                let text = node.and_then(|(_, n)| n.value()).unwrap_or_default().to_owned();
                if let Some((from, to)) = cursor.filter(|_| self.field.as_ref().is_some_and(|f| f.known.text == text)) {
                    state.cursor.set_char_range(Some(range(from, to)));
                    state.clone().store(ctx, id);
                }
                let end = text.chars().count();
                let (from, to) = state.cursor.char_range().map_or((end, end), |r| {
                    let [from, to] = r.sorted_cursors();
                    (from.index.0.min(end), to.index.0.min(end))
                });
                Buffer { selection: (units(&text, from), units(&text, to)), text }
            }
        };
        match &mut self.field {
            Some(f) if f.id == id && f.known == is => {
                let (_, frames) = f.old.as_mut()?;
                *frames += 1;
                if *frames < LOST {
                    return None;
                }
                *frames = 0;
            }
            _ => {
                let old = (*now != is).then(|| (now.clone(), 0));
                self.field = Some(Field { id, known: is.clone(), old });
            }
        }
        Some(is)
    }
}

fn press(events: &mut Vec<Event>, key: Key) {
    for pressed in [true, false] {
        events.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
    }
}

fn range(from: usize, to: usize) -> CCursorRange {
    CCursorRange::two(CCursor::new(CharIndex(from)), CCursor::new(CharIndex(to)))
}

/// What of `old` is replaced, in characters, and by what.
pub(crate) fn change(old: &str, new: &str) -> (usize, usize, String) {
    let (a, b): (Vec<char>, Vec<char>) = (old.chars().collect(), new.chars().collect());
    let start = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    let end = a[start..].iter().rev().zip(b[start..].iter().rev()).take_while(|(a, b)| a == b).count();
    (start, a.len() - end, b[start..b.len() - end].iter().collect())
}

/// The characters before a place in UTF-16 units.
pub(crate) fn chars(text: &str, units: usize) -> usize {
    let mut seen = 0;
    text.chars()
        .take_while(|c| {
            seen += c.len_utf16();
            seen <= units
        })
        .count()
}

/// The UTF-16 units before a character.
pub(crate) fn units(text: &str, chars: usize) -> usize {
    text.chars().take(chars).map(char::len_utf16).sum()
}
