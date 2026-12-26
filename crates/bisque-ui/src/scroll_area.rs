//! ScrollArea: content larger than its place, with your own scroll bars (Radix, Base UI).
//!
//! egui's scroll area does the scrolling (wheel, trackpad, touch, momentum, chaining to the area
//! around it). This adds what it lacks: bars you paint, scrolling by keyboard (WCAG 2.1.1), a
//! named node a screen reader can scroll, and keeping the focused control in view (WCAG 2.4.11).

use std::hash::Hash;
use std::ops::Range;

use bisque_core::scroll::{self, Axis, Bars, Move, ShowBars, Signals};
use egui::accesskit::{Action, ActionData, ScrollUnit};
use egui::style::ScrollAnimation;
use egui::{Context, Event, Id, Key, LayerId, Modifiers, Rect, Response, Role, Sense, Ui, UiBuilder, Vec2, Vec2b};

/// One scroll bar, for painting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollBar {
    /// The whole track.
    pub rect: Rect,
    /// The thumb on it. `None` when there is nothing to scroll.
    pub thumb: Option<Rect>,
    /// It scrolls up and down.
    pub vertical: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// Its thumb is being dragged.
    pub dragged: bool,
}

/// How much content is hidden beyond each edge, in points (for fades and shadows).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hidden {
    /// Beyond the left edge.
    pub left: f32,
    /// Beyond the right edge.
    pub right: f32,
    /// Above.
    pub top: f32,
    /// Below.
    pub bottom: f32,
}

/// What [`ScrollArea::show`] returns.
pub struct ScrollAreaOutput<R> {
    /// What `content` returned.
    pub inner: R,
    /// The part of the screen the content shows through. It has the keyboard focus.
    pub response: Response,
    /// It has focus from the keyboard: paint a focus ring around [`Response::rect`].
    pub focus_visible: bool,
    /// How far it is scrolled.
    pub offset: Vec2,
    /// How far it can be scrolled.
    pub max_offset: Vec2,
    /// What is hidden beyond each edge.
    pub hidden: Hidden,
    /// The user is scrolling, or did a moment ago (not when your app scrolls it).
    pub scrolling: bool,
}

/// Room for a focus ring drawn around something at the side of the area.
const RING: f32 = 2.0;

/// The least height without [`ScrollArea::max_height`] (egui's `min_scrolled_height`).
const MIN_HEIGHT: f32 = 64.0;

#[derive(Clone, Copy, Default)]
struct Memory {
    offset: Vec2,
    content: Vec2,
    viewport: Option<Rect>,
    tracks: [Option<Rect>; 2],
    bars: Bars,
    /// Where on the thumb of which axis the pointer holds.
    held: Option<(usize, f32)>,
    /// See [`crate::hold_scroll`].
    hold: bool,
    focused: Option<Id>,
    /// A bar was pressed while this had focus: it keeps it.
    keep_focus: Option<Id>,
    /// Right-to-left: it was put at its start, on the right.
    placed: bool,
    rtl: bool,
    /// Go here: the content or the direction changed, and it stays as far from its start.
    keep: Option<f32>,
}

impl Memory {
    fn axis(&self, d: usize, min_thumb: f32) -> Axis {
        let viewport = self.viewport.map_or(0.0, |r| r.size()[d]);
        let track = self.tracks[d].map_or(0.0, |r| r.size()[d]);
        Axis { viewport, content: self.content[d], track, min_thumb }
    }
}

/// A headless scroll area. Name what it holds ("Messages", "Log").
pub struct ScrollArea {
    label: String,
    axes: Vec2b,
    bars: ShowBars,
    thickness: f32,
    min_thumb: f32,
    line: f32,
    focusable: bool,
    max_size: Vec2,
    auto_shrink: Vec2b,
    scroll_to: [Option<f32>; 2],
    id_salt: Option<Id>,
}

impl ScrollArea {
    fn new(label: impl Into<String>, axes: impl Into<Vec2b>) -> Self {
        Self {
            label: label.into(),
            axes: axes.into(),
            bars: ShowBars::Auto,
            thickness: 10.0,
            min_thumb: scroll::MIN_THUMB,
            line: scroll::LINE,
            focusable: true,
            max_size: Vec2::INFINITY,
            auto_shrink: Vec2b::new(false, true),
            scroll_to: [None; 2],
            id_salt: None,
        }
    }

    /// Scrolls up and down.
    pub fn vertical(label: impl Into<String>) -> Self {
        Self::new(label, [false, true])
    }

    /// Scrolls sideways.
    pub fn horizontal(label: impl Into<String>) -> Self {
        Self::new(label, [true, false])
    }

    /// Scrolls both ways.
    pub fn both(label: impl Into<String>) -> Self {
        Self::new(label, [true, true])
    }

    /// When its bars show. Bars that stay have a strip of their own beside the content, kept free
    /// also while there is nothing to scroll, so the content never jumps; bars that come and go
    /// lie over the content.
    pub fn bars(mut self, show: ShowBars) -> Self {
        self.bars = show;
        self
    }

    /// How wide the bars are (default 10).
    pub fn thickness(mut self, points: f32) -> Self {
        self.thickness = points.max(0.0);
        self
    }

    /// The shortest thumb (default 24).
    pub fn min_thumb(mut self, points: f32) -> Self {
        self.min_thumb = points.max(1.0);
        self
    }

    /// How far an arrow key scrolls (default 40): the height of a row, for rows.
    pub fn line(mut self, points: f32) -> Self {
        self.line = points.max(1.0);
        self
    }

    /// Can it be focused with Tab while there is something to scroll (the default)? Turn it off
    /// only if every part of the content can be reached by focusing a control in it.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// No wider than this.
    pub fn max_width(mut self, points: f32) -> Self {
        self.max_size.x = points;
        self
    }

    /// No higher than this. Like CSS `max-height`, it holds also where less room is left; without
    /// it the area takes the room there is.
    pub fn max_height(mut self, points: f32) -> Self {
        self.max_size.y = points;
        self
    }

    /// Shrink to smaller content (default: only in height)?
    pub fn auto_shrink(mut self, shrink: impl Into<Vec2b>) -> Self {
        self.auto_shrink = shrink.into();
        self
    }

    /// Scroll it here this frame.
    pub fn scroll_to(mut self, offset: Vec2) -> Self {
        self.scroll_to = [Some(offset.x), Some(offset.y)];
        self
    }

    /// A stable identity; without one it goes by its label.
    pub fn id_salt(mut self, salt: impl Hash + std::fmt::Debug) -> Self {
        self.id_salt = Some(Id::unique(salt));
        self
    }

    /// Show `content` with the bars of the plain look ([`crate::plain::scroll_bar`]).
    pub fn ui<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> ScrollAreaOutput<R> {
        let out = self.show(ui, crate::plain::scroll_bar, content);
        crate::plain::focus_ring(ui, out.response.rect, out.focus_visible);
        out
    }

    /// Show `content`; `paint` paints each bar.
    pub fn show<R>(self, ui: &mut Ui, paint: impl FnMut(&Ui, &ScrollBar), content: impl FnOnce(&mut Ui) -> R) -> ScrollAreaOutput<R> {
        self.run(ui, paint, |area, ui, wrap| area.show(ui, |ui| wrap.run(ui, content)))
    }

    /// Show `count` rows of `height`, laying out only those in view: `content` gets their range.
    pub fn show_rows<R>(
        self,
        ui: &mut Ui,
        height: f32,
        count: usize,
        paint: impl FnMut(&Ui, &ScrollBar),
        content: impl FnOnce(&mut Ui, Range<usize>) -> R,
    ) -> ScrollAreaOutput<R> {
        self.run(ui, paint, |area, ui, wrap| area.show_rows(ui, height, count, |ui, range| wrap.run(ui, |ui| content(ui, range))))
    }

    fn run<R>(
        self,
        ui: &mut Ui,
        mut paint: impl FnMut(&Ui, &ScrollBar),
        area: impl FnOnce(egui::ScrollArea, &mut Ui, Content) -> egui::scroll_area::ScrollAreaOutput<R>,
    ) -> ScrollAreaOutput<R> {
        let ctx = ui.ctx().clone();
        let id = match self.id_salt {
            Some(salt) => ui.make_persistent_id(("bisque::scroll", salt)),
            None => crate::control::stable_id(ui, ("bisque::scroll", &self.label)),
        };
        let bar_ids = [id.with("bar-x"), id.with("bar-y")];
        let memory_id = id.with("memory");
        let mut mem: Memory = ctx.data(|d| d.get_temp(memory_id)).unwrap_or_default();
        let enabled = ui.is_enabled();
        let rtl = crate::locale::locale(&ctx).is_rtl();
        let axes = [0, 1].map(|d| mem.axis(d, self.min_thumb));
        let scrolls = [0, 1].map(|d| self.axes[d] && axes[d].overflows());
        // With the focus it stays a Tab stop when its content got shorter: the focus isn't lost.
        let has_focus = ctx.memory(|m| m.has_focus(id));
        let focusable = self.focusable && enabled && (scrolls[0] || scrolls[1] || has_focus);

        // What the user asks for, from last frame's layout, so that it shows in this one.
        let mut to = [None; 2];
        if enabled {
            to = self.bar_input(&ctx, ui.layer_id(), &mut mem, &axes, bar_ids);
            if focusable && has_focus {
                self.keys(ui, &mem, &axes, &scrolls, rtl, &mut to);
            }
            self.wheel_beside(ui, &mem, &axes, &scrolls, &mut to);
        } else {
            mem.held = None;
        }
        self.at_requests(&ctx, id, &mem, &axes, &scrolls.map(|s| s && enabled), &mut to);
        let by_user = to != [None; 2];
        for (d, to) in to.iter_mut().enumerate() {
            *to = self.scroll_to[d].filter(|_| self.axes[d]).or(*to);
        }
        // Right-to-left content starts at the right.
        if rtl && scrolls[0] && !mem.placed {
            to[0] = to[0].or(Some(axes[0].max_offset()));
        }
        mem.placed |= scrolls[0];
        if mem.rtl != rtl && mem.viewport.is_some() {
            // The other side is the start now.
            mem.keep = Some(axes[0].max_offset() - mem.offset.x);
        }
        mem.rtl = rtl;
        to[0] = to[0].or(mem.keep.take().filter(|_| scrolls[0]));
        crate::hold_scroll(&ctx, &mut mem.hold, to != [None; 2]);
        let wheel = ctx.input(|i| i.smooth_scroll_delta()) != Vec2::ZERO;

        // Room for the bars that stay: below, and at the end of the line.
        let gutter = |d: usize| if self.axes[d] && !self.bars.is_overlay() { self.thickness } else { 0.0 };
        let (beside, below) = (gutter(1), gutter(0));
        let outer = ui.available_rect_before_wrap();
        let mut size = outer.size().min(self.max_size);
        // Inside another scroll area egui counts only the part in view as room, which is none
        // below the fold: a height the app gave holds, and without one some of it always shows.
        size.y = if self.max_size.y.is_finite() { self.max_size.y } else { size.y.max(MIN_HEIGHT + below) };
        let mut place = Rect::from_min_size(outer.min, size - Vec2::new(beside, below));
        place.max = place.max.max(place.min);
        if rtl {
            place = place.translate(Vec2::new(beside, 0.0));
        }

        // The viewport's own widget and node, before what is in it. It is focused by Tab, by a
        // screen reader, and by a mouse press on content that takes none itself
        // (a finger lands on egui's own drag surface instead).
        let sense = if focusable { Sense::click() } else { Sense::hover() };
        let mut response = ui.interact(mem.viewport.map_or(place, |r| Rect::from_min_size(place.min, r.size())), id, sense);
        if focusable {
            crate::press::hold_focus(&response);
            let pressed = response.is_pointer_button_down_on() && ctx.input(|i| i.pointer.primary_pressed());
            if pressed || crate::AtActions::read(&ctx, id).focus {
                response.request_focus();
            }
        }
        let label = self.label.as_str();
        crate::a11y(&ctx, id, |n| {
            n.set_role(Role::ScrollView);
            n.set_label(label);
        });

        // egui does the scrolling.
        let mut inside = ui.new_child(UiBuilder::new().max_rect(place));
        let mut scroll_area = egui::ScrollArea::new(self.axes)
            .id_salt(id)
            .auto_shrink(self.auto_shrink)
            .min_scrolled_width(0.0)
            .min_scrolled_height(0.0)
            .scroll_bar_visibility(egui::containers::scroll_area::ScrollBarVisibility::AlwaysHidden);
        if let Some(x) = to[0] {
            scroll_area = scroll_area.horizontal_scroll_offset(x);
        }
        if let Some(y) = to[1] {
            scroll_area = scroll_area.vertical_scroll_offset(y);
        }
        let focused = ctx.memory(|m| m.focused());
        let reveal = focused.filter(|_| focused != mem.focused && crate::modality::focus_visible(&ctx));
        mem.focused = focused;
        if !self.axes[0] {
            // Too wide for an area that only scrolls down: cut off, not over what is beside it
            // (egui lets it, CSS doesn't). Focus rings at the edge may stand out a little.
            let clip = inside.clip_rect();
            inside.set_clip_rect(clip.intersect(inside.max_rect().expand2(Vec2::new(RING, f32::INFINITY))));
        }
        let out = area(scroll_area, &mut inside, Content { id, reveal });
        let reveal = reveal.filter(|f| ctx.memory(|m| m.has_focus(*f)));
        if let Some(rect) = reveal.and_then(|f| rect_inside(&ctx, id, f)) {
            crate::reveal_outside(ui, rect, out.inner_rect);
        }

        // Where everything ended up.
        let before = mem;
        mem = Memory { offset: out.state.clamped_offset(), content: out.content_size, viewport: Some(out.inner_rect), ..before };
        let viewport = out.inner_rect;
        let max_before = axes[0].max_offset();
        let axes = [0, 1].map(|d| mem.axis(d, self.min_thumb));
        let scrolls = [0, 1].map(|d| self.axes[d] && axes[d].overflows());
        if rtl && before.placed && before.viewport.is_some() && self.scroll_to[0].is_none() && axes[0].max_offset() != max_before {
            // It grew or shrank: at the left, away from where its lines start (as in a browser).
            let from_start = max_before - to[0].unwrap_or(before.offset.x);
            mem.keep = Some(axes[0].clamp(axes[0].max_offset() - from_start));
            ctx.request_discard("a right-to-left scroll area keeps its distance from the right");
        }
        let mut total = viewport;
        total.max.y += below;
        if rtl {
            total.min.x -= beside;
        } else {
            total.max.x += beside;
        }
        ui.advance_cursor_after_rect(total);
        response.rect = viewport;
        crate::reveal_focus(ui, id, viewport);
        // Laid out for the first time: go on at the right end at once, without showing the left.
        if rtl && scrolls[0] && before.viewport.is_none() {
            ctx.request_discard("a right-to-left scroll area starts at the right");
        }

        // Did the user scroll? Not when the app did, or when the content changed under the offset.
        let moved = (mem.offset - before.offset).abs().max_elem() > 0.01 && before.viewport.is_some();
        let fingers = ctx.input(|i| i.pointer.any_down() || i.any_touches());
        let scrolled = moved && before.content == mem.content && (by_user || wheel || fingers || before.bars.is_scrolling());
        let over = |rect: Rect| enabled && ui.rect_contains_pointer(rect);
        let over_bar = mem.tracks.iter().flatten().any(|r| over(*r));
        let now = ctx.input(|i| i.time);
        mem.bars.update(self.bars, now, Signals { scrolled, dragging: mem.held.is_some(), over_area: over(total), over_bar });

        // The bars, above the content. They never take focus (native bars don't).
        let visible = [0, 1].map(|d| self.axes[d] && mem.bars.visible(self.bars, scrolls[d]));
        for d in 0..2 {
            mem.tracks[d] = None;
            if !visible[d] {
                continue;
            }
            let mut track = viewport;
            if self.bars.is_overlay() {
                // Both show: they stop short of the corner.
                let corner = if visible[1 - d] { self.thickness } else { 0.0 };
                if d == 0 {
                    track.min.y = track.max.y - self.thickness;
                    if rtl {
                        track.min.x += corner;
                    } else {
                        track.max.x -= corner;
                    }
                } else {
                    track.max.y -= corner;
                    if rtl {
                        track.max.x = track.min.x + self.thickness;
                    } else {
                        track.min.x = track.max.x - self.thickness;
                    }
                }
            } else if d == 0 {
                (track.min.y, track.max.y) = (viewport.max.y, viewport.max.y + below);
            } else if rtl {
                (track.min.x, track.max.x) = (viewport.min.x - beside, viewport.min.x);
            } else {
                (track.min.x, track.max.x) = (viewport.max.x, viewport.max.x + beside);
            }
            mem.tracks[d] = Some(track);
            let thumb = mem.axis(d, self.min_thumb).thumb(mem.offset[d]).map(|t| {
                let mut r = track;
                r.min[d] = track.min[d] + t.start;
                r.max[d] = r.min[d] + t.size;
                r
            });
            let sense = if thumb.is_some() { Sense::CLICK | Sense::DRAG } else { Sense::hover() };
            let bar = ui.interact(track, bar_ids[d], sense);
            let dragged = mem.held.is_some_and(|(axis, _)| axis == d);
            paint(ui, &ScrollBar { rect: track, thumb, vertical: d == 1, hovered: crate::press::is_over(&bar), dragged });
        }

        // Its accessibility node.
        crate::a11y(&ctx, id, |n| {
            n.set_bounds(crate::bounds(viewport));
            // A press only moves focus here: there is nothing to click.
            n.remove_action(Action::Click);
            n.set_clips_children();
            // For what is in it, also where the item itself doesn't offer it (egui never does).
            n.add_child_action(Action::ScrollIntoView);
            if !enabled {
                n.set_disabled();
            }
            if scrolls[0] {
                n.set_scroll_x(mem.offset.x.into());
                n.set_scroll_x_min(0.0);
                n.set_scroll_x_max(axes[0].max_offset().into());
            }
            if scrolls[1] {
                n.set_scroll_y(mem.offset.y.into());
                n.set_scroll_y_min(0.0);
                n.set_scroll_y_max(axes[1].max_offset().into());
            }
            if enabled {
                for (d, back, on) in [(0, Action::ScrollLeft, Action::ScrollRight), (1, Action::ScrollUp, Action::ScrollDown)] {
                    let (before, after) = axes[d].hidden(mem.offset[d]);
                    if scrolls[d] && before > 0.0 {
                        n.add_action(back);
                    }
                    if scrolls[d] && after > 0.0 {
                        n.add_action(on);
                    }
                }
                if scrolls[0] || scrolls[1] {
                    n.add_action(Action::SetScrollOffset);
                }
            }
        });

        if let Some(at) = mem.bars.next_deadline(self.bars) {
            ctx.request_repaint_after_secs((at - now) as f32);
        }
        let hidden = |d: usize| if self.axes[d] { axes[d].hidden(mem.offset[d]) } else { (0.0, 0.0) };
        let ((left, right), (top, bottom)) = (hidden(0), hidden(1));
        let max = |d: usize| if self.axes[d] { axes[d].max_offset() } else { 0.0 };
        let output = ScrollAreaOutput {
            inner: out.inner,
            focus_visible: response.has_focus() && crate::modality::focus_visible(&ctx),
            response,
            offset: mem.offset,
            max_offset: Vec2::new(max(0), max(1)),
            hidden: Hidden { left, right, top, bottom },
            scrolling: mem.bars.is_scrolling(),
        };
        ctx.data_mut(|d| d.insert_temp(memory_id, mem));
        output
    }

    /// Presses and drags on the bars.
    fn bar_input(&self, ctx: &Context, layer: LayerId, mem: &mut Memory, axes: &[Axis; 2], bar_ids: [Id; 2]) -> [Option<f32>; 2] {
        let mut to = [None; 2];
        // On a click egui takes focus from whatever isn't under the pointer, part of it only after
        // this: then it is given back in the next frame.
        if let Some(keep) = mem.keep_focus.take().filter(|_| ctx.memory(|m| m.focused().is_none())) {
            ctx.memory_mut(|m| m.request_focus(keep));
        }
        let button = ctx.input(|i| i.pointer.any_pressed() || i.pointer.any_released());
        let on_bar = |d: usize| mem.tracks[d].is_some() && ctx.read_response(bar_ids[d]).is_some_and(|r| r.contains_pointer());
        if let Some(keep) = mem.focused.filter(|_| button && (on_bar(0) || on_bar(1))) {
            mem.keep_focus = Some(keep);
            ctx.memory_mut(|m| m.request_focus(keep));
            ctx.request_repaint();
        }
        let (pressed, pointer) = ctx.input(|i| (i.pointer.primary_pressed(), i.pointer.interact_pos()));
        let down = crate::press::primary_held(ctx, layer);
        for d in 0..2 {
            let Some((track, bar)) = mem.tracks[d].zip(ctx.read_response(bar_ids[d])) else {
                continue;
            };
            let Some(at) = pointer.map(|p| p[d] - track.min[d]) else {
                continue;
            };
            match mem.held {
                Some((axis, hold)) if axis == d && down => to[d] = Some(axes[d].drag(at, hold, mem.offset[d])),
                // Pressed, or pressed and let go within one slow frame.
                None if (down && pressed && bar.is_pointer_button_down_on()) || bar.clicked() => {
                    if let Some((hold, offset)) = axes[d].press(at, mem.offset[d]) {
                        mem.held = Some((d, hold));
                        to[d] = (offset != mem.offset[d]).then_some(offset);
                    }
                }
                _ => {}
            }
        }
        if !down {
            mem.held = None;
        }
        to
    }

    /// Scrolling keys while it has focus. A key that moves nothing is left for the app.
    fn keys(&self, ui: &Ui, mem: &Memory, axes: &[Axis; 2], scrolls: &[bool; 2], rtl: bool, to: &mut [Option<f32>; 2]) {
        // Page keys, Home and End go down the page, or along a line that only scrolls sideways.
        let main = if scrolls[1] { 1 } else { 0 };
        let back = if main == 0 && rtl { -1 } else { 1 };
        let (home, end) = if back < 0 { (Move::End, Move::Start) } else { (Move::Start, Move::End) };
        let moves = [
            (Modifiers::SHIFT, Key::Space, main, Move::Pages(-back)),
            (Modifiers::NONE, Key::Space, main, Move::Pages(back)),
            (Modifiers::NONE, Key::PageUp, main, Move::Pages(-back)),
            (Modifiers::NONE, Key::PageDown, main, Move::Pages(back)),
            (Modifiers::COMMAND, Key::Home, main, home),
            (Modifiers::COMMAND, Key::End, main, end),
            (Modifiers::NONE, Key::Home, main, home),
            (Modifiers::NONE, Key::End, main, end),
            (Modifiers::NONE, Key::ArrowUp, 1, Move::Lines(-1)),
            (Modifiers::NONE, Key::ArrowDown, 1, Move::Lines(1)),
            (Modifiers::NONE, Key::ArrowLeft, 0, Move::Lines(-1)),
            (Modifiers::NONE, Key::ArrowRight, 0, Move::Lines(1)),
        ];
        // In the order they were pressed: a slow frame holds several.
        ui.input_mut(|i| {
            i.events.retain(|event| {
                let Event::Key { key, pressed: true, modifiers, .. } = event else { return true };
                let hit = moves.iter().find(|(m, k, d, _)| k == key && scrolls[*d] && modifiers.matches_logically(*m));
                let Some(&(_, _, d, by)) = hit else { return true };
                let offset = to[d].unwrap_or(mem.offset[d]);
                let next = axes[d].moved(offset, by, self.line);
                if next == offset {
                    return true;
                }
                to[d] = Some(next);
                false
            });
        });
    }

    /// The wheel over the strips of the bars, which lie outside egui's scroll area. At an end it
    /// is left for the area around this one.
    fn wheel_beside(&self, ui: &Ui, mem: &Memory, axes: &[Axis; 2], scrolls: &[bool; 2], to: &mut [Option<f32>; 2]) {
        if self.bars.is_overlay() || !mem.tracks.iter().flatten().any(|r| ui.rect_contains_pointer(*r)) {
            return;
        }
        for d in 0..2 {
            let from = to[d].unwrap_or(mem.offset[d]);
            let next = axes[d].clamp(from - ui.input(|i| i.smooth_scroll_delta()[d]));
            if scrolls[d] && next != from {
                ui.input_mut(|i| i.smooth_scroll_delta[d] = 0.0);
                to[d] = Some(next);
            }
        }
    }

    /// Scroll requests of an assistive technology. They are always taken out: egui would scroll
    /// whichever scroll area ends next, a disabled one too.
    fn at_requests(&self, ctx: &Context, id: Id, mem: &Memory, axes: &[Axis; 2], scrolls: &[bool; 2], to: &mut [Option<f32>; 2]) {
        ctx.input_mut(|i| {
            i.consume_accesskit_action_requests(id, |request| {
                let (d, sign) = match request.action {
                    Action::ScrollLeft => (0, -1),
                    Action::ScrollRight => (0, 1),
                    Action::ScrollUp => (1, -1),
                    Action::ScrollDown => (1, 1),
                    Action::SetScrollOffset => {
                        if let Some(ActionData::SetScrollOffset(p)) = request.data {
                            for (d, v) in [p.x, p.y].into_iter().enumerate() {
                                if scrolls[d] && v.is_finite() {
                                    to[d] = Some(axes[d].clamp(v as f32));
                                }
                            }
                        }
                        return true;
                    }
                    _ => return false,
                };
                if scrolls[d] {
                    let by = match request.data {
                        Some(ActionData::ScrollUnit(ScrollUnit::Item)) => Move::Lines(sign),
                        _ => Move::Pages(sign),
                    };
                    to[d] = Some(axes[d].moved(to[d].unwrap_or(mem.offset[d]), by, self.line));
                }
                true
            });
        });
    }
}

/// Where `focused` is, if it is in the content of the viewport `area`: everything in the content
/// came after the viewport, and nothing else has yet.
fn rect_inside(ctx: &Context, area: Id, focused: Id) -> Option<Rect> {
    ctx.viewport(|v| {
        let widgets = &v.this_pass.widgets;
        let ((layer, at), (own, first)) = widgets.order(focused).zip(widgets.order(area))?;
        (focused != area && layer == own && at > first).then(|| widgets.get(focused).map(|w| w.rect)).flatten()
    })
}

/// Runs the content under the viewport's node, and brings a control in it that just got the
/// keyboard focus into view.
struct Content {
    id: Id,
    reveal: Option<Id>,
}

impl Content {
    fn run<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        let inner = ui.scope_builder(UiBuilder::new().accessibility_parent(self.id), content).inner;
        // (Tab out of a list goes by its button, in one pass: what has the focus now asks for itself, or next pass.)
        let reveal = self.reveal.filter(|f| ui.memory(|m| m.has_focus(*f)));
        let reveal = reveal.filter(|f| !crate::has_asked(ui, *f));
        if let Some(rect) = reveal.and_then(|f| rect_inside(ui.ctx(), self.id, f)) {
            ui.scroll_to_rect_animation(rect, None, ScrollAnimation::none());
        }
        inner
    }
}
