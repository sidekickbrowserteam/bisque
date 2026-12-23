//! Select: a button that shows the chosen option and opens a list to choose another (APG
//! select-only combobox; React Aria `Select`; Base UI `Select`).
//!
//! - The **trigger** has role `combobox`, the chosen option as its value and `aria-haspopup`
//!   `listbox`. Enter, Space, Down, Up, Home, End or a press open the list. Typing on it chooses
//!   without opening, as a native select does.
//! - The **popup** is an [`Overlay`] holding a [`ListBox`], which takes keyboard focus while it is
//!   open. Keys pressed while it opens are not lost.
//! - **Single**: choosing closes, also when the option was chosen already. Tab and Alt+Up choose
//!   the current option; Escape and a press outside change nothing.
//! - **Multiple**: the list stays open.
//! - **Mouse**: opens on the way down, so press, drag to an option and release chooses it; released
//!   anywhere else it closes, on the trigger it stays open.
//! - **[`Select::search`]** puts a field above the list that holds the focus: typing leaves only the
//!   options that match, the first of them current; the arrows, Enter and Tab stay the list's.
//! - The popup is at least as wide as the trigger and only as high as there is room for.

use std::hash::Hash;
use std::sync::Arc;

use bisque_core::collection::{contains_words, Filter};
use bisque_core::layer::DismissReason;
use bisque_core::listbox::Entry;
use bisque_core::locale::Message;
use bisque_core::position::Placement;
use bisque_core::press::PressConfig;
use bisque_core::typeahead::Typeahead;
use bisque_core::{Collection, Item, PointerType, Selection, SelectionConfig};
use egui::accesskit::{self, Role};
use egui::{Context, Event, EventFilter, Frame, Id, Key, Response, TextEdit, Ui};

use crate::listbox::{Heading, InPopup, ListBox, ListOptionState};
use crate::Overlay;

/// What the trigger looks like right now, for painting.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectState {
    /// The chosen option's label (several joined with commas), or the placeholder.
    pub text: String,
    /// Nothing is chosen: `text` is the placeholder.
    pub placeholder: bool,
    /// How many options are chosen.
    pub count: usize,
    /// The list is open.
    pub open: bool,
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
}

/// What [`Select::show`] returns.
#[derive(Debug)]
pub struct SelectOutput {
    /// The trigger's response.
    pub response: Response,
    /// The choice changed this frame (already written to your value), and how.
    pub changed: Option<PointerType>,
    /// The list is open.
    pub open: bool,
    /// The list closed this frame because of this, without a choice.
    pub dismissed: Option<DismissReason>,
}

enum Value<'a, K: Eq + Hash> {
    Single(&'a mut Option<K>),
    Multiple(&'a mut Selection<K>),
}

/// Lays out the search field, and returns its response.
type Search<'a> = Box<dyn FnOnce(&mut Ui, TextEdit<'_>) -> Response + 'a>;

/// Shows that no option matches.
type NoMatch<'a> = Box<dyn FnOnce(&mut Ui, &str) + 'a>;

/// A headless select. See the module docs.
pub struct Select<'a, K: Eq + Hash> {
    label: String,
    items: &'a Collection<K>,
    value: Value<'a, K>,
    placeholder: String,
    disabled: bool,
    keep_open: Option<bool>,
    wrap: bool,
    placement: Placement,
    gap: f32,
    width: Option<f32>,
    row_height: f32,
    max_height: f32,
    frame: Frame,
    heading: Option<Heading<'a>>,
    search: Option<Search<'a>>,
    no_match: Option<NoMatch<'a>>,
    filter: Option<Filter<'a>>,
}

#[derive(Clone)]
struct Mem<K> {
    open: bool,
    /// Where the list starts; until it has been laid out once.
    entry: Option<Entry>,
    armed: bool,
    typeahead: Typeahead,
    /// The list's current option last frame (Tab chooses it).
    active: Option<K>,
    frame: u64,
    find: Find<K>,
}

/// The search field's part.
#[derive(Clone)]
struct Find<K> {
    query: String,
    /// The options that match it, last frame.
    found: Option<Arc<Collection<K>>>,
    composing: bool,
    /// Keys that came after one of the list's in the same frame: they act on what it did.
    later: Vec<Event>,
    /// Bring the current option into view: the whole list is back.
    reveal: bool,
    /// The highest the popup was, and whether it is above the trigger.
    height: f32,
    above: bool,
    /// A finger opened it: no on-screen keyboard until the field is tapped or a key is pressed.
    touch: bool,
}

impl<K> Default for Find<K> {
    fn default() -> Self {
        Self { query: String::new(), found: None, composing: false, later: Vec::new(), reveal: false, height: 0.0, above: false, touch: false }
    }
}

impl<'a, K> Select<'a, K>
where
    K: Clone + Eq + Hash + std::fmt::Debug + Send + Sync + 'static,
{
    fn of(label: impl Into<String>, items: &'a Collection<K>, value: Value<'a, K>) -> Self {
        Self {
            label: label.into(),
            items,
            value,
            placeholder: String::new(),
            disabled: false,
            keep_open: None,
            wrap: false,
            placement: Placement::BOTTOM_START,
            gap: 4.0,
            width: None,
            row_height: 24.0,
            max_height: 300.0,
            frame: Frame::NONE,
            heading: None,
            search: None,
            no_match: None,
            filter: None,
        }
    }

    /// A select named `label` choosing one of `items`.
    pub fn single(label: impl Into<String>, items: &'a Collection<K>, value: &'a mut Option<K>) -> Self {
        Self::of(label, items, Value::Single(value))
    }

    /// A select named `label` choosing any number of `items`.
    pub fn multiple(label: impl Into<String>, items: &'a Collection<K>, value: &'a mut Selection<K>) -> Self {
        Self::of(label, items, Value::Multiple(value))
    }

    /// What to show while nothing is chosen.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// Can't be used.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether choosing leaves the list open (default: only with multiple selection).
    pub fn keep_open(mut self, keep_open: bool) -> Self {
        self.keep_open = Some(keep_open);
        self
    }

    /// Let the arrow keys go round at the ends (default off, as the APG).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Where the list opens (default below, start-aligned), and the gap to the trigger.
    pub fn placement(mut self, placement: Placement, gap: f32) -> Self {
        self.placement = placement;
        self.gap = gap;
        self
    }

    /// The popup's width (default: the trigger's).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The height of one option (default 24) and the most the list may take (default 300).
    pub fn rows(mut self, row_height: f32, max_height: f32) -> Self {
        self.row_height = row_height;
        self.max_height = max_height;
        self
    }

    /// The popup's background, border and margin (default: nothing is drawn).
    pub fn frame(mut self, frame: Frame) -> Self {
        self.frame = frame;
        self
    }

    /// Draw the headings of a collection with sections, as [`ListBox::heading`].
    pub fn heading(mut self, heading: impl FnMut(&mut Ui, &str) + 'a) -> Self {
        self.heading = Some(Box::new(heading));
        self
    }

    /// Put a search field above the options (Base UI's Combobox with its input in the popup). Lay
    /// it out with `field`, which gets a [`TextEdit`] to add: give it your hint, frame and font,
    /// and put what you like around it.
    ///
    /// ```ignore
    /// Select::single("Country", &countries, &mut country).search(|ui, edit| ui.add(edit.hint_text("Find")))
    /// ```
    pub fn search(mut self, field: impl FnOnce(&mut Ui, TextEdit<'_>) -> Response + 'a) -> Self {
        self.search = Some(Box::new(field));
        self
    }

    /// What shows when no option matches the search (default: the locale's "No results.", weak).
    pub fn no_match(mut self, show: impl FnOnce(&mut Ui, &str) + 'a) -> Self {
        self.no_match = Some(Box::new(show));
        self
    }

    /// Replace the filter of the search (default: every typed word appears in the label, ignoring
    /// case and accents).
    pub fn filter(mut self, filter: Filter<'a>) -> Self {
        self.filter = Some(filter);
        self
    }

    /// Show the trigger with `trigger` and, while open, each option in view with `option` (call
    /// every frame).
    pub fn show(self, ui: &mut Ui, trigger: impl FnOnce(&mut Ui, &SelectState), option: impl FnMut(&mut Ui, &Item<K>, &ListOptionState)) -> SelectOutput {
        let Select {
            label,
            items,
            mut value,
            placeholder,
            disabled,
            keep_open,
            wrap,
            placement,
            gap,
            width,
            row_height,
            max_height,
            frame,
            heading,
            search,
            no_match,
            filter,
        } = self;
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::select", &label));
        let mem_id = id.with("memory");
        let mut m = load::<K>(&ctx, mem_id);
        let single = matches!(value, Value::Single(_));
        let enabled = !disabled && ui.is_enabled();
        let mut changed = None;
        let was_open = m.open;

        // Nothing to choose from: nothing to open (React Aria).
        let mut open = m.open && enabled && !items.is_empty();
        let focused = enabled && ctx.memory(|mm| mm.has_focus(id));
        if open && single && tab_pressed(&ctx) {
            // Tab leaves with the current option (APG); the overlay closes as focus moves on.
            if let (Value::Single(v), Some(k)) = (&mut value, m.active.take()) {
                let usable = items.item(&k).is_some_and(|i| !i.disabled);
                if usable && v.as_ref() != Some(&k) {
                    **v = Some(k);
                    changed = Some(PointerType::Keyboard);
                }
            }
        }
        if !open && focused && !items.is_empty() {
            let v = if let Value::Single(v) = &mut value { Some(&mut **v) } else { None };
            let (entry, typed) = closed_keys(&ctx, &mut m.typeahead, items, v);
            if typed {
                changed = Some(PointerType::Keyboard);
            }
            if entry.is_some() {
                open = true;
                m.entry = entry;
            }
        }

        let (text, count) = match &value {
            Value::Single(v) => v.as_ref().and_then(|k| items.item(k)).map_or((String::new(), 0), |i| (i.label.clone(), 1)),
            Value::Multiple(s) => {
                let labels: Vec<&str> = s.keys_in_order(items, &SelectionConfig::MULTIPLE).filter_map(|k| items.item(k)).map(|i| i.label.as_str()).collect();
                (labels.join(", "), labels.len())
            }
        };
        let shown_text = if count == 0 { placeholder.clone() } else { text.clone() };
        let state = |c: crate::ControlState, _| SelectState {
            text: shown_text,
            placeholder: count == 0,
            count,
            open: was_open,
            hovered: c.hovered,
            pressed: c.pressed,
            focused: c.focused,
            focus_visible: c.focus_visible,
            disabled: c.disabled,
        };
        // While the list is open its keys are the list's, also before it has taken focus.
        let config = if open { PressConfig { enter: false, space: false, ..PressConfig::BUTTON } } else { PressConfig::BUTTON };
        let shown = crate::control::show_with_id(ui, id, disabled, true, config, state, trigger);
        let response = shown.response;

        if enabled && !items.is_empty() {
            let touch = ctx.input(|i| i.any_touches());
            if crate::press::is_over(&response) && crate::press::primary_down_plain(&ctx) && !touch {
                // A mouse press toggles at once; its release must not toggle back.
                open = !open;
                m.armed = open;
                m.entry = Some(Entry::SelectedOrFirst);
            } else {
                let how = shown.activated.filter(|p| !matches!(p, PointerType::Mouse | PointerType::Pen));
                let how = how.or_else(|| crate::expand_requested(&ctx, id, open).then_some(PointerType::Virtual));
                if let Some(how) = how {
                    open = !open;
                    m.entry = Some(Entry::SelectedOrFirst);
                    m.find.touch = how == PointerType::Touch;
                    if how == PointerType::Keyboard {
                        take_opening_key(&ctx);
                    }
                }
            }
        }
        if open != was_open {
            m.typeahead.reset();
            ctx.request_repaint();
        }

        let popup_width = (width.unwrap_or(response.rect.width()) - frame.total_margin().sum().x).max(row_height);
        let screen = crate::position::from_core(crate::position::boundary(&ctx));
        let searches = search.is_some();
        let field_id = id.with("search");
        let room = (screen.bottom() - response.rect.bottom()).max(response.rect.top() - screen.top())
            - gap
            - bisque_core::position::POPUP_PADDING
            - frame.total_margin().sum().y;
        // Focus "home": on the trigger, or nowhere (a click on the trigger drops it).
        let home = ctx.memory(|mm| mm.focused()).is_none_or(|f| f == id);
        let mut in_popup = InPopup { entry: m.entry, home: home && !searches, armed: m.armed, field: searches.then_some(field_id), reveal: false };
        let find = &mut m.find;
        let mut laid_out = false;
        // The popup's list is no item of a toolbar the trigger is in.
        crate::rove::suspend(&ctx);
        let popup = Overlay::popover(id.with("popup"), &mut open);
        let popup = if searches { popup.label(label.as_str()) } else { popup.role(Role::GenericContainer) };
        let out = popup
            .focus(bisque_core::focus_scope::FocusScopeConfig { auto_focus: false, ..bisque_core::focus_scope::FocusScopeConfig::POPUP })
            .trigger(&response)
            .final_focus(id)
            .anchor(response.rect, placement, gap)
            .show(&ctx, |ui, state| {
                if !state.open {
                    return None;
                }
                laid_out = ui.is_visible();
                frame
                    .show(ui, |ui| {
                        ui.set_width(popup_width);
                        let top = ui.cursor().top();
                        // Above the trigger the field would move with every option that goes.
                        if find.above {
                            ui.set_min_height(find.height);
                        }
                        let mut used = 0.0;
                        let found;
                        let whole = items;
                        let mut items = items;
                        if let Some(field) = search {
                            if search_field(ui, field_id, find, home, field) {
                                // The best match, or without a search where it opened.
                                in_popup.entry = Some(if find.query.is_empty() { Entry::SelectedOrFirst } else { Entry::First });
                            }
                            used = ui.cursor().top() - top;
                            in_popup.reveal = std::mem::take(&mut find.reveal);
                            if !find.query.is_empty() {
                                let filter: Filter<'_> = filter.unwrap_or(&contains_words);
                                found = items.filter(|i| filter(&i.label, &find.query), find.found.take());
                                find.found = Some(found.clone());
                                items = &found;
                            }
                            if in_popup.entry.is_some() && was_open {
                                let said = Message::OptionCount(items.len()).text(crate::locale(ui.ctx()).text());
                                crate::host::announce(ui.ctx(), said, bisque_core::announce::Politeness::Polite);
                            }
                            if items.is_empty() {
                                let text = crate::locale(ui.ctx()).text().no_results().into_owned();
                                ui.scope(|ui| {
                                    ui.set_min_height(row_height);
                                    match no_match {
                                        Some(show) => show(ui, &text),
                                        None => drop(ui.weak(&text)),
                                    }
                                });
                                find.height = find.height.max(ui.min_rect().height());
                                return None;
                            }
                        }
                        // The list gets what the field leaves of the room.
                        let max_height = max_height.min(room - used).max(row_height);
                        // Chosen options the search hides stay chosen.
                        let mut all = Selection::new();
                        let mut list = match &mut value {
                            Value::Single(v) => ListBox::single(label.as_str(), items, v).disallow_empty(true),
                            Value::Multiple(s) if s.is_all() && !find.query.is_empty() => {
                                all = Selection::from_keys(s.keys_in_order(whole, &SelectionConfig::MULTIPLE).cloned());
                                ListBox::multiple(label.as_str(), items, &mut all)
                            }
                            Value::Multiple(s) => ListBox::multiple(label.as_str(), items, s),
                        };
                        if let Some(h) = heading {
                            list = list.heading(h);
                        }
                        let list = list.wrap(wrap).in_popup(in_popup).show_rows(ui, row_height, max_height, option);
                        if let Value::Multiple(s) = &mut value {
                            if s.is_all() && list.changed.is_some() && !find.query.is_empty() {
                                **s = all;
                            }
                        }
                        find.height = find.height.max(ui.min_rect().height());
                        Some(list)
                    })
                    .inner
            });
        crate::rove::resume(&ctx);

        if let Some(rect) = out.rect.filter(|_| searches) {
            m.find.above = rect.center().y < response.rect.center().y;
        }
        let mut list_id = None;
        m.active = None;
        if let Some(list) = out.inner.flatten() {
            m.entry = None;
            m.active = list.active;
            list_id = laid_out.then_some(list.response.id);
            changed = list.changed.or(changed);
            if list.changed.is_some() && !m.find.query.is_empty() {
                // On to the next one: the whole list is back, at the option just chosen.
                m.find.query.clear();
                m.find.reveal = true;
            }
            if list.pressed.is_some() && !keep_open.unwrap_or(!single) {
                open = false;
            }
        }
        if m.armed && ctx.input(|i| i.pointer.any_released()) {
            m.armed = false;
            let over = |r: egui::Rect| ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| r.contains(p));
            if !over(response.rect.expand(crate::press::NEAR)) && !out.rect.is_some_and(over) {
                // Pressed, dragged away and let go: never mind (Base UI).
                open = false;
            }
        }
        if !open {
            m.armed = false;
            m.entry = None;
            m.active = None;
            m.find = Find::default();
        }
        if open != was_open || changed.is_some() {
            ctx.request_repaint();
        }

        crate::a11y(&ctx, id, |n| {
            n.set_role(Role::ComboBox);
            n.set_label(label.as_str());
            if count > 0 {
                n.set_value(text.as_str());
            } else if !placeholder.is_empty() {
                n.set_placeholder(placeholder.as_str());
            }
            n.set_has_popup(if searches { accesskit::HasPopup::Dialog } else { accesskit::HasPopup::Listbox });
            // Offered with no options too, as Click is: a node with an expanded state must.
            crate::write_expanded(n, open, enabled);
            let popup = if searches { out.node_id } else { list_id };
            if let Some(popup) = popup.filter(|_| open) {
                n.push_controlled(popup.accesskit_id());
            }
        });
        if let Some(list) = list_id.filter(|_| searches && open) {
            crate::a11y(&ctx, field_id, |n| n.push_controlled(list.accesskit_id()));
        }
        m.open = open;
        ctx.data_mut(|d| d.insert_temp(mem_id, m));
        SelectOutput { response, changed, open, dismissed: out.dismissed }
    }
}

fn load<K: Clone + Send + Sync + 'static>(ctx: &Context, id: Id) -> Mem<K> {
    let frame = ctx.cumulative_frame_nr();
    let mut m = ctx.data(|d| d.get_temp::<Mem<K>>(id)).unwrap_or(Mem {
        open: false,
        entry: None,
        armed: false,
        typeahead: Typeahead::default(),
        active: None,
        frame,
        find: Find::default(),
    });
    if m.frame + 1 < frame {
        // Not shown last frame: whatever it is in went away, and the list with it.
        m.open = false;
        m.armed = false;
        m.entry = None;
    }
    m.frame = frame;
    m
}

/// The search field: returns whether its text changed. The keys the list uses are taken before the
/// field sees them and put back for the list.
fn search_field<K>(ui: &mut Ui, id: Id, find: &mut Find<K>, home: bool, field: Search<'_>) -> bool {
    let Find { query, composing, later, touch, .. } = find;
    let ctx = ui.ctx().clone();
    let focused = ctx.memory(|m| m.has_focus(id));
    if !later.is_empty() {
        let first = std::mem::take(later);
        ctx.input_mut(|i| drop(i.events.splice(0..0, first)));
    }
    let busy = crate::composing(&ctx, composing);
    let typed = |e: &Event| matches!(e, Event::Key { pressed: true, .. } | Event::Text(_) | Event::Paste(_) | Event::Ime(_));
    let passes = |e: &Event| matches!(e, Event::Key { key: Key::Escape | Key::Tab, .. });
    if busy {
        // They choose among the candidates, and would move the caret out of the composition.
        ctx.input_mut(|i| i.events.retain(|e| !matches!(e, Event::Key { pressed: true, .. })));
    }
    let mut keys = Vec::new();
    if (focused && !busy) || (home && !focused) {
        ctx.input_mut(|i| {
            i.events.retain(|e| {
                if !typed(e) || passes(e) {
                    return true;
                }
                if !focused || (!keys.is_empty() && !is_list_key(e)) || !later.is_empty() {
                    // Without focus yet, or after a key of the list: next frame.
                    later.push(e.clone());
                    return false;
                }
                if is_list_key(e) {
                    keys.push(e.clone());
                    return false;
                }
                true
            });
        });
    }
    let before = query.clone();
    let edit = TextEdit::singleline(query).id(id).return_key(None::<egui::KeyboardShortcut>).desired_width(f32::INFINITY).event_filter(EventFilter {
        horizontal_arrows: true,
        vertical_arrows: true,
        escape: true,
        ..Default::default()
    });
    let response = field(ui, edit);
    if home && !focused && ui.is_visible() && (!*touch || !later.is_empty()) {
        ctx.memory_mut(|m| m.request_focus(id));
    }
    let name = crate::locale(&ctx).text().search().into_owned();
    crate::a11y(&ctx, id, |n| {
        n.set_role(Role::SearchInput);
        n.set_label(name);
        n.set_auto_complete(accesskit::AutoComplete::List);
        n.set_bounds(crate::bounds(response.rect));
    });
    // What the field used isn't the list's too.
    if focused {
        ctx.input_mut(|i| {
            i.events.retain(|e| {
                !matches!(e, Event::Text(_))
                    && !matches!(e, Event::Key { key, pressed: true, modifiers, .. } if LIST_KEYS.contains(key) && (*key != Key::A || modifiers.command))
            });
            i.events.extend(keys);
        });
    }
    if !later.is_empty() {
        ctx.request_repaint();
    }
    *query != before
}

/// Keys the list acts on when it has the focus itself.
const LIST_KEYS: [Key; 9] = [Key::ArrowDown, Key::ArrowUp, Key::PageDown, Key::PageUp, Key::Enter, Key::Home, Key::End, Key::Space, Key::A];

/// Is this key the list's, though the search field has the focus?
fn is_list_key(e: &Event) -> bool {
    let Event::Key { key, pressed: true, modifiers: m, .. } = e else { return false };
    let plain = !(m.ctrl || m.command || m.shift);
    match key {
        Key::ArrowUp => plain,
        Key::ArrowDown | Key::PageDown | Key::PageUp | Key::Enter => plain && !m.alt,
        _ => false,
    }
}

fn tab_pressed(ctx: &Context) -> bool {
    ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Key { key: Key::Tab, pressed: true, modifiers: m, .. } if !m.ctrl && !m.alt && !m.command)))
}

/// Keys on the closed trigger: where the list opens, if it does, and whether typing chose
/// something. Keys after the one that opens it are left for the list.
fn closed_keys<K: Clone + Eq + Hash>(ctx: &Context, search: &mut Typeahead, items: &Collection<K>, mut value: Option<&mut Option<K>>) -> (Option<Entry>, bool) {
    let (events, now, mut held) = ctx.input(|i| (i.events.clone(), i.time, i.modifiers));
    let (mut entry, mut typed) = (None, false);
    let mut used = Vec::new();
    let mut type_char = |search: &mut Typeahead, ch: char, value: &mut Option<K>| {
        let from = value.as_ref().and_then(|k| items.index_of(k));
        let found = search.type_char(ch, now, from, items.len(), |i| items.items()[i].label.as_str(), |i| items.is_disabled(i));
        if let Some(i) = found.filter(|i| Some(*i) != from) {
            *value = Some(items.items()[i].key.clone());
            typed = true;
        }
    };
    for (at, event) in events.iter().enumerate() {
        match event {
            Event::Key { key, pressed: true, modifiers: m, .. } => {
                held = *m;
                if m.ctrl || m.command || m.shift {
                    continue;
                }
                entry = match key {
                    Key::ArrowDown => Some(Entry::SelectedOrFirst),
                    Key::ArrowUp => Some(Entry::SelectedOrLast),
                    Key::Home if !m.alt => Some(Entry::First),
                    Key::End if !m.alt => Some(Entry::Last),
                    _ => None,
                };
                if entry.is_some() {
                    used.push(at);
                    break;
                }
                match (key, value.as_deref_mut()) {
                    (Key::Space, Some(v)) if !m.alt && search.is_searching(now) => {
                        type_char(search, ' ', v);
                        used.push(at);
                    }
                    // The trigger opens the list; what follows is the list's.
                    (Key::Space | Key::Enter, _) => break,
                    _ => {}
                }
            }
            Event::Text(t) if !(held.ctrl || held.alt || held.command || held.mac_cmd) => {
                if let Some(v) = value.as_deref_mut() {
                    for ch in t.chars().filter(|c| *c != ' ') {
                        type_char(search, ch, v);
                    }
                    used.push(at);
                }
            }
            _ => {}
        }
    }
    remove(ctx, &used);
    (entry, typed)
}

/// The key that opened the list through the trigger (on its release, as every button) isn't also
/// the list's first key. Keys after it are.
fn take_opening_key(ctx: &Context) {
    let used: Vec<usize> = ctx.input(|i| {
        let press_key = |e: &Event| matches!(e, Event::Key { key: Key::Enter | Key::Space, .. });
        let release = i.events.iter().position(|e| press_key(e) && matches!(e, Event::Key { pressed: false, .. }));
        (0..release.map_or(0, |r| r + 1)).filter(|&n| press_key(&i.events[n])).collect()
    });
    remove(ctx, &used);
}

fn remove(ctx: &Context, used: &[usize]) {
    if !used.is_empty() {
        let mut at = 0..;
        ctx.input_mut(|i| i.events.retain(|_| !used.contains(&at.next().unwrap_or(usize::MAX))));
    }
}
