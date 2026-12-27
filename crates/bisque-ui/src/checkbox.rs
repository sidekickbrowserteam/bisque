//! Checkbox: two states, plus a visual "mixed" state. Only Space toggles; Enter is left alone
//! (APG checkbox; React Aria `useCheckbox`).
//!
//! - [`CheckboxGroup`]: several under one name, which can be disabled, read-only or invalid
//!   together (React Aria `useCheckboxGroup`, Base UI `CheckboxGroup`).
//! - [`CheckAll`]: one checkbox for all of them (APG mixed checkbox).

use bisque_core::press::PressConfig;
use bisque_core::toggle::{All, Checked};
use bisque_core::PointerType;
use egui::{accesskit, Id, Response, Role, Sense, Ui, UiBuilder, WidgetInfo};

/// What a checkbox looks like right now, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckboxState {
    /// Checked, unchecked or mixed.
    pub checked: Checked,
    /// The pointer is over it.
    pub hovered: bool,
    /// It is being pressed.
    pub pressed: bool,
    /// It has keyboard focus.
    pub focused: bool,
    /// Show a focus ring.
    pub focus_visible: bool,
    /// It can't be used.
    pub disabled: bool,
    /// Shown and focusable, but it doesn't change.
    pub read_only: bool,
    /// It, or its group, is marked invalid.
    pub invalid: bool,
}

/// What [`Checkbox::show`] returns.
pub struct CheckboxOutput<R> {
    /// The checkbox's response.
    pub response: Response,
    /// Toggled this frame, and how.
    pub toggled: Option<PointerType>,
    /// What your content closure returned.
    pub inner: R,
}

/// What screen readers are told, and what the group adds.
#[derive(Clone, Debug, Default)]
struct About {
    disabled: bool,
    read_only: bool,
    required: bool,
    invalid: bool,
    description: String,
}

/// The group being laid out, while it is.
#[derive(Clone, Debug, Default)]
struct Around {
    read_only: bool,
    invalid: bool,
    /// The "all" checkboxes in it, and the others.
    all: Vec<Id>,
    each: Vec<Id>,
    /// All of them, in order.
    boxes: Vec<crate::rove::Entry>,
}

fn around() -> Id {
    Id::NULL.with("bisque::checkbox-groups")
}

/// A headless checkbox bound to a `bool`.
pub struct Checkbox<'a> {
    checked: &'a mut bool,
    label: String,
    mixed: bool,
    about: About,
}

impl<'a> Checkbox<'a> {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// A checkbox named `label`, reading and writing `checked`.
    pub fn new(checked: &'a mut bool, label: impl Into<String>) -> Self {
        Self { checked, label: label.into(), mixed: false, about: About::default() }
    }

    /// Show (and announce) the mixed state. Pressing it checks it; clear this flag yourself.
    pub fn mixed(mut self, mixed: bool) -> Self {
        self.mixed = mixed;
        self
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.about.disabled = disabled;
        self
    }

    /// Focusable and announced, but pressing it changes nothing.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.about.read_only = read_only;
        self
    }

    /// It must be checked (announced; validation is yours).
    pub fn required(mut self, required: bool) -> Self {
        self.about.required = required;
        self
    }

    /// It is invalid as it is (announced). Say what is wrong in the description.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.about.invalid = invalid;
        self
    }

    /// Help or an error text for screen readers. Show it near the checkbox yourself.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.about.description = text.into();
        self
    }

    /// Show it in the plain look, with its name beside it ([`crate::plain::checkbox`]).
    pub fn ui(self, ui: &mut Ui) -> CheckboxOutput<egui::Rect> {
        let text = self.label.clone();
        crate::plain::place_beside(ui, false, &text);
        self.show(ui, |ui, state| crate::plain::checkbox(ui, state, text))
    }

    /// Lay out `content` as the checkbox (box and label together form one control).
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &CheckboxState) -> R) -> CheckboxOutput<R> {
        let Checkbox { checked, label, mixed, about } = self;
        show(ui, "bisque::checkbox", label, about, if mixed { Checked::Mixed } else { Checked::from(*checked) }, false, content, |before, times| {
            let mut state = before;
            // Each click counts, also when a slow frame holds two.
            for _ in 0..times {
                state = state.toggled();
            }
            if state != before {
                *checked = state == Checked::True;
            }
            state
        })
    }
}

/// One checkbox for several: checked when all are, mixed when some are. Pressing it goes round:
/// all, none, and the mix there was before (Base UI).
pub struct CheckAll<'a> {
    values: &'a mut [bool],
    locked: &'a [bool],
    label: String,
    about: About,
}

impl<'a> CheckAll<'a> {
    /// The checkbox named `label` for `values`.
    pub fn new(values: &'a mut [bool], label: impl Into<String>) -> Self {
        Self { values, locked: &[], label: label.into(), about: About::default() }
    }

    /// Which of the values stay as they are (their checkboxes are disabled).
    pub fn locked(mut self, locked: &'a [bool]) -> Self {
        self.locked = locked;
        self
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.about.disabled = disabled;
        self
    }

    /// Focusable and announced, but pressing it changes nothing.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.about.read_only = read_only;
        self
    }

    /// Show it in the plain look, with its name beside it ([`crate::plain::checkbox`]).
    pub fn ui(self, ui: &mut Ui) -> CheckboxOutput<egui::Rect> {
        let text = self.label.clone();
        crate::plain::place_beside(ui, false, &text);
        self.show(ui, |ui, state| crate::plain::checkbox(ui, state, text))
    }

    /// Lay out `content` as the checkbox.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &CheckboxState) -> R) -> CheckboxOutput<R> {
        let CheckAll { values, locked, label, about } = self;
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(("bisque::check-all-values", &label));
        let mut all: All = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        all.sync(values);
        let out = show(ui, "bisque::check-all", label, about, All::state(values), true, content, |_, times| {
            for _ in 0..times {
                all.press(values, locked);
            }
            All::state(values)
        });
        ctx.data_mut(|d| d.insert_temp(id, all));
        out
    }
}

/// The checkbox both kinds are: `press` says what it shows after being pressed so many times.
#[allow(clippy::too_many_arguments)]
fn show<R>(
    ui: &mut Ui,
    kind: &'static str,
    label: String,
    about: About,
    before: Checked,
    all: bool,
    content: impl FnOnce(&mut Ui, &CheckboxState) -> R,
    press: impl FnOnce(Checked, usize) -> Checked,
) -> CheckboxOutput<R> {
    let ctx = ui.ctx().clone();
    let group = ctx.data(|d| d.get_temp::<Vec<Around>>(around())).and_then(|g| g.last().cloned()).unwrap_or_default();
    let (read_only, invalid) = (about.read_only || group.read_only, about.invalid || group.invalid);
    let (mut toggled, mut after) = (None, before);
    let state = |c: crate::ControlState, pressed: crate::press::PressResult| {
        if pressed.times > 0 && !read_only {
            after = press(before, pressed.times);
            toggled = pressed.activated.filter(|_| after != before);
        }
        CheckboxState {
            checked: after,
            hovered: c.hovered,
            pressed: c.pressed,
            focused: c.focused,
            focus_visible: c.focus_visible,
            disabled: c.disabled,
            read_only,
            invalid,
        }
    };
    let shown = crate::control::show(ui, (kind, label.clone()), about.disabled, true, PressConfig::TOGGLE, state, content);
    let response = shown.response;
    let enabled = !about.disabled && response.enabled();
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, after == Checked::True, &label));
    crate::a11y(&ctx, response.id, |n| {
        if after == Checked::Mixed {
            n.set_toggled(accesskit::Toggled::Mixed);
        }
        if read_only {
            n.set_read_only();
        }
        if about.required {
            n.set_required();
        }
        if invalid {
            n.set_invalid(accesskit::Invalid::True);
        }
        if !about.description.is_empty() {
            n.set_description(about.description.as_str());
        }
    });
    ctx.data_mut(|d| {
        if let Some(g) = d.get_temp_mut_or_default::<Vec<Around>>(around()).last_mut() {
            if all { &mut g.all } else { &mut g.each }.push(response.id);
            g.boxes.push(crate::rove::Entry { focus: response.id, ids: vec![response.id], disabled: !enabled });
        }
    });
    CheckboxOutput { response, toggled, inner: shown.inner }
}

/// Several checkboxes under one name.
pub struct CheckboxGroup {
    label: String,
    about: About,
}

impl CheckboxGroup {
    /// A group named `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), about: About::default() }
    }

    /// Disable everything in it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.about.disabled = disabled;
        self
    }

    /// Its checkboxes are focusable and announced, but pressing them changes nothing.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.about.read_only = read_only;
        self
    }

    /// At least one must be checked. Screen readers have no such state for a group (ARIA): it is
    /// added to the group's description.
    pub fn required(mut self, required: bool) -> Self {
        self.about.required = required;
        self
    }

    /// The choice is invalid: announced on each of its checkboxes. Say what is wrong in the
    /// description.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.about.invalid = invalid;
        self
    }

    /// Help or an error text for screen readers. Show it near the group yourself.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.about.description = text.into();
        self
    }

    /// Lay out the checkboxes with `content`.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
        let CheckboxGroup { label, about } = self;
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::checkbox-group", &label));
        let mut builder = UiBuilder::new().scope_id(id).sense(Sense::hover());
        if about.disabled && ui.is_enabled() {
            builder = builder.disabled();
        }
        let disabled = about.disabled || !ui.is_enabled();
        let inner = ui.scope_builder(builder, |ui| {
            // Read before the node is written: egui's lock is held there.
            let required = if about.required { crate::locale(&ctx).text().required().into_owned() } else { String::new() };
            let said: Vec<&str> = [required.as_str(), about.description.as_str()].into_iter().filter(|t| !t.is_empty()).collect();
            // The group's node first: AccessKit parents the checkboxes to it only if it exists.
            crate::a11y(&ctx, id, |n| {
                n.set_role(accesskit::Role::Group);
                n.set_label(label.as_str());
                if !said.is_empty() {
                    n.set_description(said.join(", "));
                }
                if disabled {
                    n.set_disabled();
                }
            });
            ctx.data_mut(|d| {
                let groups = d.get_temp_mut_or_default::<Vec<Around>>(around());
                groups.push(Around { read_only: about.read_only, invalid: about.invalid, ..Around::default() });
            });
            let r = content(ui);
            let group = ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<Around>>(around()).pop()).unwrap_or_default();
            // One that goes leaves the focus to the next one, or the one before. (In a toolbar they are its items.)
            if !crate::rove::inside(&ctx) {
                crate::rove::follow(&ctx, id, group.boxes);
            }
            for all in group.all {
                crate::a11y(&ctx, all, |n| n.set_controls(group.each.iter().map(|i| i.accesskit_id()).collect::<Vec<_>>()));
            }
            r
        });
        let rect = inner.response.rect;
        crate::a11y(&ctx, id, |n| n.set_bounds(crate::bounds(rect)));
        inner
    }
}
