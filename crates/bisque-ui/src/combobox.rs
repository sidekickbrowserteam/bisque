//! Combobox: a text input with a popup list of options, filtered as you type.
//!
//! Behavior is [`bisque_core::combobox`]; this module wires it to egui:
//!
//! - The input is an egui `TextEdit` without a frame; your [`ComboboxLook`] paints everything else.
//! - Focus never leaves the input. The highlighted option is exposed as the input's
//!   `active_descendant` (APG virtual focus), and the options are not focusable.
//! - Keys the combobox wants are consumed before the `TextEdit` sees them; the rest (Home, End,
//!   Left, Right, typing) stay with the text field.
//! - Clicking the trigger or an option keeps focus in the input. egui drops a text field's focus on
//!   any click elsewhere, so the blur caused by those clicks is ignored and focus is handed back.
//! - AccessKit `Expand`/`Collapse` on the input, `Click` on options and the trigger, and `Focus` on
//!   options (which moves the highlight) are all handled.
//! - Give it a [`Collection`] with sections and each gets a heading; screen readers hear a group
//!   named by it. Sections without a match disappear.
//! - [`Combobox::multiple`] binds a [`Selection`]: choosing toggles, the list stays open, and the
//!   input is described by what is chosen.
//!   [`Combobox::chips`] shows it as tags that can be removed.
//! - The list can be the app's answer to [`ComboboxOutput::query`] ([`Combobox::filtered`]).
//! - **Mouse**: the trigger opens the list on the way down, so press, drag to an option and release
//!   chooses it; released away from both closes it again (Base UI).
//! - The popup is as wide as the field, or as its widest option if your look says how wide they are
//!   ([`ComboboxLook::option_width`]) and the window has room. What is wider scrolls sideways.
//! - A polite live region announces how many options are available.

use std::hash::Hash;
use std::ops::Range;

use crate::listbox::{named_group, Row, Rows};
use crate::tag_group::{Leave, Tag, TagGroup};
use bisque_core::collection::{contains_words, Filter};
use bisque_core::combobox::{self as machine, Effect, Event, ItemFilter, Key as CKey, OpenReason, Props, SelectReason};
use bisque_core::geometry::Side;
use bisque_core::navigation::Wrap;
use bisque_core::press::PressConfig;
use bisque_core::{Change, Collection, Item, PointerType, Section, Selection, SelectionConfig};
use egui::emath::GuiRounding;
use egui::text::{CCursor, CCursorRange, CharIndex};
use egui::{
    accesskit, Area, EventFilter, Frame, Id, Key, KeyboardShortcut, Modifiers, Order, Rect, Response, Role, ScrollArea, Sense, TextEdit, Ui, UiBuilder, Vec2,
};

/// The input part, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputState {
    /// The input has keyboard focus.
    pub focused: bool,
    /// Show a focus ring.
    pub focus_visible: bool,
    /// The list is open.
    pub open: bool,
    /// The pointer is over the combobox.
    pub hovered: bool,
    /// It can't be used.
    pub disabled: bool,
    /// Its value can't be changed.
    pub read_only: bool,
    /// Its value is invalid.
    pub invalid: bool,
    /// Where the list is, while it is open: below it, or above where there is more room.
    pub side: Option<Side>,
    /// The list is open and nothing matches.
    pub empty: bool,
}

/// The button that empties the combobox, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClearState {
    /// The pointer is over it.
    pub hovered: bool,
    /// It is being pressed.
    pub pressed: bool,
    /// It can't be used.
    pub disabled: bool,
}

/// The trigger (the button that opens the list), for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriggerState {
    /// The list is open.
    pub open: bool,
    /// The pointer is over the trigger.
    pub hovered: bool,
    /// The trigger is being pressed.
    pub pressed: bool,
    /// It can't be used.
    pub disabled: bool,
    /// Where the list is, while it is open.
    pub side: Option<Side>,
}

/// One option, for painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OptionState {
    /// The keyboard highlight is on it (Enter would choose it).
    pub highlighted: bool,
    /// It is the selected value.
    pub selected: bool,
    /// It can't be chosen.
    pub disabled: bool,
    /// It is being pressed.
    pub pressed: bool,
}

/// How a combobox is sized and painted. Implement this to give a combobox its look;
/// [`crate::wireframe::Wireframe`] is a bare outline look for demos and debugging.
pub trait ComboboxLook<K> {
    /// The size of the input including the trigger. It is narrower where there is less
    /// room, and higher when its text is.
    fn size(&self, ui: &Ui) -> Vec2 {
        Vec2::new(ui.spacing().text_edit_width, ui.spacing().interact_size.y + 6.0)
    }
    /// Width of the trigger at the end of the input (the left in right-to-left layouts).
    fn trigger_width(&self, ui: &Ui) -> f32 {
        ui.spacing().interact_size.y + 6.0
    }
    /// Width of the button that empties it, next to the trigger ([`Combobox::clearable`]).
    fn clear_width(&self, ui: &Ui) -> f32 {
        ui.spacing().interact_size.y + 2.0
    }
    /// Space between the input's edge and its text.
    fn text_margin(&self) -> Vec2 {
        Vec2::new(6.0, 3.0)
    }
    /// Height of one option row.
    fn option_height(&self, ui: &Ui) -> f32 {
        ui.spacing().interact_size.y.max(ui.text_style_height(&egui::TextStyle::Body)) + 4.0
    }
    /// How wide one option is as [`ComboboxLook::option`] paints it, with the space at its ends and for
    /// a mark that it may have. The popup is as wide as its input, and as its widest option if the window
    /// has room for that; else it scrolls sideways. `None` (default): what is wider than the popup is
    /// cut off.
    fn option_width(&self, ui: &Ui, item: &Item<K>) -> Option<f32> {
        let _ = (ui, item);
        None
    }
    /// How wide a section's heading is, as [`ComboboxLook::option_width`]. Give your own if you paint
    /// your own [`ComboboxLook::heading`].
    fn heading_width(&self, ui: &Ui, title: &str) -> Option<f32> {
        Some(text_width(ui, title, egui::TextStyle::Small.resolve(ui.style())) + 2.0 * self.text_margin().x)
    }
    /// The popup scrolls beyond this height.
    fn max_popup_height(&self) -> f32 {
        240.0
    }
    /// Paint the input's background and border (the text is drawn on top).
    fn input(&mut self, ui: &Ui, rect: Rect, state: &InputState);
    /// Paint the trigger.
    fn trigger(&mut self, ui: &Ui, rect: Rect, state: &TriggerState);
    /// Paint the button that empties it (default: a cross).
    fn clear(&mut self, ui: &Ui, rect: Rect, state: &ClearState) {
        let v = ui.visuals();
        let color = if state.hovered && !state.disabled { v.strong_text_color() } else { v.weak_text_color() };
        let cross = Rect::from_center_size(rect.center(), Vec2::splat(7.0));
        ui.painter().line_segment([cross.left_top(), cross.right_bottom()], (1.5, color));
        ui.painter().line_segment([cross.right_top(), cross.left_bottom()], (1.5, color));
    }
    /// Paint the popup's background.
    fn popup(&mut self, ui: &Ui, rect: Rect);
    /// Paint one option.
    fn option(&mut self, ui: &Ui, rect: Rect, item: &Item<K>, state: &OptionState);
    /// Paint a section's heading (default: its title, weak). It is as high as an option.
    fn heading(&mut self, ui: &Ui, rect: Rect, title: &str) {
        // Low in its row: nearer to its own options than to those before.
        let (x, align) = if crate::locale(ui.ctx()).is_rtl() {
            (rect.right() - self.text_margin().x, egui::Align2::RIGHT_BOTTOM)
        } else {
            (rect.left() + self.text_margin().x, egui::Align2::LEFT_BOTTOM)
        };
        ui.painter().text(egui::pos2(x, rect.bottom() - 3.0), align, title, egui::TextStyle::Small.resolve(ui.style()), ui.visuals().weak_text_color());
    }
    /// Paint what shows when nothing matches; `text` is the locale's "No results." string, or
    /// "Loading…" while the options are being loaded.
    fn empty(&mut self, ui: &Ui, rect: Rect, text: &str);
}

/// What [`Combobox::show`] returns.
pub struct ComboboxOutput<K> {
    /// The input's response.
    pub response: Response,
    /// The selection changed this frame (already written to your value), and why.
    pub changed: Option<Change<Option<K>, SelectReason>>,
    /// Multiple selection: the option that was chosen or dropped this frame (your selection already
    /// says which), and why.
    pub toggled: Option<Change<K, SelectReason>>,
    /// Multiple selection: the clear button dropped every option this frame.
    pub cleared: bool,
    /// The list is open.
    pub open: bool,
    /// Why it was opened.
    pub open_reason: Option<OpenReason>,
    /// What the user is searching for: the typed text, or nothing while the whole list shows. With
    /// [`Combobox::filtered`]`(false)`, find the options for this.
    pub query: String,
    /// The highlighted option, for showing more about it.
    pub highlighted: Option<K>,
    /// The options drawn, as a range of those that match. Load more when it nears the end.
    pub in_view: Range<usize>,
}

#[derive(Clone, Default)]
struct Memory {
    /// The trigger was pressed with the mouse, which is still down.
    armed: bool,
    /// See [`InputState::side`].
    side: Option<Side>,
    /// Where the highlight is in the list.
    highlight_at: Option<(Id, usize)>,
    /// The app's text as we last left it ([`Combobox::input_text`]).
    bound: Option<String>,
    popup_rect: Option<Rect>,
    widths: Widths,
    /// An input method (IME) composition is in progress: its keys aren't ours.
    composing: bool,
    /// The list's scroll offset last frame (to scroll a row into view without laying it out).
    scroll_offset: f32,
    /// See [`crate::hold_scroll`].
    hold: bool,
    /// The field was in view last frame.
    in_view: bool,
    /// Bring the highlight into view: it moved after the list was laid out.
    reveal: bool,
    /// The text the field had last frame. Another one was put there by us or by the app.
    shown: String,
    /// When it was last shown.
    frame: u64,
}

/// How wide the options of an open list are.
#[derive(Clone, Copy, Default)]
struct Widths {
    /// Stands for the options that were measured.
    of: Option<u64>,
    /// The widest of them.
    widest: f32,
    /// The widest there was since the list opened. The popup is as wide: only other options change
    /// that, and only to more. Not the rows in view: it would change while it is scrolled.
    popup: f32,
    /// The widest that was in view, if none like it was measured. The list scrolls that far.
    seen: f32,
    /// How wide the rows were when it scrolled sideways, and how far it was scrolled from where text starts.
    rows: f32,
    side: f32,
}

/// So many of the options with the longest names are measured, and as many by name and description.
const MEASURED: usize = 100;

impl Widths {
    /// Measure if these aren't the options of the last frame.
    fn measure<K>(&mut self, ui: &Ui, look: &impl ComboboxLook<K>, items: &[Item<K>], sections: &[Section]) {
        let texts = items.iter().map(|i| (&i.label, i.description.len())).chain(sections.iter().map(|s| (&s.title, usize::MAX)));
        // Not all of what they say: this is every frame, and one that is missed still scrolls.
        let of = texts.fold(0_u64, |h, (label, more)| {
            let ends = [label.as_bytes().first(), label.as_bytes().last()].map(|b| u64::from(b.copied().unwrap_or(0)));
            (h.rotate_left(5) ^ (label.len() as u64) ^ (more as u64) << 20 ^ ends[0] << 40 ^ ends[1] << 48).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        });
        if self.of.replace(of) == Some(of) {
            return;
        }
        let long = |s: &str| s.chars().map(|c| 1 + usize::from(c >= '\u{1100}')).sum::<usize>();
        let names = longest(items, |i| long(&i.label));
        let all = if items.len() > MEASURED { longest(items, |i| long(&i.label) + long(&i.description)) } else { Vec::new() };
        let options = names.into_iter().chain(all).filter_map(|i| look.option_width(ui, i));
        let headings = longest(sections, |s| long(&s.title)).into_iter().filter(|s| !s.title.is_empty()).filter_map(|s| look.heading_width(ui, &s.title));
        self.widest = options.chain(headings).fold(0.0, f32::max);
        self.popup = self.popup.max(self.widest);
        (self.seen, self.side, self.rows) = (0.0, 0.0, 0.0);
    }
}

/// Those with the highest `size`, at most [`MEASURED`].
fn longest<T>(all: &[T], size: impl Fn(&T) -> usize) -> Vec<&T> {
    if all.len() <= MEASURED {
        return all.iter().collect();
    }
    let mut by: Vec<(usize, usize)> = all.iter().map(&size).zip(0..).collect();
    by.select_nth_unstable_by(MEASURED, |a, b| b.cmp(a));
    by[..MEASURED].iter().map(|&(_, i)| &all[i]).collect()
}

/// How wide a text in one line is.
pub(crate) fn text_width(ui: &Ui, text: &str, font: egui::FontId) -> f32 {
    ui.painter().layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER).size().x
}

/// The options of a [`Combobox`]: a list of items, or a [`Collection`] with its sections.
#[derive(Clone, Copy, Debug)]
pub struct ComboboxItems<'a, K> {
    items: &'a [Item<K>],
    sections: &'a [Section],
}

impl<'a, K> From<&'a [Item<K>]> for ComboboxItems<'a, K> {
    fn from(items: &'a [Item<K>]) -> Self {
        Self { items, sections: &[] }
    }
}

impl<'a, K> From<&'a Vec<Item<K>>> for ComboboxItems<'a, K> {
    fn from(items: &'a Vec<Item<K>>) -> Self {
        Self { items, sections: &[] }
    }
}

impl<'a, K, const N: usize> From<&'a [Item<K>; N]> for ComboboxItems<'a, K> {
    fn from(items: &'a [Item<K>; N]) -> Self {
        Self { items, sections: &[] }
    }
}

impl<'a, K: Clone + Eq + Hash> From<&'a Collection<K>> for ComboboxItems<'a, K> {
    fn from(c: &'a Collection<K>) -> Self {
        Self { items: c.items(), sections: c.sections() }
    }
}

enum Value<'a, K: Eq + Hash> {
    Single(&'a mut Option<K>),
    Multiple(&'a Collection<K>, &'a mut Selection<K>),
    /// Free text with suggestions ([`crate::Autocomplete`]).
    Text(&'a mut String),
}

/// What happened to free text.
#[derive(Default)]
pub(crate) struct TextOutput {
    changed: bool,
    pub submitted: bool,
}

/// Rows of one section (or of none), and where they go.
type Run = (Option<usize>, Vec<(Row, Rect)>);

/// The least an input shrinks to in a narrow place.
const MIN_WIDTH: f32 = 64.0;

const MULTIPLE: SelectionConfig = SelectionConfig::MULTIPLE;

/// Draws a chosen option as a chip.
type Chips<'a, K> = Box<dyn FnMut(&mut Ui, &Item<K>, &mut Tag) + 'a>;

/// A headless combobox bound to an `Option<K>`, or with [`Combobox::multiple`] to a [`Selection`].
pub struct Combobox<'a, K: Eq + Hash> {
    pub(crate) label: String,
    items: ComboboxItems<'a, K>,
    value: Value<'a, K>,
    placeholder: Option<String>,
    allow_custom_value: bool,
    /// Free text: the highlighted option's label shows in the input.
    pub(crate) inline: bool,
    pub(crate) complete_typing: bool,
    /// What the input tells a screen reader about its completion.
    pub(crate) completes: Option<accesskit::AutoComplete>,
    auto_highlight: bool,
    wrap: Wrap,
    disabled: bool,
    pub(crate) read_only: bool,
    pub(crate) required: bool,
    pub(crate) invalid: bool,
    pub(crate) loading: bool,
    pub(crate) clearable: bool,
    pub(crate) open_on_click: bool,
    pub(crate) description: String,
    filter: Option<Filter<'a>>,
    matches: Option<ItemFilter<'a, K>>,
    pub(crate) given: bool,
    known: &'a [Item<K>],
    input_text: Option<&'a mut String>,
    id_salt: Option<Id>,
    chips: Option<Chips<'a, K>>,
}

impl<'a, K> Combobox<'a, K>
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
    /// Is it marked as wrong, for a look that shows it?
    pub fn is_invalid(&self) -> bool {
        self.invalid
    }
    /// Can it have several values, for a look that shows them as tags?
    pub fn is_multiple(&self) -> bool {
        matches!(self.value, Value::Multiple(..))
    }

    /// A combobox named `label` choosing one of `items` into `selected`. `items` is a list of
    /// [`Item`]s, or a [`Collection`] if it has sections.
    pub fn new(label: impl Into<String>, items: impl Into<ComboboxItems<'a, K>>, selected: &'a mut Option<K>) -> Self {
        Self::of(label.into(), items.into(), Value::Single(selected))
    }

    /// A combobox choosing any number of `items`. The list stays open while choosing. Show what is
    /// chosen near the input; screen readers hear it as the input's description.
    pub fn multiple(label: impl Into<String>, items: &'a Collection<K>, selected: &'a mut Selection<K>) -> Self {
        Self::of(label.into(), items.into(), Value::Multiple(items, selected))
    }

    /// Free text with suggestions.
    pub(crate) fn text(label: String, items: ComboboxItems<'a, K>, value: &'a mut String) -> Self {
        Self::of(label, items, Value::Text(value))
    }

    fn of(label: String, items: ComboboxItems<'a, K>, value: Value<'a, K>) -> Self {
        Self {
            label,
            items,
            value,
            placeholder: None,
            allow_custom_value: false,
            inline: false,
            complete_typing: false,
            completes: Some(accesskit::AutoComplete::List),
            auto_highlight: false,
            wrap: Wrap::Stop,
            disabled: false,
            read_only: false,
            required: false,
            invalid: false,
            loading: false,
            clearable: false,
            open_on_click: false,
            description: String::new(),
            filter: None,
            matches: None,
            given: false,
            known: &[],
            input_text: None,
            id_salt: None,
            chips: None,
        }
    }

    /// Text shown in the empty input.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// Keep typed text that matches no option, and choose nothing then. Read it with
    /// [`Combobox::input_text`].
    pub fn allow_custom_value(mut self, allow: bool) -> Self {
        self.allow_custom_value = allow;
        self
    }

    /// Highlight the first match while typing, so Enter picks it.
    pub fn auto_highlight(mut self, auto: bool) -> Self {
        self.auto_highlight = auto;
        self
    }

    /// Let the arrow keys wrap around the list.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = if wrap { Wrap::Wrap } else { Wrap::Stop };
        self
    }

    /// Disable it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The value can't be changed. The list still opens, to look through it (Base UI).
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// A value is required (announced).
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// The current value is invalid (announced). Say what is wrong in the description.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Help or an error text for screen readers. Show it near the input yourself.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = text.into();
        self
    }

    /// The options are still being loaded: an empty list says so instead of "No results.".
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Show a button that empties it, while there is something to empty. Its room is kept free
    /// when there isn't.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Open the list with a click in the input too, as Base UI does (default: only by typing, the
    /// arrow keys and the button, as React Aria does).
    pub fn open_on_click(mut self, open: bool) -> Self {
        self.open_on_click = open;
        self
    }

    /// A stable identity. Without one the combobox is identified by its label and its position
    /// among its siblings (like egui's own `TextEdit`), so two with the same label can sit side
    /// by side; set one when widgets before it come and go, or its text and open state reset.
    pub fn id_salt(mut self, salt: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id_salt = Some(Id::unique(salt));
        self
    }

    /// Replace the default filter (every typed word appears in the label, ignoring case).
    pub fn filter(mut self, filter: Filter<'a>) -> Self {
        self.filter = Some(filter);
        self
    }

    /// Replace the default filter by one that sees the whole item, to find an option by more than
    /// its label.
    pub fn filter_items(mut self, matches: ItemFilter<'a, K>) -> Self {
        self.matches = Some(matches);
        self
    }

    /// Show only options that match the text (the default). Pass `false` if `items` are already the
    /// right ones, such as the answer of a search service to [`ComboboxOutput::query`], in its
    /// order. What is chosen needn't be among them: its name is remembered.
    pub fn filtered(mut self, filtered: bool) -> Self {
        self.given = !filtered;
        self
    }

    /// With [`Combobox::filtered`]`(false)`: the items of what was chosen before the first answer,
    /// for their names.
    pub fn known(mut self, items: &'a [Item<K>]) -> Self {
        self.known = items;
        self
    }

    /// Bind the text in the input: read it, for a custom value, or change it, for example to empty
    /// it after a choice.
    pub fn input_text(mut self, text: &'a mut String) -> Self {
        self.input_text = Some(text);
        self
    }

    /// Show it in the plain look, with its name above it and its description below ([`crate::plain::ComboboxPaint`]). What
    /// is chosen of several is shown as [`crate::plain::tag`]s, unless you gave [`Combobox::chips`].
    pub fn ui(mut self, ui: &mut Ui) -> ComboboxOutput<K> {
        let (label, says, invalid, width) = (self.label.clone(), self.description.clone(), self.invalid, crate::plain::field_width(ui));
        if self.chips.is_none() && matches!(self.value, Value::Multiple(..)) {
            self = self.chips(crate::plain::tag);
        }
        crate::plain::labelled(ui, &label, &says, invalid, width, |ui| self.show(ui, &mut crate::plain::ComboboxPaint::new(width)))
    }

    /// Show what is chosen as chips above the input ([`Combobox::multiple`] only), each drawn by
    /// `chip`; draw its remove button with [`Tag::remove`]. As in Base UI, the chips are no Tab
    /// stop: Left at the start of the input goes to the last one, and Backspace in the empty input
    /// removes it.
    pub fn chips(mut self, chip: impl FnMut(&mut Ui, &Item<K>, &mut Tag) + 'a) -> Self {
        self.chips = Some(Box::new(chip));
        self
    }

    /// Show the combobox.
    pub fn show(self, ui: &mut Ui, look: &mut impl ComboboxLook<K>) -> ComboboxOutput<K> {
        self.run(ui, look).0
    }

    pub(crate) fn run(self, ui: &mut Ui, look: &mut impl ComboboxLook<K>) -> (ComboboxOutput<K>, TextOutput) {
        if self.chips.is_none() {
            return self.lay_out(ui, look);
        }
        // The chips are above the input, also in a line. As one widget for the app's `Ui`, so egui
        // numbers what comes after it the same with chips and without.
        ui.with_layout(crate::column(ui.ctx()), |ui| self.lay_out(ui, look)).inner
    }

    fn lay_out(mut self, ui: &mut Ui, look: &mut impl ComboboxLook<K>) -> (ComboboxOutput<K>, TextOutput) {
        let ctx = ui.ctx().clone();
        let id = match self.id_salt {
            Some(salt) => ui.make_persistent_id(("bisque::combobox", salt)),
            None => ui.next_auto_id().with(("bisque::combobox", &self.label)),
        };
        let input_id = id.with("input");
        let listbox_id = id.with("listbox");
        let trigger_id = id.with("trigger");
        let memory_id = id.with("memory");
        let disabled = self.disabled || !ui.is_enabled();
        let read_only = self.read_only;

        let mut m: machine::Combobox<K> = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let mut mem: Memory = ctx.data(|d| d.get_temp(memory_id)).unwrap_or_default();
        let filter: Filter<'_> = self.filter.unwrap_or(&contains_words);
        let ComboboxItems { items, sections } = self.items;
        let mut value = self.value;
        let locale = crate::locale::locale(&ctx);

        // The chips, before anything looks at the selection: what is removed is gone at once.
        let mut unchosen = Vec::new();
        let mut chips = ChipsShown { group: Id::NULL, keys: Vec::new(), rect: Rect::NOTHING };
        let mut leave = None;
        if let (Value::Multiple(all, chosen), true) = (&value, self.given) {
            m.remember(self.known.iter().chain(items), |k| chosen.is_selected(all, &MULTIPLE, k));
        }
        if let (Some(chip), Value::Multiple(all, chosen)) = (&mut self.chips, &mut value) {
            let tags = Collection::new(chosen_items(all, chosen, self.given.then(|| m.chosen())).cloned().collect());
            if !tags.is_empty() {
                let name = locale.text().chosen(&self.label).into_owned();
                let group = TagGroup::new(name, &tags).removable(true).locked(read_only).disabled(disabled).chips();
                // Its own id: the input's doesn't depend on whether there are chips.
                let out = ui.scope_builder(UiBuilder::new().scope_id(id.with("chips")), |ui| group.run(ui, chip)).inner;
                unchosen = out.0.removed;
                chips = ChipsShown { group: out.0.response.id, keys: tags.items().iter().map(|t| t.key.clone()).collect(), rect: out.0.response.rect };
                leave = out.1;
            }
        }
        // A press on the chips is one on the field: the input has the focus, and an open list
        // stays open (Base UI).
        let pressed_at = ctx.input(|i| i.pointer.interact_pos().filter(|_| i.pointer.any_pressed() || i.pointer.any_released()));
        // Not through a popup that covers them, nor where they are scrolled out of view.
        let shown = chips.rect.intersect(ui.clip_rect());
        let on_chips = !disabled && pressed_at.is_some_and(|p| shown.contains(p) && ctx.layer_id_at(p) == Some(ui.layer_id()));
        if leave.is_some() || on_chips {
            ctx.memory_mut(|m| m.request_focus(input_id));
        }
        let selected_before = match &value {
            Value::Single(v) => (**v).clone(),
            Value::Multiple(..) | Value::Text(_) => None,
        };
        let is_chosen = |k: &K| match &value {
            Value::Single(_) | Value::Text(_) => false,
            Value::Multiple(all, chosen) => chosen.is_selected(all, &MULTIPLE, k),
        };
        let multiple = matches!(value, Value::Multiple(..));
        let free_text = matches!(value, Value::Text(_));
        let mut text_output = TextOutput::default();
        let props = Props {
            sections,
            multiple: multiple.then_some(&is_chosen as &dyn Fn(&K) -> bool),
            allow_custom_value: self.allow_custom_value,
            free_text,
            read_only,
            loading: self.loading,
            inline: self.inline,
            complete_typing: self.complete_typing,
            auto_highlight: self.auto_highlight,
            wrap: self.wrap,
            filter,
            matches: self.matches,
            given: self.given,
            known: self.known,
            ..Props::new(items, selected_before.as_ref())
        };
        let mut fx: Vec<Effect<K>> = unchosen.into_iter().map(|k| Effect::Toggle(Change::new(k, SelectReason::Removed))).collect();
        let mut announcements: Vec<String> = Vec::new();
        if let Value::Text(text) = &value {
            if text.as_str() != m.value() {
                m.set_value(text);
            }
        }
        // On the first frame the chosen option names the text, unless the app has one already.
        if let Some(text) = &self.input_text {
            let new = mem.bound.as_ref().map_or(!text.is_empty(), |b| b != *text);
            if new {
                m.sync(&props, &mut fx);
                m.set_value(text);
            }
        }
        m.sync(&props, &mut fx);
        // Not shown last frame: whatever it is in went away, and the list with it.
        let frame = ctx.cumulative_frame_nr();
        // Nor is there a list of a disabled one.
        if (std::mem::replace(&mut mem.frame, frame) + 1 < frame || disabled) && m.is_open() {
            m.send(&props, Event::Collapse, &mut fx);
        }
        if leave == Some(Leave::Open) {
            m.send(&props, Event::Key(CKey::Down), &mut fx);
        }

        // Keys the combobox wants, taken before the text field sees them.
        let had_focus = ctx.memory(|mem| mem.has_focus(input_id));
        // IME: between a non-empty preedit and its commit, Enter/Escape/arrows drive the input
        // method's candidate window. Some platforms still deliver those keys; never act on them.
        let ime_busy = crate::composing(&ctx, &mut mem.composing);
        if had_focus && !disabled && !ime_busy {
            const KEYS: [(Modifiers, Key, CKey); 8] = [
                (Modifiers::ALT, Key::ArrowDown, CKey::AltDown),
                (Modifiers::ALT, Key::ArrowUp, CKey::AltUp),
                (Modifiers::NONE, Key::ArrowDown, CKey::Down),
                (Modifiers::NONE, Key::ArrowUp, CKey::Up),
                (Modifiers::NONE, Key::PageDown, CKey::PageDown),
                (Modifiers::NONE, Key::PageUp, CKey::PageUp),
                (Modifiers::NONE, Key::Enter, CKey::Enter),
                (Modifiers::NONE, Key::Escape, CKey::Escape),
            ];
            // Each press, in order: a slow frame can hold several. Outside `input_mut`, as the
            // app's filter may use the context.
            let mut events = ui.input_mut(|i| std::mem::take(&mut i.events));
            // From the input to the chips: only from the start of its text, and before typing.
            let mut at_start = !read_only && !chips.keys.is_empty() && caret_at_start(&ctx, input_id);
            let mut empty = m.text.is_empty();
            let back = [Key::ArrowLeft, Key::ArrowRight][usize::from(locale.is_rtl())];
            let mut to_chips = false;
            events.retain(|event| {
                if to_chips {
                    return true;
                }
                if let egui::Event::Key { key, pressed: true, modifiers, .. } = event {
                    if at_start && *key == back && !modifiers.any() {
                        crate::tag_group::enter_at_end(&ctx, chips.group);
                        to_chips = true;
                        return false;
                    }
                    if empty && !read_only && *key == Key::Backspace && !modifiers.any() {
                        if let Some(last) = chips.keys.pop() {
                            fx.push(Effect::Toggle(Change::new(last, SelectReason::Removed)));
                            return false;
                        }
                    }
                }
                if matches!(event, egui::Event::Text(_) | egui::Event::Paste(_)) {
                    (at_start, empty) = (false, false);
                }
                let egui::Event::Key { key, pressed: true, modifiers, repeat, .. } = event else { return true };
                let Some(&(_, _, ck)) = KEYS.iter().find(|(m, k, _)| k == key && modifiers.matches_logically(*m)) else { return true };
                if m.wants_key(&props, ck) {
                    m.send(&props, Event::Key(ck), &mut fx);
                    return false;
                }
                let heard = matches!(ck, CKey::Enter if free_text || self.allow_custom_value) || (free_text && ck == CKey::Escape);
                if heard && !repeat {
                    // Not ours to take, but the list hears of it.
                    m.send(&props, Event::Key(ck), &mut fx);
                    text_output.submitted |= ck == CKey::Enter;
                }
                true
            });
            ui.input_mut(|i| i.events = events);
            // Keys we watch but leave in place: Tab still moves focus, the rest move the caret.
            let (tab, caret) = ui.input(|i| {
                let caret = [Key::ArrowLeft, Key::ArrowRight, Key::Home, Key::End].iter().any(|&k| i.key_pressed(k));
                (i.key_pressed(Key::Tab), caret)
            });
            if caret {
                m.send(&props, Event::Key(CKey::Caret), &mut fx);
            }
            if tab {
                m.send(&props, Event::Key(CKey::Tab), &mut fx);
            }
        }
        if !disabled {
            let at = crate::AtActions::read(&ctx, input_id);
            if at.expand {
                m.send(&props, Event::Expand, &mut fx);
                // An open list has the focus in its field, whose keys it needs.
                fx.push(Effect::FocusInput);
            }
            if at.collapse {
                m.send(&props, Event::Collapse, &mut fx);
            }
        }

        // Layout: one rect for the whole control, the trigger at its end. A field gets narrower
        // before it sticks out, as egui's own do; in a line that wraps, the room is a whole line.
        let mut size = look.size(ui);
        size.x = size.x.min(ui.available_width().max(MIN_WIDTH));
        // Large text needs a higher field.
        size.y = size.y.max(ui.text_style_height(&egui::TextStyle::Body) + 2.0 * look.text_margin().y);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let hovered = !disabled && ui.rect_contains_pointer(rect);
        // Free text has no trigger: its list is only a help while typing.
        let trigger_width = if free_text { 0.0 } else { look.trigger_width(ui) };
        let rtl = locale.is_rtl();
        let (trigger_rect, text_rect) = if rtl {
            let (trigger, text) = rect.split_left_right_at_x(rect.min.x + trigger_width);
            (trigger, text)
        } else {
            let (text, trigger) = rect.split_left_right_at_x(rect.max.x - trigger_width);
            (trigger, text)
        };
        // Its room is there without the button too, so that the text doesn't move.
        let clear_width = if self.clearable { look.clear_width(ui) } else { 0.0 };
        let (clear_rect, text_rect) = if rtl {
            text_rect.split_left_right_at_x(text_rect.min.x + clear_width)
        } else {
            let (text, clear) = text_rect.split_left_right_at_x(text_rect.max.x - clear_width);
            (clear, text)
        };
        let text_rect = text_rect.shrink2(look.text_margin());

        look.input(
            ui,
            rect,
            &InputState {
                focused: had_focus,
                focus_visible: had_focus && crate::modality::focus_visible(&ctx),
                open: m.is_open(),
                hovered,
                disabled,
                read_only,
                invalid: self.invalid,
                side: mem.side,
                empty: m.is_open() && m.visible().is_empty(),
            },
        );

        // The text field. When its text was replaced, the caret goes to the end, as in a browser;
        // egui would leave it where it was, in the middle of the new text. A completion of
        // what was typed is selected, so that typing replaces it.
        if m.text != mem.shown {
            if let Some(mut state) = TextEdit::load_state(&ctx, input_id) {
                let end = CCursor::new(m.text.chars().count());
                let from = m.completion().map_or(end, CCursor::new);
                state.cursor.set_char_range(Some(CCursorRange::two(from, end)));
                state.store(&ctx, input_id);
            }
            mem.shown.clone_from(&m.text);
        }
        // Text that can be selected and copied but not edited.
        let mut fixed;
        let edit = if read_only {
            fixed = m.text.as_str();
            TextEdit::singleline(&mut fixed).align(egui::Align2::LEFT_CENTER)
        } else {
            TextEdit::singleline(&mut m.text).align(egui::Align2::LEFT_CENTER)
        };
        let keys = EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            // Always: egui would otherwise drop focus on Escape (browsers keep it in the input).
            // The key itself still reaches the app when we don't use it.
            escape: true,
            ..Default::default()
        };
        if !disabled {
            crate::host::keep_keys(&ctx, input_id, keys);
        }
        crate::press::let_go_disabled(&ctx, input_id, disabled);
        let mut edit = edit
            .id(input_id)
            .frame(Frame::NONE)
            .return_key(None::<KeyboardShortcut>)
            .desired_width(text_rect.width())
            .align(if rtl { egui::Align2::RIGHT_CENTER } else { egui::Align2::LEFT_CENTER })
            .interactive(!disabled)
            .event_filter(keys);
        if let Some(placeholder) = &self.placeholder {
            edit = edit.hint_text(placeholder.as_str());
        }
        if disabled {
            edit = edit.text_color(ui.visuals().weak_text_color());
        }
        let mut input = ui.put(text_rect, edit);
        crate::reveal_focus(ui, input_id, rect);
        // Typing the last letter of a completion changes only what is selected.
        let end = m.text.chars().count();
        let inserted = !read_only && input.has_focus() && inserted_last(&ctx) && caret_at(&ctx, input_id, end);
        let edited = m.text != mem.shown || (inserted && m.completion().is_some_and(|from| from < end));
        if edited {
            mem.shown.clone_from(&m.text);
        }
        // The list doesn't stay without its field when that is scrolled away; typing brings it back.
        let in_view = ui.clip_rect().intersect(ctx.content_rect()).intersects(rect);
        if m.is_open() && mem.in_view && !in_view && !edited {
            m.send(&props, Event::Collapse, &mut fx);
        }
        if edited && !in_view {
            crate::show_rect(ui, rect);
        }
        mem.in_view = in_view;
        // egui also says "changed" for Backspace in an empty field.
        input.flags.set(egui::response::Flags::CHANGED, edited);
        // A composition ends with the text it already had; now it may be completed.
        let composed = self.complete_typing && inserted && ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Ime(egui::ImeEvent::Commit(_)))));
        if edited || composed {
            m.send(&props, if inserted { Event::TextInserted } else { Event::TextEdited }, &mut fx);
        }
        if input.lost_focus() {
            // A click on our own trigger or popup takes egui focus away; those clicks give it back.
            let pointer = ctx.input(|i| i.pointer.interact_pos());
            // (Not if something else has the focus, or a modal dialog opened over it: then the pointer only
            // happens to be there.)
            let popup = egui::LayerId::new(Order::Foreground, id.with("popup"));
            let elsewhere = ctx.memory(|m| m.focused()).is_some_and(|f| crate::host::layer_of(&ctx, f) != Some(popup));
            let inert = !crate::host::at_actions_allowed(&ctx, ui.layer_id());
            let on_it = pointer.is_some_and(|p| trigger_rect.contains(p) || mem.popup_rect.is_some_and(|r| r.contains(p)));
            let ours = on_it && !elsewhere && !inert;
            // (Also with the right button, or on an option that can't be chosen.)
            if on_chips || (ours && ctx.input(|i| i.pointer.any_click())) {
                input.request_focus();
            } else if !ours && !mem.armed {
                m.send(&props, Event::Blur, &mut fx);
            }
        }

        // Not `clicked()`, which a slow click isn't for egui. Keys are for the text.
        let press = crate::press::drive(&input, PressConfig { enter: false, space: false, disabled });
        if press.activated.is_some() {
            if m.is_open() {
                m.send(&props, Event::TextPressed, &mut fx);
            } else if self.open_on_click {
                m.send(&props, Event::InputPressed, &mut fx);
            }
        }

        // The clear button, not focusable either (Base UI), while there is something to clear.
        let has_value = match &value {
            Value::Single(v) => v.is_some(),
            Value::Multiple(_, chosen) => !chosen.is_empty(),
            Value::Text(text) => !text.is_empty(),
        };
        let clear_id = id.with("clear");
        let mut clear_pressed = false;
        if self.clearable && has_value {
            let button = ui.interact(clear_rect, clear_id, Sense::CLICK);
            let off = disabled || read_only;
            let press = crate::press::drive(&button, PressConfig::BUTTON.disabled(off));
            clear_pressed = press.activated.is_some();
            if clear_pressed {
                m.send(&props, Event::ClearPressed, &mut fx);
            }
            look.clear(ui, clear_rect, &ClearState { hovered: crate::press::is_over(&button), pressed: press.is_pressed, disabled: off });
            crate::a11y(&ctx, clear_id, |n| {
                n.set_role(Role::Button);
                n.set_label(locale.text().clear().into_owned());
                n.set_bounds(crate::bounds(clear_rect));
                n.add_action(accesskit::Action::Click);
                if off {
                    n.set_disabled();
                }
            });
        }

        // The trigger: pressable, not focusable (APG: the button is outside the tab order).
        if !free_text {
            let trigger = ui.interact(trigger_rect, trigger_id, Sense::CLICK);
            let trigger_press = crate::press::drive(&trigger, PressConfig::BUTTON.disabled(disabled));
            // A mouse press toggles at once; its release must not toggle back.
            let (down, touch) = ctx.input(|i| (i.pointer.primary_pressed(), i.any_touches()));
            mem.armed &= !down;
            if !disabled && !touch && crate::press::is_over(&trigger) && crate::press::primary_down_plain(&ctx) {
                m.send(&props, Event::TriggerPressed, &mut fx);
                mem.armed = m.is_open();
            } else if trigger_press.activated.is_some_and(|p| !matches!(p, PointerType::Mouse | PointerType::Pen))
                || (!disabled && crate::expand_requested(&ctx, trigger_id, m.is_open()))
            {
                m.send(&props, Event::TriggerPressed, &mut fx);
            }
            look.trigger(
                ui,
                trigger_rect,
                &TriggerState { open: m.is_open(), hovered: crate::press::is_over(&trigger), pressed: trigger_press.is_pressed, disabled, side: mem.side },
            );
        }

        // The popup.
        let released = mem.armed && ctx.input(|i| i.pointer.any_released());
        let mut in_view = 0..0;
        let mut option_events: Vec<Event<K>> = Vec::new();
        // Whether the listbox node is in this frame's tree. A new Area's first frame is an
        // invisible sizing pass that egui doesn't expose, so the list can be open but not there
        // yet; pointing `controls` or `active_descendant` at it then makes AccessKit's platform
        // adapter panic (0014).
        let mut listbox_exposed = false;
        if m.is_open() {
            let reveal = std::mem::take(&mut mem.reveal).then(|| m.highlighted().cloned()).flatten();
            let scroll_to = fx.iter().rev().find_map(|e| match e {
                Effect::ScrollIntoView(k) => Some(k.clone()),
                _ => None,
            });
            // The app's next results put the highlighted option somewhere else.
            let at = m.highlighted().filter(|_| self.given).and_then(|k| Some((listbox_id.with(k), m.visible().iter().position(|&i| &items[i].key == k)?)));
            let moved = matches!((at, std::mem::replace(&mut mem.highlight_at, at)), (Some((k, at)), Some((k0, at0))) if k == k0 && at != at0);
            let follow = m.highlighted().cloned().filter(|_| moved);
            let scroll_to = scroll_to.or(reveal).or(follow);
            let opening = mem.popup_rect.is_none();
            crate::hold_scroll(&ctx, &mut mem.hold, scroll_to.is_some() || edited);
            let option_height = look.option_height(ui);
            let visible = m.visible().to_vec();
            let shown_sections = m.visible_sections(&props);
            let rows = Rows::new(&shown_sections, visible.len());
            // As wide as its options, in the window; those that are wider scroll sideways too. (Bars that
            // take room are beside and below the rows.)
            let widths = &mut mem.widths;
            if items.first().is_some_and(|i| look.option_width(ui, i).is_some()) || !sections.is_empty() || widths.of.is_some() {
                widths.measure(ui, &*look, items, sections);
            }
            if opening || edited {
                (widths.side, widths.rows) = (0.0, 0.0);
            }
            let bar_room = ui.spacing().scroll.allocated_width();
            let need = if widths.popup > 0.0 { (widths.popup + bar_room).ceil() } else { 0.0 };
            let popup_width = rect.width().max(need).min(crate::position::room(&ctx).x);
            let across = widths.widest.max(widths.seen);
            let sideways = !visible.is_empty() && across > 0.0 && across + bar_room > popup_width + 0.5;
            let row_width = if sideways { across.max(popup_width) } else { popup_width };
            let (bar, most) = if sideways { (bar_room, (look.max_popup_height() - bar_room).max(option_height)) } else { (0.0, look.max_popup_height()) };
            let content_height = (rows.count.max(1) as f32 * option_height).min(most) + bar;
            // Floating UI port, Base UI defaults: below, start-aligned; flips up when there's no
            // room; the list shrinks to the room left (and scrolls).
            let mut config = bisque_core::position::Config::popup(bisque_core::position::Placement::BOTTOM_START, crate::position::boundary(&ctx), 2.0);
            config.rtl = locale.is_rtl();
            // Without room for a row it is over its field, but no more than one row of it.
            let size = Vec2::new(popup_width, content_height);
            let placed = crate::position::place_list(rect, size, crate::position::dropdown(config), option_height + bar, option_height + bar);
            let popup_rect = crate::position::from_core(placed.rect());
            // On whole pixels, where egui puts the area.
            let popup_rect = popup_rect.translate(popup_rect.min.round_to_pixels(ctx.pixels_per_point()) - popup_rect.min);
            mem.side = Some(placed.placement.side);
            let content_height = popup_rect.height() - bar;
            // How far it can be scrolled sideways; and rows that don't scroll so end where the bar beside them begins.
            let beside = if rows.count as f32 * option_height > content_height + 0.5 { bar_room } else { 0.0 };
            let row_width = if sideways { row_width } else { row_width - beside };
            let pos = popup_rect.min;
            mem.popup_rect = Some(popup_rect);
            let highlighted = m.highlighted().cloned();
            let pointer_moved = ctx.input(|i| i.pointer.delta() != Vec2::ZERO);
            let is_selected = |k: &K| if multiple { is_chosen(k) } else { selected_before.as_ref() == Some(k) };
            // A suggestion is never "selected" or "not selected".
            let said = |selected: bool| (!free_text).then_some(selected);
            let label = &self.label;
            let scroll_offset = mem.scroll_offset;
            let mut new_offset = None;
            let mut seen = 0.0_f32;
            let nothing = if self.loading { locale.text().loading() } else { locale.text().no_results() };

            // A layer opened from the enclosing overlay (if any): a press in the list isn't
            // outside a dialog it sits in, and egui keeps the list above that dialog.
            let popup_layer = egui::LayerId::new(Order::Foreground, id.with("popup"));
            crate::overlay::passive_layer(&ctx, id.with("popup"), popup_layer, popup_rect);
            Area::new(id.with("popup")).order(Order::Foreground).fixed_pos(pos).constrain(false).show(&ctx, |ui| {
                ui.set_min_size(popup_rect.size());
                ui.set_max_width(popup_rect.width());
                look.popup(ui, popup_rect);
                listbox_exposed = !ui.is_sizing_pass() && ui.is_visible();
                let listbox = ui.interact(popup_rect, listbox_id, Sense::hover());
                crate::a11y(&ctx, listbox_id, |n| {
                    n.set_role(Role::ListBox);
                    n.set_label(label.as_str());
                    n.set_size_of_set(visible.len());
                    if multiple {
                        n.set_multiselectable();
                    }
                    if read_only {
                        n.set_read_only();
                    }
                    if self.loading {
                        n.set_busy();
                    }
                    n.set_bounds(crate::bounds(listbox.rect));
                });
                // Options wider than the popup are cut off at its edge, until they are scrolled to.
                ui.set_clip_rect(ui.clip_rect().intersect(popup_rect));
                ui.spacing_mut().item_spacing.y = 0.0;
                if visible.is_empty() {
                    let (erect, _) = ui.allocate_exact_size(Vec2::new(popup_rect.width(), option_height), Sense::hover());
                    look.empty(ui, erect, &nothing);
                    return;
                }
                // Virtualized: only the rows in view are laid out and exposed (as React Aria's
                // virtualizer does); every option still reports its place as "N of M". Scrolling a
                // row into view is computed from its index, since it may not be laid out.
                // (egui makes no scroll area lower than 64 points by itself: the rest would be cut off.)
                let mut area =
                    ScrollArea::new([sideways, true]).max_height(content_height + bar).min_scrolled_height(content_height).auto_shrink([false, true]);
                let end = row_width + beside - popup_width;
                let mut wanted = None;
                if sideways {
                    area = area.max_width(popup_width).min_scrolled_width(popup_width - beside);
                    if mem.widths.rows != row_width {
                        // From where the text starts, or what is seen stays there.
                        let to = if rtl { end - mem.widths.side } else { mem.widths.side };
                        area = area.horizontal_scroll_offset(to);
                        wanted = Some(to);
                        crate::no_bounce(ui);
                    }
                }
                if let Some(at) = scroll_to.as_ref().and_then(|k| visible.iter().position(|&i| &items[i].key == k)) {
                    // The first option of a section brings its heading along.
                    let row = rows.row_of(at);
                    let (top, bottom) = ((row - usize::from(rows.heading_above(at))) as f32 * option_height, (row + 1) as f32 * option_height);
                    let current = scroll_offset;
                    let target = if opening {
                        // With what is around it in view, as far as the list goes.
                        ((top + bottom - content_height) / 2.0).min(rows.count as f32 * option_height - content_height).max(0.0)
                    } else if top < current {
                        top
                    } else if bottom > current + content_height {
                        bottom - content_height
                    } else {
                        current
                    };
                    // (egui remembers where the list was when it closed.)
                    if opening || target != current {
                        area = area.vertical_scroll_offset(target);
                        crate::no_bounce(ui);
                    }
                } else if edited || opening {
                    // New matches: the best are first.
                    area = area.vertical_scroll_offset(0.0);
                }
                let highlighted_at = highlighted.as_ref().and_then(|k| visible.iter().position(|&i| &items[i].key == k));
                let output = area.show_rows(ui, option_height, rows.count, |ui, range| {
                    in_view = rows.options(&range);
                    ui.scope_builder(UiBuilder::new().accessibility_parent(listbox_id), |ui| {
                        let (origin, first) = (ui.max_rect().min, range.start);
                        let rect_of = |row: usize| {
                            let y = (row as f32 - first as f32) * option_height;
                            Rect::from_min_size(origin + Vec2::new(0.0, y), Vec2::new(row_width, option_height))
                        };
                        // Runs of rows by section: each becomes a group.
                        let mut runs: Vec<Run> = Vec::new();
                        for row in range.clone() {
                            let what = rows.at(row);
                            let section = match what {
                                Row::Heading(n) => Some(n),
                                Row::Option(at) => rows.section(at),
                            };
                            match runs.last_mut() {
                                Some((s, run)) if *s == section => run.push((what, rect_of(row))),
                                _ => runs.push((section, vec![(what, rect_of(row))])),
                            }
                        }
                        // The highlighted option is the screen reader's active descendant: keep it
                        // in the tree even when scrolled out of view (React Aria's virtualizer
                        // persists the focused item the same way).
                        if let Some(at) = highlighted_at.filter(|&at| !range.contains(&rows.row_of(at))) {
                            let (section, row) = (rows.section(at), (Row::Option(at), rect_of(rows.row_of(at))));
                            match runs.iter_mut().find(|(s, _)| *s == section) {
                                Some((_, run)) => run.push(row),
                                None => runs.push((section, vec![row])),
                            }
                        }
                        for (section, run) in runs {
                            let add = |ui: &mut Ui| {
                                for (row, orect) in run {
                                    let position = match row {
                                        Row::Heading(n) => {
                                            // For the eye only: the group's name says it.
                                            seen = look.heading_width(ui, &shown_sections[n].title).map_or(seen, |w| seen.max(w));
                                            look.heading(ui, orect, &shown_sections[n].title);
                                            ui.advance_cursor_after_rect(orect);
                                            continue;
                                        }
                                        Row::Option(at) => at,
                                    };
                                    let item = &items[visible[position]];
                                    let option_id = listbox_id.with(&item.key);
                                    let selected = is_selected(&item.key);
                                    if !range.contains(&rows.row_of(position)) {
                                        ui.interact(orect, option_id, Sense::hover());
                                        option_node(&ctx, option_id, item, said(selected), position, orect);
                                        continue;
                                    }
                                    let response = ui.interact(orect, option_id, Sense::CLICK);
                                    ui.advance_cursor_after_rect(orect);
                                    let press = crate::press::drive(&response, PressConfig::BUTTON.disabled(disabled || item.disabled));
                                    // Not `hovered()`, which nothing else is during a press on the trigger.
                                    if pointer_moved && crate::press::is_over(&response) {
                                        option_events.push(Event::OptionHovered(item.key.clone()));
                                    }
                                    if ctx.input(|i| i.has_accesskit_action_request(option_id, accesskit::Action::Focus)) {
                                        option_events.push(Event::OptionFocusRequested(item.key.clone()));
                                    }
                                    // Released here after pressing the trigger.
                                    let dropped = released && !disabled && crate::press::is_over(&response);
                                    if let Some(pointer) = press.activated.or(dropped.then_some(PointerType::Mouse)) {
                                        option_events.push(Event::OptionPressed(item.key.clone(), pointer));
                                    }
                                    let state = OptionState {
                                        highlighted: highlighted.as_ref() == Some(&item.key),
                                        selected,
                                        disabled: item.disabled,
                                        pressed: press.is_pressed,
                                    };
                                    seen = look.option_width(ui, item).map_or(seen, |w| seen.max(w));
                                    look.option(ui, orect, item, &state);
                                    option_node(&ctx, option_id, item, said(selected), position, orect);
                                }
                            };
                            match section {
                                // By the items' section, so the id stays while filtering.
                                Some(n) => {
                                    let first_item = visible[shown_sections[n].range.start];
                                    let of = sections.partition_point(|s| s.range.end <= first_item);
                                    named_group(ui, listbox_id.with(("bisque::section", of)), &shown_sections[n].title, add);
                                }
                                None => add(ui),
                            }
                        }
                    });
                });
                let offset = output.state.clamped_offset();
                new_offset = Some(offset.y);
                if ctx.current_pass_index() == 0 && wanted.is_some_and(|to| (to - offset.x).abs() > 0.5) {
                    // egui knows of a bar beside the rows only once it was there.
                    ctx.request_discard("the list scrolls further with its bar");
                } else {
                    mem.widths.rows = if sideways { row_width } else { 0.0 };
                    mem.widths.side = if rtl { end - offset.x } else { offset.x };
                }
            });
            if seen > across + 0.5 {
                // None like it was measured.
                mem.widths.seen = seen;
                if ctx.current_pass_index() == 0 {
                    ctx.request_discard("an option is wider than its list");
                } else {
                    ctx.request_repaint();
                }
            }
            if let Some(offset) = new_offset {
                mem.scroll_offset = offset;
            }
        } else {
            mem.popup_rect = None;
            mem.widths = Widths::default();
            mem.scroll_offset = 0.0;
            mem.side = None;
            mem.highlight_at = None;
        }
        let before = fx.len();
        for event in option_events {
            m.send(&props, event, &mut fx);
        }
        // Choosing brought back the whole list, which is laid out next frame.
        mem.reveal = fx[before..].iter().any(|e| matches!(e, Effect::ScrollIntoView(_)));
        if released {
            mem.armed = false;
            let near = |r: Rect| ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| r.contains(p));
            if !near(trigger_rect.expand(crate::press::NEAR)) && !mem.popup_rect.is_some_and(near) {
                // Pressed, dragged away and let go: never mind.
                m.send(&props, Event::Collapse, &mut fx);
            }
            // egui takes the focus from a text field with a click elsewhere: on its release.
            fx.push(Effect::FocusInput);
        }
        mem.armed &= m.is_open();

        // Carry out the effects.
        let (mut changed, mut toggled, mut cleared) = (None, None, false);
        for effect in fx.drain(..) {
            match effect {
                Effect::Select(change) => {
                    if let Value::Single(v) = &mut value {
                        **v = change.value.clone();
                    }
                    changed = Some(change);
                }
                Effect::Toggle(change) => {
                    if let Value::Multiple(all, chosen) = &mut value {
                        chosen.toggle(all, &MULTIPLE, &change.value);
                    }
                    toggled = Some(change);
                }
                Effect::Clear => {
                    if let Value::Multiple(_, chosen) = &mut value {
                        cleared = chosen.clear(&MULTIPLE);
                    }
                }
                Effect::FocusInput => ctx.memory_mut(|mem| mem.request_focus(input_id)),
                Effect::ScrollIntoView(_) => {} // done while laying out the options
                Effect::Announce(message) => announcements.push(message.text(locale.text())),
            }
        }
        // Let the input text follow a selection made this frame.
        let selected_now = match &value {
            Value::Single(v) => (**v).clone(),
            Value::Multiple(..) | Value::Text(_) => None,
        };
        let is_chosen = |k: &K| match &value {
            Value::Single(_) | Value::Text(_) => false,
            Value::Multiple(all, chosen) => chosen.is_selected(all, &MULTIPLE, k),
        };
        let props = Props {
            sections,
            multiple: multiple.then_some(&is_chosen as &dyn Fn(&K) -> bool),
            allow_custom_value: self.allow_custom_value,
            free_text,
            read_only,
            loading: self.loading,
            inline: self.inline,
            complete_typing: self.complete_typing,
            auto_highlight: self.auto_highlight,
            wrap: self.wrap,
            filter,
            matches: self.matches,
            given: self.given,
            known: self.known,
            ..Props::new(items, selected_now.as_ref())
        };
        m.sync(&props, &mut fx);
        for effect in fx.drain(..) {
            if let Effect::Announce(message) = effect {
                announcements.push(message.text(locale.text()));
            }
        }
        if let Value::Text(text) = &mut value {
            if text.as_str() != m.value() {
                m.value().clone_into(text);
                text_output.changed = true;
            }
            // The value's change, not the field's: a completion isn't one until it is accepted.
            input.flags.set(egui::response::Flags::CHANGED, text_output.changed);
        }
        // Through the shared live region: cleared after a while, repeats spoken again.
        for message in announcements {
            crate::host::announce(&ctx, message, bisque_core::announce::Politeness::Polite);
        }

        // Accessibility: the input is an editable combobox.
        let open = m.is_open();
        let active = m.highlighted().filter(|_| open && listbox_exposed).map(|k| listbox_id.with(k).accesskit_id());
        crate::a11y(&ctx, input_id, |n| {
            n.set_role(Role::EditableComboBox);
            n.set_label(self.label.as_str());
            n.set_expanded(open);
            n.set_has_popup(accesskit::HasPopup::Listbox);
            if let Some(completes) = self.completes.filter(|_| !read_only) {
                n.set_auto_complete(completes);
            }
            // The text is only a search: what is chosen is the input's description (React Aria).
            let mut about = String::new();
            if let Value::Multiple(all, chosen) = &value {
                let labels: Vec<&str> = chosen_items(all, chosen, self.given.then(|| m.chosen())).map(|i| i.label.as_str()).collect();
                about = labels.join(", ");
            }
            if !self.description.is_empty() {
                if !about.is_empty() {
                    about.push_str(". ");
                }
                about.push_str(&self.description);
            }
            if !about.is_empty() {
                n.set_description(about);
            }
            if read_only {
                n.set_read_only();
            }
            if self.required {
                n.set_required();
            }
            if self.invalid {
                n.set_invalid(accesskit::Invalid::True);
            }
            if disabled {
                n.set_disabled();
            }
            n.add_action(if open { accesskit::Action::Collapse } else { accesskit::Action::Expand });
            if open && listbox_exposed {
                n.push_controlled(listbox_id.accesskit_id());
            }
            match active {
                Some(option) => n.set_active_descendant(option),
                None => n.clear_active_descendant(),
            }
        });
        if !free_text {
            crate::a11y(&ctx, trigger_id, |n| {
                n.set_role(Role::Button);
                n.set_label(locale.text().show_suggestions().into_owned());
                crate::write_expanded(n, open, !disabled);
                if open && listbox_exposed {
                    // APG: the button controls the list too.
                    n.push_controlled(listbox_id.accesskit_id());
                }
                n.set_bounds(crate::bounds(trigger_rect));
                n.add_action(accesskit::Action::Click);
                if disabled {
                    n.set_disabled();
                }
            });
        }

        // A choice made by a press shows in the text field next frame; make sure there is one.
        let repaint = changed.is_some() || toggled.is_some() || clear_pressed || m.text != mem.shown;
        if let Some(text) = self.input_text {
            if *text != m.text {
                text.clone_from(&m.text);
            }
            mem.bound = Some(m.text.clone());
        }
        let (query, highlighted, open_reason) = (m.query().to_owned(), m.highlighted().cloned().filter(|_| open), m.open_reason());
        ctx.data_mut(|d| {
            d.insert_temp(id, m);
            d.insert_temp(memory_id, mem);
        });
        if repaint {
            ctx.request_repaint();
        }
        (ComboboxOutput { response: input, changed, toggled, cleared, open, open_reason, query, highlighted, in_view }, text_output)
    }
}

/// The items of what is chosen: in the list's order, or if the list is the app's answer to a search,
/// as remembered (`seen`), in the order they came up.
pub(crate) fn chosen_items<'a, K: Clone + Eq + Hash>(
    all: &'a Collection<K>,
    chosen: &'a Selection<K>,
    seen: Option<&'a [Item<K>]>,
) -> impl Iterator<Item = &'a Item<K>> {
    let listed = seen.is_none().then(|| chosen.keys_in_order(all, &MULTIPLE).filter_map(|k| all.item(k)));
    // Not those removed since they were remembered.
    let seen = seen.unwrap_or(&[]).iter().filter(|i| chosen.is_selected(all, &MULTIPLE, &i.key));
    listed.into_iter().flatten().chain(seen)
}

/// The chips as they were drawn.
struct ChipsShown<K> {
    group: Id,
    keys: Vec<K>,
    rect: Rect,
}

/// Is the caret at the start of the input's text, with nothing selected after it?
fn caret_at_start(ctx: &egui::Context, input: Id) -> bool {
    caret_at(ctx, input, 0)
}

/// Is the caret at this character, with nothing selected?
pub(crate) fn caret_at(ctx: &egui::Context, input: Id, at: usize) -> bool {
    let range = TextEdit::load_state(ctx, input).and_then(|s| s.cursor.char_range());
    range.is_none_or(|r| r.primary.index == CharIndex(at) && r.secondary.index == CharIndex(at))
}

/// Was the last edit this frame an insertion, not a deletion?
fn inserted_last(ctx: &egui::Context) -> bool {
    let inserts = |e: &egui::Event| match e {
        egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Ime(egui::ImeEvent::Commit(_)) => Some(true),
        egui::Event::Key { key: Key::Backspace | Key::Delete, pressed: true, .. } | egui::Event::Cut => Some(false),
        // Undo and redo.
        egui::Event::Key { key: Key::Z | Key::Y, pressed: true, modifiers, .. } if modifiers.command => Some(false),
        // Still being composed.
        egui::Event::Ime(_) => Some(false),
        _ => None,
    };
    ctx.input(|i| i.events.iter().rev().find_map(inserts)).unwrap_or(false)
}

/// The accessibility node of one option.
fn option_node<K>(ctx: &egui::Context, id: Id, item: &Item<K>, selected: Option<bool>, position: usize, rect: Rect) {
    crate::a11y(ctx, id, |n| {
        n.set_role(Role::ListBoxOption);
        n.set_label(item.label.as_str());
        if !item.description.is_empty() {
            n.set_description(item.description.as_str());
        }
        if let Some(selected) = selected {
            n.set_selected(selected);
        }
        if item.disabled {
            n.set_disabled();
        }
        n.set_bounds(crate::bounds(rect));
        n.set_position_in_set(position);
        n.add_action(accesskit::Action::Click);
        n.add_action(accesskit::Action::Focus);
    });
}
