//! Numeric ranges: clamping, snapping to a step, keyboard increments, and the rules for
//! several thumbs on one track (slider, range slider, number field, meter). Pure arithmetic.
//!
//! Steps are counted from `min`, as in HTML `<input type=range>`, React Aria and Radix: with
//! min 1 and step 2 the values are 1, 3, 5... Results are rounded to the step's decimal places,
//! so 0.1 + 0.2 lands on 0.3, not 0.30000000000000004.

/// A closed range with an optional step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    /// The smallest value.
    pub min: f64,
    /// The largest value.
    pub max: f64,
    /// The step between values; `None` or non-positive: any value.
    pub step: Option<f64>,
}

impl Range {
    /// `min..=max` with `step`. Swapped bounds are put in order; non-finite ones become 0..=100
    /// (a broken range must never panic or produce NaN).
    pub fn new(min: f64, max: f64, step: Option<f64>) -> Self {
        let (mut min, mut max) = (min, max);
        if !min.is_finite() || !max.is_finite() {
            (min, max) = (0.0, 100.0);
        }
        if min > max {
            std::mem::swap(&mut min, &mut max);
        }
        let step = step.filter(|s| s.is_finite() && *s > 0.0);
        Self { min, max, step }
    }

    /// The step, or 1 when there is none (for keys).
    pub fn key_step(&self) -> f64 {
        self.step.unwrap_or(1.0)
    }

    /// Clamp into the range and snap to the step from `min`; the top end snaps to the last
    /// reachable step (never above `max`). NaN becomes `min`.
    pub fn snap(&self, value: f64) -> f64 {
        let v = if value.is_nan() { self.min } else { value };
        let v = v.clamp(self.min, self.max);
        let Some(step) = self.step else { return v };
        // Each candidate is computed whole from its index (offset rounded to the step's places,
        // the sum to min's and step's places) and only then compared with max: rounding after
        // a clamp could push a value back outside (max 703117.1945479999, step 1e-6).
        let places = decimals(step).max(decimals(self.min));
        let at = |k: f64| {
            let x = self.min + round_to(k * step, decimals(step));
            round_near(x, places, self.min.abs().max(x.abs()))
        };
        let mut k = ((v - self.min) / step).round();
        if at(k) > self.max {
            k -= 1.0;
        }
        // Inside by construction; the clamp is a no-op kept as a guard.
        at(k.max(0.0)).clamp(self.min, self.max)
    }

    /// `value` moved by `n` steps (negative: down), snapped and clamped. An off-grid value
    /// counts its first step to the next grid point in that direction, so none is skipped
    /// (Radix): with step 10, up from 15 is 20 and down from 15 is 10.
    pub fn add_steps(&self, value: f64, n: f64) -> f64 {
        if value.is_nan() || n == 0.0 {
            return self.snap(value);
        }
        let k = self.key_step();
        let v = value.clamp(self.min, self.max);
        let pos = (v - self.min) / k;
        let near = pos.round();
        // Float noise in `pos` grows with the values' size over the step.
        let noise = 1e-9 * pos.abs().max(1.0) + 1e-12 * v.abs().max(self.min.abs()).max(1.0) / k;
        let on_grid = (pos - near).abs() <= noise;
        let index = if on_grid {
            near + n
        } else if n > 0.0 {
            pos.ceil() + n - 1.0
        } else {
            pos.floor() + n + 1.0
        };
        self.snap(self.min + index * k)
    }

    /// The Page Up/Down amount: a tenth of the range, at least one step, in whole steps
    /// (React Aria `pageSize`; Radix uses 10 steps).
    pub fn page(&self) -> f64 {
        let step = self.key_step();
        let tenth = (self.max - self.min) / 10.0;
        (tenth / step).round().max(1.0) * step
    }

    /// Where `value` sits, from 0 at `min` to 1 at `max` (0 for an empty range).
    pub fn fraction(&self, value: f64) -> f64 {
        let span = self.max - self.min;
        if span <= 0.0 || value.is_nan() {
            return 0.0;
        }
        ((value - self.min) / span).clamp(0.0, 1.0)
    }

    /// The snapped value at `fraction` (0..=1) of the track.
    pub fn at_fraction(&self, fraction: f64) -> f64 {
        let f = if fraction.is_nan() { 0.0 } else { fraction.clamp(0.0, 1.0) };
        self.snap(self.min + f * (self.max - self.min))
    }
}

/// Decimal places of a number as written: digits after the point in its shortest exact form
/// (Rust's `Display` round-trips), so 0.1 has 1 and -92634.87600699559 has 11. At most 20.
pub fn decimals(x: f64) -> u32 {
    if !x.is_finite() {
        return 0;
    }
    let text = format!("{x}");
    text.split_once('.').map_or(0, |(_, f)| f.len().min(20) as u32)
}

/// Round to `d` decimal places, removing float noise (0.1 + 0.2 → 0.3). Left alone where the
/// scaled number passes 1e14: f64 has no spare digits there, and rounding would move values
/// that are already on the grid (snap must be idempotent). Never -0.
pub fn round_to(x: f64, d: u32) -> f64 {
    let p = 10f64.powi(d as i32);
    let scaled = x * p;
    let r = if d > 15 || !scaled.is_finite() || scaled.abs() >= 1e14 { x } else { scaled.round() / p };
    if r == 0.0 {
        0.0
    } else {
        r
    }
}

/// [`round_to`] for a sum whose float error comes from its largest term (`magnitude`): left
/// alone when `d` places at that magnitude pass f64's spare digits, where rounding could go
/// either way and break idempotence (a min of -22824.095999195077 makes every sum carry that
/// min's error).
pub fn round_near(x: f64, d: u32, magnitude: f64) -> f64 {
    if d > 15 || magnitude * 10f64.powi(d as i32) >= 1e14 {
        if x == 0.0 {
            0.0
        } else {
            x
        }
    } else {
        round_to(x, d)
    }
}

/// Several thumbs on one track, kept in order with at least `gap` steps between neighbours
/// (React Aria `minStepsBetweenThumbs`, Radix `minStepsBetweenThumbs`). Thumbs never cross.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thumbs {
    /// The track's range.
    pub range: Range,
    /// Minimum whole steps between neighbouring thumbs.
    pub gap: f64,
}

impl Thumbs {
    /// The value a gap above (`side` 1) or below (-1) `value`, without float noise: 0.425 less two
    /// steps of 0.05 is 0.325, not 0.32499999999999996 (Radix).
    fn beside(&self, value: f64, side: f64) -> f64 {
        let step = self.range.key_step();
        let g = self.gap.max(0.0) * step;
        if g == 0.0 {
            return value;
        }
        let x = value + side * g;
        round_near(x, decimals(step).max(decimals(value)), value.abs().max(x.abs()))
    }

    /// The range thumb `index` may take: from its left neighbour + gap to its right neighbour
    /// − gap (React Aria exposes these as each thumb's own min and max).
    pub fn bounds(&self, values: &[f64], index: usize) -> (f64, f64) {
        let lo = if index == 0 { self.range.min } else { self.beside(values[index - 1], 1.0) };
        let hi = values.get(index + 1).map_or(self.range.max, |v| self.beside(*v, -1.0));
        let lo = lo.clamp(self.range.min, self.range.max);
        let hi = hi.clamp(self.range.min, self.range.max);
        if lo > hi {
            (lo, lo)
        } else {
            (lo, hi)
        }
    }

    /// Set thumb `index` to `value`, snapped and kept between its neighbours. Returns whether
    /// it changed.
    pub fn set(&self, values: &mut [f64], index: usize, value: f64) -> bool {
        let Some(&old) = values.get(index) else { return false };
        let (lo, hi) = self.bounds(values, index);
        let v = self.range.snap(value).clamp(lo, hi);
        // Snapping can't leave the neighbours' room, but clamping to a non-step bound can:
        // keep it on the step grid, inside.
        let v = Range::new(lo, hi, None).snap(v);
        values[index] = v;
        v != old
    }

    /// Put arbitrary input in order and apart: sorted, snapped, gaps enforced from the left.
    pub fn normalize(&self, values: &mut [f64]) {
        for v in values.iter_mut() {
            *v = self.range.snap(*v);
        }
        values.sort_by(|a, b| a.total_cmp(b));
        for i in 1..values.len() {
            let least = self.beside(values[i - 1], 1.0);
            if values[i] < least {
                values[i] = self.range.snap(least).min(self.range.max);
            }
        }
        // Pushed past max: walk back from the right.
        for i in (0..values.len().saturating_sub(1)).rev() {
            let most = self.beside(values[i + 1], -1.0);
            if values[i] > most {
                values[i] = most.max(self.range.min);
            }
        }
    }

    /// Which thumb a drag that hasn't moved anything yet takes along towards `value`: `index`,
    /// or, when a neighbour holds it there, the next one that way that `under` says was pressed
    /// too and that can move. So thumbs on the same spot can always be pulled apart, also at the
    /// ends of the track (Base UI).
    pub fn pulled(&self, values: &[f64], index: usize, value: f64, under: impl Fn(usize) -> bool) -> usize {
        let Some(&from) = values.get(index) else { return index };
        let to = self.range.snap(value);
        let mut i = index;
        loop {
            let (lo, hi) = self.bounds(values, i);
            let next = if to < from {
                if lo < values[i] {
                    return i;
                }
                i.checked_sub(1)
            } else if to > from {
                if hi > values[i] {
                    return i;
                }
                Some(i + 1).filter(|n| *n < values.len())
            } else {
                None
            };
            match next {
                Some(n) if under(n) => i = n,
                _ => return index,
            }
        }
    }

    /// Which thumb a press at `value` on the track grabs: the closest one. On a tie (thumbs on
    /// the same spot) the one that can move toward the press (React Aria).
    pub fn closest(&self, values: &[f64], value: f64) -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        for (i, v) in values.iter().enumerate() {
            let d = (v - value).abs();
            match best {
                Some((_, bd)) if d > bd => {}
                Some((bi, bd)) if d == bd => {
                    // Equal distance: past the pair (value above) take the later thumb.
                    if value > values[bi] {
                        best = Some((i, d));
                    }
                }
                _ => best = Some((i, d)),
            }
        }
        best.map(|(i, _)| i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_counts_steps_from_min_and_never_passes_max() {
        let r = Range::new(1.0, 10.0, Some(2.0));
        assert_eq!(r.snap(4.0), 5.0);
        assert_eq!(r.snap(3.9), 3.0);
        assert_eq!(r.snap(10.0), 9.0, "10 isn't reachable from 1 in steps of 2");
        assert_eq!(r.snap(-5.0), 1.0);
        assert_eq!(r.snap(f64::NAN), 1.0);
    }

    #[test]
    fn a_max_just_off_the_grid_snaps_to_the_last_step_below_it() {
        // Found by the property test: the nearest step (703117.194548) is 1e-10 above max.
        let r = Range::new(0.0, 703_117.194_547_999_9, Some(1e-6));
        assert_eq!(r.snap(1e300), 703_117.194_547);
        assert_eq!(r.snap(703_117.194_547_999_9), 703_117.194_547);
    }

    #[test]
    fn float_steps_land_on_round_numbers() {
        let r = Range::new(0.0, 1.0, Some(0.1));
        assert_eq!(r.add_steps(0.2, 1.0), 0.3);
        assert_eq!(r.add_steps(0.7, 1.0), 0.8);
        assert_eq!(r.add_steps(0.0, 3.0), 0.3);
        let r = Range::new(0.0, 10.0, Some(0.01));
        assert_eq!(r.add_steps(1.0, 7.0), 1.07);
    }

    #[test]
    fn broken_ranges_are_repaired() {
        let r = Range::new(10.0, 0.0, Some(-1.0));
        assert_eq!((r.min, r.max, r.step), (0.0, 10.0, None));
        let r = Range::new(f64::NAN, 5.0, Some(f64::INFINITY));
        assert_eq!((r.min, r.max, r.step), (0.0, 100.0, None));
        let r = Range::new(3.0, 3.0, Some(1.0));
        assert_eq!(r.fraction(3.0), 0.0);
        assert_eq!(r.add_steps(3.0, 5.0), 3.0);
    }

    #[test]
    fn page_is_a_tenth_in_whole_steps() {
        assert_eq!(Range::new(0.0, 100.0, Some(1.0)).page(), 10.0);
        assert_eq!(Range::new(0.0, 100.0, Some(3.0)).page(), 9.0);
        assert_eq!(Range::new(0.0, 5.0, Some(1.0)).page(), 1.0);
    }

    #[test]
    fn fractions_round_trip() {
        let r = Range::new(-50.0, 50.0, Some(5.0));
        assert_eq!(r.fraction(0.0), 0.5);
        assert_eq!(r.at_fraction(0.5), 0.0);
        assert_eq!(r.at_fraction(0.26), -25.0);
        assert_eq!(r.at_fraction(f64::NAN), -50.0);
        assert_eq!(r.at_fraction(7.0), 50.0);
    }

    #[test]
    fn thumbs_never_cross_and_keep_their_gap() {
        let t = Thumbs { range: Range::new(0.0, 100.0, Some(1.0)), gap: 5.0 };
        let mut v = [20.0, 60.0];
        assert!(t.set(&mut v, 0, 90.0));
        assert_eq!(v, [55.0, 60.0]);
        assert!(!t.set(&mut v, 1, 0.0), "the upper thumb can't go below the lower one + gap");
        assert_eq!(v, [55.0, 60.0]);
        assert_eq!(t.bounds(&v, 0), (0.0, 55.0));
        assert_eq!(t.bounds(&v, 1), (60.0, 100.0));
    }

    #[test]
    fn normalize_sorts_snaps_and_spreads() {
        let t = Thumbs { range: Range::new(0.0, 10.0, Some(1.0)), gap: 2.0 };
        let mut v = [9.6, 3.2, 10.0];
        t.normalize(&mut v);
        assert_eq!(v, [3.0, 8.0, 10.0]);
        let mut v = [10.0, 10.0, 10.0];
        t.normalize(&mut v);
        assert_eq!(v, [6.0, 8.0, 10.0]);
    }

    #[test]
    fn a_pull_takes_the_pressed_thumb_that_can_move() {
        let t = Thumbs { range: Range::new(0.0, 100.0, Some(1.0)), gap: 0.0 };
        let v = [50.0, 50.0, 50.0];
        assert_eq!(t.pulled(&v, 1, 20.0, |_| true), 0);
        assert_eq!(t.pulled(&v, 1, 80.0, |_| true), 2);
        assert_eq!(t.pulled(&v, 1, 50.2, |_| true), 1, "not a step yet");
        assert_eq!(t.pulled(&v, 1, 20.0, |i| i != 0), 1, "only what was pressed");
        assert_eq!(t.pulled(&[0.0, 0.0], 1, -5.0, |_| true), 1, "nowhere to go");
        assert_eq!(t.pulled(&[40.0, 50.0], 1, 20.0, |_| true), 1, "it can move itself");
        assert_eq!(t.pulled(&[], 0, 20.0, |_| true), 0);
    }

    #[test]
    fn closest_thumb_and_ties() {
        let t = Thumbs { range: Range::new(0.0, 100.0, None), gap: 0.0 };
        assert_eq!(t.closest(&[10.0, 50.0], 40.0), Some(1));
        assert_eq!(t.closest(&[30.0, 30.0], 10.0), Some(0));
        assert_eq!(t.closest(&[30.0, 30.0], 70.0), Some(1));
        assert_eq!(t.closest(&[], 1.0), None);
    }
}
