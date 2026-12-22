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
    position: Option<usize>,
    set_size: Option<usize>,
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

    /// An item's `aria-posinset`, from 1 as in ARIA (0 is not written). The container says how many
    /// there are: [`A11y::set_size`].
    pub fn position(mut self, position: usize) -> Self {
        self.position = Some(position);
        self
    }

    /// `aria-setsize`, written on the container (the listbox, menu, tab list), not on its items as
    /// in ARIA: AccessKit reads it from there.
    pub fn set_size(mut self, items: usize) -> Self {
        self.set_size = Some(items);
        self
    }

    /// A numeric value with its range and step (sliders, spin buttons). Non-finite numbers are not
    /// written (a screen reader would say "NaN"), nor a range with `min > max`, nor a step that
    /// isn't positive.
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
        // AccessKit counts from 0, and its adapters add the 1.
        if let Some(index) = self.position.and_then(|p| p.checked_sub(1)) {
            n.set_position_in_set(index);
        }
        if let Some(items) = self.set_size {
            n.set_size_of_set(items);
        }
        if let Some((value, min, max, step)) = self.numeric {
            if value.is_finite() {
                n.set_numeric_value(value);
            }
            if min.is_finite() && max.is_finite() && min <= max {
                n.set_min_numeric_value(min);
                n.set_max_numeric_value(max);
            }
            if let Some(step) = step.filter(|s| s.is_finite() && *s > 0.0) {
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
        // Below a modal layer the widget is inert: its actions are dropped.
        if crate::host::layer_of(ctx, id).is_some_and(|l| !crate::host::at_actions_allowed(ctx, l)) {
            return Self::default();
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use bisque_core::locale::Direction;

    fn node(a: A11y) -> accesskit::Node {
        let mut n = accesskit::Node::new(Role::Unknown);
        a.apply(&mut n);
        n
    }

    #[test]
    fn every_property_lands_on_the_node() {
        let other = Id::unique("bisque::test::other");
        let n = node(
            A11y::new(Id::NULL)
                .role(Role::Slider)
                .label("Volume")
                .description("Output level")
                .value("5 of 10")
                .expanded(true)
                .selected(true)
                .toggled(Toggled::Mixed)
                .disabled(true)
                .hidden(true)
                .modal(true)
                .read_only(true)
                .required(true)
                .live(Live::Assertive)
                .language("de")
                .text_direction(Direction::Rtl)
                .has_popup(HasPopup::Listbox)
                .controls(other)
                .labelled_by(other)
                .described_by(other)
                .active_descendant(Some(other))
                .bounds(Rect::from_min_max(egui::pos2(1.0, 2.0), egui::pos2(3.0, 4.0)))
                .action(Action::Increment)
                .position(2)
                .set_size(5)
                .numeric(5.0, 0.0, 10.0, Some(0.5)),
        );
        assert_eq!(n.role(), Role::Slider);
        assert_eq!(n.label(), Some("Volume"));
        assert_eq!(n.description(), Some("Output level"));
        assert_eq!(n.value(), Some("5 of 10"));
        assert_eq!(n.is_expanded(), Some(true));
        assert_eq!(n.is_selected(), Some(true));
        assert_eq!(n.toggled(), Some(Toggled::Mixed));
        assert!(n.is_disabled() && n.is_hidden() && n.is_modal() && n.is_read_only() && n.is_required());
        assert_eq!(n.live(), Some(Live::Assertive));
        assert_eq!(n.language(), Some("de"));
        assert_eq!(n.text_direction(), Some(accesskit::TextDirection::RightToLeft));
        assert_eq!(n.has_popup(), Some(HasPopup::Listbox));
        let o = other.accesskit_id();
        assert_eq!((n.controls(), n.labelled_by(), n.described_by()), (&[o][..], &[o][..], &[o][..]));
        assert_eq!(n.active_descendant(), Some(o));
        assert!(n.bounds().is_some());
        assert!(n.supports_action(Action::Increment));
        assert_eq!((n.position_in_set(), n.size_of_set()), (Some(1), Some(5)));
        assert_eq!((n.numeric_value(), n.min_numeric_value(), n.max_numeric_value(), n.numeric_value_step()), (Some(5.0), Some(0.0), Some(10.0), Some(0.5)));
    }

    #[test]
    fn unset_properties_are_left_alone() {
        let mut n = accesskit::Node::new(Role::Button);
        n.set_label("Keep");
        n.set_expanded(false);
        A11y::new(Id::NULL).description("more").apply(&mut n);
        assert_eq!((n.role(), n.label(), n.is_expanded()), (Role::Button, Some("Keep"), Some(false)));
        assert!(!n.is_disabled() && !n.is_hidden());
    }

    #[test]
    fn active_descendant_none_clears_it() {
        let mut n = accesskit::Node::new(Role::ComboBox);
        n.set_active_descendant(Id::unique("bisque::test::other").accesskit_id());
        A11y::new(Id::NULL).active_descendant(None).apply(&mut n);
        assert_eq!(n.active_descendant(), None);
    }

    #[test]
    fn aria_invalid_positions_are_not_written() {
        assert_eq!(node(A11y::new(Id::NULL).position(0)).position_in_set(), None);
        let n = node(A11y::new(Id::NULL).position(3));
        assert_eq!((n.position_in_set(), n.size_of_set()), (Some(2), None), "from 0, and no size on the item");
    }

    #[test]
    fn nonsense_numbers_are_not_written() {
        let n = node(A11y::new(Id::NULL).numeric(f64::NAN, 10.0, 0.0, Some(-1.0)));
        assert_eq!((n.numeric_value(), n.min_numeric_value(), n.max_numeric_value(), n.numeric_value_step()), (None, None, None, None));
        let n = node(A11y::new(Id::NULL).numeric(3.0, f64::NEG_INFINITY, 5.0, Some(f64::INFINITY)));
        assert_eq!((n.numeric_value(), n.min_numeric_value(), n.numeric_value_step()), (Some(3.0), None, None));
    }
}
