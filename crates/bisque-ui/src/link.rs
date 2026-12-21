//! Link: navigates somewhere. Enter activates, Space doesn't (APG link; browsers scroll on
//! Space). A pointer click and a screen reader's activation work too. React Aria `useLink`.

use bisque_core::press::PressConfig;
use bisque_core::PointerType;
use egui::{accesskit, Response, Ui};

use crate::control::{self, ControlState};

/// What [`Link::show`] returns.
pub struct LinkOutput<R> {
    pub response: Response,
    /// Followed this frame, and how. Navigate here.
    pub followed: Option<PointerType>,
    pub inner: R,
}

/// A headless link.
pub struct Link {
    label: String,
    url: Option<String>,
    disabled: bool,
}

impl Link {
    /// A link named `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), url: None, disabled: false }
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
    /// Lay out `content` as the link.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ControlState) -> R) -> LinkOutput<R> {
        let Link { label, url, disabled } = self;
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
            n.add_action(accesskit::Action::Click);
            n.add_action(accesskit::Action::Focus);
        });
        LinkOutput { response, followed: shown.activated, inner: shown.inner }
    }
}
