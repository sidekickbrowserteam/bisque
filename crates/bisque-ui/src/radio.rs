//! Radio group: one choice out of several (APG radio group; React Aria `useRadioGroup`, Radix
//! and Base UI RadioGroup).
//!
//! - One Tab stop for the group (roving): the focused radio, else the checked one, else the
//!   first enabled one. Shift+Tab lands there too (APG, Radix, Base UI; React Aria goes to
//!   the last radio when none is checked).
//! - Arrows (both axes, whatever the orientation) move **and check**, wrap, skip disabled
//!   radios; Left/Right swap in right-to-left layouts. With Ctrl, Alt or Cmd held they do
//!   nothing; Shift+arrow still moves (Base UI).
//! - Space checks the focused radio (on release); Enter doesn't (left for forms).
//! - A click or a screen reader's activation checks and focuses; checking never unchecks.
//! - Read-only: focus moves, nothing changes. Disabled group: no Tab stop at all.

use bisque_core::press::PressConfig;
use bisque_core::radio::{self, RadioKey};
pub use bisque_core::roving::Orientation;
use bisque_core::{locale::Arrow, Item, PointerType};
use egui::{accesskit, Event, Key, Response, Ui, UiBuilder};

use crate::control::{self, ControlState};

/// What one radio looks like right now, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RadioState {
    /// It is the chosen one.
    pub checked: bool,
    /// Hover, press, focus, disabled.
    pub control: ControlState,
    /// The group is read-only.
    pub read_only: bool,
    /// The group is marked invalid.
    pub invalid: bool,
}

/// What [`RadioGroup::show`] returns.
pub struct RadioGroupOutput<K> {
    /// The group's response.
    pub response: Response,
    /// The value changed this frame to this key, and how.
    pub changed: Option<(K, PointerType)>,
    /// Each radio's response, in order.
    pub radios: Vec<Response>,
}

/// A headless radio group bound to an `Option<K>`.
pub struct RadioGroup<'a, K> {
    label: String,
    items: &'a [Item<K>],
    value: &'a mut Option<K>,
    disabled: bool,
    read_only: bool,
    required: bool,
    invalid: bool,
    description: String,
    describe: Option<&'a dyn Fn(&K) -> String>,
    orientation: Orientation,
}

impl<'a, K: Clone + PartialEq + std::hash::Hash + std::fmt::Debug> RadioGroup<'a, K> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// Its description, for a look that shows it.
    pub fn about(&self) -> &str {
        &self.description
    }

    /// Is it marked as wrong, for a look that shows it?
    pub fn is_invalid(&self) -> bool {
        self.invalid
    }

    /// Should they be in a row, for a look that lays them out?
    pub fn is_horizontal(&self) -> bool {
        self.orientation == Orientation::Horizontal
    }

    /// What can be chosen, for a look that measures it.
    pub fn items(&self) -> &[Item<K>] {
        self.items
    }

    /// A group named `label` choosing among `items`, reading and writing `value`.
    pub fn new(label: impl Into<String>, items: &'a [Item<K>], value: &'a mut Option<K>) -> Self {
        Self {
            label: label.into(),
            items,
            value,
            disabled: false,
            read_only: false,
            required: false,
            invalid: false,
            description: String::new(),
            describe: None,
            orientation: Orientation::Vertical,
        }
    }
    /// Disable the whole group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Focusable and announced, but the value never changes.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }
    /// A choice is required (announced; validation is yours).
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
    /// The current value is invalid (announced). Say what is wrong in the description.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
    /// Help or an error text for screen readers. Show it near the group yourself.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = text.into();
        self
    }
    /// What screen readers say about a radio after its name (a price, why it is disabled); empty
    /// for nothing.
    pub fn describe(mut self, text: &'a dyn Fn(&K) -> String) -> Self {
        self.describe = Some(text);
        self
    }
    /// How the radios are laid out (announced only; default vertical, as in React Aria).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Show it in the plain look: its name above it, its description below, and each item with its label beside it
    /// ([`crate::plain::radio`]).
    pub fn ui(self, ui: &mut Ui) -> RadioGroupOutput<K> {
        let (label, says, invalid, orientation) = (self.label.clone(), self.description.clone(), self.invalid, self.orientation);
        const SPACE: f32 = 16.0;
        let width = ui.available_width();
        // One below the other where a row has no room: the arrow keys go both ways in any case.
        let row = orientation == Orientation::Horizontal && crate::plain::radios_fit(ui, self.items.iter().map(|it| it.label.as_str()), SPACE);
        crate::plain::labelled(ui, &label, &says, invalid, width, |ui| {
            let show = |ui: &mut Ui| {
                self.show(ui, |ui, item, state| {
                    crate::plain::radio(ui, state, item.label.as_str());
                })
            };
            if row {
                ui.spacing_mut().item_spacing.x = SPACE;
                ui.horizontal(show).inner
            } else {
                show(ui)
            }
        })
    }

    /// Lay out every radio with `content`, in order, in the current layout (wrap the call in
    /// `ui.horizontal` for a row).
    pub fn show(self, ui: &mut Ui, mut content: impl FnMut(&mut Ui, &Item<K>, &RadioState)) -> RadioGroupOutput<K> {
        let RadioGroup { label, items, value, disabled, read_only, required, invalid, description, describe, orientation } = self;
        let group_disabled = disabled || !ui.is_enabled();
        let ctx = ui.ctx().clone();
        let direction = crate::locale(&ctx).dir();
        let is_disabled = |i: usize| group_disabled || items[i].disabled;
        let mut changed = None;
        let mut radios = Vec::with_capacity(items.len());

        // By name, not by place: what appears above must not take the focus from a radio.
        let id = control::stable_id(ui, ("bisque::radiogroup", &label));
        let inner = ui.scope_builder(UiBuilder::new().scope_id(id).sense(egui::Sense::hover()), |ui| {
            // The group's node first: AccessKit parents the radios to it only if it exists.
            let group_id = ui.response().id;
            crate::a11y(&ctx, group_id, |n| {
                n.set_role(accesskit::Role::RadioGroup);
                n.set_label(label.as_str());
                n.set_size_of_set(items.len());
                n.set_orientation(match orientation {
                    Orientation::Vertical => accesskit::Orientation::Vertical,
                    Orientation::Horizontal => accesskit::Orientation::Horizontal,
                });
                if group_disabled {
                    n.set_disabled();
                }
                if read_only {
                    n.set_read_only();
                }
                if required {
                    n.set_required();
                }
                if invalid {
                    n.set_invalid(accesskit::Invalid::True);
                }
                if !description.is_empty() {
                    n.set_description(description.as_str());
                }
            });
            let radio_id = |k: &K| group_id.with(("radio", k));
            let focused = ctx.memory(|m| m.focused()).and_then(|f| items.iter().position(|it| radio_id(&it.key) == f));
            let checked = value.as_ref().and_then(|v| items.iter().position(|it| &it.key == v));
            // Inside a toolbar the group is one item: no radio is a Tab stop unless the group is.
            let slot = crate::rove::begin_item(&ctx, group_disabled);
            let own_stop = radio::tab_stop(items.len(), checked, focused, is_disabled);
            let stop = if slot.is_some_and(|s| !s.stop) { None } else { own_stop };
            crate::rove::suspend(&ctx);

            let entries = items.iter().map(|it| radio_id(&it.key)).enumerate();
            let entries = entries.map(|(i, id)| crate::rove::Entry { focus: id, ids: vec![id], disabled: is_disabled(i) }).collect();
            let mut focus_to: Option<usize> = None;
            let mut check: Option<(usize, PointerType)> = None;
            for (i, item) in items.iter().enumerate() {
                let id = radio_id(&item.key);
                let is_checked = checked == Some(i);
                let shown = control::show_with_id(
                    ui,
                    id,
                    is_disabled(i),
                    stop == Some(i),
                    PressConfig::TOGGLE,
                    |c, _| RadioState { checked: is_checked, control: c, read_only, invalid },
                    |ui, s| content(ui, item, s),
                );
                let response = shown.response;
                if let Some(how) = shown.activated {
                    focus_to = Some(i);
                    if !read_only {
                        check = Some((i, how));
                    }
                }
                // A screen reader may focus any radio: the control core handles it (modal-aware).
                let enabled = !is_disabled(i);
                let name = item.label.clone();
                let about = describe.map(|d| d(&item.key)).filter(|t| !t.is_empty());
                crate::a11y(&ctx, id, |n| {
                    n.set_role(accesskit::Role::RadioButton);
                    n.set_label(name);
                    n.set_toggled(if is_checked { accesskit::Toggled::True } else { accesskit::Toggled::False });
                    n.set_position_in_set(i);
                    if let Some(about) = about {
                        n.set_description(about);
                    }
                    if !enabled {
                        n.set_disabled();
                    }
                    n.add_action(accesskit::Action::Click);
                    n.add_action(accesskit::Action::Focus);
                });
                radios.push(response);
            }

            crate::rove::follow(&ctx, group_id, entries);
            crate::rove::resume(&ctx);
            if slot.is_some() {
                let ids = items.iter().map(|it| radio_id(&it.key)).collect::<Vec<_>>();
                let focus = own_stop.map_or(ids.first().copied().unwrap_or(group_id), |i| ids[i]);
                crate::rove::end_item(&ctx, crate::rove::Entry { focus, ids, disabled: own_stop.is_none() });
            }
            // In a toolbar the radios take the toolbar's other axis (APG toolbar example).
            let axis_ok = |a: Arrow| match slot.map(|s| s.orientation) {
                Some(bisque_core::roving::Orientation::Horizontal) => matches!(a, Arrow::Up | Arrow::Down),
                Some(bisque_core::roving::Orientation::Vertical) => matches!(a, Arrow::Left | Arrow::Right),
                None => true,
            };

            // Arrow keys, on the focused radio.
            if let Some(f) = focused.filter(|&f| !is_disabled(f)) {
                let keys: Vec<Arrow> = ctx.input(|inp| {
                    inp.events
                        .iter()
                        .filter_map(|e| match e {
                            Event::Key { key, pressed: true, modifiers, .. }
                                if !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd) =>
                            {
                                match key {
                                    Key::ArrowUp => Some(Arrow::Up),
                                    Key::ArrowDown => Some(Arrow::Down),
                                    Key::ArrowLeft => Some(Arrow::Left),
                                    Key::ArrowRight => Some(Arrow::Right),
                                    _ => None,
                                }
                            }
                            _ => None,
                        })
                        .collect()
                });
                let (mut at, mut now) = (f, checked);
                for arrow in keys.into_iter().filter(|a| axis_ok(*a)) {
                    let out = radio::on_key(items.len(), at, now, RadioKey::Arrow(arrow), direction, read_only, is_disabled);
                    if let Some(t) = out.focus {
                        at = t;
                        focus_to = Some(t);
                    }
                    if let Some(c) = out.check {
                        now = Some(c);
                        check = Some((c, PointerType::Keyboard));
                    }
                }
            }
            if let Some(t) = focus_to {
                ctx.memory_mut(|m| m.request_focus(radio_id(&items[t].key)));
            }
            if let Some((c, how)) = check {
                if checked != Some(c) {
                    *value = Some(items[c].key.clone());
                    changed = Some((items[c].key.clone(), how));
                }
            }
            group_id
        });
        let group_id = inner.inner;
        let mut response = inner.response;
        if changed.is_some() {
            response.mark_changed();
        }
        crate::a11y(&ctx, group_id, |n| n.set_bounds(crate::bounds(response.rect)));
        RadioGroupOutput { response, changed, radios }
    }
}
