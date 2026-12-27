//! Link: navigates somewhere. Enter activates, Space doesn't (APG link; browsers scroll on
//! Space). A pointer click and a screen reader's activation work too. React Aria `useLink`.
//!
//! A middle click, or Ctrl (Cmd on a Mac) held with a click or Enter, asks for it in the
//! background, as in a browser: [`LinkOutput::background`].

use bisque_core::press::PressConfig;
use bisque_core::PointerType;
use egui::{accesskit, Response, Ui};

use crate::control::{self, ControlState};

/// What [`Link::show`] returns.
pub struct LinkOutput<R> {
    pub response: Response,
    /// Followed this frame, and how. Navigate here.
    pub followed: Option<PointerType>,
    /// It was followed with a middle click or with Ctrl or Cmd held: open it in the background (a
    /// new tab), or treat it as any other.
    pub background: bool,
    pub inner: R,
}

/// A headless link.
pub struct Link {
    label: String,
    url: Option<String>,
    disabled: bool,
    current: bool,
    description: String,
}

impl Link {
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// A link named `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), url: None, disabled: false, current: false, description: String::new() }
    }
    /// Where it goes, exposed to assistive technology (screen readers can read or copy it).
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }
    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// It goes to where the user is now (one of a menu of pages, the last of a breadcrumb).
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }
    /// More about it for screen readers (that it opens a browser).
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = text.into();
        self
    }
    /// Show it in the plain look ([`crate::plain::link`]).
    pub fn ui(self, ui: &mut Ui) -> LinkOutput<egui::Rect> {
        let text = self.label.clone();
        crate::plain::place_link(ui, &text);
        self.show(ui, |ui, state| crate::plain::link(ui, state, text))
    }
    /// Lay out `content` as the link.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ControlState) -> R) -> LinkOutput<R> {
        let Link { label, url, disabled, current, description } = self;
        let shown = control::show(ui, ("bisque::link", label.clone()), disabled, true, PressConfig::LINK, |c, _| c, content);
        let response = shown.response;
        let enabled = !disabled && response.enabled();
        crate::a11y(&response.ctx, response.id, |n| {
            n.set_role(accesskit::Role::Link);
            n.set_label(label.as_str());
            if let Some(u) = &url {
                n.set_url(u.as_str());
            }
            if !enabled {
                n.set_disabled();
            }
            if current {
                n.set_aria_current(accesskit::AriaCurrent::Page);
            }
            if !description.is_empty() {
                n.set_description(description.as_str());
            }
            n.add_action(accesskit::Action::Click);
            n.add_action(accesskit::Action::Focus);
        });
        let (mut followed, mut background) = (shown.activated, false);
        // Followed when disabled too: a press then is over.
        let middle = middle_click(&response);
        if enabled {
            // As they were when it was let go: in a slow frame Ctrl may be up again by now.
            let ctrl = || response.ctx.input(|i| i.events.iter().any(ctrl_release));
            background = matches!(followed, Some(PointerType::Mouse | PointerType::Touch)) && ctrl();
            // The press machine leaves both to the app: only a link knows what they mean.
            let enter = || response.ctx.input(|i| i.events.iter().any(ctrl_enter));
            if followed.is_none() && response.has_focus() && enter() {
                (followed, background) = (Some(PointerType::Keyboard), true);
            } else if followed.is_none() && middle {
                (followed, background) = (Some(PointerType::Mouse), true);
            }
        }
        LinkOutput { response, followed, background, inner: shown.inner }
    }
}

/// The middle button went down and up on it, however slowly.
fn middle_click(response: &Response) -> bool {
    let key = response.id.with("bisque::link-middle");
    let (was_down, over) = (response.ctx.data(|d| d.get_temp::<bool>(key)).unwrap_or(false), crate::press::is_over(response));
    let (mut down, mut clicked) = (was_down, false);
    response.ctx.input(|i| {
        for e in &i.events {
            if let egui::Event::PointerButton { button: egui::PointerButton::Middle, pressed, .. } = e {
                clicked |= down && over && !pressed;
                down = over && *pressed;
            }
        }
    });
    if down != was_down {
        response.ctx.data_mut(|d| d.insert_temp(key, down));
    }
    clicked
}

fn ctrl_release(e: &egui::Event) -> bool {
    matches!(e, egui::Event::PointerButton { button: egui::PointerButton::Primary, pressed: false, modifiers: m, .. } if m.ctrl || m.command)
}

fn ctrl_enter(e: &egui::Event) -> bool {
    matches!(e, egui::Event::Key { key: egui::Key::Enter, pressed: true, repeat: false, modifiers: m, .. } if (m.ctrl || m.command) && !m.alt && !m.shift)
}
