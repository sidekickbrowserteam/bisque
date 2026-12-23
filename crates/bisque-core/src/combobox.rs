//! Combobox: a text input with a popup list of options (APG "combobox with list autocomplete").
//!
//! Behavior follows the WAI-ARIA APG combobox pattern and React Aria's `useComboBox` /
//! `useComboBoxState` (R1, R3 §C.1):
//!
//! - Focus stays in the input. The highlighted option is shown to assistive technology through
//!   `active_descendant` ("virtual focus"), never by moving real focus.
//! - Typing filters the list and opens it. Opening with an arrow key or the trigger shows the
//!   whole list, not the filtered one.
//! - Down/Up open the list (highlighting the selected option, else the first/last) and then move
//!   the highlight. Alt+Down opens without moving it; Alt+Up closes.
//! - Enter picks the highlighted option. Tab picks it too and then lets focus move on.
//! - Escape closes the list and puts back the selected option's text; on a closed list it only
//!   puts the text back, and lets Escape through when there is nothing to undo (so a dialog
//!   around the combobox can close). This follows React Aria; APG's optional "clear the input"
//!   was rejected because one stray Escape would throw the selection away.
//! - Left/Right (and Home/End) move the text caret and drop the highlight: the user is editing
//!   text again (React Aria; APG's "return focus to the textbox" option for Home/End).
//! - Leaving the input closes the list and puts back the selected option's text unless custom
//!   values are allowed. Emptying the input clears the selection.
//! - Disabled options are shown but skipped by the keyboard and can't be chosen.
//! - **Multiple** selection ([`Props::multiple`]; React Aria, Base UI): choosing toggles an option,
//!   empties the text and leaves the list open with the highlight where it is. Tab chooses nothing.
//!   The text is only a search: closing empties it, and emptying it never touches the choice.
//! - **Sections** without a matching option disappear with their heading.
//! - **Free text** ([`Props::free_text`], the Autocomplete; Base UI): the text itself is the value
//!   and options only suggest one. The list shows only while it has options, and closes when the
//!   text is emptied. Tab and leaving keep the text; Enter without a highlight closes the list and
//!   goes on to the app (submit). With [`Props::inline`], moving the highlight by keyboard shows
//!   its label in the input: [`Combobox::value`] stays the typed text until that is accepted
//!   (Enter, Tab, a caret key, editing, leaving), and Escape puts the typed text back. With
//!   [`Props::complete_typing`], text typed at the end is completed at once if the first match
//!   starts with it (APG "list and inline autocomplete", Ariakit); deleting never completes.
//! - **Custom text** ([`Props::allow_custom_value`]): leaving, Tab and Enter keep text that isn't the
//!   selected option's, and then nothing is selected any more (React Aria). Enter without a
//!   highlight also goes on to the app, which may submit the text (Zag).
//! - **Results from the app** ([`Props::given`]): the items are the answer to [`Combobox::query`]
//!   already. The chosen options needn't be among them; their names are remembered, or come from
//!   [`Props::known`] (Base UI).
//! - The number of options is announced when the list opens and whenever it changes.
//!
//! The machine owns the input text (`text`). The selected value belongs to the caller and comes in
//! through [`Props::selected`] every frame; the machine only *asks* for changes with
//! [`Effect::Select`] (PLAN.md D4).

use crate::change::Change;
use crate::collection::{Item, Section};
use crate::locale::Message;
use crate::modality::PointerType;
use crate::navigation::{self, Wrap};
use crate::typeahead::folded;

/// Why the list opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenReason {
    /// The user typed into the input.
    Typing,
    /// An arrow key.
    Arrow,
    /// The trigger button.
    Trigger,
    /// A press on the input.
    Input,
    /// An assistive technology's Expand action.
    Assistive,
}

/// Why the selection changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectReason {
    /// Enter on the highlighted option.
    Enter,
    /// An option was pressed (mouse, touch, pen or assistive technology).
    Option(PointerType),
    /// Tab on the highlighted option.
    Tab,
    /// The input was emptied, or its clear button was pressed.
    Cleared,
    /// Custom text took the place of the selected option.
    Custom,
    /// Its chip was removed, or Backspace in the empty input took the last one.
    Removed,
}

/// Keys the combobox handles. The egui layer maps raw keys to these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Arrow Down.
    Down,
    /// Arrow Up.
    Up,
    /// Alt + Arrow Down.
    AltDown,
    /// Alt + Arrow Up.
    AltUp,
    /// Page Down.
    PageDown,
    /// Page Up.
    PageUp,
    /// Enter.
    Enter,
    /// Escape.
    Escape,
    /// Tab or Shift+Tab. Never consumed: focus still moves on.
    Tab,
    /// Arrow Left / Right, Home or End. Never consumed: they move the text caret.
    Caret,
}

/// What happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event<K> {
    /// The input's text was edited (the new text is already in [`Combobox::text`]).
    TextEdited,
    /// The same, and what was typed is the end of the text now: it may be completed.
    TextInserted,
    /// A key was pressed in the input. Send only keys for which [`Combobox::wants_key`] is true.
    Key(Key),
    /// The trigger (the button next to the input) was pressed.
    TriggerPressed,
    /// The input was pressed, and presses open the list.
    InputPressed,
    /// The input was pressed while the list was open: the user is editing text again.
    TextPressed,
    /// The button that empties the combobox was pressed.
    ClearPressed,
    /// An option was pressed.
    OptionPressed(K, PointerType),
    /// The pointer moved onto an option.
    OptionHovered(K),
    /// An assistive technology asked to focus an option; it becomes the highlight.
    OptionFocusRequested(K),
    /// An assistive technology asked to expand the combobox.
    Expand,
    /// An assistive technology asked to collapse it.
    Collapse,
    /// The input lost focus.
    Blur,
}

/// What the egui layer must do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect<K> {
    /// Ask the caller to change the selected value.
    Select(Change<Option<K>, SelectReason>),
    /// Multiple selection: ask the caller to choose this option, or to drop it if it is chosen.
    Toggle(Change<K, SelectReason>),
    /// Multiple selection: ask the caller to choose nothing.
    Clear,
    /// Put keyboard focus (back) in the input.
    FocusInput,
    /// Scroll the list so this option is visible.
    ScrollIntoView(K),
    /// Say this through a polite live region (put it into words with [`Message::text`]).
    Announce(Message),
}

/// Decides whether an item matches the typed text.
pub type ItemFilter<'a, K> = &'a dyn Fn(&Item<K>, &str) -> bool;

/// Configuration and the caller-owned state, supplied every frame.
pub struct Props<'a, K> {
    /// All options, in display order.
    pub items: &'a [Item<K>],
    /// The sections of `items` (none for a flat list).
    pub sections: &'a [Section],
    /// The selected option's key (single selection).
    pub selected: Option<&'a K>,
    /// Multiple selection: is this option chosen? `selected` is then not used.
    pub multiple: Option<&'a dyn Fn(&K) -> bool>,
    /// Keep text that matches no option when the input loses focus.
    pub allow_custom_value: bool,
    /// The text is the value and the options only suggest one. `selected` and `multiple` must be
    /// `None`; read the value with [`Combobox::value`].
    pub free_text: bool,
    /// The list can be opened and looked through, but nothing can be chosen or typed.
    pub read_only: bool,
    /// More options are on their way.
    pub loading: bool,
    /// Free text: moving the highlight by keyboard shows its label in the input.
    pub inline: bool,
    /// Free text, with `inline` and `auto_highlight`: complete what is typed with the first match.
    pub complete_typing: bool,
    /// Highlight the first match while typing, so Enter picks it.
    pub auto_highlight: bool,
    /// Whether arrow keys wrap around.
    pub wrap: Wrap,
    /// How far Page Up / Page Down move.
    pub page_size: usize,
    /// Does an option's label match the typed text?
    pub filter: crate::collection::Filter<'a>,
    /// Does an option match the typed text, by more than its label? Used instead of `filter`.
    pub matches: Option<ItemFilter<'a, K>>,
    /// The items are the ones to show: they are the app's answer to [`Combobox::query`].
    pub given: bool,
    /// With `given`: options that may be chosen without being among `items`, for their names.
    pub known: &'a [Item<K>],
}

impl<'a, K> Props<'a, K> {
    /// Defaults: no custom values, no auto-highlight, arrows stop at the ends, pages of 10,
    /// word-contains filter.
    pub fn new(items: &'a [Item<K>], selected: Option<&'a K>) -> Self {
        Self {
            items,
            sections: &[],
            selected,
            multiple: None,
            allow_custom_value: false,
            free_text: false,
            read_only: false,
            loading: false,
            inline: false,
            complete_typing: false,
            auto_highlight: false,
            wrap: Wrap::Stop,
            page_size: 10,
            filter: &crate::collection::contains_words,
            matches: None,
            given: false,
            known: &[],
        }
    }
}

/// Where the highlight goes when the list opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Entry {
    Chosen,
    ChosenOrFirst,
    ChosenOrLast,
}

/// The combobox state machine.
#[derive(Clone, Debug)]
pub struct Combobox<K> {
    /// The input's text. The egui layer edits it in place, then sends [`Event::TextEdited`].
    pub text: String,
    open: Option<OpenReason>,
    highlighted: Option<K>,
    filtering: bool,
    /// A caret key dropped the highlight: no automatic one until the text changes.
    caret_moved: bool,
    /// Free text (from the props): an empty list doesn't show, unless it is being loaded.
    free_text: bool,
    loading: bool,
    /// What the user typed, while `text` shows a completion.
    typed: Option<String>,
    visible: Vec<usize>,
    /// The selection seen last frame; `None` until the first sync.
    last_selected: Option<Option<K>>,
    announced: Option<Message>,
    /// The highlight is the automatic one, not the user's.
    automatic: bool,
    /// The last edit added to the end of the text.
    inserted: bool,
    /// Opened before there was anything to highlight: where it goes when results arrive.
    entry: Option<Entry>,
    /// Results from the app: the chosen options as they were last seen, in the order they came up.
    chosen: Vec<Item<K>>,
}

impl<K> Default for Combobox<K> {
    fn default() -> Self {
        Self {
            text: String::new(),
            open: None,
            highlighted: None,
            filtering: false,
            caret_moved: false,
            free_text: false,
            loading: false,
            typed: None,
            visible: Vec::new(),
            last_selected: None,
            announced: None,
            automatic: false,
            inserted: false,
            entry: None,
            chosen: Vec::new(),
        }
    }
}

impl<K: Clone + PartialEq> Combobox<K> {
    /// Is the list open?
    pub fn is_open(&self) -> bool {
        self.open_reason().is_some()
    }

    /// Why the list is open.
    pub fn open_reason(&self) -> Option<OpenReason> {
        self.open.filter(|_| !self.free_text || self.loading || !self.visible.is_empty())
    }

    /// Free text: the value, which is the text without a completion that isn't accepted yet.
    pub fn value(&self) -> &str {
        self.typed.as_deref().unwrap_or(&self.text)
    }

    /// Where in the text a completion of what was typed starts, in characters. Select it from there,
    /// so that typing goes on in its place.
    pub fn completion(&self) -> Option<usize> {
        let typed = self.typed.as_ref()?;
        (self.inserted && self.automatic && self.text.starts_with(typed.as_str())).then(|| typed.chars().count())
    }

    /// What to search for: the typed text, or nothing while the whole list shows.
    pub fn query(&self) -> &str {
        if self.filtering {
            self.value()
        } else {
            ""
        }
    }

    /// Results from the app: the chosen options, in the order they came up.
    pub fn chosen(&self) -> &[Item<K>] {
        &self.chosen
    }

    /// The caller changed the text.
    pub fn set_value(&mut self, value: &str) {
        self.typed = None;
        self.inserted = false;
        self.text.clear();
        self.text.push_str(value);
    }

    /// The highlighted option (shown to AT as the active descendant).
    pub fn highlighted(&self) -> Option<&K> {
        self.highlighted.as_ref()
    }

    /// Indices into [`Props::items`] of the options to show, in order.
    pub fn visible(&self) -> &[usize] {
        &self.visible
    }

    /// The sections with an option to show, each with its range in [`Combobox::visible`]. Empty for
    /// a flat list.
    pub fn visible_sections(&self, props: &Props<'_, K>) -> Vec<Section> {
        // `visible` is in item order, so each section is one run of it.
        let at = |item: usize| self.visible.partition_point(|&i| i < item);
        let shown = props.sections.iter().map(|s| Section { title: s.title.clone(), range: at(s.range.start)..at(s.range.end) });
        shown.filter(|s| !s.range.is_empty()).collect()
    }

    /// Should the egui layer take this key away from the text input (and from egui's own focus
    /// handling)? Keys we don't take keep their usual meaning: Enter on a closed list submits a
    /// form, Escape with nothing to undo closes a dialog, Tab moves focus, Left/Right/Home/End move
    /// the caret. [`Key::Tab`] and [`Key::Caret`] are never taken but must still be sent; Enter
    /// with custom text, and with free text Enter and Escape, too (they call off a list that is waiting for suggestions).
    pub fn wants_key(&self, props: &Props<'_, K>, key: Key) -> bool {
        match key {
            Key::Down | Key::Up | Key::AltDown => true,
            Key::Enter if self.free_text || props.allow_custom_value => self.is_open() && self.highlighted.is_some(),
            Key::AltUp | Key::PageDown | Key::PageUp | Key::Enter => self.is_open(),
            Key::Escape => self.is_open() || self.text != self.revert_text(props),
            Key::Tab | Key::Caret => false,
        }
    }

    /// Bring the machine up to date with this frame's props. Call once per frame before sending
    /// events, and again after the caller has applied [`Effect::Select`].
    pub fn sync(&mut self, props: &Props<'_, K>, out: &mut Vec<Effect<K>>) {
        self.free_text = props.free_text;
        self.loading = props.loading;
        let selected = props.selected.cloned();
        self.remember_chosen(props);
        if !props.free_text && self.last_selected.as_ref() != Some(&selected) {
            // The selection changed (by us or by the caller): show its text.
            match self.label_of(props, selected.as_ref()) {
                Some(label) => self.text = label,
                // Cleared: empty the input, unless the user is typing or custom text is allowed.
                None if (!props.allow_custom_value || self.last_selected.is_none()) && !self.filtering => self.text.clear(),
                None => {}
            }
            self.last_selected = Some(selected);
            if !self.is_open() {
                self.filtering = false;
            }
        }
        self.refilter(props);

        // The highlight must point at a visible, enabled option.
        if let Some(h) = &self.highlighted {
            if self.position_of(props, h).is_none_or(|p| props.items[self.visible[p]].disabled) {
                self.highlighted = None;
                // Its completion goes with it.
                self.drop_completion();
            }
        }
        if self.is_open() && self.filtering && props.auto_highlight {
            if props.given && props.loading {
                // Still the answer to the text before: Enter must not choose from it unasked.
                if self.automatic {
                    self.highlighted = None;
                }
            } else if (self.highlighted.is_none() && !self.caret_moved) || (props.given && self.automatic && self.highlighted.is_some()) {
                self.highlight_first(props, out);
            }
        }

        if let Some(entry) = self.entry.take_if(|_| !self.visible.is_empty()) {
            if self.is_open() && self.highlighted.is_none() {
                self.enter(props, entry, out);
            }
        }
        self.complete_typed(props);

        if self.is_open() {
            // While loading, the count isn't the answer yet.
            let say = match self.visible.len() {
                0 if props.loading => Some(Message::Loading),
                _ if props.loading => None,
                n => Some(Message::OptionCount(n)),
            };
            if say.is_some() && self.announced != say {
                self.announced.clone_from(&say);
                out.extend(say.map(Effect::Announce));
            }
        } else {
            self.announced = None;
        }
    }

    /// Handle one event.
    pub fn send(&mut self, props: &Props<'_, K>, event: Event<K>, out: &mut Vec<Effect<K>>) {
        let len = self.visible.len();
        let moves = matches!(event, Event::Key(Key::Down | Key::Up | Key::PageDown | Key::PageUp));
        // Whatever the user does, they aren't waiting any more.
        self.entry = None;
        match event {
            Event::TextEdited | Event::TextInserted => {
                self.inserted = event == Event::TextInserted;
                self.filtering = true;
                self.caret_moved = false;
                self.accept();
                self.refilter(props);
                if self.text.is_empty() && props.multiple.is_none() && props.selected.is_some() {
                    out.push(Effect::Select(Change::new(None, SelectReason::Cleared)));
                }
                self.highlighted = None;
                if props.free_text && self.text.is_empty() {
                    self.close();
                    return;
                }
                self.open.get_or_insert(OpenReason::Typing);
                if props.auto_highlight {
                    self.highlight_first(props, out);
                }
            }
            Event::Key(Key::Down) | Event::Key(Key::Up) if !self.is_open() => {
                self.open_list(props, OpenReason::Arrow);
                self.enter(props, if event == Event::Key(Key::Down) { Entry::ChosenOrFirst } else { Entry::ChosenOrLast }, out);
            }
            Event::Key(Key::Down) => {
                let from = self.highlighted_position(props);
                let to = navigation::next(len, from, props.wrap, |p| self.disabled(props, p));
                self.highlight(props, to, out);
            }
            Event::Key(Key::Up) => {
                let from = self.highlighted_position(props);
                let to = navigation::prev(len, from, props.wrap, |p| self.disabled(props, p));
                self.highlight(props, to, out);
            }
            Event::Key(Key::AltDown) => {
                if !self.is_open() {
                    self.open_list(props, OpenReason::Arrow);
                }
            }
            Event::Key(Key::AltUp) => self.dismiss(props, out),
            Event::Key(Key::PageDown) => {
                let from = self.highlighted_position(props);
                let to = navigation::page_down(len, from, props.page_size, |p| self.disabled(props, p));
                self.highlight(props, to, out);
            }
            Event::Key(Key::PageUp) => {
                let from = self.highlighted_position(props);
                let to = navigation::page_up(len, from, props.page_size, |p| self.disabled(props, p));
                self.highlight(props, to, out);
            }
            Event::Key(Key::Enter) => {
                if let Some(key) = self.highlighted.clone() {
                    self.choose(props, key, SelectReason::Enter, out);
                } else {
                    self.commit(props, out);
                }
            }
            Event::Key(Key::Escape) => {
                self.close();
                self.drop_completion();
                self.revert(props);
            }
            Event::Key(Key::Tab) => {
                let chooses = self.is_open() && props.multiple.is_none() && !props.free_text && !props.read_only;
                if let Some(key) = self.highlighted.clone().filter(|_| chooses) {
                    self.choose(props, key, SelectReason::Tab, out);
                } else if self.open.is_some() {
                    self.commit(props, out);
                }
            }
            Event::Key(Key::Caret) | Event::TextPressed => {
                self.highlighted = None;
                self.caret_moved = true;
                self.inserted = false;
                self.accept();
            }
            Event::TriggerPressed => {
                if self.is_open() {
                    self.dismiss(props, out);
                } else {
                    self.open_list(props, OpenReason::Trigger);
                    self.enter(props, Entry::Chosen, out);
                }
                out.push(Effect::FocusInput);
            }
            Event::InputPressed => {
                if !self.is_open() {
                    self.open_list(props, OpenReason::Input);
                    self.enter(props, Entry::Chosen, out);
                }
            }
            Event::ClearPressed => {
                if !props.read_only {
                    self.typed = None;
                    self.text.clear();
                    self.filtering = false;
                    self.highlighted = None;
                    if props.multiple.is_some() {
                        out.push(Effect::Clear);
                    } else if props.selected.is_some() {
                        out.push(Effect::Select(Change::new(None, SelectReason::Cleared)));
                    } else if props.free_text {
                        // As when the text is deleted.
                        self.close();
                    }
                }
                out.push(Effect::FocusInput);
            }
            Event::OptionPressed(key, pointer) => {
                if self.is_enabled_visible(props, &key) {
                    self.choose(props, key, SelectReason::Option(pointer), out);
                }
                out.push(Effect::FocusInput);
            }
            Event::OptionHovered(key) | Event::OptionFocusRequested(key) => {
                if self.is_open() && self.is_enabled_visible(props, &key) && self.highlighted.as_ref() != Some(&key) {
                    if self.completion().is_some() {
                        // Of what is being typed, by another option (Ariakit). One the arrow keys
                        // brought stays (Base UI).
                        self.drop_completion();
                    }
                    self.highlighted = Some(key);
                    self.automatic = false;
                }
            }
            Event::Expand => {
                if !self.is_open() {
                    self.open_list(props, OpenReason::Assistive);
                }
            }
            Event::Collapse => self.dismiss(props, out),
            Event::Blur => {
                self.close();
                self.commit(props, out);
            }
        }
        if moves && props.inline && !props.read_only {
            self.complete(props);
        }
        self.refilter(props);
    }

    // ---- helpers ----

    fn refilter(&mut self, props: &Props<'_, K>) {
        let mut visible = std::mem::take(&mut self.visible);
        visible.clear();
        let query = if props.given { "" } else { self.query() };
        let matches = |item: &Item<K>| match props.matches {
            Some(matches) => matches(item, query),
            None => (props.filter)(&item.label, query),
        };
        visible.extend((0..props.items.len()).filter(|&i| query.is_empty() || matches(&props.items[i])));
        self.visible = visible;
    }

    /// Results from the app: keep the chosen options' names, which the next results may not hold.
    /// [`Combobox::sync`] does it too; call it before that to have [`Combobox::chosen`] sooner.
    pub fn remember<'i>(&mut self, items: impl Iterator<Item = &'i Item<K>>, chosen: impl Fn(&K) -> bool)
    where
        K: 'i,
    {
        self.chosen.retain(|i| chosen(&i.key));
        for item in items.filter(|i| chosen(&i.key)) {
            match self.chosen.iter_mut().find(|i| i.key == item.key) {
                Some(have) if have != item => have.clone_from(item),
                Some(_) => {}
                None => self.chosen.push(item.clone()),
            }
        }
    }

    fn remember_chosen(&mut self, props: &Props<'_, K>) {
        if !props.given || props.free_text {
            self.chosen.clear();
            return;
        }
        let shown = self.chosen.first().filter(|_| props.multiple.is_none()).map(|i| i.label.clone()).unwrap_or_default();
        // `items` come after `known`: they are the news.
        self.remember(props.known.iter().chain(props.items), |k| props.multiple.map_or(props.selected == Some(k), |f| f(k)));
        // The same option by a new name, or its name at last: unless the user is writing.
        if let Some(item) = self.chosen.first().filter(|_| props.multiple.is_none() && !self.filtering) {
            let same = self.last_selected.as_ref().is_some_and(|s| s.as_ref() == Some(&item.key));
            if same && item.label != shown && self.text == shown {
                self.text.clone_from(&item.label);
            }
        }
    }

    fn label_of(&self, props: &Props<'_, K>, key: Option<&K>) -> Option<String> {
        let key = key?;
        label_of(props, Some(key)).map(str::to_owned).or_else(|| self.chosen.iter().find(|i| &i.key == key).map(|i| i.label.clone()))
    }

    /// Highlight where the list opens, or remember to when it is still empty.
    fn enter(&mut self, props: &Props<'_, K>, entry: Entry, out: &mut Vec<Effect<K>>) {
        let len = self.visible.len();
        let to = self.chosen_position(props).or_else(|| match entry {
            Entry::Chosen => None,
            Entry::ChosenOrFirst => navigation::first(len, |p| self.disabled(props, p)),
            Entry::ChosenOrLast => navigation::last(len, |p| self.disabled(props, p)),
        });
        self.highlight(props, to, out);
        self.entry = (to.is_none() && !props.free_text && len == 0).then_some(entry);
    }

    fn highlight_first(&mut self, props: &Props<'_, K>, out: &mut Vec<Effect<K>>) {
        self.highlight(props, navigation::first(self.visible.len(), |p| self.disabled(props, p)), out);
        self.automatic = true;
    }

    fn disabled(&self, props: &Props<'_, K>, position: usize) -> bool {
        props.items[self.visible[position]].disabled
    }

    fn position_of(&self, props: &Props<'_, K>, key: &K) -> Option<usize> {
        self.visible.iter().position(|&i| &props.items[i].key == key)
    }

    /// Free text: show the highlighted option's label in the input.
    fn complete(&mut self, props: &Props<'_, K>) {
        if let Some(label) = label_of(props, self.highlighted.as_ref()) {
            let typed = std::mem::replace(&mut self.text, label.to_owned());
            self.typed.get_or_insert(typed);
        }
    }

    /// Free text: complete what is being typed with the automatic highlight's label.
    fn complete_typed(&mut self, props: &Props<'_, K>) {
        if !(props.complete_typing && props.auto_highlight && self.inserted && self.is_open()) || (self.highlighted.is_some() && !self.automatic) {
            return;
        }
        let typed = self.value();
        let rest = label_of(props, self.highlighted.as_ref()).and_then(|label| rest_of(label, typed)).filter(|r| !typed.is_empty() && !r.is_empty());
        match rest {
            Some(rest) => {
                let typed = typed.to_owned();
                self.text.clear();
                self.text.push_str(&typed);
                self.text.push_str(rest);
                self.typed = Some(typed);
            }
            None => self.drop_completion(),
        }
    }

    /// The completion shown, if any, is the text from now on.
    fn accept(&mut self) {
        self.typed = None;
    }

    fn drop_completion(&mut self) {
        if let Some(typed) = self.typed.take() {
            self.text = typed;
        }
    }

    /// Where the list opens: the selected option, the first chosen one, or the one the free text
    /// names, if it can be highlighted.
    fn chosen_position(&self, props: &Props<'_, K>) -> Option<usize> {
        let at = match props.multiple {
            Some(chosen) => (0..self.visible.len()).find(|&p| !self.disabled(props, p) && chosen(&props.items[self.visible[p]].key)),
            None if props.free_text => (0..self.visible.len()).find(|&p| props.items[self.visible[p]].label == self.text),
            None => props.selected.and_then(|k| self.position_of(props, k)),
        };
        at.filter(|&p| !self.disabled(props, p))
    }

    fn highlighted_position(&self, props: &Props<'_, K>) -> Option<usize> {
        self.highlighted.as_ref().and_then(|k| self.position_of(props, k))
    }

    fn is_enabled_visible(&self, props: &Props<'_, K>, key: &K) -> bool {
        self.position_of(props, key).is_some_and(|p| !self.disabled(props, p))
    }

    fn highlight(&mut self, props: &Props<'_, K>, position: Option<usize>, out: &mut Vec<Effect<K>>) {
        let key = position.map(|p| props.items[self.visible[p]].key.clone());
        if key.is_some() && key != self.highlighted {
            out.push(Effect::ScrollIntoView(key.clone().unwrap()));
        }
        if key.is_some() {
            self.highlighted = key;
            self.automatic = false;
        }
    }

    fn open_list(&mut self, props: &Props<'_, K>, reason: OpenReason) {
        self.open = Some(reason);
        self.filtering = false; // opened on purpose: show everything
        self.refilter(props);
    }

    fn close(&mut self) {
        self.open = None;
        self.highlighted = None;
    }

    /// Closed by its trigger, Alt+Up or an assistive technology. In a multiple list the text was
    /// only a search, so it goes too; with free text a completion is accepted.
    fn dismiss(&mut self, props: &Props<'_, K>, out: &mut Vec<Effect<K>>) {
        if props.multiple.is_some() || props.free_text {
            self.commit(props, out);
        } else {
            self.close();
        }
    }

    fn choose(&mut self, props: &Props<'_, K>, key: K, reason: SelectReason, out: &mut Vec<Effect<K>>) {
        if props.read_only {
            return;
        }
        if props.multiple.is_some() {
            out.push(Effect::Toggle(Change::new(key.clone(), reason)));
            self.highlighted = Some(key.clone());
            if self.filtering {
                // The whole list is back: the option isn't where it was.
                self.text.clear();
                self.filtering = false;
                out.push(Effect::ScrollIntoView(key));
            }
            return;
        }
        if let Some(label) = label_of(props, Some(&key)) {
            self.text = label.to_owned();
            self.accept();
        }
        if props.selected != Some(&key) {
            out.push(Effect::Select(Change::new(Some(key), reason)));
        }
        self.filtering = false;
        self.close();
    }

    /// Leaving the input or Enter without a highlight: keep custom text if allowed, else put back
    /// the selected option's text.
    fn commit(&mut self, props: &Props<'_, K>, out: &mut Vec<Effect<K>>) {
        self.close();
        self.accept();
        if props.free_text {
            return;
        }
        if !props.allow_custom_value {
            self.revert(props);
            return;
        }
        self.filtering = false;
        if props.selected.is_some() && !props.read_only && self.text != self.revert_text(props) {
            out.push(Effect::Select(Change::new(None, SelectReason::Custom)));
        }
    }

    fn revert(&mut self, props: &Props<'_, K>) {
        self.text = self.revert_text(props);
        self.filtering = false;
    }

    /// The text Escape puts back: the selected option's label, or the typed text when custom
    /// values are allowed and nothing is selected.
    fn revert_text(&self, props: &Props<'_, K>) -> String {
        match self.label_of(props, props.selected) {
            Some(label) => label,
            None if props.allow_custom_value || props.free_text => self.text.clone(),
            None => String::new(),
        }
    }
}

/// What follows `start` in `label`, if it starts with it whatever the case and accents.
fn rest_of<'a>(label: &'a str, start: &str) -> Option<&'a str> {
    let mut rest = label.chars();
    for c in start.chars() {
        // As the default filter: "cafe" finds "Café".
        let same = |l: char| l == c || folded(l.encode_utf8(&mut [0; 4])) == folded(c.encode_utf8(&mut [0; 4]));
        if !rest.next().is_some_and(same) {
            return None;
        }
    }
    Some(rest.as_str())
}

fn label_of<'a, K: PartialEq>(props: &Props<'a, K>, key: Option<&K>) -> Option<&'a str> {
    let key = key?;
    props.items.iter().find(|i| &i.key == key).map(|i| i.label.as_str())
}

#[cfg(test)]
mod tests;
