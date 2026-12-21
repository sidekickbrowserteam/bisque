//! Roving focus along a row or column: tabs, accordion headers, toolbars (APG "keyboard
//! navigation inside components"). One Tab stop; arrows along the orientation move it; Home
//! and End jump; disabled items are skipped. Positions are indices in order.

use crate::locale::{Arrow, Direction};
use crate::navigation::{self, Wrap};

/// Which way the items run (`aria-orientation`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Orientation {
    /// Side by side: Left/Right move (swapped in right-to-left layouts).
    #[default]
    Horizontal,
    /// One under the other: Up/Down move.
    Vertical,
}

/// A key roving focus handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavKey {
    /// An arrow key.
    Arrow(Arrow),
    /// Home: the first enabled item.
    Home,
    /// End: the last enabled item.
    End,
}

/// How a roving group moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Roving {
    /// Which arrows move.
    pub orientation: Orientation,
    /// Go round at the ends.
    pub wrap: Wrap,
    /// Layout direction (swaps Left/Right when horizontal).
    pub direction: Direction,
}

impl Roving {
    /// Where `key` moves focus from `from`; `None` when the key isn't ours (the other axis:
    /// leave it to the app or a control inside) or there is nowhere to go.
    pub fn target(&self, len: usize, from: Option<usize>, key: NavKey, disabled: impl Fn(usize) -> bool) -> Option<usize> {
        let forward = match (key, self.orientation) {
            (NavKey::Home, _) => return navigation::first(len, disabled),
            (NavKey::End, _) => return navigation::last(len, disabled),
            (NavKey::Arrow(Arrow::Down), Orientation::Vertical) => true,
            (NavKey::Arrow(Arrow::Up), Orientation::Vertical) => false,
            (NavKey::Arrow(Arrow::Right), Orientation::Horizontal) => !self.direction.is_rtl(),
            (NavKey::Arrow(Arrow::Left), Orientation::Horizontal) => self.direction.is_rtl(),
            _ => return None,
        };
        if forward {
            navigation::next(len, from, self.wrap, disabled)
        } else {
            navigation::prev(len, from, self.wrap, disabled)
        }
    }

    /// Whether `key` belongs to this group at all (so it can be kept from egui and the app).
    pub fn handles(&self, key: NavKey) -> bool {
        match key {
            NavKey::Home | NavKey::End => true,
            NavKey::Arrow(a) => {
                matches!((a, self.orientation), (Arrow::Up | Arrow::Down, Orientation::Vertical) | (Arrow::Left | Arrow::Right, Orientation::Horizontal))
            }
        }
    }
}

/// The item in the Tab order: the focused one while focus is inside, else `preferred` (the
/// selected tab, the last focused toolbar item), else the first enabled one.
pub fn tab_stop(len: usize, focused: Option<usize>, preferred: Option<usize>, disabled: impl Fn(usize) -> bool) -> Option<usize> {
    let usable = |i: &usize| *i < len && !disabled(*i);
    focused.filter(usable).or(preferred.filter(usable)).or_else(|| navigation::first(len, disabled))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: fn(usize) -> bool = |_| false;

    fn r(orientation: Orientation, wrap: Wrap, direction: Direction) -> Roving {
        Roving { orientation, wrap, direction }
    }

    #[test]
    fn horizontal_moves_with_left_and_right_only() {
        let h = r(Orientation::Horizontal, Wrap::Wrap, Direction::Ltr);
        assert_eq!(h.target(3, Some(0), NavKey::Arrow(Arrow::Right), NONE), Some(1));
        assert_eq!(h.target(3, Some(0), NavKey::Arrow(Arrow::Left), NONE), Some(2));
        assert_eq!(h.target(3, Some(0), NavKey::Arrow(Arrow::Down), NONE), None);
        assert!(!h.handles(NavKey::Arrow(Arrow::Up)));
    }

    #[test]
    fn vertical_moves_with_up_and_down_only_and_never_swaps() {
        let v = r(Orientation::Vertical, Wrap::Stop, Direction::Rtl);
        assert_eq!(v.target(3, Some(0), NavKey::Arrow(Arrow::Down), NONE), Some(1));
        assert_eq!(v.target(3, Some(0), NavKey::Arrow(Arrow::Up), NONE), Some(0), "stops");
        assert_eq!(v.target(3, Some(0), NavKey::Arrow(Arrow::Right), NONE), None);
    }

    #[test]
    fn rtl_swaps_horizontal_arrows() {
        let h = r(Orientation::Horizontal, Wrap::Stop, Direction::Rtl);
        assert_eq!(h.target(3, Some(1), NavKey::Arrow(Arrow::Left), NONE), Some(2));
        assert_eq!(h.target(3, Some(1), NavKey::Arrow(Arrow::Right), NONE), Some(0));
    }

    #[test]
    fn home_and_end_skip_disabled() {
        let h = r(Orientation::Horizontal, Wrap::Stop, Direction::Ltr);
        assert_eq!(h.target(4, Some(2), NavKey::Home, |i| i == 0), Some(1));
        assert_eq!(h.target(4, Some(1), NavKey::End, |i| i == 3), Some(2));
        assert_eq!(h.target(4, None, NavKey::End, |_| true), None);
    }

    #[test]
    fn stop_and_wrap_at_the_ends_skipping_disabled() {
        let w = r(Orientation::Horizontal, Wrap::Wrap, Direction::Ltr);
        assert_eq!(w.target(4, Some(2), NavKey::Arrow(Arrow::Right), |i| i == 3), Some(0));
        let s = r(Orientation::Horizontal, Wrap::Stop, Direction::Ltr);
        assert_eq!(s.target(4, Some(2), NavKey::Arrow(Arrow::Right), |i| i == 3), Some(2));
    }

    #[test]
    fn tab_stop_order() {
        assert_eq!(tab_stop(3, Some(2), Some(1), NONE), Some(2));
        assert_eq!(tab_stop(3, None, Some(1), NONE), Some(1));
        assert_eq!(tab_stop(3, None, Some(1), |i| i == 1), Some(0));
        assert_eq!(tab_stop(3, None, None, |_| true), None);
    }
}
