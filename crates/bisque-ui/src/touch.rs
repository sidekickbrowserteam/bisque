//! Fingers, told the same way on every system.

use egui::{Event, TouchPhase};

/// In a browser eframe tells of a finger's press before the finger itself, and says of a cancelled finger only that. On
/// other systems it is first the finger, then its press, and the pointer is gone when it is cancelled. Make it so everywhere:
/// what reads the events in their order takes the press for a mouse's else.
pub(crate) fn as_elsewhere(events: &mut Vec<Event>) {
    for i in 1..events.len() {
        let press = matches!(events[i - 1], Event::PointerButton { pressed: true, .. });
        if press && matches!(events[i], Event::Touch { phase: TouchPhase::Start, .. }) {
            events.swap(i - 1, i);
        }
    }
    let cancelled = events.iter().rposition(|e| matches!(e, Event::Touch { phase: TouchPhase::Cancel, .. }));
    if let Some(next) = cancelled.map(|at| at + 1).filter(|next| !matches!(events.get(*next), Some(Event::PointerGone))) {
        events.insert(next, Event::PointerGone);
    }
}
