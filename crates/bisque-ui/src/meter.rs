//! Meter and ProgressBar: a value in a known range, shown, never changed by the user (APG
//! meter; React Aria `useMeter`, `useProgressBar`; Base UI `Meter`, `Progress`). Headless: you
//! give the size and paint from the state.
//!
//! - The value is clamped into the range for display and semantics; an empty range (min =
//!   max) reads 0%, never NaN.
//! - The value text defaults to the percentage of the range in the locale ("25%"); give your
//!   own with `format` ("3 of 12 files").
//! - A progress bar without a value is indeterminate: it exposes its range but no value and no
//!   value text (React Aria). A NaN or infinite value counts as indeterminate (Base UI).
//! - Neither is focusable; both are read-only to assistive technology.

use bisque_core::number::{self, Separators};
use bisque_core::range::Range;
use egui::{accesskit, Rect, Response, Sense, Ui, Vec2};

/// A meter or progress bar, for painting.
#[derive(Clone, Debug, PartialEq)]
pub struct MeterState {
    /// The rectangle you asked for.
    pub rect: Rect,
    /// The value, clamped into the range (`None`: indeterminate progress).
    pub value: Option<f64>,
    /// Where it sits, 0 to 1 (0 when indeterminate).
    pub fraction: f64,
    /// The value as it is read out ("25%"), to show beside it (`None`: indeterminate).
    pub text: Option<String>,
    /// A progress bar at (or past) its maximum.
    pub complete: bool,
}

/// How a value is read out: the value and its fraction of the range.
type Format<'a> = Box<dyn Fn(f64, f64) -> String + 'a>;

/// A measurement in a known range (disk usage, battery, a score).
pub struct Meter<'a> {
    label: String,
    value: f64,
    range: Range,
    format: Option<Format<'a>>,
}

impl<'a> Meter<'a> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// A meter named `label` at `value`, in 0..=100.
    pub fn new(label: impl Into<String>, value: f64) -> Self {
        Self { label: label.into(), value, range: Range::new(0.0, 100.0, None), format: None }
    }

    /// The range (repaired if broken: swapped or not finite).
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.range = Range::new(min, max, None);
        self
    }

    /// The value text from the (clamped) value and its fraction (default: a percentage).
    pub fn format(mut self, format: impl Fn(f64, f64) -> String + 'a) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    /// Show it in the plain look, with its name and its value above it ([`crate::plain::meter`]).
    pub fn ui(self, ui: &mut Ui) -> Response {
        let label = self.label.clone();
        crate::plain::measured(ui, &label, |ui, size, paint| self.show(ui, size, paint))
    }

    /// Lay it out at `size` and paint it with `paint`.
    pub fn show(self, ui: &mut Ui, size: Vec2, paint: impl FnOnce(&mut Ui, &MeterState)) -> Response {
        let v = if self.value.is_nan() { self.range.min } else { self.value };
        show(ui, accesskit::Role::Meter, self.label, Some(v), self.range, self.format, size, paint)
    }
}

/// How far a task has got; without a value, indeterminate.
pub struct ProgressBar<'a> {
    label: String,
    value: Option<f64>,
    range: Range,
    format: Option<Format<'a>>,
}

impl<'a> ProgressBar<'a> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// A progress bar named `label` at `value` (`None`: indeterminate), in 0..=100.
    pub fn new(label: impl Into<String>, value: Option<f64>) -> Self {
        Self { label: label.into(), value, range: Range::new(0.0, 100.0, None), format: None }
    }

    /// The range (repaired if broken).
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.range = Range::new(min, max, None);
        self
    }

    /// The value text from the (clamped) value and its fraction (default: a percentage).
    pub fn format(mut self, format: impl Fn(f64, f64) -> String + 'a) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    /// Show it in the plain look, with its name and its value above it ([`crate::plain::meter`]).
    pub fn ui(self, ui: &mut Ui) -> Response {
        let label = self.label.clone();
        crate::plain::measured(ui, &label, |ui, size, paint| self.show(ui, size, paint))
    }

    /// Lay it out at `size` and paint it with `paint`.
    pub fn show(self, ui: &mut Ui, size: Vec2, paint: impl FnOnce(&mut Ui, &MeterState)) -> Response {
        let v = self.value.filter(|v| v.is_finite());
        show(ui, accesskit::Role::ProgressIndicator, self.label, v, self.range, self.format, size, paint)
    }
}

#[allow(clippy::too_many_arguments)]
fn show(
    ui: &mut Ui,
    role: accesskit::Role,
    label: String,
    value: Option<f64>,
    range: Range,
    format: Option<Format<'_>>,
    size: Vec2,
    paint: impl FnOnce(&mut Ui, &MeterState),
) -> Response {
    let ctx = ui.ctx().clone();
    let id = crate::control::stable_id(ui, ("bisque::meter", &label));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let response = ui.interact(rect, id, Sense::hover());
    let value = value.map(|v| v.clamp(range.min, range.max));
    let fraction = value.map_or(0.0, |v| range.fraction(v));
    let complete = role == accesskit::Role::ProgressIndicator && value.is_some_and(|v| v >= range.max);
    let text = value.map(|v| match &format {
        Some(f) => f(v, fraction),
        None => {
            let seps = Separators::of(crate::locale(&ctx).tag());
            number::format_percent((fraction * 100.0).round() / 100.0, seps, Some(0), true)
        }
    });
    crate::a11y(&ctx, id, |n| {
        n.set_role(role);
        n.set_label(label);
        n.set_min_numeric_value(range.min);
        n.set_max_numeric_value(range.max);
        if let Some(v) = value {
            n.set_numeric_value(v);
        }
        if let Some(t) = &text {
            n.set_value(t.as_str());
        }
        n.set_read_only();
        n.set_bounds(crate::bounds(rect));
    });
    paint(ui, &MeterState { rect, value, fraction, text, complete });
    response
}
