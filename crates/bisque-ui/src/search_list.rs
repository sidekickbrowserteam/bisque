//! SearchList: a search field over a list that is always there, as in a command palette or a
//! launcher (React Aria `Autocomplete` around a `ListBox`, cmdk, Ariakit's `Combobox` with a
//! `ComboboxList`). Typing narrows the list down, and the focus stays in the field.
//!
//! - The name: [`crate::Autocomplete`] is a text field with suggestions in a popup. This one has no
//!   popup, and its text is a search, not a value.
//! - The **text** is yours. An option chosen doesn't change it: clear it when
//!   [`SearchListOutput::chosen`] says so, or keep it.
//! - The **field** has role `searchbox` and the current option as its `aria-activedescendant`; it controls
//!   the list. Up, Down, Page Up, Page Down, Home, End and Enter are the list's, everything else the
//!   text's. Escape clears the text; without one it is left for what is around it, as are all keys
//!   with modifiers and Enter when there is nothing to choose.
//! - An option isn't selected, it does something: [`SearchListOutput::chosen`], or
//!   [`SearchListOutput::second`] with Ctrl.
//! - **The current option** is the first one, the best match, and stays the first when other results
//!   arrive, until the user moves to another. That one stays current wherever it goes in the results; if it
//!   goes away, the option in its place is current. A new text starts at the first again.
//! - [`SearchList::filtered`]`(false)`: the options are your own results, in your order, also when they
//!   arrive later. Say [`SearchList::loading`] while they don't answer the text yet: the options
//!   there are stay, and an Enter waits for the answer.
//! - Field and list keep their place and size whatever is found. Only the rows in view are laid out,
//!   and the options are gone through only when the text or the [`Collection`] is another one: keep yours
//!   between frames.

use std::hash::Hash;
use std::sync::Arc;

use bisque_core::announce::Politeness;
use bisque_core::collection::contains_words;
use bisque_core::combobox::ItemFilter;
use bisque_core::listbox::Entry;
use bisque_core::locale::Message;
use bisque_core::{Collection, Item, PointerType};
use egui::{Context, Event, Key, Response, Sense, TextEdit, Ui, UiBuilder};

use crate::listbox::{Heading, InPopup, ListBox, ListOptionState};

/// The number of results is said this long after it last changed (seconds), not while typing.
const SAY_AFTER: f64 = 0.5;

/// An Enter waits this long for the answer to the text (seconds). Later it would surprise.
const ENTER_WAITS: f64 = 1.0;

/// What [`SearchList::show`] returns.
#[derive(Debug)]
pub struct SearchListOutput<K> {
    /// The field's response. `changed()` says that the user changed the text, also with Escape.
    pub response: Response,
    /// Run this option's action: Enter, a press, or an assistive technology.
    pub chosen: Option<(K, PointerType)>,
    /// Run its second action, with [`SearchList::second_action`]: Ctrl+Enter (Cmd on a Mac), or a press
    /// with Ctrl.
    pub second: Option<(K, PointerType)>,
    /// The current option, for showing more about it.
    pub active: Option<K>,
}

/// Shows that there is nothing.
type NoMatch<'a> = Box<dyn FnOnce(&mut Ui, &str) + 'a>;

/// A headless search field over a list. See the module docs.
///
/// ```ignore
/// let out = SearchList::new("Commands", &commands, &mut text).rows(32.0, 320.0).show(
///     ui,
///     |ui, edit| ui.add(edit.hint_text("Type a command")),
///     |ui, item, state| draw_row(ui, item, state),
/// );
/// if let Some((command, _)) = out.chosen {
///     text.clear();
///     run(command);
/// }
/// ```
pub struct SearchList<'a, K: Eq + Hash> {
    label: String,
    items: &'a Collection<K>,
    text: &'a mut String,
    given: bool,
    loading: bool,
    second: bool,
    wrap: bool,
    row_height: f32,
    height: f32,
    filter: Option<ItemFilter<'a, K>>,
    heading: Option<Heading<'a>>,
    no_match: Option<NoMatch<'a>>,
}

#[derive(Clone)]
struct Mem<K> {
    /// The text last frame.
    text: Option<String>,
    /// The options that match it, and the version of the collection they are from.
    found: Option<(u64, Arc<Collection<K>>)>,
    active: Option<K>,
    /// Where the current option was, and whether it could be seen.
    place: Option<usize>,
    in_view: bool,
    /// The user didn't move since the text changed: the first option is the current one.
    automatic: bool,
    /// The text changed: start at the top.
    top: bool,
    typing: Typing,
    /// What was said, and what is to be said when.
    said: Option<Message>,
    say: Option<(Message, f64)>,
}

impl<K> Default for Mem<K> {
    fn default() -> Self {
        Self {
            text: None,
            found: None,
            active: None,
            place: None,
            in_view: false,
            automatic: true,
            top: true,
            typing: Typing::default(),
            said: None,
            say: None,
        }
    }
}

/// The keys in the field.
#[derive(Clone, Default)]
struct Typing {
    composing: bool,
    /// What came after a key of the list in the same frame: it acts on what that one did.
    later: Vec<Event>,
    /// The Escape that cleared the text is still down: its repeats go nowhere.
    cleared: bool,
    /// An Enter that waits for the answer to the text, and since when.
    waiting: Option<(Event, f64)>,
}

/// What a frame's keys are to know.
#[derive(Clone, Copy)]
struct Now {
    focused: bool,
    /// The app finds the options for the text after this frame.
    given: bool,
    second: bool,
    /// The options don't answer the text yet, and the current one is nobody's choice.
    waits: bool,
}

/// Whose an event in the field is.
#[derive(Clone, Copy, PartialEq)]
enum Whose {
    Field,
    List,
    /// The list's Enter.
    Choose,
    Escape,
    /// Not of the search's: the app's shortcuts, Tab, the pointer.
    Other,
}

fn whose(e: &Event, second: bool) -> Whose {
    let (key, m) = match e {
        Event::Text(_) | Event::Paste(_) | Event::Cut | Event::Ime(_) => return Whose::Field,
        Event::Key { key, pressed: true, modifiers, .. } => (key, modifiers),
        _ => return Whose::Other,
    };
    let ctrl = m.ctrl || m.command || m.mac_cmd;
    let plain = !(ctrl || m.shift || m.alt);
    match key {
        Key::ArrowUp | Key::ArrowDown | Key::PageUp | Key::PageDown | Key::Home | Key::End if plain => Whose::List,
        Key::Enter if plain || (second && m.command && !m.shift && !m.alt) => Whose::Choose,
        Key::Escape if plain => Whose::Escape,
        Key::Backspace | Key::Delete | Key::ArrowLeft | Key::ArrowRight | Key::Home | Key::End => Whose::Field,
        Key::A | Key::Z | Key::Y if ctrl => Whose::Field,
        _ => Whose::Other,
    }
}

impl Typing {
    /// Take the list's keys before the field sees them, and Escape if there is a text to clear.
    fn take(&mut self, ctx: &Context, text: &mut String, now: Now) -> Vec<Event> {
        if !now.focused {
            *self = Self::default();
            return Vec::new();
        }
        let first = std::mem::take(&mut self.later);
        if !first.is_empty() {
            ctx.input_mut(|i| drop(i.events.splice(0..0, first)));
        }
        if crate::composing(ctx, &mut self.composing) {
            // They choose among the input method's candidates.
            ctx.input_mut(|i| i.events.retain(|e| !matches!(e, Event::Key { pressed: true, .. })));
            self.waiting = None;
            return Vec::new();
        }
        let mut keys: Vec<Event> = Vec::new();
        let (mut typed, mut enter) = (false, false);
        ctx.input_mut(|i| {
            let time = i.time;
            i.events.retain(|e| {
                let whose = whose(e, now.second);
                let repeated = matches!(e, Event::Key { repeat: true, .. });
                match e {
                    Event::Key { key: Key::Escape, repeat: false, .. } => self.cleared = false,
                    Event::PointerButton { pressed: true, .. } => self.waiting = None,
                    _ => {}
                }
                if whose == Whose::Other {
                    return true;
                }
                if (whose == Whose::Choose && repeated) || (whose == Whose::Escape && repeated && self.cleared) {
                    // Holding a key acts once.
                    return false;
                }
                self.waiting = None;
                let after = match whose {
                    Whose::Field => !keys.is_empty(),
                    Whose::Escape => typed || !keys.is_empty(),
                    _ => enter || (typed && now.given),
                };
                if after || !self.later.is_empty() {
                    self.later.push(e.clone());
                    return false;
                }
                match whose {
                    Whose::Escape if text.is_empty() => return true,
                    Whose::Escape => {
                        text.clear();
                        (self.cleared, typed) = (true, true);
                    }
                    Whose::Field => {
                        typed = true;
                        return true;
                    }
                    Whose::Choose if now.waits => self.waiting = Some((e.clone(), time)),
                    _ => {
                        enter = whose == Whose::Choose;
                        keys.push(e.clone());
                    }
                }
                false
            });
            if !now.waits && !typed {
                // The answer is there.
                keys.extend(self.waiting.take().filter(|(_, at)| time - at <= ENTER_WAITS).map(|(e, _)| e));
            }
        });
        if !self.later.is_empty() {
            ctx.request_repaint();
        }
        keys
    }
}

impl<'a, K> SearchList<'a, K>
where
    K: Clone + Eq + Hash + std::fmt::Debug + Send + Sync + 'static,
{
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }

    /// A field named `label` that searches `items` for `text`.
    pub fn new(label: impl Into<String>, items: &'a Collection<K>, text: &'a mut String) -> Self {
        Self {
            label: label.into(),
            items,
            text,
            given: false,
            loading: false,
            second: false,
            wrap: false,
            row_height: 24.0,
            height: 300.0,
            filter: None,
            heading: None,
            no_match: None,
        }
    }

    /// Show only options that match the text (the default). Pass `false` if `items` are already the right
    /// ones, in the right order: your own answer to the text, given in the next frame or later.
    pub fn filtered(mut self, filtered: bool) -> Self {
        self.given = !filtered;
        self
    }

    /// Replace the filter (default: every typed word appears in the label, ignoring case and accents). It
    /// is asked again when the text or the collection is another one, not every frame. To order the
    /// options too, do it yourself: [`SearchList::filtered`].
    pub fn filter(mut self, matches: ItemFilter<'a, K>) -> Self {
        self.filter = Some(matches);
        self
    }

    /// The options don't answer the text yet. Those there are stay in use, but Enter waits up to a second
    /// for the answer, unless the user went to an option. Any other key calls it off.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Options have a second action: [`SearchListOutput::second`]. Say which on the screen, as no
    /// screen reader can know. Without this Ctrl+Enter is left for the app.
    pub fn second_action(mut self, second: bool) -> Self {
        self.second = second;
        self
    }

    /// Let Up and Down go round at the ends (default off, as in a listbox).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// The height of one option (default 24) and of the list (default 300), which it has with any number
    /// of options.
    pub fn rows(mut self, row_height: f32, height: f32) -> Self {
        self.row_height = row_height;
        self.height = height;
        self
    }

    /// Draw the headings of a collection with sections, as [`ListBox::heading`].
    pub fn heading(mut self, heading: impl FnMut(&mut Ui, &str) + 'a) -> Self {
        self.heading = Some(Box::new(heading));
        self
    }

    /// What shows without any option (default: the locale's "No results." or "Loading", weak).
    pub fn no_match(mut self, show: impl FnOnce(&mut Ui, &str) + 'a) -> Self {
        self.no_match = Some(Box::new(show));
        self
    }

    /// Show it in the plain look, with its name above it ([`crate::plain::search`], [`crate::plain::option`]).
    pub fn ui(self, ui: &mut Ui) -> SearchListOutput<K> {
        let (label, width) = (self.label.clone(), crate::plain::field_width(ui));
        let option = |ui: &mut Ui, item: &Item<K>, state: &ListOptionState| _ = crate::plain::option(ui, state, &item.label, crate::plain::ROW);
        crate::plain::labelled(ui, &label, "", false, width, |ui| {
            ui.set_max_width(width);
            self.rows(crate::plain::ROW, crate::plain::LIST).show(ui, crate::plain::search, option)
        })
    }

    /// Show the field with `field`, which gets a [`TextEdit`] to add (put what you like around it), and
    /// below it each option in view with `option`.
    pub fn show(
        self,
        ui: &mut Ui,
        field: impl FnOnce(&mut Ui, TextEdit<'_>) -> Response,
        option: impl FnMut(&mut Ui, &Item<K>, &ListOptionState),
    ) -> SearchListOutput<K> {
        let SearchList { label, items, text, given, loading, second, wrap, row_height, height, filter, heading, no_match } = self;
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::search-list", &label));
        let (mem_id, field_id) = (id.with("memory"), id.with("field"));
        let mut m: Mem<K> = ctx.data(|d| d.get_temp(mem_id)).unwrap_or_default();
        let focused = ui.is_enabled() && ctx.memory(|mm| mm.has_focus(field_id));
        // Its list is no item of a toolbar around it.
        crate::rove::suspend(&ctx);
        let shown = ui.scope_builder(UiBuilder::new().scope_id(id).layout(crate::column(&ctx)), |ui| {
            let had_text = !text.is_empty();
            let keys = m.typing.take(&ctx, text, Now { focused, given, second, waits: loading && m.automatic });
            let escaped = had_text && text.is_empty();
            let mut response = crate::select::search_edit(ui, field_id, label.clone(), text, field);
            if escaped {
                response.mark_changed();
            }
            let new_text = m.text.as_ref() != Some(&*text);
            if new_text {
                (m.automatic, m.top) = (true, true);
                m.text = Some(text.clone());
                // The app hears of the text after this frame.
                ctx.request_repaint();
            }

            let version = items.version();
            let found;
            let mut items = items;
            if !given && !text.trim().is_empty() {
                let last = m.found.take();
                let of = match last {
                    Some((of, last)) if of == version && !new_text => last,
                    last => {
                        let keep = |i: &Item<K>| filter.map_or_else(|| contains_words(&i.label, text), |f| f(i, text));
                        items.filter(keep, last.map(|l| l.1))
                    }
                };
                m.found = Some((version, of.clone()));
                found = of;
                items = &found;
            } else {
                m.found = None;
            }

            let area = ui.scope(|ui| {
                ui.set_min_height(height.max(row_height));
                ui.set_min_width(ui.available_width());
                if items.is_empty() {
                    let locale = crate::locale(&ctx);
                    let nothing = if loading { locale.text().loading() } else { locale.text().no_results() };
                    match no_match {
                        Some(show) => show(ui, &nothing),
                        None => drop(ui.weak(&*nothing)),
                    }
                    (m.active, m.place) = (None, None);
                    // Nothing used them.
                    ctx.input_mut(|i| i.events.extend(keys));
                    return None;
                }
                let first = items.items().iter().find(|i| !i.disabled).map(|i| i.key.clone());
                // Options that don't answer the text yet stay as they are.
                let answered = !(given && (new_text || loading));
                let start = m.automatic && (answered || m.active.is_none()) && (m.top || m.active != first);
                let place = m.active.as_ref().and_then(|k| items.index_of(k));
                let before = if start { first } else { m.active.clone() };
                let popup = InPopup {
                    entry: start.then_some(Entry::First),
                    home: false,
                    armed: false,
                    field: Some(field_id),
                    // It stays in view when it moves in the results.
                    reveal: !start && m.in_view && place.is_some() && place != m.place,
                    read_only: false,
                    in_page: true,
                };
                m.top &= !(start && answered);
                // Only the user takes the place of an option that is still there.
                let stays = |k: &K| items.item(k).is_some_and(|i| !i.disabled);
                let by_user = !keys.is_empty() || before.as_ref().is_some_and(stays);
                let with_ctrl = keys.iter().any(|e| matches!(e, Event::Key { key: Key::Enter, modifiers, .. } if modifiers.command));
                // The list acts on every key it sees: these are the field's and the app's.
                let others = |e: &Event| matches!(e, Event::Key { .. } | Event::Text(_));
                let rest: Vec<Event> = ctx.input_mut(|i| {
                    let (rest, on) = std::mem::take(&mut i.events).into_iter().partition(others);
                    i.events = on;
                    i.events.extend(keys);
                    rest
                });
                let mut list = ListBox::action(label.as_str(), items).wrap(wrap).in_popup(popup);
                if let Some(heading) = heading {
                    list = list.heading(heading);
                }
                let out = list.show_rows(ui, row_height, height, option);
                ctx.input_mut(|i| i.events.extend(rest));
                if by_user && out.active != before {
                    m.automatic = false;
                }
                m.place = out.active.as_ref().and_then(|k| items.index_of(k));
                (m.active, m.in_view) = (out.active, out.in_view);
                if ui.is_visible() && !ui.is_sizing_pass() {
                    let list = out.response.id;
                    crate::a11y(&ctx, field_id, |n| n.push_controlled(list.accesskit_id()));
                    if loading {
                        crate::a11y(&ctx, list, |n| n.set_busy());
                    }
                }
                out.action.map(|(key, how)| {
                    let ctrl = match how {
                        PointerType::Keyboard => with_ctrl,
                        PointerType::Mouse | PointerType::Pen => crate::listbox::release(&ctx).0.toggle,
                        _ => false,
                    };
                    (key, how, second && ctrl)
                })
            });
            // With the first row, which is the current option as a rule.
            let top = area.response.rect.with_max_y(area.response.rect.top() + row_height);
            crate::reveal_focus(ui, field_id, response.rect.union(top));
            // A press beside the options, or on what is shown without any, leaves the focus in the field too.
            let mut around = ui.interact(area.response.rect, id.with("area"), Sense::hover());
            around.id = field_id;
            let finger = !focused && ctx.input(|i| i.any_touches());
            let keep = crate::listbox::pointer_focus(&around, !ui.is_enabled() || finger, focused, &mut false);
            m.speak(&ctx, if loading { Message::Loading } else { Message::OptionCount(items.len()) }, focused, new_text);
            (response, area.inner, keep)
        });
        crate::rove::resume(&ctx);
        let (response, done, keep) = shown.inner;
        // egui takes the focus away once more at the end of a scope.
        if keep && ctx.memory(|mm| mm.focused().is_none()) {
            ctx.memory_mut(|mm| mm.request_focus(field_id));
        }
        if done.is_some() {
            ctx.request_repaint();
        }
        let (chosen, other) = match done {
            Some((key, how, true)) => (None, Some((key, how))),
            Some((key, how, false)) => (Some((key, how)), None),
            None => (None, None),
        };
        let active = m.active.clone();
        ctx.data_mut(|d| d.insert_temp(mem_id, m));
        SearchListOutput { response, chosen, second: other, active }
    }
}

impl<K> Mem<K> {
    /// Say how many options there are, once neither text nor number has changed for a while, and only to
    /// who is in the field.
    fn speak(&mut self, ctx: &Context, now: Message, focused: bool, new_text: bool) {
        if !focused {
            self.say = None;
            // A list with options says them itself; that there are none is said to who comes.
            self.said = matches!(now, Message::OptionCount(1..)).then_some(now);
            return;
        }
        if self.said.as_ref() == Some(&now) {
            self.say = None;
            return;
        }
        let time = ctx.input(|i| i.time);
        let at = match &self.say {
            Some((say, at)) if *say == now && !new_text => *at,
            _ => time + SAY_AFTER,
        };
        if time < at {
            self.say = Some((now, at));
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(at - time));
        } else {
            crate::host::announce(ctx, now.text(crate::locale(ctx).text()), Politeness::Polite);
            (self.said, self.say) = (Some(now), None);
        }
    }
}
