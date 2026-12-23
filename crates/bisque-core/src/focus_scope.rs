//! Focus scopes: keep Tab inside a dialog, put focus back where it was when a popup closes, and
//! focus the first control when one opens. A port of React Aria's `FocusScope`
//! (`react-aria/src/focus/FocusScope.tsx`) and its `FocusManager`.
//!
//! - **contain**: Tab and Shift+Tab wrap inside the scope; focus that leaves it (a click on
//!   something outside) is pulled back to the last focused element inside. Tab with Ctrl, Alt or
//!   Cmd is left alone.
//! - **restore**: remember what had focus when the scope opened; when it closes, focus that again,
//!   but only if focus was still inside the scope (or nowhere): if the user already moved on,
//!   leave them there. If that element is gone, focus is lost (as in a browser, focus goes to
//!   the body); the caller may pick a fallback.
//! - **restore without contain** (a popover rendered elsewhere): tabbing past its last element goes
//!   to whatever comes *after* the element focus came from, and Shift+Tab past its first goes to
//!   whatever is *before* it, so the popup behaves as if it sat right after its trigger.
//! - **auto focus**: on open, focus the first tabbable element, unless something inside already
//!   has focus.
//! - Nested scopes: ask the innermost scope that contains focus first; a scope that doesn't
//!   contain or restore returns `None`, and the next one out decides.
//!
//! Elements are any `W: Clone + PartialEq` (egui `Id`s in practice). Lists of tabbable elements
//! come from the caller, in tab order.

/// What a scope does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FocusScopeConfig {
    /// Trap Tab inside and pull escaping focus back.
    pub contain: bool,
    /// Put focus back on close.
    pub restore: bool,
    /// Focus the first tabbable element on open.
    pub auto_focus: bool,
}

impl FocusScopeConfig {
    /// A modal dialog: trap, restore, auto focus.
    pub const MODAL: Self = Self { contain: true, restore: true, auto_focus: true };
    /// A popover or menu: restore and auto focus, no trap.
    pub const POPUP: Self = Self { contain: false, restore: true, auto_focus: true };
}

/// One open scope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusScope<W> {
    config: FocusScopeConfig,
    restore_to: Option<W>,
    last_focused: Option<W>,
}

impl<W: Clone + PartialEq> FocusScope<W> {
    /// Open a scope. `focused` is what has focus now (it becomes the element to restore to);
    /// `tabbables` are the scope's tabbable elements in order. Returns the scope and the element
    /// to auto focus, if any.
    pub fn open(config: FocusScopeConfig, focused: Option<W>, tabbables: &[W]) -> (Self, Option<W>) {
        let inside = focused.as_ref().is_some_and(|f| tabbables.contains(f));
        let auto = if config.auto_focus && !inside { tabbables.first().cloned() } else { None };
        let scope =
            Self { config, restore_to: if inside { None } else { focused.clone() }, last_focused: auto.clone().or(if inside { focused } else { None }) };
        (scope, auto)
    }

    /// Its settings.
    pub fn config(&self) -> FocusScopeConfig {
        self.config
    }

    /// Change its settings while it is open (a popover that becomes modal on a small window).
    pub fn set_config(&mut self, config: FocusScopeConfig) {
        self.config = config;
    }

    /// The element focus returns to on close.
    pub fn restore_to(&self) -> Option<&W> {
        self.restore_to.as_ref()
    }

    /// Tab (or Shift+Tab with `backwards`) was pressed while `focused` is inside this scope.
    /// `scope` is the scope's tabbable elements and `page` all tabbable elements, both in tab
    /// order. Returns where focus goes, or `None` to let Tab do its usual thing (the key is then
    /// not consumed). `other_modifier` is Ctrl, Alt or Cmd being held.
    pub fn tab(&self, focused: &W, backwards: bool, other_modifier: bool, scope: &[W], page: &[W]) -> Option<W> {
        if other_modifier || !scope.contains(focused) {
            return None;
        }
        let at = scope.iter().position(|w| w == focused)?;
        if self.config.contain {
            let n = scope.len();
            let next = if backwards { (at + n - 1) % n } else { (at + 1) % n };
            return Some(scope[next].clone());
        }
        if !self.config.restore {
            return None;
        }
        // Not contained: only leaving the scope is special.
        let leaving = if backwards { at == 0 } else { at + 1 == scope.len() };
        if !leaving {
            return None;
        }
        let restore = self.restore_to.as_ref().filter(|r| page.contains(r))?;
        let from = page.iter().position(|w| w == restore)?;
        let outside = |w: &&W| !scope.contains(w);
        if backwards {
            page[..from].iter().rev().find(outside).cloned()
        } else {
            page[from + 1..].iter().find(outside).cloned()
        }
    }

    /// Focus moved to `to` (`inside`: it is in this scope). Returns where focus must go instead:
    /// back inside, for a containing scope that focus tried to leave.
    pub fn focus_moved(&mut self, to: Option<&W>, inside: bool) -> Option<W> {
        if inside {
            self.last_focused = to.cloned();
            return None;
        }
        if self.config.contain {
            return self.last_focused.clone();
        }
        None
    }

    /// Does closing it move the focus? Not if the user moved it out of the scope.
    pub fn gives_back(&self, focused: Option<&W>, focus_inside: bool) -> bool {
        self.config.restore && (focused.is_none() || focus_inside)
    }

    /// The scope closes. `focused` is what has focus now and `focus_inside` whether it is in
    /// this scope; `exists` says whether an element is still there. Returns what to focus.
    pub fn close(self, focused: Option<&W>, focus_inside: bool, exists: impl Fn(&W) -> bool) -> Option<W> {
        if !self.gives_back(focused, focus_inside) {
            return None;
        }
        self.restore_to.filter(|r| exists(r))
    }

    /// The scope's previously focused element went away: React Aria hands the restore target
    /// to a nested scope's parent; here the caller sets the new one.
    pub fn set_restore_to(&mut self, to: Option<W>) {
        self.restore_to = to;
    }
}

/// React Aria `FocusManager.focusNext` / `focusPrevious` over `order`: the next (or previous)
/// element after `from` that `accept` allows, wrapping if asked. With no `from`, starts at the
/// beginning (or end).
pub fn focus_next<'a, W: PartialEq>(order: &'a [W], from: Option<&W>, backwards: bool, wrap: bool, accept: impl Fn(&W) -> bool) -> Option<&'a W> {
    let n = order.len();
    let start = from.and_then(|f| order.iter().position(|w| w == f));
    let steps: Box<dyn Iterator<Item = usize>> = match (start, backwards) {
        (None, false) => Box::new(0..n),
        (None, true) => Box::new((0..n).rev()),
        (Some(s), false) if wrap => Box::new((1..n).map(move |k| (s + k) % n)),
        (Some(s), false) => Box::new(s + 1..n),
        (Some(s), true) if wrap => Box::new((1..n).map(move |k| (s + n - k) % n)),
        (Some(s), true) => Box::new((0..s).rev()),
    };
    steps.map(|i| &order[i]).find(|w| accept(w))
}

#[cfg(test)]
mod tests;
