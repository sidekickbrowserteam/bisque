//! Number field (spinbutton) arithmetic (APG spinbutton, React Aria `useNumberFieldState`,
//! Base UI `NumberField`): optional bounds, stepping (also from an empty field), and committing
//! typed text. Pure; the widget keeps the text.
//!
//! - Steps count from `min` (or from 0 without one), as in a slider, and every commit snaps to
//!   that grid and clamps (React Spectrum "rounds to step on commit").
//! - Stepping an empty field starts at the minimum going up, the maximum going down, else 0
//!   (React Spectrum "starting from empty field, will start from the min / max / 0").
//! - Page Up/Down: a tenth of the range in whole steps when both bounds exist, else 10 steps.
//! - Text that isn't a number reverts; an empty field is a valid "no value".

use crate::number::{self, Separators};
use crate::range::{decimals, round_near, round_to};

/// Optional bounds and step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    /// The smallest value, if any.
    pub min: Option<f64>,
    /// The largest value, if any.
    pub max: Option<f64>,
    /// The step (default 1).
    pub step: f64,
    /// Values between the steps are kept: only the arrows, buttons and wheel use the step.
    pub any: bool,
    /// How many decimals to show at least; with `any`, exactly, and values are rounded to them.
    pub digits: Option<u32>,
}

impl Default for Bounds {
    fn default() -> Self {
        Self { min: None, max: None, step: 1.0, any: false, digits: None }
    }
}

impl Bounds {
    /// Bounds with non-finite ones dropped, swapped ones put in order, and a bad step made 1.
    pub fn new(min: Option<f64>, max: Option<f64>, step: Option<f64>) -> Self {
        let mut min = min.filter(|v| v.is_finite());
        let mut max = max.filter(|v| v.is_finite());
        if let (Some(a), Some(b)) = (min, max) {
            if a > b {
                (min, max) = (Some(b), Some(a));
            }
        }
        let step = step.filter(|s| s.is_finite() && *s > 0.0).unwrap_or(1.0);
        Self { min, max, step, ..Self::default() }
    }

    /// Where the steps are counted from: the minimum. One that is so far away that f64 can't tell
    /// its steps apart is replaced by the grid point next to 0 (the remainder is exact).
    fn origin(&self) -> f64 {
        let min = self.min.unwrap_or(0.0);
        if (min / self.step).abs() < 1e12 {
            min
        } else {
            min % self.step
        }
    }

    fn places(&self) -> u32 {
        decimals(self.step).max(decimals(self.origin()))
    }

    /// Clamp into the bounds.
    pub fn clamp(&self, v: f64) -> f64 {
        let v = self.min.map_or(v, |m| v.max(m));
        self.max.map_or(v, |m| v.min(m))
    }

    /// Snap to the step grid from `min` (or 0) and clamp; the top snaps down to the last
    /// reachable step. Non-finite input gives `None`.
    pub fn snap(&self, v: f64) -> Option<f64> {
        if !v.is_finite() {
            return None;
        }
        if self.any {
            let v = self.clamp(self.digits.map_or(v, |d| round_to(v, d)));
            return Some(if v == 0.0 { 0.0 } else { v });
        }
        let o = self.origin();
        let v = self.clamp(v);
        // Always from an index (never `out ± step`): a second snap recomputes the same sum.
        // Each candidate computed whole from its index, then compared (never rounded after a
        // clamp, which could push it back outside).
        let places = self.places();
        let at = |k: f64| {
            let x = o + round_to(k * self.step, decimals(self.step));
            round_near(x, places, o.abs().max(x.abs()))
        };
        let mut k = ((v - o) / self.step).round();
        if self.max.is_some_and(|m| at(k) > m) {
            k -= 1.0;
        }
        if self.min.is_some_and(|m| at(k) < m) {
            k += 1.0;
        }
        // Inside by construction; the clamp is a no-op kept as a guard.
        let out = self.clamp(at(k));
        out.is_finite().then_some(out)
    }

    /// The Page Up/Down amount.
    pub fn page(&self) -> f64 {
        match (self.min, self.max) {
            (Some(a), Some(b)) => ((b - a) / 10.0 / self.step).round().max(1.0) * self.step,
            _ => 10.0 * self.step,
        }
    }

    /// `value` moved by `n` steps (a fractional `n` never happens; pages are whole steps). An
    /// empty field starts at min (up), max (down), else 0; an off-grid value's first step goes
    /// to the next grid point in that direction.
    pub fn step_by(&self, value: Option<f64>, n: f64) -> Option<f64> {
        if n == 0.0 {
            return value.and_then(|v| self.snap(v));
        }
        let Some(v) = value.filter(|v| v.is_finite()) else {
            let start = if n > 0.0 { self.min } else { self.max };
            return self.snap(start.unwrap_or_else(|| self.clamp(0.0)));
        };
        if self.any {
            let (v, by) = (self.clamp(v), n * self.step);
            return self.snap(round_near(v + by, decimals(self.step).max(decimals(v)), v.abs().max(by.abs())));
        }
        let o = self.origin();
        let pos = (self.clamp(v) - o) / self.step;
        let near = pos.round();
        let noise = 1e-9 * pos.abs().max(1.0) + 1e-12 * v.abs().max(o.abs()).max(1.0) / self.step;
        let index = if (pos - near).abs() <= noise {
            near + n
        } else if n > 0.0 {
            pos.ceil() + n - 1.0
        } else {
            pos.floor() + n + 1.0
        };
        self.snap(o + index * self.step)
    }

    /// Whether a step up (or down) would change `value`.
    pub fn can_step(&self, value: Option<f64>, up: bool) -> bool {
        match value {
            None => true,
            Some(v) => self.step_by(Some(v), if up { 1.0 } else { -1.0 }) != Some(v),
        }
    }

    /// Whether the field may start with a minus sign.
    pub fn allows_negative(&self) -> bool {
        self.min.is_none_or(|m| m < 0.0)
    }
}

/// How many repeats a held stepper is due `elapsed` seconds after its press (the press itself
/// already stepped once): the first after 400 ms (600 ms for touch), then one every 60 ms
/// (React Spectrum, Base UI). A hair of slack: 0.3 / 0.06 is 4.999… in floating point and
/// frame times are f32-rounded, so exact boundaries would otherwise fire a frame late.
pub fn repeats_due(elapsed: f64, touch: bool) -> u32 {
    const SLACK: f64 = 1e-6;
    let delay = if touch { 0.6 } else { 0.4 };
    if elapsed.is_nan() || elapsed + SLACK < delay {
        return 0;
    }
    ((elapsed - delay) / 0.06 + SLACK).floor() as u32 + 1
}

/// What committing the field's text gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Commit {
    /// The field is empty: no value.
    Empty,
    /// Not a number: put the last value's text back.
    Revert,
    /// A value (snapped and clamped).
    Value(f64),
}

/// Commit `text` typed in this locale.
pub fn commit(text: &str, seps: Separators, bounds: &Bounds, percent: bool) -> Commit {
    if text.trim().is_empty() {
        return Commit::Empty;
    }
    match number::parse(text, seps, percent).and_then(|v| bounds.snap(v)) {
        Some(v) => Commit::Value(v),
        None => Commit::Revert,
    }
}

/// The text for `value` (empty for none), with the step's decimals or the bounds' `digits`.
/// `percent`: in hundredths with a `%` (0.5 is "50%").
pub fn text(value: Option<f64>, seps: Separators, bounds: &Bounds, grouping: bool, percent: bool) -> String {
    let Some(v) = value else { return String::new() };
    let digits = match bounds.digits {
        Some(d) if bounds.any => d,
        None if bounds.any => decimals(v).min(12),
        d => bounds.places().max(d.unwrap_or(0)),
    };
    if percent {
        number::format_percent(v, seps, Some(digits.saturating_sub(2)), grouping)
    } else {
        number::format(v, seps, Some(digits), grouping)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EN: Separators = Separators { decimal: '.', group: ',', percent: ("", "%") };

    #[test]
    fn bounds_are_repaired() {
        let b = Bounds::new(Some(10.0), Some(0.0), Some(-1.0));
        assert_eq!((b.min, b.max, b.step), (Some(0.0), Some(10.0), 1.0));
        let b = Bounds::new(Some(f64::NAN), Some(f64::INFINITY), Some(f64::NAN));
        assert_eq!((b.min, b.max, b.step), (None, None, 1.0));
    }

    #[test]
    fn commit_rounds_to_the_step_from_min_and_clamps() {
        // S1 "rounds to step on commit": step 5 → 6→5, 8→10, −8→−10; step 10: 16→20.
        let b = Bounds::new(None, None, Some(5.0));
        assert_eq!(commit("6", EN, &b, false), Commit::Value(5.0));
        assert_eq!(commit("8", EN, &b, false), Commit::Value(10.0));
        assert_eq!(commit("-8", EN, &b, false), Commit::Value(-10.0));
        let b = Bounds::new(Some(0.0), Some(15.0), Some(10.0));
        assert_eq!(commit("16", EN, &b, false), Commit::Value(10.0), "the top snaps down into range");
        let b = Bounds::new(Some(1.0), Some(9.0), Some(2.0));
        assert_eq!(commit("4", EN, &b, false), Commit::Value(5.0), "steps from min");
        assert_eq!(commit("100", EN, &b, false), Commit::Value(9.0));
    }

    #[test]
    fn commit_empty_and_garbage() {
        let b = Bounds::default();
        assert_eq!(commit("", EN, &b, false), Commit::Empty);
        assert_eq!(commit("   ", EN, &b, false), Commit::Empty);
        for t in ["abc", "-", ".", "1.2.3", "1e400"] {
            assert_eq!(commit(t, EN, &b, false), Commit::Revert, "{t:?}");
        }
    }

    #[test]
    fn stepping_from_empty_starts_at_min_max_or_zero() {
        let b = Bounds::new(Some(3.0), Some(9.0), None);
        assert_eq!(b.step_by(None, 1.0), Some(3.0));
        assert_eq!(b.step_by(None, -1.0), Some(9.0));
        let b = Bounds::default();
        assert_eq!(b.step_by(None, 1.0), Some(0.0));
        let b = Bounds::new(Some(5.0), None, None);
        assert_eq!(b.step_by(None, -1.0), Some(5.0), "no max: 0, clamped up to min");
    }

    #[test]
    fn stepping_snaps_clamps_and_never_skips() {
        let b = Bounds::new(Some(0.0), Some(10.0), Some(1.0));
        assert_eq!(b.step_by(Some(10.0), 1.0), Some(10.0));
        assert_eq!(b.step_by(Some(0.0), -1.0), Some(0.0));
        assert_eq!(b.step_by(Some(4.5), 1.0), Some(5.0));
        assert_eq!(b.step_by(Some(4.5), -1.0), Some(4.0));
        let b = Bounds::new(None, None, Some(0.1));
        assert_eq!(b.step_by(Some(0.2), 1.0), Some(0.3));
        assert_eq!(b.step_by(Some(-0.1), 1.0), Some(0.0), "no -0");
    }

    #[test]
    fn page_size() {
        assert_eq!(Bounds::new(Some(0.0), Some(100.0), Some(1.0)).page(), 10.0);
        assert_eq!(Bounds::new(None, None, Some(2.0)).page(), 20.0);
        assert_eq!(Bounds::new(Some(0.0), Some(3.0), Some(1.0)).page(), 1.0);
    }

    #[test]
    fn can_step_at_the_limits() {
        let b = Bounds::new(Some(0.0), Some(10.0), Some(1.0));
        assert!(!b.can_step(Some(10.0), true));
        assert!(b.can_step(Some(10.0), false));
        assert!(!b.can_step(Some(0.0), false));
        assert!(b.can_step(None, false));
    }

    #[test]
    fn text_uses_the_step_decimals() {
        let b = Bounds::new(None, None, Some(0.25));
        assert_eq!(text(Some(1.5), EN, &b, true, false), "1.50");
        assert_eq!(text(Some(1234.0), EN, &Bounds::default(), true, false), "1,234");
        assert_eq!(text(None, EN, &b, true, false), "");
    }

    #[test]
    fn hold_repeats_after_400_ms_then_every_60() {
        // S1: none at 399, one at 400, then +60.
        assert_eq!(repeats_due(0.0, false), 0);
        assert_eq!(repeats_due(0.399, false), 0);
        assert_eq!(repeats_due(0.4, false), 1);
        assert_eq!(repeats_due(0.399_999_991, false), 1, "f32-rounded frame time");
        assert_eq!(repeats_due(0.459, false), 1);
        assert_eq!(repeats_due(0.46, false), 2);
        assert_eq!(repeats_due(0.7, false), 6, "0.3 / 0.06 is 4.999… in f64");
        assert_eq!(repeats_due(0.599, true), 0, "touch waits 600 ms");
        assert_eq!(repeats_due(0.6, true), 1);
        assert_eq!(repeats_due(f64::NAN, false), 0);
        assert_eq!(repeats_due(-1.0, false), 0);
    }

    #[test]
    fn negatives_only_when_min_allows() {
        assert!(Bounds::default().allows_negative());
        assert!(!Bounds::new(Some(0.0), None, None).allows_negative());
        assert!(Bounds::new(Some(-1.0), None, None).allows_negative());
    }

    #[test]
    fn base_ui_any_number_is_kept_and_the_step_is_for_stepping() {
        let b = Bounds { any: true, ..Bounds::new(Some(0.0), Some(100.0), None) };
        assert_eq!(commit("12.345", EN, &b, false), Commit::Value(12.345));
        assert_eq!(commit("1234", EN, &b, false), Commit::Value(100.0));
        assert_eq!(text(Some(12.345), EN, &b, true, false), "12.345");
        assert_eq!((b.step_by(Some(12.5), 1.0), b.step_by(Some(12.5), -1.0)), (Some(13.5), Some(11.5)));
        assert_eq!((b.step_by(Some(99.5), 1.0), b.step_by(Some(0.5), -1.0)), (Some(100.0), Some(0.0)));
        let b = Bounds { step: 0.1, ..b };
        assert_eq!(b.step_by(Some(0.2), 1.0), Some(0.3), "no float noise");
        assert_eq!(b.step_by(Some(1.1), -10.0), Some(0.1));
        let b = Bounds { digits: Some(2), ..b };
        assert_eq!(commit("12.345", EN, &b, false), Commit::Value(12.35));
        assert_eq!(text(Some(12.5), EN, &b, true, false), "12.50");
    }

    #[test]
    fn percents_are_shown_as_they_are_typed() {
        let b = Bounds::new(Some(0.0), Some(1.0), Some(0.01));
        for (v, t) in [(0.0, "0%"), (0.07, "7%"), (0.29, "29%"), (1.0, "100%")] {
            assert_eq!(text(Some(v), EN, &b, true, true), t);
            assert_eq!(commit(t, EN, &b, true), Commit::Value(v));
        }
        let b = Bounds { step: 0.005, ..b };
        assert_eq!(text(Some(0.125), EN, &b, true, true), "12.5%");
        let b = Bounds { digits: Some(4), ..b };
        assert_eq!(text(Some(0.125), EN, &b, true, true), "12.50%");
    }

    #[test]
    fn base_ui_steps_of_cents_leave_no_float_noise() {
        for any in [false, true] {
            for cents in [1, 3, 10, 15, 25] {
                let b = Bounds { any, ..Bounds::new(None, None, Some(f64::from(cents) / 100.0)) };
                for tick in -60..=60 {
                    for n in [-3, -1, 1, 3] {
                        let (from, to) = (f64::from(tick * cents) / 100.0, f64::from((tick + n) * cents) / 100.0);
                        assert_eq!(b.step_by(Some(from), f64::from(n)), Some(to), "{from} by {n} of {cents} cents, any {any}");
                    }
                }
            }
            for min in [-1999, 5] {
                let b = Bounds { any, ..Bounds::new(Some(f64::from(min) / 100.0), None, Some(0.25)) };
                for tick in 1..=60 {
                    let at = |t: i32| f64::from(min + t * 25) / 100.0;
                    assert_eq!((b.step_by(Some(at(tick)), 1.0), b.step_by(Some(at(tick)), -1.0)), (Some(at(tick + 1)), Some(at(tick - 1))));
                }
            }
            // What the app computed carries noise: a step gives a clean number.
            let b = Bounds { any, ..Bounds::new(None, None, Some(0.1)) };
            for (v, n, to) in [(0.1 + 0.2, 1.0, 0.4), (0.1 + 0.7, 1.0, 0.9), (0.3 - 0.1, -1.0, 0.1)] {
                let got = b.step_by(Some(v), n).unwrap();
                assert!((got - to).abs() < 1e-15, "{v} by {n}: {got}, any {any}");
            }
        }
    }

    #[test]
    fn base_ui_fine_steps_and_large_values_move_exactly_one_step() {
        for any in [false, true] {
            let by = |v: f64, step: f64, min: Option<f64>, n: f64| Bounds { any, ..Bounds::new(min, None, Some(step)) }.step_by(Some(v), n).unwrap();
            assert_eq!(by(0.0002, 0.0001, None, 1.0), 0.0003);
            // f64 has no finer numbers than 2.4e-7 here: right as shown.
            assert_eq!(format!("{:.6}", by(1_700_000_000.0, 0.000_001, None, 1.0)), "1700000000.000001");
            assert_eq!(format!("{:.6}", by(1_700_000_000.0, 0.000_001, None, -1.0)), "1699999999.999999");
            assert_eq!(by(1_700_000_000_000_000.0, 1.0, None, 1.0), 1_700_000_000_000_001.0);
            assert_eq!(by(2.0, 1.0, Some(-9_007_199_254_740_991.0), 1.0), 3.0);
            assert_eq!(by(0.0, 1.0, Some(-(2f64.powi(50))), 1.0), 1.0);
            assert_eq!(by(1.0, 3.0, Some(-9_007_199_254_740_989.0), 1.0), 4.0, "{any}");
            let mut v = 0.1;
            for _ in 0..3 {
                let next = by(v, 1e-16, None, 1.0);
                assert!(next > v && next - v < 2e-16, "{v} to {next}, any {any}");
                v = next;
            }
        }
    }
}
