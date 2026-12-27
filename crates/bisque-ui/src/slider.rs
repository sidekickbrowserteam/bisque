//! Slider: one or more thumbs on a track (APG slider and multi-thumb slider; React Aria
//! `useSlider`/`useSliderThumb`; Radix; Base UI). Headless: Bisque lays out the track at the
//! size you give, handles pointer, keyboard and assistive technology, and hands you every
//! thumb's place to paint.
//!
//! - Keys on a focused thumb: Up/Right increase, Down/Left decrease (Left/Right swap in RTL),
//!   Shift+arrow and Page Up/Down move a tenth of the range, Home/End go to the thumb's
//!   own minimum and maximum. Each thumb is a Tab stop.
//! - Pointer: pressing the track moves the closest thumb there and focuses it; dragging moves
//!   it; grabbing a thumb keeps the point you grabbed under the pointer, and doesn't change
//!   the value by itself. Of several thumbs under the pointer, the one that can go the way you
//!   drag moves. A drag ends when the number of values changes.
//! - Thumbs never cross: a thumb stops at its neighbour (plus [`Slider::min_steps_between`]),
//!   and each thumb tells assistive technology its own minimum and maximum (APG).
//! - `changed` reports every change; `committed` reports once when an interaction ends with
//!   a different value (a key, a release, an assistive-technology action), never when
//!   nothing moved.

use bisque_core::number::{self, Separators};
use bisque_core::range::{Range, Thumbs};
use bisque_core::roving::Orientation;
use bisque_core::slider::{self as core, Move, SliderKey};
use bisque_core::PointerType;
use egui::{accesskit, Event, Key, Pos2, Rect, Response, Sense, Ui, UiBuilder, Vec2};

/// One thumb, for painting.
#[derive(Clone, Debug, PartialEq)]
pub struct ThumbState {
    /// Its value.
    pub value: f64,
    /// Where it sits, 0 at the minimum to 1 at the maximum.
    pub fraction: f64,
    /// Its rectangle (centred on its place on the track).
    pub rect: Rect,
    /// The pointer is over it.
    pub hovered: bool,
    /// It is being dragged.
    pub dragging: bool,
    /// It has keyboard focus.
    pub focused: bool,
    /// It has focus and the user is on the keyboard: show a ring.
    pub focus_visible: bool,
}

/// The slider, for painting.
#[derive(Clone, Debug, PartialEq)]
pub struct SliderState {
    /// The track.
    pub track: Rect,
    /// Where the thumbs' centres go: the track, or less of it with [`Slider::thumbs_inside`].
    pub travel: Rect,
    /// The thumbs, in value order.
    pub thumbs: Vec<ThumbState>,
    /// It can't be used.
    pub disabled: bool,
    /// Its orientation.
    pub orientation: Orientation,
    /// Right-to-left (a horizontal track fills from the right).
    pub rtl: bool,
}

impl SliderState {
    /// The point on the track at `fraction` (0 = the minimum end), for painting fills: where the
    /// centre of a thumb there is.
    pub fn point_at(&self, fraction: f64) -> Pos2 {
        point_at(self.travel, self.orientation, self.rtl, fraction)
    }
}

/// What happened this frame.
#[derive(Clone, Debug)]
pub struct SliderOutput {
    /// The track's response.
    pub response: Response,
    /// The thumb whose value changed, and how.
    pub changed: Option<(usize, PointerType)>,
    /// An interaction ended with a different value than it started with.
    pub committed: bool,
}

/// A slider over `values` (one value: a plain slider; several: a range slider). The values
/// are put in order and into the range when shown, without reporting a change.
pub struct Slider<'a> {
    label: String,
    values: &'a mut [f64],
    range: Range,
    gap: f64,
    orientation: Orientation,
    disabled: bool,
    thumb_labels: Vec<String>,
    format: Option<Box<dyn Fn(f64) -> String + 'a>>,
    thumb_size: f32,
    inside: bool,
    page: Option<f64>,
}

impl<'a> Slider<'a> {
    /// Does it go up, for a look that gives it a size?
    pub fn is_vertical(&self) -> bool {
        self.orientation == Orientation::Vertical
    }

    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// A slider named `label` over `values`, 0 to 100 in steps of 1.
    pub fn new(label: impl Into<String>, values: &'a mut [f64]) -> Self {
        Self {
            label: label.into(),
            values,
            range: Range::new(0.0, 100.0, Some(1.0)),
            gap: 0.0,
            orientation: Orientation::Horizontal,
            disabled: false,
            thumb_labels: Vec::new(),
            format: None,
            thumb_size: 20.0,
            inside: false,
            page: None,
        }
    }

    /// One value.
    pub fn single(label: impl Into<String>, value: &'a mut f64) -> Self {
        Self::new(label, std::slice::from_mut(value))
    }

    /// The range and step (`None`: any value).
    pub fn range(mut self, min: f64, max: f64, step: Option<f64>) -> Self {
        self.range = Range::new(min, max, step);
        self
    }

    /// How far Page Up, Page Down and Shift with an arrow go (default: a tenth of the range).
    pub fn page(mut self, by: f64) -> Self {
        self.page = Some(by);
        self
    }

    /// Minimum whole steps between neighbouring thumbs.
    pub fn min_steps_between(mut self, steps: u32) -> Self {
        self.gap = f64::from(steps);
        self
    }

    /// Vertical: the minimum at the bottom.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A name per thumb ("Minimum price", "Maximum price"). Default: the slider's label for
    /// one thumb, "label 1", "label 2"... for several.
    pub fn thumb_labels(mut self, labels: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.thumb_labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// How a value is read out (default: the number in the locale, with the step's decimals).
    pub fn format(mut self, format: impl Fn(f64) -> String + 'a) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    /// The square each thumb takes for the pointer (default 20 points).
    pub fn thumb_size(mut self, size: f32) -> Self {
        self.thumb_size = size.max(1.0);
        self
    }

    /// Keep the thumbs inside the track at both ends (Radix and Base UI `thumbAlignment="edge"`).
    /// Default: their centres reach the ends, so half a thumb stands out there.
    pub fn thumbs_inside(mut self, inside: bool) -> Self {
        self.inside = inside;
        self
    }

    /// Show it in the plain look, with its name above it ([`crate::plain::slider`]).
    pub fn ui(self, ui: &mut Ui) -> SliderOutput {
        let (label, width) = (self.label.clone(), crate::plain::field_width(ui));
        let size = if self.orientation == Orientation::Vertical { Vec2::new(24.0, 160.0) } else { Vec2::new(width, 24.0) };
        crate::plain::labelled(ui, &label, "", false, width, |ui| self.thumb_size(24.0).thumbs_inside(true).show(ui, size, crate::plain::slider))
    }

    /// Lay out the track at `size` and paint it with `paint`.
    pub fn show(self, ui: &mut Ui, size: Vec2, paint: impl FnOnce(&mut Ui, &SliderState)) -> SliderOutput {
        let Slider { label, values, range, gap, orientation, disabled, thumb_labels, format, thumb_size, inside, page } = self;
        let ctx = ui.ctx().clone();
        let disabled = disabled || !ui.is_enabled();
        let locale = crate::locale(&ctx);
        let rtl = locale.is_rtl() && orientation == Orientation::Horizontal;
        let thumbs = Thumbs { range, gap };
        thumbs.normalize(values);
        let n = values.len();
        let id = crate::control::stable_id(ui, ("bisque::slider", &label));
        let thumb_id = |i: usize| id.with(("thumb", i));
        let seps = Separators::of(locale.tag());
        let text = |v: f64| match &format {
            Some(f) => f(v),
            None => number::format(v, seps, range.step.map(bisque_core::range::decimals), true),
        };
        let drag_key = id.with("drag");
        let paged = |m: Move| match (m, page) {
            (Move::Pages(n), Some(page)) => Move::Steps(n * (page / range.key_step()).round().max(1.0)),
            _ => m,
        };

        let mut changed: Option<(usize, PointerType)> = None;
        let mut committed = false;

        let inner = ui.scope_builder(UiBuilder::new().scope_id(id).sense(Sense::hover()), |ui| {
            // The group's node first: AccessKit parents the thumbs to it only if it exists.
            let group = ui.response().id;
            crate::a11y(&ctx, group, |node| {
                node.set_role(accesskit::Role::Group);
                node.set_label(label.as_str());
                if disabled {
                    node.set_disabled();
                }
            });
            let (track_rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let track = ui.interact(track_rect, id.with("track"), if disabled { Sense::hover() } else { Sense::CLICK | Sense::DRAG });
            let travel = if inside { travel(track_rect, orientation, thumb_size) } else { track_rect };
            let place = |v: f64| point_at(travel, orientation, rtl, range.fraction(v));
            let fraction_at = |p: Pos2| fraction_at(travel, orientation, rtl, p);
            let value_at = |f: f64| range.min + f * (range.max - range.min);

            // Thumbs, created where they were at the start of the frame.
            let mut responses = Vec::with_capacity(n);
            for (i, v) in values.iter().enumerate() {
                let rect = Rect::from_center_size(place(*v), Vec2::splat(thumb_size));
                let sense = if disabled { Sense::hover() } else { Sense::click_and_drag() };
                let r = ui.interact(rect, thumb_id(i), sense);
                crate::reveal_focus(ui, r.id, rect);
                crate::press::hold_focus(&r);
                responses.push(r);
            }

            let touch = ctx.input(|i| i.any_touches());
            let pointer_kind = if touch { PointerType::Touch } else { PointerType::Mouse };
            // Other values than the ones it began with: which thumb was meant is anyone's guess.
            let mut drag: Option<Drag> = ctx.data(|d| d.get_temp(drag_key)).filter(|d: &Drag| d.count == n);

            if !disabled {
                // Pointer down: on a thumb, grab it; on the track, move the closest thumb there.
                if crate::press::primary_down_plain(&ctx) {
                    let pos = ctx.input(|i| i.pointer.interact_pos());
                    let on_thumb = (0..n).rev().find(|&i| crate::press::is_over(&responses[i]));
                    if let (Some(pos), Some(i)) = (pos, on_thumb) {
                        let offset = fraction_at(pos) - range.fraction(values[i]);
                        drag = Some(Drag { thumb: i, offset, start: values[i], count: n, pressed: Some(pos) });
                        responses[i].request_focus();
                    } else if let (Some(pos), true) = (pos, crate::press::is_over(&track)) {
                        let target = value_at(fraction_at(pos));
                        if let Some(i) = thumbs.closest(values, target) {
                            let start = values[i];
                            let mut pressed = Some(pos);
                            if thumbs.set(values, i, target) {
                                changed = Some((i, pointer_kind));
                                pressed = None;
                            }
                            drag = Some(Drag { thumb: i, offset: 0.0, start, count: n, pressed });
                            responses[i].request_focus();
                        }
                    }
                } else if let Some(mut d) = drag {
                    let (down, pos) = (crate::press::primary_held(&ctx, ui.layer_id()), ctx.input(|i| i.pointer.interact_pos()));
                    if let (true, Some(pos)) = (down, pos) {
                        let target = |d: &Drag| value_at((fraction_at(pos) - d.offset).clamp(0.0, 1.0));
                        if let Some(at) = d.pressed {
                            let under = |i: usize| values[i] == values[d.thumb] || responses[i].rect.contains(at);
                            let i = thumbs.pulled(values, d.thumb, target(&d), under);
                            if i != d.thumb {
                                d = Drag { thumb: i, offset: d.offset + range.fraction(d.start) - range.fraction(values[i]), start: values[i], ..d };
                                responses[i].request_focus();
                            }
                        }
                        if thumbs.set(values, d.thumb, target(&d)) {
                            changed = Some((d.thumb, pointer_kind));
                            d.pressed = None;
                        }
                        drag = Some(d);
                    }
                    if !down {
                        // Released, or the pointer is gone (a cancelled touch): commit.
                        committed |= values[d.thumb] != d.start;
                        drag = None;
                    }
                }

                // Keys on the focused thumb.
                let focused = ctx.memory(|m| m.focused()).and_then(|f| (0..n).find(|&i| thumb_id(i) == f));
                if let Some(i) = focused {
                    let keys = slider_keys(&ctx);
                    let before = values[i];
                    for key in keys {
                        let to = core::apply(&range, thumbs.bounds(values, i), values[i], paged(core::on_key(key, locale.dir())));
                        if thumbs.set(values, i, to) {
                            changed = Some((i, PointerType::Keyboard));
                        }
                    }
                    committed |= values[i] != before;
                }

                // Assistive technology on any thumb.
                for i in 0..n {
                    let at = crate::AtActions::read(&ctx, thumb_id(i));
                    let before = values[i];
                    let steps = f64::from(at.increment) - f64::from(at.decrement);
                    if steps != 0.0 {
                        let to = core::apply(&range, thumbs.bounds(values, i), values[i], Move::Steps(steps));
                        thumbs.set(values, i, to);
                    }
                    let set = match &at.set_value {
                        Some(crate::SetValue::Number(v)) => Some(*v),
                        Some(crate::SetValue::Text(t)) => number::parse(t, seps, false),
                        None => None,
                    };
                    if let Some(v) = set {
                        thumbs.set(values, i, v);
                    }
                    // (Focus: egui honours AccessKit Focus on focusable widgets itself.)
                    if values[i] != before {
                        changed = Some((i, PointerType::Virtual));
                        committed = true;
                    }
                }
            } else {
                drag = None;
            }
            ctx.data_mut(|d| match drag {
                Some(v) => {
                    d.insert_temp(drag_key, v);
                }
                None => d.remove::<Drag>(drag_key),
            });

            // Nodes, at the final values.
            let focus_visible = crate::modality::focus_visible(&ctx);
            let mut states = Vec::with_capacity(n);
            for (i, response) in responses.iter().enumerate() {
                let v = values[i];
                let rect = Rect::from_center_size(place(v), Vec2::splat(thumb_size));
                let (lo, hi) = thumbs.bounds(values, i);
                let name = thumb_labels.get(i).cloned().unwrap_or_else(|| if n == 1 { label.clone() } else { format!("{label} {}", i + 1) });
                let value_text = text(v);
                crate::a11y(&ctx, response.id, |node| {
                    node.set_role(accesskit::Role::Slider);
                    node.set_label(name);
                    node.set_numeric_value(v);
                    node.set_min_numeric_value(lo);
                    node.set_max_numeric_value(hi);
                    if let Some(s) = range.step {
                        node.set_numeric_value_step(s);
                    }
                    node.set_numeric_value_jump(page.unwrap_or(range.page()));
                    node.set_value(value_text);
                    if orientation == Orientation::Vertical {
                        node.set_orientation(accesskit::Orientation::Vertical);
                    } else {
                        node.set_orientation(accesskit::Orientation::Horizontal);
                    }
                    node.set_bounds(crate::bounds(rect));
                    if disabled {
                        node.set_disabled();
                    } else {
                        node.add_action(accesskit::Action::Focus);
                        node.add_action(accesskit::Action::Increment);
                        node.add_action(accesskit::Action::Decrement);
                        node.add_action(accesskit::Action::SetValue);
                    }
                });
                let focused = response.has_focus();
                states.push(ThumbState {
                    value: v,
                    fraction: range.fraction(v),
                    rect,
                    hovered: crate::press::is_over(response),
                    dragging: drag.is_some_and(|d| d.thumb == i),
                    focused,
                    focus_visible: focused && focus_visible,
                });
            }
            let state = SliderState { track: track_rect, travel, thumbs: states, disabled, orientation, rtl };
            paint(ui, &state);
            track
        });
        let mut response = inner.inner;
        if changed.is_some() {
            response.mark_changed();
        }
        let _ = inner.response;
        SliderOutput { response, changed, committed }
    }
}

#[derive(Clone, Copy, Debug)]
struct Drag {
    thumb: usize,
    /// Where on the thumb it was grabbed, as a fraction of the track.
    offset: f64,
    start: f64,
    /// How many values there were.
    count: usize,
    /// Where it was pressed, until something moves: another thumb there may be the one meant.
    pressed: Option<Pos2>,
}

/// The track without half a thumb at each end; its middle if a thumb doesn't fit.
fn travel(track: Rect, orientation: Orientation, thumb: f32) -> Rect {
    let by = |length: f32| (thumb / 2.0).min(length.max(0.0) / 2.0);
    match orientation {
        Orientation::Horizontal => track.shrink2(Vec2::new(by(track.width()), 0.0)),
        Orientation::Vertical => track.shrink2(Vec2::new(0.0, by(track.height()))),
    }
}

fn point_at(track: Rect, orientation: Orientation, rtl: bool, fraction: f64) -> Pos2 {
    let f = fraction as f32;
    match orientation {
        Orientation::Horizontal => {
            let x = if rtl { track.right() - f * track.width() } else { track.left() + f * track.width() };
            Pos2::new(x, track.center().y)
        }
        Orientation::Vertical => Pos2::new(track.center().x, track.bottom() - f * track.height()),
    }
}

fn fraction_at(track: Rect, orientation: Orientation, rtl: bool, p: Pos2) -> f64 {
    let f = match orientation {
        Orientation::Horizontal if track.width() > 0.0 => {
            let f = (p.x - track.left()) / track.width();
            if rtl {
                1.0 - f
            } else {
                f
            }
        }
        Orientation::Vertical if track.height() > 0.0 => (track.bottom() - p.y) / track.height(),
        _ => 0.0,
    };
    f64::from(f).clamp(0.0, 1.0)
}

pub(crate) fn slider_keys(ctx: &egui::Context) -> Vec<SliderKey> {
    use bisque_core::locale::Arrow;
    ctx.input(|i| {
        i.events
            .iter()
            .filter_map(|e| match e {
                Event::Key { key, pressed: true, modifiers, .. } if !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd) => {
                    let shift = modifiers.shift;
                    Some(match key {
                        Key::ArrowUp => SliderKey::Arrow(Arrow::Up, shift),
                        Key::ArrowDown => SliderKey::Arrow(Arrow::Down, shift),
                        Key::ArrowLeft => SliderKey::Arrow(Arrow::Left, shift),
                        Key::ArrowRight => SliderKey::Arrow(Arrow::Right, shift),
                        Key::PageUp => SliderKey::PageUp,
                        Key::PageDown => SliderKey::PageDown,
                        Key::Home => SliderKey::Home,
                        Key::End => SliderKey::End,
                        _ => return None,
                    })
                }
                _ => None,
            })
            .collect()
    })
}
