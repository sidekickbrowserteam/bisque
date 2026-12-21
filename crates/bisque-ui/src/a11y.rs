//! Writing AccessKit semantics, and reading assistive-technology actions.
//!
//! [`A11y`] is a property builder for one node (modeled on Slint's accessible properties): set
//! what applies, then [`A11y::write`]. Nothing is written when AccessKit is off (egui builds the
//! tree only while an assistive technology is connected, or in tests).
//!
//! [`AtActions`] collects the actions an assistive technology asked of one node this frame
//! (click, focus, expand, set value, ...). Components treat them as first-class input: without
//! them TalkBack and VoiceOver users can't operate sliders or menus.

use egui::accesskit::{self, Action, ActionData, HasPopup, Live, Role, Toggled};
use egui::{Context, Id, Rect};

/// The accessibility properties of one node.
#[derive(Clone, Debug, Default)]
#[must_use = "call .write(ctx) to apply it"]
pub struct A11y {
    id: Option<Id>,
    role: Option<Role>,
    label: Option<String>,
    description: Option<String>,
    value: Option<String>,
    expanded: Option<bool>,
    selected: Option<bool>,
    toggled: Option<Toggled>,
    disabled: bool,
    hidden: bool,
    modal: bool,
    read_only: bool,
    required: bool,
    live: Option<Live>,
    language: Option<String>,
    direction: Option<bisque_core::locale::Direction>,
    has_popup: Option<HasPopup>,
    controls: Vec<Id>,
    labelled_by: Vec<Id>,
    described_by: Vec<Id>,
    active_descendant: Option<Option<Id>>,
    bounds: Option<Rect>,
    actions: Vec<Action>,
    position: Option<(usize, usize)>,
    numeric: Option<(f64, f64, f64, Option<f64>)>,
}

impl A11y {
    /// The node of widget `id`.
    pub fn new(id: Id) -> Self {
        Self { id: Some(id), ..Self::default() }
    }

    /// Its role.
    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }

    /// Its accessible name.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Extra description, read after the name.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// A text value (text fields, comboboxes).
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// `aria-expanded`.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// `aria-selected` (options, tabs; egui itself maps "selected" to "toggled").
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// `aria-checked` / `aria-pressed`.
    pub fn toggled(mut self, toggled: Toggled) -> Self {
        self.toggled = Some(toggled);
        self
    }

    /// `aria-disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Hidden from assistive technology (`aria-hidden`), e.g. a popup animating out.
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    /// `aria-modal`: content outside is inert.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// `aria-readonly`.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// `aria-required`.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// A live region (`aria-live`).
    pub fn live(mut self, live: Live) -> Self {
        self.live = Some(live);
        self
    }

    /// The language of its text (`lang`, BCP 47): screen readers pick the voice by it.
    pub fn language(mut self, tag: impl Into<String>) -> Self {
        self.language = Some(tag.into());
        self
    }

    /// The direction of its text (`dir`).
    pub fn text_direction(mut self, direction: bisque_core::locale::Direction) -> Self {
        self.direction = Some(direction);
        self
    }

    /// `aria-haspopup`.
    pub fn has_popup(mut self, popup: HasPopup) -> Self {
        self.has_popup = Some(popup);
        self
    }

    /// `aria-controls` (may be called more than once).
    pub fn controls(mut self, id: Id) -> Self {
        self.controls.push(id);
        self
    }

    /// `aria-labelledby`.
    pub fn labelled_by(mut self, id: Id) -> Self {
        self.labelled_by.push(id);
        self
    }

    /// `aria-describedby`.
    pub fn described_by(mut self, id: Id) -> Self {
        self.described_by.push(id);
        self
    }

    /// `aria-activedescendant`; `None` clears it.
    pub fn active_descendant(mut self, id: Option<Id>) -> Self {
        self.active_descendant = Some(id);
        self
    }

    /// Its bounds (for nodes that aren't egui widgets).
    pub fn bounds(mut self, rect: Rect) -> Self {
        self.bounds = Some(rect);
        self
    }

    /// An action it supports.
    pub fn action(mut self, action: Action) -> Self {
        if !self.actions.contains(&action) {
            self.actions.push(action);
        }
        self
    }

    /// `aria-posinset` / `aria-setsize`, 1-based position.
    pub fn position(mut self, position: usize, of: usize) -> Self {
        self.position = Some((position, of));
        self
    }

    /// A numeric value with its range and step (sliders, spin buttons).
    pub fn numeric(mut self, value: f64, min: f64, max: f64, step: Option<f64>) -> Self {
        self.numeric = Some((value, min, max, step));
        self
    }

    /// Write it. Properties not set are left as they are.
    pub fn write(self, ctx: &Context) {
        let Some(id) = self.id else { return };
        crate::a11y(ctx, id, |n| self.apply(n));
    }

    /// Apply to a node directly (inside an existing `accesskit_node_builder` call).
    pub fn apply(self, n: &mut accesskit::Node) {
        if let Some(role) = self.role {
            n.set_role(role);
        }
        if let Some(label) = self.label {
            n.set_label(label);
        }
        if let Some(text) = self.description {
            n.set_description(text);
        }
        if let Some(value) = self.value {
            n.set_value(value);
        }
        if let Some(expanded) = self.expanded {
            n.set_expanded(expanded);
        }
        if let Some(selected) = self.selected {
            n.set_selected(selected);
        }
        if let Some(toggled) = self.toggled {
            n.set_toggled(toggled);
        }
        if self.disabled {
            n.set_disabled();
        }
        if self.hidden {
            n.set_hidden();
        }
        if self.modal {
            n.set_modal();
        }
        if self.read_only {
            n.set_read_only();
        }
        if self.required {
            n.set_required();
        }
        if let Some(live) = self.live {
            n.set_live(live);
        }
        if let Some(language) = self.language {
            n.set_language(language);
        }
        match self.direction {
            Some(bisque_core::locale::Direction::Rtl) => n.set_text_direction(accesskit::TextDirection::RightToLeft),
            Some(bisque_core::locale::Direction::Ltr) => n.set_text_direction(accesskit::TextDirection::LeftToRight),
            None => {}
        }
        if let Some(popup) = self.has_popup {
            n.set_has_popup(popup);
        }
        for id in self.controls {
            n.push_controlled(id.accesskit_id());
        }
        for id in self.labelled_by {
            n.push_labelled_by(id.accesskit_id());
        }
        for id in self.described_by {
            n.push_described_by(id.accesskit_id());
        }
        match self.active_descendant {
            Some(Some(id)) => n.set_active_descendant(id.accesskit_id()),
            Some(None) => n.clear_active_descendant(),
            None => {}
        }
        if let Some(rect) = self.bounds {
            n.set_bounds(crate::bounds(rect));
        }
        for action in self.actions {
            n.add_action(action);
        }
        if let Some((position, of)) = self.position {
            n.set_position_in_set(position);
            n.set_size_of_set(of);
        }
        if let Some((value, min, max, step)) = self.numeric {
            n.set_numeric_value(value);
            n.set_min_numeric_value(min);
            n.set_max_numeric_value(max);
            if let Some(step) = step {
                n.set_numeric_value_step(step);
            }
        }
    }
}

/// A value an assistive technology asked to set.
#[derive(Clone, Debug, PartialEq)]
pub enum SetValue {
    /// Text (voice control dictating into a field).
    Text(String),
    /// A number (a screen reader setting a slider).
    Number(f64),
}

/// What assistive technology asked of one node this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtActions {
    /// Activate it (a screen reader's double tap / Enter).
    pub click: bool,
    /// Move keyboard focus to it.
    pub focus: bool,
    /// Expand it (open its popup).
    pub expand: bool,
    /// Collapse it.
    pub collapse: bool,
    /// Increment (TalkBack/VoiceOver swipe up on a slider), with how many requests arrived.
    pub increment: u32,
    /// Decrement.
    pub decrement: u32,
    /// Scroll it into view.
    pub scroll_into_view: bool,
    /// Open its context menu.
    pub show_context_menu: bool,
    /// Set its value (the last request wins).
    pub set_value: Option<SetValue>,
    /// Replace the selected text (voice control).
    pub replace_selected_text: Option<String>,
}

impl AtActions {
    /// Read this frame's requests for `id`.
    pub fn read(ctx: &Context, id: Id) -> Self {
        ctx.input(|i| {
            let count = |action| i.accesskit_action_requests(id, action).count();
            let mut out = Self {
                click: count(Action::Click) > 0,
                focus: count(Action::Focus) > 0,
                expand: count(Action::Expand) > 0,
                collapse: count(Action::Collapse) > 0,
                increment: count(Action::Increment) as u32,
                decrement: count(Action::Decrement) as u32,
                scroll_into_view: count(Action::ScrollIntoView) > 0,
                show_context_menu: count(Action::ShowContextMenu) > 0,
                ..Self::default()
            };
            for r in i.accesskit_action_requests(id, Action::SetValue) {
                out.set_value = match &r.data {
                    Some(ActionData::Value(text)) => Some(SetValue::Text(text.to_string())),
                    Some(ActionData::NumericValue(v)) if v.is_finite() => Some(SetValue::Number(*v)),
                    _ => out.set_value.take(),
                };
            }
            for r in i.accesskit_action_requests(id, Action::ReplaceSelectedText) {
                if let Some(ActionData::Value(text)) = &r.data {
                    out.replace_selected_text = Some(text.to_string());
                }
            }
            out
        })
    }

    /// Did anything arrive?
    pub fn any(&self) -> bool {
        *self != Self::default()
    }
}
