//! Moving a highlight through a one-dimensional list (APG listbox/menu/combobox keys).
//!
//! Positions are indices into the *visible* list; disabled positions are skipped. Callers turn
//! the result back into a stable key. Grid and tree navigation come later (PLAN.md §4.2).

/// Wrap from the last item to the first (and back) or stop at the ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wrap {
    /// Stop at the first and last item. React Aria's ComboBox and ListBox default.
    #[default]
    Stop,
    /// Go round.
    Wrap,
}

/// The first enabled position.
pub fn first(len: usize, disabled: impl Fn(usize) -> bool) -> Option<usize> {
    (0..len).find(|&i| !disabled(i))
}

/// The last enabled position.
pub fn last(len: usize, disabled: impl Fn(usize) -> bool) -> Option<usize> {
    (0..len).rev().find(|&i| !disabled(i))
}

/// The next enabled position after `from`; the first one when nothing is highlighted.
pub fn next(len: usize, from: Option<usize>, wrap: Wrap, disabled: impl Fn(usize) -> bool) -> Option<usize> {
    let Some(from) = from else { return first(len, disabled) };
    if let Some(i) = (from + 1..len).find(|&i| !disabled(i)) {
        return Some(i);
    }
    match wrap {
        Wrap::Wrap => first(len, disabled),
        Wrap::Stop => Some(from).filter(|&f| f < len && !disabled(f)).or_else(|| last(len, disabled)),
    }
}

/// The previous enabled position before `from`; the last one when nothing is highlighted.
pub fn prev(len: usize, from: Option<usize>, wrap: Wrap, disabled: impl Fn(usize) -> bool) -> Option<usize> {
    let Some(from) = from else { return last(len, disabled) };
    if let Some(i) = (0..from.min(len)).rev().find(|&i| !disabled(i)) {
        return Some(i);
    }
    match wrap {
        Wrap::Wrap => last(len, disabled),
        Wrap::Stop => Some(from).filter(|&f| f < len && !disabled(f)).or_else(|| first(len, disabled)),
    }
}

/// `page` positions further down (Page Down), landing on the nearest enabled position and never
/// past the last one.
pub fn page_down(len: usize, from: Option<usize>, page: usize, disabled: impl Fn(usize) -> bool) -> Option<usize> {
    let target = from.map_or(0, |f| f.saturating_add(page.max(1))).min(len.checked_sub(1)?);
    (target..len)
        .find(|&i| !disabled(i))
        .or_else(|| (0..target).rev().find(|&i| !disabled(i)))
}

/// `page` positions further up (Page Up), landing on the nearest enabled position.
pub fn page_up(len: usize, from: Option<usize>, page: usize, disabled: impl Fn(usize) -> bool) -> Option<usize> {
    let from = from.unwrap_or(len.checked_sub(1)?).min(len - 1);
    let target = from.saturating_sub(page.max(1));
    (0..=target)
        .rev()
        .find(|&i| !disabled(i))
        .or_else(|| (target..len).find(|&i| !disabled(i)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: fn(usize) -> bool = |_| false;

    #[test]
    fn next_from_nothing_is_first_enabled() {
        assert_eq!(next(3, None, Wrap::Stop, |i| i == 0), Some(1));
    }

    #[test]
    fn next_skips_disabled() {
        assert_eq!(next(4, Some(0), Wrap::Stop, |i| i == 1 || i == 2), Some(3));
    }

    #[test]
    fn next_stops_or_wraps_at_end() {
        assert_eq!(next(3, Some(2), Wrap::Stop, NONE), Some(2));
        assert_eq!(next(3, Some(2), Wrap::Wrap, NONE), Some(0));
    }

    #[test]
    fn prev_stops_or_wraps_at_start() {
        assert_eq!(prev(3, Some(0), Wrap::Stop, NONE), Some(0));
        assert_eq!(prev(3, Some(0), Wrap::Wrap, NONE), Some(2));
        assert_eq!(prev(3, None, Wrap::Stop, NONE), Some(2));
    }

    #[test]
    fn empty_and_all_disabled_lists_have_no_position() {
        assert_eq!(next(0, None, Wrap::Wrap, NONE), None);
        assert_eq!(prev(3, None, Wrap::Wrap, |_| true), None);
        assert_eq!(page_down(0, None, 5, NONE), None);
        assert_eq!(page_up(0, None, 5, NONE), None);
    }

    #[test]
    fn paging_clamps_and_skips_disabled() {
        assert_eq!(page_down(10, Some(2), 5, NONE), Some(7));
        assert_eq!(page_down(10, Some(8), 5, NONE), Some(9));
        assert_eq!(page_down(10, Some(2), 5, |i| i == 7), Some(8));
        assert_eq!(page_up(10, Some(7), 5, NONE), Some(2));
        assert_eq!(page_up(10, Some(3), 5, |i| i == 0), Some(1));
    }

    #[test]
    fn stale_position_past_end_recovers() {
        // The list shrank under the highlight.
        assert_eq!(next(3, Some(9), Wrap::Stop, NONE), Some(2));
        assert_eq!(prev(3, Some(9), Wrap::Stop, NONE), Some(2));
    }
}
