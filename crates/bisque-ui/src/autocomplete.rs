//! Autocomplete: a text field that suggests (React Aria `SearchAutocomplete`, Base UI
//! `Autocomplete`, the APG combobox). The text is the value; an option only fills it in. To choose
//! one of a fixed set, use [`crate::Combobox`].
//!
//! It is the Combobox with [`bisque_core::combobox::Props::free_text`]: the same popup, keys and
//! [`ComboboxLook`], without a trigger.

use std::hash::Hash;

use bisque_core::change::Change;
use bisque_core::collection::Filter;
use bisque_core::combobox::SelectReason;
use egui::{accesskit, Response, Ui};

use crate::combobox::{Combobox, ComboboxItems, ComboboxLook};

/// What [`Autocomplete::show`] returns.
pub struct AutocompleteOutput<K> {
    /// The input's response. `changed()` says the value changed, by typing or by a suggestion.
    pub response: Response,
    /// The suggestion chosen this frame (its label is already your value), and why.
    pub chosen: Option<Change<K, SelectReason>>,
    /// Enter was pressed with no suggestion highlighted: search, send, or whatever Enter does here.
    pub submitted: bool,
    /// The list is open.
    pub open: bool,
}

/// A headless text field with suggestions, bound to a `String`.
///
/// Suggestions may come from anywhere: pass the ones to show now and `.filtered(false)`, and the
/// list opens when they arrive.
pub struct Autocomplete<'a, K: Eq + Hash> {
    combobox: Combobox<'a, K>,
    filtered: bool,
}

impl<'a, K> Autocomplete<'a, K>
where
    K: Clone + Eq + Hash + std::fmt::Debug + Send + Sync + 'static,
{
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.combobox.label
    }
    /// Its description, for a look that shows it.
    pub fn about(&self) -> &str {
        &self.combobox.description
    }
    /// Is it marked as wrong, for a look that shows it?
    pub fn is_invalid(&self) -> bool {
        self.combobox.invalid
    }

    /// A text field named `label` editing `value`, suggesting `items` (or a
    /// [`crate::Collection`] with sections).
    pub fn new(label: impl Into<String>, items: impl Into<ComboboxItems<'a, K>>, value: &'a mut String) -> Self {
        Self { combobox: Combobox::text(label.into(), items.into(), value), filtered: true }
    }

    /// Text shown in the empty input.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.combobox = self.combobox.placeholder(text);
        self
    }

    /// Show the highlighted suggestion in the input while the arrow keys move. Your value stays
    /// what was typed until the suggestion is accepted: by Enter, Tab, editing or leaving. Escape
    /// puts the typed text back.
    pub fn inline(mut self, inline: bool) -> Self {
        self.combobox.inline = inline;
        self
    }

    /// Complete the text while typing, if the first suggestion starts with it (APG "list and inline
    /// autocomplete"). The rest is selected, so typing goes on as if it weren't there; deleting
    /// completes nothing. Turns on [`Autocomplete::inline`] and [`Autocomplete::auto_highlight`].
    pub fn complete_typing(mut self, complete: bool) -> Self {
        self.combobox.complete_typing = complete;
        if complete {
            self = self.inline(true).auto_highlight(true);
        }
        self
    }

    /// Show only suggestions that match the text (the default). Pass `false` if `items` are already
    /// the right ones, such as the answer of a search service.
    pub fn filtered(mut self, filtered: bool) -> Self {
        self.filtered = filtered;
        self
    }

    /// Replace the default filter (every typed word appears in the label, ignoring case).
    pub fn filter(mut self, filter: Filter<'a>) -> Self {
        self.combobox = self.combobox.filter(filter);
        self
    }

    /// Highlight the first suggestion while typing, so Enter picks it.
    pub fn auto_highlight(mut self, auto: bool) -> Self {
        self.combobox = self.combobox.auto_highlight(auto);
        self
    }

    /// Let the arrow keys wrap around the list.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.combobox = self.combobox.wrap(wrap);
        self
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.combobox = self.combobox.disabled(disabled);
        self
    }

    /// The value can't be changed. The list still opens, to look through it (Base UI).
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.combobox.read_only = read_only;
        self
    }

    /// A value is required (announced).
    pub fn required(mut self, required: bool) -> Self {
        self.combobox.required = required;
        self
    }

    /// The current value is invalid (announced). Say what is wrong in the description.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.combobox.invalid = invalid;
        self
    }

    /// Help or an error text for screen readers. Show it near the input yourself.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.combobox.description = text.into();
        self
    }

    /// The options are still being loaded: an empty list says so instead of "No results.".
    pub fn loading(mut self, loading: bool) -> Self {
        self.combobox.loading = loading;
        self
    }

    /// Show a button that empties it, while there is something to empty. Its room is kept free
    /// when there isn't.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.combobox.clearable = clearable;
        self
    }

    /// Open the list with a click in the input too, as Base UI does (default: only by typing, the
    /// arrow keys and the button, as React Aria does).
    pub fn open_on_click(mut self, open: bool) -> Self {
        self.combobox.open_on_click = open;
        self
    }

    /// A stable identity; see [`Combobox::id_salt`].
    pub fn id_salt(mut self, salt: impl Hash + std::fmt::Debug) -> Self {
        self.combobox = self.combobox.id_salt(salt);
        self
    }

    /// Show it in the plain look, with its name above it and its description below ([`crate::plain::ComboboxPaint`]).
    pub fn ui(self, ui: &mut Ui) -> AutocompleteOutput<K> {
        let (of, width) = (&self.combobox, crate::plain::field_width(ui));
        let (label, says, invalid) = (of.label.clone(), of.description.clone(), of.invalid);
        crate::plain::labelled(ui, &label, &says, invalid, width, |ui| self.show(ui, &mut crate::plain::ComboboxPaint::new(width)))
    }

    /// Show it.
    pub fn show(self, ui: &mut Ui, look: &mut impl ComboboxLook<K>) -> AutocompleteOutput<K> {
        let mut combobox = self.combobox;
        combobox.completes = match (self.filtered, combobox.inline) {
            (true, true) => Some(accesskit::AutoComplete::Both),
            (true, false) => Some(accesskit::AutoComplete::List),
            (false, true) => Some(accesskit::AutoComplete::Inline),
            (false, false) => None,
        };
        combobox.given = !self.filtered;
        let (out, text) = combobox.run(ui, look);
        let chosen = out.changed.and_then(|c| Some(Change::new(c.value?, c.reason)));
        AutocompleteOutput { response: out.response, chosen, submitted: text.submitted, open: out.open }
    }
}
