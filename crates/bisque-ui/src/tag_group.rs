//! TagGroup: a wrapping row of tags with one Tab stop, that can be removed and selected (React
//! Aria `TagGroup`; there is no APG pattern).
//!
//! Behavior is [`bisque_core::tags`]; this module wires it to egui:
//!
//! - The **group** holds the keyboard focus and names the current tag as its active descendant.
//!   It is a `grid` with one cell per row, as in React Aria: a tag holds a button, which an option
//!   of a list may not.
//! - You draw each tag, and its remove button with [`Tag::remove`]. The button of the current tag
//!   is the next Tab stop after the group; the others are for the pointer and screen readers.
//! - **The tags belong to the app**: take the ones in [`TagGroupOutput::removed`] out of it.
//! - A tag's size is known once it was laid out, so a new one makes egui lay the frame out again
//!   (`Context::request_discard`) rather than show it in the wrong place.

use std::collections::{BTreeMap, HashMap};
use std::hash::{Hash, Hasher};

use bisque_core::listbox::Key as LKey;
use bisque_core::navigation::Wrap;
use bisque_core::press::PressConfig;
use bisque_core::tags::{self as machine, Key as TKey, Outcome, Props};
use bisque_core::{Collection, Item, PointerType, Selection, SelectionBehavior, SelectionConfig, SelectionMode};
use egui::{accesskit, Context, Event, FontId, Id, Key, Rect, Response, Sense, TextStyle, Ui, UiBuilder, Vec2};

use crate::listbox::{modifiers, note_drag, pointer_focus, release, Value};
use crate::ButtonState;

/// One tag while you draw it.
#[derive(Debug)]
pub struct Tag {
    /// It is the current tag and the group has keyboard focus.
    pub active: bool,
    /// Show a focus ring on it.
    pub focus_visible: bool,
    /// It is selected.
    pub selected: bool,
    /// The pointer is over it, and pressing it does something.
    pub hovered: bool,
    /// It is being pressed, and that does something.
    pub pressed: bool,
    /// It can't be used.
    pub disabled: bool,
    /// It can be removed: draw a button with [`Tag::remove`].
    pub removable: bool,
    /// Its button shows and does nothing.
    locked: bool,
    button: String,
    removed: Option<PointerType>,
    description: String,
}

impl Tag {
    /// The button that removes the tag, holding whatever `content` lays out. Draws nothing in a
    /// group whose tags can't be removed.
    pub fn remove(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &ButtonState)) {
        if self.removable {
            let out = crate::Button::new(self.button.as_str()).disabled(self.disabled || self.locked).show(ui, content);
            self.removed = self.removed.or(out.pressed);
        }
    }

    /// More about the tag, for screen readers.
    pub fn describe(&mut self, text: impl Into<String>) {
        self.description = text.into();
    }
}

/// What [`TagGroup::show`] returns.
#[derive(Debug)]
pub struct TagGroupOutput<K> {
    /// The group's response (it holds the keyboard focus).
    pub response: Response,
    /// Take these tags out, in their order. A tag you keep stays current.
    pub removed: Vec<K>,
    /// The selection changed this frame (already written to your value), and how.
    pub changed: Option<PointerType>,
    /// Run this tag's action.
    pub action: Option<(K, PointerType)>,
    /// The current tag.
    pub active: Option<K>,
}

/// Where focus goes when it leaves the chips of a [`crate::Combobox`] by key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leave {
    /// Into the input.
    Input,
    /// Into the input, and open the list.
    Open,
}

/// A headless group of tags. See the module docs.
pub struct TagGroup<'a, K: Eq + Hash> {
    label: String,
    tags: &'a Collection<K>,
    value: Value<'a, K>,
    behavior: SelectionBehavior,
    disallow_empty: bool,
    actions: bool,
    removable: bool,
    locked: bool,
    disabled: bool,
    keep_on_escape: bool,
    description: String,
    gap: Option<Vec2>,
    chips: bool,
}

#[derive(Clone)]
struct Mem<K: Clone + Eq + Hash> {
    tags: machine::Tags<K>,
    focused: bool,
    dragged: bool,
    /// The tag whose button has focus.
    entered: Option<K>,
    /// The remove buttons, last frame.
    buttons: Vec<Id>,
    sizes: HashMap<K, Known>,
    /// The text styles they had, and whether to measure them anew for another reason.
    styles: Option<BTreeMap<TextStyle, FontId>>,
    anew: bool,
}

/// What a tag was like when it was drawn last.
#[derive(Clone, Copy)]
struct Known {
    size: Vec2,
    /// Its name.
    label: Id,
    /// The sizes of what is in it, if it is high and was not just measured.
    inside: Option<u64>,
}

struct Pass<K> {
    pressed: Option<(K, PointerType)>,
    removed: Option<(K, PointerType)>,
    at_focus: Option<K>,
    entered: Option<K>,
    buttons: Vec<Id>,
    active_exposed: bool,
}

struct Env<K> {
    ctx: Context,
    id: Id,
    config: SelectionConfig,
    active: Option<K>,
    focused: bool,
    /// The group or a button in it has focus, or had it a frame ago.
    near: bool,
    ring: bool,
    disabled: bool,
    removable: bool,
    locked: bool,
    interactive: bool,
    chips: bool,
    hint: String,
    rtl: bool,
}

/// The tag the group starts on when focus comes from the input of a combobox: the last one.
pub(crate) fn enter_at_end(ctx: &Context, group: Id) {
    ctx.data_mut(|d| d.insert_temp(group.with("bisque::enter-at-end"), true));
    ctx.memory_mut(|m| m.request_focus(group));
}

impl<'a, K> TagGroup<'a, K>
where
    K: Clone + Eq + Hash + std::fmt::Debug + Send + Sync + 'static,
{
    /// What it is called, for a look that shows its name.
    pub fn name(&self) -> &str {
        &self.label
    }
    /// Its description, for a look that shows it.
    pub fn about(&self) -> &str {
        &self.description
    }

    fn of(label: impl Into<String>, tags: &'a Collection<K>, value: Value<'a, K>) -> Self {
        Self {
            label: label.into(),
            tags,
            value,
            behavior: SelectionBehavior::Toggle,
            disallow_empty: false,
            actions: false,
            removable: false,
            locked: false,
            disabled: false,
            keep_on_escape: false,
            description: String::new(),
            gap: None,
            chips: false,
        }
    }

    /// A group named `label`, whose tags can't be selected.
    pub fn new(label: impl Into<String>, tags: &'a Collection<K>) -> Self {
        Self::of(label, tags, Value::None)
    }

    /// A group named `label` choosing at most one tag.
    pub fn single(label: impl Into<String>, tags: &'a Collection<K>, value: &'a mut Option<K>) -> Self {
        Self::of(label, tags, Value::Single(value))
    }

    /// A group named `label` choosing any number of tags.
    pub fn multiple(label: impl Into<String>, tags: &'a Collection<K>, value: &'a mut Selection<K>) -> Self {
        Self::of(label, tags, Value::Multiple(value))
    }

    /// Tags can be removed: with their button, Delete and Backspace. A selected one takes all
    /// selected ones along. See [`TagGroupOutput::removed`].
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// Tags have an action, reported in [`TagGroupOutput::action`]: on any press without selection,
    /// else on Enter and a double click.
    pub fn actions(mut self, actions: bool) -> Self {
        self.actions = actions;
        self
    }

    /// Moving with the keyboard selects, and a plain press selects only the pressed tag.
    pub fn follow_focus(mut self, follow: bool) -> Self {
        self.behavior = if follow { SelectionBehavior::Replace } else { SelectionBehavior::Toggle };
        self
    }

    /// Never let the last selected tag be deselected.
    pub fn disallow_empty(mut self, disallow: bool) -> Self {
        self.disallow_empty = disallow;
        self
    }

    /// Escape doesn't clear the selection, and is left for what is around the group (default off).
    pub fn keep_on_escape(mut self, keep: bool) -> Self {
        self.keep_on_escape = keep;
        self
    }

    /// Disable the whole group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// More about the group, for screen readers: a hint, or what is wrong.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = text.into();
        self
    }

    /// Space between tags and between lines (default: the style's `item_spacing`).
    pub fn gap(mut self, gap: impl Into<Vec2>) -> Self {
        self.gap = Some(gap.into());
        self
    }

    /// The remove buttons show, but nothing can be removed.
    pub(crate) fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    /// The chips of a combobox: no Tab stop, and the arrow past the last one goes to the input.
    pub(crate) fn chips(mut self) -> Self {
        self.chips = true;
        self
    }

    /// Show it in the plain look, with its name above it ([`crate::plain::tag`]).
    pub fn ui(self, ui: &mut Ui) -> TagGroupOutput<K> {
        let (label, says, width) = (self.label.clone(), self.description.clone(), ui.available_width());
        crate::plain::labelled(ui, &label, &says, false, width, |ui| self.show(ui, crate::plain::tag))
    }

    /// Show it, laying out every tag with `content`.
    pub fn show(self, ui: &mut Ui, content: impl FnMut(&mut Ui, &Item<K>, &mut Tag)) -> TagGroupOutput<K> {
        self.run(ui, content).0
    }

    pub(crate) fn run(self, ui: &mut Ui, mut content: impl FnMut(&mut Ui, &Item<K>, &mut Tag)) -> (TagGroupOutput<K>, Option<Leave>) {
        let TagGroup { label, tags, mut value, behavior, disallow_empty, actions, removable, locked, disabled, keep_on_escape, description, gap, chips } = self;
        let ctx = ui.ctx().clone();
        let id = crate::control::stable_id(ui, ("bisque::tags", &label));
        let mem_id = id.with("memory");
        let disabled = disabled || !ui.is_enabled();
        let mut mem: Mem<K> = ctx.data(|d| d.get_temp(mem_id)).unwrap_or(Mem {
            tags: machine::Tags::default(),
            focused: false,
            dragged: false,
            entered: None,
            buttons: Vec::new(),
            sizes: HashMap::new(),
            styles: None,
            anew: false,
        });
        let config = SelectionConfig { mode: value.mode(), behavior, disallow_empty };
        let mut selection = value.take();
        let props = Props { tags, selection: config, actions, removable: removable && !locked, wrap: if chips { Wrap::Stop } else { Wrap::Wrap } };
        let locale = crate::locale(&ctx);
        let rtl = locale.is_rtl();

        // The tag whose button had focus was taken out: egui would drop the focus with the button.
        if mem.entered.as_ref().is_some_and(|k| tags.index_of(k).is_none()) && ctx.memory(|m| m.focused()).is_some_and(|f| mem.buttons.contains(&f)) {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        // An empty group is no Tab stop, but keeps the focus it has when its last tag goes.
        let has_focus = ctx.memory(|m| m.has_focus(id));
        let slot = crate::rove::begin_item(&ctx, disabled || tags.is_empty());
        let focusable = has_focus || (!chips && !tags.is_empty() && slot.is_none_or(|s| s.stop));
        let sense = if focusable { Sense::focusable_noninteractive() } else { Sense::hover() };
        crate::rove::suspend(&ctx);

        let mut sum = Outcome::default();
        let mut how = PointerType::Keyboard;
        let mut leave = None;
        let mut keep_focus = false;
        let mut builder = UiBuilder::new().scope_id(id).sense(sense);
        if disabled && ui.is_enabled() {
            builder = builder.disabled();
        }
        let inner = ui.scope_builder(builder, |ui| {
            let response = ui.response();
            crate::press::hold_focus(&response);
            if !disabled && crate::AtActions::read(&ctx, id).focus {
                response.request_focus();
            }
            crate::a11y(&ctx, id, |n| {
                // Without tags there are no rows, and a grid must have some (React Aria).
                n.set_role(if tags.is_empty() { accesskit::Role::Group } else { accesskit::Role::Grid });
                n.set_label(label.as_str());
                if !description.is_empty() {
                    n.set_description(description.as_str());
                }
                if !tags.is_empty() {
                    n.set_row_count(tags.len());
                    n.set_column_count(1);
                    if config.mode == SelectionMode::Multiple {
                        n.set_multiselectable();
                    }
                }
                if disabled {
                    n.set_disabled();
                }
            });
            // A pressed remove button takes the focus after this, and so does a chip's input.
            if !tags.is_empty() {
                keep_focus = pointer_focus(&response, disabled, mem.focused, &mut mem.dragged);
            }
            let focused = !disabled && ctx.memory(|m| m.has_focus(id));
            let at_end = ctx.data_mut(|d| d.remove_temp::<bool>(id.with("bisque::enter-at-end"))).is_some();
            mem.tags.sync(&props);
            if focused && (!mem.focused || mem.tags.active().is_none()) {
                mem.tags.focus_in(&props, &selection);
                if at_end {
                    mem.tags.key(&props, &mut selection, TKey::List(LKey::End), Default::default());
                }
            } else if !focused && mem.focused {
                mem.tags.focus_out();
            }
            // Tab has already moved the focus on from the group when this runs, so ask where it was.
            let near = focused || mem.focused || mem.entered.is_some();
            mem.focused = focused;
            let entered = mem.entered.is_some();
            let mut to_group = false;
            if focused || entered {
                let used = keys(&ctx, &mut mem.tags, &props, &mut selection, rtl, entered, chips, !keep_on_escape, &mut sum, &mut leave);
                // The group's keys also work from a remove button.
                to_group = used && entered;
            }

            let env = Env {
                ctx: ctx.clone(),
                id,
                config,
                active: mem.tags.active().cloned(),
                focused,
                near,
                ring: focused && crate::modality::focus_visible(&ctx),
                disabled,
                removable,
                locked,
                interactive: props.interactive(),
                chips,
                hint: if removable && !locked { locale.text().remove_hint().into_owned() } else { String::new() },
                rtl,
            };
            let mut pass = Pass { pressed: None, removed: None, at_focus: None, entered: None, buttons: Vec::new(), active_exposed: false };

            // Lines, from the sizes the tags had last frame.
            let gap = gap.unwrap_or(ui.spacing().item_spacing);
            let (origin, width) = (ui.max_rect().min, ui.available_width());
            let (mut drawn, mut settled) = (Lines::new(width, gap), Lines::new(width, gap));
            let mut sizes = HashMap::with_capacity(tags.len());
            let mut moved = false;
            // The group is as large as these sizes make it, not as where the tags are drawn now: what is
            // around it, such as a dialog that opens, is placed by that before the frame is seen.
            let mut lines = ui.new_child(UiBuilder::new());
            // What is in a tag is centered in the height it had, so it would never get lower. With another
            // name or text size it is measured anew, in a pass that isn't shown; if only its width or the
            // sizes of what is in it say that something changed, on the next frame.
            let least = ui.spacing().interact_size.y;
            let first_pass = ctx.current_pass_index() == 0;
            let restyled = mem.styles.as_ref().is_some_and(|s| *s != ui.style().text_styles);
            if restyled || mem.styles.is_none() {
                mem.styles = Some(ui.style().text_styles.clone());
            }
            let all = first_pass && (std::mem::take(&mut mem.anew) || restyled);
            for (index, item) in tags.items().iter().enumerate() {
                let known = mem.sizes.get(&item.key).copied();
                let label = Id::unique(item.label.as_str());
                let high = known.is_some_and(|k| k.size.y > least + 0.5);
                let anew = first_pass && high && (all || known.is_some_and(|k| k.label != label));
                let mut guess = known.map_or(Vec2::new(width, least), |k| k.size);
                if anew {
                    guess.y = least;
                }
                let at = drawn.next(guess.x);
                let left = if rtl { -at.x } else { at.x };
                let place = Rect::from_min_size(origin + Vec2::new(left, at.y), Vec2::new(width, guess.y));
                let selected = selection.is_selected(tags, &config, &item.key);
                let from = if high { count(&lines) } else { 0 };
                let mut size = tag(&mut lines, &env, &mut pass, index, item, selected, place, &mut content);
                // As high as a line of controls. An overlay that is measured (a sizing pass) says less.
                size.y = size.y.max(least);
                moved |= anew || known.is_none_or(|k| (k.size - size).abs().max_elem() > 0.5);
                let inside = (high && !anew).then(|| sizes_from(&lines, from));
                let other = known.and_then(|k| k.inside).zip(inside).is_some_and(|(was, is)| was != is);
                mem.anew |= first_pass && high && !anew && (other || known.is_some_and(|k| (k.size.x - size.x).abs() > 0.5));
                sizes.insert(item.key.clone(), Known { size, label, inside });
                drawn.add(size);
                let at = settled.next(size.x);
                settled.add(size);
                let left = if rtl { width - at.x - size.x } else { at.x };
                ui.expand_to_include_rect(Rect::from_min_size(origin + Vec2::new(left, at.y), size));
            }
            mem.sizes = sizes;
            if mem.anew {
                ctx.request_repaint();
            }
            if moved {
                ctx.request_discard("tags are placed by their sizes");
            }

            note_drag(&ctx, &mut mem.dragged);
            if let Some(key) = pass.at_focus {
                to_group |= mem.tags.activate(&props, &key);
            }
            if let Some((key, by)) = pass.pressed.filter(|p| p.1 != PointerType::Touch || !mem.dragged) {
                let (m, double) = release(&ctx);
                let out = mem.tags.press(&props, &mut selection, &key, by, m, double && by != PointerType::Virtual);
                if out.changed || out.action.is_some() {
                    how = by;
                }
                sum.changed |= out.changed;
                sum.action = out.action.or(sum.action.take());
                to_group |= by == PointerType::Virtual;
            }
            if let Some((key, by)) = pass.removed {
                let out = mem.tags.remove(&props, &key);
                sum.removed.extend(out.removed);
                if chips {
                    leave = Some(Leave::Input);
                } else {
                    to_group |= by == PointerType::Virtual;
                }
            }
            if chips && !sum.removed.is_empty() && mem.tags.is_empty(&props) {
                leave = Some(Leave::Input);
            }
            mem.entered = pass.entered;
            // A popup opened from a button in a tag that is gone gives the focus back to the group.
            crate::host::inherit_focus(&ctx, mem.buttons.iter().copied().filter(|b| !pass.buttons.contains(b)), id);
            mem.buttons = pass.buttons;
            if to_group {
                ctx.memory_mut(|m| m.request_focus(id));
                ctx.request_repaint();
            }
            // Only a tag in this frame's accessibility tree: AccessKit panics on a missing one.
            let exposed = pass.active_exposed && ui.is_visible() && !ui.is_sizing_pass();
            if let Some(key) = env.active.as_ref().filter(|_| focused && exposed) {
                let node = tag_id(id, key).accesskit_id();
                crate::a11y(&ctx, id, |n| n.set_active_descendant(node));
            }
        });

        // The scope's end checks for clicks elsewhere once more.
        if keep_focus && ctx.memory(|m| m.focused().is_none()) {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        crate::rove::resume(&ctx);
        if slot.is_some() {
            crate::rove::end_item(&ctx, crate::rove::Entry { focus: id, ids: vec![id], disabled: disabled || tags.is_empty() });
        }
        let mut response = inner.response;
        let rect = response.rect;
        crate::a11y(&ctx, id, |n| n.set_bounds(crate::bounds(rect)));
        value.store(selection, sum.changed, tags, &config);
        if sum.changed {
            response.mark_changed();
        }
        if sum.changed || !sum.removed.is_empty() {
            ctx.request_repaint();
        }
        let active = mem.tags.active().cloned();
        ctx.data_mut(|d| d.insert_temp(mem_id, mem));
        let out = TagGroupOutput { response, removed: sum.removed, changed: sum.changed.then_some(how), action: sum.action.map(|k| (k, how)), active };
        (out, leave)
    }
}

/// Tags one after the other in lines.
struct Lines {
    width: f32,
    gap: Vec2,
    at: Vec2,
    /// Height of the line so far.
    high: f32,
}

impl Lines {
    fn new(width: f32, gap: Vec2) -> Self {
        Self { width, gap, at: Vec2::ZERO, high: 0.0 }
    }

    /// Where a tag this wide goes: on a new line if this one has no room for it.
    fn next(&mut self, wide: f32) -> Vec2 {
        if self.at.x > 0.0 && self.at.x + wide > self.width + 0.5 {
            self.at = Vec2::new(0.0, self.at.y + self.high + self.gap.y);
            self.high = 0.0;
        }
        self.at
    }

    /// It is there, and this large.
    fn add(&mut self, size: Vec2) {
        self.high = self.high.max(size.y);
        self.at.x += size.x + self.gap.x;
    }
}

/// How many widgets are in the layer of `ui` so far.
fn count(ui: &Ui) -> usize {
    ui.ctx().viewport(|v| v.this_pass.widgets.get_layer(ui.layer_id()).count())
}

/// The sizes of the widgets that came after the first `from`, as one number.
fn sizes_from(ui: &Ui, from: usize) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    ui.ctx().viewport(|v| {
        for w in v.this_pass.widgets.get_layer(ui.layer_id()).skip(from) {
            // (Rounded: where it is changes the last digits.)
            ((w.rect.width() * 4.0).round() as i32, (w.rect.height() * 4.0).round() as i32).hash(&mut hasher);
        }
    });
    hasher.finish()
}

/// The node of a tag's cell, which stands for the tag.
fn tag_id<K: Hash + std::fmt::Debug>(group: Id, key: &K) -> Id {
    group.with(("bisque::tag", key))
}

/// This frame's keys, in the order they came; what the group uses is taken out of the input.
/// Returns whether it used any. `on_button`: a remove button has focus, so Space and Enter are its.
#[allow(clippy::too_many_arguments)]
fn keys<K>(
    ctx: &Context,
    group: &mut machine::Tags<K>,
    props: &Props<'_, K>,
    selection: &mut Selection<K>,
    rtl: bool,
    on_button: bool,
    chips: bool,
    escape: bool,
    sum: &mut Outcome<K>,
    leave: &mut Option<Leave>,
) -> bool
where
    K: Clone + Eq + Hash,
{
    let (mut events, now, mut held) = ctx.input(|i| (i.events.clone(), i.time, i.modifiers));
    let before = events.len();
    let mut add = |out: Outcome<K>| {
        sum.changed |= out.changed;
        sum.action = out.action.or(sum.action.take());
        sum.removed.extend(out.removed);
        !out.handled
    };
    events.retain(|event| match event {
        // The rest is for the input.
        _ if leave.is_some() => true,
        // Alt belongs to the window and the app (and AltGr types characters).
        Event::Key { key, pressed: true, repeat, modifiers: m, .. } => {
            held = *m;
            if m.alt {
                return true;
            }
            let ahead = [LKey::Next, LKey::Prev];
            let k = match key {
                Key::Space | Key::Enter if on_button => return true,
                Key::ArrowDown | Key::ArrowUp if chips => {
                    *leave = Some(Leave::Open);
                    return false;
                }
                Key::Space | Key::Enter if chips => {
                    *leave = Some(Leave::Input);
                    return false;
                }
                Key::Space if group.is_searching(now) && !m.command => return add(group.type_char(props, selection, ' ', now)),
                Key::ArrowRight => TKey::List(ahead[usize::from(rtl)]),
                Key::ArrowLeft => TKey::List(ahead[usize::from(!rtl)]),
                Key::ArrowDown => TKey::List(LKey::Next),
                Key::ArrowUp => TKey::List(LKey::Prev),
                Key::Home => TKey::List(LKey::Home),
                Key::End => TKey::List(LKey::End),
                Key::Space => TKey::List(LKey::Space),
                Key::Enter => TKey::List(LKey::Enter),
                Key::A if m.command && !m.shift => TKey::List(LKey::SelectAll),
                Key::Escape if escape => TKey::List(LKey::Escape),
                Key::Delete | Key::Backspace if !m.any() => TKey::Remove,
                _ => return true,
            };
            if chips && k == TKey::List(LKey::Next) && group.is_last(props) {
                *leave = Some(Leave::Input);
                return false;
            }
            if *repeat && matches!(k, TKey::List(LKey::Space | LKey::Enter | LKey::SelectAll | LKey::Escape)) {
                // Holding a key acts once; holding Delete goes on removing (React Aria).
                return false;
            }
            add(group.key(props, selection, k, modifiers(*m)))
        }
        Event::Text(text) if !(held.ctrl || held.alt || held.command || held.mac_cmd) => {
            if chips {
                // Typing goes on in the input, with this character.
                *leave = Some(Leave::Input);
                return true;
            }
            let mut keep = true;
            for ch in text.chars().filter(|c| *c != ' ') {
                keep &= add(group.type_char(props, selection, ch, now));
            }
            keep
        }
        _ => true,
    });
    let used = events.len() != before;
    if used {
        ctx.input_mut(|i| i.events = events);
    }
    used
}

/// Lay out one tag at `place`, which is as wide as the group; returns its size.
#[allow(clippy::too_many_arguments)]
fn tag<K>(
    ui: &mut Ui,
    env: &Env<K>,
    pass: &mut Pass<K>,
    index: usize,
    item: &Item<K>,
    selected: bool,
    place: Rect,
    content: &mut impl FnMut(&mut Ui, &Item<K>, &mut Tag),
) -> Vec2
where
    K: Clone + Eq + Hash + std::fmt::Debug,
{
    let ctx = &env.ctx;
    let id = tag_id(env.id, &item.key);
    let row_id = id.with("bisque::row");
    let disabled = env.disabled || item.disabled;
    let selectable = env.config.mode != SelectionMode::None;
    let is_active = env.active.as_ref() == Some(&item.key);
    ui.new_child(UiBuilder::new().scope_id(row_id).accessibility_parent(env.id));
    let center = egui::Align::Center;
    let layout = if env.rtl { egui::Layout::right_to_left(center) } else { egui::Layout::left_to_right(center) };
    let mut builder = UiBuilder::new().scope_id(id).sense(Sense::CLICK).accessibility_parent(row_id).max_rect(place).layout(layout);
    if disabled && ui.is_enabled() {
        builder = builder.disabled();
    }
    let inner = ui.scope_builder(builder, |ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let response = ui.response();
        let press = crate::press::drive(&response, PressConfig::BUTTON);
        if let Some(by) = press.activated {
            pass.pressed = Some((item.key.clone(), by));
        }
        if !disabled && crate::AtActions::read(ctx, id).focus {
            pass.at_focus = Some(item.key.clone());
        }
        let mut tag = Tag {
            active: is_active && env.focused,
            focus_visible: is_active && env.ring,
            selected,
            hovered: env.interactive && !disabled && crate::press::is_over(&response),
            pressed: env.interactive && press.is_pressed,
            disabled,
            removable: env.removable,
            locked: env.locked,
            button: crate::locale(ctx).text().remove(&item.label).into_owned(),
            removed: None,
            description: String::new(),
        };
        // The current tag's button is the Tab stop after the group (a chip's is none, as in Base UI).
        crate::rove::push_cell(ctx, id.with("bisque::buttons"), is_active && !env.chips && env.near);
        content(ui, item, &mut tag);
        let entries = crate::rove::pop(ctx);
        if crate::rove::focused_in(ctx, &entries).is_some() {
            pass.entered = Some(item.key.clone());
        }
        pass.buttons.extend(entries.into_iter().flat_map(|e| e.ids));
        if let Some(by) = tag.removed {
            pass.removed = Some((item.key.clone(), by));
        }
        tag.description
    });
    let rect = inner.response.rect;
    let about: Vec<&str> = [inner.inner.as_str(), env.hint.as_str()].into_iter().filter(|s| !s.is_empty()).collect();
    crate::a11y(ctx, row_id, |n| {
        n.set_role(accesskit::Role::Row);
        n.set_row_index(index);
        n.set_bounds(crate::bounds(rect));
    });
    crate::a11y(ctx, id, |n| {
        n.set_role(accesskit::Role::GridCell);
        n.set_label(item.label.as_str());
        if !item.description.is_empty() {
            n.set_description(item.description.as_str());
        }
        n.set_row_index(index);
        n.set_column_index(0);
        n.set_bounds(crate::bounds(rect));
        if selectable {
            n.set_selected(selected);
        }
        if disabled {
            n.set_disabled();
        } else {
            if env.interactive {
                n.add_action(accesskit::Action::Click);
            }
            n.add_action(accesskit::Action::Focus);
            if !about.is_empty() {
                n.set_description(about.join(" "));
            }
        }
    });
    pass.active_exposed |= is_active;
    if is_active {
        crate::reveal_item(ui, env.id, id, rect);
    }
    rect.size()
}
