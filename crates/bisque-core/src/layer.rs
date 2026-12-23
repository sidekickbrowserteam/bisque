//! The layer stack: which popups, menus and dialogs are open, in what order, and which of them
//! an Escape, an outside press or an outside focus should close.
//!
//! Follows Radix's `DismissableLayer` (one ordered stack; Escape goes to the top layer only; a
//! *modal* layer disables pointer input below it) with Floating UI's tree semantics (a press
//! inside a child layer, such as a submenu, is not "outside" its parent):
//!
//! - **Escape** dismisses the top layer only. If the top layer doesn't close on Escape, nothing
//!   closes and the key is left for the app; layers below never see it.
//! - **Outside press**: every layer that neither contains the press nor is an ancestor of the layer
//!   that does is dismissed, except layers *below* the highest modal layer, which can't receive
//!   pointer input at all. A press below a modal layer is also **blocked**: the content under it
//!   must not react.
//! - **Focus outside**: the same, for focus moving to another layer or to the base content.
//! - On touch, dismiss on release rather than on press, since the touch may be a scroll
//!   ([`dismiss_on_press`]), and only if the release is still outside (Radix
//!   `deferPointerDownOutside`).
//! - A trigger counts as part of its popup (Radix "branches", React Aria
//!   `shouldCloseOnInteractOutside`): pass the popup's layer as `hit` for a press on its trigger, so
//!   the trigger toggles instead of closing and reopening.
//!
//! Like the other machines it decides and reports; the caller closes the layers (the open state
//! belongs to the app) and then calls [`LayerStack::remove`].
//!
//! Difference from React Aria's `useOverlay`, which closes only the top-most overlay on an outside
//! press: two unrelated non-modal popups both close here. Make the upper one modal to get React
//! Aria's behavior.

use crate::modality::PointerType;

/// How a layer is dismissed and whether it is modal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerConfig {
    /// Blocks pointer input to everything below it (a modal dialog; Radix
    /// `disableOutsidePointerEvents`).
    pub modal: bool,
    /// Escape closes it.
    pub escape: bool,
    /// A press outside closes it.
    pub outside_press: bool,
    /// Focus moving outside closes it.
    pub focus_outside: bool,
}

impl LayerConfig {
    /// A popover, menu or listbox popup: closes on Escape, outside press and focus leaving.
    pub const POPUP: Self = Self { modal: false, escape: true, outside_press: true, focus_outside: true };
    /// A modal dialog: blocks the page, closes on Escape and on a press outside (the backdrop).
    pub const DIALOG: Self = Self { modal: true, escape: true, outside_press: true, focus_outside: false };
    /// An alert dialog: blocks the page; a press outside doesn't close it (Radix AlertDialog),
    /// Escape does (APG: the modal dialog's keys; Radix, React Spectrum). For a dialog that must
    /// be answered, turn `escape` off.
    pub const ALERT_DIALOG: Self = Self { modal: true, escape: true, outside_press: false, focus_outside: false };
    /// A tooltip: Escape hides it; it never takes focus or presses.
    pub const TOOLTIP: Self = Self { modal: false, escape: true, outside_press: false, focus_outside: false };
}

/// Why a layer should close.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DismissReason {
    /// Escape was pressed.
    Escape,
    /// A press landed outside it.
    OutsidePress,
    /// Focus moved outside it.
    FocusOutside,
    /// What it is anchored to was scrolled out of view.
    TriggerHidden,
}

/// The result of a press, for the caller to act on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PressOutcome<Id> {
    /// Layers to close, top first.
    pub dismiss: Vec<Id>,
    /// The press landed below a modal layer: the content there must not react to it.
    pub blocked: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Layer<Id> {
    id: Id,
    parent: Option<Id>,
    config: LayerConfig,
}

/// The open layers, bottom to top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerStack<Id> {
    layers: Vec<Layer<Id>>,
}

impl<Id> Default for LayerStack<Id> {
    fn default() -> Self {
        Self { layers: Vec::new() }
    }
}

/// Should an outside press by this pointer dismiss on press (`true`) or on release (`false`)?
/// Touch waits for the release: the finger may be starting a scroll (Radix).
pub fn dismiss_on_press(pointer: PointerType) -> bool {
    pointer != PointerType::Touch
}

impl<Id: Copy + Eq> LayerStack<Id> {
    /// No layers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Open a layer on top, as a child of `parent` (a submenu's menu; a popover opened from a
    /// dialog). Opening an already open layer updates its config and keeps its place.
    pub fn push(&mut self, id: Id, parent: Option<Id>, config: LayerConfig) {
        if let Some(layer) = self.layers.iter_mut().find(|l| l.id == id) {
            layer.config = config;
            layer.parent = parent;
        } else {
            self.layers.push(Layer { id, parent, config });
        }
    }

    /// Close a layer and every layer opened from it. Returns what was removed, top first, so
    /// the caller can close the children too.
    pub fn remove(&mut self, id: Id) -> Vec<Id> {
        let mut removed = Vec::new();
        if !self.contains(id) {
            return removed;
        }
        // Top-down: a layer goes if it is `id` or its parent already went.
        let mut gone = vec![id];
        for layer in &self.layers {
            if layer.parent.is_some_and(|p| gone.contains(&p)) {
                gone.push(layer.id);
            }
        }
        self.layers.retain(|l| {
            let go = gone.contains(&l.id);
            if go {
                removed.push(l.id);
            }
            !go
        });
        removed.reverse();
        removed
    }

    /// Is `id` open?
    pub fn contains(&self, id: Id) -> bool {
        self.layers.iter().any(|l| l.id == id)
    }

    /// Number of open layers.
    pub fn len(&self) -> usize {
        self.layers.len()
    }

    /// Nothing open?
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    /// The top layer.
    pub fn top(&self) -> Option<Id> {
        self.layers.last().map(|l| l.id)
    }

    /// Open layers, bottom to top.
    pub fn ids(&self) -> impl DoubleEndedIterator<Item = Id> + '_ {
        self.layers.iter().map(|l| l.id)
    }

    fn index(&self, id: Id) -> Option<usize> {
        self.layers.iter().position(|l| l.id == id)
    }

    /// Index of the highest modal layer.
    fn modal_index(&self) -> Option<usize> {
        self.layers.iter().rposition(|l| l.config.modal)
    }

    /// Is `id` the same as `of` or one of its ancestors?
    fn is_self_or_ancestor(&self, id: Id, of: Id) -> bool {
        let mut current = Some(of);
        while let Some(c) = current {
            if c == id {
                return true;
            }
            current = self.layers.iter().find(|l| l.id == c).and_then(|l| l.parent);
        }
        false
    }

    /// Can input reach `hit` (a layer, or `None` for the base content)? False below the highest
    /// modal layer: that content is inert (no pointer, no focus, hidden from assistive technology
    /// as `aria-modal` implies).
    pub fn is_interactive(&self, hit: Option<Id>) -> bool {
        let Some(modal) = self.modal_index() else { return true };
        hit.and_then(|h| self.index(h)).is_some_and(|i| i >= modal)
    }

    /// Escape was pressed. Returns the layer to close, or `None` (no layers, or the top layer
    /// doesn't close on Escape): then leave the key for the app.
    pub fn escape(&self) -> Option<Id> {
        self.layers.last().filter(|l| l.config.escape).map(|l| l.id)
    }

    /// A press landed on `hit` (the top-most layer under the pointer, or `None` for the base
    /// content). Call on press for mouse and pen and on release for touch ([`dismiss_on_press`]).
    pub fn press(&self, hit: Option<Id>) -> PressOutcome<Id> {
        PressOutcome { dismiss: self.outside(hit, |c| c.outside_press), blocked: !self.is_interactive(hit) }
    }

    /// Focus moved into `into` (a layer, or `None` for the base content). Returns the layers to
    /// close, top first.
    pub fn focus_moved(&self, into: Option<Id>) -> Vec<Id> {
        self.outside(into, |c| c.focus_outside)
    }

    fn outside(&self, hit: Option<Id>, dismisses: impl Fn(&LayerConfig) -> bool) -> Vec<Id> {
        let floor = self.modal_index().unwrap_or(0);
        self.layers[floor..]
            .iter()
            .rev()
            .filter(|l| dismisses(&l.config))
            .filter(|l| hit.is_none_or(|h| !self.is_self_or_ancestor(l.id, h)))
            .map(|l| l.id)
            .collect()
    }
}

#[cfg(test)]
mod tests;
