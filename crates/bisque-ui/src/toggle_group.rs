//! Toggle group: toggle buttons that belong together, one or several of them on (React Aria
//! `ToggleButtonGroup`, Radix and Base UI ToggleGroup).
//!
//! - One Tab stop. Tab enters on the pressed one ([`ToggleGroup::one`]), else on the one focused
//!   last, else on the first pressed one, else on the first.
//! - Arrows along the orientation only move (nothing is pressed by that, unlike in a
//!   [`crate::RadioGroup`]), Home and End go to the ends, disabled ones are skipped.
//! - Enter, Space, a click and a screen reader press one. With one on at a time the other goes
//!   off; pressing the one that is on turns it off, unless one must be on
//!   ([`ToggleGroup::keep_one`]).
//! - Inside a [`crate::Toolbar`] each is an item of the toolbar.
//! - A `group` of buttons with `aria-pressed` (Base UI). Where one must always be on, a
//!   [`crate::RadioGroup`] says more to a screen reader.

use bisque_core::navigation::Wrap;
use bisque_core::roving::{Orientation, Roving};
use bisque_core::{Item, PointerType};
use egui::{accesskit, Response, Sense, Ui, UiBuilder};

use crate::toggle::{Kind, Toggle, ToggleState};

enum On<'a, K> {
    One(&'a mut Option<K>),
    Many(&'a mut Vec<K>),
}

/// What [`ToggleGroup::show`] returns.
pub struct ToggleGroupOutput<K> {
    /// The group's response.
    pub response: Response,
    /// This one was turned on or off this frame, and how.
    pub changed: Option<(K, PointerType)>,
    /// Each button's response, in order.
    pub toggles: Vec<Response>,
}

/// Toggle buttons under one name.
pub struct ToggleGroup<'a, K> {
    label: String,
    items: &'a [Item<K>],
    on: On<'a, K>,
    keep_one: bool,
    disabled: bool,
    orientation: Orientation,
    wrap: bool,
    description: String,
}

impl<'a, K: Clone + PartialEq + std::hash::Hash + std::fmt::Debug> ToggleGroup<'a, K> {
    /// What is in it, for a look that measures it.
    pub fn items(&self) -> &[Item<K>] {
        self.items
    }
    /// Should they be in a row, for a look that lays them out?
    pub fn is_horizontal(&self) -> bool {
        self.orientation == Orientation::Horizontal
    }

    /// A group named `label` in which at most one of `items` is on.
    pub fn one(label: impl Into<String>, items: &'a [Item<K>], on: &'a mut Option<K>) -> Self {
        Self::with(label.into(), items, On::One(on))
    }

    /// A group named `label` in which any of `items` may be on, in the order they were pressed.
    pub fn several(label: impl Into<String>, items: &'a [Item<K>], on: &'a mut Vec<K>) -> Self {
        Self::with(label.into(), items, On::Many(on))
    }

    fn with(label: String, items: &'a [Item<K>], on: On<'a, K>) -> Self {
        Self { label, items, on, keep_one: false, disabled: false, orientation: Orientation::Horizontal, wrap: true, description: String::new() }
    }

    /// The last one that is on can't be turned off (React Aria `disallowEmptySelection`).
    pub fn keep_one(mut self, keep_one: bool) -> Self {
        self.keep_one = keep_one;
        self
    }

    /// Disable the whole group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Which arrows move. Lay the buttons out to match.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Go round at the ends (default on).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// More about the group for screen readers.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = text.into();
        self
    }

    /// Show it in the plain look ([`crate::plain::toggle`]), in a row or one below the other as its orientation says, or
    /// if a row has no room.
    pub fn ui(mut self, ui: &mut Ui) -> ToggleGroupOutput<K> {
        if !crate::plain::buttons_fit(ui, self.items.iter().map(|it| it.label.as_str())) {
            // The arrow keys too.
            self.orientation = Orientation::Vertical;
        }
        let row = self.orientation == Orientation::Horizontal;
        let show = |ui: &mut Ui| {
            self.show(ui, |ui, item, state| {
                crate::plain::toggle(ui, state, item.label.as_str());
            })
        };
        if row {
            ui.horizontal(show).inner
        } else {
            ui.vertical(show).inner
        }
    }

    /// Lay out every button with `content`, in order, in the current layout (wrap the call in
    /// `ui.horizontal` for a row).
    pub fn show(self, ui: &mut Ui, mut content: impl FnMut(&mut Ui, &Item<K>, &ToggleState)) -> ToggleGroupOutput<K> {
        let ToggleGroup { label, items, mut on, keep_one, disabled, orientation, wrap, description } = self;
        let ctx = ui.ctx().clone();
        let disabled = disabled || !ui.is_enabled();
        let id = crate::control::stable_id(ui, ("bisque::toggle-group", &label));
        let mut changed = None;
        let mut toggles = Vec::with_capacity(items.len());
        let inner = ui.scope_builder(UiBuilder::new().scope_id(id).sense(Sense::hover()), |ui| {
            // The group's node first: AccessKit parents the buttons to it only if it exists.
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::Group);
                n.set_label(label.as_str());
                if !description.is_empty() {
                    n.set_description(description.as_str());
                }
                if disabled {
                    n.set_disabled();
                }
            });
            let toggle_id = |k: &K| id.with(("toggle", k));
            let pressed: Vec<bool> = items.iter().map(|it| on.has(&it.key)).collect();
            let first_on = items.iter().zip(&pressed).find(|(it, on)| **on && !it.disabled).map(|(it, _)| toggle_id(&it.key));
            // In a toolbar the buttons are the toolbar's.
            let own = !crate::rove::inside(&ctx);
            let last_key = id.with("bisque::toggle-group-last");
            let before = if own { crate::rove::previous(&ctx, id) } else { Vec::new() };
            if own {
                let last: Option<egui::Id> = ctx.data(|d| d.get_temp(last_key));
                let first = if matches!(on, On::One(_)) { first_on.or(last) } else { last.or(first_on) };
                crate::rove::push(&ctx, id, orientation, |prev| {
                    [first, first_on].into_iter().flatten().find_map(|t| prev.iter().position(|e| e.focus == t && !e.disabled))
                });
                if let Some(t) = first {
                    crate::rove::prefer(&ctx, t);
                }
            }
            for (item, was_on) in items.iter().zip(pressed) {
                let mut now_on = was_on;
                let mut toggle = Toggle::new(&mut now_on, item.label.as_str(), Kind::Button);
                toggle.id = Some(toggle_id(&item.key));
                toggle.disabled = disabled || item.disabled;
                let out = toggle.show(ui, |ui, s| content(ui, item, s));
                if let Some(how) = out.toggled {
                    if on.set(&item.key, now_on, keep_one) {
                        changed = Some((item.key.clone(), how));
                    }
                    // The others, and one that must stay on, are drawn as they were.
                    ctx.request_repaint();
                }
                toggles.push(out.response);
            }
            if own {
                let entries = crate::rove::pop(&ctx);
                let rover = Roving { orientation, wrap: if wrap { Wrap::Wrap } else { Wrap::Stop }, direction: crate::locale(&ctx).dir() };
                crate::rove::leave_heirs(&ctx, &before, &entries);
                let to = crate::rove::heir(&ctx, &before, &entries).or_else(|| crate::rove::navigate(&ctx, &entries, rover));
                if let Some(t) = to {
                    ctx.memory_mut(|m| m.request_focus(entries[t].focus));
                }
                if let Some(t) = to.or_else(|| crate::rove::focused_in(&ctx, &entries)) {
                    ctx.data_mut(|d| d.insert_temp(last_key, entries[t].focus));
                }
            }
        });
        let mut response = inner.response;
        if changed.is_some() {
            response.mark_changed();
        }
        let rect = response.rect;
        crate::a11y(&ctx, id, |n| n.set_bounds(crate::bounds(rect)));
        ToggleGroupOutput { response, changed, toggles }
    }
}

impl<K: Clone + PartialEq> On<'_, K> {
    fn has(&self, key: &K) -> bool {
        match self {
            On::One(v) => v.as_ref() == Some(key),
            On::Many(v) => v.contains(key),
        }
    }

    /// Turn `key` on or off. Says whether that changed anything.
    fn set(&mut self, key: &K, on: bool, keep_one: bool) -> bool {
        match self {
            On::One(v) if on => **v = Some(key.clone()),
            On::One(v) if !keep_one => **v = None,
            On::Many(v) if on => v.push(key.clone()),
            On::Many(v) if !keep_one || v.iter().any(|k| k != key) => v.retain(|k| k != key),
            _ => return false,
        }
        true
    }
}
