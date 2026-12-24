//! Roving scopes: one Tab stop for a row of controls (tabs, toolbars). Internal.
//!
//! A scope is pushed on a per-frame stack; every Bisque control laid out inside registers as
//! one item ([`begin_item`] before its widget exists, [`end_item`] after). A composite control
//! (a radio group) registers once and [`suspend`]s the scope for its parts.
//!
//! egui only lets a widget register for Tab focus when it's created, and a control's id isn't
//! known before then, so the stop is chosen by position from the previous frame's items: the
//! focused one, else the scope's preference (selected tab, last focused item), else the first
//! enabled one. On the first frame the first enabled item takes it. If items move under the
//! focused one, egui drops its focus; [`end_item`] gives it back the same frame.

use bisque_core::roving::{self, Orientation};
use egui::{Context, Id};

/// One item: the id to focus, every id that belongs to it, and whether it's disabled.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Entry {
    pub focus: Id,
    pub ids: Vec<Id>,
    pub disabled: bool,
}

#[derive(Clone)]
struct Frame {
    scope: Id,
    orientation: Orientation,
    stop: Option<usize>,
    /// Every enabled item is a Tab stop.
    all: bool,
    begun: usize,
    stop_given: bool,
    /// Without a usable item last frame: this one is the stop, if it comes.
    prefer: Option<Id>,
    focused: Option<Id>,
    entries: Vec<Entry>,
}

type Stack = Vec<Option<Frame>>;

fn stack_id() -> Id {
    Id::NULL.with("bisque::rove")
}

fn with_stack<R>(ctx: &Context, f: impl FnOnce(&mut Stack) -> R) -> R {
    ctx.data_mut(|d| f(d.get_temp_mut_or_default::<Stack>(stack_id())))
}

/// Is what is laid out now an item of a scope (its arrow keys are the scope's)?
pub(crate) fn inside(ctx: &Context) -> bool {
    with_stack(ctx, |s| matches!(s.last(), Some(Some(_))))
}

/// The previous frame's items of `scope`.
pub(crate) fn previous(ctx: &Context, scope: Id) -> Vec<Entry> {
    ctx.data(|d| d.get_temp(scope.with("bisque::rove-entries"))).unwrap_or_default()
}

/// Which of `entries` holds focus.
pub(crate) fn focused_in(ctx: &Context, entries: &[Entry]) -> Option<usize> {
    let f = ctx.memory(|m| m.focused())?;
    entries.iter().position(|e| e.ids.contains(&f))
}

/// Start a scope. `preferred` is a position in the previous frame's items.
pub(crate) fn push(ctx: &Context, scope: Id, orientation: Orientation, preferred: impl FnOnce(&[Entry]) -> Option<usize>) {
    push_with(ctx, scope, orientation, preferred, true);
}

/// Start a scope where only the focused item is a Tab stop (a menu: Tab from its trigger must
/// not land in it, and Tab from an item leaves it). `push` with `default_stop: false`.
pub(crate) fn push_focused_only(ctx: &Context, scope: Id, orientation: Orientation) {
    push_with(ctx, scope, orientation, |_| None, false);
}

/// Start the scope of a grid cell's controls: every enabled one is a Tab stop while focus is in the
/// cell (`entered`), and none otherwise.
pub(crate) fn push_cell(ctx: &Context, scope: Id, entered: bool) {
    push_with(ctx, scope, Orientation::Horizontal, |_| None, false);
    with_stack(ctx, |s| {
        if let Some(Some(f)) = s.last_mut() {
            f.all = entered;
        }
    });
}

fn push_with(ctx: &Context, scope: Id, orientation: Orientation, preferred: impl FnOnce(&[Entry]) -> Option<usize>, default_stop: bool) {
    let prev = previous(ctx, scope);
    let focused = ctx.memory(|m| m.focused());
    let stop = if prev.is_empty() {
        None
    } else {
        let at = focused_in(ctx, &prev);
        if default_stop {
            let pref = preferred(&prev);
            roving::tab_stop(prev.len(), at, pref, |i| prev[i].disabled)
        } else {
            at.filter(|&i| !prev[i].disabled)
        }
    };
    // Without a default stop, "nothing chosen" means no stop at all.
    let frame = Frame { scope, orientation, stop, all: false, begun: 0, stop_given: !default_stop, prefer: None, focused, entries: Vec::new() };
    with_stack(ctx, |s| s.push(Some(frame)));
}

/// While the scope just started had no usable item last frame, `item` is the Tab stop, not the
/// first one: a dialog that opens focuses what it finds then (and before, it is laid out once
/// with everything disabled).
pub(crate) fn prefer(ctx: &Context, item: Id) {
    with_stack(ctx, |s| {
        if let Some(Some(f)) = s.last_mut() {
            f.prefer = Some(item);
        }
    });
}

/// End the scope: its items this frame (also kept for the next frame).
pub(crate) fn pop(ctx: &Context) -> Vec<Entry> {
    let frame = with_stack(ctx, |s| s.pop()).flatten();
    let Some(frame) = frame else { return Vec::new() };
    ctx.data_mut(|d| d.insert_temp(frame.scope.with("bisque::rove-entries"), frame.entries.clone()));
    frame.entries
}

/// Hide the scope from a composite control's parts.
pub(crate) fn suspend(ctx: &Context) {
    with_stack(ctx, |s| s.push(None));
}

/// Undo [`suspend`].
pub(crate) fn resume(ctx: &Context) {
    with_stack(ctx, |s| {
        s.pop();
    });
}

/// An item's place in a scope.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Slot {
    /// This item is the Tab stop.
    pub stop: bool,
    /// The scope's orientation (a composite inside uses the other axis).
    pub orientation: Orientation,
}

/// Call before creating an item's widget. `None`: not in a scope; focus as usual.
pub(crate) fn begin_item(ctx: &Context, disabled: bool) -> Option<Slot> {
    begin(ctx, None, disabled)
}

/// [`begin_item`] for a widget whose id is known.
pub(crate) fn begin(ctx: &Context, id: Option<Id>, disabled: bool) -> Option<Slot> {
    with_stack(ctx, |s| {
        let f = s.last_mut()?.as_mut()?;
        let index = f.begun;
        f.begun += 1;
        let stop = match f.stop {
            // Nothing chosen from last frame (first frame, or nothing was usable): the first
            // enabled item takes it.
            _ if f.all => !disabled,
            None => !f.stop_given && !disabled && (f.prefer.is_none() || f.prefer == id),
            Some(i) => i == index && !disabled,
        };
        f.stop_given |= stop;
        Some(Slot { stop, orientation: f.orientation })
    })
}

/// Call after creating an item's widget.
pub(crate) fn end_item(ctx: &Context, entry: Entry) {
    let heal = with_stack(ctx, |s| {
        let f = s.last_mut()?.as_mut()?;
        let heal = f.focused.filter(|id| entry.ids.contains(id) && !entry.disabled);
        f.entries.push(entry);
        heal
    });
    // The focused item moved and wasn't made focusable this frame, so egui dropped its focus
    // (nothing has focus now). Only then: if focus went somewhere else this frame (a click on
    // another item), that wins.
    if let Some(id) = heal {
        if ctx.memory(|m| m.focused()).is_none() {
            ctx.memory_mut(|m| m.request_focus(id));
            // Until it was drawn with the focus, egui takes the arrow keys for its own.
            ctx.request_repaint();
        }
    }
}

/// The focused item is gone: which of `now` takes the focus, the one after it in `before`, else the
/// one before it. `None` when nothing was lost, or nothing is left.
pub(crate) fn heir(ctx: &Context, before: &[Entry], now: &[Entry]) -> Option<usize> {
    let gone = focused_in(ctx, before)?;
    if focused_in(ctx, now).is_some() {
        return None;
    }
    neighbour(before, gone, now)
}

/// Which of `now` stands in for the item `gone` of `before`.
pub(crate) fn neighbour(before: &[Entry], gone: usize, now: &[Entry]) -> Option<usize> {
    let near = before[gone + 1..].iter().chain(before[..gone].iter().rev());
    near.filter_map(|e| now.iter().position(|n| n.focus == e.focus && !n.disabled)).next()
}

/// The items that went while a popup opened from them has the focus: it gives it back to the item that
/// [`heir`] would have chosen.
pub(crate) fn leave_heirs(ctx: &Context, before: &[Entry], now: &[Entry]) {
    if before == now {
        return;
    }
    for (at, entry) in before.iter().enumerate() {
        // Only a part of it went: what it is made of sees to that (a radio group in a toolbar).
        if now.iter().any(|n| !n.disabled && n.ids.iter().any(|id| entry.ids.contains(id))) {
            continue;
        }
        let gone = entry.ids.iter().copied().filter(|id| !now.iter().any(|n| n.ids.contains(id)));
        if let Some(heir) = neighbour(before, at, now) {
            crate::host::inherit_focus(ctx, gone, now[heir].focus);
        }
    }
}

/// The items of a list that is no scope, such as the headers of an accordion, are `now`: what [`heir`] and
/// [`leave_heirs`] do.
pub(crate) fn follow(ctx: &Context, list: Id, now: Vec<Entry>) {
    let before = previous(ctx, list);
    if before == now {
        return;
    }
    leave_heirs(ctx, &before, &now);
    if let Some(t) = heir(ctx, &before, &now) {
        ctx.memory_mut(|m| m.request_focus(now[t].focus));
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(list.with("bisque::rove-entries"), now));
}

/// Navigation keys pressed this frame, without Ctrl, Alt or Cmd (those are shortcuts). Shift
/// is allowed (Base UI). Arrows, Home and End only.
pub(crate) fn nav_keys(ctx: &Context) -> Vec<roving::NavKey> {
    use bisque_core::locale::Arrow;
    use roving::NavKey;
    ctx.input(|i| {
        i.events
            .iter()
            .filter_map(|e| match e {
                egui::Event::Key { key, pressed: true, modifiers, .. } if !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd) => {
                    Some(match key {
                        egui::Key::ArrowUp => NavKey::Arrow(Arrow::Up),
                        egui::Key::ArrowDown => NavKey::Arrow(Arrow::Down),
                        egui::Key::ArrowLeft => NavKey::Arrow(Arrow::Left),
                        egui::Key::ArrowRight => NavKey::Arrow(Arrow::Right),
                        egui::Key::Home => NavKey::Home,
                        egui::Key::End => NavKey::End,
                        _ => return None,
                    })
                }
                _ => None,
            })
            .collect()
    })
}

/// Move through `entries` from the focused one by this frame's keys; returns where focus
/// ends up if any key was handled (also when it stays put: End on the last item still counts,
/// so automatic tabs select it).
pub(crate) fn navigate(ctx: &Context, entries: &[Entry], rover: roving::Roving) -> Option<usize> {
    let mut at = focused_in(ctx, entries)?;
    let mut handled = false;
    for key in nav_keys(ctx) {
        if let Some(t) = rover.target(entries.len(), Some(at), key, |i| entries[i].disabled) {
            at = t;
            handled = true;
        }
    }
    handled.then_some(at)
}
