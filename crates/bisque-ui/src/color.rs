//! Colour picking (React Aria `useColorArea`, `useColorSlider`, `useColorField`, `useColorSwatch`): a
//! two-dimensional [`ColorArea`], a [`ColorSlider`] for one number, a [`ColorWheel`] for the hue, a
//! [`ColorField`] for `#hex` and a [`ColorSwatch`]. They share one [`Color`] of the app; put those you want next to each other, or in a popover.
//!
//! - The **area** is two sliders in one place, and one Tab stop. The arrows move across and up; with Shift by a
//!   page. Page Up and Page Down move up and down by a page, Home and End to the left and right by one.
//!   Pressing it moves the thumb there; dragging goes on outside of it.
//! - A **slider** has the keys of [`crate::Slider`] and the page of its channel.
//! - The **wheel** goes round: the arrows go on from 359° to 0°. Home and End go to 0° and 359°.
//! - The **field** takes hex digits. Enter and leaving it take over what was typed; what is no colour goes
//!   back to the one before.
//! - Screen readers hear each value with the name of the colour: "50%, dark vibrant blue".
//! - Going through grey or black keeps the hue: the area and a hue slider don't jump.

use std::borrow::Cow;

use bisque_core::color::{Channel, Color, ColorSpace};
use bisque_core::locale::Arrow;
use bisque_core::number::{self, Separators};
use bisque_core::range::Range;
use bisque_core::roving::Orientation;
use bisque_core::slider::{self, Move, SliderKey};
use bisque_core::PointerType;
use egui::{accesskit, Color32, Context, Mesh, Pos2, Rect, Response, Sense, Shape, Ui, UiBuilder, Vec2};

use crate::{Locale, Slider, SliderState, TextField, TextFieldParts};

/// `color` for painting.
pub fn color32(color: &Color) -> Color32 {
    let [r, g, b, a] = color.rgba();
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// `color` in the words of `locale`: "dark vibrant blue, 20% transparent".
pub fn color_name(locale: &Locale, color: &Color) -> String {
    let (name, text) = (color.name(), locale.text());
    let words = text.color_name(&name);
    if name.transparent > 0.0 {
        text.color_transparent(&words, &percent(locale, name.transparent)).into_owned()
    } else {
        words.into_owned()
    }
}

/// The value of `channel` as `locale` writes it: "50%", "200°" or "128".
pub fn channel_text(locale: &Locale, channel: Channel, value: f64) -> String {
    let whole = |v| number::format(v, Separators::of(locale.tag()), Some(0), true);
    match channel {
        Channel::Hue => format!("{}°", whole(value)),
        Channel::Red | Channel::Green | Channel::Blue => whole(value),
        Channel::Alpha => percent(locale, value),
        Channel::Saturation | Channel::Lightness | Channel::Brightness => percent(locale, value / 100.0),
    }
}

fn percent(locale: &Locale, value: f64) -> String {
    number::format_percent(value, Separators::of(locale.tag()), Some(0), true)
}

/// A gradient over `rect`, for the ground of an area or a slider: `color` at each point of a net of `columns` by
/// `rows` fields, even between them. 16 by 16 look smooth for an area, 24 by 1 for a slider of all hues.
pub fn color_gradient(rect: Rect, columns: u32, rows: u32, color: impl Fn(Pos2) -> Color) -> Shape {
    color_gradient_rounded(rect, 0.0, 0.0, columns, rows, color)
}

/// [`color_gradient`] with round corners, and an edge as smooth as that of egui's shapes: it fades over `pixel` points
/// (`1.0 / ui.pixels_per_point()`; 0 for a sharp one).
pub fn color_gradient_rounded(rect: Rect, radius: f32, pixel: f32, columns: u32, rows: u32, color: impl Fn(Pos2) -> Color) -> Shape {
    const STEPS: u32 = 6;
    // Half of the fading is inside, half outside.
    let half = pixel.max(0.0) / 2.0;
    let rect = rect.shrink(half.min(rect.width() / 4.0).min(rect.height() / 4.0));
    let (columns, rows, height) = (columns.max(1), rows.max(1), rect.height());
    let radius = (radius - half).min(rect.width() / 2.0).min(height / 2.0).max(0.0);
    let steps = if radius > 0.0 { STEPS } else { 0 };
    // How far down each line of the net is, and how far from the sides it begins and ends.
    let corner = |i: u32| {
        let (sin, cos) = (i as f32 / STEPS as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
        (radius * (1.0 - cos), radius * (1.0 - sin))
    };
    let even = (1..rows).map(|y| height * y as f32 / rows as f32).filter(|y| *y > radius && *y < height - radius).map(|y| (y, 0.0));
    let below = (0..=steps).rev().map(|i| (height - corner(i).0, corner(i).1));
    let lines: Vec<(f32, f32)> = (0..=steps).map(corner).chain(even).chain(below).collect();
    let rows = lines.len() as u32 - 1;
    let mut mesh = Mesh::default();
    mesh.reserve_vertices(((columns + 1) * (rows + 1) + 2 * (columns + rows)) as usize);
    mesh.reserve_triangles((columns * rows * 2 + 4 * (columns + rows)) as usize);
    for (y, inset) in lines {
        for x in 0..=columns {
            let at = rect.min + Vec2::new(inset + (rect.width() - 2.0 * inset) * x as f32 / columns as f32, y);
            mesh.colored_vertex(at, color32(&color(at)));
        }
    }
    for y in 0..rows {
        for x in 0..columns {
            let i = y * (columns + 1) + x;
            mesh.add_triangle(i, i + 1, i + columns + 1);
            mesh.add_triangle(i + 1, i + columns + 2, i + columns + 1);
        }
    }
    if half > 0.0 {
        // Once around the net: each point has another outside it, without colour.
        let at = |x: u32, y: u32| y * (columns + 1) + x;
        let (top, right) = ((0..columns).map(|x| at(x, 0)), (0..rows).map(|y| at(columns, y)));
        let (bottom, left) = ((1..=columns).rev().map(|x| at(x, rows)), (1..=rows).rev().map(|y| at(0, y)));
        let around: Vec<u32> = top.chain(right).chain(bottom).chain(left).collect();
        let (first, count) = (mesh.vertices.len() as u32, around.len() as u32);
        let middle = rect.shrink(radius.max(0.01));
        for i in &around {
            let pos = mesh.vertices[*i as usize].pos;
            mesh.colored_vertex(pos + (pos - middle.clamp(pos)).normalized() * 2.0 * half, Color32::TRANSPARENT);
        }
        for (n, i) in (0..count).zip(&around) {
            let next = (n + 1) % count;
            mesh.add_triangle(*i, first + n, around[next as usize]);
            mesh.add_triangle(around[next as usize], first + n, first + next);
        }
    }
    Shape::mesh(mesh)
}

/// `color` with another number for `channel`. One of red, green and blue doesn't take it out of the space it is
/// in, where its hue is kept; any other takes it to one that has a hue.
fn changed_to(color: &Color, space: ColorSpace, channel: Channel, value: f64) -> Color {
    let new = color.to(space).with(channel, value);
    if new.space() == ColorSpace::Rgb && color.space() != ColorSpace::Rgb {
        new.after(color)
    } else {
        new
    }
}

/// The space for `channels`: the one of `color` if it has them, so that nothing is lost.
fn space_for(color: &Color, channels: &[Channel]) -> ColorSpace {
    let has = |space: &ColorSpace| channels.iter().all(|c| *c == Channel::Alpha || space.channels().contains(c));
    [color.space(), ColorSpace::Hsb, ColorSpace::Hsl, ColorSpace::Rgb].into_iter().find(has).unwrap_or(color.space())
}

/// The ground shows its colours in full, whatever the alpha is, but for a slider of that.
fn on_ground(color: Color, channels: &[Channel]) -> Color {
    if channels.contains(&Channel::Alpha) {
        color
    } else {
        color.with(Channel::Alpha, 1.0)
    }
}

// --- Area ---------------------------------------------------------------------------------------

/// The area, for painting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorAreaState {
    /// The area.
    pub rect: Rect,
    /// The thumb, its centre at the colour.
    pub thumb: Rect,
    /// The colour, in the space of the area.
    pub color: Color,
    /// Its channels, across and up.
    pub channels: [Channel; 2],
    /// The pointer is over the thumb.
    pub hovered: bool,
    /// The thumb is being dragged.
    pub dragging: bool,
    /// It has keyboard focus.
    pub focused: bool,
    /// It has focus and the user is on the keyboard: show a ring.
    pub focus_visible: bool,
    /// It can't be used.
    pub disabled: bool,
    /// Right-to-left: the numbers across grow to the left.
    pub rtl: bool,
}

impl ColorAreaState {
    /// The colour that pressing at `at` picks, without its alpha: for [`color_gradient`].
    pub fn color_at(&self, at: Pos2) -> Color {
        let [x, y] = self.channels;
        let [fx, fy] = fractions(self.rect, self.rtl, at);
        on_ground(self.color.with(x, fx * x.max()).with(y, fy * y.max()), &self.channels)
    }
}

/// What happened this frame.
#[derive(Clone, Debug)]
pub struct ColorAreaOutput {
    /// The area's response.
    pub response: Response,
    /// The colour changed, and how.
    pub changed: Option<PointerType>,
    /// An interaction ended with another colour than it began with.
    pub committed: bool,
}

/// Two channels of a colour at once: saturation across and brightness up, unless told otherwise.
pub struct ColorArea<'a> {
    label: String,
    color: &'a mut Color,
    channels: [Channel; 2],
    disabled: bool,
    thumb_size: f32,
}

#[derive(Clone, Copy, Debug, Default)]
struct AreaMem {
    /// Which of the two sliders has the focus or gets it.
    axis: usize,
    /// It changed by the keyboard since it got the focus: the other value was heard.
    moved: bool,
    drag: Option<AreaDrag>,
}

#[derive(Clone, Copy, Debug)]
struct AreaDrag {
    /// Where on the thumb it was grabbed.
    offset: Vec2,
    /// Where it was pressed, until the pointer moves: pressing alone changes nothing.
    pressed: Option<Pos2>,
    start: Color,
}

impl<'a> ColorArea<'a> {
    /// An area named `label` for `color`.
    pub fn new(label: impl Into<String>, color: &'a mut Color) -> Self {
        Self { label: label.into(), color, channels: [Channel::Saturation, Channel::Brightness], disabled: false, thumb_size: 20.0 }
    }

    /// The channel across and the one up. Both have to be of one [`ColorSpace`].
    pub fn channels(mut self, across: Channel, up: Channel) -> Self {
        self.channels = [across, up];
        self
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The square the thumb takes for the pointer (default 20 points).
    pub fn thumb_size(mut self, size: f32) -> Self {
        self.thumb_size = size.max(1.0);
        self
    }

    /// Show it in the plain look, `size` large ([`crate::plain::color_area`]).
    pub fn ui(self, ui: &mut Ui, size: Vec2) -> ColorAreaOutput {
        self.show(ui, size, crate::plain::color_area)
    }

    /// Lay out the area at `size` and paint it with `paint`.
    pub fn show(self, ui: &mut Ui, size: Vec2, paint: impl FnOnce(&mut Ui, &ColorAreaState)) -> ColorAreaOutput {
        let Self { label, color, channels, disabled, thumb_size } = self;
        let ctx = ui.ctx().clone();
        let disabled = disabled || !ui.is_enabled();
        let locale = crate::locale(&ctx);
        let rtl = locale.is_rtl();
        let space = space_for(color, &channels);
        let id = crate::control::stable_id(ui, ("bisque::color_area", &label));
        let ids = [id.with("x"), id.with("y")];
        let mut mem: AreaMem = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let ranges = channels.map(|c| Range::new(0.0, c.max(), Some(c.step())));
        let begun = *color;
        let mut changed = None;
        let mut committed = false;

        let inner = ui.scope_builder(UiBuilder::new().scope_id(id).sense(Sense::hover()), |ui| {
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::Group);
                n.set_label(label.as_str());
                n.set_role_description(locale.text().color_area());
                if disabled {
                    n.set_disabled();
                }
            });
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            crate::a11y(&ctx, id, |n| n.set_bounds(crate::bounds(rect)));
            let area = ui.interact(rect, id.with("area"), if disabled { Sense::hover() } else { Sense::CLICK | Sense::DRAG });
            let thumb_at = |color: &Color| {
                let color = color.to(space);
                let f = [0, 1].map(|i| ranges[i].fraction(color.get(channels[i])) as f32);
                let x = if rtl { rect.right() - f[0] * rect.width() } else { rect.left() + f[0] * rect.width() };
                Rect::from_center_size(Pos2::new(x, rect.bottom() - f[1] * rect.height()), Vec2::splat(thumb_size))
            };
            let thumb = thumb_at(color);

            // A screen reader's focus on either; the pointer's is on the one across.
            if !disabled {
                if let Some(i) = [0, 1].into_iter().find(|&i| crate::AtActions::read(&ctx, ids[i]).focus) {
                    mem.axis = i;
                    ctx.memory_mut(|m| m.request_focus(ids[i]));
                }
            }
            let responses = [0, 1].map(|i| {
                // One Tab stop: the one that had the focus last.
                let sense = if disabled || i != mem.axis { Sense::hover() } else { Sense::click_and_drag() };
                let response = ui.interact(thumb, ids[i], sense);
                if i == mem.axis {
                    crate::press::hold_focus(&response);
                }
                response
            });
            crate::reveal_focus(ui, ids[mem.axis], thumb);
            let over = !disabled && crate::press::is_over(&responses[mem.axis]);
            let kind = if ctx.input(|i| i.any_touches()) { PointerType::Touch } else { PointerType::Mouse };
            let pick = |color: &mut Color, at: Pos2| {
                let to = fractions(rect, rtl, at);
                for i in [0, 1] {
                    let value = ranges[i].at_fraction(to[i]);
                    if color.to(space).get(channels[i]) != value {
                        *color = changed_to(color, space, channels[i], value);
                    }
                }
            };
            let to_axis = |mem: &mut AreaMem, axis: usize| {
                mem.axis = axis;
                ctx.memory_mut(|m| m.request_focus(ids[axis]));
            };

            if disabled {
                mem.drag = None;
            } else {
                let pos = ctx.input(|i| i.pointer.interact_pos());
                if crate::press::primary_down_plain(&ctx) {
                    if let Some(pos) = pos.filter(|_| over || crate::press::is_over(&area)) {
                        let offset = if over { pos - thumb.center() } else { Vec2::ZERO };
                        mem.drag = Some(AreaDrag { offset, pressed: Some(pos), start: *color });
                        mem.moved = false;
                        to_axis(&mut mem, 0);
                        if !over {
                            pick(color, pos);
                        }
                    }
                } else if let Some(mut drag) = mem.drag {
                    let down = crate::press::primary_held(&ctx, ui.layer_id());
                    if let (true, Some(pos)) = (down, pos) {
                        if drag.pressed != Some(pos) {
                            drag.pressed = None;
                            pick(color, pos - drag.offset);
                        }
                    }
                    mem.drag = down.then_some(drag);
                    committed |= !down && *color != drag.start;
                }
                if *color != begun {
                    changed = Some(kind);
                }

                let stepped = |color: &Color, axis: usize, by: f64| {
                    let channel = channels[axis];
                    slider::apply(&ranges[axis], (0.0, channel.max()), color.to(space).get(channel), Move::Steps(by))
                };
                let mut set = |color: &mut Color, axis: usize, to: f64, how: PointerType| {
                    if to != color.to(space).get(channels[axis]) {
                        *color = changed_to(color, space, channels[axis], to);
                        (changed, committed) = (Some(how), true);
                    }
                };
                if ids.iter().any(|&i| ctx.memory(|m| m.has_focus(i))) {
                    for key in crate::slider::slider_keys(&ctx) {
                        let (axis, more, page) = match key {
                            SliderKey::Arrow(Arrow::Up, shift) => (1, true, shift),
                            SliderKey::Arrow(Arrow::Down, shift) => (1, false, shift),
                            SliderKey::Arrow(Arrow::Right, shift) => (0, !rtl, shift),
                            SliderKey::Arrow(Arrow::Left, shift) => (0, rtl, shift),
                            SliderKey::PageUp => (1, true, true),
                            SliderKey::PageDown => (1, false, true),
                            SliderKey::End => (0, !rtl, true),
                            SliderKey::Home => (0, rtl, true),
                        };
                        let by = if page { (channels[axis].page() / channels[axis].step()).round() } else { 1.0 };
                        set(color, axis, stepped(color, axis, if more { by } else { -by }), PointerType::Keyboard);
                        if mem.axis != axis {
                            to_axis(&mut mem, axis);
                        }
                        mem.moved = true;
                    }
                } else {
                    mem.moved = false;
                }
                for axis in [0, 1] {
                    let at = crate::AtActions::read(&ctx, ids[axis]);
                    let steps = f64::from(at.increment) - f64::from(at.decrement);
                    if steps != 0.0 {
                        set(color, axis, stepped(color, axis, steps), PointerType::Virtual);
                    }
                    if let Some(value) = asked_value(&at, &locale) {
                        set(color, axis, ranges[axis].snap(value), PointerType::Virtual);
                    }
                }
            }

            let shown = color.to(space);
            let thumb = thumb_at(color);
            let name = color_name(&locale, &shown);
            for axis in [0, 1] {
                let (channel, other) = (channels[axis], channels[1 - axis]);
                let value = shown.get(channel);
                let mut text = channel_text(&locale, channel, value);
                if !mem.moved {
                    text += &format!(", {} {}", locale.text().color_channel(other), channel_text(&locale, other, shown.get(other)));
                }
                crate::a11y(&ctx, ids[axis], |n| {
                    write_slider(n, channel, value, thumb, disabled);
                    n.set_label(locale.text().color_channel(channel));
                    n.set_value(format!("{text}, {name}"));
                    n.set_orientation(if axis == 0 { accesskit::Orientation::Horizontal } else { accesskit::Orientation::Vertical });
                });
            }
            let focused = !disabled && ids.iter().any(|&i| ctx.memory(|m| m.has_focus(i)));
            let state = ColorAreaState {
                rect,
                thumb,
                color: shown,
                channels,
                hovered: over,
                dragging: mem.drag.is_some(),
                focused,
                focus_visible: focused && crate::modality::focus_visible(&ctx),
                disabled,
                rtl,
            };
            paint(ui, &state);
            area
        });
        ctx.data_mut(|d| d.insert_temp(id, mem));
        let mut response = inner.inner;
        if changed.is_some() {
            response.mark_changed();
        }
        ColorAreaOutput { response, changed, committed }
    }
}

/// What a screen reader is told of a slider for `channel`.
fn write_slider(n: &mut accesskit::Node, channel: Channel, value: f64, thumb: Rect, disabled: bool) {
    n.set_role(accesskit::Role::Slider);
    n.set_numeric_value(value);
    n.set_min_numeric_value(0.0);
    n.set_max_numeric_value(channel.max());
    n.set_numeric_value_step(channel.step());
    n.set_numeric_value_jump(channel.page());
    n.set_bounds(crate::bounds(thumb));
    if disabled {
        n.set_disabled();
    } else {
        n.add_action(accesskit::Action::Focus);
        n.add_action(accesskit::Action::Increment);
        n.add_action(accesskit::Action::Decrement);
        n.add_action(accesskit::Action::SetValue);
    }
}

/// The value a screen reader asks for.
fn asked_value(at: &crate::AtActions, locale: &Locale) -> Option<f64> {
    match at.set_value.as_ref()? {
        crate::SetValue::Number(v) => Some(*v),
        crate::SetValue::Text(t) => number::parse(t, Separators::of(locale.tag()), false),
    }
}

/// How far `at` is across and up in `rect`, 0 to 1.
fn fractions(rect: Rect, rtl: bool, at: Pos2) -> [f64; 2] {
    let part = |by: f32, of: f32| if of > 0.0 { f64::from((by / of).clamp(0.0, 1.0)) } else { 0.0 };
    let x = if rtl { rect.right() - at.x } else { at.x - rect.left() };
    [part(x, rect.width()), part(rect.bottom() - at.y, rect.height())]
}

// --- Slider -------------------------------------------------------------------------------------

/// A colour slider, for painting.
#[derive(Clone, Copy, Debug)]
pub struct ColorSliderState<'s> {
    /// The track and the thumb.
    pub slider: &'s SliderState,
    /// The colour, in the space of the slider.
    pub color: Color,
    /// What it changes.
    pub channel: Channel,
}

impl ColorSliderState<'_> {
    /// The colour of the track at `at`: for [`color_gradient`]. For hue it is a full one, so that the slider
    /// stays of use for grey; for alpha it is transparent, over a pattern of yours.
    pub fn color_at(&self, at: Pos2) -> Color {
        let (track, rtl) = (self.slider.travel, self.slider.rtl);
        let [x, y] = fractions(track, rtl, at);
        let value = if self.slider.orientation == Orientation::Vertical { y } else { x } * self.channel.max();
        if self.channel == Channel::Hue {
            return full_hue(value);
        }
        on_ground(self.color.with(self.channel, value), &[self.channel])
    }
}

/// What happened this frame.
#[derive(Clone, Debug)]
pub struct ColorSliderOutput {
    /// The track's response.
    pub response: Response,
    /// The colour changed, and how.
    pub changed: Option<PointerType>,
    /// An interaction ended with another value than it began with.
    pub committed: bool,
}

/// A slider for one channel of a colour, named after it unless it gets a label.
pub struct ColorSlider<'a> {
    label: Option<String>,
    color: &'a mut Color,
    channel: Channel,
    space: Option<ColorSpace>,
    orientation: Orientation,
    disabled: bool,
    thumb_size: f32,
    inside: bool,
}

impl<'a> ColorSlider<'a> {
    /// A slider for `channel` of `color`.
    pub fn new(channel: Channel, color: &'a mut Color) -> Self {
        Self { label: None, color, channel, space: None, orientation: Orientation::Horizontal, disabled: false, thumb_size: 20.0, inside: false }
    }

    /// Another name than that of the channel.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Which saturation it is: that of lightness or that of brightness. Default: that of the colour, or the
    /// latter.
    pub fn space(mut self, space: ColorSpace) -> Self {
        self.space = Some(space);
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

    /// The square the thumb takes for the pointer (default 20 points).
    pub fn thumb_size(mut self, size: f32) -> Self {
        self.thumb_size = size;
        self
    }

    /// Keep the thumb inside the track at both ends.
    pub fn thumb_inside(mut self, inside: bool) -> Self {
        self.inside = inside;
        self
    }

    /// Show it in the plain look, `length` long, with its thumb inside of it ([`crate::plain::color_slider`]).
    pub fn ui(self, ui: &mut Ui, length: f32) -> ColorSliderOutput {
        let size = if self.orientation == Orientation::Vertical { Vec2::new(24.0, length) } else { Vec2::new(length, 24.0) };
        self.thumb_inside(true).show(ui, size, crate::plain::color_slider)
    }

    /// Lay out the track at `size` and paint it with `paint`.
    pub fn show(self, ui: &mut Ui, size: Vec2, paint: impl FnOnce(&mut Ui, &ColorSliderState<'_>)) -> ColorSliderOutput {
        let (color, channel) = (self.color, self.channel);
        let locale = crate::locale(ui.ctx());
        let space = self.space.unwrap_or_else(|| space_for(color, &[channel]));
        let before = color.to(space);
        let mut value = before.get(channel);
        let range = Range::new(0.0, channel.max(), Some(channel.step()));
        let label = self.label.unwrap_or_else(|| locale.text().color_channel(channel).into_owned());
        let text = |v: f64| {
            let (value, color) = (channel_text(&locale, channel, v), before.with(channel, v));
            match channel {
                Channel::Alpha => value,
                Channel::Hue => hue_text(&locale, &color, v),
                _ => format!("{value}, {}", color_name(&locale, &color)),
            }
        };
        let out = Slider::single(label, &mut value)
            .range(0.0, channel.max(), Some(channel.step()))
            .page(channel.page())
            .orientation(self.orientation)
            .disabled(self.disabled)
            .thumb_size(self.thumb_size)
            .thumbs_inside(self.inside)
            .format(text)
            .show(ui, size, |ui, slider| {
                let moved = slider.thumbs.first().map(|t| t.value).filter(|v| *v != range.snap(before.get(channel)));
                let color = moved.map_or(before, |v| before.with(channel, v));
                paint(ui, &ColorSliderState { slider, color, channel });
            });
        let changed = out.changed.map(|(_, how)| how);
        if changed.is_some() {
            *color = changed_to(color, space, channel, value);
        }
        ColorSliderOutput { response: out.response, changed, committed: out.committed }
    }
}

/// The name of the hue alone, also of a grey.
fn hue(color: &Color) -> bisque_core::color::ColorName {
    bisque_core::color::ColorName { shade: None, strength: None, tone: color.hue_name(), transparent: 0.0 }
}

// --- Wheel --------------------------------------------------------------------------------------

/// The wheel, for painting: a ring with 0° (red) on the right, and on clockwise, in every language.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorWheelState {
    /// The middle of the ring.
    pub center: Pos2,
    /// The radius of its hole.
    pub inner: f32,
    /// Its own radius.
    pub outer: f32,
    /// The thumb, its centre in the middle of the ring's width.
    pub thumb: Rect,
    /// The colour, in a space that has a hue.
    pub color: Color,
    /// The pointer is over the thumb.
    pub hovered: bool,
    /// The thumb is being dragged.
    pub dragging: bool,
    /// It has keyboard focus.
    pub focused: bool,
    /// It has focus and the user is on the keyboard: show a ring.
    pub focus_visible: bool,
    /// It can't be used.
    pub disabled: bool,
}

impl ColorWheelState {
    /// The ground: the ring in all its hues, of as many `segments` (120 look round). Both edges fade over a `pixel`
    /// (`1.0 / ctx.pixels_per_point()`), as egui's own shapes do; without one (`0.0`) they are jagged.
    pub fn gradient(&self, segments: u32, pixel: f32) -> Shape {
        let segments = segments.max(3);
        let half = (pixel.max(0.0) / 2.0).min((self.outer - self.inner) / 4.0);
        let mut mesh = Mesh::default();
        for i in 0..=segments {
            let hue = 360.0 * f64::from(i) / f64::from(segments);
            let (color, to) = (color32(&full_hue(hue)), Vec2::angled((hue as f32).to_radians()));
            let clear = Color32::TRANSPARENT;
            for (radius, color) in [(self.inner - half, clear), (self.inner + half, color), (self.outer - half, color), (self.outer + half, clear)] {
                mesh.colored_vertex(self.center + to * radius, color);
            }
            if i > 0 {
                for at in (i * 4)..(i * 4 + 3) {
                    mesh.add_triangle(at - 4, at - 3, at);
                    mesh.add_triangle(at - 3, at + 1, at);
                }
            }
        }
        Shape::mesh(mesh)
    }

    /// The colour of the ring where the thumb is.
    pub fn color_of_ring(&self) -> Color {
        full_hue(self.color.get(Channel::Hue))
    }

    /// The largest square in the hole, for a [`ColorArea`].
    pub fn hole(&self) -> Rect {
        Rect::from_center_size(self.center, Vec2::splat(self.inner * std::f32::consts::SQRT_2))
    }
}

/// What happened this frame.
#[derive(Clone, Debug)]
pub struct ColorWheelOutput {
    /// The wheel's response.
    pub response: Response,
    /// As it was painted, to put something in its hole.
    pub state: ColorWheelState,
    /// The hue changed, and how.
    pub changed: Option<PointerType>,
    /// An interaction ended with another hue than it began with.
    pub committed: bool,
}

/// The hue of a colour, on a ring.
pub struct ColorWheel<'a> {
    label: Option<String>,
    color: &'a mut Color,
    width: f32,
    disabled: bool,
    thumb_size: f32,
}

#[derive(Clone, Copy, Debug)]
struct WheelDrag {
    /// Where on the thumb it was grabbed.
    offset: Vec2,
    /// Where it was pressed, until the pointer moves.
    pressed: Option<Pos2>,
    start: f64,
}

impl<'a> ColorWheel<'a> {
    /// A wheel for the hue of `color`, named "Hue" unless it gets a label.
    pub fn new(color: &'a mut Color) -> Self {
        Self { label: None, color, width: 24.0, disabled: false, thumb_size: 20.0 }
    }

    /// Another name than "Hue".
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// How wide the ring is (default 24 points).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(1.0);
        self
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The square the thumb takes for the pointer (default 20 points).
    pub fn thumb_size(mut self, size: f32) -> Self {
        self.thumb_size = size.max(1.0);
        self
    }

    /// Show it in the plain look, `diameter` large ([`crate::plain::color_wheel`]).
    pub fn ui(self, ui: &mut Ui, diameter: f32) -> ColorWheelOutput {
        self.show(ui, diameter, crate::plain::color_wheel)
    }

    /// Lay out the wheel, `diameter` wide and high, and paint it with `paint`.
    pub fn show(self, ui: &mut Ui, diameter: f32, paint: impl FnOnce(&mut Ui, &ColorWheelState)) -> ColorWheelOutput {
        let Self { label, color, width, disabled, thumb_size } = self;
        let ctx = ui.ctx().clone();
        let disabled = disabled || !ui.is_enabled();
        let locale = crate::locale(&ctx);
        let label = label.unwrap_or_else(|| locale.text().color_channel(Channel::Hue).into_owned());
        let space = space_for(color, &[Channel::Hue]);
        let id = crate::control::stable_id(ui, ("bisque::color_wheel", &label));
        let drag_key = id.with("drag");
        let hue = |color: &Color| color.to(space).get(Channel::Hue);
        let mut changed = None;
        let mut committed = false;

        let (rect, _) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
        let (center, outer) = (rect.center(), diameter / 2.0);
        let inner = (outer - width).max(0.0);
        let ring = ui.interact(rect, id.with("ring"), if disabled { Sense::hover() } else { Sense::CLICK | Sense::DRAG });
        let thumb_at = |hue: f64| Rect::from_center_size(center + Vec2::angled((hue as f32).to_radians()) * ((inner + outer) / 2.0), Vec2::splat(thumb_size));
        let thumb = thumb_at(hue(color));
        let response = ui.interact(thumb, id, if disabled { Sense::hover() } else { Sense::click_and_drag() });
        crate::press::hold_focus(&response);
        crate::reveal_focus(ui, id, thumb);
        let over = !disabled && crate::press::is_over(&response);
        let mut drag: Option<WheelDrag> = ctx.data(|d| d.get_temp(drag_key)).filter(|_| !disabled);
        if !disabled {
            let kind = if ctx.input(|i| i.any_touches()) { PointerType::Touch } else { PointerType::Mouse };
            let mut set = |color: &mut Color, to: f64, how: PointerType| {
                let to = to.rem_euclid(360.0);
                let other = to != hue(color);
                if other {
                    *color = changed_to(color, space, Channel::Hue, to);
                    changed = Some(how);
                }
                other
            };
            // (Not in the very middle, which is in no direction.)
            let picked = |at: Pos2| Some(at - center).filter(|v| v.length() > 0.5).map(|v| f64::from(v.angle().to_degrees()).round());
            let pos = ctx.input(|i| i.pointer.interact_pos());
            if crate::press::primary_down_plain(&ctx) {
                let on_ring = |at: &Pos2| over || (crate::press::is_over(&ring) && (inner..=outer).contains(&at.distance(center)));
                if let Some(pos) = pos.filter(on_ring) {
                    let offset = if over { pos - thumb.center() } else { Vec2::ZERO };
                    drag = Some(WheelDrag { offset, pressed: Some(pos), start: hue(color) });
                    ctx.memory_mut(|m| m.request_focus(id));
                    if let Some(to) = picked(pos).filter(|_| !over) {
                        set(color, to, kind);
                    }
                }
            } else if let Some(mut held) = drag {
                let down = crate::press::primary_held(&ctx, ui.layer_id());
                if let Some(pos) = pos.filter(|pos| down && held.pressed != Some(*pos)) {
                    held.pressed = None;
                    if let Some(to) = picked(pos - held.offset) {
                        set(color, to, kind);
                    }
                }
                drag = down.then_some(held);
                committed |= !down && hue(color) != held.start;
            }
            // Steps go round: a range that is three times as long never ends here.
            let round = Range::new(-360.0, 720.0, Some(1.0));
            if ctx.memory(|m| m.has_focus(id)) {
                for key in crate::slider::slider_keys(&ctx) {
                    let by = |shift: bool| if shift { Channel::Hue.page() } else { 1.0 };
                    let now = hue(color);
                    let to = match key {
                        SliderKey::Arrow(Arrow::Up | Arrow::Right, shift) => round.add_steps(now, by(shift)),
                        SliderKey::Arrow(Arrow::Down | Arrow::Left, shift) => round.add_steps(now, -by(shift)),
                        SliderKey::PageUp => round.add_steps(now, by(true)),
                        SliderKey::PageDown => round.add_steps(now, -by(true)),
                        SliderKey::Home => 0.0,
                        SliderKey::End => 359.0,
                    };
                    committed |= set(color, to, PointerType::Keyboard);
                }
            }
            let at = crate::AtActions::read(&ctx, id);
            let steps = f64::from(at.increment) - f64::from(at.decrement);
            if steps != 0.0 {
                committed |= set(color, round.add_steps(hue(color), steps), PointerType::Virtual);
            }
            if let Some(value) = asked_value(&at, &locale).filter(|v| v.is_finite()) {
                committed |= set(color, value.clamp(0.0, 360.0).round(), PointerType::Virtual);
            }
        }
        ctx.data_mut(|d| match drag {
            Some(drag) => {
                d.insert_temp(drag_key, drag);
            }
            None => d.remove::<WheelDrag>(drag_key),
        });

        let shown = color.to(space);
        let value = shown.get(Channel::Hue);
        let thumb = thumb_at(value);
        crate::a11y(&ctx, id, |n| {
            write_slider(n, Channel::Hue, value, thumb, disabled);
            n.set_label(label);
            n.set_value(hue_text(&locale, &shown, value));
        });
        let focused = response.has_focus();
        let state = ColorWheelState {
            center,
            inner,
            outer,
            thumb,
            color: shown,
            hovered: over,
            dragging: drag.is_some(),
            focused,
            focus_visible: focused && crate::modality::focus_visible(&ctx),
            disabled,
        };
        paint(ui, &state);
        let mut response = response;
        response.flags.set(egui::response::Flags::CHANGED, changed.is_some());
        ColorWheelOutput { response, state, changed, committed }
    }
}

fn full_hue(hue: f64) -> Color {
    Color::new(ColorSpace::Hsb, [hue, 100.0, 100.0], 1.0)
}

/// "200°, cyan blue"
fn hue_text(locale: &Locale, color: &Color, value: f64) -> String {
    format!("{}, {}", channel_text(locale, Channel::Hue, value), locale.text().color_name(&hue(color)))
}

// --- Field --------------------------------------------------------------------------------------

/// What happened this frame.
#[derive(Clone, Debug)]
pub struct ColorFieldOutput {
    /// The input's response, if [`TextFieldParts::input`] was called.
    pub response: Option<Response>,
    /// Another colour was taken over.
    pub changed: bool,
}

/// A field for a colour as `#RRGGBB`.
pub struct ColorField<'a> {
    label: String,
    color: &'a mut Color,
    alpha: bool,
    disabled: bool,
    read_only: bool,
}

#[derive(Clone, Default)]
struct FieldMem {
    text: String,
    /// The colour the text was made from.
    of: Option<[u8; 4]>,
    typed: bool,
}

impl<'a> ColorField<'a> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// A field named `label` for `color`.
    pub fn new(label: impl Into<String>, color: &'a mut Color) -> Self {
        Self { label: label.into(), color, alpha: false, disabled: false, read_only: false }
    }

    /// `#RRGGBBAA`: the alpha too.
    pub fn alpha(mut self, alpha: bool) -> Self {
        self.alpha = alpha;
        self
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Focusable and readable, but not changeable.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Show it in the plain look, with its name above it ([`crate::plain::text_field`]).
    pub fn ui(self, ui: &mut Ui) -> ColorFieldOutput {
        let (label, width) = (self.label.clone(), crate::plain::field_width(ui));
        crate::plain::labelled(ui, &label, "", false, width, |ui| self.show(ui, |ui, field| _ = crate::plain::text_field(ui, field, width)))
    }

    /// Lay it out with `layout`, as a [`TextField`].
    pub fn show(self, ui: &mut Ui, layout: impl FnOnce(&mut Ui, &mut TextFieldParts<'_>)) -> ColorFieldOutput {
        let Self { label, color, alpha, disabled, read_only } = self;
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::color_field", &label));
        let mut mem: FieldMem = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let hex = |color: &Color| if alpha { color.hexa() } else { color.hex() };
        // Another colour from elsewhere replaces what is typed (React Stately).
        if !mem.typed || mem.of != Some(color.rgba()) {
            mem = FieldMem { text: hex(color), of: Some(color.rgba()), typed: false };
        }
        let digits = if alpha { 8 } else { 6 };
        // (How many go in is decided below: what is pasted may have a # or spaces in it.)
        let field = TextField::new(label, &mut mem.text).disabled(disabled).read_only(read_only);
        let out = field.show(ui, layout);
        if out.changed {
            mem.typed = true;
            if let Cow::Owned(kept) = only_hex(&mem.text, digits) {
                // The caret stays behind what it was behind.
                if let Some(input) = &out.response {
                    let caret = egui::TextEdit::load_state(&ctx, input.id).and_then(|s| s.cursor.char_range()).map_or(0, |r| r.primary.index.0);
                    let before: String = mem.text.chars().take(caret).collect();
                    let at = only_hex(&before, digits).len();
                    crate::textfield::select(&ctx, input.id, at, at);
                }
                mem.text = kept;
            }
        }
        let left = out.response.as_ref().is_none_or(Response::lost_focus);
        let mut changed = false;
        if mem.typed && (out.submitted || left) {
            let typed = Color::parse_hex(&mem.text).filter(|_| alpha || matches!(mem.text.trim_start_matches('#').len(), 3 | 6));
            if let Some(typed) = typed {
                let typed = if alpha { typed } else { typed.with(Channel::Alpha, color.alpha()) };
                if typed.rgba() != color.rgba() {
                    *color = typed.after(color);
                    changed = true;
                }
            }
            mem = FieldMem { text: hex(color), of: Some(color.rgba()), typed: false };
            ctx.request_repaint();
        }
        ctx.data_mut(|d| d.insert_temp(id, mem));
        ColorFieldOutput { response: out.response, changed }
    }
}

/// `text` without what no hex colour has: at most a `#` and then `digits` digits.
fn only_hex(text: &str, digits: usize) -> Cow<'_, str> {
    let rest = text.strip_prefix('#').unwrap_or(text);
    if rest.len() <= digits && rest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Cow::Borrowed(text);
    }
    let sign = if text.trim_start().starts_with('#') { "#" } else { "" };
    Cow::Owned(sign.chars().chain(text.chars().filter(char::is_ascii_hexdigit).take(digits)).collect())
}

// --- Swatch -------------------------------------------------------------------------------------

/// A colour to look at, with its name for screen readers: an image, no control. For colours to choose from, put it
/// in the options of a [`crate::ListBox`] or [`crate::ToggleGroup`], and name those with [`color_name`].
pub struct ColorSwatch<'a> {
    color: &'a Color,
    label: String,
    name: Option<String>,
}

impl<'a> ColorSwatch<'a> {
    /// A swatch of `color`.
    pub fn new(color: &'a Color) -> Self {
        Self { color, label: String::new(), name: None }
    }

    /// What the colour is for, said after its name.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Another name for the colour, such as that of a brand.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Show it in the plain look, `size` large ([`crate::plain::swatch`]).
    pub fn ui(self, ui: &mut Ui, size: Vec2) -> Response {
        self.show(ui, size, |ui, rect, fill| crate::plain::swatch(ui, rect, fill))
    }

    /// Lay it out at `size` and paint it with `paint`.
    pub fn show(self, ui: &mut Ui, size: Vec2, paint: impl FnOnce(&mut Ui, Rect, Color32)) -> Response {
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        let mut name = self.name.unwrap_or_else(|| swatch_name(ui.ctx(), self.color));
        if !self.label.is_empty() {
            name = format!("{name}, {}", self.label);
        }
        let locale = crate::locale(ui.ctx());
        crate::a11y(ui.ctx(), response.id, |n| {
            n.set_role(accesskit::Role::Image);
            n.set_label(name);
            n.set_role_description(locale.text().color_swatch());
            n.set_bounds(crate::bounds(rect));
        });
        paint(ui, rect, color32(self.color));
        response
    }
}

fn swatch_name(ctx: &Context, color: &Color) -> String {
    let locale = crate::locale(ctx);
    if color.alpha() <= 0.0 {
        locale.text().transparent().into_owned()
    } else {
        color_name(&locale, color)
    }
}
