//! # bisque-ui
//!
//! Headless, accessible components for egui. Each component handles behavior (keyboard, pointer,
//! touch, screen-reader actions, focus, popups) and writes full AccessKit semantics, and leaves the
//! look to you: `show` gives you each part's rectangle and state, and you paint it any way you like.
//! If you don't want to, `ui` paints it in the app's own egui theme ([`plain`]; not every component has it yet).
//!
//! The logic lives in [`bisque_core`]; this crate turns egui input into core events and carries
//! out the core's effects. See `PLAN.md` §4.3.

#![forbid(unsafe_code)]

pub mod a11y;
pub mod autocomplete;
pub mod button;
pub mod button_group;
pub mod calendar;
pub mod checkbox;
pub mod code_field;
pub mod color;
pub mod combobox;
pub mod control;
pub mod datefield;
pub mod datepicker;
pub mod daterangepicker;
pub mod dialog;
pub mod disclosure;
pub mod drag;
pub mod grid;
mod grid_resize;
pub mod host;
pub mod hover;
pub mod hover_card;
pub mod icon;
pub mod link;
pub mod listbox;
pub mod locale;
pub mod menu;
pub mod meter;
pub mod modality;
pub mod numberfield;
pub mod overlay;
pub mod plain;
pub mod position;
pub mod press;
pub mod radio;
pub(crate) mod rove;
pub mod scroll_area;
pub mod search_list;
pub mod select;
pub mod separator;
pub mod slider;
pub mod sortable;
pub mod tabs;
pub mod tag_group;
pub mod textfield;
pub mod toast;
pub mod toggle;
pub mod toggle_group;
pub mod toolbar;
pub mod tooltip;
mod touch;
pub mod tree;
pub mod wireframe;

pub use a11y::{A11y, AtActions, SetValue};
pub use autocomplete::{Autocomplete, AutocompleteOutput};
pub use bisque_core as core;
pub use bisque_core::announce::Politeness;
pub use bisque_core::color::{Channel, Color, ColorSpace};
pub use bisque_core::grid::{ColumnWidths, Sort};
pub use bisque_core::scroll::ShowBars;
pub use bisque_core::tree::{Expanded, TreeData, TreeNode};
pub use bisque_core::{Change, Collection, DatePart, DatePattern, Item, PointerType, Selection};
pub use button::{Button, ButtonOutput, ButtonState};
pub use button_group::{ButtonGroup, ButtonGroupOutput};
pub use calendar::{Calendar, CalendarDay, CalendarHeading, CalendarOutput, CalendarParts, CalendarPicker};
pub use checkbox::{CheckAll, Checkbox, CheckboxGroup, CheckboxOutput, CheckboxState};
pub use code_field::{CodeField, CodeFieldOutput, CodeFieldParts, CodeFieldState, CodeSlot};
pub use color::{
    channel_text, color32, color_gradient, color_gradient_rounded, color_name, ColorArea, ColorAreaOutput, ColorAreaState, ColorField, ColorFieldOutput,
    ColorSlider, ColorSliderOutput, ColorSliderState, ColorSwatch, ColorWheel, ColorWheelOutput, ColorWheelState,
};
pub use combobox::{ClearState, Combobox, ComboboxItems, ComboboxLook, ComboboxOutput};
pub use control::ControlState;
pub use datefield::{DateField, DateFieldOutput, DateFieldParts, DateFieldState, DateSegment};
pub use datepicker::{DatePicker, DatePickerOutput, DatePickerParts};
pub use daterangepicker::{DateRangePicker, DateRangePickerOutput, DateRangePickerParts};
pub use dialog::{Dialog, DialogOutput, DialogParts};
pub use disclosure::{Accordion, AccordionItems, Disclosure, DisclosureState, Trigger};
pub use drag::{drag_preview, is_dragging, scroll_while_dragging, DragOutput, DragState, Draggable, DropOutput, DropState, DropTarget};
pub use grid::{Column, Grid, GridCell, GridHeader, GridOutput};
pub use grid_resize::GridHandle;
pub use host::{announce, install};
pub use hover::{Hover, HoverOutput};
pub use hover_card::{HoverCard, HoverCardOutput};
pub use link::{Link, LinkOutput};
pub use listbox::{ListBox, ListBoxOutput, ListOptionState};
pub use locale::{locale, set_locale, Locale};
pub use menu::{
    ContextMenu, ContextMenuOutput, MenuButton, MenuButtonOutput, MenuButtonState, MenuItemOutput, MenuItemState, MenuParts, Menubar, MenubarMenuOutput,
    MenubarOutput, MenubarParts, SubmenuOutput,
};
pub use meter::{Meter, MeterState, ProgressBar};
pub use numberfield::{NumberField, NumberFieldOutput, NumberFieldState, Parts as NumberFieldParts, StepperState};
pub use overlay::{Overlay, OverlayOutput, OverlayState};
pub use radio::{Orientation, RadioGroup, RadioGroupOutput, RadioState};
pub use scroll_area::{Hidden, ScrollArea, ScrollAreaOutput, ScrollBar};
pub use search_list::{SearchList, SearchListOutput};
pub use select::{Select, SelectOutput, SelectState};
pub use separator::Separator;
pub use slider::{Slider, SliderOutput, SliderState, ThumbState};
pub use sortable::{Sortable, SortableOutput};
pub use tabs::{TabList, TabState, Tabs, TabsOutput};
pub use tag_group::{Tag, TagGroup, TagGroupOutput};
pub use textfield::{TextField, TextFieldButton, TextFieldOutput, TextFieldParts, TextFieldState};
pub use toast::{Priority, ToastOptions, ToastParts, Toasts};
pub use toggle::{Switch, ToggleButton, ToggleOutput, ToggleState};
pub use toggle_group::{ToggleGroup, ToggleGroupOutput};
pub use toolbar::{Toolbar, ToolbarOutput};
pub use tooltip::{Tooltip, TooltipOutput, TooltipState};
pub use tree::{Tree, TreeOutput, TreeRow};

/// Write the AccessKit node of `id`, if accessibility is on this frame (no cost otherwise).
pub(crate) fn a11y(ctx: &egui::Context, id: egui::Id, write: impl FnOnce(&mut egui::accesskit::Node)) {
    ctx.accesskit_node_builder(id, write);
}

/// An assistive technology asks for the other state of something that expands: Expand while
/// closed, Collapse while open. Anything that writes `expanded` must handle it: Windows offers
/// no Invoke on such a node, so this is the only way a screen reader there can open it (0026).
pub(crate) fn expand_requested(ctx: &egui::Context, id: egui::Id, open: bool) -> bool {
    let at = AtActions::read(ctx, id);
    if open {
        at.collapse
    } else {
        at.expand
    }
}

/// The keyboard chose what is in view (`reveal`): what is left of an earlier wheel turn, which
/// egui spreads over some frames, must not scroll it away again. A new turn may. Call every frame
/// before the scroll area; `hold` is remembered between frames.
pub(crate) fn hold_scroll(ctx: &egui::Context, hold: &mut bool, reveal: bool) {
    let wheel = ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::MouseWheel { .. })));
    *hold = (*hold && !wheel) || reveal;
    if *hold {
        *hold = ctx.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta)) != egui::Vec2::ZERO;
    }
}

fn revealed_id() -> egui::Id {
    egui::Id::unique("bisque::revealed")
}

/// Keyboard focus just came to `id`, drawn at `rect`: the scroll area around it brings it into
/// view, as a browser does and egui doesn't. Call every frame after drawing something focusable.
pub(crate) fn reveal_focus(ui: &egui::Ui, id: egui::Id, rect: egui::Rect) {
    if ui.ctx().data(|d| d.get_temp(cell_id())) != Some(ui.layer_id()) {
        reveal_item(ui, id, id, rect);
    }
}

fn cell_id() -> egui::Id {
    egui::Id::unique("bisque::cell")
}

/// The content of a cell whose grid brings it into view when a control in it gets the focus. egui adds up wrongly how far
/// to go for a control in rows of which the page shows nothing. (A popup opened from the cell is not in it.)
pub(crate) fn in_cell<R>(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let (ctx, layer) = (ui.ctx().clone(), ui.layer_id());
    let around: Option<egui::LayerId> = ctx.data(|d| d.get_temp(cell_id()));
    ctx.data_mut(|d| d.insert_temp(cell_id(), layer));
    let out = content(ui);
    ctx.data_mut(|d| match around {
        Some(layer) => {
            d.insert_temp(cell_id(), layer);
        }
        None => d.remove::<egui::LayerId>(cell_id()),
    });
    out
}

/// [`reveal_focus`] for the current `item` of something that holds the focus itself.
pub(crate) fn reveal_item(ui: &egui::Ui, focus: egui::Id, item: egui::Id, rect: egui::Rect) {
    let ctx = ui.ctx();
    let (now, pass) = ((focus, item), ctx.cumulative_pass_nr());
    if ui.is_sizing_pass() || !ctx.memory(|m| m.has_focus(focus)) || ctx.data(|d| d.get_temp(revealed_id())) == Some(now) {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(revealed_id(), now));
    // What the pointer focuses is in view, and would move away from under it.
    if modality::focus_visible(ctx) {
        show_rect(ui, rect);
        ctx.data_mut(|d| d.insert_temp(asked_id(), (focus, pass, ui.clip_rect())));
    }
}

/// The cell around the control `focus`, which `ui` holds, is about to be shown: that is enough.
pub(crate) fn shown_by_cell(ui: &egui::Ui, focus: egui::Id) {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.ctx().data_mut(|d| d.insert_temp(asked_id(), (focus, pass, ui.clip_rect())));
}

fn asked_id() -> egui::Id {
    egui::Id::unique("bisque::asked")
}

/// Has the control `focus`, right in the scroll area whose content `ui` is, asked for itself in this pass or the one before?
/// egui draws a pass behind while it scrolls: to ask again for where the control was goes as far once more.
pub(crate) fn has_asked(ui: &egui::Ui, focus: egui::Id) -> bool {
    let pass = ui.ctx().cumulative_pass_nr();
    let asked: Option<(egui::Id, u64, egui::Rect)> = ui.ctx().data(|d| d.get_temp(asked_id()));
    asked.is_some_and(|(id, at, clip)| id == focus && at + 1 >= pass && clip == ui.clip_rect())
}

/// `id` is about to get the focus, and isn't to be brought into view for it.
pub(crate) fn already_revealed(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|d| d.insert_temp(revealed_id(), (id, id)));
}

/// Do this frame's keys belong to an input method? `open` says whether a composition is in
/// progress, from frame to frame.
pub(crate) fn composing(ctx: &egui::Context, open: &mut bool) -> bool {
    let before = *open;
    let mut committed = false;
    ctx.input(|i| {
        for e in &i.events {
            match e {
                egui::Event::Ime(egui::ImeEvent::Preedit { text, .. }) => *open = !text.is_empty(),
                egui::Event::Ime(egui::ImeEvent::Commit(_)) => (*open, committed) = (false, true),
                _ => {}
            }
        }
    });
    before || *open || committed
}

/// The scroll area shown next in `ui` is put somewhere this frame. egui still has its old length
/// then: in one that also grew it would take the place for one past the end, and spring back.
pub(crate) fn no_bounce(ui: &mut egui::Ui) {
    ui.spacing_mut().scroll.kinetic.rubber_band = false;
}

/// Ask the scroll area around `ui` to show `rect`.
pub(crate) fn show_rect(ui: &egui::Ui, rect: egui::Rect) {
    // egui gives the request to the scroll area that ends next. In a popup without one, that is the
    // page the popup was called from, which must stay where it is.
    let popup = ui.layer_id().order != egui::Order::Background;
    if !(popup && ui.clip_rect().contains_rect(ui.ctx().content_rect())) {
        ui.scroll_to_rect(rect, None);
    }
}

/// Focus went elsewhere: coming back to the same place brings it into view again.
pub(crate) fn forget_revealed(ctx: &egui::Context) {
    let focused = ctx.memory(|m| m.focused());
    let last: Option<(egui::Id, egui::Id)> = ctx.data(|d| d.get_temp(revealed_id()));
    if last.is_some_and(|(focus, _)| Some(focus) != focused) {
        ctx.data_mut(|d| d.remove::<(egui::Id, egui::Id)>(revealed_id()));
    }
}

/// `rect` in a scroll area that shows `view`, once it is scrolled there: the area around that one
/// has to show it too.
pub(crate) fn reveal_outside(ui: &egui::Ui, rect: egui::Rect, view: egui::Rect) {
    let to = |min: f32, max: f32, view: egui::Rangef| if min < view.min { view.min - min } else { (view.max - max).min(0.0).max(view.min - min) };
    let by = egui::vec2(to(rect.min.x, rect.max.x, view.x_range()), to(rect.min.y, rect.max.y, view.y_range()));
    show_rect(ui, rect.translate(by).intersect(view));
}

/// Write `expanded` and offer the action that changes it.
pub(crate) fn write_expanded(n: &mut egui::accesskit::Node, open: bool, enabled: bool) {
    use egui::accesskit::Action;
    n.set_expanded(open);
    if enabled {
        n.add_action(if open { Action::Collapse } else { Action::Expand });
    }
}

/// AccessKit bounds from an egui rectangle (egui stores bounds in points, as egui itself does).
pub(crate) fn bounds(rect: egui::Rect) -> egui::accesskit::Rect {
    egui::accesskit::Rect { x0: rect.min.x.into(), y0: rect.min.y.into(), x1: rect.max.x.into(), y1: rect.max.y.into() }
}

/// Tell where the container `ui` is, once its content is laid out. egui only knows how much room it was offered.
pub(crate) fn place_of(ui: &egui::Ui) {
    let (all, seen) = (ui.min_rect(), ui.min_rect().intersect(ui.clip_rect()));
    let rect = if seen.is_positive() { seen } else { all };
    a11y(ui.ctx(), ui.unique_id(), |n| n.set_bounds(bounds(rect)));
}

/// The app's content in a row or cell of a given size: what doesn't fit is cut off, and never makes
/// the row larger, which would put it over the next one (React Aria's virtualizer does the same).
pub(crate) fn in_place<R>(ui: &mut egui::Ui, rect: egui::Rect, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
    in_place_to(ui, rect, rect.x_range(), content)
}

/// [`in_place`], but it is cut off outside `across`.
pub(crate) fn in_place_to<R>(ui: &mut egui::Ui, rect: egui::Rect, across: egui::Rangef, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(*ui.layout()));
    inner.set_min_size(rect.size());
    inner.set_clip_rect(ui.clip_rect().intersect(egui::Rect::from_x_y_ranges(across, rect.y_range())));
    content(&mut inner)
}

/// One thing below the other, from the side text starts at: for parts that belong together, in
/// whatever layout they are used (in a line, a header would end up beside its rows).
pub(crate) fn column(ctx: &egui::Context) -> egui::Layout {
    egui::Layout::top_down(if locale(ctx).is_rtl() { egui::Align::Max } else { egui::Align::Min })
}
