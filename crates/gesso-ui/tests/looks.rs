//! What is copied into apps: it can be used and read, keeps its size, and says nothing twice.

use bisque_test::{Lint, User};
use bisque_ui::core::toggle::Checked;
use bisque_ui::core::{Date, DateRange};
use bisque_ui::plain::contrast;
use bisque_ui::{
    Accordion, Autocomplete, Button, ButtonState, Calendar, CalendarDay, Checkbox, CheckboxState, CodeField, Collection, Color, Column, Combobox, ControlState,
    DateField, DatePicker, DateRangePicker, Dialog, Disclosure, Expanded, Grid, Item, Link, ListBox, ListOptionState, Locale, MenuButton, MenuItemState,
    Menubar, Meter, NumberField, Orientation, Priority, ProgressBar, RadioGroup, RadioState, Select, SelectState, Selection, Separator, Slider, Sort, Switch,
    TabState, Tabs, TagGroup, TextField, ToastOptions, Toasts, ToggleButton, ToggleGroup, ToggleState, Tooltip, Tree, TreeData, TreeNode,
};
use egui::accesskit::Role;
use egui::{vec2, Key, Modifiers, Rect, Theme as Mode, Ui, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use gesso_ui::menu::{check_item, item, radio_item, separator, submenu};
use gesso_ui::{
    accordion, autocomplete, bar_menu, button, calendar, calendar_range, card, checkbox, code_field, color_picker, combobox, date_field, date_picker,
    date_range_picker, dialog, disclosure, grid, link, list_box, menu_button, menubar, meter, number_field, progress, radio_group, select, slider, switch,
    tabs, tag_group, text_field, theme, toasts, toggle, toggle_group, tooltip, tree, Size, Theme, Variant,
};

struct S {
    log: Vec<Variant>,
    on: bool,
    name: String,
    find: String,
    secret: String,
    seen: bool,
    fruits: Collection<u32>,
    fruit: Option<u32>,
}

impl Default for S {
    fn default() -> Self {
        Self {
            log: Vec::new(),
            on: false,
            name: String::new(),
            find: "figs".into(),
            secret: "open".into(),
            seen: false,
            fruits: Collection::new((1..).zip(["Apple", "Fig", "Pear"]).map(|(k, n)| Item::new(k, n)).collect()),
            fruit: None,
        }
    }
}

fn scene(ui: &mut Ui, s: &mut S) {
    ui.spacing_mut().item_spacing.y = 10.0;
    for variant in Variant::ALL {
        if button(ui, Button::new(format!("{variant:?}")), variant).pressed.is_some() {
            s.log.push(variant);
        }
    }
    button(ui, Button::new("Small one"), Variant::Outline.size(Size::Small));
    button(ui, Button::new("Off").disabled(true), Variant::Primary);
    button(ui, Button::new("Working").busy(true), Variant::Primary);
    checkbox(ui, Checkbox::new(&mut s.on, "I agree"));
    text_field(ui, TextField::new("Name", &mut s.name).description("As on your card."));
    text_field(ui, TextField::new("Find", &mut s.find).search());
    text_field(ui, TextField::new("Secret", &mut s.secret).password(&mut s.seen).invalid(true).description("Too short."));
    select(ui, Select::single("Fruit", &s.fruits, &mut s.fruit));
}

fn user() -> User<'static, S> {
    let h = Harness::builder().with_size(vec2(400.0, 900.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, S::default());
    bisque_ui::install(&h.ctx);
    theme::install(&h.ctx, Theme::default());
    let mut u = User::new(h);
    u.settle();
    u
}

#[test]
fn all_can_be_used() {
    let mut u = user();
    u.click("Destructive");
    u.click("Off");
    u.click("I agree");
    u.tab_to("Name");
    u.type_text("Ada");
    u.click("Fruit");
    u.click("Fig");
    let s = u.state();
    assert_eq!((s.log.as_slice(), s.on, s.name.as_str(), s.fruit), ([Variant::Destructive].as_slice(), true, "Ada", Some(2)));
}

#[test]
fn it_is_accessible_and_says_nothing_twice() {
    for mode in [Mode::Dark, Mode::Light] {
        let mut u = user();
        u.harness().ctx.set_theme(mode);
        u.settle();
        Lint::default().target_size(24.0).assert(&u.root().accesskit_node());
        for label in ["Primary", "I agree", "Name", "As on your card.", "Fruit"] {
            assert_eq!(u.query_all_by_role(Role::Label).filter(|n| n.accesskit_node().value().as_deref() == Some(label)).count(), 0, "{label}");
        }
    }
}

#[test]
fn what_is_written_and_what_has_an_edge_can_be_seen() {
    for theme in [Theme::default(), Theme::blue()] {
        for (mode, c) in [("light", theme.light), ("dark", theme.dark)] {
            let texts = [
                ("page", c.background, c.foreground),
                ("popover", c.popover, c.popover_foreground),
                ("primary", c.primary, c.primary_foreground),
                ("secondary", c.secondary, c.secondary_foreground),
                ("muted", c.muted, c.muted_foreground),
                ("muted on the page", c.background, c.muted_foreground),
                ("accent", c.accent, c.accent_foreground),
                ("destructive", c.destructive, c.destructive_foreground),
                ("an error", c.background, c.destructive),
            ];
            for (what, surface, ink) in texts {
                assert!(contrast(surface, ink) >= 4.5, "{mode} {what}: {:.2}", contrast(surface, ink));
            }
            for (what, line) in [("the edge of a field", c.input), ("the ring", c.ring)] {
                assert!(contrast(c.background, line) >= 3.0, "{mode} {what}: {:.2}", contrast(c.background, line));
            }
        }
    }
}

/// Radios, a switch, tabs and menus.
struct More {
    size: Option<u32>,
    on: bool,
    tab: Option<u32>,
    wrap: bool,
    zoom: u32,
    done: Vec<&'static str>,
}

fn items(names: [&str; 3]) -> Vec<Item<u32>> {
    (1..).zip(names).map(|(k, n)| Item::new(k, n)).collect()
}

fn more(ui: &mut Ui, s: &mut More) {
    ui.spacing_mut().item_spacing.y = 10.0;
    let sizes = items(["Small", "Medium", "Large"]);
    radio_group(ui, RadioGroup::new("Shirt", &sizes, &mut s.size).orientation(Orientation::Horizontal).description("It shrinks."));
    switch(ui, Switch::new(&mut s.on, "Wi-Fi"));
    tabs(ui, Tabs::new("Settings", &mut s.tab), &items(["Account", "Alerts", "Billing"])).panel(ui, |ui, k| ui.label(format!("Panel {k}")));
    menubar(ui, Menubar::new("Editor"), |ui, bar| {
        bar_menu(ui, bar, "Page", |ui, menu| {
            if item(ui, menu, "New page", "Ctrl+N") {
                s.done.push("new");
            }
            separator(ui, menu);
            submenu(ui, menu, "Send to", |ui, menu| {
                if item(ui, menu, "Printer", "") {
                    s.done.push("print");
                }
            });
        });
    });
    menu_button(ui, MenuButton::new("Look"), Variant::Outline, |ui, menu| {
        check_item(ui, menu, &mut s.wrap, "Wrap lines");
        radio_item(ui, menu, &mut s.zoom, 150, "Larger");
    });
}

fn more_user(width: f32) -> User<'static, More> {
    let state = More { size: None, on: false, tab: Some(1), wrap: false, zoom: 100, done: Vec::new() };
    let h = Harness::builder().with_size(vec2(width, 700.0)).with_step_dt(1.0 / 60.0).build_ui_state(more, state);
    bisque_ui::install(&h.ctx);
    theme::install(&h.ctx, Theme::default());
    let mut u = User::new(h);
    u.settle();
    u
}

#[test]
fn choices_tabs_and_menus_can_be_used() {
    let mut u = more_user(400.0);
    u.click("Medium");
    u.click("Wi-Fi");
    u.click("Alerts");
    u.click("Page");
    u.click("New page");
    u.click("Look");
    u.click("Wrap lines");
    u.settle();
    if u.query_all_by(|n| n.label().as_deref() == Some("Larger")).next().is_none() {
        u.click("Look");
    }
    u.click("Larger");
    let s = u.state();
    assert_eq!((s.size, s.on, s.tab, s.wrap, s.zoom), (Some(2), true, Some(2), true, 150));
    assert_eq!(s.done, ["new"]);
}

#[test]
fn choices_tabs_and_menus_are_accessible() {
    for mode in [Mode::Dark, Mode::Light] {
        for open in [None, Some("Page"), Some("Look")] {
            let mut u = more_user(400.0);
            u.harness().ctx.set_theme(mode);
            open.iter().for_each(|name| u.click(name));
            u.settle();
            Lint::default().target_size(24.0).assert(&u.root().accesskit_node());
            for label in ["Shirt", "It shrinks.", "Wi-Fi", "Alerts", "New page", "Ctrl+N"] {
                assert_eq!(u.query_all_by_role(Role::Label).filter(|n| n.accesskit_node().value().as_deref() == Some(label)).count(), 0, "{label}");
            }
        }
    }
}

/// The rows of a menu are as wide as each other, with room between a name and its shortcut; radios are in a row if there is
/// room, and one below the other if not; tabs go on in the next line.
#[test]
fn choices_tabs_and_menus_have_room() {
    let rect = |u: &User<'_, More>, name: &str| {
        let found = u.query_all_by(|n| n.label().as_deref() == Some(name)).map(|n| n.rect()).next();
        found.unwrap_or_else(|| panic!("{name}"))
    };
    for tag in ["en-US", "ar-EG"] {
        for width in [170.0, 400.0] {
            let mut u = more_user(width);
            bisque_ui::set_locale(&u.harness().ctx, Locale::new(tag));
            u.settle();
            let (first, last) = (rect(&u, "Small"), rect(&u, "Large"));
            assert_eq!(first.top() == last.top(), width > 200.0, "{tag} {width}: {first:?} {last:?}");
            assert_eq!(rect(&u, "Account").top() == rect(&u, "Billing").top(), width > 200.0, "{tag} {width}");
            for name in ["Small", "Large", "Wi-Fi", "Account", "Billing", "Page", "Look"] {
                let r = rect(&u, name);
                assert!(r.left() >= -0.5 && r.right() <= width + 0.5, "{tag} {width}: {name} {r:?}");
            }
            u.click("Page");
            u.settle();
            let (one, two) = (rect(&u, "New page"), rect(&u, "Send to"));
            assert_eq!((one.width(), one.height()), (two.width(), two.height()), "{tag} {width}");
        }
    }
}

#[test]
fn no_state_of_a_choice_a_tab_or_an_item_changes_the_size() {
    let on = ControlState { hovered: true, pressed: true, focused: true, focus_visible: true, disabled: false };
    let off = ControlState { disabled: true, ..ControlState::default() };
    let controls = [ControlState::default(), on, off];
    let same = |what: &str, sizes: Vec<Vec2>| assert!(sizes.iter().all(|s| *s == sizes[0] && s.y >= 24.0), "{what}: {sizes:?}");
    let each = |paint: &dyn Fn(&mut Ui, ControlState, bool) -> Rect| {
        controls.iter().flat_map(|c| [false, true].map(|chosen| size(|ui| paint(ui, *c, chosen)))).collect::<Vec<_>>()
    };
    same("radio", each(&|ui, control, checked| gesso_ui::radio::paint(ui, &RadioState { checked, control, ..RadioState::default() }, "Fig")));
    same("switch", each(&|ui, control, on| gesso_ui::switch::paint(ui, &ToggleState { on, control, ..ToggleState::default() }, "Fig")));
    same("tab", each(&|ui, control, selected| gesso_ui::tabs::paint(ui, &TabState { selected, control }, "Fig")));
    let item = |ui: &mut Ui, c: ControlState, checked: bool| {
        let state =
            MenuItemState { highlighted: c.hovered, focus_visible: c.focus_visible, disabled: c.disabled, checked: Some(checked), ..Default::default() };
        gesso_ui::menu::paint(ui, &state, "Fig", "")
    };
    same("item", each(&item));
}

/// What floats, what opens, and how much of something there is.
struct Floats {
    dialog: bool,
    toasts: Toasts<()>,
    open: Vec<u32>,
    details: bool,
    volume: f64,
    log: Vec<&'static str>,
}

fn floats(ui: &mut Ui, s: &mut Floats) {
    let ctx = ui.ctx().clone();
    ui.spacing_mut().item_spacing.y = 10.0;
    let out = button(ui, Button::new("Delete"), Variant::Destructive);
    s.dialog |= out.pressed.is_some();
    tooltip(&out.response, Tooltip::new("It is gone then"));
    dialog(&ctx, Dialog::alert("ask", &mut s.dialog).trigger(&out.response), "Delete it?", |ui, d| {
        gesso_ui::dialog::text(ui, d, "This can't be undone.");
        ui.horizontal_wrapped(|ui| {
            gesso_ui::dialog::cancel(ui, d, "Keep it");
            if gesso_ui::dialog::close(ui, d, "Yes, delete", Variant::Destructive) {
                s.log.push("deleted");
            }
        });
    });
    if button(ui, Button::new("Save"), Variant::Primary).pressed.is_some() {
        s.toasts.add(&ctx, "Saved", (), ToastOptions::default());
        s.toasts.add(&ctx, "Not sent", (), ToastOptions { priority: Priority::High, ..ToastOptions::default() });
    }
    accordion(ui, Accordion::new("Questions", &mut s.open), &items(["One", "Two", "Three"]), |ui, k| ui.label(format!("Answer {k}")));
    disclosure(ui, Disclosure::new("Details", &mut s.details), |ui| ui.label("Two shirts"));
    slider(ui, Slider::single("Volume", &mut s.volume));
    progress(ui, ProgressBar::new("Upload", Some(s.volume)));
    progress(ui, ProgressBar::new("Search", None));
    meter(ui, Meter::new("Disk", 86.0));
    gesso_ui::separator(ui, Separator::new());
    if link(ui, Link::new("Read more")).followed.is_some() {
        s.log.push("read");
    }
    card(ui, |ui| gesso_ui::card::title(ui, "Your plan"));
    toasts(&ctx, &mut s.toasts);
}

fn floats_user(width: f32) -> User<'static, Floats> {
    let state = Floats { dialog: false, toasts: Toasts::new("toasts", 3), open: Vec::new(), details: false, volume: 40.0, log: Vec::new() };
    let h = Harness::builder().with_size(vec2(width, 900.0)).with_step_dt(1.0 / 60.0).build_ui_state(floats, state);
    bisque_ui::install(&h.ctx);
    theme::install(&h.ctx, Theme::default());
    let mut u = User::new(h);
    u.settle();
    u
}

#[test]
fn dialogs_toasts_and_what_opens_can_be_used() {
    let mut u = floats_user(400.0);
    u.click("Two");
    u.settle();
    assert!(u.exists("Answer 2"));
    u.click("Details");
    u.settle();
    assert!(u.exists("Two shirts"));
    u.click("Read more");
    u.tab_to("Volume");
    u.key(Key::ArrowRight);
    u.click("Delete");
    u.settle();
    assert!(u.exists("Delete it?"));
    u.click("Yes, delete");
    u.settle();
    let s = u.state();
    assert_eq!((s.dialog, s.open.as_slice(), s.details, s.volume), (false, [2].as_slice(), true, 41.0));
    assert_eq!(s.log, ["read", "deleted"]);
    u.click("Save");
    u.settle();
    assert_eq!(u.state().toasts.visible().len(), 2);
    // Each of them has one.
    let close = u.query_all_by(|n| n.label().as_deref() == Some("Close")).map(|n| n.rect().center()).next();
    u.click_at(close.expect("a cross"));
    u.settle();
    assert_eq!(u.state().toasts.visible().len(), 1);
}

#[test]
fn dialogs_toasts_and_what_opens_are_accessible() {
    for mode in [Mode::Dark, Mode::Light] {
        for open in [None, Some("Delete"), Some("Save"), Some("Two")] {
            let mut u = floats_user(400.0);
            u.harness().ctx.set_theme(mode);
            open.iter().for_each(|name| u.click(name));
            u.settle();
            Lint::default().target_size(24.0).assert(&u.root().accesskit_node());
            for label in ["Volume", "Upload", "40%", "Disk", "Two", "Read more", "Saved"] {
                assert_eq!(u.query_all_by_role(Role::Label).filter(|n| n.accesskit_node().value().as_deref() == Some(label)).count(), 0, "{label}");
            }
        }
    }
}

/// In 200 and 400 points, both directions: nothing sticks out, also not a dialog and its buttons.
#[test]
fn dialogs_and_what_opens_have_room() {
    for tag in ["en-US", "ar-EG"] {
        for width in [200.0, 400.0] {
            for open in ["Two", "Delete"] {
                let mut u = floats_user(width);
                bisque_ui::set_locale(&u.harness().ctx, Locale::new(tag));
                u.click(open);
                u.settle();
                for name in ["Delete", "One", "Details", "Volume", "Upload", "Disk", "Read more", "Delete it?", "Keep it", "Yes, delete"] {
                    // (A group for screen readers only has no place.)
                    for r in u.query_all_by(|n| n.label().as_deref() == Some(name) && n.raw_bounds().is_some()).map(|n| n.rect()) {
                        assert!(r.left() >= -0.5 && r.right() <= width + 0.5, "{tag} {width} {open}: {name} {r:?}");
                        // (The dialog has the name of its title.)
                        assert!(name == "Delete it?" || r.height() < 60.0, "{tag} {width} {open}: {name} is squeezed: {r:?}");
                    }
                }
            }
        }
    }
}

/// What opens is close below its name, in an accordion as in a disclosure, and its parts have room between them.
#[test]
fn what_opens_is_close_below_its_name() {
    let mut h = Harness::builder().with_size(vec2(300.0, 400.0)).build_ui(|ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        let panel = |ui: &mut Ui, first: &str, second: &str| {
            ui.label(first);
            ui.label(second);
        };
        let named = items(["One", "Two", "Three"]);
        accordion(ui, Accordion::new("Questions", &mut vec![1]), &named, |ui, _| panel(ui, "A", "B"));
        disclosure(ui, Disclosure::new("Details", &mut true), |ui| panel(ui, "C", "D"));
    });
    h.run();
    let rect = |name: &str| {
        let found = h.query_all_by(|n| n.label().as_deref() == Some(name) || n.value().as_deref() == Some(name));
        let found = found.filter(|n| n.accesskit_node().raw_bounds().is_some()).map(|n| n.rect());
        found.min_by(|a, b| a.height().total_cmp(&b.height())).unwrap_or_else(|| panic!("{name}"))
    };
    for (name, first, second) in [("One", "A", "B"), ("Details", "C", "D")] {
        assert!((rect(first).top() - rect(name).bottom() - 6.0).abs() < 1.0, "{name}: {:?} {:?}", rect(name), rect(first));
        assert!((rect(second).top() - rect(first).bottom() - 10.0).abs() < 1.0, "{name}: {:?} {:?}", rect(first), rect(second));
    }
}

/// Lists, what is chosen from them, numbers and codes.
struct Lists {
    fruits: Collection<u32>,
    fruit: Option<u32>,
    several: Selection<u32>,
    typed: String,
    listed: Option<u32>,
    files: TreeData<u32>,
    open: Expanded<u32>,
    file: Option<u32>,
    copies: Option<f64>,
    code: String,
    bold: bool,
    side: Option<u32>,
    columns: [Column; 2],
    sort: Option<Sort>,
}

impl Default for Lists {
    fn default() -> Self {
        Self {
            fruits: Collection::new(items(["Apple", "Fig", "Pear"])),
            fruit: None,
            several: Selection::from_keys([1]),
            typed: String::new(),
            listed: None,
            files: TreeData::new([TreeNode::new(1, "Work").children([TreeNode::new(2, "Plan")]), TreeNode::new(3, "Readme")]),
            open: Expanded::from_keys([]),
            file: None,
            copies: Some(2.0),
            code: String::new(),
            bold: false,
            side: None,
            columns: [Column::new("Name").sortable(true), Column::new("Size").width(60.0)],
            sort: None,
        }
    }
}

fn lists(ui: &mut Ui, s: &mut Lists) {
    ui.spacing_mut().item_spacing.y = 10.0;
    combobox(ui, Combobox::new("One fruit", &s.fruits, &mut s.fruit));
    combobox(ui, Combobox::multiple("Several", &s.fruits, &mut s.several));
    autocomplete(ui, Autocomplete::new("Any", &s.fruits, &mut s.typed).description("Or type."));
    number_field(ui, NumberField::new("Copies", &mut s.copies));
    code_field(ui, CodeField::new("Code", &mut s.code, 6));
    toggle(ui, ToggleButton::new(&mut s.bold, "Bold"));
    toggle_group(ui, ToggleGroup::one("Side", &items(["Left", "Middle", "Right"]), &mut s.side));
    tag_group(ui, TagGroup::new("Tags", &Collection::new(items(["Red", "Green", "Blue"]))).removable(true));
    list_box(ui, ListBox::single("List", &Collection::new(items(["Ash", "Oak", "Elm"])), &mut s.listed));
    tree(ui, Tree::single("Files", &s.files, &mut s.open, &mut s.file));
    let rows = Collection::new(items(["Mon", "Tue", "Wed"]));
    grid(ui, Grid::action("Days", &s.columns, &rows).sort(&mut s.sort), |row, column| if column == 0 { row.label.clone() } else { format!("{} h", row.key) });
}

fn lists_user(width: f32) -> User<'static, Lists> {
    let h = Harness::builder().with_size(vec2(width, 1300.0)).with_step_dt(1.0 / 60.0).build_ui_state(lists, Lists::default());
    bisque_ui::install(&h.ctx);
    theme::install(&h.ctx, Theme::default());
    let mut u = User::new(h);
    u.settle();
    u
}

#[test]
fn lists_and_fields_can_be_used() {
    let mut u = lists_user(400.0);
    u.tab_to("One fruit");
    u.type_text("fi");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.settle();
    u.tab_to("Any");
    u.type_text("Plum");
    u.key(Key::Escape);
    u.tab_to("Copies");
    u.key(Key::ArrowUp);
    u.tab_to("Code");
    u.type_text("12");
    u.click("Bold");
    u.click("Middle");
    u.click("Oak");
    u.click("Readme");
    u.click("Name");
    u.settle();
    let s = u.state();
    assert_eq!((s.fruit, s.typed.as_str(), s.copies, s.code.as_str()), (Some(2), "Plum", Some(3.0), "12"));
    assert_eq!((s.bold, s.side, s.listed, s.file, s.sort.is_some()), (true, Some(2), Some(2), Some(3), true));
}

/// A field whose identity changed would lose its focus and what is typed in it.
#[test]
fn what_opens_leaves_the_other_fields_as_they_are() {
    let names = ["One fruit", "Several", "Any", "Copies", "Code", "Bold", "Red", "Oak", "Readme", "Days"];
    let ids = |u: &User<'_, Lists>| {
        let of = |name: &str| u.query_all_by(|n| n.label().as_deref() == Some(name) && n.raw_bounds().is_some()).map(|n| n.accesskit_node().locate().0).next();
        names.map(|name| (name, of(name)))
    };
    let mut u = lists_user(400.0);
    let before = ids(&u);
    assert!(before.iter().all(|(_, id)| id.is_some()), "{before:?}");
    for name in ["One fruit", "Several", "Any"] {
        u.tab_to(name);
        u.key(Key::ArrowDown);
        u.settle();
        assert!(u.exists("Pear"), "{name} is open");
        assert_eq!(ids(&u), before, "{name} is open");
        u.key(Key::Escape);
        u.settle();
        assert_eq!(ids(&u), before, "{name} is closed again");
    }
}

#[test]
fn lists_and_fields_are_accessible() {
    for mode in [Mode::Dark, Mode::Light] {
        let mut u = lists_user(400.0);
        u.harness().ctx.set_theme(mode);
        u.settle();
        Lint::default().target_size(24.0).assert(&u.root().accesskit_node());
        for label in ["One fruit", "Or type.", "Copies", "Code", "Bold", "Red", "Oak", "Readme"] {
            assert_eq!(u.query_all_by_role(Role::Label).filter(|n| n.accesskit_node().value().as_deref() == Some(label)).count(), 0, "{label}");
        }
    }
}

/// In 170 and 400 points, both directions, nothing sticks out; toggles are in a row if there is room.
#[test]
fn lists_and_fields_have_room() {
    let of = ["One fruit", "Several", "Any", "Copies", "Code", "Bold", "Left", "Right", "Red", "Blue", "Oak", "Readme", "Days"];
    for tag in ["en-US", "ar-EG"] {
        for width in [170.0, 400.0] {
            let mut u = lists_user(width);
            bisque_ui::set_locale(&u.harness().ctx, Locale::new(tag));
            u.settle();
            let rect = |name: &str| u.query_all_by(|n| n.label().as_deref() == Some(name) && n.raw_bounds().is_some()).map(|n| n.rect()).collect::<Vec<_>>();
            for name in of {
                assert!(!rect(name).is_empty(), "{name}");
                for r in rect(name) {
                    assert!(r.left() >= -0.5 && r.right() <= width + 0.5, "{tag} {width}: {name} {r:?}");
                }
            }
            assert_eq!(rect("Left")[0].top() == rect("Right")[0].top(), width > 200.0, "{tag} {width}");
        }
    }
}

/// Also in the dark, where a card is hardly lighter than the page.
#[test]
fn a_button_under_the_pointer_is_seen_on_the_page_and_on_a_card() {
    for mode in [Mode::Dark, Mode::Light] {
        for variant in Variant::ALL {
            let fill = |hovered: bool, pressed: bool| {
                let state = ButtonState { hovered, pressed, ..ButtonState::default() };
                let mut h = Harness::builder().with_size(vec2(200.0, 60.0)).build_ui(move |ui| {
                    gesso_ui::button::paint(ui, &state, "Fig", variant);
                });
                theme::install(&h.ctx, Theme::default());
                h.ctx.set_theme(mode);
                h.run();
                let shapes = &h.output().shapes;
                // The last one: the page is painted before it.
                shapes.iter().rev().find_map(|s| if let egui::Shape::Rect(r) = &s.shape { Some(r.fill) } else { None }).expect("a surface")
            };
            let colors = if mode == Mode::Dark { Theme::default().dark } else { Theme::default().light };
            let (rest, over, down) = (fill(false, false), fill(true, false), fill(true, true));
            let apart = |a: egui::Color32, b: egui::Color32| (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap_or(0);
            // Without a surface of its own, what is behind it is what it was.
            let bare = matches!(variant, Variant::Outline | Variant::Ghost);
            let (before, least) = if bare { (vec![colors.background, colors.popover], 12) } else { (vec![rest], 8) };
            for b in before {
                assert!(apart(b, over) >= least, "{mode:?} {variant:?}: {b:?} {over:?}");
            }
            assert!(apart(over, down) >= 8, "{mode:?} {variant:?}: {over:?} {down:?}");
        }
    }
}

#[test]
fn no_state_of_a_toggle_or_a_tag_changes_the_size() {
    let on = ControlState { hovered: true, pressed: true, focused: true, focus_visible: true, disabled: false };
    let states = [ControlState::default(), on, ControlState { disabled: true, ..ControlState::default() }];
    let toggles: Vec<Vec2> = states
        .iter()
        .flat_map(|c| [false, true].map(|on| size(|ui| gesso_ui::toggle::paint(ui, &ToggleState { on, control: *c, ..ToggleState::default() }, "Fig"))))
        .collect();
    assert!(toggles.iter().all(|s| *s == toggles[0] && s.y >= 24.0), "{toggles:?}");
    let place = |mut chosen: Option<u32>| {
        let mut h = Harness::builder().with_size(vec2(300.0, 100.0)).build_ui(move |ui| {
            tag_group(ui, TagGroup::single("Tags", &Collection::new(items(["Red", "Green", "Blue"])), &mut chosen));
        });
        h.run();
        h.get_by_label("Green").rect()
    };
    assert_eq!(place(None), place(Some(1)));
}

/// Calendars, dates and colours.
struct Days {
    day: Option<Date>,
    stay: Option<DateRange>,
    typed: Option<Date>,
    picked: Option<Date>,
    trip: Option<DateRange>,
    color: Color,
}

fn december(day: u8) -> Date {
    Date::new(2026, 12, day).expect("a day")
}

impl Default for Days {
    fn default() -> Self {
        let trip = Some(DateRange::new(december(15), december(18)));
        let color = Color::parse_hex("#2f6fed").expect("a colour");
        Self { day: Some(december(9)), stay: trip, typed: None, picked: Some(december(9)), trip, color }
    }
}

fn dates(ui: &mut Ui, s: &mut Days) {
    let today = december(11);
    ui.spacing_mut().item_spacing.y = 10.0;
    calendar(ui, Calendar::new("Day", &mut s.day, today));
    calendar_range(ui, Calendar::range("Stay", &mut s.stay, today));
    date_field(ui, DateField::new("Born", &mut s.typed, today).description("As in your passport."));
    date_field(ui, DateField::new("Late", &mut Date::new(2027, 5, 1), today).max(today));
    date_picker(ui, DatePicker::new("Meeting", &mut s.picked, today));
    date_range_picker(ui, DateRangePicker::new("Trip", &mut s.trip, today));
    color_picker(ui, ["Colour", "Hex code"], &mut s.color, true);
}

fn dates_user(width: f32) -> User<'static, Days> {
    let h = Harness::builder().with_size(vec2(width, 1500.0)).with_step_dt(1.0 / 60.0).build_ui_state(dates, Days::default());
    bisque_ui::install(&h.ctx);
    theme::install(&h.ctx, Theme::default());
    let mut u = User::new(h);
    u.settle();
    u
}

/// Where the grids of days are, the first one first.
fn grids(u: &User<'_, Days>) -> Vec<Rect> {
    u.query_all_by_role(Role::Grid).filter(|n| n.accesskit_node().raw_bounds().is_some()).map(|n| n.rect()).collect()
}

#[test]
fn dates_and_colours_can_be_chosen() {
    let mut u = dates_user(400.0);
    // The 10th is right of the 9th.
    let day = |u: &User<'_, Days>, name: &str| u.query_all_by(|n| n.label().is_some_and(|l| l.contains(name))).map(|n| n.rect().center()).next();
    let tenth = day(&u, "December 10").expect("the 10th");
    u.click_at(tenth);
    u.settle();
    assert_eq!(u.state().day, Some(december(10)));
    let before = u.state().color;
    u.tab_to("Hue");
    u.key(Key::ArrowRight);
    u.settle();
    assert_ne!(u.state().color, before);
    u.tab_to("Hex code");
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("ff0000ff");
    u.key(Key::Enter);
    u.settle();
    assert_eq!(u.state().color.hex().to_uppercase(), "#FF0000");
}

#[test]
fn dates_and_colours_are_accessible() {
    for mode in [Mode::Dark, Mode::Light] {
        let mut u = dates_user(400.0);
        u.harness().ctx.set_theme(mode);
        u.settle();
        Lint::default().target_size(24.0).assert(&u.root().accesskit_node());
        for label in ["Born", "As in your passport.", "Meeting", "Trip", "Hex code"] {
            assert_eq!(u.query_all_by_role(Role::Label).filter(|n| n.accesskit_node().value().as_deref() == Some(label)).count(), 0, "{label}");
        }
    }
}

/// In 220 and 400 points, both directions, no calendar and no field sticks out.
#[test]
fn dates_and_colours_have_room() {
    for tag in ["en-US", "ar-EG"] {
        for width in [220.0, 400.0] {
            let mut u = dates_user(width);
            bisque_ui::set_locale(&u.harness().ctx, Locale::new(tag));
            u.settle();
            let all = grids(&u);
            assert_eq!(all.len(), 2, "{tag} {width}");
            let named = |name: &str| u.query_all_by(|n| n.label().as_deref() == Some(name) && n.raw_bounds().is_some()).map(|n| n.rect()).collect::<Vec<_>>();
            for name in ["Born", "Meeting", "Trip", "Colour", "Hex code"] {
                assert!(!named(name).is_empty(), "{name}");
                for r in named(name).iter().chain(&all) {
                    assert!(r.left() >= -0.5 && r.right() <= width + 0.5, "{tag} {width}: {name} {r:?}");
                }
            }
        }
    }
}

/// A day that is chosen, one under the pointer, one in a range and one of today differ in what is painted; none is another size.
#[test]
fn a_day_shows_what_it_is() {
    let base = CalendarDay {
        date: december(9),
        outside: false,
        today: false,
        selected: false,
        in_range: false,
        range_start: false,
        range_end: false,
        preview: false,
        unavailable: false,
        disabled: false,
        active: false,
        focus_visible: false,
        hovered: false,
        pressed: false,
    };
    let days = [
        base,
        CalendarDay { today: true, ..base },
        CalendarDay { selected: true, ..base },
        CalendarDay { hovered: true, ..base },
        CalendarDay { in_range: true, selected: true, ..base },
        CalendarDay { disabled: true, ..base },
        CalendarDay { focus_visible: true, ..base },
    ];
    let painted = days.map(|day| {
        let mut h = Harness::builder().with_size(vec2(60.0, 60.0)).build_ui(move |ui| gesso_ui::date::day(ui, &day));
        h.run();
        format!("{:?}", h.output().shapes.iter().map(|s| &s.shape).collect::<Vec<_>>())
    });
    for (i, a) in painted.iter().enumerate() {
        for (k, b) in painted.iter().enumerate().skip(i + 1) {
            assert_ne!(a, b, "{i} and {k}");
        }
    }
}

/// As much of the bar is dark as is done, from the side where reading begins; never less than round, never more than all.
#[test]
fn a_bar_is_as_long_as_what_is_done() {
    for (tag, rtl) in [("en-US", false), ("ar-EG", true)] {
        for (value, part) in [(0.0, 0.0), (0.1, 0.04), (50.0, 0.5), (100.0, 1.0)] {
            let mut h = Harness::builder().with_size(vec2(200.0, 60.0)).build_ui(move |ui| {
                bisque_ui::set_locale(ui.ctx(), Locale::new(tag));
                ui.spacing_mut().text_edit_width = 160.0;
                progress(ui, ProgressBar::new("Upload", Some(value)));
            });
            h.run();
            let bars: Vec<Rect> = h
                .output()
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.rect.height() == 8.0 => Some(r.rect),
                    _ => None,
                })
                .collect();
            let done = bars.get(1).map_or(0.0, |r| r.width() / bars[0].width());
            assert!((done - part).abs() < 0.02, "{tag} {value}: {done} of {bars:?}");
            if let Some(done) = bars.get(1) {
                let starts = if rtl { done.right() == bars[0].right() } else { done.left() == bars[0].left() };
                assert!(starts, "{tag} {value}: {bars:?}");
            }
        }
    }
}

fn size(paint: impl Fn(&mut Ui) -> Rect) -> Vec2 {
    let shown = std::cell::Cell::new(Vec2::ZERO);
    let mut h = Harness::builder().with_size(vec2(400.0, 100.0)).build_ui(|ui| shown.set(paint(ui).size()));
    h.run();
    drop(h);
    shown.get()
}

#[test]
fn no_state_changes_the_size() {
    let states = [
        ButtonState::default(),
        ButtonState { hovered: true, ..ButtonState::default() },
        ButtonState { pressed: true, focused: true, focus_visible: true, ..ButtonState::default() },
        ButtonState { disabled: true, ..ButtonState::default() },
        ButtonState { busy: true, ..ButtonState::default() },
    ];
    for variant in Variant::ALL {
        for (step, height) in [(Size::Small, 28.0), (Size::Medium, 32.0), (Size::Large, 36.0)] {
            let all = states.map(|s| size(|ui| gesso_ui::button::paint(ui, &s, "Save", variant.size(step))));
            assert!(all.iter().all(|s| *s == all[0] && s.y == height), "{variant:?} {step:?}: {all:?}");
        }
    }
    let boxes = [Checked::False, Checked::True, Checked::Mixed].map(|checked| {
        let state = CheckboxState { checked, hovered: checked == Checked::True, focus_visible: checked == Checked::Mixed, ..CheckboxState::default() };
        size(|ui| gesso_ui::checkbox::paint(ui, &state, "Cheese"))
    });
    assert!(boxes.iter().all(|s| *s == boxes[0]), "{boxes:?}");
    let rows = [false, true].map(|b| {
        let state = ListOptionState { active: b, selected: b, focus_visible: b, ..ListOptionState::default() };
        size(|ui| gesso_ui::select::option(ui, &state, "Fig"))
    });
    assert_eq!(rows[0], rows[1]);
    let button = |state: SelectState| size(|ui| gesso_ui::select::trigger(ui, &state, 200.0));
    assert_eq!(
        button(SelectState { text: "A".into(), ..SelectState::default() }),
        button(SelectState { text: "A long name ".repeat(9), ..SelectState::default() })
    );
}

#[test]
fn it_stays_in_a_narrow_window_and_right_to_left() {
    for tag in ["en-US", "ar-EG"] {
        for width in [200.0, 400.0] {
            let mut u = user();
            bisque_ui::set_locale(&u.harness().ctx, Locale::new(tag));
            u.harness().set_size(vec2(width, 900.0));
            u.settle();
            u.frames(2);
            for node in u.query_all_by(|n| {
                matches!(n.role(), Role::Button | Role::CheckBox | Role::TextInput | Role::SearchInput | Role::PasswordInput | Role::ComboBox)
            }) {
                let r = node.rect();
                assert!(r.left() >= -0.5 && r.right() <= width + 0.5, "{tag} {width}: {:?} {r:?}", node.accesskit_node().label());
            }
        }
    }
}

/// In a row that wraps, one after the other: no button is squeezed into the rest of a line.
#[test]
fn a_row_of_buttons_goes_on_in_the_next_line() {
    let mut on = false;
    let mut h = Harness::builder().with_size(vec2(230.0, 400.0)).build_ui(|ui| {
        ui.horizontal_wrapped(|ui| {
            for variant in Variant::ALL {
                button(ui, Button::new(format!("{variant:?}")), variant);
            }
            checkbox(ui, Checkbox::new(&mut on, "Tell me about it"));
        });
    });
    h.run();
    let rects: Vec<_> = Variant::ALL.iter().map(|v| h.get_by_label(&format!("{v:?}")).rect()).collect();
    assert!(rects.iter().all(|r| r.height() == 32.0 && r.right() <= 230.0), "{rects:?}");
    assert!(rects[4].top() > rects[0].bottom(), "{rects:?}");
    assert!(h.get_by_label("Tell me about it").rect().height() < 30.0);
}

/// Faded once: by egui or by the look, not by both. A button that works isn't faded at all.
#[test]
fn what_is_off_is_faded_once() {
    let surface = |disabled: bool, busy: bool| {
        let mut h = Harness::builder().with_size(vec2(200.0, 60.0)).build_ui(|ui| {
            button(ui, Button::new("Save").disabled(disabled).busy(busy), Variant::Primary);
        });
        h.run();
        let mut all = h.output().shapes.iter().rev().filter_map(|s| match &s.shape {
            egui::Shape::Rect(r) if r.rect.height() == 32.0 => Some(r.fill),
            _ => None,
        });
        all.next().expect("a surface")
    };
    let full = surface(false, false);
    assert_eq!(surface(false, true), full);
    let faded = surface(true, false);
    assert!((0.4..0.6).contains(&(f32::from(faded.a()) / f32::from(full.a()))), "{faded:?} {full:?}");
}

#[test]
fn nothing_moves_when_nothing_happens() {
    let mut u = user();
    let shapes = |u: &mut User<'_, S>| {
        u.harness().step();
        format!("{:?}", u.harness().output().shapes)
    };
    let first = shapes(&mut u);
    for _ in 0..30 {
        assert!(shapes(&mut u) == first, "also a button that works");
    }
}
