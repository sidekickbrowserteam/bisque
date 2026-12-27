//! HoverCard: a card with more about a link or a name, shown while the pointer rests on it
//! (Radix HoverCard, Base UI PreviewCard, Ariakit Hovercard). For more than a sentence, or for
//! something to press; a short description is a [`crate::Tooltip`].
//!
//! - **Pointer:** opens after 600 ms, closes 300 ms after the pointer left trigger and card. The
//!   way to the card is safe (hoverable, WCAG 1.4.13), also across other triggers. Touch never
//!   opens it, so nothing in it may be reachable only here.
//! - **Keyboard:** focus opens it after the same delay (Base UI) and doesn't move. Tab goes into
//!   the card (Ariakit), past its end to what follows the trigger, Shift+Tab back to the trigger.
//!   It stays while the focus is inside.
//! - **Closing:** Escape and a press outside. It stays closed until the pointer and the focus
//!   have left. A press on the trigger does what the trigger does and leaves the card open.
//! - Of the triggers in one layer one card is open at a time; going on to the next one opens its
//!   card at once. A card in a card keeps the outer one open.

use bisque_core::focus_scope::FocusScopeConfig;
use bisque_core::geometry::Side;
use bisque_core::hover::HoverConfig;
use bisque_core::layer::LayerConfig;
use bisque_core::position::Placement;
use egui::{accesskit, Context, Id, LayerId, Rect, Response, Ui};

use crate::host::layer_of;
use crate::{Hover, Overlay, OverlayState};

/// What [`HoverCard::show`] returns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HoverCardOutput<R> {
    /// Open now.
    pub open: bool,
    /// It opened this frame.
    pub opened: bool,
    /// It closed this frame.
    pub closed: bool,
    /// Its rectangle, while shown.
    pub rect: Option<Rect>,
    /// What the content returned, if it was shown.
    pub inner: Option<R>,
}

#[derive(Clone, Copy, Debug, Default)]
struct Mem {
    open: bool,
    /// Open because of the focus on the trigger.
    by_focus: bool,
    /// When the focus on the trigger opens it.
    focus_at: Option<f64>,
    was_focused: bool,
    /// The focus came with a click: it opens nothing, also when a key makes it visible.
    quiet: bool,
    /// The focus was in the card last: coming back to the trigger opens nothing.
    from_card: bool,
    /// Text in it was pressed: it stays while the pointer is there. By a finger?
    pressed: Option<bool>,
    /// When the pointer has been away from there for long enough.
    leaves_at: Option<f64>,
    rect: Option<Rect>,
    side: Option<Side>,
    /// When it was last run: a trigger that wasn't there for a frame starts anew.
    seen: u64,
}

/// The open card among the triggers of one layer.
#[derive(Clone, Copy, Debug)]
struct Current {
    id: Id,
    seen: u64,
    /// The pointer is on its way to it: other triggers it crosses don't count.
    traversing: bool,
}

fn current(ctx: &Context, layer: LayerId) -> Option<Current> {
    let frame = ctx.cumulative_frame_nr();
    ctx.data(|d| d.get_temp::<Current>(group(layer))).filter(|c| c.seen + 1 >= frame)
}

fn group(layer: LayerId) -> Id {
    Id::unique(("bisque::hover-card-group", layer))
}

/// A hover card for one trigger. See the module docs.
pub struct HoverCard {
    label: String,
    placement: Placement,
    gap: f32,
    config: HoverConfig,
    disabled: bool,
    animation: f32,
}

impl HoverCard {
    /// A card called `label` (its accessible name).
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), placement: Placement::BOTTOM, gap: 6.0, config: HoverConfig::HOVER_CARD, disabled: false, animation: 0.0 }
    }

    /// Where it sits against the trigger (default: below, centered; it flips to stay on screen).
    pub fn placement(mut self, placement: Placement, gap: f32) -> Self {
        self.placement = placement;
        self.gap = gap;
        self
    }

    /// Its delays. Touch never opens it, whatever this says.
    pub fn config(mut self, config: HoverConfig) -> Self {
        self.config = HoverConfig { mouse_only: true, ..config };
        self
    }

    /// Don't show it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Animate in and out over this many seconds (see [`OverlayState::presence`]).
    pub fn animation(mut self, seconds: f32) -> Self {
        self.animation = seconds;
        self
    }

    /// Show it in the plain look ([`crate::plain::card`]), for `trigger`, every frame.
    pub fn ui<R>(self, trigger: &Response, content: impl FnOnce(&mut Ui) -> R) -> HoverCardOutput<R> {
        self.show(&trigger.ctx, trigger, |ui, _| crate::plain::card(ui, content))
    }

    /// Run it for `trigger` (every frame, after the trigger).
    pub fn show<R>(self, ctx: &Context, trigger: &Response, content: impl FnOnce(&mut Ui, &OverlayState) -> R) -> HoverCardOutput<R> {
        let Self { label, placement, gap, config, disabled, animation } = self;
        let id = trigger.id.with("bisque::hover-card");
        let hover = Hover::new(id, config);
        let frame = ctx.cumulative_frame_nr();
        let mut m: Mem = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        if m.seen + 1 < frame {
            m = Mem::default();
            hover.set_open(ctx, false);
        }
        m.seen = frame;
        let was_open = m.open;
        let now = ctx.input(|i| i.time);
        let layer = Overlay::layer_of_popover(id);

        let other = current(ctx, trigger.layer_id).filter(|c| c.id != id);
        if m.open && other.is_some() {
            // Another one opened: this one closes, and doesn't come back by itself.
            m = Mem { open: false, by_focus: false, focus_at: None, ..m };
            hover.set_open(ctx, false);
        }

        let focused = ctx.memory(|mem| mem.focused());
        let on_trigger = focused == Some(trigger.id);
        let in_card = focused.and_then(|f| layer_of(ctx, f)).is_some_and(|l| l == layer);
        let inside = m.open && in_card;
        // (A finger may come down a frame before the press it makes: the card is still there for that one.)
        let finger = m.by_focus && ctx.input(|i| i.any_touches());
        m.quiet = on_trigger && !finger && (m.quiet || !crate::modality::focus_visible(ctx));
        let focus = on_trigger && !m.quiet;
        let window = ctx.input(|i| i.focused);
        let mut traversing = false;
        // It is to open, but another one is: that one closes first, so that two never show.
        let mut waits = false;
        if disabled || !trigger.enabled() || !window && !m.open {
            m.focus_at = None;
            if m.open {
                hover.set_open(ctx, false);
            }
            (m.open, m.by_focus) = (false, false);
        } else {
            // One of its own cards is open, or was in the last frame.
            let child = m.open && current(ctx, layer).is_some();
            let config = if other.is_some() { HoverConfig { open_delay: 0.0, rest: 0.0, ..config } } else { config };
            let h = if other.is_some_and(|c| c.traversing) {
                crate::HoverOutput::default()
            } else {
                Hover::new(id, config).update(ctx, trigger, m.rect.filter(|_| m.open).map(|r| (r, layer)), m.side.unwrap_or(Side::Bottom), child)
            };
            traversing = h.traversing;
            if focus && !m.was_focused && !m.from_card {
                m.focus_at = Some(now + config.open_delay);
            }
            if !focus {
                m.focus_at = None;
                m.by_focus = false;
            }
            if let Some(at) = m.focus_at {
                if now >= at - 1e-9 {
                    m.focus_at = None;
                    m.by_focus = true;
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_secs_f64(at - now));
                }
            }
            // A drag that started in the card (a resize grip) may leave it.
            let held = was_open && ctx.input(|i| i.pointer.any_down() && i.pointer.press_origin().is_some_and(|p| m.rect.is_some_and(|r| r.contains(p))));
            // A press on text in it leaves the focus nowhere, and it may have been open for the focus.
            let (at, press, touch) = ctx.input(|i| (i.pointer.latest_pos(), i.pointer.any_pressed(), i.any_touches()));
            let over = was_open && at.is_some_and(|p| m.rect.is_some_and(|r| r.contains(p)) && ctx.layer_id_at(p) == Some(layer));
            if over && press {
                m.pressed = Some(touch);
            }
            if over || trigger.contains_pointer() || m.pressed == Some(true) && at.is_none() {
                m.leaves_at = None;
            } else if m.pressed.is_some() {
                let at = *m.leaves_at.get_or_insert(now + config.close_delay);
                if now >= at {
                    (m.pressed, m.leaves_at) = (None, None);
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_secs_f64(at - now));
                }
            }
            m.open = h.open || m.by_focus || inside || child || held || m.pressed.is_some();
            waits = m.open && !was_open && other.is_some();
            m.open &= !waits;
        }
        if !m.open {
            (m.pressed, m.leaves_at) = (None, None);
        }
        m.was_focused = focus;
        if in_card {
            m.from_card = true;
        } else if focused.is_some() {
            m.from_card = false;
        }

        let mut overlay_open = m.open;
        let overlay = Overlay::popover(id, &mut overlay_open)
            .scrolls(true)
            .label(label)
            .layer(LayerConfig { focus_outside: false, ..LayerConfig::POPUP })
            .focus(FocusScopeConfig { auto_focus: false, ..FocusScopeConfig::POPUP })
            .back_to_trigger(true)
            .tab_into(true)
            // It took no focus, so it gives none back, unless the user went into it.
            .keeps_focus(!in_card)
            .trigger(trigger)
            .anchor(trigger.rect, placement, gap)
            .animation(animation);
        let mut side = None;
        let out = overlay.show(ctx, |ui, state| {
            side = state.side;
            content(ui, state)
        });
        if m.open && !overlay_open {
            // Escape, a press outside, or the trigger was scrolled away.
            hover.set_open(ctx, false);
            (m.open, m.by_focus, m.focus_at) = (false, false, None);
            (m.pressed, m.leaves_at) = (None, None);
        }
        m.rect = out.rect;
        m.side = side.or(m.side);
        let controls = out.node_id.filter(|_| m.open);
        if !disabled {
            crate::a11y(ctx, trigger.id, |n| {
                n.set_has_popup(accesskit::HasPopup::Dialog);
                if let Some(c) = controls {
                    n.push_controlled(c.accesskit_id());
                }
            });
        }
        if m.open != was_open || waits {
            ctx.request_repaint();
        }
        ctx.data_mut(|d| {
            if m.open || waits {
                d.insert_temp(group(trigger.layer_id), Current { id, seen: frame, traversing });
            } else if d.get_temp::<Current>(group(trigger.layer_id)).is_some_and(|c| c.id == id) {
                d.remove::<Current>(group(trigger.layer_id));
            }
            d.insert_temp(id, m);
        });
        HoverCardOutput { open: m.open, opened: m.open && !was_open, closed: was_open && !m.open, rect: out.rect, inner: out.inner }
    }
}
