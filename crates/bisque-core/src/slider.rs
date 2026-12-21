//! Slider keys (APG slider, React Aria `useSliderThumb`, Radix, Base UI): what a key does to
//! the focused thumb. Pure; the widget applies the result with [`crate::range::Thumbs`].
//!
//! Up and Right increase, Down and Left decrease, whatever the orientation (APG; vertical
//! sliders accept Left/Right too). In right-to-left text Left and Right swap; Up and Down never
//! do. Page Up/Down and Shift+arrow move a page (a tenth of the range, [`Range::page`]); Home
//! and End go to the thumb's own minimum and maximum (its neighbours bound it).
//!
//! [`Range::page`]: crate::range::Range::page

use crate::locale::{Arrow, Direction};

/// A key a slider thumb handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliderKey {
    /// An arrow key, with whether Shift was held.
    Arrow(Arrow, bool),
    /// Page Up.
    PageUp,
    /// Page Down.
    PageDown,
    /// Home.
    Home,
    /// End.
    End,
}

/// What the key does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    /// This many steps (negative: down).
    Steps(f64),
    /// This many pages.
    Pages(f64),
    /// To the thumb's minimum.
    Min,
    /// To the thumb's maximum.
    Max,
}

/// The move `key` makes in this text direction.
pub fn on_key(key: SliderKey, direction: Direction) -> Move {
    let rtl = direction.is_rtl();
    match key {
        SliderKey::Arrow(a, shift) => {
            let up = match a {
                Arrow::Up => true,
                Arrow::Down => false,
                Arrow::Right => !rtl,
                Arrow::Left => rtl,
            };
            let n = if up { 1.0 } else { -1.0 };
            if shift {
                Move::Pages(n)
            } else {
                Move::Steps(n)
            }
        }
        SliderKey::PageUp => Move::Pages(1.0),
        SliderKey::PageDown => Move::Pages(-1.0),
        SliderKey::Home => Move::Min,
        SliderKey::End => Move::Max,
    }
}

/// Where a move takes `value`, given the thumb's bounds `(lo, hi)` and the track's range.
/// The result is snapped and inside the bounds.
pub fn apply(range: &crate::range::Range, bounds: (f64, f64), value: f64, m: Move) -> f64 {
    let (lo, hi) = bounds;
    let target = match m {
        Move::Steps(n) => range.add_steps(value, n),
        Move::Pages(n) => range.add_steps(value, n * (range.page() / range.key_step())),
        Move::Min => lo,
        Move::Max => hi,
    };
    range.snap(target).clamp(lo, hi)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::range::Range;

    #[test]
    fn up_and_right_increase_left_swaps_in_rtl_up_never_does() {
        use Arrow::*;
        let ltr = Direction::Ltr;
        let rtl = Direction::Rtl;
        assert_eq!(on_key(SliderKey::Arrow(Right, false), ltr), Move::Steps(1.0));
        assert_eq!(on_key(SliderKey::Arrow(Up, false), ltr), Move::Steps(1.0));
        assert_eq!(on_key(SliderKey::Arrow(Left, false), ltr), Move::Steps(-1.0));
        assert_eq!(on_key(SliderKey::Arrow(Down, false), ltr), Move::Steps(-1.0));
        assert_eq!(on_key(SliderKey::Arrow(Left, false), rtl), Move::Steps(1.0));
        assert_eq!(on_key(SliderKey::Arrow(Right, false), rtl), Move::Steps(-1.0));
        assert_eq!(on_key(SliderKey::Arrow(Up, false), rtl), Move::Steps(1.0));
        assert_eq!(on_key(SliderKey::Arrow(Down, false), rtl), Move::Steps(-1.0));
    }

    #[test]
    fn shift_arrows_and_page_keys_move_a_page_home_end_go_to_the_bounds() {
        assert_eq!(on_key(SliderKey::Arrow(Arrow::Right, true), Direction::Ltr), Move::Pages(1.0));
        assert_eq!(on_key(SliderKey::Arrow(Arrow::Down, true), Direction::Ltr), Move::Pages(-1.0));
        assert_eq!(on_key(SliderKey::PageUp, Direction::Rtl), Move::Pages(1.0));
        assert_eq!(on_key(SliderKey::PageDown, Direction::Ltr), Move::Pages(-1.0));
        assert_eq!(on_key(SliderKey::Home, Direction::Ltr), Move::Min);
        assert_eq!(on_key(SliderKey::End, Direction::Ltr), Move::Max);
    }

    #[test]
    fn apply_steps_pages_and_bounds() {
        let r = Range::new(0.0, 230.0, Some(10.0));
        assert_eq!(apply(&r, (0.0, 230.0), 50.0, Move::Steps(1.0)), 60.0);
        assert_eq!(apply(&r, (0.0, 230.0), 50.0, Move::Pages(1.0)), 70.0, "page = 20 (React Spectrum)");
        assert_eq!(apply(&r, (0.0, 230.0), 220.0, Move::Pages(1.0)), 230.0);
        assert_eq!(apply(&r, (40.0, 120.0), 50.0, Move::Min), 40.0);
        assert_eq!(apply(&r, (40.0, 120.0), 50.0, Move::Max), 120.0);
        assert_eq!(apply(&r, (40.0, 120.0), 120.0, Move::Steps(1.0)), 120.0, "a neighbour stops it");
        assert_eq!(apply(&r, (0.0, 230.0), 0.0, Move::Steps(-1.0)), 0.0);
        let r = Range::new(50.0, 75.0, Some(2.0));
        assert_eq!(apply(&r, (50.0, 75.0), 50.0, Move::Pages(1.0)), 52.0, "page 2 (React Spectrum)");
        let r = Range::new(-50.0, -15.0, Some(2.0));
        assert_eq!(apply(&r, (-50.0, -15.0), -50.0, Move::Pages(1.0)), -46.0, "page 4 (React Spectrum)");
    }

    #[test]
    fn an_off_grid_value_moves_to_the_next_grid_point_without_skipping() {
        // Radix: "snaps to the next aligned value on arrow up/down without skipping a step".
        let r = Range::new(0.0, 100.0, Some(10.0));
        assert_eq!(apply(&r, (0.0, 100.0), 13.0, Move::Steps(1.0)), 20.0);
        assert_eq!(apply(&r, (0.0, 100.0), 17.0, Move::Steps(-1.0)), 10.0);
        assert_eq!(apply(&r, (0.0, 100.0), 15.0, Move::Steps(1.0)), 20.0);
        assert_eq!(apply(&r, (0.0, 100.0), 15.0, Move::Steps(-1.0)), 10.0);
        assert_eq!(apply(&r, (0.0, 100.0), 15.0, Move::Steps(2.0)), 30.0);
    }

    #[test]
    fn fractional_min_keeps_its_precision() {
        // Radix: min −0.5 step 1 → 0.5; min 1.5e-7 step 1e-7 → 2.5e-7.
        let r = Range::new(-0.5, 10.0, Some(1.0));
        assert_eq!(apply(&r, (-0.5, 10.0), -0.5, Move::Steps(1.0)), 0.5);
        let r = Range::new(1.5e-7, 1e-5, Some(1e-7));
        assert_eq!(apply(&r, (1.5e-7, 1e-5), 1.5e-7, Move::Steps(1.0)), 2.5e-7);
    }
}
