//! Radio group keyboard logic (APG radio group; React Aria `useRadioGroup`).
//!
//! One Tab stop for the whole group (roving tabindex), arrows move **and check**, with
//! wrapping and skipping disabled radios. Positions are indices into the radios in order.

use crate::geometry::Axis;
use crate::locale::{arrow_step, Arrow, Direction, Step};
use crate::navigation::{self, Wrap};

/// The radio that is in the Tab order: the focused one while focus is in the group, else the
/// checked one, else the first enabled one (APG). `None` when every radio is disabled.
pub fn tab_stop(len: usize, checked: Option<usize>, focused: Option<usize>, disabled: impl Fn(usize) -> bool) -> Option<usize> {
    let usable = |i: &usize| *i < len && !disabled(*i);
    focused.filter(usable).or(checked.filter(usable)).or_else(|| navigation::first(len, disabled))
}

/// A key the group handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadioKey {
    /// An arrow key (both axes work in any orientation, APG).
    Arrow(Arrow),
    /// Space: check the focused radio.
    Space,
}

/// What a key does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Move focus here.
    pub focus: Option<usize>,
    /// Check this radio (`None`: no change).
    pub check: Option<usize>,
}

/// Handle `key` with focus on `focused`. Arrows wrap and skip disabled radios; Left/Right swap
/// in right-to-left layouts. Read-only groups move focus but never check (React Aria).
pub fn on_key(
    len: usize,
    focused: usize,
    checked: Option<usize>,
    key: RadioKey,
    direction: Direction,
    read_only: bool,
    disabled: impl Fn(usize) -> bool,
) -> Outcome {
    if focused >= len || disabled(focused) {
        return Outcome::default();
    }
    match key {
        RadioKey::Space => Outcome { focus: None, check: (!read_only && checked != Some(focused)).then_some(focused) },
        RadioKey::Arrow(arrow) => {
            let axis = if matches!(arrow, Arrow::Up | Arrow::Down) { Axis::Y } else { Axis::X };
            let target = match arrow_step(arrow, axis, direction) {
                Some(Step::Forward) => navigation::next(len, Some(focused), Wrap::Wrap, &disabled),
                Some(Step::Backward) => navigation::prev(len, Some(focused), Wrap::Wrap, &disabled),
                None => None,
            };
            match target {
                Some(t) if t != focused => Outcome { focus: Some(t), check: (!read_only).then_some(t) },
                // A lone enabled radio: an arrow still checks it (browsers do).
                Some(t) => Outcome { focus: None, check: (!read_only && checked != Some(t)).then_some(t) },
                None => Outcome::default(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: fn(usize) -> bool = |_| false;
    const LTR: Direction = Direction::Ltr;

    #[test]
    fn tab_stop_prefers_focused_then_checked_then_first_enabled() {
        assert_eq!(tab_stop(3, Some(2), Some(1), NONE), Some(1));
        assert_eq!(tab_stop(3, Some(2), None, NONE), Some(2));
        assert_eq!(tab_stop(3, None, None, |i| i == 0), Some(1));
        assert_eq!(tab_stop(3, Some(2), None, |i| i == 2), Some(0), "a disabled checked radio is skipped");
        assert_eq!(tab_stop(3, None, None, |_| true), None);
        assert_eq!(tab_stop(0, None, None, NONE), None);
        assert_eq!(tab_stop(2, Some(5), Some(9), NONE), Some(0), "stale positions");
    }

    #[test]
    fn arrows_move_check_and_wrap() {
        let k = |key, from| on_key(3, from, Some(from), RadioKey::Arrow(key), LTR, false, NONE);
        assert_eq!(k(Arrow::Down, 0), Outcome { focus: Some(1), check: Some(1) });
        assert_eq!(k(Arrow::Right, 2), Outcome { focus: Some(0), check: Some(0) });
        assert_eq!(k(Arrow::Up, 0), Outcome { focus: Some(2), check: Some(2) });
        assert_eq!(k(Arrow::Left, 1), Outcome { focus: Some(0), check: Some(0) });
    }

    #[test]
    fn rtl_swaps_left_and_right_only() {
        let k = |key| on_key(3, 1, Some(1), RadioKey::Arrow(key), Direction::Rtl, false, NONE).focus;
        assert_eq!(k(Arrow::Left), Some(2));
        assert_eq!(k(Arrow::Right), Some(0));
        assert_eq!(k(Arrow::Down), Some(2));
        assert_eq!(k(Arrow::Up), Some(0));
    }

    #[test]
    fn disabled_radios_are_skipped() {
        assert_eq!(on_key(4, 0, Some(0), RadioKey::Arrow(Arrow::Down), LTR, false, |i| i == 1 || i == 2).focus, Some(3));
    }

    #[test]
    fn space_checks_only_when_unchecked() {
        assert_eq!(on_key(3, 1, None, RadioKey::Space, LTR, false, NONE).check, Some(1));
        assert_eq!(on_key(3, 1, Some(1), RadioKey::Space, LTR, false, NONE).check, None);
    }

    #[test]
    fn read_only_moves_but_never_checks() {
        assert_eq!(on_key(3, 0, Some(0), RadioKey::Arrow(Arrow::Down), LTR, true, NONE), Outcome { focus: Some(1), check: None });
        assert_eq!(on_key(3, 1, None, RadioKey::Space, LTR, true, NONE), Outcome::default());
    }

    #[test]
    fn a_lone_radio_is_checked_by_an_arrow() {
        assert_eq!(on_key(3, 1, None, RadioKey::Arrow(Arrow::Down), LTR, false, |i| i != 1), Outcome { focus: None, check: Some(1) });
    }

    #[test]
    fn focus_on_a_disabled_or_missing_radio_does_nothing() {
        assert_eq!(on_key(3, 1, None, RadioKey::Arrow(Arrow::Down), LTR, false, |i| i == 1), Outcome::default());
        assert_eq!(on_key(3, 7, None, RadioKey::Space, LTR, false, NONE), Outcome::default());
    }
}
