//! When a tooltip shows (Radix Tooltip, Base UI Tooltip, React Aria `useTooltipTriggerState`,
//! WCAG 1.4.13). Pure: the caller describes each frame.
//!
//! - **Hover** opens it after a delay (Base UI 600 ms; Radix 700, React Aria 1500). Touch never
//!   does (hover means nothing on a touch screen). It stays while the pointer is on the trigger,
//!   on the tooltip, or crossing between them (hoverable, WCAG 1.4.13), and closes when it
//!   leaves.
//! - **Warm group:** while another tooltip is open, or for a short time after one closed (Base
//!   UI 400 ms, Radix 300), the next opens at once, so moving along a toolbar reads each.
//! - **Keyboard focus** opens it at once; focus from a pointer press doesn't. Losing focus
//!   closes it. Hovered and focused: whichever ends first closes it (React Spectrum).
//! - **Escape** closes it (focus stays); a **press** on the trigger closes it and cancels a
//!   pending open. Either way it stays closed until the pointer leaves and focus leaves.
//! - **Disabled**, or the **window in the background**: closed, and nothing is held against
//!   the next hover (Radix: hover works again without a pointer leave).

/// Delays, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipConfig {
    /// Hover time before it opens.
    pub delay: f64,
    /// After a tooltip closes, the next one opens at once for this long.
    pub group_timeout: f64,
}

impl Default for TooltipConfig {
    fn default() -> Self {
        Self { delay: 0.6, group_timeout: 0.4 }
    }
}

/// One frame of input for one tooltip.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TooltipFrame {
    /// Seconds.
    pub now: f64,
    /// A mouse or pen is over the trigger, the tooltip, or the way between them.
    pub hovered: bool,
    /// The trigger has focus that came from the keyboard (focus-visible).
    pub focus_visible: bool,
    /// The trigger was pressed (pointer down, or activated by key) this frame.
    pub pressed: bool,
    /// Escape was pressed this frame (and nothing closer used it).
    pub escape: bool,
    /// The trigger is disabled, or the tooltip has nothing to say.
    pub disabled: bool,
    /// The window has focus.
    pub window_focused: bool,
    /// Another tooltip in the group is open, or one closed less than `group_timeout` ago.
    pub warm: bool,
}

/// What happened this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipChange {
    /// It opened.
    Opened,
    /// It closed.
    Closed,
}

/// One tooltip's state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tooltip {
    open: bool,
    hover_since: Option<f64>,
    /// Closed by Escape or a press: stays closed until the pointer and focus leave.
    suppressed: bool,
    was_hovered: bool,
    was_focused: bool,
}

impl Tooltip {
    /// Open now?
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// When a pending hover open is due (repaint then).
    pub fn deadline(&self, config: &TooltipConfig) -> Option<f64> {
        self.hover_since.filter(|_| !self.open && !self.suppressed).map(|t| t + config.delay)
    }

    /// Close it from outside (another tooltip in the group opened). No suppression.
    pub fn close(&mut self) -> Option<TooltipChange> {
        self.hover_since = None;
        self.set(false)
    }

    /// Feed one frame.
    pub fn update(&mut self, config: &TooltipConfig, f: &TooltipFrame) -> Option<TooltipChange> {
        let entered_focus = f.focus_visible && !self.was_focused;
        let left_hover = self.was_hovered && !f.hovered;
        let left_focus = self.was_focused && !f.focus_visible;
        self.was_hovered = f.hovered;
        self.was_focused = f.focus_visible;

        if f.disabled || !f.window_focused {
            self.suppressed = false;
            return self.close();
        }
        if f.pressed || (f.escape && self.open) {
            self.suppressed = true;
            return self.close();
        }
        if self.suppressed {
            if f.hovered || f.focus_visible {
                return None;
            }
            self.suppressed = false;
        }
        if !f.hovered {
            self.hover_since = None;
        }
        if self.open {
            // Whichever source ends first closes it; with neither left, it closes too.
            if left_hover || left_focus || (!f.hovered && !f.focus_visible) {
                return self.close();
            }
            return None;
        }
        // Focus arriving opens it; focus that stays doesn't reopen it once something else closed
        // it (another tooltip in the group opened: the two would take turns).
        if entered_focus {
            return self.set(true);
        }
        if f.hovered {
            let since = *self.hover_since.get_or_insert(f.now);
            if f.warm || f.now - since >= config.delay - 1e-9 {
                return self.set(true);
            }
        }
        None
    }

    fn set(&mut self, open: bool) -> Option<TooltipChange> {
        if self.open == open {
            return None;
        }
        self.open = open;
        if open {
            self.hover_since = None;
        }
        Some(if open { TooltipChange::Opened } else { TooltipChange::Closed })
    }
}

/// The tooltips of one window: one open at a time, and the warm window after one closes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TooltipGroup {
    open: Option<u64>,
    closed_at: Option<f64>,
}

impl TooltipGroup {
    /// The tooltip open now.
    pub fn open(&self) -> Option<u64> {
        self.open
    }

    /// Does the next tooltip open at once?
    pub fn is_warm(&self, now: f64, config: &TooltipConfig) -> bool {
        self.open.is_some() || self.closed_at.is_some_and(|t| now < t + config.group_timeout)
    }

    /// `id` opened: returns the one it replaces, which must close.
    pub fn opened(&mut self, id: u64) -> Option<u64> {
        self.open.replace(id).filter(|o| *o != id)
    }

    /// `id` closed at `now`.
    pub fn closed(&mut self, id: u64, now: f64) {
        if self.open == Some(id) {
            self.open = None;
            self.closed_at = Some(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: TooltipConfig = TooltipConfig { delay: 0.6, group_timeout: 0.4 };

    fn f(now: f64) -> TooltipFrame {
        TooltipFrame { now, window_focused: true, ..TooltipFrame::default() }
    }

    fn hover(now: f64) -> TooltipFrame {
        TooltipFrame { hovered: true, ..f(now) }
    }

    #[test]
    fn hover_opens_after_the_delay_and_leaving_closes() {
        let mut t = Tooltip::default();
        assert_eq!(t.update(&C, &hover(0.0)), None);
        assert_eq!(t.deadline(&C), Some(0.6));
        assert_eq!(t.update(&C, &hover(0.599)), None);
        assert_eq!(t.update(&C, &hover(0.6)), Some(TooltipChange::Opened));
        assert_eq!(t.update(&C, &hover(5.0)), None, "stays while hovered");
        assert_eq!(t.update(&C, &f(5.1)), Some(TooltipChange::Closed));
    }

    #[test]
    fn leaving_before_the_delay_restarts_it() {
        // S1 "will not show a tooltip if the trigger is left during warmup".
        let mut t = Tooltip::default();
        t.update(&C, &hover(0.0));
        t.update(&C, &f(0.5));
        assert_eq!(t.update(&C, &hover(0.55)), None);
        assert_eq!(t.update(&C, &hover(1.0)), None);
        assert_eq!(t.update(&C, &hover(1.15)), Some(TooltipChange::Opened));
    }

    #[test]
    fn warm_opens_at_once() {
        let mut t = Tooltip::default();
        assert_eq!(t.update(&C, &TooltipFrame { warm: true, ..hover(0.0) }), Some(TooltipChange::Opened));
    }

    #[test]
    fn keyboard_focus_opens_at_once_and_blur_closes() {
        let mut t = Tooltip::default();
        let focus = TooltipFrame { focus_visible: true, ..f(0.0) };
        assert_eq!(t.update(&C, &focus), Some(TooltipChange::Opened));
        assert_eq!(t.update(&C, &f(0.1)), Some(TooltipChange::Closed));
    }

    #[test]
    fn closed_by_the_group_while_focused_it_stays_closed_until_focus_comes_again() {
        let mut t = Tooltip::default();
        let focus = TooltipFrame { focus_visible: true, ..f(0.0) };
        t.update(&C, &focus);
        assert_eq!(t.close(), Some(TooltipChange::Closed));
        assert_eq!(t.update(&C, &TooltipFrame { now: 0.1, ..focus }), None);
        t.update(&C, &f(0.2));
        assert_eq!(t.update(&C, &TooltipFrame { now: 0.3, ..focus }), Some(TooltipChange::Opened));
    }

    #[test]
    fn hovered_and_focused_whichever_ends_first_closes() {
        let mut t = Tooltip::default();
        let both = TooltipFrame { focus_visible: true, hovered: true, ..f(0.0) };
        t.update(&C, &both);
        assert!(t.is_open());
        assert_eq!(t.update(&C, &TooltipFrame { focus_visible: true, ..f(0.1) }), Some(TooltipChange::Closed), "hover left");
        let mut t = Tooltip::default();
        t.update(&C, &both);
        assert_eq!(t.update(&C, &hover(0.1)), Some(TooltipChange::Closed), "focus left");
    }

    #[test]
    fn escape_and_press_close_and_hold_until_leave() {
        for close in [TooltipFrame { escape: true, ..hover(1.0) }, TooltipFrame { pressed: true, ..hover(1.0) }] {
            let mut t = Tooltip::default();
            t.update(&C, &hover(0.0));
            t.update(&C, &hover(0.6));
            assert_eq!(t.update(&C, &close), Some(TooltipChange::Closed));
            assert_eq!(t.update(&C, &hover(10.0)), None, "still hovered: stays closed");
            assert_eq!(t.update(&C, &TooltipFrame { warm: true, ..hover(11.0) }), None);
            t.update(&C, &f(12.0));
            t.update(&C, &hover(12.1));
            assert_eq!(t.update(&C, &hover(12.7)), Some(TooltipChange::Opened), "opens again after leaving");
        }
    }

    #[test]
    fn a_press_before_the_delay_cancels_the_open() {
        // BU "should not open when the trigger was clicked before delay duration".
        let mut t = Tooltip::default();
        t.update(&C, &hover(0.0));
        t.update(&C, &TooltipFrame { pressed: true, ..hover(0.3) });
        assert_eq!(t.update(&C, &hover(5.0)), None);
        assert_eq!(t.deadline(&C), None);
    }

    #[test]
    fn escape_while_closed_is_not_a_suppression() {
        let mut t = Tooltip::default();
        t.update(&C, &TooltipFrame { escape: true, ..hover(0.0) });
        assert_eq!(t.update(&C, &hover(0.6)), Some(TooltipChange::Opened));
    }

    #[test]
    fn disabled_or_window_blur_closes_without_holding() {
        let mut t = Tooltip::default();
        t.update(&C, &TooltipFrame { focus_visible: true, ..f(0.0) });
        assert_eq!(t.update(&C, &TooltipFrame { disabled: true, focus_visible: true, ..f(0.1) }), Some(TooltipChange::Closed));
        assert_eq!(t.update(&C, &TooltipFrame { disabled: true, hovered: true, ..f(5.0) }), None);
        let mut t = Tooltip::default();
        t.update(&C, &hover(0.0));
        t.update(&C, &hover(0.6));
        assert_eq!(t.update(&C, &TooltipFrame { window_focused: false, ..hover(1.0) }), Some(TooltipChange::Closed));
        // Back: hover works again without leaving first (Radix).
        t.update(&C, &hover(2.0));
        assert_eq!(t.update(&C, &hover(2.6)), Some(TooltipChange::Opened));
    }

    #[test]
    fn the_group_keeps_one_open_and_stays_warm_briefly() {
        let mut g = TooltipGroup::default();
        assert!(!g.is_warm(0.0, &C));
        assert_eq!(g.opened(1), None);
        assert!(g.is_warm(0.0, &C));
        assert_eq!(g.opened(2), Some(1), "1 must close");
        assert_eq!(g.opened(2), None);
        g.closed(1, 1.0);
        assert_eq!(g.open(), Some(2), "a stale close doesn't clear the open one");
        g.closed(2, 1.0);
        assert!(g.is_warm(1.399, &C));
        assert!(!g.is_warm(1.4, &C));
    }
}
