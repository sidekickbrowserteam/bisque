//! The Bisque gallery: every component with its variants side by side, painted with a plain
//! wireframe look taken from egui's visuals (Bisque draws nothing; a real look comes later from
//! Gesso). Things to try on every page: mouse, Tab / Shift+Tab, arrows, Home/End, Escape, a
//! screen reader (Narrator: Win+Ctrl+Enter), the locale (Arabic is right-to-left) and the theme.
//!
//! The sidebar is itself a Bisque vertical tab list, and each page is its tab panel.

use std::collections::VecDeque;

pub mod tasks;
mod theme;

use bisque_ui::core::hover::HoverConfig;
use bisque_ui::core::locale::Direction;
use bisque_ui::core::position::Placement;
use bisque_ui::core::toggle::Checked;
use bisque_ui::core::{Date, DateRange, Weekday};
use bisque_ui::plain;
use bisque_ui::wireframe::{self, Wireframe};
use bisque_ui::{
    Accordion, Autocomplete, Button, ButtonGroup, ButtonState, Calendar, CalendarDay, CalendarHeading, CalendarParts, CalendarPicker, Channel, CheckAll,
    Checkbox, CheckboxGroup, CheckboxState, ClearState, CodeField, CodeFieldParts, Collection, Color, ColorArea, ColorField, ColorSlider, ColorSpace,
    ColorSwatch, ColorWheel, Column, ColumnWidths, Combobox, ContextMenu, DateField, DateFieldParts, DatePattern, DatePicker, DatePickerParts, DateRangePicker,
    DateRangePickerParts, Dialog, Disclosure, Draggable, DropTarget, Expanded, Grid, GridCell, GridHeader, HoverCard, Item, Link, ListBox, ListOptionState,
    Locale, MenuButton, MenuButtonState, MenuItemState, MenuParts, Menubar, Meter, MeterState, NumberField, Orientation, Priority, ProgressBar, RadioGroup,
    ScrollArea, SearchList, Select, SelectState, Selection, Separator, ShowBars, Slider, SliderState, Sort, Sortable, Switch, TabState, Tabs, Tag, TagGroup,
    TextField, TextFieldParts, ToastOptions, Toasts, ToggleButton, ToggleGroup, Toolbar, Tooltip, Tree, TreeData, TreeNode, TreeRow,
};
use egui::{Align, Color32, CornerRadius, Margin, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};

/// A page of the gallery.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    /// Button, ToggleButton, Link.
    Buttons,
    /// Checkbox, Switch.
    Choices,
    /// RadioGroup.
    Radio,
    /// Tabs.
    Tabs,
    /// Toolbar, Separator.
    Toolbar,
    /// Disclosure, Accordion.
    Disclosure,
    /// Slider.
    Slider,
    /// TextField.
    TextFields,
    /// NumberField.
    NumberField,
    /// Color area, sliders, field and swatches.
    Colors,
    /// Draggable, DropTarget, Sortable.
    Drag,
    /// Meter, ProgressBar.
    Meter,
    /// ScrollArea.
    ScrollAreas,
    /// Dialog, AlertDialog, Popover.
    Dialogs,
    /// Tooltip.
    Tooltips,
    /// Toasts.
    Toasts,
    /// ListBox.
    ListBox,
    /// TagGroup.
    Tags,
    /// Tree.
    Trees,
    /// Grid.
    Grids,
    /// Calendar.
    Calendars,
    /// DateField, DatePicker, DateRangePicker.
    DateFields,
    /// Select.
    Select,
    /// Combobox.
    Combobox,
    /// SearchList.
    SearchList,
    /// MenuButton, Menu.
    Menus,
    /// The look of the library itself: what is pressed, ticked and filled in.
    Plain,
    /// And menus, tabs, sliders and the rest.
    PlainMore,
    /// And lists, dialogs, tags and toasts.
    PlainLists,
    /// And tags, dialogs and toasts.
    PlainFloats,
    /// And dates.
    PlainDates,
    /// And colours, codes, grids, bars.
    PlainRest,
    /// The styled layer.
    Gesso,
    GessoMore,
    GessoFloats,
    GessoLists,
    GessoInputs,
    GessoDates,
    GessoTasks,
}

impl Page {
    /// Every page, in sidebar order.
    pub const ALL: [Page; 39] = [
        Page::Buttons,
        Page::Choices,
        Page::Radio,
        Page::Tabs,
        Page::Toolbar,
        Page::Disclosure,
        Page::Slider,
        Page::TextFields,
        Page::NumberField,
        Page::Colors,
        Page::Drag,
        Page::Meter,
        Page::ScrollAreas,
        Page::Dialogs,
        Page::Tooltips,
        Page::Toasts,
        Page::ListBox,
        Page::Tags,
        Page::Trees,
        Page::Grids,
        Page::Calendars,
        Page::DateFields,
        Page::Select,
        Page::Combobox,
        Page::SearchList,
        Page::Menus,
        Page::Plain,
        Page::PlainMore,
        Page::PlainLists,
        Page::PlainFloats,
        Page::PlainDates,
        Page::PlainRest,
        Page::Gesso,
        Page::GessoMore,
        Page::GessoFloats,
        Page::GessoLists,
        Page::GessoInputs,
        Page::GessoDates,
        Page::GessoTasks,
    ];

    /// Its name in the sidebar.
    pub fn title(self) -> &'static str {
        match self {
            Page::Buttons => "Buttons and links",
            Page::Choices => "Checkbox and switch",
            Page::Radio => "Radio group",
            Page::Tabs => "Tabs",
            Page::Toolbar => "Toolbar and separator",
            Page::Disclosure => "Disclosure and accordion",
            Page::Slider => "Slider",
            Page::TextFields => "Text field",
            Page::NumberField => "Number field",
            Page::Colors => "Colour",
            Page::Drag => "Drag and drop",
            Page::Meter => "Meter and progress",
            Page::ScrollAreas => "Scroll area",
            Page::Dialogs => "Dialogs and popovers",
            Page::Tooltips => "Tooltips",
            Page::Toasts => "Toasts",
            Page::ListBox => "List box",
            Page::Tags => "Tags",
            Page::Trees => "Tree",
            Page::Grids => "Grid",
            Page::Calendars => "Calendar",
            Page::DateFields => "Date field and picker",
            Page::Select => "Select",
            Page::Combobox => "Combobox",
            Page::SearchList => "Search list",
            Page::Menus => "Menus",
            Page::Plain => "Plain look",
            Page::PlainMore => "Plain look, more",
            Page::PlainLists => "Plain look, lists",
            Page::PlainFloats => "Plain look, dialogs",
            Page::PlainDates => "Plain look, dates",
            Page::PlainRest => "Plain look, the rest",
            Page::Gesso => "Gesso",
            Page::GessoMore => "Gesso, more",
            Page::GessoFloats => "Gesso, dialogs",
            Page::GessoLists => "Gesso, lists",
            Page::GessoInputs => "Gesso, inputs",
            Page::GessoDates => "Gesso, dates",
            Page::GessoTasks => "Gesso, an app",
        }
    }
}

/// The locales to try: tag, name, right-to-left. Arabic itself needs a font with Arabic glyphs
/// (egui's defaults have none), so right-to-left is shown with English text in an RTL layout.
const LOCALES: [(&str, &str, bool); 3] = [("en-US", "English", false), ("de-DE", "Deutsch", false), ("en-US", "English, right-to-left", true)];

/// The gallery's state: the page, the settings and every demo's values.
pub struct Gallery {
    /// The page shown.
    pub page: Option<Page>,
    dark: bool,
    styled: bool,
    locale: Option<usize>,
    /// The events panel, newest first.
    pub log: VecDeque<String>,
    plain: PlainPage,
    plain_more: PlainParts,
    plain_lists: PlainLists,
    plain_rest: PlainRest,
    gesso: GessoPage,
    gesso_floats: GessoFloats,
    gesso_lists: GessoLists,
    gesso_inputs: GessoInputs,
    gesso_dates: PlainRest,
    gesso_tasks: Option<tasks::Tasks>,
    // Buttons.
    presses: u32,
    bold: bool,
    italic: bool,
    pinned: bool,
    // Choices.
    terms: bool,
    toppings: [bool; 3],
    wifi: bool,
    airplane: bool,
    // Radio.
    size: Option<&'static str>,
    align: Option<&'static str>,
    plan: Option<&'static str>,
    // Tabs.
    tab_a: Option<&'static str>,
    tab_b: Option<&'static str>,
    tab_c: Option<&'static str>,
    // Toolbar.
    tb_bold: bool,
    busy_until: f64,
    aligned: Option<&'static str>,
    tb_align: Option<&'static str>,
    // Disclosure.
    details: bool,
    faq_single: Vec<&'static str>,
    faq_multi: Vec<&'static str>,
    // Slider.
    volume: f64,
    price: [f64; 2],
    eq: f64,
    opacity: f64,
    three: [f64; 3],
    // Number field.
    texts: Texts,
    colors: Colors,
    drags: Drags,
    note_open: bool,
    little_room: bool,
    qty: Option<f64>,
    amount: Option<f64>,
    ratio: Option<f64>,
    discount: Option<f64>,
    population: Option<f64>,
    // Meter.
    disk: f64,
    upload: Option<f64>,
    uploading: bool,
    // Dialogs.
    dialog: bool,
    alert: bool,
    popovers: [bool; 4],
    modal_popover: bool,
    untitled: bool,
    name: String,
    // Toasts.
    toasts: Toasts<bool>,
    toast_count: u32,
    // Menus.
    word_wrap: bool,
    line_numbers: bool,
    snap_to_grid: bool,
    zoom: &'static str,
    sort: &'static str,
    // List box.
    lists: Lists,
    // Tree.
    forest: Forest,
    tables: Tables,
    labels: Labels,
    dates: Dates,
    // Combobox.
    fruit: Option<u32>,
    city: Option<u32>,
    fixed: Option<u32>,
    service: Service,
    select_service: Service,
    custom: (Option<u32>, String),
    completed: String,
    palette: Palette,
}

/// The Search list page's commands and texts.
struct Palette {
    commands: Collection<u32>,
    open: bool,
    text: String,
    line: String,
    found: String,
    service: Service,
}

impl Default for Palette {
    fn default() -> Self {
        let list = |from: u32, commands: &[(&str, &str)]| -> Vec<Item<u32>> {
            commands.iter().zip(from..).map(|((name, keys), i)| Item::new(i, *name).description(*keys).disabled(*name == "Paste")).collect()
        };
        let commands = Collection::with_sections([
            ("File".to_owned(), list(0, &[("New file", "Ctrl+N"), ("Open file", "Ctrl+O"), ("Save all", "Ctrl+Shift+S")])),
            ("Edit".to_owned(), list(10, &[("Undo", "Ctrl+Z"), ("Redo", "Ctrl+Y"), ("Paste", "Ctrl+V")])),
            ("View".to_owned(), list(20, &[("Toggle sidebar", "Ctrl+B"), ("Zoom in", "Ctrl++"), ("Zoom out", "Ctrl+-"), ("Full screen", "F11")])),
        ]);
        let service = Service { waiting: true, ..Service::default() };
        Self { commands, open: false, text: String::new(), line: String::new(), found: String::new(), service }
    }
}

/// A search service that takes a moment to answer.
#[derive(Default)]
struct Service {
    chosen: Option<u32>,
    query: String,
    asked: f64,
    answer: Vec<Item<u32>>,
    waiting: bool,
}

impl Service {
    /// Look for `query` among `all`: the answer comes half a second later.
    fn search(&mut self, ui: &Ui, query: String, all: impl Iterator<Item = Item<u32>>) {
        let now = ui.input(|i| i.time);
        if query != self.query {
            (self.query, self.asked, self.waiting) = (query, now, true);
        }
        if self.waiting && now - self.asked > 0.5 {
            let query = self.query.trim().to_lowercase();
            self.answer = all.filter(|i| i.label.to_lowercase().contains(&query)).collect();
            self.waiting = false;
        }
        if self.waiting {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
}

/// The Plain look page: nothing here is painted by the gallery.
struct PlainPage {
    sizes: Collection<u32>,
    size: Option<u32>,
    font: Option<u32>,
    parts: [bool; 3],
    terms: bool,
    listed: Option<u32>,
    in_row: Option<u32>,
    wifi: bool,
    airplane: bool,
    name: String,
    mail: String,
    find: String,
    secret: String,
    shown: bool,
    note: String,
    busy_until: f64,
    guests: Option<f64>,
}

/// The page after it.
struct PlainParts {
    wrap: bool,
    zoom: u32,
    tab: Option<u32>,
    side: Option<u32>,
    volume: [f64; 1],
    price: [f64; 2],
    bold: bool,
    align: Option<u32>,
    more: bool,
    open: Vec<u32>,
}

impl Default for PlainParts {
    fn default() -> Self {
        Self { wrap: true, zoom: 100, tab: Some(1), side: Some(2), volume: [30.0], price: [20.0, 60.0], bold: true, align: Some(1), more: true, open: vec![1] }
    }
}

impl PlainParts {
    fn show(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let items = |names: [&str; 3]| -> Vec<Item<u32>> { (1..).zip(names).map(|(k, n)| Item::new(k, n)).collect() };
        card(ui, "Menu button", "MenuButton::new(\"File\").ui(ui, |ui, menu| …)", |ui| {
            ui.horizontal_wrapped(|ui| {
                MenuButton::new("File actions").ui(ui, |ui, m| self.menu(ui, m, log));
                MenuButton::new("No actions").disabled(true).ui(ui, |_, _| ());
            });
        });
        card(ui, "Tabs", "Tabs::new(\"Account\", &mut tab).ui(ui, &tabs)", |ui| {
            let tabs = items(["Profile", "Security", "Billing"]);
            let shown = Tabs::new("Account", &mut self.tab).ui(ui, &tabs);
            shown.panel(ui, |ui, key| ui.label(format!("What is on tab {key}.")));
            let shown = Tabs::new("Beside", &mut self.side).orientation(Orientation::Vertical).ui(ui, &tabs);
            shown.panel(ui, |ui, key| ui.label(format!("What is on side {key}.")));
        });
        card(ui, "Slider", "Slider::new(\"Volume\", &mut volume).ui(ui)", |ui| {
            Slider::new("Loudness", &mut self.volume).ui(ui);
            Slider::new("Price range", &mut self.price).ui(ui);
            Slider::new("Disabled slider", &mut [50.0]).disabled(true).ui(ui);
        });
        card(ui, "Meter and progress bar", "Meter::new(\"Disk\", 70.0).ui(ui)", |ui| {
            Meter::new("Disk", 70.0).ui(ui);
            ProgressBar::new("Upload", Some(40.0)).ui(ui);
            ProgressBar::new("Not known how far", None).ui(ui);
        });
        card(ui, "Toggle button and group", "ToggleGroup::one(\"Align\", &items, &mut align).ui(ui)", |ui| {
            ToggleButton::new(&mut self.bold, "Bold").ui(ui);
            ToggleGroup::one("Align", &items(["Left", "Center", "Right"]), &mut self.align).ui(ui);
            ToggleButton::new(&mut true, "On, disabled").disabled(true).ui(ui);
        });
        card(ui, "Disclosure and accordion", "Disclosure::new(\"Details\", &mut open).ui(ui, |ui| …)", |ui| {
            Disclosure::new("More about it", &mut self.more).ui(ui, |ui| ui.label("What was hidden until now."));
            Separator::new().ui(ui);
            let questions = items(["Is it free?", "Is it fast?", "Is it accessible?"]);
            Accordion::new("Questions", &mut self.open).ui(ui, &questions, |ui, _| _ = ui.label("Yes."));
        });
        card(ui, "Link, separator, tooltip", "Link::new(\"Read more\").ui(ui)", |ui| {
            if Link::new("Read the whole story").ui(ui).followed.is_some() {
                log.push("Link followed".into());
            }
            Link::new("Nowhere to go").disabled(true).ui(ui);
            Separator::new().ui(ui);
            let button = Button::new("With a tooltip").ui(ui).response;
            Tooltip::new("What it does, in a few words").ui(&button);
        });
    }

    fn menu(&mut self, ui: &mut Ui, m: &mut MenuParts, log: &mut Vec<String>) {
        if m.add(ui, "New") {
            log.push("New chosen".into());
        }
        m.item(ui, "Save as", false, |ui, st| plain::menu_item(ui, st, "Save as", "Ctrl+Shift+S"));
        m.item(ui, "Revert", true, |ui, st| plain::menu_item(ui, st, "Revert", ""));
        let look = |ui: &mut Ui, st: &MenuItemState| _ = plain::menu_item(ui, st, "Share", "");
        m.submenu(ui, "Share", false, look, |ui, m| {
            plain::menu(ui, |ui| {
                m.add(ui, "By mail");
                m.add(ui, "As a link");
            });
        });
        m.separator(ui, plain::separator);
        m.checkbox(ui, &mut self.wrap, "Word wrap", false, |ui, st| plain::menu_item(ui, st, "Word wrap", "Alt+Z"));
        m.separator(ui, plain::separator);
        for (zoom, name) in [(100, "100%"), (150, "150%")] {
            m.radio(ui, &mut self.zoom, zoom, name, false, |ui, st| plain::menu_item(ui, st, name, ""));
        }
    }
}

/// The page with lists and what floats.
struct PlainLists {
    fruits: Collection<u32>,
    files: TreeData<u32>,
    fruit: Option<u32>,
    several: Selection<u32>,
    typed: String,
    listed: Option<u32>,
    open: Expanded<u32>,
    file: Option<u32>,
    query: String,
    tags: Collection<u32>,
    tag: Option<u32>,
    dialog: bool,
    popover: bool,
    toasts: Toasts<()>,
}

/// The page of Gesso: the same components, painted by the files that an app copies.
struct GessoPage {
    agree: bool,
    news: bool,
    name: String,
    find: String,
    secret: String,
    seen: bool,
    fruits: Collection<u32>,
    fruit: Option<u32>,
    sizes: Vec<Item<u32>>,
    size: Option<u32>,
    pay: Option<u32>,
    wifi: bool,
    tab: Option<u32>,
    side: Option<u32>,
    wrap: bool,
    zoom: u32,
}

/// Gesso: what floats, what opens, and how much of something there is.
struct GessoFloats {
    dialog: bool,
    popover: bool,
    toasts: Toasts<()>,
    open: Vec<u32>,
    details: bool,
    volume: f64,
    price: [f64; 2],
}

impl Default for GessoFloats {
    fn default() -> Self {
        let toasts = Toasts::new("gesso toasts", 3);
        Self { dialog: false, popover: false, toasts, open: vec![1], details: false, volume: 40.0, price: [20.0, 70.0] }
    }
}

impl GessoFloats {
    fn show(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        use gesso_ui::dialog::{cancel, close, text};
        use gesso_ui::{accordion, button, dialog, disclosure, link, meter, progress, separator, slider, tooltip, Variant};
        let ctx = ui.ctx().clone();
        card(ui, "Gesso: dialog, popover, tooltip, toast", "dialog(&ctx, Dialog::new(\"id\", &mut open), \"Title\", |ui, d| …)", |ui| {
            ui.horizontal_wrapped(|ui| {
                let out = button(ui, Button::new("Delete the page"), Variant::Destructive);
                self.dialog |= out.pressed.is_some();
                let ask = Dialog::alert("gesso dialog", &mut self.dialog).trigger(&out.response);
                dialog(&ctx, ask, "Delete this page?", |ui, d| {
                    text(ui, d, "What is written on it is gone too. This can't be undone.");
                    ui.horizontal_wrapped(|ui| {
                        cancel(ui, d, "Keep the page");
                        if close(ui, d, "Delete", Variant::Destructive) {
                            log.push("Gesso: deleted".into());
                        }
                    });
                });
                let out = button(ui, Button::new("What is this?"), Variant::Outline);
                self.popover ^= out.pressed.is_some();
                let about = Dialog::popover("gesso popover", &mut self.popover).trigger(&out.response);
                dialog(&ctx, about, "About the page", |ui, d| text(ui, d, "A few words that would be in the way on the page."));
                let out = button(ui, Button::new("Rest on me"), Variant::Ghost);
                tooltip(&out.response, Tooltip::new("It says what the button does"));
                if button(ui, Button::new("Show two toasts"), Variant::Secondary).pressed.is_some() {
                    self.toasts.add(&ctx, "The page is saved", (), ToastOptions::default());
                    let urgent = ToastOptions { priority: Priority::High, ..ToastOptions::default() };
                    self.toasts.add(&ctx, "The page can't be sent: no connection", (), urgent);
                }
            });
        });
        card(ui, "Gesso: accordion", "accordion(ui, Accordion::new(\"Questions\", &mut open), &items, |ui, key| …)", |ui| {
            let names = ["Can I send it back?", "How long does it take?", "Do you ship abroad?"];
            let items: Vec<_> = (1..).zip(names).map(|(k, n)| Item::new(k, n).disabled(k == 3)).collect();
            let answers = Accordion::new("Questions", &mut self.open).collapsible(true);
            accordion(ui, answers, &items, |ui, k| ui.label(if *k == 1 { "Yes, within 30 days, and it costs nothing." } else { "Three days." }));
            ui.add_space(8.0);
            disclosure(ui, Disclosure::new("Details of the order", &mut self.details), |ui| ui.label("Two shirts, one hat."));
        });
        card(ui, "Gesso: slider", "slider(ui, Slider::single(\"Volume\", &mut volume))", |ui| {
            slider(ui, Slider::single("How loud", &mut self.volume));
            slider(ui, Slider::new("Price", &mut self.price).thumb_labels(["From", "To"]));
            slider(ui, Slider::single("Not now", &mut 30.0).disabled(true));
        });
        card(ui, "Gesso: progress, meter, link, separator", "progress(ui, ProgressBar::new(\"Upload\", Some(40.0)))", |ui| {
            progress(ui, ProgressBar::new("Sending the page", Some(self.volume)));
            progress(ui, ProgressBar::new("Looking for pages", None));
            meter(ui, Meter::new("Room that is used", 86.0));
            separator(ui, Separator::new());
            ui.horizontal(|ui| {
                link(ui, Link::new("All pages").url("https://example.com/pages"));
                separator(ui, Separator::new().orientation(Orientation::Vertical));
                link(ui, Link::new("Help with pages").url("https://example.com/help"));
            });
        });
        card(ui, "Gesso: card", "card(ui, |ui| …)", |ui| {
            gesso_ui::card(ui, |ui| {
                gesso_ui::card::title(ui, "Your plan");
                ui.label("Ten pages, two people.");
                button(ui, Button::new("Change the plan"), Variant::Primary);
            });
        });
        // Beside the events, as those of the page "Toasts".
        self.toasts.show(&ctx, egui::Align2::RIGHT_BOTTOM, Vec2::new(-256.0, -12.0), gesso_ui::toast::paint);
    }
}

/// Gesso: lists and what is chosen from them.
#[derive(Default)]
struct GessoLists {
    of: PlainLists,
}

impl GessoLists {
    fn show(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        use gesso_ui::{autocomplete, combobox, list_box, search_list, tree};
        let of = &mut self.of;
        card(ui, "Gesso: combobox, autocomplete", "combobox(ui, Combobox::new(\"Fruit\", &fruits, &mut fruit))", |ui| {
            combobox(ui, Combobox::new("A fruit", &of.fruits, &mut of.fruit).clearable(true));
            combobox(ui, Combobox::multiple("Some fruits", &of.fruits, &mut of.several).placeholder("Add one"));
            autocomplete(ui, Autocomplete::new("Any text", &of.fruits, &mut of.typed).placeholder("Type, or choose"));
        });
        card(ui, "Gesso: list box", "list_box(ui, ListBox::single(\"Fruit\", &fruits, &mut fruit))", |ui| {
            list_box(ui, ListBox::single("Fruits to choose", &of.fruits, &mut of.listed));
        });
        card(ui, "Gesso: tree", "tree(ui, Tree::single(\"Files\", &files, &mut open, &mut file))", |ui| {
            tree(ui, Tree::single("Files by folder", &of.files, &mut of.open, &mut of.file));
        });
        card(ui, "Gesso: search list", "search_list(ui, SearchList::new(\"Commands\", &all, &mut text))", |ui| {
            if let Some((k, _)) = search_list(ui, SearchList::new("Look for a fruit", &of.fruits, &mut of.query)).chosen {
                log.push(format!("Gesso: found fruit {k}"));
            }
        });
    }
}

/// Gesso: numbers, codes, tags, toggles and a grid.
struct GessoInputs {
    of: PlainLists,
    rest: PlainRest,
    copies: Option<f64>,
    bold: bool,
    align: Option<u32>,
}

impl Default for GessoInputs {
    fn default() -> Self {
        Self { of: PlainLists::default(), rest: PlainRest::default(), copies: Some(2.0), bold: true, align: Some(1) }
    }
}

impl GessoInputs {
    fn show(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        use gesso_ui::{code_field, grid, number_field, tag_group, toggle, toggle_group};
        let of = &mut self.of;
        card(ui, "Gesso: number, code", "number_field(ui, NumberField::new(\"Copies\", &mut copies))", |ui| {
            number_field(ui, NumberField::new("How many", &mut self.copies).range(Some(0.0), Some(99.0), Some(1.0)));
            number_field(ui, NumberField::new("None of it", &mut Some(1.0)).disabled(true));
            code_field(ui, CodeField::new("Code by mail", &mut self.rest.code, 6).description("Six digits."));
        });
        card(ui, "Gesso: tags, toggles", "tag_group(ui, TagGroup::new(\"Colours\", &colours))", |ui| {
            tag_group(ui, TagGroup::single("One colour", &of.tags, &mut of.tag));
            let removed = tag_group(ui, TagGroup::new("Colours that can go", &of.tags).removable(true)).removed;
            log.extend(removed.iter().map(|k| format!("Gesso: colour {k} would go")));
            toggle(ui, ToggleButton::new(&mut self.bold, "Bold text"));
            let sides: Vec<_> = (1..).zip(["Start", "Middle", "End"]).map(|(k, n)| Item::new(k, n)).collect();
            toggle_group(ui, ToggleGroup::one("Side of the text", &sides, &mut self.align));
        });
        card(ui, "Gesso: grid", "grid(ui, Grid::single(\"Files\", &columns, &files, &mut file), |file, column| …)", |ui| {
            let of = |item: &Item<u32>, column: usize| if column == 0 { item.label.clone() } else { format!("{} KB", item.key * 12) };
            let files = Grid::single("Files and sizes", &self.rest.columns, &self.rest.files, &mut self.rest.file);
            grid(ui, files.sort(&mut self.rest.sort), of);
        });
    }
}

/// Gesso: calendars, dates and colours.
fn gesso_dates(ui: &mut Ui, of: &mut PlainRest) {
    use gesso_ui::{calendar, calendar_range, color_picker, date_field, date_picker, date_range_picker};
    let Some(today) = Date::new(2026, 12, 11) else { return };
    card(ui, "Gesso: calendar", "calendar(ui, Calendar::new(\"Day\", &mut day, today))", |ui| {
        calendar(ui, Calendar::new("Some day", &mut of.day, today));
    });
    card(ui, "Gesso: a range of days", "calendar_range(ui, Calendar::range(\"Stay\", &mut stay, today))", |ui| {
        calendar_range(ui, Calendar::range("Some days", &mut of.stay, today).unavailable(|d| d.day() == 24));
    });
    card(ui, "Gesso: date field and pickers", "date_picker(ui, DatePicker::new(\"Date\", &mut date, today))", |ui| {
        date_field(ui, DateField::new("Born on", &mut of.typed, today).description("As in your passport."));
        date_field(ui, DateField::new("After today", &mut Date::new(2027, 5, 1), today).max(today));
        date_picker(ui, DatePicker::new("We meet on", &mut of.picked, today));
        date_range_picker(ui, DateRangePicker::new("Away from and to", &mut of.trip, today));
        date_picker(ui, DatePicker::new("No date now", &mut Some(today), today).disabled(true));
    });
    card(ui, "Gesso: colour", "color_picker(ui, [\"Colour\", \"Hex code\"], &mut color, true)", |ui| {
        color_picker(ui, ["Colour of the page", "Its hex code"], &mut of.color, true);
    });
}

impl Default for GessoPage {
    fn default() -> Self {
        let fruits = ["Apple", "Banana", "Cherry", "Fig", "Grape"];
        Self {
            agree: true,
            news: false,
            name: String::new(),
            find: "figs".into(),
            secret: "open sesame".into(),
            seen: false,
            fruits: Collection::new((1..).zip(fruits).map(|(k, n)| Item::new(k, n).disabled(k == 3)).collect()),
            fruit: Some(2),
            sizes: (1..).zip(["Small", "Medium", "Large"]).map(|(k, n)| Item::new(k, n)).collect(),
            size: Some(2),
            pay: None,
            wifi: true,
            tab: Some(1),
            side: Some(1),
            wrap: true,
            zoom: 100,
        }
    }
}

impl GessoPage {
    fn more(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        use gesso_ui::menu::{check_item, item, radio_item, separator, submenu};
        use gesso_ui::{bar_menu, menu_button, menubar, radio_group, switch, tabs, Variant};
        card(ui, "Gesso: radio group", "radio_group(ui, RadioGroup::new(\"Size\", &sizes, &mut size))", |ui| {
            let row = RadioGroup::new("Size of the shirt", &self.sizes, &mut self.size).orientation(Orientation::Horizontal);
            radio_group(ui, row.description("It shrinks a little."));
            let pay: Vec<_> = (1..).zip(["By card", "By invoice", "In cash"]).map(|(k, n)| Item::new(k, n).disabled(k == 3)).collect();
            let open = self.pay.is_none();
            radio_group(ui, RadioGroup::new("How do you pay?", &pay, &mut self.pay).invalid(open).description("Choose one."));
        });
        card(ui, "Gesso: switch", "switch(ui, Switch::new(&mut on, \"Wi-Fi\"))", |ui| {
            switch(ui, Switch::new(&mut self.wifi, "Wi-Fi"));
            switch(ui, Switch::new(&mut self.news, "Only at night"));
            switch(ui, Switch::new(&mut true, "Always on").disabled(true));
        });
        card(ui, "Gesso: tabs", "tabs(ui, Tabs::new(\"Settings\", &mut tab), &items)", |ui| {
            let items: Vec<_> = (1..).zip(["Account", "Alerts", "Billing"]).map(|(k, n)| Item::new(k, n).disabled(k == 3)).collect();
            tabs(ui, Tabs::new("Settings", &mut self.tab), &items).panel(ui, |ui, k| ui.label(format!("What is on tab {k}.")));
            ui.add_space(8.0);
            let sides = Tabs::new("Parts", &mut self.side).orientation(Orientation::Vertical);
            tabs(ui, sides, &items);
        });
        card(ui, "Gesso: menus", "menu_button(ui, MenuButton::new(\"File\"), Variant::Outline, |ui, menu| …)", |ui| {
            menubar(ui, Menubar::new("Editor"), |ui, bar| {
                bar_menu(ui, bar, "Page", |ui, menu| {
                    for (name, keys) in [("New page", "Ctrl+N"), ("Open a page…", "Ctrl+O")] {
                        if item(ui, menu, name, keys) {
                            log.push(format!("Gesso: {name}"));
                        }
                    }
                    separator(ui, menu);
                    submenu(ui, menu, "Send to", |ui, menu| item(ui, menu, "Printer", ""));
                });
                bar_menu(ui, bar, "Look", |ui, menu| {
                    check_item(ui, menu, &mut self.wrap, "Wrap lines");
                    separator(ui, menu);
                    for zoom in [100, 150] {
                        radio_item(ui, menu, &mut self.zoom, zoom, &format!("{zoom} %"));
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                menu_button(ui, MenuButton::new("More to do"), Variant::Outline, |ui, menu| {
                    item(ui, menu, "Copy it", "");
                    item(ui, menu, "Move it", "");
                });
                menu_button(ui, MenuButton::new("Not now").disabled(true), Variant::Secondary, |_, _| {});
            });
        });
    }

    fn show(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        use gesso_ui::{button, checkbox, select, text_field, Size, Variant};
        card(ui, "Gesso: button", "button(ui, Button::new(\"Save\"), Variant::Primary)", |ui| {
            ui.horizontal_wrapped(|ui| {
                for variant in Variant::ALL {
                    if button(ui, Button::new(format!("{variant:?}")), variant).pressed.is_some() {
                        log.push(format!("Gesso: {variant:?}"));
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                button(ui, Button::new("Disabled").disabled(true), Variant::Primary);
                button(ui, Button::new("Working on it").busy(true), Variant::Primary);
            });
            // As high as the largest, for all to have the same middle.
            ui.spacing_mut().interact_size.y = 36.0;
            ui.horizontal(|ui| {
                for (name, size) in [("Small", Size::Small), ("Medium", Size::Medium), ("Large", Size::Large)] {
                    button(ui, Button::new(name), Variant::Outline.size(size));
                }
            });
        });
        card(ui, "Gesso: checkbox", "checkbox(ui, Checkbox::new(&mut on, \"I agree\"))", |ui| {
            checkbox(ui, Checkbox::new(&mut self.agree, "I agree"));
            checkbox(ui, Checkbox::new(&mut self.news, "Send me news"));
            checkbox(ui, Checkbox::new(&mut false, "Some of them").mixed(true));
            checkbox(ui, Checkbox::new(&mut true, "Can't be changed").disabled(true));
        });
        card(ui, "Gesso: text field", "text_field(ui, TextField::new(\"Name\", &mut name))", |ui| {
            text_field(ui, TextField::new("Name on the card", &mut self.name).placeholder("Ada Lovelace").description("As it is printed there."));
            text_field(ui, TextField::new("Find it", &mut self.find).search());
            let secret = TextField::new("Secret word", &mut self.secret).password(&mut self.seen);
            text_field(ui, secret.invalid(true).description("Too easy to guess."));
        });
        card(ui, "Gesso: select", "select(ui, Select::single(\"Fruit\", &fruits, &mut fruit))", |ui| {
            select(ui, Select::single("Best fruit", &self.fruits, &mut self.fruit));
            select(ui, Select::single("Nothing yet", &self.fruits, &mut None).placeholder("Choose a fruit"));
            select(ui, Select::single("No choice", &self.fruits, &mut Some(1)).disabled(true));
        });
    }
}

/// The pages with dates, and with all that is left.
struct PlainRest {
    day: Option<Date>,
    stay: Option<DateRange>,
    typed: Option<Date>,
    picked: Option<Date>,
    trip: Option<DateRange>,
    color: Color,
    code: String,
    columns: [Column; 2],
    files: Collection<u32>,
    file: Option<u32>,
    sort: Option<Sort>,
    wrap: bool,
    side: u32,
}

impl Default for PlainRest {
    fn default() -> Self {
        let range = |a: u8, b: u8| Date::new(2026, 12, a).zip(Date::new(2026, 12, b)).map(|(a, b)| DateRange::new(a, b));
        let files = ["Plan", "Letter", "Notes", "Budget"];
        Self {
            day: Date::new(2026, 12, 9),
            stay: range(15, 18),
            typed: Date::new(2026, 12, 9),
            picked: Date::new(2026, 12, 9),
            trip: range(15, 18),
            color: Color::parse_hex("#2f6fed").unwrap_or(Color::new(ColorSpace::Hsb, [220.0, 0.8, 0.9], 1.0)),
            code: "123".into(),
            columns: [Column::new("Name").sortable(true), Column::new("Size").width(64.0)],
            files: Collection::new((1..).zip(files).map(|(k, n)| Item::new(k, n).disabled(k == 4)).collect()),
            file: Some(2),
            sort: None,
            wrap: true,
            side: 1,
        }
    }
}

impl PlainRest {
    fn dates(&mut self, ui: &mut Ui) {
        let today = today();
        card(ui, "Calendar", "Calendar::new(\"Day\", &mut day, today).ui(ui)", |ui| {
            Calendar::new("A day", &mut self.day, today).ui(ui);
        });
        card(ui, "A range of days", "Calendar::range(\"Stay\", &mut stay, today).ui(ui)", |ui| {
            Calendar::range("A stay", &mut self.stay, today).unavailable(|d| d.day() == 24).ui(ui);
        });
        card(ui, "Date field", "DateField::new(\"Date\", &mut date, today).ui(ui)", |ui| {
            DateField::new("Date of birth", &mut self.typed, today).description("As in your passport.").ui(ui);
            DateField::new("Too late", &mut Date::new(2027, 5, 1), today).max(today).ui(ui);
            DateField::new("Disabled date", &mut Some(today), today).disabled(true).ui(ui);
        });
        card(ui, "Date pickers", "DatePicker::new(\"Date\", &mut date, today).ui(ui)", |ui| {
            DatePicker::new("Day of the meeting", &mut self.picked, today).ui(ui);
            DateRangePicker::new("Days of the trip", &mut self.trip, today).calendar(|c| c.months(2)).ui(ui);
        });
    }

    fn show(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        card(ui, "Colour", "ColorArea::new(\"Colour\", &mut color).ui(ui, size)", |ui| {
            let wide = ui.available_width().min(200.0);
            ColorArea::new("Plain colour", &mut self.color).ui(ui, Vec2::new(wide, 110.0));
            ColorSlider::new(Channel::Hue, &mut self.color).ui(ui, wide);
            ColorSlider::new(Channel::Alpha, &mut self.color).ui(ui, wide);
            ColorField::new("Hex code", &mut self.color).ui(ui);
        });
        card(ui, "Colour wheel, swatch", "ColorWheel::new(&mut color).ui(ui, diameter)", |ui| {
            ColorWheel::new(&mut self.color).label("Hue on a wheel").ui(ui, 140.0);
            ColorSwatch::new(&self.color).ui(ui, Vec2::splat(32.0));
        });
        card(ui, "Code field", "CodeField::new(\"Code\", &mut code, 6).ui(ui)", |ui| {
            CodeField::new("Code from the mail", &mut self.code, 6).description("Six digits.").ui(ui);
            CodeField::new("Wrong code", &mut "9999".to_owned(), 4).invalid(true).description("This isn't the code.").ui(ui);
        });
        card(ui, "Toolbar, button group", "Toolbar::new(\"Edit\").ui(ui, |ui| …)", |ui| {
            Toolbar::new("Plain tools").ui(ui, |ui| {
                for name in ["Cut", "Copy", "Paste"] {
                    if Button::new(name).ui(ui).pressed.is_some() {
                        log.push(name.into());
                    }
                }
            });
            ButtonGroup::new("Plain answer").ui(ui, |ui| {
                Button::new("Accept").ui(ui);
                Button::new("Decline").ui(ui);
            });
        });
        card(ui, "Menu bar, context menu", "Menubar::new(\"App\").ui(ui, |ui, bar| bar.add(…))", |ui| {
            Menubar::new("Plain bar").ui(ui, |ui, bar| {
                bar.add(ui, "Document", |ui, m| {
                    for name in ["New", "Open"] {
                        if m.add(ui, name) {
                            log.push(name.into());
                        }
                    }
                    m.add_separator(ui);
                    m.add_checkbox(ui, &mut self.wrap, "Word wrap");
                });
                bar.add(ui, "Panel", |ui, m| {
                    m.add_radio(ui, &mut self.side, 1, "Left side");
                    m.add_radio(ui, &mut self.side, 2, "Right side");
                    m.add_menu(ui, "Zoom", |ui, m| m.add(ui, "Larger"));
                });
            });
            let target = Button::new("Right click me").ui(ui).response;
            ContextMenu::new("Plain actions").ui(&target, |ui, m| {
                if m.add(ui, "Rename") {
                    log.push("Rename".into());
                }
            });
        });
        card(ui, "Grid", "Grid::single(\"Files\", &columns, &rows, &mut row).ui(ui, |row, column| …)", |ui| {
            let of = |item: &Item<u32>, column: usize| if column == 0 { item.label.clone() } else { format!("{} KB", item.key * 12) };
            Grid::single("Plain files", &self.columns, &self.files, &mut self.file).sort(&mut self.sort).ui(ui, of);
        });
    }
}

impl Default for PlainLists {
    fn default() -> Self {
        let fruits = ["Apple", "Banana", "Cherry", "Fig", "Grape", "Kiwi", "Lemon", "Mango", "Orange", "Pear", "Plum", "Quince"];
        let node = |k: u32, name: &str| TreeNode::new(k, name).disabled(name == "Secret");
        Self {
            fruits: Collection::new((0..).zip(fruits).map(|(k, n)| Item::new(k, n).disabled(k == 2)).collect()),
            files: TreeData::new([
                node(1, "Work").children([node(2, "Plan"), node(3, "Letters").children([node(4, "To Ada")]), node(5, "Secret")]),
                node(6, "Readme"),
            ]),
            fruit: Some(1),
            several: Selection::from_keys([1, 5]),
            typed: String::new(),
            listed: Some(3),
            open: Expanded::from_keys([1]),
            file: Some(2),
            query: String::new(),
            tags: Collection::new(["Red", "Green", "Blue"].into_iter().zip(1..).map(|(n, k)| Item::new(k, n)).collect()),
            tag: Some(2),
            dialog: false,
            popover: false,
            toasts: Toasts::new("plain toasts", 3),
        }
    }
}

impl PlainLists {
    fn show(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        card(ui, "Combobox", "Combobox::new(\"Fruit\", &fruits, &mut fruit).ui(ui)", |ui| {
            Combobox::new("One fruit", &self.fruits, &mut self.fruit).clearable(true).ui(ui);
            Combobox::multiple("Several fruits", &self.fruits, &mut self.several).placeholder("Add one").ui(ui);
            Combobox::new("Disabled combobox", &self.fruits, &mut Some(0)).disabled(true).ui(ui);
        });
        card(ui, "Autocomplete", "Autocomplete::new(\"Search\", &words, &mut text).ui(ui)", |ui| {
            Autocomplete::new("Any fruit", &self.fruits, &mut self.typed).placeholder("Type, or choose").ui(ui);
            let wrong = Autocomplete::new("Wrong one", &self.fruits, &mut self.typed);
            wrong.invalid(true).description("There is no such fruit.").ui(ui);
        });
        card(ui, "List box", "ListBox::single(\"Fruit\", &fruits, &mut fruit).ui(ui)", |ui| {
            ListBox::single("List of fruits", &self.fruits, &mut self.listed).ui(ui);
        });
        card(ui, "Tree", "Tree::single(\"Files\", &files, &mut open, &mut file).ui(ui)", |ui| {
            Tree::single("Tree of files", &self.files, &mut self.open, &mut self.file).ui(ui);
        });
        card(ui, "Search list", "SearchList::new(\"Commands\", &all, &mut text).ui(ui)", |ui| {
            if let Some((k, _)) = SearchList::new("Find a fruit", &self.fruits, &mut self.query).ui(ui).chosen {
                log.push(format!("Found fruit {k}"));
            }
        });
    }

    fn floats(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let ctx = ui.ctx().clone();
        card(ui, "Tags", "TagGroup::new(\"Colours\", &tags).ui(ui)", |ui| {
            TagGroup::single("Colours", &self.tags, &mut self.tag).ui(ui);
            let removed = TagGroup::new("Can be removed", &self.tags).removable(true).ui(ui).removed;
            log.extend(removed.iter().map(|k| format!("Colour {k} would go")));
        });
        card(ui, "Dialog, popover, hover card, toast", "Dialog::new(\"id\", &mut open).ui(&ctx, \"Title\", |ui, d| …)", |ui| {
            ui.horizontal_wrapped(|ui| {
                let button = Button::new("Delete it").ui(ui);
                self.dialog |= button.pressed.is_some();
                Dialog::alert("plain dialog", &mut self.dialog).trigger(&button.response).ui(&ctx, "Delete the project?", |ui, d| {
                    d.text(ui, "All its files go with it. This can't be undone.");
                    ui.horizontal(|ui| {
                        d.cancel_button(ui, "Keep it");
                        if d.close_button(ui, "Delete the project") {
                            log.push("Deleted".into());
                        }
                    });
                });
                let button = Button::new("Information").ui(ui);
                self.popover ^= button.pressed.is_some();
                let popover = Dialog::popover("plain popover", &mut self.popover).trigger(&button.response);
                popover.ui(&ctx, "About it", |ui, d| d.text(ui, "A few words that would be in the way on the page."));
                let who = Button::new("Grace Hopper").ui(ui).response;
                HoverCard::new("About Grace Hopper").ui(&who, |ui| ui.label("Wrote the first compiler."));
                if Button::new("Two toasts").ui(ui).pressed.is_some() {
                    self.toasts.add(&ctx, "Saved", (), ToastOptions::default());
                    self.toasts.add(&ctx, "Upload failed: no connection", (), ToastOptions { priority: Priority::High, ..ToastOptions::default() });
                }
            });
        });
        // Beside the events, as those of the page "Toasts".
        self.toasts.show(&ctx, egui::Align2::RIGHT_BOTTOM, Vec2::new(-256.0, -12.0), plain::toast);
    }
}

impl Default for PlainPage {
    fn default() -> Self {
        let names = ["Small", "Medium", "Large", "Extra large"];
        let sizes = Collection::new((0..).zip(names).map(|(k, n)| Item::new(k, n).disabled(k == 2)).collect());
        Self {
            sizes,
            size: Some(1),
            font: None,
            parts: [true, false, false],
            terms: false,
            listed: Some(0),
            in_row: Some(1),
            wifi: true,
            airplane: false,
            name: "Ada Lovelace".into(),
            mail: "ada@".into(),
            find: String::new(),
            secret: "correct horse".into(),
            shown: false,
            note: String::new(),
            busy_until: 0.0,
            guests: Some(2.0),
        }
    }
}

impl PlainPage {
    fn show(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        cards(ui, |ui| {
            card(ui, "Button", "Button::new(\"Save\").ui(ui)", |ui| self.buttons(ui, log));
            card(ui, "Checkbox", "Checkbox::new(&mut on, \"Cheese\").ui(ui)", |ui| {
                let missing = !self.terms;
                CheckAll::new(&mut self.parts, "All toppings").ui(ui);
                for (on, name) in self.parts.iter_mut().zip(["Cheese", "Olives", "Basil"]) {
                    Checkbox::new(on, name).ui(ui);
                }
                Checkbox::new(&mut self.terms, "I accept the terms, which are long enough to need a second line").invalid(missing).ui(ui);
                Checkbox::new(&mut true, "Disabled").disabled(true).ui(ui);
            });
            card(ui, "Radio group", "RadioGroup::new(\"Show\", &items, &mut show).ui(ui)", |ui| {
                let items = [(0, "All"), (1, "Played"), (2, "Unplayed"), (3, "Disabled")].map(|(k, n)| Item::new(k, n).disabled(k == 3));
                RadioGroup::new("Show", &items, &mut self.listed).ui(ui);
                RadioGroup::new("In a row", &items[..3], &mut self.in_row).orientation(Orientation::Horizontal).ui(ui);
            });
            card(ui, "Switch", "Switch::new(&mut on, \"Wi-Fi\").ui(ui)", |ui| {
                Switch::new(&mut self.wifi, "Wi-Fi").ui(ui);
                Switch::new(&mut self.airplane, "Airplane mode").ui(ui);
                Switch::new(&mut true, "On and disabled").disabled(true).ui(ui);
                Switch::new(&mut false, "Off and disabled").disabled(true).ui(ui);
            });
            card(ui, "Text field", "TextField::new(\"Name\", &mut name).ui(ui)", |ui| {
                TextField::new("Name", &mut self.name).ui(ui);
                let wrong = !self.mail.contains('.');
                let says = if wrong { "Enter a whole address, such as ada@example.com." } else { "We write only if we must." };
                TextField::new("Mail", &mut self.mail).invalid(wrong).description(says).ui(ui);
                TextField::new("Disabled", &mut String::from("Can't be changed")).disabled(true).ui(ui);
            });
            card(ui, "More kinds of text field", "search, password, lines", |ui| {
                TextField::new("Find", &mut self.find).search().placeholder("A name").ui(ui);
                TextField::new("Password", &mut self.secret).password(&mut self.shown).ui(ui);
                TextField::new("Note", &mut self.note).lines(3).ui(ui);
            });
            card(ui, "Select", "Select::single(\"Size\", &sizes, &mut size).ui(ui)", |ui| {
                Select::single("Size", &self.sizes, &mut self.size).ui(ui);
                let missing = self.font.is_none();
                let says = if missing { "Choose one." } else { "" };
                let font = Select::single("Size of the text", &self.sizes, &mut self.font).placeholder("None").invalid(missing).description(says);
                font.search(plain::search).ui(ui);
                Select::single("Disabled", &self.sizes, &mut Some(0)).disabled(true).ui(ui);
            });
            card(ui, "Number field", "NumberField::new(\"Guests\", &mut guests).ui(ui)", |ui| {
                NumberField::new("Guests", &mut self.guests).range(Some(1.0), Some(12.0), None).ui(ui);
                NumberField::new("Disabled number", &mut Some(3.0)).disabled(true).ui(ui);
            });
            card(ui, "Some of it your own", "plain::check_box, plain::focus_ring", |ui| {
                Checkbox::new(&mut self.terms, "Only the box is the library's").show(ui, |ui, state| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::hover());
                    ui.painter().rect_filled(rect, 8.0, ui.visuals().faint_bg_color);
                    let place = Rect::from_center_size(rect.right_center() - Vec2::new(20.0, 0.0), Vec2::splat(16.0));
                    plain::check_box(ui, place, &CheckboxState { focus_visible: false, ..*state });
                    let font = egui::TextStyle::Body.resolve(ui.style());
                    let at = rect.left_center() + Vec2::new(12.0, 0.0);
                    ui.painter().text(at, egui::Align2::LEFT_CENTER, "Only the box is the library's", font, ui.visuals().text_color());
                    plain::focus_ring(ui, rect, state.focus_visible);
                });
            });
        });
    }

    fn buttons(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let now = ui.input(|i| i.time);
        ui.horizontal_wrapped(|ui| {
            if Button::new("Save").ui(ui).pressed.is_some() {
                log.push("Save pressed".into());
            }
            Button::new("Disabled").disabled(true).ui(ui);
            if Button::new("Sync").busy(self.busy_until > now).ui(ui).pressed.is_some() {
                self.busy_until = now + 3.0;
                log.push("Sync: busy for 3 seconds".into());
            }
        });
        Button::new("A button with so much to say that it does not fit on a single line of this card").ui(ui);
    }
}

/// A card with its rows closer together, as a form has them.
/// The Tree page's nodes and values.
struct Forest {
    files: TreeData<u32>,
    open: Expanded<u32>,
    file: Option<u32>,
    marked: Selection<u32>,
    open_marked: Expanded<u32>,
    open_contents: Expanded<u32>,
    big: TreeData<u32>,
    open_big: Expanded<u32>,
    entry: Option<u32>,
}

impl Default for Forest {
    fn default() -> Self {
        let node = |k: u32, name: &str| TreeNode::new(k, name).disabled(name == "secrets.env");
        let files = TreeData::new([
            node(0, "Projects").children([
                node(1, "project-1.docx"),
                node(2, "project-2.docx"),
                node(3, "Archive").children([node(4, "2024.zip"), node(5, "2025.zip"), node(6, "secrets.env")]),
            ]),
            node(7, "Reports").children([node(8, "Q1.pdf"), node(9, "Q2.pdf")]),
            node(10, "notes.txt"),
        ]);
        // 100 folders of 99 files.
        let folder =
            |f: u32| node(f * 100, &format!("Folder {}", f + 1)).children((1..100).map(move |i| TreeNode::new(f * 100 + i, format!("File {}.{i}", f + 1))));
        Self {
            files,
            open: Expanded::from_keys([0]),
            file: Some(4),
            marked: Selection::new(),
            open_marked: Expanded::from_keys([0, 7]),
            open_contents: Expanded::new(),
            big: TreeData::new((0..100).map(folder)),
            open_big: Expanded::from_keys((0..100).map(|f| f * 100)),
            entry: None,
        }
    }
}

/// The Tags page's tags and values.
struct Labels {
    pets: Collection<u32>,
    filters: Collection<u32>,
    marked: Selection<u32>,
    size: Option<u32>,
    sizes: Collection<u32>,
}

impl Labels {
    fn pets() -> Collection<u32> {
        let names = ["Cat", "Dog", "Hamster", "Rabbit", "Parrot", "Tortoise", "Goldfish"];
        Collection::new((0..).zip(names).map(|(i, n)| Item::new(i, n).disabled(n == "Tortoise")).collect())
    }
}

impl Default for Labels {
    fn default() -> Self {
        let list = |names: &[&str]| Collection::new((0..).zip(names).map(|(i, n)| Item::new(i, *n)).collect());
        Self {
            pets: Self::pets(),
            filters: list(&["News", "Travel", "Food", "Science", "Music", "Sport"]),
            marked: Selection::from_keys([1, 3]),
            size: Some(1),
            sizes: list(&["Small", "Medium", "Large"]),
        }
    }
}

/// The page of text fields.
#[derive(Default)]
struct Texts {
    name: String,
    mail: String,
    short: String,
    code: String,
    find: String,
    about: String,
    secret: String,
    shown: bool,
    checked: bool,
}

/// What the Colour page shows.
struct Colors {
    picked: Color,
    channels: Color,
    paper: Option<usize>,
    note: Color,
}

/// What the Drag and drop page shows.
struct Drags {
    tasks: Vec<String>,
    /// Each file, and the folder it is in.
    files: Vec<(&'static str, usize)>,
}

/// Colours to choose from.
const PAPERS: [&str; 6] = ["#f44336", "#ff9800", "#ffeb3b", "#4caf50", "#2196f3", "#9c27b0"];

/// What the Calendar page shows.
struct Dates {
    today: Date,
    meeting: Option<Date>,
    departure: Option<Date>,
    delivery: Option<Date>,
    stay: Option<DateRange>,
    born: Option<Date>,
    pickup: Option<Date>,
    due: Option<Date>,
    trip: Option<Date>,
    visit: Option<Date>,
    tour: Option<DateRange>,
}

/// An app asks the library that it has for dates; this is the date in UTC.
fn today() -> Date {
    // The clock of the standard library stops the program there.
    if cfg!(target_arch = "wasm32") {
        return Date::new(2026, 12, 11).unwrap_or(Date::MIN);
    }
    let days = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs() / 86_400);
    Date::new(1970, 1, 1).unwrap_or(Date::MIN).plus_days(days as i32)
}

impl Dates {
    fn on(today: Date) -> Self {
        Self { today, meeting: None, departure: None, delivery: None, stay: None, born: None, pickup: None, due: None, trip: None, visit: None, tour: None }
    }
}

/// What the Grid page shows.
struct Tables {
    /// Name, kind, size in KB, number of copies.
    data: Vec<(&'static str, &'static str, u32, Option<f64>)>,
    files: Collection<u32>,
    columns: Vec<Column>,
    sort: Option<Sort>,
    file: Option<u32>,
    marked: Selection<u32>,
    order_columns: Vec<Column>,
    big: Collection<u32>,
    big_columns: Vec<Column>,
    big_widths: ColumnWidths,
    entry: Option<u32>,
}

impl Default for Tables {
    fn default() -> Self {
        let data = vec![
            ("budget.xlsx", "Sheet", 48, Some(1.0)),
            ("holiday.jpg", "Picture", 3_200, Some(4.0)),
            ("letter.docx", "Document", 21, Some(2.0)),
            ("notes.txt", "Text", 2, Some(1.0)),
            ("secrets.env", "Text", 1, None),
            ("song.mp3", "Music", 5_400, Some(1.0)),
        ];
        let item = |(i, d): (u32, &(&str, &str, u32, Option<f64>))| Item::new(i, d.0).disabled(d.0 == "secrets.env");
        Self {
            files: Collection::new((0..).zip(&data).map(item).collect()),
            data,
            columns: vec![
                Column::new("Name").at_least(120.0).sortable(true),
                Column::new("Kind").at_most(84.0),
                Column::new("Size").width(84.0).sortable(true),
            ],
            sort: None,
            file: Some(2),
            marked: Selection::new(),
            order_columns: vec![Column::new("Name"), Column::new("Copies").width(72.0), Column::new("Tools").width(84.0)],
            big: Collection::new((0..10_000).map(|i| Item::new(i, format!("Row {}", i + 1))).collect()),
            big_columns: std::iter::once(Column::new("Row")).chain((1..12).map(|c| Column::new(format!("Column {c}")))).map(|c| c.resizable(true)).collect(),
            big_widths: ColumnWidths::new(),
            entry: None,
        }
    }
}

/// The List box page's options and values. The collections are kept: building one indexes it.
struct Lists {
    fruits: Collection<u32>,
    food: Collection<u32>,
    files: Collection<u32>,
    rows: Collection<u32>,
    fruit: Option<u32>,
    basket: Selection<u32>,
    chosen_files: Selection<u32>,
    row: Option<u32>,
    drink: Option<u32>,
    /// The comboboxes' choices.
    snack: Option<u32>,
    recipe: Selection<u32>,
    /// The autocompletes' text.
    search: String,
    note: String,
    toppings: Selection<u32>,
    line: Option<u32>,
}

impl Default for Lists {
    fn default() -> Self {
        let list = |from: u32, names: &[&str]| -> Vec<Item<u32>> { names.iter().zip(from..).map(|(n, i)| Item::new(i, *n).disabled(*n == "Kiwi")).collect() };
        Self {
            fruits: Collection::new(list(0, &["Apple", "Banana", "Cherry", "Kiwi", "Mango", "Pear"])),
            food: Collection::with_sections([
                ("Fruit".to_owned(), list(0, &["Apple", "Pear"])),
                ("Vegetables".to_owned(), list(10, &["Carrot", "Kale", "Leek"])),
                ("Bakery".to_owned(), list(20, &["Bread", "Bagel"])),
            ]),
            files: Collection::new(list(0, &["budget.xlsx", "holiday.jpg", "letter.docx", "notes.txt", "song.mp3"])),
            rows: Collection::new((0..10_000).map(|i| Item::new(i, format!("Row {}", i + 1))).collect()),
            fruit: Some(1),
            basket: Selection::from_keys([10]),
            chosen_files: Selection::new(),
            row: None,
            drink: None,
            snack: None,
            recipe: Selection::from_keys([0]),
            search: String::new(),
            note: String::new(),
            toppings: Selection::from_keys([0, 11]),
            line: Some(4_999),
        }
    }
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            page: Some(Page::Buttons),
            dark: true,
            styled: false,
            locale: Some(0),
            plain: PlainPage::default(),
            plain_more: PlainParts::default(),
            plain_lists: PlainLists::default(),
            plain_rest: PlainRest::default(),
            gesso: GessoPage::default(),
            gesso_floats: GessoFloats::default(),
            gesso_lists: GessoLists::default(),
            gesso_inputs: GessoInputs::default(),
            gesso_dates: PlainRest::default(),
            gesso_tasks: Date::new(2026, 12, 11).map(tasks::Tasks::new),
            log: VecDeque::new(),
            presses: 0,
            bold: false,
            italic: true,
            pinned: false,
            terms: false,
            toppings: [true, false, false],
            wifi: true,
            airplane: false,
            size: Some("m"),
            align: None,
            plan: Some("free"),
            tab_a: Some("general"),
            tab_b: Some("general"),
            tab_c: Some("general"),
            tb_bold: false,
            busy_until: 0.0,
            aligned: Some("Left"),
            tb_align: Some("left"),
            details: false,
            faq_single: vec!["ship"],
            faq_multi: Vec::new(),
            volume: 40.0,
            price: [20.0, 80.0],
            eq: 0.0,
            opacity: 0.5,
            three: [10.0, 50.0, 90.0],
            colors: Colors {
                picked: Color::new(ColorSpace::Hsb, [210.0, 70.0, 85.0], 1.0),
                channels: Color::from_rgb([200, 120, 40]),
                paper: Some(4),
                note: Color::new(ColorSpace::Hsb, [48.0, 60.0, 95.0], 1.0),
            },
            drags: Drags {
                tasks: ["Wash the car", "Buy bread", "Call the bank", "Water the plants", "Read a book"].map(str::to_owned).to_vec(),
                files: vec![("Photo", 0), ("Letter", 0), ("Invoice", 1)],
            },
            note_open: false,
            texts: Texts::default(),
            little_room: false,
            qty: Some(1.0),
            amount: None,
            ratio: Some(0.5),
            discount: Some(0.15),
            population: Some(1_234_567.0),
            disk: 62.0,
            upload: Some(35.0),
            uploading: false,
            dialog: false,
            alert: false,
            popovers: [false; 4],
            modal_popover: false,
            untitled: false,
            name: "Ada".into(),
            toasts: Toasts::new("gallery", 3),
            toast_count: 0,
            word_wrap: true,
            line_numbers: false,
            snap_to_grid: true,
            zoom: "100",
            sort: "name",
            forest: Forest::default(),
            tables: Tables::default(),
            dates: Dates::on(today()),
            labels: Labels::default(),
            lists: Lists::default(),
            fruit: None,
            city: Some(2),
            fixed: Some(1),
            service: Service { waiting: true, ..Service::default() },
            select_service: Service { waiting: true, ..Service::default() },
            custom: (None, String::new()),
            completed: String::new(),
            palette: Palette::default(),
        }
    }
}

impl Gallery {
    /// The gallery on another day than this one: pictures of it are the same every day.
    pub fn on(today: Date) -> Self {
        Self { dates: Dates::on(today), ..Self::default() }
    }

    /// Draw the whole gallery into `ui` (call every frame).
    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if !std::mem::replace(&mut self.styled, true) {
            theme::install(&ctx);
        }
        theme::sync(&ctx);
        let (tag, _, rtl) = LOCALES[self.locale.unwrap_or(0)];
        let locale = Locale::new(tag);
        bisque_ui::set_locale(&ctx, if rtl { locale.direction(Direction::Rtl) } else { locale });
        ctx.set_theme(if self.dark { egui::Theme::Dark } else { egui::Theme::Light });

        let bar = egui::Frame::new().fill(ui.visuals().panel_fill).inner_margin(Margin::symmetric(16, 10)).stroke(ui.visuals().window_stroke);
        egui::Panel::top("bisque-gallery-top").frame(bar).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(theme::strong("Bisque").size(theme::px(&ctx, 18.0)));
                ui.label(RichText::new("gallery").size(theme::px(&ctx, 18.0)).weak());
                ui.add_space(24.0);
                let dark = Switch::new(&mut self.dark, "Dark theme").show(ui, |ui, st| switch_look(ui, st.on, &st.control, "Dark theme"));
                if dark.toggled.is_some() {
                    self.log.push_front(format!("Theme: {}", if self.dark { "dark" } else { "light" }));
                }
                ui.add_space(20.0);
                ui.label(RichText::new("Locale").weak());
                let items: Vec<Item<usize>> = LOCALES.iter().enumerate().map(|(i, (_, name, _))| Item::new(i, *name)).collect();
                let out = RadioGroup::new("Locale", &items, &mut self.locale).orientation(Orientation::Horizontal).show(ui, |ui, item, st| {
                    radio_look(ui, st.checked, &st.control, &item.label);
                });
                if let Some((i, _)) = out.changed {
                    self.log.push_front(format!("Locale: {}", LOCALES[i].1));
                }
            });
        });

        // Events, newest first.
        let side = egui::Frame::new().fill(ui.visuals().panel_fill).inner_margin(pane_margin(14, 14)).stroke(ui.visuals().window_stroke);
        egui::Panel::right("bisque-gallery-log").default_size(240.0).frame(side).show(ui, |ui| {
            ui.label(theme::strong("Events"));
            ui.label(RichText::new("What the components reported, newest first.").weak().small());
            ui.separator();
            pane(ui, |ui| {
                for line in &self.log {
                    ui.label(RichText::new(line).monospace().small());
                }
            });
        });

        let mut nav = None;
        egui::Panel::left("bisque-gallery-nav").default_size(210.0).frame(side).show(ui, |ui| {
            // There are more pages than fit in a low window.
            pane(ui, |ui| {
                ui.label(RichText::new("COMPONENTS").small().weak());
                ui.add_space(2.0);
                let out = Tabs::new("Components", &mut self.page).orientation(Orientation::Vertical).show(ui, |list, ui| {
                    ui.vertical(|ui| {
                        for p in Page::ALL {
                            list.tab(ui, p, p.title(), false, |ui, st| nav_look(ui, st, p.title()));
                        }
                    });
                });
                ui.add_space(12.0);
                ui.label(RichText::new("Arrows move between pages; Tab goes to the page.").weak().small());
                nav = Some(out);
            });
        });

        let mut log = Vec::new();
        let page_frame = egui::Frame::new().fill(ui.visuals().extreme_bg_color).inner_margin(pane_margin(24, 18));
        egui::CentralPanel::default().frame(page_frame).show(ui, |ui| {
            let Some(nav) = nav else { return };
            pane(ui, |ui| {
                nav.panel(ui, |ui, page| {
                    ui.heading(page.title());
                    ui.add_space(12.0);
                    match *page {
                        Page::Buttons => self.buttons(ui, &mut log),
                        Page::Choices => self.choices(ui, &mut log),
                        Page::Radio => self.radio(ui, &mut log),
                        Page::Tabs => self.tabs(ui, &mut log),
                        Page::Toolbar => self.toolbar(ui, &mut log),
                        Page::Disclosure => self.disclosure(ui, &mut log),
                        Page::Slider => self.slider(ui, &mut log),
                        Page::TextFields => self.text_fields(ui, &mut log),
                        Page::NumberField => self.number_field(ui, &mut log),
                        Page::Colors => self.colors(ui, &mut log),
                        Page::Drag => self.drag(ui, &mut log),
                        Page::Meter => self.meter(ui, &mut log),
                        Page::ScrollAreas => self.scroll_areas(ui, &mut log),
                        Page::Dialogs => self.dialogs(ui, &mut log),
                        Page::Tooltips => self.tooltips(ui, &mut log),
                        Page::Toasts => self.toasts_page(ui, &mut log),
                        Page::ListBox => self.list_box(ui, &mut log),
                        Page::Trees => self.trees(ui, &mut log),
                        Page::Grids => self.grids(ui, &mut log),
                        Page::Tags => self.tags(ui, &mut log),
                        Page::Calendars => self.calendars(ui, &mut log),
                        Page::DateFields => self.date_fields(ui, &mut log),
                        Page::Select => self.select(ui, &mut log),
                        Page::Combobox => self.combobox(ui, &mut log),
                        Page::SearchList => self.search_list(ui, &mut log),
                        Page::Menus => self.menus(ui, &mut log),
                        Page::Plain => self.plain.show(ui, &mut log),
                        Page::PlainMore => cards(ui, |ui| self.plain_more.show(ui, &mut log)),
                        Page::PlainLists => cards(ui, |ui| self.plain_lists.show(ui, &mut log)),
                        Page::PlainFloats => cards(ui, |ui| self.plain_lists.floats(ui, &mut log)),
                        Page::PlainDates => cards(ui, |ui| self.plain_rest.dates(ui)),
                        Page::PlainRest => cards(ui, |ui| self.plain_rest.show(ui, &mut log)),
                        Page::Gesso => cards(ui, |ui| self.gesso.show(ui, &mut log)),
                        Page::GessoMore => cards(ui, |ui| self.gesso.more(ui, &mut log)),
                        Page::GessoFloats => cards(ui, |ui| self.gesso_floats.show(ui, &mut log)),
                        Page::GessoLists => cards(ui, |ui| self.gesso_lists.show(ui, &mut log)),
                        Page::GessoInputs => cards(ui, |ui| self.gesso_inputs.show(ui, &mut log)),
                        Page::GessoDates => cards(ui, |ui| gesso_dates(ui, &mut self.gesso_dates)),
                        Page::GessoTasks => cards(ui, |ui| {
                            card_of(ui, 420.0, "Gesso: things to do", "cargo run -p bisque-gallery --example tasks", |ui| {
                                // Beside the events, as those of the page "Toasts".
                                self.gesso_tasks.iter_mut().for_each(|app| app.show(ui, Vec2::new(-256.0, -12.0)));
                            });
                        }),
                    }
                });
            });
        });

        // Toasts live outside any page, so they stay while you switch pages.
        for key in self.toasts.show(&ctx, egui::Align2::RIGHT_BOTTOM, Vec2::new(-256.0, -12.0), |ui, t| {
            theme::popup_frame(ui).inner_margin(Margin::same(10)).show(ui, |ui| {
                ui.set_width(240.0);
                let color = if t.priority == Priority::High { ui.visuals().error_fg_color } else { ui.visuals().strong_text_color() };
                ui.label(RichText::new(t.text).color(color));
                if let Some(left) = t.remaining {
                    ui.label(RichText::new(format!("{left:.0} s")).weak().small());
                }
                ui.horizontal(|ui| {
                    if *t.content {
                        t.action(ui, "Undo", |ui, st| button_face(ui, st, "Undo"));
                    }
                    t.close(ui, |ui, st| button_face(ui, st, "Close"));
                });
            });
        }) {
            log.push(format!("Toast {key} closed"));
        }

        for line in log {
            self.log.push_front(line);
        }
        self.log.truncate(60);
    }

    fn buttons(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        cards(ui, |ui| {
            card(ui, "Button", "Enter or Space presses; Space fires on release.", |ui| {
                ui.horizontal(|ui| {
                    if button(ui, "Save", false).is_some() {
                        self.presses += 1;
                        log.push(format!("Save pressed ({})", self.presses));
                    }
                    button(ui, "Disabled", true);
                });
                ui.horizontal(|ui| {
                    let out = Button::new("Publish").unavailable(true).description("Nothing has changed.").show(ui, |ui, st| button_face(ui, st, "Publish"));
                    Tooltip::new("Nothing has changed").show(ui.ctx(), &out.response, |ui, _| {
                        ui.label("Nothing has changed");
                    });
                    let now = ui.input(|i| i.time);
                    let busy = self.busy_until > now;
                    let out = Button::new("Sync").busy(busy).show(ui, |ui, st| button_face(ui, st, if st.busy { "Syncing…" } else { "Sync" }));
                    if out.pressed.is_some() {
                        self.busy_until = now + 3.0;
                        log.push("Sync: busy for 3 seconds".into());
                    }
                    if busy {
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
                    }
                });
                ui.label(RichText::new(format!("Pressed {} times", self.presses)).weak());
            });
            card(ui, "Button group", "In a row, or below each other without room.", |ui| {
                Checkbox::new(&mut self.little_room, "Little room")
                    .show(ui, |ui, st| checkbox_look(ui, st.checked, st.focus_visible, st.hovered, st.disabled, "Little room"));
                let room = if self.little_room { 120.0 } else { ui.available_width() };
                ui.allocate_ui(Vec2::new(room, 0.0), |ui| {
                    ButtonGroup::new("Steps").show(ui, |ui, _| {
                        for name in ["Back", "Skip", "Next"] {
                            if button(ui, name, false).is_some() {
                                log.push(format!("{name} pressed"));
                            }
                        }
                    });
                });
            });
            card(ui, "Toggle button", "aria-pressed; read-only is focusable.", |ui| {
                // Two rows: a row of headless buttons doesn't wrap.
                for row in [vec![(&mut self.bold, "Bold", false), (&mut self.italic, "Italic", false)], vec![(&mut self.pinned, "Pinned (read-only)", true)]] {
                    ui.horizontal(|ui| {
                        for (v, name, ro) in row {
                            let out = ToggleButton::new(v, name).read_only(ro).show(ui, |ui, st| toggle_face(ui, st.on, &st.control, name));
                            if out.toggled.is_some() {
                                log.push(format!("{name}: {}", if *v { "on" } else { "off" }));
                            }
                        }
                    });
                }
            });
            card(ui, "Toggle group", "Arrows move; at most one is on.", |ui| {
                let items = ["Left", "Center", "Right"].map(|n| Item::new(n, n));
                let out = ui
                    .horizontal(|ui| {
                        ToggleGroup::one("Alignment", &items, &mut self.aligned).show(ui, |ui, it, st| toggle_face(ui, st.on, &st.control, &it.label))
                    })
                    .inner;
                if out.changed.is_some() {
                    log.push(format!("Alignment: {:?}", self.aligned));
                }
            });
            card(ui, "Link", "Enter follows; it isn't a button (Space scrolls).", |ui| {
                ui.horizontal(|ui| {
                    for (name, disabled) in [("Documentation", false), ("Disabled link", true)] {
                        let out = Link::new(name).url("https://example.com").disabled(disabled).show(ui, |ui, st| {
                            let mut t = RichText::new(name).underline();
                            t = if st.disabled { t.weak() } else { t.color(ui.visuals().hyperlink_color) };
                            let r = ui.label(t);
                            if st.focus_visible {
                                ui.painter().rect_stroke(r.rect.expand(2.0), 2.0, wireframe::stroke(ui, false, true, true, false), egui::StrokeKind::Outside);
                            }
                        });
                        if out.followed.is_some() {
                            log.push(format!("{name} followed (the app opens the URL)"));
                        }
                    }
                });
            });
        });
    }

    fn choices(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        cards(ui, |ui| {
            card(ui, "Checkbox", "Space toggles; Enter doesn't.", |ui| {
                if Checkbox::new(&mut self.terms, "I accept the terms")
                    .show(ui, |ui, st| checkbox_look(ui, st.checked, st.focus_visible, st.hovered, st.disabled, "I accept the terms"))
                    .toggled
                    .is_some()
                {
                    log.push(format!("Terms: {}", self.terms));
                }
                let mut off = false;
                Checkbox::new(&mut off, "Disabled")
                    .disabled(true)
                    .show(ui, |ui, st| checkbox_look(ui, st.checked, st.focus_visible, st.hovered, st.disabled, "Disabled"));
            });
            card(ui, "Indeterminate (select all)", "The parent is mixed while some are checked. It goes round: all, none, the mix before.", |ui| {
                CheckboxGroup::new("Toppings").show(ui, |ui| {
                    let out = CheckAll::new(&mut self.toppings, "All toppings")
                        .show(ui, |ui, st| checkbox_look(ui, st.checked, st.focus_visible, st.hovered, st.disabled, "All toppings"));
                    if out.toggled.is_some() {
                        log.push(format!("Toppings: {:?}", self.toppings));
                    }
                    ui.indent("toppings", |ui| {
                        for (i, name) in ["Cheese", "Olives", "Basil"].into_iter().enumerate() {
                            if Checkbox::new(&mut self.toppings[i], name)
                                .show(ui, |ui, st| checkbox_look(ui, st.checked, st.focus_visible, st.hovered, st.disabled, name))
                                .toggled
                                .is_some()
                            {
                                log.push(format!("{name}: {}", self.toppings[i]));
                            }
                        }
                    });
                });
            });
            card(ui, "Switch", "Space and Enter toggle; role switch.", |ui| {
                for (v, name, disabled, ro) in [(&mut self.wifi, "Wi-Fi", false, false), (&mut self.airplane, "Airplane mode (read-only)", false, true)] {
                    if Switch::new(v, name).disabled(disabled).read_only(ro).show(ui, |ui, st| switch_look(ui, st.on, &st.control, name)).toggled.is_some() {
                        log.push(format!("{name}: {}", if *v { "on" } else { "off" }));
                    }
                }
                let mut on = true;
                Switch::new(&mut on, "Disabled").disabled(true).show(ui, |ui, st| switch_look(ui, st.on, &st.control, "Disabled"));
            });
        });
    }

    fn radio(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let sizes = [Item::new("s", "Small"), Item::new("m", "Medium"), Item::new("l", "Large"), Item::new("xl", "Extra large (sold out)").disabled(true)];
        let aligns = [Item::new("left", "Left"), Item::new("center", "Center"), Item::new("right", "Right")];
        let plans = [Item::new("free", "Free"), Item::new("pro", "Pro")];
        cards(ui, |ui| {
            card(ui, "Vertical", "Arrows move and select; one Tab stop; disabled skipped.", |ui| {
                if let Some((k, _)) =
                    RadioGroup::new("Size", &sizes, &mut self.size).show(ui, |ui, it, st| radio_look(ui, st.checked, &st.control, &it.label)).changed
                {
                    log.push(format!("Size: {k}"));
                }
            });
            card(ui, "Horizontal, nothing chosen, required", "Tab lands on the first; Left/Right follow the reading direction.", |ui| {
                in_line(ui, |ui| {
                    let group = RadioGroup::new("Alignment", &aligns, &mut self.align).orientation(Orientation::Horizontal).required(true);
                    if let Some((k, _)) = group.show(ui, |ui, it, st| radio_look(ui, st.checked, &st.control, &it.label)).changed {
                        log.push(format!("Alignment: {k}"));
                    }
                });
            });
            card(ui, "Disabled group", "Not in the Tab order.", |ui| {
                RadioGroup::new("Plan", &plans, &mut self.plan).disabled(true).show(ui, |ui, it, st| radio_look(ui, st.checked, &st.control, &it.label));
            });
        });
    }

    fn tabs(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let tabs = [("general", "General", false), ("privacy", "Privacy", false), ("beta", "Beta", true), ("about", "About", false)];
        cards(ui, |ui| {
            for (title, note, manual, vertical, value) in [
                ("Automatic", "Arrows select at once; Home/End.", false, false, &mut self.tab_a),
                ("Manual activation", "Arrows move focus; Enter or Space selects.", true, false, &mut self.tab_b),
                ("Vertical", "Up/Down.", false, true, &mut self.tab_c),
            ] {
                card(ui, title, note, |ui| {
                    let label = format!("{title} tabs");
                    let out = Tabs::new(label.as_str(), value)
                        .manual(manual)
                        .orientation(if vertical { Orientation::Vertical } else { Orientation::Horizontal })
                        .show(ui, |list, ui| {
                            let row = |ui: &mut Ui, list: &mut bisque_ui::TabList<&'static str>| {
                                for (k, l, d) in tabs {
                                    if !vertical {
                                        room_for(ui, l, 20.0);
                                    }
                                    list.tab(ui, k, l, d, |ui, st| tab_look(ui, st, l));
                                }
                            };
                            if vertical {
                                ui.vertical(|ui| row(ui, list));
                            } else {
                                // They have padding of their own.
                                ui.spacing_mut().item_spacing.x = 0.0;
                                ui.horizontal_wrapped(|ui| row(ui, list));
                            }
                        });
                    if let Some((k, _)) = out.changed {
                        log.push(format!("{title}: {k}"));
                    }
                    out.panel(ui, |ui, k| {
                        egui::Frame::new().inner_margin(8).stroke(ui.visuals().widgets.noninteractive.bg_stroke).show(ui, |ui| {
                            ui.label(format!("The {k} panel."));
                            button(ui, &format!("A button in {k}"), false);
                        });
                    });
                });
            }
        });
    }

    fn toolbar(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let aligns = [Item::new("left", "Align left"), Item::new("center", "Center"), Item::new("right", "Align right")];
        cards(ui, |ui| {
            card(ui, "Toolbar", "One Tab stop; arrows move inside; Home/End.", |ui| {
                Toolbar::new("Formatting").show(ui, |ui| {
                    in_line(ui, |ui| {
                        for name in ["Cut", "Copy", "Paste"] {
                            if button(ui, name, false).is_some() {
                                log.push(name.to_string());
                            }
                        }
                        Separator::new().orientation(Orientation::Vertical).show(ui, |ui| {
                            ui.separator();
                        });
                        if ToggleButton::new(&mut self.tb_bold, "Bold").show(ui, |ui, st| toggle_face(ui, st.on, &st.control, "B")).toggled.is_some() {
                            log.push(format!("Bold: {}", self.tb_bold));
                        }
                    });
                    in_line(ui, |ui| {
                        let group = RadioGroup::new("Text alignment", &aligns, &mut self.tb_align).orientation(Orientation::Horizontal);
                        if let Some((k, _)) = group.show(ui, |ui, it, st| toggle_face(ui, st.checked, &st.control, &it.label)).changed {
                            log.push(format!("Alignment: {k}"));
                        }
                    });
                });
            });
            card(ui, "Vertical toolbar", "Up/Down.", |ui| {
                Toolbar::new("Tools").orientation(Orientation::Vertical).show(ui, |ui| {
                    for name in ["Select", "Pen", "Eraser"] {
                        if button(ui, name, false).is_some() {
                            log.push(format!("Tool: {name}"));
                        }
                    }
                });
            });
            card(ui, "Separator", "Semantic (read) or decorative (hidden).", |ui| {
                ui.label("Above");
                Separator::new().show(ui, |ui| {
                    ui.separator();
                });
                ui.label("Below (a decorative one follows)");
                Separator::new().decorative(true).show(ui, |ui| {
                    ui.separator();
                });
            });
        });
    }

    fn disclosure(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let faq = [("ship", "Shipping"), ("returns", "Returns"), ("pay", "Payment")];
        cards(ui, |ui| {
            card(ui, "Disclosure", "Enter or Space; aria-expanded.", |ui| {
                let t = Disclosure::new("Show details", &mut self.details).trigger(ui, |ui, st| disclosure_look(ui, st.open, &st.control, "Details"));
                if t.toggled.is_some() {
                    log.push(format!("Details: {}", if t.open { "open" } else { "closed" }));
                }
                t.panel(ui, |ui| {
                    ui.label("Hidden content, revealed. Its controls join the Tab order.");
                    button(ui, "Inside", false);
                });
            });
            for (title, multiple, value) in [("Accordion, one at a time", false, &mut self.faq_single), ("Accordion, several open", true, &mut self.faq_multi)]
            {
                card(ui, title, "Headings with buttons; Tab between them.", |ui| {
                    let label = title.to_owned();
                    let (_, changed) = Accordion::new(label, value).multiple(multiple).show(ui, |acc, ui| {
                        for (k, l) in faq {
                            let item = acc.item(ui, k, l, false, |ui, st| disclosure_look(ui, st.open, &st.control, l));
                            item.panel(ui, |ui| {
                                ui.label(format!("About {}.", l.to_lowercase()));
                            });
                        }
                    });
                    if let Some((k, open, _)) = changed {
                        log.push(format!("{title}: {k} {}", if open { "opened" } else { "closed" }));
                    }
                });
            }
        });
    }

    fn slider(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        cards(ui, |ui| {
            card(ui, "Single", "Arrows step; Page Up/Down and Shift+arrows a tenth; Home/End.", |ui| {
                if Slider::single("Volume", &mut self.volume).show(ui, Vec2::new(220.0, 24.0), paint_slider).changed.is_some() {
                    log.push(format!("Volume: {:.0}", self.volume));
                }
                ui.label(format!("{:.0}", self.volume));
            });
            card(ui, "Range, 10 apart", "Each thumb is a Tab stop; they can't cross.", |ui| {
                let out = Slider::new("Price", &mut self.price)
                    .range(0.0, 200.0, Some(5.0))
                    .min_steps_between(2)
                    .thumb_labels(["Minimum price", "Maximum price"])
                    .show(ui, Vec2::new(220.0, 24.0), paint_slider);
                if out.committed {
                    log.push(format!("Price: {:.0}-{:.0}", self.price[0], self.price[1]));
                }
                ui.label(format!("${:.0} - ${:.0}", self.price[0], self.price[1]));
            });
            card(ui, "Three thumbs", "", |ui| {
                Slider::new("Stops", &mut self.three).show(ui, Vec2::new(220.0, 24.0), paint_slider);
            });
            card(ui, "Vertical, negative range", "Up raises.", |ui| {
                ui.horizontal(|ui| {
                    if Slider::single("Bass", &mut self.eq)
                        .range(-12.0, 12.0, Some(1.0))
                        .orientation(Orientation::Vertical)
                        .format(|v| format!("{v:+.0} dB"))
                        .show(ui, Vec2::new(24.0, 140.0), paint_slider)
                        .changed
                        .is_some()
                    {
                        log.push(format!("Bass: {:+.0} dB", self.eq));
                    }
                    ui.label(format!("{:+.0} dB", self.eq));
                });
            });
            card(ui, "Fractions, as a percentage", "Step 0.05; value text 50 %.", |ui| {
                Slider::single("Opacity", &mut self.opacity).range(0.0, 1.0, Some(0.05)).format(|v| format!("{:.0}%", v * 100.0)).show(
                    ui,
                    Vec2::new(220.0, 24.0),
                    paint_slider,
                );
                ui.label(format!("{:.0}%", self.opacity * 100.0));
            });
            card(ui, "Disabled", "", |ui| {
                let mut v = 30.0;
                Slider::single("Disabled slider", &mut v).disabled(true).show(ui, Vec2::new(220.0, 24.0), paint_slider);
            });
        });
    }

    fn text_fields(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let Texts { name, mail, short, code, find, about, secret, shown, checked } = &mut self.texts;
        cards(ui, |ui| {
            card(ui, "One line", "Tab selects the text. Enter submits.", |ui| {
                if TextField::new("Name", name).placeholder("Ada Lovelace").show(ui, |ui, p| text_look(ui, p, None, "")).submitted {
                    log.push(format!("Name: {name}"));
                }
            });
            card(ui, "Checked by the app", "Required, and judged on Enter.", |ui| {
                let wrong = if *checked && !mail.contains('@') { "An address has an @." } else { "" };
                let field = TextField::new("Mail", mail).required(true).invalid(!wrong.is_empty()).description(wrong);
                if field.show(ui, |ui, p| text_look(ui, p, None, wrong)).submitted {
                    *checked = true;
                }
            });
            card(ui, "Password", "Enter hides it again. While it is hidden it can't be copied.", |ui| {
                if TextField::new("Password", secret).password(shown).show(ui, |ui, p| text_look(ui, p, Some("reveal"), "")).submitted {
                    log.push(format!("Password: {} characters", secret.chars().count()));
                }
            });
            card(ui, "Search", "Escape or the button empties it.", |ui| {
                if TextField::new("Find", find).search().placeholder("Find").show(ui, |ui, p| text_look(ui, p, Some("clear"), "")).submitted {
                    log.push(format!("Find: {find}"));
                }
            });
            card(ui, "Several lines", "Enter starts a new one; Tab leaves the field.", |ui| {
                TextField::new("About you", about).lines(3).show(ui, |ui, p| text_look(ui, p, None, ""));
            });
            card(ui, "One-time code", "Type or paste 6 digits, such as 123-456.", |ui| {
                let out = ui.horizontal(|ui| CodeField::new("Code", code, 6).show(ui, code_look)).inner;
                if out.completed {
                    log.push(format!("Code: {code}"));
                }
            });
            card(ui, "At most six characters", "", |ui| {
                TextField::new("Short", short).max_length(6).show(ui, |ui, p| text_look(ui, p, None, ""));
            });
            card(ui, "Read-only", "Can be selected and copied.", |ui| {
                TextField::new("Read-only text", &mut "Cannot be changed".to_owned()).read_only(true).show(ui, |ui, p| text_look(ui, p, None, ""));
            });
            card(ui, "Disabled", "", |ui| {
                TextField::new("Disabled text", &mut "Cannot be used".to_owned()).disabled(true).show(ui, |ui, p| text_look(ui, p, None, ""));
            });
        });
    }

    fn drag(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let Drags { tasks, files } = &mut self.drags;
        cards(ui, |ui| {
            card(ui, "Sort a list", "Drag a row, or press Enter on it and go with the arrows.", |ui| {
                let out = Sortable::new("Tasks").show(ui, tasks, String::clone, |ui, task, st| drag_row(ui, task, st));
                if let Some(line) = out.line {
                    ui.painter().hline(line.x_range(), line.center().y, Stroke::new(2.0, ui.visuals().selection.stroke.color));
                }
                if let Some((from, to)) = out.moved {
                    log.push(format!("Row {} is now row {}", from + 1, to + 1));
                }
            });
            card(ui, "Into a folder", "Each folder takes the files of the other one.", |ui| {
                let mut moved = None;
                for (folder, name) in ["Home", "Work"].into_iter().enumerate() {
                    let target = DropTarget::<&'static str>::new(name).accepts(|f| files.contains(&(*f, 1 - folder)));
                    let out = target.show(ui, |ui, st| {
                        let stroke = wireframe::stroke(ui, st.possible, false, st.over || st.focus_visible, false);
                        egui::Frame::new().inner_margin(Margin::same(8)).corner_radius(6.0).stroke(stroke).show(ui, |ui| {
                            ui.set_width(220.0);
                            ui.set_min_height(90.0);
                            ui.label(name);
                            for (file, _) in files.iter().filter(|f| f.1 == folder) {
                                Draggable::new(*file, *file).show(ui, |ui, st| drag_row(ui, file, st));
                            }
                        });
                    });
                    if let Some(file) = out.dropped {
                        moved = Some((*file, folder, name));
                    }
                }
                if let Some((file, folder, name)) = moved {
                    files.retain(|f| f.0 != file);
                    files.push((file, folder));
                    log.push(format!("{file} is in {name}"));
                }
                bisque_ui::drag_preview(ui.ctx(), |ui, file: &&'static str| {
                    theme::popup_frame(ui).inner_margin(Margin::symmetric(10, 4)).show(ui, |ui| ui.label(*file));
                });
            });
        });
    }

    fn colors(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let Colors { picked, channels, paper, note } = &mut self.colors;
        cards(ui, |ui| {
            card(ui, "Picker", "One colour, five parts. Grey keeps its hue.", |ui| {
                if color_picker(ui, picked) {
                    log.push(format!("Colour: {picked}"));
                }
            });
            card(ui, "In a popover", "The button shows the colour and says its name.", |ui| {
                let name = bisque_ui::color_name(&bisque_ui::locale(ui.ctx()), note);
                let open = &mut self.note_open;
                let out = Button::new("Note colour").description(name).show(ui, |ui, st| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(60.0, 24.0), Sense::hover());
                    ui.painter().rect(
                        rect,
                        6.0,
                        bisque_ui::color32(note),
                        wireframe::stroke(ui, st.hovered, st.focused, st.focus_visible, st.disabled),
                        egui::StrokeKind::Inside,
                    );
                });
                if out.pressed.is_some() {
                    *open = !*open;
                }
                Dialog::popover("note color", open).label("Note").trigger(&out.response).show(ui.ctx(), |ui, _| {
                    theme::popup_frame(ui).inner_margin(Margin::same(10)).show(ui, |ui| color_picker(ui, note));
                });
            });
            card(ui, "Wheel", "The hue goes round; the rest is in its hole.", |ui| {
                let out = ColorWheel::new(picked).label("Hue wheel").show(ui, 200.0, |ui, st| {
                    ui.painter().add(st.gradient(120, 1.0 / ui.ctx().pixels_per_point()));
                    color_thumb(ui, st.thumb, &st.color_of_ring(), st.focus_visible);
                });
                let hole = out.state.hole().shrink(8.0);
                ui.scope_builder(egui::UiBuilder::new().max_rect(hole), |ui| {
                    ColorArea::new("In the wheel", picked).channels(Channel::Saturation, Channel::Lightness).show(ui, hole.size(), color_area);
                });
            });
            card(ui, "Red, green and blue", "The same colour in other numbers.", |ui| {
                for channel in [Channel::Red, Channel::Green, Channel::Blue] {
                    color_slider(ui, channel, channels);
                }
                ui.label(channels.hex());
            });
            card(ui, "Swatches", "Arrows move; each has its name.", |ui| {
                let locale = bisque_ui::locale(ui.ctx());
                let colors = PAPERS.map(|p| Color::parse(p).unwrap_or_default());
                let items: Vec<Item<usize>> = colors.iter().enumerate().map(|(i, c)| Item::new(i, bisque_ui::color_name(&locale, c))).collect();
                let out = ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    ToggleGroup::one("Paper", &items, paper).show(ui, |ui, it, st| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                        ui.painter().rect_filled(rect.shrink(3.0), 4.0, bisque_ui::color32(&colors[it.key]));
                        let on = if st.on { Stroke::new(2.0, ui.visuals().strong_text_color()) } else { Stroke::NONE };
                        let ring = if st.control.focus_visible { wireframe::stroke(ui, false, true, true, false) } else { on };
                        ui.painter().rect_stroke(rect, 6.0, ring, egui::StrokeKind::Inside);
                    })
                });
                if out.inner.changed.is_some() {
                    log.push(format!("Paper: {:?}", paper.map(|i| PAPERS[i])));
                }
            });
        });
    }

    fn number_field(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        cards(ui, |ui| {
            for (title, note, label, value, min, max, step, percent, grouping, disabled, read_only) in [
                (
                    "0 to 10",
                    "Up/Down; Page keys; Home/End; type and Enter; hold a button.",
                    "Quantity",
                    &mut self.qty,
                    Some(0.0),
                    Some(10.0),
                    None,
                    false,
                    false,
                    false,
                    false,
                ),
                ("No limits, empty", "Up from empty starts at 0.", "Amount", &mut self.amount, None, None, None, false, false, false, false),
                (
                    "Step 0.25",
                    "Typed values snap to the step on Enter.",
                    "Ratio",
                    &mut self.ratio,
                    Some(0.0),
                    Some(2.0),
                    Some(0.25),
                    false,
                    false,
                    false,
                    false,
                ),
                ("Percent", "Type 15 or 15%.", "Discount", &mut self.discount, Some(0.0), Some(1.0), Some(0.01), true, false, false, false),
                ("Grouping", "Follows the locale's separators.", "Population", &mut self.population, Some(0.0), None, None, false, true, false, false),
                ("Read-only", "Focusable, not changeable.", "Read-only count", &mut Some(7.0), None, None, None, false, false, false, true),
                ("Disabled", "", "Disabled count", &mut Some(3.0), None, None, None, false, false, true, false),
            ] {
                card(ui, title, note, |ui| {
                    let out =
                        NumberField::new(label, value).range(min, max, step).percent(percent).grouping(grouping).disabled(disabled).read_only(read_only).show(
                            ui,
                            |ui, parts| {
                                plain::number_field(ui, parts, ui.available_width().min(160.0));
                            },
                        );
                    if out.changed.is_some() {
                        log.push(format!("{label}: {}", value.map_or("empty".into(), |v| v.to_string())));
                    }
                });
            }
        });
    }

    fn meter(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let now = ui.input(|i| i.time);
        if self.uploading {
            let dt = ui.input(|i| i.stable_dt) as f64;
            let v = self.upload.unwrap_or(0.0) + dt * 20.0;
            if v >= 100.0 {
                self.upload = Some(100.0);
                self.uploading = false;
                log.push("Upload complete".into());
            } else {
                self.upload = Some(v);
            }
            ui.ctx().request_repaint();
        }
        cards(ui, |ui| {
            card(ui, "Meter", "Not focusable; read as name, meter, 62%.", |ui| {
                Meter::new("Disk usage", self.disk).show(ui, Vec2::new(220.0, 10.0), |ui, st| paint_bar(ui, st, false, now));
                Slider::single("Disk usage value", &mut self.disk).show(ui, Vec2::new(220.0, 24.0), paint_slider);
            });
            card(ui, "Custom text", "\"3 of 12 files\".", |ui| {
                Meter::new("Files", 3.0)
                    .range(0.0, 12.0)
                    .format(|v, _| format!("{v} of 12 files"))
                    .show(ui, Vec2::new(220.0, 10.0), |ui, st| paint_bar(ui, st, false, now));
            });
            card(ui, "Progress", "", |ui| {
                ProgressBar::new("Upload", self.upload).show(ui, Vec2::new(220.0, 10.0), |ui, st| paint_bar(ui, st, false, now));
                ui.horizontal(|ui| {
                    if button(ui, "Start", self.uploading).is_some() {
                        self.upload = Some(0.0);
                        self.uploading = true;
                        log.push("Upload started".into());
                    }
                });
            });
            card(ui, "Indeterminate", "No value, no value text.", |ui| {
                ProgressBar::new("Loading", None).show(ui, Vec2::new(220.0, 10.0), |ui, st| paint_bar(ui, st, true, now));
                ui.ctx().request_repaint();
            });
        });
    }

    fn dialogs(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let ctx = ui.ctx().clone();
        cards(ui, |ui| {
            card(ui, "Dialog", "Focus moves in and is trapped; Escape or outside closes; focus returns.", |ui| {
                let t = trigger(ui, "Edit profile");
                if t.1 {
                    self.dialog = true;
                }
                let untitled = self.untitled;
                let name = &mut self.name;
                let out = Dialog::new("edit", &mut self.dialog).trigger(&t.0).show(&ctx, |ui, parts| {
                    theme::popup_frame(ui)
                        .inner_margin(Margin::same(16))
                        .show(ui, |ui| {
                            ui.set_width(300.0);
                            if !untitled {
                                parts.title(ui, "Edit profile", |ui| ui.heading("Edit profile"));
                            }
                            parts.description(ui, "Your name is shown to others.", |ui| ui.label("Your name is shown to others."));
                            let r = ui.text_edit_singleline(name);
                            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Name"));
                            ui.horizontal(|ui| {
                                if button(ui, "Save", false).is_some() {
                                    parts.request_close();
                                    return true;
                                }
                                parts.close(ui, "Cancel", |ui, st| button_face(ui, st, "Cancel"));
                                false
                            })
                            .inner
                        })
                        .inner
                });
                if out.inner == Some(true) {
                    log.push(format!("Saved name {:?}", self.name));
                }
                note_close(log, "Dialog", out.dismissed, out.closed);
                if Checkbox::new(&mut self.untitled, "No title (named by its trigger)")
                    .show(ui, |ui, st| checkbox_look(ui, st.checked, st.focus_visible, st.hovered, st.disabled, "No title (named by its trigger)"))
                    .toggled
                    .is_some()
                {
                    log.push(format!("Untitled dialog: {}", self.untitled));
                }
            });
            card(ui, "Alert dialog", "Focus starts on Cancel; Escape closes, an outside press doesn't.", |ui| {
                let t = trigger(ui, "Delete project");
                if t.1 {
                    self.alert = true;
                }
                let out = Dialog::alert("delete", &mut self.alert).trigger(&t.0).show(&ctx, |ui, parts| {
                    theme::popup_frame(ui)
                        .inner_margin(Margin::same(16))
                        .show(ui, |ui| {
                            ui.set_width(300.0);
                            parts.title(ui, "Delete project?", |ui| ui.heading("Delete project?"));
                            parts.description(ui, "This can't be undone.", |ui| ui.label("This can't be undone."));
                            ui.horizontal(|ui| {
                                let delete = Button::new("Delete").show(ui, |ui, st| danger_face(ui, st, "Delete")).pressed.is_some();
                                if delete {
                                    parts.request_close();
                                }
                                parts.cancel(ui, "Cancel", |ui, st| button_face(ui, st, "Cancel"));
                                delete
                            })
                            .inner
                        })
                        .inner
                });
                if out.inner == Some(true) {
                    log.push("Project deleted".into());
                }
                note_close(log, "Alert dialog", out.dismissed, out.closed);
            });
            card(ui, "Popover", "Click the trigger again to close; Tab past the end closes it.", |ui| {
                // A grid, not a wrapping row: a headless button learns its size only after
                // drawing, too late for egui to wrap it.
                egui::Grid::new("popover-triggers").spacing(Vec2::splat(6.0)).show(ui, |ui| {
                    for (i, (name, placement)) in
                        [("Below", Placement::BOTTOM_START), ("Above", Placement::TOP), ("Right", Placement::RIGHT), ("Left", Placement::LEFT)]
                            .into_iter()
                            .enumerate()
                    {
                        let t = trigger(ui, name);
                        if t.1 {
                            self.popovers[i] = !self.popovers[i];
                        }
                        let out = Dialog::popover(("pop", i), &mut self.popovers[i]).trigger(&t.0).placement(placement, 6.0).modal(self.modal_popover).show(
                            &ctx,
                            |ui, parts| {
                                theme::popup_frame(ui).inner_margin(Margin::same(10)).show(ui, |ui| {
                                    parts.title(ui, format!("Popover {}", name.to_lowercase()), |ui| ui.strong(format!("Popover {}", name.to_lowercase())));
                                    ui.label("Anchored; flips to stay on screen.");
                                    parts.close(ui, "Close", |ui, st| button_face(ui, st, "Close"));
                                });
                            },
                        );
                        note_close(log, name, out.dismissed, out.closed);
                        if i % 2 == 1 {
                            ui.end_row();
                        }
                    }
                });
                if Checkbox::new(&mut self.modal_popover, "Modal")
                    .show(ui, |ui, st| checkbox_look(ui, st.checked, st.focus_visible, st.hovered, st.disabled, "Modal (traps focus)"))
                    .toggled
                    .is_some()
                {
                    log.push(format!("Modal popovers: {}", self.modal_popover));
                }
            });
        });
    }

    fn tooltips(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let ctx = ui.ctx().clone();
        cards(ui, |ui| {
            Self::hover_cards(ui, log);
            card(ui, "In a toolbar", "Hover 600 ms; then the next shows at once. Tab shows it at once; Escape hides it.", |ui| {
                Toolbar::new("Editor").show(ui, |ui| {
                    in_line(ui, |ui| {
                        for (name, tip) in [("B", "Bold (Ctrl+B)"), ("I", "Italic (Ctrl+I)"), ("U", "Underline (Ctrl+U)"), ("Link", "Insert link")] {
                            let label = tip.split(" (").next().unwrap_or(tip);
                            let r = Button::new(label).show(ui, |ui, st| button_face(ui, st, name)).response;
                            Tooltip::new(tip).show(&ctx, &r, |ui, _| tip_look(ui, tip));
                        }
                    });
                });
            });
            card(ui, "Placements", "Flips at the window's edge.", |ui| {
                egui::Grid::new("tooltip-placements").spacing(Vec2::splat(6.0)).show(ui, |ui| {
                    for (i, (name, placement)) in
                        [("Top", Placement::TOP), ("Bottom", Placement::BOTTOM), ("Left", Placement::LEFT), ("Right", Placement::RIGHT)].into_iter().enumerate()
                    {
                        let r = Button::new(name).show(ui, |ui, st| button_face(ui, st, name)).response;
                        let tip = format!("Placed {}", name.to_lowercase());
                        Tooltip::new(tip.as_str()).placement(placement, 6.0).show(&ctx, &r, |ui, _| tip_look(ui, &tip));
                        if i % 2 == 1 {
                            ui.end_row();
                        }
                    }
                });
            });
            card(ui, "Hoverable", "Move onto the tooltip: it stays (WCAG 1.4.13).", |ui| {
                let r = Button::new("Shipping info").show(ui, |ui, st| button_face(ui, st, "Shipping info")).response;
                Tooltip::new("Free shipping on orders over $50. Returns within 30 days.").show(&ctx, &r, |ui, _| {
                    theme::popup_frame(ui).show(ui, |ui| {
                        ui.set_max_width(220.0);
                        ui.label("Free shipping on orders over $50. Returns within 30 days.");
                    });
                });
            });
        });
    }

    fn hover_cards(ui: &mut Ui, log: &mut Vec<String>) {
        let ctx = ui.ctx().clone();
        card(ui, "Hover card", "Rest on a name, or Tab to it; Tab again goes into the card. Escape closes it.", |ui| {
            ui.horizontal(|ui| {
                for (name, about) in [("Ada Lovelace", "Wrote the first program."), ("Grace Hopper", "Wrote the first compiler.")] {
                    let r = Button::new(name).show(ui, |ui, st| button_face(ui, st, name)).response;
                    let out = HoverCard::new(format!("About {name}")).show(&ctx, &r, |ui, _| {
                        theme::popup_frame(ui).inner_margin(Margin::same(10)).show(ui, |ui| {
                            ui.set_max_width(220.0);
                            ui.strong(name);
                            ui.label(about);
                            Button::new("Follow").show(ui, |ui, st| button_face(ui, st, "Follow")).pressed.is_some()
                        })
                    });
                    if out.inner.is_some_and(|i| i.inner) {
                        log.push(format!("Followed {name}"));
                    }
                }
            });
        });
    }

    fn toasts_page(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let ctx = ui.ctx().clone();
        cards(ui, |ui| {
            card(ui, "Toasts", "At most 3 show; the rest wait. Hover or focus pauses them. F6 moves to them and back; Escape closes the focused one.", |ui| {
                ui.vertical(|ui| {
                    let mut add = |text: String, opts: ToastOptions, action: bool, log: &mut Vec<String>| {
                        let key = self.toasts.add(&ctx, text.clone(), action, opts);
                        log.push(format!("Toast {key}: {text}"));
                    };
                    if button(ui, "Saved (5 s)", false).is_some() {
                        self.toast_count += 1;
                        add(format!("File saved ({})", self.toast_count), ToastOptions::default(), false, log);
                    }
                    if button(ui, "Error (urgent)", false).is_some() {
                        add("Upload failed: no connection".into(), ToastOptions { priority: Priority::High, ..ToastOptions::default() }, false, log);
                    }
                    if button(ui, "With Undo (stays)", false).is_some() {
                        add("Message archived".into(), ToastOptions { timeout: None, ..ToastOptions::default() }, true, log);
                    }
                    if button(ui, "Five at once", false).is_some() {
                        for i in 1..=5 {
                            add(format!("Batch toast {i}"), ToastOptions::default(), false, log);
                        }
                    }
                });
                ui.label(
                    RichText::new(format!(
                        "{} toasts, {} shown{}",
                        self.toasts.keys().len(),
                        self.toasts.visible().len(),
                        if self.toasts.is_paused() { ", paused" } else { "" }
                    ))
                    .weak(),
                );
            });
        });
    }

    fn menus(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        theme::card_frame(ui).show(ui, |ui| {
            ui.label(theme::strong("Menubar").size(theme::px(ui.ctx(), 15.0)));
            ui.label(
                RichText::new(
                    "One Tab stop. Left/Right move along it; Down, Enter or Space opens a menu. With one open, Left/Right (or the pointer) switch menus.",
                )
                .weak()
                .small(),
            );
            ui.add_space(10.0);
            let mut pick = |ui: &mut Ui, m: &mut bisque_ui::MenuParts, path: &str, label: &str, keys: Option<&str>| {
                if m.item(ui, label, false, |ui, st| menu_item_look(ui, st, label, keys)).chosen.is_some() {
                    log.push(format!("{path} > {label}"));
                }
            };
            let wrap = &mut self.word_wrap;
            let mut wrap_changed = false;
            Menubar::new("Application").show(ui, |ui, bar| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    room_for(ui, "File", 16.0);
                    bar.menu(
                        ui,
                        "File",
                        false,
                        |ui, st| bar_item_look(ui, st, "File"),
                        |ui, m| {
                            menu_frame(ui, |ui| {
                                pick(ui, m, "File", "New", Some("Ctrl+N"));
                                pick(ui, m, "File", "Open...", Some("Ctrl+O"));
                                m.submenu(
                                    ui,
                                    "Open recent",
                                    false,
                                    |ui, st| menu_item_look(ui, st, "Open recent", None),
                                    |ui, m| {
                                        menu_frame(ui, |ui| {
                                            for f in ["notes.md", "budget.csv", "talk.pdf"] {
                                                pick(ui, m, "File > Open recent", f, None);
                                            }
                                        });
                                    },
                                );
                                m.separator(ui, |ui| {
                                    ui.separator();
                                });
                                pick(ui, m, "File", "Save", Some("Ctrl+S"));
                                pick(ui, m, "File", "Quit", Some("Ctrl+Q"));
                            });
                        },
                    );
                    room_for(ui, "Edit", 16.0);
                    bar.menu(
                        ui,
                        "Edit",
                        false,
                        |ui, st| bar_item_look(ui, st, "Edit"),
                        |ui, m| {
                            menu_frame(ui, |ui| {
                                for (l, k) in [("Undo", "Ctrl+Z"), ("Redo", "Ctrl+Y"), ("Cut", "Ctrl+X"), ("Copy", "Ctrl+C"), ("Paste", "Ctrl+V")] {
                                    pick(ui, m, "Edit", l, Some(k));
                                }
                            });
                        },
                    );
                    room_for(ui, "View", 16.0);
                    bar.menu(
                        ui,
                        "View",
                        false,
                        |ui, st| bar_item_look(ui, st, "View"),
                        |ui, m| {
                            menu_frame(ui, |ui| {
                                if m.checkbox(ui, wrap, "Word wrap", false, |ui, st| menu_item_look(ui, st, "Word wrap", None)).chosen.is_some() {
                                    wrap_changed = true;
                                }
                                pick(ui, m, "View", "Zoom in", Some("Ctrl++"));
                                pick(ui, m, "View", "Zoom out", Some("Ctrl+-"));
                            });
                        },
                    );
                    room_for(ui, "Window", 16.0);
                    bar.menu(ui, "Window", true, |ui, st| bar_item_look(ui, st, "Window"), |_, _| ());
                    room_for(ui, "Help", 16.0);
                    bar.menu(
                        ui,
                        "Help",
                        false,
                        |ui, st| bar_item_look(ui, st, "Help"),
                        |ui, m| {
                            menu_frame(ui, |ui| {
                                pick(ui, m, "Help", "Keyboard shortcuts", None);
                                pick(ui, m, "Help", "About Bisque", None);
                            });
                        },
                    );
                });
            });
            if wrap_changed {
                log.push(format!("Word wrap: {}", on_off(*wrap)));
            }
        });
        ui.add_space(16.0);
        cards(ui, |ui| {
            card(ui, "Menu button", "Enter, Space or Down opens on the first item, Up on the last; a click opens with none. Arrows, Home/End, letters. Press, drag to an item and let go to choose in one move.", |ui| {
                let out = MenuButton::new("Edit").show(
                    ui,
                    |ui, st| menu_trigger_look(ui, st, "Edit"),
                    |ui, m| {
                        menu_frame(ui, |ui| {
                            for (label, disabled) in [("Undo", false), ("Redo", true)] {
                                if m.item(ui, label, disabled, |ui, st| menu_item_look(ui, st, label, None)).chosen.is_some() {
                                    log.push(format!("Edit > {label}"));
                                }
                            }
                            m.separator(ui, |ui| {
                                ui.separator();
                            });
                            for (label, keys) in [("Cut", "Ctrl+X"), ("Copy", "Ctrl+C"), ("Paste", "Ctrl+V"), ("Delete", "Del")] {
                                if m.item(ui, label, false, |ui, st| menu_item_look(ui, st, label, Some(keys))).chosen.is_some() {
                                    log.push(format!("Edit > {label}"));
                                }
                            }
                        });
                    },
                );
                if let Some(r) = out.dismissed {
                    log.push(format!("Edit menu dismissed: {r:?}"));
                }
            });
            card(ui, "Checkbox and radio items", "Space changes one and keeps the menu open; Enter or a click changes it and closes.", |ui| {
                MenuButton::new("View").show(
                    ui,
                    |ui, st| menu_trigger_look(ui, st, "View"),
                    |ui, m| {
                        menu_frame(ui, |ui| {
                            for (value, label) in [(&mut self.word_wrap, "Word wrap"), (&mut self.line_numbers, "Line numbers")] {
                                if m.checkbox(ui, value, label, false, |ui, st| menu_item_look(ui, st, label, None)).chosen.is_some() {
                                    log.push(format!("{label}: {}", if *value { "on" } else { "off" }));
                                }
                            }
                            m.separator(ui, |ui| {
                                ui.separator();
                            });
                            m.group(ui, "Zoom", |ui, m| {
                                // In line with the words of the items.
                                ui.horizontal(|ui| {
                                    ui.add_space(8.0);
                                    ui.label(RichText::new("Zoom").weak().small());
                                });
                                for (key, label) in [("75", "75%"), ("100", "100%"), ("150", "150%")] {
                                    if m.radio(ui, &mut self.zoom, key, label, false, |ui, st| menu_item_look(ui, st, label, None)).chosen.is_some() {
                                        log.push(format!("Zoom: {label}"));
                                    }
                                }
                            });
                        });
                    },
                );
                ui.label(
                    RichText::new(format!("Word wrap {}, line numbers {}, zoom {}%", on_off(self.word_wrap), on_off(self.line_numbers), self.zoom)).weak(),
                );
            });
            card(ui, "Keeps open, no wrap, above", "Choosing doesn't close it; Down stops at the end.", |ui| {
                MenuButton::new("Sort").keep_open(true).wrap(false).placement(Placement::TOP_START, 4.0).show(
                    ui,
                    |ui, st| menu_trigger_look(ui, st, "Sort"),
                    |ui, m| {
                        menu_frame(ui, |ui| {
                            for (key, label) in [("name", "Name"), ("date", "Date modified"), ("size", "Size"), ("kind", "Kind")] {
                                if m.radio(ui, &mut self.sort, key, label, false, |ui, st| menu_item_look(ui, st, label, None)).chosen.is_some() {
                                    log.push(format!("Sort by {label}"));
                                }
                            }
                        });
                    },
                );
                ui.label(RichText::new(format!("Sorted by {}", self.sort)).weak());
            });
            card(
                ui,
                "Opens by hovering, vertical bar",
                "Resting on Quick opens it and leaving closes it; a click soon after keeps it open. In the bar Up and Down move, Right opens and Left closes.",
                |ui| {
                    MenuButton::new("Quick").open_on_hover(HoverConfig::SUBMENU).show(
                        ui,
                        |ui, st| menu_trigger_look(ui, st, "Quick"),
                        |ui, m| {
                            menu_frame(ui, |ui| {
                                for label in ["Pin", "Mute"] {
                                    if m.item(ui, label, false, |ui, st| menu_item_look(ui, st, label, None)).chosen.is_some() {
                                        log.push(format!("Quick > {label}"));
                                    }
                                }
                            });
                        },
                    );
                    Menubar::new("Side").vertical().show(ui, |ui, bar| {
                        for (name, items) in [("Library", ["Songs", "Albums"]), ("Playlists", ["New playlist", "Import"])] {
                            bar.menu(
                                ui,
                                name,
                                false,
                                |ui, st| menu_trigger_look(ui, st, name),
                                |ui, m| {
                                    menu_frame(ui, |ui| {
                                        for label in items {
                                            if m.item(ui, label, false, |ui, st| menu_item_look(ui, st, label, None)).chosen.is_some() {
                                                log.push(format!("{name} > {label}"));
                                            }
                                        }
                                    });
                                },
                            );
                        }
                    });
                },
            );
            card(
                ui,
                "With a search field",
                "Type to filter; Up and Down move while the field keeps the focus, Enter chooses. Right at the end of the text opens Move to, Left at the start closes it.",
                |ui| {
                    MenuButton::new("Find an action").show(
                        ui,
                        |ui, st| menu_trigger_look(ui, st, "Find an action"),
                        |ui, m| {
                            menu_frame(ui, |ui| {
                                // A field takes all the room there is.
                                ui.set_max_width(186.0);
                                m.search(
                                    ui,
                                    |ui, field| ui.add(field.hint_text("Search")),
                                    |ui, m| {
                                        for label in ["Rename", "Duplicate", "Archive", "Share", "Delete"] {
                                            if m.matches(label) && m.item(ui, label, false, |ui, st| menu_item_look(ui, st, label, None)).chosen.is_some() {
                                                log.push(format!("Find > {label}"));
                                            }
                                        }
                                        if m.matches("Move to") {
                                            m.submenu(
                                                ui,
                                                "Move to",
                                                false,
                                                |ui, st| menu_item_look(ui, st, "Move to", None),
                                                |ui, m| {
                                                    menu_frame(ui, |ui| {
                                                        m.search(
                                                            ui,
                                                            |ui, field| ui.add(field.hint_text("Folder")),
                                                            |ui, m| {
                                                                for label in ["Documents", "Pictures", "Projects"] {
                                                                    if m.matches(label)
                                                                        && m.item(ui, label, false, |ui, st| menu_item_look(ui, st, label, None)).chosen.is_some()
                                                                    {
                                                                        log.push(format!("Move to > {label}"));
                                                                    }
                                                                }
                                                            },
                                                        )
                                                    })
                                                },
                                            );
                                        }
                                    },
                                )
                            });
                        },
                    );
                },
            );
            card(
                ui,
                "Longer than the window",
                "It is as high as the room beside its button and scrolls; the keys, typing and the wheel reach every item.",
                |ui| {
                    MenuButton::new("Time zone").show(
                        ui,
                        |ui, st| menu_trigger_look(ui, st, "Time zone"),
                        |ui, m| {
                            menu_frame(ui, |ui| {
                                for hour in -12..=14 {
                                    for half in ["00", "30"] {
                                        let label = format!("UTC{hour:+03}:{half}");
                                        if m.item(ui, label.as_str(), false, |ui, st| menu_item_look(ui, st, &label, None)).chosen.is_some() {
                                            log.push(format!("Time zone {label}"));
                                        }
                                    }
                                }
                            });
                        },
                    );
                },
            );
            card(ui, "Submenus", "Right, Enter or Space opens one on its first item; Left or Escape goes back. Resting on it opens it; head for it diagonally and the items you cross stay put.", |ui| {
                MenuButton::new("Insert").show(
                    ui,
                    |ui, st| menu_trigger_look(ui, st, "Insert"),
                    |ui, m| {
                        menu_frame(ui, |ui| {
                            let mut pick = |ui: &mut Ui, m: &mut bisque_ui::MenuParts, path: &str, label: &str| {
                                if m.item(ui, label, false, |ui, st| menu_item_look(ui, st, label, None)).chosen.is_some() {
                                    log.push(format!("Insert > {path}{label}"));
                                }
                            };
                            pick(ui, m, "", "Image");
                            m.submenu(ui, "Shape", false, |ui, st| menu_item_look(ui, st, "Shape", None), |ui, m| {
                                menu_frame(ui, |ui| {
                                    pick(ui, m, "Shape > ", "Rectangle");
                                    pick(ui, m, "Shape > ", "Ellipse");
                                    m.submenu(ui, "Arrow", false, |ui, st| menu_item_look(ui, st, "Arrow", None), |ui, m| {
                                        menu_frame(ui, |ui| {
                                            pick(ui, m, "Shape > Arrow > ", "Straight");
                                            pick(ui, m, "Shape > Arrow > ", "Curved");
                                            pick(ui, m, "Shape > Arrow > ", "Elbow");
                                        });
                                    });
                                });
                            });
                            m.submenu(ui, "Table", false, |ui, st| menu_item_look(ui, st, "Table", None), |ui, m| {
                                menu_frame(ui, |ui| {
                                    for size in ["2 x 2", "3 x 3", "4 x 4"] {
                                        pick(ui, m, "Table > ", size);
                                    }
                                });
                            });
                            pick(ui, m, "", "Link");
                        });
                    },
                );
            });
            card(ui, "Context menu", "Right-click or long-press the area (it opens at the pointer), or focus it and press Shift+F10 or the Menu key.", |ui| {
                let area = Button::new("Canvas").show(ui, |ui, st| {
                    let v = ui.visuals().clone();
                    let stroke = if st.focus_visible {
                        wireframe::stroke(ui, false, true, true, false)
                    } else {
                        Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color)
                    };
                    bordered(egui::Frame::new().corner_radius(8).fill(v.faint_bg_color).inner_margin(Margin::symmetric(12, 28)), stroke, 1).show(ui, |ui| {
                        ui.set_width(ui.available_width().min(230.0));
                        ui.vertical_centered(|ui| ui.label(RichText::new("Right-click here").weak()));
                    });
                });
                let snap = &mut self.snap_to_grid;
                let out = ContextMenu::new("Canvas actions").show(&area.response, |ui, m| {
                    menu_frame(ui, |ui| {
                        for (label, keys) in [("Cut", "Ctrl+X"), ("Copy", "Ctrl+C"), ("Paste", "Ctrl+V")] {
                            if m.item(ui, label, false, |ui, st| menu_item_look(ui, st, label, Some(keys))).chosen.is_some() {
                                log.push(format!("Canvas > {label}"));
                            }
                        }
                        m.separator(ui, |ui| {
                            ui.separator();
                        });
                        m.submenu(
                            ui,
                            "Arrange",
                            false,
                            |ui, st| menu_item_look(ui, st, "Arrange", None),
                            |ui, m| {
                                menu_frame(ui, |ui| {
                                    for label in ["Bring to front", "Bring forward", "Send backward", "Send to back"] {
                                        if m.item(ui, label, false, |ui, st| menu_item_look(ui, st, label, None)).chosen.is_some() {
                                            log.push(format!("Canvas > Arrange > {label}"));
                                        }
                                    }
                                });
                            },
                        );
                        if m.checkbox(ui, snap, "Snap to grid", false, |ui, st| menu_item_look(ui, st, "Snap to grid", None)).chosen.is_some() {
                            log.push(format!("Snap to grid: {}", on_off(*snap)));
                        }
                    });
                });
                if let Some(r) = out.dismissed {
                    log.push(format!("Canvas menu dismissed: {r:?}"));
                }
            });
            card(ui, "Disabled", "", |ui| {
                MenuButton::new("Share").disabled(true).show(ui, |ui, st| menu_trigger_look(ui, st, "Share"), |_, _| ());
            });
        });
    }

    fn scroll_areas(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let lines = |ui: &mut Ui, from: std::ops::Range<usize>| {
            for i in from {
                ui.label(format!("{}. The quick brown fox jumps over the lazy dog.", i + 1));
            }
        };
        cards(ui, |ui| {
            card(ui, "The bar has its own place", "ShowBars::Auto. Tab to it, then arrows, Page Up/Down, Space, Home and End scroll.", |ui| {
                let out = ScrollArea::vertical("Terms").max_height(180.0).show(ui, plain::scroll_bar, |ui| lines(ui, 0..20));
                focus_ring(ui, out.response.rect, out.focus_visible);
                ui.label(RichText::new(if out.hidden.bottom > 1.0 { "More below" } else { "You reached the end" }).weak().small());
            });
            card(ui, "Bars while pointed at", "ShowBars::Hover. They lie over the content and go away again. Drag the thumb or press the track.", |ui| {
                let out = ScrollArea::both("Map").bars(ShowBars::Hover).max_height(180.0).show(ui, plain::scroll_bar, |ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(700.0, 500.0), Sense::hover());
                    let v = ui.visuals();
                    for x in 0..14 {
                        for y in 0..10 {
                            let cell = egui::Rect::from_min_size(rect.min + Vec2::new(x as f32, y as f32) * 50.0, Vec2::splat(50.0));
                            ui.painter().rect_filled(cell, 0.0, if (x + y) % 2 == 0 { v.faint_bg_color } else { v.extreme_bg_color });
                            ui.painter().text(
                                cell.center(),
                                egui::Align2::CENTER_CENTER,
                                format!("{x},{y}"),
                                egui::FontId::proportional(11.0),
                                v.weak_text_color(),
                            );
                        }
                    }
                });
                focus_ring(ui, out.response.rect, out.focus_visible);
            });
            card(ui, "Bars while scrolling", "ShowBars::Scroll. Tab through the buttons: each one scrolls into view.", |ui| {
                let out = ScrollArea::vertical("Actions list").bars(ShowBars::Scroll).max_height(180.0).show(ui, plain::scroll_bar, |ui| {
                    for i in 1..=15 {
                        let name = format!("Action {i}");
                        if Button::new(&name).show(ui, |ui, st| button_face(ui, st, &name)).pressed.is_some() {
                            log.push(name);
                        }
                    }
                });
                focus_ring(ui, out.response.rect, out.focus_visible);
            });
            card(ui, "Ten thousand lines", "Only the lines in view are laid out.", |ui| {
                let height = ui.text_style_height(&egui::TextStyle::Body);
                let area = ScrollArea::vertical("Log lines").max_height(180.0).line(height);
                let out = area.show_rows(ui, height, 10_000, plain::scroll_bar, lines);
                focus_ring(ui, out.response.rect, out.focus_visible);
            });
        });
    }

    fn list_box(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let Lists { fruits, food, files, rows, fruit, basket, chosen_files, row, .. } = &mut self.lists;
        let name = |items: &Collection<u32>, k: &u32| items.item(k).map(|i| i.label.clone()).unwrap_or_default();
        let count = |items: &Collection<u32>, s: &Selection<u32>| s.keys_in_order(items, &bisque_ui::core::SelectionConfig::MULTIPLE).count();
        cards(ui, |ui| {
            card(ui, "One choice", "Arrows move; Space or Enter selects; type to find. Kiwi is disabled.", |ui| {
                rows_touch(ui);
                if ListBox::single("Fruit", fruits, fruit).show(ui, option_row).changed.is_some() {
                    log.push(format!("Fruit: {}", fruit.as_ref().map_or("none".to_owned(), |k| name(fruits, k))));
                }
            });
            card(ui, "Several, in sections", "Space toggles; Shift extends; Ctrl+A selects all; Escape clears.", |ui| {
                rows_touch(ui);
                if ListBox::multiple("Shopping", food, basket).heading(section_heading).show(ui, option_row).changed.is_some() {
                    log.push(format!("Shopping: {} selected", count(food, basket)));
                }
            });
            card(ui, "Like a file manager", "The selection follows focus; Ctrl and Shift keep more. Enter or a double click opens.", |ui| {
                rows_touch(ui);
                let out = ListBox::multiple("Files", files, chosen_files).follow_focus(true).actions(true).show(ui, option_row);
                if out.changed.is_some() {
                    log.push(format!("Files: {} selected", count(files, chosen_files)));
                }
                if let Some((k, _)) = out.action {
                    log.push(format!("Opened {}", name(files, &k)));
                }
            });
            card(ui, "Ten thousand rows", "Only the rows in view are laid out.", |ui| {
                rows_touch(ui);
                if ListBox::single("Rows", rows, row).show_rows(ui, 28.0, 196.0, option_row).changed.is_some() {
                    log.push(format!("Rows: {}", row.as_ref().map_or("none".to_owned(), |k| name(rows, k))));
                }
            });
            card(ui, "Disabled", "", |ui| {
                rows_touch(ui);
                ListBox::single("Locked list", fruits, &mut Some(1)).disabled(true).show(ui, option_row);
            });
        });
    }

    fn trees(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let Forest { files, open, file, marked, open_marked, open_contents, big, open_big, entry } = &mut self.forest;
        let name = |data: &TreeData<u32>, k: &u32| data.items().item(k).map(|i| i.label.clone()).unwrap_or_default();
        let toggled = |log: &mut Vec<String>, data: &TreeData<u32>, all: &[(u32, bool)]| {
            for (k, open) in all {
                log.push(format!("{} {}", if *open { "Opened" } else { "Closed" }, name(data, k)));
            }
        };
        cards(ui, |ui| {
            card(ui, "One choice", "Right opens and goes in, Left closes and goes out, * opens all beside it. secrets.env is disabled.", |ui| {
                rows_touch(ui);
                let out = Tree::single("Documents", files, open, file).show(ui, tree_row);
                toggled(log, files, &out.toggled);
                if out.changed.is_some() {
                    log.push(format!("Document: {}", file.as_ref().map_or("none".to_owned(), |k| name(files, k))));
                }
            });
            card(ui, "Like a file manager", "The selection follows focus; Ctrl and Shift keep more. Enter or a double click runs the action.", |ui| {
                rows_touch(ui);
                let out = Tree::multiple("Folders", files, open_marked, marked).follow_focus(true).actions(true).show(ui, tree_row);
                toggled(log, files, &out.toggled);
                if out.changed.is_some() {
                    let count = marked.keys_in_order(files.items(), &bisque_ui::core::SelectionConfig::MULTIPLE).count();
                    log.push(format!("Folders: {count} selected"));
                }
                if let Some((k, _)) = out.action {
                    log.push(format!("Ran {}", name(files, &k)));
                }
            });
            card(ui, "Navigation", "No selection: a press opens a folder and follows anything else.", |ui| {
                rows_touch(ui);
                let out = Tree::action("Contents", files, open_contents).show(ui, tree_row);
                toggled(log, files, &out.toggled);
                if let Some((k, _)) = out.action {
                    log.push(format!("Went to {}", name(files, &k)));
                }
            });
            card(ui, "Ten thousand nodes", "Only the rows in view are laid out.", |ui| {
                rows_touch(ui);
                let out = Tree::single("Big tree", big, open_big, entry).show_rows(ui, 28.0, 196.0, tree_row);
                if out.changed.is_some() {
                    log.push(format!("Big tree: {}", entry.as_ref().map_or("none".to_owned(), |k| name(big, k))));
                }
            });
        });
    }

    fn calendars(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let Dates { today, meeting, departure, delivery, stay, .. } = &mut self.dates;
        let today = *today;
        cards(ui, |ui| {
            card(ui, "One month", "Arrows move by day and week, Page Up and Page Down by month, with Shift by year.", |ui| {
                let day = day_size(ui, 7.0);
                let out = Calendar::new("Meeting", meeting, today).day_size(day).show(ui, |ui, cal| {
                    calendar_bar(ui, cal, 7.0 * day.x);
                    cal.month(ui, 0, calendar_heading, calendar_day);
                    ui.add_space(6.0);
                    if button(ui, "Today", false).is_some() {
                        cal.go_to(today);
                    }
                });
                if out.changed.is_some() {
                    log.push(format!("Meeting: {}", meeting.map_or(String::new(), |d| d.to_string())));
                }
            });
            card(ui, "Limits and week numbers", "Not in the past, nor more than 90 days ahead. Weekends can be gone to, but not chosen.", |ui| {
                let day = day_size(ui, 8.0);
                let calendar = Calendar::new("Delivery", delivery, today).min(today).max(today.plus_days(90)).week_numbers(true).day_size(day);
                let weekend = |d: Date| matches!(d.weekday(), Weekday::Saturday | Weekday::Sunday);
                let out = calendar.unavailable(weekend).outside_days(false).show(ui, |ui, cal| {
                    calendar_bar(ui, cal, 8.0 * day.x);
                    cal.month(ui, 0, calendar_heading, calendar_day);
                });
                if out.changed.is_some() {
                    log.push(format!("Delivery: {}", delivery.map_or(String::new(), |d| d.to_string())));
                }
            });
            card_of(ui, 2.0 * CARD_WIDTH, "Two months", "One Tab stop: the arrows go from one month to the other.", |ui| {
                let out = Calendar::new("Departure", departure, today).months(2).page(1).day_size(day_size(ui, 7.0)).show(ui, |ui, cal| {
                    calendar_bar(ui, cal, ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 24.0;
                        for month in 0..2 {
                            cal.month(ui, month, calendar_heading, calendar_day);
                        }
                    });
                });
                if out.changed.is_some() {
                    log.push(format!("Departure: {}", departure.map_or(String::new(), |d| d.to_string())));
                }
            });
            card_of(ui, 2.0 * CARD_WIDTH, "A range", "Two clicks, or a drag; the ends can be dragged. At most 14 nights, and one day is booked.", |ui| {
                let nights = |from: Date, to: Date| (1..=14).contains(&from.number().abs_diff(to.number()));
                let calendar = Calendar::range("Stay", stay, today).months(2).page(1).unavailable(|d| d == today.plus_days(20)).can_end(nights);
                let out = calendar.day_size(day_size(ui, 7.0)).show(ui, |ui, cal| {
                    calendar_bar(ui, cal, ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 24.0;
                        for month in 0..2 {
                            cal.month(ui, month, calendar_heading, calendar_day);
                        }
                    });
                });
                if out.changed.is_some() {
                    log.push(format!("Stay: {}", stay.map_or(String::new(), |r| r.to_string())));
                }
            });
        });
    }

    fn date_fields(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let Dates { today, born, pickup, due, trip, visit, tour, .. } = &mut self.dates;
        let today = *today;
        let mut said = |label: &str, date: Option<String>| log.push(format!("{label}: {}", date.as_deref().unwrap_or("empty")));
        cards(ui, |ui| {
            card(ui, "Birth date", "Type 4 5 1990, or paste a date. Up and Down step, Backspace goes back.", |ui| {
                if DateField::new("Birth date", born, today).max(today).show(ui, date_look).committed {
                    said("Birth date", born.map(|d| d.to_string()));
                }
            });
            card(ui, "Limits", "From today and up to 90 days ahead, not on Sundays. It is judged when it is typed.", |ui| {
                let field = DateField::new("Pick-up", pickup, today).min(today).max(today.plus_days(90)).required(true);
                if field.unavailable(|d| d.weekday() == Weekday::Sunday).show(ui, date_look).committed {
                    said("Pick-up", pickup.map(|d| d.to_string()));
                }
            });
            card(ui, "With a calendar", "The button opens it, and Alt+Down in the field.", |ui| {
                if DatePicker::new("Trip", trip, today).show(ui, picker_look, picker_month).committed {
                    said("Trip", trip.map(|d| d.to_string()));
                }
            });
            card(ui, "A calendar with limits", "From today and up to 90 days ahead, not on Sundays.", |ui| {
                let picker = DatePicker::new("Visit", visit, today).min(today).max(today.plus_days(90)).unavailable(|d| d.weekday() == Weekday::Sunday);
                if picker.calendar(|c| c.week_numbers(true)).show(ui, picker_look, |ui, cal| picker_days(ui, cal, 8.0)).committed {
                    said("Visit", visit.map(|d| d.to_string()));
                }
            });
            card(ui, "Two dates", "Typing and the arrow keys go on from one to the other. In the calendar choose the first and the last day.", |ui| {
                let picker = DateRangePicker::new("Tour", tour, today).min(today).calendar(|c| c.can_end(|a, b| a != b));
                if picker.show(ui, range_look, picker_month).committed {
                    said("Tour", tour.map(|t| t.to_string()));
                }
            });
            card(ui, "The app's own order", "The year first, whatever the language.", |ui| {
                let field = DateField::new("Due", due, today);
                let field = if let Some(pattern) = DatePattern::new("y-MM-dd") { field.pattern(pattern) } else { field };
                if field.show(ui, date_look).committed {
                    said("Due", due.map(|d| d.to_string()));
                }
            });
            card(ui, "Read-only", "Focusable and can be copied.", |ui| {
                drop(DateField::new("Opened", &mut Some(today), today).read_only(true).show(ui, date_look))
            });
            card(ui, "Disabled", "", |ui| drop(DateField::new("Closed", &mut Some(today), today).disabled(true).show(ui, date_look)));
        });
    }

    fn grids(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let Tables { data, files, columns, sort, file, marked, order_columns, big, big_columns, big_widths, entry } = &mut self.tables;
        let name = |rows: &Collection<u32>, k: Option<&u32>| k.and_then(|k| rows.item(k)).map_or("none".to_owned(), |i| i.label.clone());
        cards(ui, |ui| {
            let mut sorted = false;
            let of = |c: &GridCell<'_, u32>| {
                let d = data[c.row.key as usize];
                [d.0.to_owned(), d.1.to_owned(), format!("{} KB", d.2)][c.column].clone()
            };
            card(ui, "Sorting", "Arrows move by cell; Up from the first row goes to the header. Enter, Space or a click there sorts.", |ui| {
                let out = Grid::single("Files", columns, files, file).sort(sort).show(ui, header_cell, |ui, c| grid_cell(ui, c, of(c)));
                sorted |= out.sorted;
                if out.changed.is_some() {
                    log.push(format!("File: {}", name(files, file.as_ref())));
                }
            });
            card(ui, "Like a file manager", "The selection follows focus; Ctrl and Shift keep more. Enter or a double click runs the action.", |ui| {
                let grid = Grid::multiple("Folder", columns, files, marked).sort(sort).follow_focus(true).actions(true);
                let out = grid.show(ui, header_cell, |ui, c| grid_cell(ui, c, of(c)));
                sorted |= out.sorted;
                if out.changed.is_some() {
                    let count = marked.keys_in_order(files, &bisque_ui::core::SelectionConfig::MULTIPLE).count();
                    log.push(format!("Folder: {count} selected"));
                }
                if let Some((k, _)) = out.action {
                    log.push(format!("Opened {}", name(files, Some(&k))));
                }
            });
            card(ui, "Editing", "Enter or F2 edits a number or goes to a row's button; F2 and Tab keep it, Escape doesn't.", |ui| {
                Grid::action("Print", order_columns, files).show(ui, header_cell, |ui, c| {
                    let d = &mut data[c.row.key as usize];
                    let column = c.column;
                    match column {
                        0 => grid_cell(ui, c, d.0.to_owned()),
                        1 if c.edit() => {
                            cell_face(ui, c);
                            let field = NumberField::new(format!("Copies of {}", d.0), &mut d.3).range(Some(0.0), Some(99.0), None);
                            if field.show(ui, |ui, f| drop(f.input(ui, 48.0))).changed.is_some() {
                                log.push(format!("{} copies of {}", d.3.unwrap_or(0.0), d.0));
                            }
                        }
                        1 => grid_cell(ui, c, d.3.map_or("-".to_owned(), |n| n.to_string())),
                        _ => {
                            cell_face(ui, c);
                            c.name("Tools");
                            let print = Button::new(format!("Print {}", d.0)).show(ui, |ui, b| {
                                let r = ui.label("Print");
                                focus_ring(ui, r.rect, b.focus_visible);
                            });
                            if print.pressed.is_some() {
                                log.push(format!("Printed {}", d.0));
                            }
                        }
                    }
                });
            });
            card(ui, "Ten thousand rows", "Drag the end of a header to resize its column, or press it twice to fit it; F2 on a header does it by keys. Only the rows in view are laid out.", |ui| {
                let grid = Grid::single("Big grid", big_columns, big, entry).widths(big_widths).max_height(196.0);
                let out = grid.show(ui, header_cell, |ui, c| {
                    let text = if c.column == 0 { c.row.label.clone() } else { (c.row.key as usize * c.column).to_string() };
                    grid_cell(ui, c, text);
                });
                if out.changed.is_some() {
                    log.push(format!("Big grid: {}", name(big, entry.as_ref())));
                }
                if out.resized {
                    log.push("Big grid: resized".to_owned());
                }
            });
            if let Some(by) = sort.filter(|_| sorted) {
                let mut rows = files.items().to_vec();
                rows.sort_by_key(|i| if by.column == 0 { (0, i.label.clone()) } else { (data[i.key as usize].2, String::new()) });
                if by.descending {
                    rows.reverse();
                }
                *files = Collection::new(rows);
                log.push(format!("Sorted by {}{}", ["name", "kind", "size"][by.column], if by.descending { ", descending" } else { "" }));
            }
        });
    }

    fn tags(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let Labels { pets, filters, marked, size, sizes } = &mut self.labels;
        let without = |all: &Collection<u32>, gone: &[u32]| Collection::new(all.items().iter().filter(|t| !gone.contains(&t.key)).cloned().collect());
        cards(ui, |ui| {
            card(ui, "Removable", "Arrows move; Delete or Backspace removes; Tab goes to the current tag's button. Tortoise is disabled.", |ui| {
                let removed = TagGroup::new("Pets", pets).removable(true).show(ui, tag_face).removed;
                for k in &removed {
                    log.push(format!("Removed {}", pets.item(k).map_or("", |i| &i.label)));
                }
                if !removed.is_empty() {
                    *pets = without(pets, &removed);
                }
                if pets.is_empty() {
                    ui.label("No pets");
                }
                ui.add_space(8.0);
                if Button::new("Put them back")
                    .show(ui, |ui, b| {
                        let r = ui.label("Put them back");
                        focus_ring(ui, r.rect, b.focus_visible);
                    })
                    .pressed
                    .is_some()
                {
                    *pets = Labels::pets();
                }
            });
            card(ui, "Several can be chosen", "Space or a click chooses. Delete on a chosen one removes all the chosen.", |ui| {
                let out = TagGroup::multiple("Filters", filters, marked).removable(true).show(ui, tag_face);
                if !out.removed.is_empty() {
                    log.push(format!("Filters: {} removed", out.removed.len()));
                    *filters = without(filters, &out.removed);
                }
                if out.changed.is_some() {
                    let n = marked.keys_in_order(filters, &bisque_ui::core::SelectionConfig::MULTIPLE).count();
                    log.push(format!("Filters: {n} chosen"));
                }
            });
            card(ui, "One choice", "The choice follows the arrow keys.", |ui| {
                if TagGroup::single("Size", sizes, size).follow_focus(true).disallow_empty(true).show(ui, tag_face).changed.is_some() {
                    log.push(format!("Size: {}", size.and_then(|k| sizes.item(&k)).map_or("none", |i| &i.label)));
                }
            });
            card(ui, "With an action", "Enter, Space or a click runs it.", |ui| {
                if let Some((k, _)) = TagGroup::new("Topics", sizes).actions(true).show(ui, tag_face).action {
                    log.push(format!("Topic: {}", sizes.item(&k).map_or("", |i| &i.label)));
                }
            });
            card(ui, "Disabled", "", |ui| {
                TagGroup::new("Locked tags", sizes).removable(true).disabled(true).show(ui, tag_face);
            });
        });
    }

    fn select(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let Lists { fruits, food, rows, drink, toppings, line, .. } = &mut self.lists;
        let popup = crate::theme::popup_frame(ui);
        let text = |items: &Collection<u32>, k: &Option<u32>| k.as_ref().and_then(|k| items.item(k)).map_or("none".to_owned(), |i| i.label.clone());
        cards(ui, |ui| {
            card(
                ui,
                "One choice",
                "Enter, Space, Up or Down opens; typing, Left and Right choose on the closed button, Delete empties it. Kiwi is disabled.",
                |ui| {
                    let s = Select::single("Smoothie", fruits, drink).placeholder("Pick a fruit").rows(28.0, 240.0).frame(popup);
                    let s = s.clear_button(clear_place, clear_cross);
                    if s.show(ui, select_button, option_row).changed.is_some() {
                        log.push(format!("Smoothie: {}", text(fruits, drink)));
                    }
                },
            );
            card(ui, "Several, in sections", "The list stays open; Escape closes it.", |ui| {
                let s = Select::multiple("Lunch", food, toppings).placeholder("Nothing yet").rows(28.0, 240.0).heading(section_heading).frame(popup);
                if s.show(ui, select_button, option_row).changed.is_some() {
                    let n = toppings.keys_in_order(food, &bisque_ui::core::SelectionConfig::MULTIPLE).count();
                    log.push(format!("Lunch: {n} selected"));
                }
            });
            card(ui, "With a search", "Type to narrow the list; the arrows, Enter and Tab stay the list's.", |ui| {
                let s = Select::single("Searched line", rows, line).rows(28.0, 240.0).frame(popup);
                let s = s.search(|ui, edit| {
                    let r = ui.add(edit.hint_text("Find a row").margin(Margin::symmetric(8, 6)));
                    ui.add_space(4.0);
                    r
                });
                if s.show(ui, select_button, option_row).changed.is_some() {
                    log.push(format!("Searched line: {}", text(rows, line)));
                }
            });
            card(ui, "Ten thousand options", "Opens on the chosen one.", |ui| {
                let s = Select::single("Line", rows, line).rows(28.0, 240.0).frame(popup);
                if s.show(ui, select_button, option_row).changed.is_some() {
                    log.push(format!("Line: {}", text(rows, line)));
                }
            });
            card(ui, "Found by the app", "The app searches, which takes it half a second. The choice keeps its name while other results show.", |ui| {
                let s = &mut self.select_service;
                let answer = Collection::new(s.answer.clone());
                let place = Select::single("Any row", &answer, &mut s.chosen).placeholder("Pick a row").rows(28.0, 240.0).frame(popup);
                let place = place.search(|ui, edit| ui.add(edit.hint_text("Find a row").margin(Margin::symmetric(8, 6)))).filtered(false).loading(s.waiting);
                let out = place.show(ui, select_button, option_row);
                s.search(ui, out.query, rows.items().iter().cloned());
            });
            card(ui, "Read-only", "Opens, but nothing can be chosen.", |ui| {
                Select::single("Read-only select", fruits, &mut Some(1)).read_only(true).rows(28.0, 240.0).frame(popup).show(ui, select_button, option_row);
            });
            card(ui, "Loading, required", "No options yet: it says so. A choice is required, so it is marked invalid.", |ui| {
                let (none, mut chosen) = (Collection::new(Vec::new()), None::<u32>);
                let s = Select::single("Loading select", &none, &mut chosen).placeholder("Pick one").loading(true);
                s.required(true).invalid(true).description("Pick one").frame(popup).show(ui, select_button, option_row);
            });
            card(ui, "Disabled", "", |ui| {
                Select::single("Locked select", fruits, &mut Some(1)).disabled(true).show(ui, select_button, option_row);
            });
        });
    }

    fn combobox(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        // The input's width (egui's default, 280, is wider than a card in a narrow window).
        ui.spacing_mut().text_edit_width = 220.0;
        let fruits: Vec<Item<u32>> =
            ["Apple", "Apricot", "Banana", "Blueberry", "Cherry", "Grape", "Kiwi", "Lemon", "Mango", "Orange", "Peach", "Pear", "Plum"]
                .iter()
                .enumerate()
                .map(|(i, f)| Item::new(i as u32, *f).disabled(*f == "Kiwi"))
                .collect();
        let cities: Vec<Item<u32>> = ["Berlin", "Kairo", "Mumbai", "São Paulo", "Tokyo"].iter().enumerate().map(|(i, c)| Item::new(i as u32, *c)).collect();
        cards(ui, |ui| {
            card(ui, "Combobox", "Type to filter; Down opens; Enter chooses; Escape clears or closes. Kiwi is disabled.", |ui| {
                if let Some(c) = Combobox::new("Fruit", &fruits, &mut self.fruit).placeholder("Pick a fruit").show(ui, &mut Wireframe).changed {
                    log.push(format!("Fruit: {:?}", c.value.and_then(|k| fruits.get(k as usize)).map(|i| i.label.clone())));
                }
            });
            card(ui, "With a value", "", |ui| {
                if let Some(c) = Combobox::new("City", &cities, &mut self.city).show(ui, &mut Wireframe).changed {
                    log.push(format!("City: {:?}", c.value.and_then(|k| cities.get(k as usize)).map(|i| i.label.clone())));
                }
            });
            let Lists { food, snack, recipe, search, note, .. } = &mut self.lists;
            card(ui, "In sections", "Sections without a match disappear.", |ui| {
                if let Some(c) = Combobox::new("Snack", &*food, snack).placeholder("Pick a snack").show(ui, &mut Wireframe).changed {
                    log.push(format!("Snack: {:?}", c.value.and_then(|k| food.item(&k)).map(|i| i.label.clone())));
                }
            });
            card(ui, "Several, as chips", "Choosing keeps the list open. Left goes to the chips; Backspace in the empty field removes the last.", |ui| {
                let out = Combobox::multiple("Recipe", food, recipe).placeholder("Add something").chips(tag_face).show(ui, &mut Wireframe);
                let config = bisque_ui::core::SelectionConfig::MULTIPLE;
                let chosen: Vec<&str> = recipe.keys_in_order(food, &config).filter_map(|k| food.item(k)).map(|i| i.label.as_str()).collect();
                ui.label(if chosen.is_empty() { "Nothing yet".to_owned() } else { chosen.join(", ") });
                if out.toggled.is_some() {
                    log.push(format!("Recipe: {} chosen", chosen.len()));
                }
            });
            card(ui, "Autocomplete", "Any text will do; the list only suggests. Enter searches.", |ui| {
                let out = Autocomplete::new("Find food", &*food, search).placeholder("Find food").show(ui, &mut Wireframe);
                if out.submitted {
                    log.push(format!("Searched: {search}"));
                }
            });
            card(ui, "Autocomplete, inline", "The arrow keys fill in the suggestion; Escape puts your text back.", |ui| {
                if Autocomplete::new("Note", &*food, note).inline(true).show(ui, &mut Wireframe).response.changed() {
                    log.push(format!("Note: {note}"));
                }
            });
            card(ui, "Clear button, opens on a click", "The cross empties it. A value is required: empty, it is marked invalid.", |ui| {
                let missing = self.city.is_none();
                let combo = Combobox::new("Home city", &cities, &mut self.city).placeholder("Pick a city").clearable(true).open_on_click(true);
                let about = if missing { "Pick a city" } else { "" };
                combo.required(true).invalid(missing).description(about).show(ui, &mut Wireframe);
            });
            card(ui, "Found by the app", "The app searches, which takes it half a second. The choice keeps its name while other results show.", |ui| {
                let s = &mut self.service;
                let place = Combobox::new("Place or fruit", &s.answer, &mut s.chosen).placeholder("Search").filtered(false).loading(s.waiting);
                let out = place.show(ui, &mut Wireframe);
                let places = cities.iter().map(|i| Item::new(i.key + 100, i.label.clone()));
                s.search(ui, out.query, places.chain(fruits.iter().cloned()));
            });
            card(ui, "Your own text", "Text that isn't in the list is kept when you leave.", |ui| {
                let (chosen, text) = &mut self.custom;
                Combobox::new("Any city", &cities, chosen).allow_custom_value(true).input_text(text).show(ui, &mut Wireframe);
                let from = if chosen.is_some() { "from the list" } else { "your own" };
                ui.label(if text.is_empty() { "Nothing yet".to_owned() } else { format!("{text}: {from}") });
            });
            card(ui, "Autocomplete that completes", "Typing \"b\" fills in the first match, selected: type on, or press Tab to take it.", |ui| {
                Autocomplete::new("Quick food", &self.lists.food, &mut self.completed).complete_typing(true).show(ui, &mut Wireframe);
            });
            card(ui, "Read-only", "Opens, but nothing can be chosen.", |ui| {
                Combobox::new("Read-only city", &cities, &mut self.fixed).read_only(true).show(ui, &mut Wireframe);
            });
            card(ui, "Loading", "", |ui| {
                let none: [Item<u32>; 0] = [];
                Combobox::new("Loading", &none, &mut None).loading(true).show(ui, &mut Wireframe);
            });
            card(ui, "Disabled", "", |ui| {
                Combobox::new("Locked", &cities, &mut self.fixed).disabled(true).show(ui, &mut Wireframe);
            });
        });
    }

    fn search_list(&mut self, ui: &mut Ui, log: &mut Vec<String>) {
        let ctx = ui.ctx().clone();
        let Palette { commands, open, text, line, found, service } = &mut self.palette;
        let name = |items: &Collection<u32>, k: u32| items.item(&k).map(|i| i.label.clone()).unwrap_or_default();
        cards(ui, |ui| {
            card(ui, "Command palette", "Type, go up and down, Enter runs it, Ctrl+Enter pins it. Escape clears the text, then closes.", |ui| {
                let t = trigger(ui, "Open the palette");
                *open |= t.1;
                let was = *open;
                let out = Dialog::new("palette", open).label("Command palette").trigger(&t.0).show(&ctx, |ui, parts| {
                    let frame = theme::popup_frame(ui).inner_margin(Margin::same(8));
                    frame
                        .show(ui, |ui| {
                            ui.set_width(340.0);
                            let list = SearchList::new("Commands", commands, text).rows(28.0, 252.0).heading(section_heading).second_action(true);
                            let out = list.show(ui, |ui, edit| search_field(ui, edit, "Type a command"), command_row);
                            if out.chosen.is_some() {
                                parts.request_close();
                            }
                            (out.chosen, out.second)
                        })
                        .inner
                });
                if let Some((chosen, pinned)) = out.inner {
                    log.extend(chosen.map(|(k, _)| format!("Ran {}", name(commands, k))));
                    log.extend(pinned.map(|(k, _)| format!("Pinned {}", name(commands, k))));
                }
                if was && !*open {
                    text.clear();
                }
                note_close(log, "Command palette", out.dismissed, out.closed);
            });
            card(ui, "Ten thousand rows", "Part of the page. The list keeps its height, whatever is found.", |ui| {
                let rows = &self.lists.rows;
                let list = SearchList::new("Find a row", rows, line).rows(28.0, 196.0);
                let out = list.show(ui, |ui, edit| search_field(ui, edit, "Find a row"), command_row);
                log.extend(out.chosen.map(|(k, _)| format!("Went to {}", name(rows, k))));
            });
            card(ui, "Found by the app", "The app searches, which takes it half a second. Enter waits for the answer.", |ui| {
                let answer = Collection::new(service.answer.clone());
                let list = SearchList::new("Find a command", &answer, found).rows(28.0, 196.0).filtered(false).loading(service.waiting);
                let out = list.show(ui, |ui, edit| search_field(ui, edit, "Find a command"), command_row);
                log.extend(out.chosen.map(|(k, _)| format!("Found {}", name(&answer, k))));
                service.search(ui, found.clone(), commands.items().iter().cloned());
            });
        });
    }
}

/// The field of a search list.
fn search_field(ui: &mut Ui, edit: egui::TextEdit<'_>, hint: &str) -> egui::Response {
    // A frame of its own: egui's is a point lower with the focus, by the rounding of its stroke.
    let v = ui.visuals().clone();
    let frame = egui::Frame::new().fill(v.extreme_bg_color).corner_radius(6).inner_margin(Margin::symmetric(8, 6));
    let field = ui.add(edit.hint_text(hint).frame(frame));
    let stroke = if field.has_focus() { v.selection.stroke } else { v.widgets.inactive.bg_stroke };
    ui.painter().rect_stroke(field.rect, 6.0, stroke, egui::StrokeKind::Inside);
    ui.add_space(4.0);
    field
}

/// A command's row: its name, and its keys at the end.
fn command_row(ui: &mut Ui, item: &Item<u32>, st: &ListOptionState) {
    // The current one is what Enter runs: it has the fill, also when the pointer is elsewhere.
    let (rect, color) = row_face(ui, item, &ListOptionState { hovered: st.active, focus_visible: false, ..*st }, 10.0);
    let at = rect.right_center() - Vec2::new(12.0, 0.0);
    let color = if st.disabled || st.active || st.hovered { color } else { ui.visuals().weak_text_color() };
    ui.painter().text(at, egui::Align2::RIGHT_CENTER, &item.description, egui::TextStyle::Small.resolve(ui.style()), color);
}

/// Where a select's clear button is: beside the chevron.
fn clear_place(trigger: egui::Rect) -> egui::Rect {
    egui::Rect::from_center_size(trigger.right_center() - Vec2::new(40.0, 0.0), Vec2::splat(24.0))
}

/// A cross.
fn clear_cross(ui: &mut Ui, rect: egui::Rect, st: &ClearState) {
    let color = if st.hovered { ui.visuals().strong_text_color() } else { ui.visuals().weak_text_color() };
    for d in [Vec2::new(4.0, 4.0), Vec2::new(4.0, -4.0)] {
        ui.painter().line_segment([rect.center() - d, rect.center() + d], Stroke::new(1.6, color));
    }
}

/// The button of a select: the choice (cut short if it is long) and a chevron.
fn select_button(ui: &mut Ui, st: &SelectState) {
    let v = ui.visuals().clone();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(240.0), 32.0), Sense::hover());
    let look = if st.disabled {
        &v.widgets.noninteractive
    } else if st.pressed || st.open || st.hovered {
        &v.widgets.hovered
    } else {
        &v.widgets.inactive
    };
    let color = match st {
        SelectState { disabled: true, .. } => v.weak_text_color(),
        // It has to stand out from the darker ground as well.
        SelectState { placeholder: true, .. } => v.weak_text_color().lerp_to_gamma(v.text_color(), 0.3),
        _ => v.text_color(),
    };
    let p = ui.painter();
    let stroke = if st.focus_visible {
        Stroke::new(2.0, v.strong_text_color())
    } else if st.invalid {
        Stroke::new(1.0, v.error_fg_color)
    } else {
        look.bg_stroke
    };
    p.rect(rect, 6.0, look.weak_bg_fill, stroke, egui::StrokeKind::Inside);
    let mut job = egui::text::LayoutJob::simple_singleline(st.text.clone(), egui::TextStyle::Body.resolve(ui.style()), color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 64.0);
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    p.galley(Pos2::new(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0), galley, color);
    let c = rect.right_center() - Vec2::new(16.0, 0.0);
    p.line(vec![c + Vec2::new(-4.0, -2.0), c + Vec2::new(0.0, 2.0), c + Vec2::new(4.0, -2.0)], Stroke::new(1.6, color));
}

/// A date field: a box around its parts, and below it what is wrong, for which there is always room.
fn date_look(ui: &mut Ui, field: &mut DateFieldParts<'_>) {
    let v = ui.visuals().clone();
    let st = field.state();
    let line = if st.invalid { Stroke::new(1.0, v.error_fg_color) } else { v.widgets.inactive.bg_stroke };
    let frame = egui::Frame::new().fill(v.widgets.inactive.weak_bg_fill).stroke(line).corner_radius(6).inner_margin(Margin::symmetric(8, 3));
    frame.show(ui, |ui| date_parts(ui, field));
    ui.label(RichText::new(field.error().unwrap_or(" ")).small().color(v.error_fg_color));
}

/// The button is in the box, after the date, and what is wrong is below it.
fn picker_look(ui: &mut Ui, picker: &mut DatePickerParts<'_, '_>) {
    let v = ui.visuals().clone();
    let st = picker.field.state();
    let line = if st.invalid { Stroke::new(1.0, v.error_fg_color) } else { v.widgets.inactive.bg_stroke };
    let frame = egui::Frame::new().fill(v.widgets.inactive.weak_bg_fill).stroke(line).corner_radius(6).inner_margin(Margin::symmetric(8, 3));
    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            date_parts(ui, picker.field);
            picker.button(ui, calendar_icon);
        });
    });
    ui.label(RichText::new(picker.field.error().unwrap_or(" ")).small().color(v.error_fg_color));
}

fn calendar_icon(ui: &mut Ui, st: &ButtonState) {
    // In a box already: a ground of its own only under the pointer.
    let (all, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
    let v = ui.visuals();
    if (st.hovered || st.pressed) && !st.disabled {
        ui.painter().rect_filled(all, 4.0, v.widgets.hovered.weak_bg_fill);
    }
    if st.focus_visible {
        ui.painter().rect_stroke(all, 4.0, Stroke::new(2.0, v.strong_text_color()), egui::StrokeKind::Inside);
    }
    let r = egui::Rect::from_center_size(all.center(), Vec2::splat(12.0));
    let line = Stroke::new(1.4, if st.disabled { v.weak_text_color() } else { v.text_color() });
    ui.painter().rect_stroke(r, 2.0, line, egui::StrokeKind::Inside);
    ui.painter().hline(r.x_range(), r.top() + 4.0, line);
}

/// Both fields in one box; its line and the text below it are red when either is wrong.
fn range_look(ui: &mut Ui, picker: &mut DateRangePickerParts<'_>) {
    let v = ui.visuals().clone();
    let mut wrong: Option<String> = None;
    // In a narrow window the button is below.
    let below = ui.available_width() < 269.0;
    ui.vertical(|ui| {
        // Its line is there from the start: it takes room.
        let line = v.widgets.inactive.bg_stroke;
        let frame = egui::Frame::new().fill(v.widgets.inactive.weak_bg_fill).stroke(line).corner_radius(6).inner_margin(Margin::symmetric(8, 3));
        let mut frame = frame.begin(ui);
        // Where even both dates don't fit in a line, one is below the other.
        let stacked = frame.content_ui.available_width() < 236.0;
        let both = |ui: &mut Ui| {
            // The parts have room of their own beside them.
            ui.spacing_mut().item_spacing.x = 0.0;
            let mut field = |ui: &mut Ui, field: &mut DateFieldParts<'_>| {
                wrong = wrong.take().or(field.error().map(str::to_owned));
                date_parts(ui, field);
            };
            picker.start(ui, &mut field);
            ui.label(RichText::new("–").color(v.weak_text_color()));
            picker.end(ui, &mut field);
            if !below {
                picker.button(ui, calendar_icon);
            }
        };
        if stacked {
            frame.content_ui.vertical(both);
        } else {
            frame.content_ui.horizontal(both);
        }
        if wrong.is_some() {
            frame.frame.stroke = Stroke::new(line.width, v.error_fg_color);
        }
        frame.end(ui);
        if below {
            picker.button(ui, calendar_icon);
        }
    });
    ui.label(RichText::new(wrong.as_deref().unwrap_or(" ")).small().color(v.error_fg_color));
}

/// The calendar of a picker, in its popup.
fn picker_month(ui: &mut Ui, cal: &mut CalendarParts<'_>) {
    picker_days(ui, cal, 7.0);
}

/// With as many columns: the week numbers are one more.
fn picker_days(ui: &mut Ui, cal: &mut CalendarParts<'_>, columns: f32) {
    theme::popup_frame(ui).inner_margin(Margin::same(10)).show(ui, |ui| {
        ui.vertical(|ui| {
            calendar_bar(ui, cal, columns * 32.0);
            cal.month(ui, 0, calendar_heading, calendar_day);
        });
    });
}

fn date_parts(ui: &mut Ui, field: &mut DateFieldParts<'_>) {
    let v = ui.visuals().clone();
    let color = if field.state().disabled { v.weak_text_color() } else { v.text_color() };
    field.segments(
        ui,
        |ui, part| {
            let rect = ui.max_rect();
            if part.focused {
                ui.painter().rect_filled(rect, 4.0, v.selection.bg_fill);
            } else if part.hovered {
                ui.painter().rect_filled(rect, 4.0, v.widgets.hovered.weak_bg_fill);
            }
            if part.focus_visible {
                ui.painter().rect_stroke(rect, 4.0, Stroke::new(2.0, v.strong_text_color()), egui::StrokeKind::Inside);
            }
            let color = match part.number {
                _ if part.focused => v.selection.stroke.color,
                Some(_) => color,
                None => v.weak_text_color(),
            };
            ui.label(RichText::new(&*part.text).color(color));
        },
        |ui, between| drop(ui.label(RichText::new(between).color(v.weak_text_color()))),
    );
}

/// One node of a tree: an option's row, indented, with a chevron that opens and closes it.
fn tree_row(ui: &mut Ui, item: &Item<u32>, row: &mut TreeRow<'_>) {
    let st = ListOptionState {
        active: row.active,
        focus_visible: row.focus_visible,
        selected: row.selected,
        hovered: row.hovered,
        pressed: row.pressed,
        disabled: row.disabled,
    };
    let indent = row.level as f32 * 16.0;
    let (rect, text) = row_face(ui, item, &st, 28.0 + indent);
    let open = row.expanded;
    let place = egui::Rect::from_min_size(rect.min + Vec2::new(4.0 + indent, 2.0), Vec2::splat(24.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(place), |ui| {
        row.toggle(ui, |ui, over| {
            let (r, _) = ui.allocate_exact_size(place.size(), Sense::hover());
            let Some(open) = open else { return };
            if over {
                ui.painter().rect_filled(r.shrink(2.0), 4.0, text.gamma_multiply(0.15));
            }
            let c = r.center();
            let points = if open { [(-4.0, -2.0), (0.0, 2.0), (4.0, -2.0)] } else { [(-2.0, -4.0), (2.0, 0.0), (-2.0, 4.0)] };
            ui.painter().line(points.map(|(x, y)| c + Vec2::new(x, y)).to_vec(), Stroke::new(1.6, text));
        });
    });
}

/// A tag: a rounded box with its name and a cross.
fn tag_face(ui: &mut Ui, item: &Item<u32>, tag: &mut Tag) {
    let v = ui.visuals().clone();
    let (fill, text) = match tag {
        Tag { disabled: true, .. } => (v.faint_bg_color, v.weak_text_color()),
        Tag { selected: true, .. } => (v.selection.bg_fill, v.selection.stroke.color),
        Tag { pressed: true, .. } => (v.widgets.active.weak_bg_fill, v.text_color()),
        Tag { hovered: true, .. } => (v.widgets.hovered.weak_bg_fill, v.text_color()),
        _ => (v.faint_bg_color, v.text_color()),
    };
    let ring = if tag.focus_visible { Stroke::new(2.0, v.strong_text_color()) } else { Stroke::new(2.0, Color32::TRANSPARENT) };
    egui::Frame::new().fill(fill).stroke(ring).corner_radius(10.0).inner_margin(Margin::symmetric(8, 2)).show(ui, |ui| {
        ui.visuals_mut().override_text_color = Some(text);
        ui.label(&item.label);
        if !tag.removable {
            return;
        }
        // 24 points to press around a mark of 16: it reaches into the padding, and nothing moves.
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
        let mut place = ui.new_child(egui::UiBuilder::new().max_rect(rect.expand(4.0)));
        tag.remove(&mut place, |ui, b| {
            ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
            if b.hovered {
                ui.painter().rect_filled(rect, 8.0, text.gamma_multiply(0.2));
            }
            let c = rect.shrink(5.0);
            let line = Stroke::new(1.5, text);
            ui.painter().line_segment([c.left_top(), c.right_bottom()], line);
            ui.painter().line_segment([c.right_top(), c.left_bottom()], line);
            focus_ring(ui, rect, b.focus_visible);
        });
    });
}

/// Days of the usual size, or narrower ones in a narrow card.
fn day_size(ui: &Ui, columns: f32) -> Vec2 {
    Vec2::new((ui.available_width() / columns).floor().clamp(24.0, 32.0), 28.0)
}

/// Above the days, as wide as they are: the buttons at both ends, and between them the month and the year to choose.
/// Two months have a title there.
fn calendar_bar(ui: &mut Ui, cal: &mut CalendarParts<'_>, width: f32) {
    let one = cal.title() == cal.month_title(0);
    // As high as its highest part from the start: egui puts each in the middle of what the row is so far.
    let usual = std::mem::replace(&mut ui.spacing_mut().interact_size.y, 28.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let (button, year) = (30.0, 58.0);
        // (A narrow card is narrower than the days at their least.)
        let width = width.min(ui.available_width());
        let month = (width - 2.0 * button - year - 3.0 * 2.0).max(40.0);
        cal.previous(ui, |ui, st| chevron(ui, st, false));
        if one {
            cal.month_picker(|p| calendar_picker(ui, p, month));
            cal.year_picker(20, |p| calendar_picker(ui, p, year));
        }
        cal.next(ui, |ui, st| chevron(ui, st, true));
        if !one {
            ui.add_space(6.0);
            ui.label(theme::strong(cal.title()));
        }
    });
    ui.spacing_mut().interact_size.y = usual;
    ui.add_space(4.0);
}

/// The month or the year of a calendar: a list behind a word with a small arrow, without a box around it.
fn calendar_picker(ui: &mut Ui, p: &mut CalendarPicker, width: f32) {
    // The button is as narrow as a year; the list has room for its names and the tick.
    let wide = plain::list_width(ui, p.items.items().iter().map(|i| &*i.label)).max(width);
    let select = Select::single(&p.label, &p.items, &mut p.value).disabled(p.disabled).rows(28.0, 7.0 * 28.0).width(wide).frame(plain::popup(ui));
    let trigger = |ui: &mut Ui, st: &SelectState| {
        let v = ui.visuals().clone();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::hover());
        let color = if st.disabled { v.weak_text_color() } else { v.strong_text_color() };
        let p = ui.painter();
        if (st.hovered || st.open) && !st.disabled {
            p.rect_filled(rect, 6.0, v.widgets.hovered.weak_bg_fill);
        }
        let mut job = egui::text::LayoutJob::simple_singleline(st.text.clone(), egui::TextStyle::Body.resolve(ui.style()), color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 20.0);
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        // The word and its arrow together are in the middle.
        let left = rect.center().x - (galley.size().x + 12.0) / 2.0;
        let c = Pos2::new(left + galley.size().x + 8.0, rect.center().y);
        p.galley(Pos2::new(left, rect.center().y - galley.size().y / 2.0), galley, color);
        p.line(vec![c + Vec2::new(-3.0, -1.5), c + Vec2::new(0.0, 1.5), c + Vec2::new(3.0, -1.5)], Stroke::new(1.4, color));
        if st.focus_visible {
            p.rect_stroke(rect, 6.0, Stroke::new(2.0, v.strong_text_color()), egui::StrokeKind::Inside);
        }
    };
    select.show(ui, trigger, |ui, item, st| _ = plain::option(ui, st, &item.label, 28.0));
}

/// A button's arrow, toward the end or the start of the line.
fn chevron(ui: &mut Ui, st: &ButtonState, on: bool) {
    face(ui, st.hovered, st.pressed, st.focused, st.focus_visible, st.disabled, false).show(ui, |ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(8.0, 12.0), Sense::hover());
        let x = if on == bisque_ui::locale(ui.ctx()).is_rtl() { -2.0 } else { 2.0 };
        let color = if st.disabled { ui.visuals().weak_text_color() } else { ui.visuals().text_color() };
        let points = [(-x, -4.0), (x, 0.0), (-x, 4.0)].map(|(x, y)| r.center() + Vec2::new(x, y));
        ui.painter().line(points.to_vec(), Stroke::new(1.6, color));
    });
}

fn calendar_heading(ui: &mut Ui, h: &CalendarHeading<'_>) {
    ui.label(RichText::new(&*h.text).small().weak());
}

/// A day: filled when it is chosen, with a line below for today, struck out when it can't be chosen.
fn calendar_day(ui: &mut Ui, day: &CalendarDay) {
    let v = ui.visuals().clone();
    let (fill, color) = match day {
        // Between the ends of a range, and all of one that isn't chosen yet.
        CalendarDay { in_range: true, range_start: false, range_end: false, .. } | CalendarDay { preview: true, .. } => {
            (v.selection.bg_fill, v.selection.stroke.color)
        }
        CalendarDay { selected: true, .. } => (theme::ACCENT, Color32::WHITE),
        CalendarDay { disabled: true, .. } | CalendarDay { unavailable: true, .. } => (Color32::TRANSPARENT, v.weak_text_color()),
        CalendarDay { pressed: true, .. } => (v.widgets.active.weak_bg_fill, v.text_color()),
        CalendarDay { hovered: true, .. } => (v.widgets.hovered.weak_bg_fill, v.text_color()),
        CalendarDay { outside: true, .. } => (Color32::TRANSPARENT, v.weak_text_color()),
        _ => (Color32::TRANSPARENT, v.text_color()),
    };
    let rect = ui.max_rect().shrink(1.0);
    ui.painter().rect_filled(rect, 5.0, fill);
    if day.focus_visible {
        ui.painter().rect_stroke(rect, 5.0, Stroke::new(2.0, v.strong_text_color()), egui::StrokeKind::Inside);
    }
    if day.today {
        let x = egui::Rangef::new(rect.center().x - 6.0, rect.center().x + 6.0);
        ui.painter().hline(x, rect.bottom() - 4.0, Stroke::new(2.0, color));
    }
    let text = RichText::new(day.date.day().to_string()).color(color);
    ui.label(if day.unavailable { text.strikethrough() } else { text });
}

/// A cell of a grid: its text on the row's background, a ring when keys act on it.
fn grid_cell(ui: &mut Ui, cell: &mut GridCell<'_, u32>, text: String) {
    let color = cell_face(ui, cell);
    ui.visuals_mut().override_text_color = Some(color);
    cell.text(ui, text);
}

fn cell_face(ui: &mut Ui, cell: &GridCell<'_, u32>) -> Color32 {
    let v = ui.visuals().clone();
    let (fill, text) = match cell {
        GridCell { disabled: true, .. } => (Color32::TRANSPARENT, v.weak_text_color()),
        GridCell { selected: true, .. } => (v.selection.bg_fill, v.selection.stroke.color),
        GridCell { pressed: true, .. } => (v.widgets.active.weak_bg_fill, v.text_color()),
        GridCell { hovered: true, .. } => (v.widgets.hovered.weak_bg_fill, v.text_color()),
        _ => (Color32::TRANSPARENT, v.text_color()),
    };
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0.0, fill);
    if cell.focus_visible {
        ui.painter().rect_stroke(rect.shrink(1.0), 3.0, Stroke::new(2.0, v.strong_text_color()), egui::StrokeKind::Inside);
    }
    ui.add_space(8.0);
    text
}

/// A column's header, with an arrow for the way it sorts.
fn header_cell(ui: &mut Ui, h: &GridHeader<'_>) {
    let v = ui.visuals().clone();
    let rect = ui.max_rect();
    let fill = if h.hovered { v.widgets.hovered.weak_bg_fill } else { v.faint_bg_color };
    ui.painter().rect_filled(rect, 0.0, fill);
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, v.widgets.noninteractive.bg_stroke);
    if h.focus_visible {
        ui.painter().rect_stroke(rect.shrink(1.0), 3.0, Stroke::new(2.0, v.strong_text_color()), egui::StrokeKind::Inside);
    }
    ui.add_space(8.0);
    let title = h.text(ui, theme::strong(h.label));
    if let Some(descending) = h.sorted {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
        let y = if descending { 2.0 } else { -2.0 };
        let points = [(-4.0, -y), (0.0, y), (4.0, -y)].map(|(x, y)| r.center() + Vec2::new(x, y));
        ui.painter().line(points.to_vec(), Stroke::new(1.6, v.text_color()));
        h.needs(8.0 + title.intrinsic_size().map_or(0.0, |size| size.x) + 12.0 + 2.0 * ui.spacing().item_spacing.x);
    }
    if let Some(handle) = h.handle {
        // A line at the edge; thick and in the text's colour while it can be moved.
        let line = if handle.hovered || handle.dragged || handle.focused { Stroke::new(3.0, v.text_color()) } else { v.widgets.noninteractive.bg_stroke };
        let x = if ui.layout().prefer_right_to_left() { rect.left() + 1.5 } else { rect.right() - 1.5 };
        ui.painter().vline(x, rect.y_range(), line);
    }
}

/// One option of a list box: a full-width row, a check when selected, a ring when keys act on it.
fn option_row(ui: &mut Ui, item: &Item<u32>, st: &ListOptionState) {
    row_face(ui, item, st, 10.0);
}

/// Paints a row with its label `left` from the edge; returns where and in which colour.
fn row_face(ui: &mut Ui, item: &Item<u32>, st: &ListOptionState, left: f32) -> (egui::Rect, Color32) {
    let v = ui.visuals().clone();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::hover());
    let row = rect.shrink2(Vec2::new(2.0, 1.0));
    let (fill, text) = match st {
        ListOptionState { disabled: true, .. } => (Color32::TRANSPARENT, v.weak_text_color()),
        ListOptionState { selected: true, .. } => (v.selection.bg_fill, v.selection.stroke.color),
        ListOptionState { pressed: true, .. } => (v.widgets.active.weak_bg_fill, v.text_color()),
        ListOptionState { hovered: true, .. } => (v.widgets.hovered.weak_bg_fill, v.text_color()),
        _ => (Color32::TRANSPARENT, v.text_color()),
    };
    let p = ui.painter();
    p.rect_filled(row, 5.0, fill);
    p.text(row.left_center() + Vec2::new(left, 0.0), egui::Align2::LEFT_CENTER, &item.label, egui::TextStyle::Body.resolve(ui.style()), text);
    if st.selected {
        let c = row.right_center() - Vec2::new(16.0, 0.0);
        p.line(vec![c + Vec2::new(-4.0, 0.0), c + Vec2::new(-1.0, 3.0), c + Vec2::new(5.0, -4.0)], Stroke::new(1.6, text));
    }
    if st.focus_visible {
        p.rect_stroke(row, 5.0, Stroke::new(2.0, v.strong_text_color()), egui::StrokeKind::Inside);
    }
    (rect, text)
}

// --- layout -----------------------------------------------------------------------------------

/// How far the bar of a pane is from what is in it. The place is kept free also without a bar, so nothing moves.
const PANE_BAR: i8 = 10;

/// The margin of a pane that scrolls: its bar is at the very edge, and `x` is left beside what is in it.
fn pane_margin(x: i8, y: i8) -> Margin {
    Margin { left: x, right: x - PANE_BAR, top: y, bottom: y }
}

/// Scrolls what is in it, as wide as the pane.
fn pane(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let room = std::mem::replace(&mut ui.spacing_mut().scroll.floating_allocated_width, 0.0);
    let area = egui::ScrollArea::vertical().auto_shrink([false, true]).content_margin(Margin { right: PANE_BAR, ..Margin::ZERO });
    area.show(ui, |ui| {
        // The lists in it keep a place for their own bars.
        ui.spacing_mut().scroll.floating_allocated_width = room;
        add(ui);
    });
}

fn focus_ring(ui: &Ui, rect: egui::Rect, visible: bool) {
    if visible {
        ui.painter().rect_stroke(rect.expand(2.0), 4.0, Stroke::new(2.0, ui.visuals().selection.stroke.color), egui::StrokeKind::Outside);
    }
}

fn cards(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(16.0, 16.0);
        add(ui);
    });
}

/// In a layout that wraps: begins a new row if `label` with its padding doesn't fit in this one. egui wraps only what is
/// a single widget.
fn room_for(ui: &mut Ui, label: &str, padding: f32) {
    let words = egui::WidgetText::from(label).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Body);
    let begun = (ui.cursor().left() - ui.max_rect().left()).abs() > 1.0 && (ui.cursor().right() - ui.max_rect().right()).abs() > 1.0;
    if begun && ui.available_size_before_wrap().x < words.size().x + padding {
        ui.end_row();
    }
}

/// One beside the other, or one below the other where there is no room for that.
fn in_line(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    if ui.available_width() < 250.0 {
        ui.vertical(add);
    } else {
        ui.horizontal(add);
    }
}

/// The rows of a list have no space between them; the cards' own spacing would come through.
fn rows_touch(ui: &mut Ui) {
    ui.spacing_mut().item_spacing.y = 0.0;
}

const CARD_WIDTH: f32 = 270.0;

fn card(ui: &mut Ui, title: &str, note: &str, add: impl FnOnce(&mut Ui)) {
    card_of(ui, CARD_WIDTH, title, note, add);
}

fn card_of(ui: &mut Ui, width: f32, title: &str, note: &str, add: impl FnOnce(&mut Ui)) {
    // A wrapping layout wraps only after an item is drawn, so a card would overflow the panel:
    // start a new row first when this one won't fit (width + margins + stroke).
    // In a narrow window a card shrinks to the column instead.
    let chrome = 2.0 * 16.0 + 2.0;
    let width = width.min(ui.max_rect().width() - chrome).max(120.0);
    if ui.available_size_before_wrap().x < width + chrome && ui.cursor().min.x > ui.max_rect().left() + 1.0 {
        ui.end_row();
    }
    theme::card_frame(ui).show(ui, |ui| {
        ui.set_width(width);
        // What is between the cards isn't what is between the things in one.
        ui.spacing_mut().item_spacing = Vec2::splat(8.0);
        ui.vertical(|ui| {
            ui.label(theme::strong(title).size(theme::px(ui.ctx(), 15.0)));
            if !note.is_empty() {
                ui.label(RichText::new(note).weak().small());
            }
            ui.add_space(10.0);
            add(ui);
        });
    });
}

fn on_off(on: bool) -> &'static str {
    if on {
        "on"
    } else {
        "off"
    }
}

fn note_close(log: &mut Vec<String>, what: &str, dismissed: Option<bisque_ui::core::layer::DismissReason>, closed: bool) {
    if let Some(r) = dismissed {
        log.push(format!("{what} dismissed: {r:?}"));
    }
    if closed {
        log.push(format!("{what} closed by a button"));
    }
}

// --- looks (wireframe) ------------------------------------------------------------------------

/// The boxes of a code, three and three.
fn code_look(ui: &mut Ui, parts: &mut CodeFieldParts) {
    ui.spacing_mut().item_spacing.x = 4.0;
    for i in 0..parts.length() {
        if i == 3 {
            ui.label("-");
        }
        parts.slot(ui, i, |ui, slot| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(26.0, 32.0), Sense::hover());
            let line = wireframe::stroke(ui, false, slot.active, slot.active && slot.field.focus_visible, slot.field.disabled);
            ui.painter().rect(rect, 6.0, wireframe::fill(ui, false, false, slot.field.disabled), line, egui::StrokeKind::Inside);
            if let Some(c) = slot.character {
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, c, egui::TextStyle::Body.resolve(ui.style()), ui.visuals().text_color());
            }
        });
    }
}

/// A text field in a box, with its button in it, and what is wrong below.
fn text_look(ui: &mut Ui, parts: &mut TextFieldParts<'_>, button: Option<&str>, wrong: &str) {
    let st = parts.state(ui);
    let (v, spacing) = (ui.visuals().clone(), ui.spacing().item_spacing.x);
    let fill = wireframe::fill(ui, false, false, st.disabled);
    let line = if st.invalid && !st.focus_visible {
        Stroke::new(1.0, v.error_fg_color)
    } else {
        wireframe::stroke(ui, false, st.focused, st.focus_visible, st.disabled)
    };
    let frame = bordered(egui::Frame::new().inner_margin(Margin::symmetric(8, 5)).corner_radius(CornerRadius::same(6)).fill(fill), line, 1);
    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            // The button keeps its room, also when it is not shown.
            let room = if button.is_some() { 42.0 + spacing } else { 0.0 };
            parts.input(ui, (ui.available_width() - room).clamp(24.0, 200.0));
            let look = |ui: &mut Ui, text: &str, st: &ButtonState| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(42.0, 18.0), Sense::hover());
                let color = if st.hovered || st.focus_visible { ui.visuals().strong_text_color() } else { ui.visuals().weak_text_color() };
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, egui::TextStyle::Small.resolve(ui.style()), color);
                if st.focus_visible {
                    ui.painter().rect_stroke(rect, 4.0, wireframe::stroke(ui, false, true, true, false), egui::StrokeKind::Inside);
                }
            };
            match button {
                Some("clear") => parts.clear(ui, |ui, b| look(ui, if st.empty { "" } else { "clear" }, b)),
                Some(_) => drop(parts.reveal(ui, |ui, b| look(ui, if st.revealed { "hide" } else { "show" }, b))),
                None => {}
            }
        });
    });
    ui.label(RichText::new(if wrong.is_empty() { " " } else { wrong }).small().color(v.error_fg_color));
}

fn face(ui: &Ui, hovered: bool, pressed: bool, focused: bool, focus_visible: bool, disabled: bool, on: bool) -> egui::Frame {
    let mut fill = wireframe::fill(ui, hovered, pressed, disabled);
    if on {
        fill = ui.visuals().selection.bg_fill;
    }
    let frame = egui::Frame::new().inner_margin(Margin::symmetric(10, 5)).corner_radius(CornerRadius::same(6)).fill(fill);
    bordered(frame, wireframe::stroke(ui, hovered, focused, focus_visible, disabled), 1)
}

/// `frame` with a border that takes its room from the padding. In egui a border adds to the size, so
/// a thicker one on focus would push everything after it aside. `usual`: its width at rest.
fn bordered(frame: egui::Frame, stroke: Stroke, usual: i8) -> egui::Frame {
    let less = |padding: i8| (padding + usual - stroke.width.round() as i8).max(0);
    let m = frame.inner_margin;
    frame.stroke(stroke).inner_margin(Margin { left: less(m.left), right: less(m.right), top: less(m.top), bottom: less(m.bottom) })
}

/// A section's heading, with more room above than below: it belongs to what follows.
fn section_heading(ui: &mut Ui, title: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::hover());
    let at = rect.left_bottom() + Vec2::new(12.0, -4.0);
    ui.painter().text(at, egui::Align2::LEFT_BOTTOM, title, egui::TextStyle::Small.resolve(ui.style()), ui.visuals().weak_text_color());
}

fn text(ui: &Ui, label: &str, disabled: bool) -> RichText {
    let t = RichText::new(label);
    if disabled {
        t.color(ui.visuals().weak_text_color())
    } else {
        t
    }
}

fn button_face(ui: &mut Ui, st: &ButtonState, label: &str) {
    face(ui, st.hovered, st.pressed, st.focused, st.focus_visible, st.disabled, false)
        .show(ui, |ui| ui.add(egui::Label::new(text(ui, label, st.disabled)).extend()));
}

fn danger_face(ui: &mut Ui, st: &ButtonState, label: &str) {
    face(ui, st.hovered, st.pressed, st.focused, st.focus_visible, st.disabled, false)
        .show(ui, |ui| ui.add(egui::Label::new(RichText::new(label).color(ui.visuals().error_fg_color)).extend()));
}

fn toggle_face(ui: &mut Ui, on: bool, c: &bisque_ui::ControlState, label: &str) {
    face(ui, c.hovered, c.pressed, c.focused, c.focus_visible, c.disabled, on).show(ui, |ui| ui.add(egui::Label::new(text(ui, label, c.disabled)).extend()));
}

/// A plain button; returns how it was pressed this frame.
fn button(ui: &mut Ui, label: &str, disabled: bool) -> Option<bisque_ui::PointerType> {
    Button::new(label).disabled(disabled).show(ui, |ui, st| button_face(ui, st, label)).pressed
}

fn trigger(ui: &mut Ui, label: &str) -> (egui::Response, bool) {
    let out = Button::new(label).show(ui, |ui, st| button_face(ui, st, label));
    (out.response, out.pressed.is_some())
}

fn nav_look(ui: &mut Ui, st: &TabState, label: &str) {
    let c = &st.control;
    let fill = if st.selected {
        theme::ACCENT.gamma_multiply(if ui.visuals().dark_mode { 0.28 } else { 0.14 })
    } else if c.hovered {
        ui.visuals().widgets.hovered.weak_bg_fill
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if c.focus_visible { wireframe::stroke(ui, false, true, true, false) } else { Stroke::NONE };
    bordered(egui::Frame::new().inner_margin(Margin::symmetric(10, 6)).corner_radius(6).fill(fill), stroke, 0).show(ui, |ui| {
        ui.set_width(170.0);
        if st.selected {
            ui.label(theme::strong(label));
        } else {
            ui.label(label);
        }
    });
}

fn tab_look(ui: &mut Ui, st: &TabState, label: &str) {
    let c = &st.control;
    let r = egui::Frame::new().inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| ui.label(text(ui, label, c.disabled))).response;
    let p = ui.painter();
    if st.selected {
        p.line_segment([r.rect.left_bottom(), r.rect.right_bottom()], Stroke::new(2.0, theme::ACCENT));
    } else if c.hovered && !c.disabled {
        p.line_segment([r.rect.left_bottom(), r.rect.right_bottom()], ui.visuals().widgets.hovered.bg_stroke);
    }
    if c.focus_visible {
        p.rect_stroke(r.rect, 3.0, wireframe::stroke(ui, false, true, true, false), egui::StrokeKind::Inside);
    }
}

fn disclosure_look(ui: &mut Ui, open: bool, c: &bisque_ui::ControlState, label: &str) {
    face(ui, c.hovered, c.pressed, c.focused, c.focus_visible, c.disabled, false).show(ui, |ui| {
        ui.set_width(220.0);
        let row = ui.label(text(ui, label, c.disabled)).rect.y_range();
        chevron_at_end(ui, egui::Rect::from_x_y_ranges(ui.min_rect().x_range(), row), open, c.disabled);
    });
}

fn checkbox_look(ui: &mut Ui, checked: Checked, focus_visible: bool, hovered: bool, disabled: bool, label: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
        let v = ui.visuals();
        let on = checked != Checked::False;
        let fill = if on && !disabled { theme::ACCENT } else { v.extreme_bg_color };
        ui.painter().rect(rect, 3.0, fill, wireframe::stroke(ui, hovered, focus_visible, focus_visible, disabled), egui::StrokeKind::Inside);
        let ink = Stroke::new(2.0, if disabled { v.weak_text_color() } else { Color32::WHITE });
        match checked {
            Checked::True => {
                let pts = [rect.left_center() + Vec2::new(3.5, 0.0), rect.center_bottom() + Vec2::new(-1.0, -4.0), rect.right_top() + Vec2::new(-3.5, 4.0)];
                ui.painter().line(pts.to_vec(), ink);
            }
            Checked::Mixed => {
                ui.painter().line_segment([rect.left_center() + Vec2::new(4.0, 0.0), rect.right_center() - Vec2::new(4.0, 0.0)], ink);
            }
            Checked::False => {}
        }
        ui.label(text(ui, label, disabled));
    });
}

fn switch_look(ui: &mut Ui, on: bool, c: &bisque_ui::ControlState, label: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(32.0, 18.0), Sense::hover());
        let v = ui.visuals();
        let fill = if c.disabled {
            v.widgets.noninteractive.weak_bg_fill
        } else if on {
            theme::ACCENT
        } else {
            v.widgets.inactive.bg_fill
        };
        ui.painter().rect(rect, 9.0, fill, wireframe::stroke(ui, c.hovered, c.focused, c.focus_visible, c.disabled), egui::StrokeKind::Inside);
        let x = if on { rect.right() - 9.0 } else { rect.left() + 9.0 };
        ui.painter().circle_filled(Pos2::new(x, rect.center().y), 6.0, if c.disabled { v.weak_text_color() } else { Color32::WHITE });
        ui.label(text(ui, label, c.disabled));
    });
}

fn radio_look(ui: &mut Ui, checked: bool, c: &bisque_ui::ControlState, label: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
        let v = ui.visuals();
        ui.painter().circle(rect.center(), 7.5, v.extreme_bg_color, wireframe::stroke(ui, c.hovered, c.focused, c.focus_visible, c.disabled));
        if checked {
            ui.painter().circle_filled(rect.center(), 4.0, if c.disabled { v.weak_text_color() } else { theme::ACCENT });
        }
        ui.label(text(ui, label, c.disabled));
    });
}

fn menu_trigger_look(ui: &mut Ui, st: &MenuButtonState, label: &str) {
    face(ui, st.hovered, st.pressed || st.open, st.focused, st.focus_visible, st.disabled, false).show(ui, |ui| {
        let said = ui.add(egui::Label::new(text(ui, label, st.disabled)).extend()).rect;
        ui.set_min_width(said.width() + 18.0);
        chevron_at_end(ui, egui::Rect::from_x_y_ranges(ui.min_rect().x_range(), said.y_range()), false, st.disabled);
    });
}

/// A small arrow in the last 12 points of `row`: down, or up when what it opens is `open`.
fn chevron_at_end(ui: &Ui, row: egui::Rect, open: bool, disabled: bool) {
    let x = if ui.layout().prefer_right_to_left() || ui.layout().horizontal_align() == Align::Max { row.left() + 6.0 } else { row.right() - 6.0 };
    let (c, y) = (Pos2::new(x, row.center().y), if open { -2.0 } else { 2.0 });
    let color = if disabled { ui.visuals().weak_text_color() } else { ui.visuals().text_color() };
    ui.painter().line(vec![c + Vec2::new(-4.0, -y), c + Vec2::new(0.0, y), c + Vec2::new(4.0, -y)], Stroke::new(1.6, color));
}

fn bar_item_look(ui: &mut Ui, st: &MenuButtonState, label: &str) {
    let v = ui.visuals().clone();
    let fill = if st.open || st.hovered { v.widgets.hovered.weak_bg_fill } else { Color32::TRANSPARENT };
    let stroke = if st.focus_visible { wireframe::stroke(ui, false, true, true, false) } else { Stroke::NONE };
    bordered(egui::Frame::new().inner_margin(Margin::symmetric(8, 5)).corner_radius(5).fill(fill), stroke, 0).show(ui, |ui| {
        ui.add(egui::Label::new(text(ui, label, st.disabled)).extend());
    });
}

fn menu_frame(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    theme::popup_frame(ui).inner_margin(Margin::same(4)).show(ui, |ui| {
        ui.set_min_width(180.0);
        add(ui);
    });
}

fn menu_item_look(ui: &mut Ui, st: &MenuItemState, label: &str, shortcut: Option<&str>) {
    let v = ui.visuals().clone();
    let fill = if st.highlighted && !st.disabled { v.selection.bg_fill } else { Color32::TRANSPARENT };
    let stroke = if st.focus_visible { wireframe::stroke(ui, false, true, true, false) } else { Stroke::NONE };
    bordered(egui::Frame::new().inner_margin(Margin::symmetric(8, 4)).corner_radius(3).fill(fill), stroke, 0).show(ui, |ui| {
        ui.set_width(170.0);
        ui.horizontal(|ui| {
            if let Some(on) = st.checked {
                let (tick, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                if on {
                    bisque_ui::icon::Icon::Check.paint(ui.painter(), tick, 14.0, Stroke::new(1.75, ui.visuals().text_color()));
                }
            }
            ui.add(egui::Label::new(text(ui, label, st.disabled)).extend());
            if shortcut.is_some() || st.expanded.is_some() {
                let to_start = ui.layout().prefer_right_to_left();
                let end = if to_start { egui::Layout::left_to_right(Align::Center) } else { egui::Layout::right_to_left(Align::Center) };
                ui.with_layout(end, |ui| match shortcut {
                    Some(keys) if st.expanded.is_none() => _ = ui.label(RichText::new(keys).weak().small()),
                    _ => {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(8.0, 12.0), Sense::hover());
                        let x = if to_start { -2.0 } else { 2.0 };
                        let points = [(-x, -4.0), (x, 0.0), (-x, 4.0)].map(|(x, y)| r.center() + Vec2::new(x, y));
                        ui.painter().line(points.to_vec(), Stroke::new(1.6, ui.visuals().text_color()));
                    }
                });
            }
        });
    });
}

/// A tooltip's look: the same words as its accessible text.
fn tip_look(ui: &mut Ui, text: &str) {
    theme::popup_frame(ui).inner_margin(Margin::symmetric(8, 4)).show(ui, |ui| {
        ui.label(text);
    });
}

/// How wide the parts of a colour picker are, all of them.
const PICKER: f32 = 220.0;

/// Saturation, brightness, hue and alpha, a field and a swatch. Has an interaction ended with another colour?
fn color_picker(ui: &mut Ui, color: &mut Color) -> bool {
    let area = ColorArea::new("Picked colour", color).show(ui, Vec2::new(PICKER, 130.0), color_area);
    let mut done = area.committed;
    done |= color_slider(ui, Channel::Hue, color);
    done |= color_slider(ui, Channel::Alpha, color);
    ui.horizontal(|ui| {
        // As high as the field, which ends where the parts above end.
        let (side, gap) = (ui.spacing().interact_size.y.max(32.0), 8.0);
        ui.spacing_mut().item_spacing.x = gap;
        ColorSwatch::new(color).show(ui, Vec2::splat(side), |ui, rect, fill| {
            // Under a full colour the white would show around the corners.
            if !fill.is_opaque() {
                checkered(ui, rect);
            }
            ui.painter().rect_filled(rect, COLOR_CORNER, fill);
            // One that is hardly seen on the page has an edge.
            if plain::contrast(fill, ui.visuals().panel_fill) < 1.5 {
                ui.painter().rect_stroke(rect, COLOR_CORNER, ui.visuals().widgets.inactive.bg_stroke, egui::StrokeKind::Inside);
            }
        });
        let field = |ui: &mut Ui, p: &mut TextFieldParts<'_>| _ = plain::text_field(ui, p, PICKER - side - gap);
        done |= ColorField::new("Hex", color).show(ui, field).changed;
    });
    done
}

const COLOR_CORNER: f32 = 6.0;

/// A gradient in the shape that all parts of a picker have.
fn color_ground(ui: &Ui, rect: Rect, columns: u32, rows: u32, color: impl Fn(Pos2) -> Color) {
    ui.painter().add(bisque_ui::color_gradient_rounded(rect, COLOR_CORNER, 1.0 / ui.pixels_per_point(), columns, rows, color));
}

fn color_area(ui: &mut Ui, st: &bisque_ui::ColorAreaState) {
    color_ground(ui, st.rect, 16, 16, |at| st.color_at(at));
    color_thumb(ui, st.thumb, &st.color.with(Channel::Alpha, 1.0), st.focus_visible);
}

fn color_slider(ui: &mut Ui, channel: Channel, color: &mut Color) -> bool {
    let out = ColorSlider::new(channel, color).thumb_inside(true).show(ui, Vec2::new(PICKER, 24.0), |ui, st| {
        let track = st.slider.track;
        if channel == Channel::Alpha {
            checkered(ui, track);
        }
        color_ground(ui, track, 24, 1, |at| st.color_at(at));
        for thumb in &st.slider.thumbs {
            color_thumb(ui, thumb.rect, &st.color_at(thumb.rect.center()).with(Channel::Alpha, 1.0), thumb.focus_visible);
        }
    });
    out.committed
}

/// White in black, to be seen on any colour.
fn color_thumb(ui: &Ui, rect: Rect, color: &Color, ring: bool) {
    let (p, at) = (ui.painter(), rect.center());
    p.circle(at, 8.0, bisque_ui::color32(color), Stroke::new(1.0, Color32::BLACK));
    p.circle_stroke(at, 6.5, Stroke::new(2.0, Color32::WHITE));
    if ring {
        p.circle_stroke(at, 10.0, wireframe::stroke(ui, false, true, true, false));
    }
}

/// A row that can be dragged: paler while it is.
fn drag_row(ui: &mut Ui, text: &str, st: &bisque_ui::DragState) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(204.0, 28.0), Sense::hover());
    let color = if st.dragging || st.disabled { ui.visuals().weak_text_color() } else { ui.visuals().text_color() };
    let stroke = wireframe::stroke(ui, st.hovered, st.focused, st.focus_visible, st.disabled);
    ui.painter().rect(rect.shrink(1.0), 5.0, ui.visuals().faint_bg_color, stroke, egui::StrokeKind::Inside);
    ui.painter().text(rect.left_center() + Vec2::new(10.0, 0.0), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(13.0), color);
}

/// What a transparent colour is shown on: squares of about 6 points, whole ones up to every side.
fn checkered(ui: &Ui, rect: Rect) {
    // A pixel smaller than the colour on it: its white would show around that.
    let rect = rect.shrink(1.0 / ui.pixels_per_point());
    let p = ui.painter();
    p.rect_filled(rect, COLOR_CORNER, Color32::WHITE);
    let count = (rect.size() / 6.0).round().max(Vec2::splat(1.0));
    let size = rect.size() / count;
    let (columns, rows) = (count.x as usize, count.y as usize);
    let corner = COLOR_CORNER as u8;
    for y in 0..rows {
        for x in (y % 2..columns).step_by(2) {
            let (left, right, top, bottom) = (x == 0, x + 1 == columns, y == 0, y + 1 == rows);
            let at = |here: bool| if here { corner } else { 0 };
            let round = CornerRadius { nw: at(left && top), ne: at(right && top), sw: at(left && bottom), se: at(right && bottom) };
            let square = Rect::from_min_size(rect.min + Vec2::new(x as f32, y as f32) * size, size);
            p.rect_filled(square, round, Color32::from_gray(200));
        }
    }
}

fn paint_slider(ui: &mut Ui, st: &SliderState) {
    let v = ui.visuals().clone();
    let p = ui.painter();
    let (a, b) = (st.point_at(0.0), st.point_at(1.0));
    p.line_segment([a, b], Stroke::new(4.0, v.widgets.inactive.bg_fill));
    let (f0, f1) = match st.thumbs.as_slice() {
        [one] => (0.0, one.fraction),
        [first, .., last] => (first.fraction, last.fraction),
        [] => (0.0, 0.0),
    };
    let fill = if st.disabled { v.widgets.noninteractive.bg_stroke.color } else { theme::ACCENT };
    p.line_segment([st.point_at(f0), st.point_at(f1)], Stroke::new(4.0, fill));
    for t in &st.thumbs {
        let ring = wireframe::stroke(ui, t.hovered, t.focused, t.focus_visible, st.disabled);
        let r = if t.dragging { 9.0 } else { 8.0 };
        p.circle(t.rect.center(), r, if st.disabled { v.widgets.noninteractive.weak_bg_fill } else { v.strong_text_color() }, ring);
    }
}

fn paint_bar(ui: &mut Ui, st: &MeterState, indeterminate: bool, now: f64) {
    let v = ui.visuals();
    let p = ui.painter();
    p.rect_filled(st.rect, 5.0, v.widgets.inactive.bg_fill);
    let fill = if st.complete { Color32::from_rgb(70, 170, 90) } else { theme::ACCENT };
    if indeterminate {
        let w = st.rect.width() * 0.3;
        let x = st.rect.left() + ((now * 0.8).fract() as f32) * (st.rect.width() + w) - w;
        let seg = egui::Rect::from_min_max(Pos2::new(x.max(st.rect.left()), st.rect.top()), Pos2::new((x + w).min(st.rect.right()), st.rect.bottom()));
        p.rect_filled(seg, 5.0, fill);
    } else {
        let seg = egui::Rect::from_min_size(st.rect.min, Vec2::new(st.rect.width() * st.fraction as f32, st.rect.height()));
        p.rect_filled(seg, 5.0, fill);
    }
    // The same text a screen reader gets.
    if let Some(text) = &st.text {
        ui.label(text);
    }
}
