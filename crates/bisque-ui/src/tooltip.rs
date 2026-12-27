//! Tooltip: a short description of a control, shown on hover and keyboard focus (APG tooltip
//! pattern; Radix, Base UI and React Aria tooltips; WCAG 1.4.13). The rules are in
//! [`bisque_core::tooltip`]; this drives them from egui and draws the tooltip in its own layer.
//!
//! - It describes its trigger: the trigger's `aria-describedby` points at it while it is shown,
//!   and it has role `tooltip`. It never takes focus or presses.
//! - Hoverable: the pointer can move onto it (and across the gap) without it closing.
//! - Escape closes it without moving focus, and isn't passed on (a dialog around it stays
//!   open: Base UI "closes only a tooltip open inside it on the first Escape").
//! - One per window at a time; moving to the next trigger soon after shows it at once.
//!
//! A tooltip adds a description, not a name: an icon-only button still needs its own label.

use bisque_core::geometry::Side;
use bisque_core::position::{Config, Placement};
use bisque_core::tooltip::{Tooltip as Machine, TooltipChange, TooltipConfig, TooltipFrame, TooltipGroup};
use egui::{accesskit::Role, Area, Context, Id, Key, Modifiers, Order, Pos2, Rect, Response, Ui, UiBuilder, Vec2};

/// What the paint closure sees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipState {
    /// The side of the trigger it ended up on (after flipping).
    pub side: Side,
    /// The trigger's rectangle (for an arrow).
    pub anchor: Rect,
}

/// What [`Tooltip::show`] returns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TooltipOutput {
    /// Shown now.
    pub open: bool,
    /// Opened or closed this frame.
    pub change: Option<TooltipChange>,
    /// Its rectangle, while shown.
    pub rect: Option<Rect>,
}

#[derive(Clone, Copy, Debug, Default)]
struct Mem {
    machine: Machine,
    rect: Option<Rect>,
    side: Option<Side>,
    /// The focus came with a click: a key pressed later makes it visible, but opens nothing.
    quiet: bool,
}

/// What the tooltips of a window share.
#[derive(Clone, Debug, Default)]
struct Shared {
    group: TooltipGroup,
    blurred: bool,
    /// When the open one was last run.
    seen: u64,
    /// The triggers under the pointer, and when: of nested ones only the innermost counts.
    under: Vec<(u64, Rect, u64)>,
}

/// A tooltip for one trigger. See the module docs.
pub struct Tooltip {
    text: String,
    placement: Placement,
    gap: f32,
    config: TooltipConfig,
    disabled: bool,
    on_disabled: bool,
}

impl Tooltip {
    /// What it says, for a look that shows it.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// A tooltip saying `text` (its accessible text; draw what you like).
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), placement: Placement::TOP, gap: 6.0, config: TooltipConfig::default(), disabled: false, on_disabled: false }
    }

    /// Where it sits against the trigger (default: above, centered; it flips to stay on
    /// screen).
    pub fn placement(mut self, placement: Placement, gap: f32) -> Self {
        self.placement = placement;
        self.gap = gap;
        self
    }

    /// Hover delay and group timeout, in seconds.
    pub fn config(mut self, config: TooltipConfig) -> Self {
        self.config = config;
        self
    }

    /// Don't show it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Show it for a disabled trigger too, to say why it is disabled (default: no; Ariakit's
    /// accessible disabled anchors). A disabled trigger can't take focus, so the text is then its
    /// description for screen readers at all times, not only while shown.
    pub fn on_disabled(mut self, on: bool) -> Self {
        self.on_disabled = on;
        self
    }

    /// Show it in the plain look ([`crate::plain::tooltip`]), for `trigger`, every frame.
    pub fn ui(self, trigger: &Response) -> TooltipOutput {
        let text = self.text.clone();
        self.show(&trigger.ctx, trigger, |ui, _| _ = crate::plain::tooltip(ui, &text))
    }

    /// Run it for `trigger` (every frame, after the trigger), drawing it with `paint`.
    pub fn show(self, ctx: &Context, trigger: &Response, paint: impl FnOnce(&mut Ui, &TooltipState)) -> TooltipOutput {
        let Self { text, placement, gap, config, disabled, on_disabled } = self;
        let id = trigger.id.with("bisque::tooltip");
        let group_id = Id::NULL.with("bisque::tooltip-group");
        let key = id.value();
        let mut mem: Mem = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let Shared { mut group, mut blurred, seen: mut group_seen, mut under } = ctx.data(|d| d.get_temp(group_id)).unwrap_or_default();
        let frame_nr = ctx.cumulative_frame_nr();
        // The open one's trigger is gone: nothing is open, and nothing just was.
        if group.open().is_some() && group_seen + 1 < frame_nr {
            group = TooltipGroup::default();
        }

        // Another tooltip opened: this one closes.
        if mem.machine.is_open() && group.open() != Some(key) {
            mem.machine.close();
            // The pointer isn't on it any more, or it would open again at once, in turns with the other.
            mem.rect = None;
        }

        let (now, pointer, touch, window_focused) = ctx.input(|i| {
            // Window focus from the events too: not every integration updates `focused`.
            for e in &i.events {
                if let egui::Event::WindowFocused(f) = e {
                    blurred = !*f;
                }
            }
            (i.time, i.pointer.latest_pos(), i.any_touches(), i.focused && !blurred)
        });
        let off = disabled || !trigger.interact_rect.is_positive() || !(trigger.enabled() || on_disabled) || text.trim().is_empty();
        under.retain(|u| u.0 != key && u.2 + 1 >= frame_nr);
        let on_trigger = trigger.contains_pointer();
        let nested = on_trigger && under.iter().any(|u| trigger.interact_rect.contains_rect(u.1) && trigger.interact_rect != u.1);
        if on_trigger && !off {
            under.push((key, trigger.interact_rect, frame_nr));
        }
        let hovered = !touch
            && !nested
            && pointer.is_some_and(|p| {
                trigger.contains_pointer() || mem.rect.is_some_and(|r| r.contains(p) || bridge(trigger.interact_rect, r, mem.side).contains(p))
            });
        let at = crate::AtActions::read(ctx, trigger.id);
        let pressed = (trigger.contains_pointer() && ctx.input(|i| i.pointer.any_pressed()))
            || (trigger.has_focus() && ctx.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Space)))
            || at.click;
        let escape = mem.machine.is_open() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        let focused = trigger.has_focus();
        mem.quiet = focused && (mem.quiet || !crate::modality::focus_visible(ctx));
        let frame = TooltipFrame {
            now,
            hovered,
            focus_visible: focused && !mem.quiet,
            pressed,
            escape,
            // (Also when its trigger is scrolled out of view.)
            disabled: off,
            window_focused,
            warm: group.is_warm(now, &config),
        };
        let change = mem.machine.update(&config, &frame);
        match change {
            Some(TooltipChange::Opened) => {
                group.opened(key);
            }
            Some(TooltipChange::Closed) => group.closed(key, now),
            None => {}
        }
        if let Some(deadline) = mem.machine.deadline(&config) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((deadline - now).max(0.0)));
        }
        if change.is_some() {
            ctx.request_repaint();
        }

        let open = mem.machine.is_open();
        let mut out = TooltipOutput { open, change, rect: None };
        if open {
            let size = mem.rect.map_or(Vec2::ZERO, |r| r.size());
            let mut cfg = Config::popup(placement, crate::position::boundary(ctx), gap);
            cfg.rtl = crate::locale::locale(ctx).is_rtl();
            let placed = crate::position::place(trigger.rect, size, &cfg);
            let mut pos: Pos2 = crate::position::from_core(placed.rect()).min;
            // No side has room for it: over its trigger rather than cut off. Clicks go through it.
            let window = ctx.content_rect();
            pos = pos.min(window.max - size).max(window.min);
            let state = TooltipState { side: placed.placement.side, anchor: trigger.rect };
            let mut node = None;
            let shown = Area::new(id).order(Order::Tooltip).fixed_pos(pos).constrain(false).interactable(false).show(ctx, |ui| {
                let mut builder = UiBuilder::new().accessibility_role(Role::Tooltip).accessibility_label(text.clone());
                builder.sizing_pass = crate::overlay::wrap_in_window(ui, id, true).then_some(true);
                ui.scope_builder(builder, |ui| {
                    if ui.is_visible() {
                        node = Some(ui.unique_id());
                    }
                    paint(ui, &state);
                    let rect = ui.min_rect();
                    crate::a11y(ui.ctx(), ui.unique_id(), |n| n.set_bounds(crate::bounds(rect)));
                });
            });
            // Placed for another size (its first frame): place it again before it is seen, as overlays are.
            if node.is_some() && ctx.current_pass_index() == 0 && (shown.response.rect.size() - size).abs().max_elem() > 0.01 {
                ctx.request_discard("a tooltip has another size than it was placed with");
            }
            mem.rect = Some(shown.response.rect);
            crate::overlay::follow_content(ctx, id, shown.response.rect.height());
            mem.side = Some(state.side);
            out.rect = mem.rect;
            if let Some(node) = node {
                // The relation, and the text itself: screen readers read the description property
                // (UIA FullDescription), which AccessKit doesn't compute from the relation.
                crate::a11y(ctx, trigger.id, |n| n.push_described_by(node.accesskit_id()));
                describe(ctx, trigger.id, &text);
            }
        } else {
            mem.rect = None;
            if on_disabled && !off && !trigger.enabled() {
                describe(ctx, trigger.id, &text);
            }
        }
        ctx.data_mut(|d| {
            d.insert_temp(id, mem);
            if group.open() == Some(key) {
                group_seen = frame_nr;
            }
            d.insert_temp(group_id, Shared { group, blurred, seen: group_seen, under });
        });
        out
    }
}

/// Add `text` to the description of `trigger`.
fn describe(ctx: &Context, trigger: Id, text: &str) {
    crate::a11y(ctx, trigger, |n| {
        let text = match n.description() {
            Some(d) if !d.is_empty() => format!("{d} {text}"),
            _ => text.to_owned(),
        };
        n.set_description(text);
    });
}

/// The strip between the trigger and the tooltip, so the pointer can cross the gap.
fn bridge(trigger: Rect, tip: Rect, side: Option<Side>) -> Rect {
    let span = |a0: f32, a1: f32, b0: f32, b1: f32| {
        let (lo, hi) = (a0.max(b0), a1.min(b1));
        if lo < hi {
            (lo, hi)
        } else {
            (b0, b1)
        }
    };
    match side {
        Some(Side::Top) => {
            let (x0, x1) = span(trigger.min.x, trigger.max.x, tip.min.x, tip.max.x);
            Rect::from_x_y_ranges(x0..=x1, tip.max.y..=trigger.min.y)
        }
        Some(Side::Bottom) => {
            let (x0, x1) = span(trigger.min.x, trigger.max.x, tip.min.x, tip.max.x);
            Rect::from_x_y_ranges(x0..=x1, trigger.max.y..=tip.min.y)
        }
        Some(Side::Left) => {
            let (y0, y1) = span(trigger.min.y, trigger.max.y, tip.min.y, tip.max.y);
            Rect::from_x_y_ranges(tip.max.x..=trigger.min.x, y0..=y1)
        }
        Some(Side::Right) => {
            let (y0, y1) = span(trigger.min.y, trigger.max.y, tip.min.y, tip.max.y);
            Rect::from_x_y_ranges(trigger.max.x..=tip.min.x, y0..=y1)
        }
        None => Rect::NOTHING,
    }
}
