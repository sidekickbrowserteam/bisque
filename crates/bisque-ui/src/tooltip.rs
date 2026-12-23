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
}

/// A tooltip for one trigger. See the module docs.
pub struct Tooltip {
    text: String,
    placement: Placement,
    gap: f32,
    config: TooltipConfig,
    disabled: bool,
}

impl Tooltip {
    /// A tooltip saying `text` (its accessible text; draw what you like).
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), placement: Placement::TOP, gap: 6.0, config: TooltipConfig::default(), disabled: false }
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

    /// Run it for `trigger` (every frame, after the trigger), drawing it with `paint`.
    pub fn show(self, ctx: &Context, trigger: &Response, paint: impl FnOnce(&mut Ui, &TooltipState)) -> TooltipOutput {
        let Self { text, placement, gap, config, disabled } = self;
        let id = trigger.id.with("bisque::tooltip");
        let group_id = Id::NULL.with("bisque::tooltip-group");
        let key = id.value();
        let mut mem: Mem = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let (mut group, mut blurred): (TooltipGroup, bool) = ctx.data(|d| d.get_temp(group_id)).unwrap_or_default();

        // Another tooltip opened: this one closes.
        if mem.machine.is_open() && group.open() != Some(key) {
            mem.machine.close();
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
        let hovered = !touch
            && pointer.is_some_and(|p| {
                trigger.contains_pointer() || mem.rect.is_some_and(|r| r.contains(p) || bridge(trigger.interact_rect, r, mem.side).contains(p))
            });
        let at = crate::AtActions::read(ctx, trigger.id);
        let pressed = (trigger.contains_pointer() && ctx.input(|i| i.pointer.any_pressed()))
            || (trigger.has_focus() && ctx.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Space)))
            || at.click;
        let escape = mem.machine.is_open() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        let frame = TooltipFrame {
            now,
            hovered,
            focus_visible: trigger.has_focus() && crate::modality::focus_visible(ctx),
            pressed,
            escape,
            // (Also when its trigger is scrolled out of view.)
            disabled: disabled || !trigger.interact_rect.is_positive() || !trigger.enabled() || text.trim().is_empty(),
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
            let pos: Pos2 = crate::position::from_core(placed.rect()).min;
            let state = TooltipState { side: placed.placement.side, anchor: trigger.rect };
            let mut node = None;
            let shown = Area::new(id).order(Order::Tooltip).fixed_pos(pos).constrain(false).interactable(false).show(ctx, |ui| {
                ui.scope_builder(UiBuilder::new().accessibility_role(Role::Tooltip).accessibility_label(text.clone()), |ui| {
                    if ui.is_visible() {
                        node = Some(ui.unique_id());
                    }
                    paint(ui, &state);
                    let rect = ui.min_rect();
                    crate::a11y(ui.ctx(), ui.unique_id(), |n| n.set_bounds(crate::bounds(rect)));
                });
            });
            mem.rect = Some(shown.response.rect);
            mem.side = Some(state.side);
            out.rect = mem.rect;
            if let Some(node) = node {
                // The relation, and the text itself: screen readers read the description property
                // (UIA FullDescription), which AccessKit doesn't compute from the relation.
                crate::a11y(ctx, trigger.id, |n| {
                    n.push_described_by(node.accesskit_id());
                    let text = match n.description() {
                        Some(d) if !d.is_empty() => format!("{d} {text}"),
                        _ => text.clone(),
                    };
                    n.set_description(text);
                });
            }
        } else {
            mem.rect = None;
        }
        ctx.data_mut(|d| {
            d.insert_temp(id, mem);
            d.insert_temp(group_id, (group, blurred));
        });
        out
    }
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
