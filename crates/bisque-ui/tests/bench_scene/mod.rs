//! The bench: every component with a plain look, whose size doesn't depend on its state, and the
//! places to put it in. Add a new component to `ALL` and `draw`, and every test on the bench runs
//! on it; `every_component_is_on_the_bench` fails until then.

#![allow(dead_code)]

use bisque_ui::core::locale::Direction;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::*;
use egui::{Rect, Vec2};
use egui_kittest::Harness;

pub struct V {
    pub what: &'static str,
    pub room: Room,
    /// Shown in place of each item's own text.
    pub say: Option<String>,
    pub disabled: bool,
    /// Its value is wrong, where a component can say so.
    pub invalid: bool,
    /// It is waiting: a busy button, or options that are still loading.
    pub busy: bool,
    /// How many options a list has.
    pub options: usize,
    /// The dialog, popover or card it is in is open, and the seconds that takes.
    pub shown: bool,
    pub animation: f32,
    /// Times the normal text size.
    pub text_size: f32,
    pub scale: f32,
    /// Room above everything.
    pub push: f32,
    /// The app gives this the focus just before it draws the component, once.
    pub focus: Option<egui::Id>,
    /// Each frame: before it, the component, after it.
    pub places: Vec<(u64, [Rect; 3])>,
    /// Room there was for it, and the spacing the app chose.
    pub room_for: Rect,
    /// Item content that got another spacing than the app's.
    pub spacing: Vec<(&'static str, Vec2)>,
    pub on: bool,
    pub several: [bool; 2],
    pub open: bool,
    pub one: Option<usize>,
    pub many: Selection<usize>,
    pub number: Option<f64>,
    pub numbers: Vec<f64>,
    pub tab: Option<usize>,
    pub faq: Vec<usize>,
    pub text: String,
    pub expanded: Expanded<usize>,
    pub order: Option<Sort>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Room {
    Plain,
    Narrow,
    Rtl,
    /// In a line with other things.
    Line,
    Scrolled,
    /// Solid scroll bars, which take room.
    Solid,
    /// In a line that wraps, after something wide.
    Wrapped,
    Centered,
    /// Stretched to the width there is.
    Justified,
    /// In a line that can be scrolled sideways: as much room as it likes.
    Endless,
    /// No width at all.
    Nothing,
    /// In a cell of an egui grid.
    Cell,
    Dialog,
    /// In a popover, below a button of the page.
    Popover,
    /// In a hover card. The test has to point at `ABOUT`.
    Card,
    /// Between plain egui buttons, where an arrow key has somewhere to go: above, left, right, below.
    /// Not `shown`: only the buttons.
    Among,
    AmongRtl,
}

pub const ALL: [&str; 55] = [
    "button",
    "toggle",
    "toggle group",
    "link",
    "checkbox",
    "checkbox group",
    "switch",
    "radio",
    "tabs",
    "toolbar",
    "separator",
    "disclosure",
    "accordion",
    "slider",
    "number",
    "meter",
    "progress",
    "scroll",
    "list",
    "list rows",
    "list sections",
    "tree",
    "tree rows",
    "grid",
    "select",
    "select search",
    "combobox",
    "combobox several",
    "combobox clearable",
    "chips",
    "autocomplete",
    "tags",
    "menu",
    "menubar",
    "tags selectable",
    "search list",
    "calendar",
    "calendar months",
    "calendar range",
    "date field",
    "date picker",
    "date range picker",
    "text field",
    "text lines",
    "password",
    "button group",
    "code field",
    "color area",
    "color slider",
    "color field",
    "color swatch",
    "color wheel",
    "draggable",
    "drop target",
    "sortable",
];

pub const SPACING: Vec2 = Vec2::new(9.0, 5.0);

/// Where the button is that a popover or hover card belongs to.
pub const ABOUT: Rect = Rect::from_min_max(egui::pos2(20.0, 20.0), egui::pos2(80.0, 40.0));

pub fn items(n: usize) -> Collection<usize> {
    items_saying(n, None)
}

pub fn name(i: usize, say: Option<&str>) -> String {
    say.map_or_else(|| format!("Item {i}"), |s| format!("{s} {i}"))
}

pub fn items_saying(n: usize, say: Option<&str>) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, name(i, say)).disabled(i == 2)).collect())
}

pub fn sections() -> Collection<usize> {
    let of = |r: std::ops::Range<usize>| r.map(|i| Item::new(i, format!("Item {i}"))).collect::<Vec<_>>();
    Collection::with_sections([("First".to_owned(), of(0..3)), ("Second".to_owned(), of(3..6))])
}

pub fn face(ui: &mut egui::Ui, text: &str, seen: &std::cell::RefCell<Vec<(&'static str, Vec2)>>, what: &'static str) {
    if ui.spacing().item_spacing != SPACING {
        seen.borrow_mut().push((what, ui.spacing().item_spacing));
    }
    ui.label(text);
}

pub fn draw(ui: &mut egui::Ui, v: &mut V) {
    let what = v.what;
    let seen = std::cell::RefCell::new(Vec::new());
    let say = v.say.clone();
    let say = say.as_deref();
    let f = |ui: &mut egui::Ui, t: &str| face(ui, say.unwrap_or(t), &seen, what);
    let few = items_saying(4, say);
    let lots = items_saying(v.options, say);
    let (invalid, busy) = (v.invalid, v.busy);
    let tree = TreeData::new(
        (0..3).map(|r| TreeNode::new(r * 10, format!("Node {r}")).children((1..4).map(move |i| TreeNode::new(r * 10 + i, format!("Leaf {r}.{i}"))))),
    );
    match what {
        "button" => drop(Button::new("B").busy(busy).show(ui, |ui, _| f(ui, "B"))),
        "toggle" => drop(ToggleButton::new(&mut v.on, "T").show(ui, |ui, _| f(ui, "T"))),
        "toggle group" => drop(ToggleGroup::one("G", few.items(), &mut v.one).show(ui, |ui, i, _| f(ui, &i.label))),
        "link" => drop(Link::new("L").show(ui, |ui, _| f(ui, "L"))),
        "checkbox" => drop(Checkbox::new(&mut v.on, "C").invalid(invalid).show(ui, |ui, _| f(ui, "C"))),
        "checkbox group" => drop(CheckboxGroup::new("G").invalid(invalid).show(ui, |ui| {
            CheckAll::new(&mut v.several, "All").show(ui, |ui, _| f(ui, "All"));
            for i in few.items().iter().take(2) {
                Checkbox::new(&mut v.several[i.key], &i.label).show(ui, |ui, _| f(ui, &i.label));
            }
        })),
        "switch" => drop(Switch::new(&mut v.on, "S").show(ui, |ui, _| f(ui, "S"))),
        "radio" => drop(RadioGroup::new("R", few.items(), &mut v.one).invalid(invalid).show(ui, |ui, i, _| f(ui, &i.label))),
        "tabs" => {
            let out = Tabs::new("Tabs", &mut v.tab).show(ui, |list, ui| {
                for i in few.items() {
                    list.tab(ui, i.key, &i.label, false, |ui, _| f(ui, &i.label));
                }
            });
            out.panel(ui, |ui, _| f(ui, "Panel"));
        }
        "toolbar" => drop(Toolbar::new("Bar").show(ui, |ui| {
            Button::new("B").show(ui, |ui, _| f(ui, "B"));
            Button::new("B2").show(ui, |ui, _| f(ui, "B2"));
        })),
        "separator" => drop(Separator::new().show(ui, |ui| f(ui, "---"))),
        "disclosure" => {
            let t = Disclosure::new("D", &mut v.open).trigger(ui, |ui, _| f(ui, "D"));
            t.panel(ui, |ui| f(ui, "More"));
        }
        "accordion" => drop(Accordion::new("A", &mut v.faq).show(ui, |acc, ui| {
            for i in few.items() {
                acc.item(ui, i.key, &i.label, false, |ui, _| f(ui, &i.label)).panel(ui, |ui| f(ui, "About"));
            }
        })),
        "slider" => drop(Slider::new("S", &mut v.numbers).show(ui, Vec2::new(100.0, 20.0), |_, _| {})),
        "number" => drop(NumberField::new("N", &mut v.number).show(ui, |ui, p| {
            p.decrement(ui, |ui, _| f(ui, "-"));
            p.input(ui, 60.0);
            p.increment(ui, |ui, _| f(ui, "+"));
        })),
        "meter" => drop(Meter::new("M", 30.0).show(ui, Vec2::new(100.0, 8.0), |_, _| {})),
        "progress" => drop(ProgressBar::new("P", Some(30.0)).show(ui, Vec2::new(100.0, 8.0), |_, _| {})),
        "scroll" => drop(ScrollArea::vertical("Scroll").max_height(80.0).show(ui, Wireframe::scroll_bar, |ui| {
            for i in lots.items() {
                f(ui, &i.label);
            }
        })),
        "list" => drop(ListBox::single("List", &few, &mut v.one).show(ui, |ui, i, _| f(ui, &i.label))),
        "list rows" => drop(ListBox::multiple("List", &lots, &mut v.many).show_rows(ui, 24.0, 120.0, |ui, i, _| f(ui, &i.label))),
        "list sections" => drop(ListBox::multiple("List", &sections(), &mut v.many).show_rows(ui, 24.0, 200.0, |ui, i, _| f(ui, &i.label))),
        "tree" => drop(Tree::single("Tree", &tree, &mut v.expanded, &mut v.one).show(ui, |ui, i, _| f(ui, &i.label))),
        "tree rows" => drop(Tree::single("Tree", &tree, &mut v.expanded, &mut v.one).show_rows(ui, 24.0, 120.0, |ui, i, _| f(ui, &i.label))),
        "grid" => {
            let columns = [Column::new("A").sortable(true), Column::new("B").width(60.0)];
            Grid::single("Grid", &columns, &lots, &mut v.one).sort(&mut v.order).max_height(120.0).show(
                ui,
                |ui, h| f(ui, h.label),
                |ui, c| {
                    if ui.spacing().item_spacing != SPACING {
                        seen.borrow_mut().push((what, ui.spacing().item_spacing));
                    }
                    c.text(ui, "x");
                },
            );
        }
        "select" => drop(Select::single("Select", &lots, &mut v.one).placeholder("None").rows(24.0, 120.0).invalid(invalid).loading(busy).show(
            ui,
            |ui, _| f(ui, "Select"),
            |ui, i, _| f(ui, &i.label),
        )),
        "select search" => {
            let select = Select::single("Select", &lots, &mut v.one).placeholder("None").rows(24.0, 120.0).invalid(invalid).loading(busy);
            drop(select.search(|ui, edit| ui.add(edit)).show(ui, |ui, _| f(ui, "Select"), |ui, i, _| f(ui, &i.label)));
        }
        "combobox" => drop(Combobox::new("Combo", lots.items(), &mut v.one).invalid(invalid).loading(busy).show(ui, &mut Wireframe)),
        "combobox several" => drop(Combobox::multiple("Combo", &lots, &mut v.many).invalid(invalid).loading(busy).show(ui, &mut Wireframe)),
        "combobox clearable" => {
            let combo = Combobox::new("Combo", lots.items(), &mut v.one).clearable(true).invalid(invalid).loading(busy).required(true).open_on_click(true);
            drop(combo.show(ui, &mut Wireframe));
        }
        "chips" => {
            drop(Combobox::multiple("Combo", &lots, &mut v.many).invalid(invalid).loading(busy).chips(|ui, i, _| f(ui, &i.label)).show(ui, &mut Wireframe))
        }
        "autocomplete" => drop(Autocomplete::new("Auto", lots.items(), &mut v.text).invalid(invalid).loading(busy).show(ui, &mut Wireframe)),
        "tags" | "tags selectable" => {
            let tags = items_saying(12, say);
            let group = if what == "tags" { TagGroup::new("Tags", &tags) } else { TagGroup::multiple("Tags", &tags, &mut v.many) };
            group.removable(true).show(ui, |ui, i, tag| {
                f(ui, &i.label);
                tag.remove(ui, |ui, _| f(ui, "x"));
            });
        }
        "search list" => {
            let list = SearchList::new("Search", &lots, &mut v.text).rows(24.0, 120.0).loading(busy);
            list.show(ui, |ui, edit| ui.add(edit), |ui, i, _| f(ui, &i.label));
        }
        "button group" => {
            ButtonGroup::new("Group").show(ui, |ui, _| {
                for name in ["One", "Two"] {
                    Button::new(name).show(ui, |ui, _| f(ui, name));
                }
            });
        }
        "code field" => {
            CodeField::new("Code", &mut "12".to_owned(), 4).invalid(invalid).show(ui, |ui, p| {
                for i in 0..p.length() {
                    p.slot(ui, i, |ui, slot| f(ui, if slot.character.is_some() { "1" } else { "_" }));
                }
            });
        }
        "color area" => drop(ColorArea::new("Color", &mut Color::default()).show(ui, Vec2::new(100.0, 60.0), |_, _| {})),
        "color slider" => drop(ColorSlider::new(Channel::Hue, &mut Color::default()).show(ui, Vec2::new(100.0, 20.0), |_, _| {})),
        "color field" => drop(ColorField::new("Hex", &mut Color::default()).show(ui, |ui, p| drop(p.input(ui, 90.0)))),
        "draggable" => drop(Draggable::new("Drag", 1_u8).show(ui, |ui, _| ui.label("Drag"))),
        "drop target" => drop(DropTarget::<u8>::new("Drop").show(ui, |ui, _| ui.label("Drop"))),
        "sortable" => drop(Sortable::new("Order").show(ui, &mut vec!["One", "Two"], |s| s.to_string(), |ui, s, _| drop(ui.label(*s)))),
        "color wheel" => drop(ColorWheel::new(&mut Color::default()).show(ui, 100.0, |_, _| {})),
        "color swatch" => drop(ColorSwatch::new(&Color::default()).show(ui, Vec2::splat(20.0), |_, _, _| ())),
        "text field" => {
            TextField::new("Text", &mut "Some".to_owned()).search().invalid(invalid).show(ui, |ui, p| {
                p.input(ui, 90.0);
                p.clear(ui, |ui, _| f(ui, "x"));
            });
        }
        "text lines" => {
            TextField::new("Text", &mut "Some\nlines".to_owned()).lines(3).invalid(invalid).show(ui, |ui, p| drop(p.input(ui, 90.0)));
        }
        "password" => {
            TextField::new("Password", &mut "Some".to_owned()).password(&mut false).invalid(invalid).show(ui, |ui, p| {
                p.input(ui, 90.0);
                p.reveal(ui, |ui, _| f(ui, "eye"));
            });
        }
        "date field" => {
            let today = bisque_ui::core::Date::new(2026, 12, 24).unwrap();
            let mut date = Some(today);
            DateField::new("Date", &mut date, today).invalid(invalid).show(ui, |ui, field| {
                field.segments(ui, |ui, part| f(ui, &part.text), |ui, between| f(ui, between));
            });
        }
        "date picker" => {
            let today = bisque_ui::core::Date::new(2026, 12, 24).unwrap();
            let mut date = Some(today);
            let picker = DatePicker::new("Date", &mut date, today).field(|field| field.invalid(invalid));
            picker.show(
                ui,
                |ui, p| {
                    p.field.segments(ui, |ui, part| f(ui, &part.text), |ui, between| f(ui, between));
                    p.button(ui, |ui, _| f(ui, "v"));
                },
                |ui, cal| drop(cal.month(ui, 0, |ui, h| f(ui, &h.text), |ui, d| f(ui, &d.date.day().to_string()))),
            );
        }
        "date range picker" => {
            let day = |n| bisque_ui::core::Date::new(2026, 12, n).unwrap();
            let mut range = Some(bisque_ui::core::DateRange::new(day(20), day(24)));
            let picker = DateRangePicker::new("Range", &mut range, day(24)).fields(|field| field.invalid(invalid));
            picker.show(
                ui,
                |ui, p| {
                    let field = |ui: &mut egui::Ui, field: &mut DateFieldParts<'_>| {
                        drop(field.segments(ui, |ui, part| f(ui, &part.text), |ui, between| f(ui, between)))
                    };
                    p.start(ui, field);
                    p.end(ui, field);
                    p.button(ui, |ui, _| f(ui, "v"));
                },
                |ui, cal| drop(cal.month(ui, 0, |ui, h| f(ui, &h.text), |ui, d| f(ui, &d.date.day().to_string()))),
            );
        }
        "calendar range" => {
            let today = bisque_ui::core::Date::new(2026, 12, 24).unwrap();
            let mut stay = Some(bisque_ui::core::DateRange::new(today, today.plus_days(5)));
            Calendar::range("Stay", &mut stay, today).unavailable(|d| d.day() == 3).day_size(egui::vec2(15.0, 28.0)).show(ui, |ui, cal| {
                cal.previous(ui, |ui, _| f(ui, "<"));
                cal.next(ui, |ui, _| f(ui, ">"));
                cal.month(ui, 0, |ui, h| f(ui, &h.text), |ui, d| f(ui, &d.date.day().to_string()));
            });
        }
        "calendar" | "calendar months" => {
            let today = bisque_ui::core::Date::new(2026, 12, 24).unwrap();
            let mut date = None;
            let calendar = Calendar::new("Date", &mut date, today);
            // Two months next to each other are wider than the narrowest window: one below the other.
            let months = if what == "calendar" { 1 } else { 2 };
            // Days are as wide as the app says, and the narrowest room is 120.
            let day = egui::vec2(15.0, 28.0);
            calendar.months(months).week_numbers(months == 1).day_size(day).show(ui, |ui, cal| {
                cal.previous(ui, |ui, _| f(ui, "<"));
                cal.next(ui, |ui, _| f(ui, ">"));
                for month in 0..months {
                    cal.month(ui, month, |ui, h| f(ui, &h.text), |ui, d| f(ui, &d.date.day().to_string()));
                }
            });
        }
        "menu" => drop(MenuButton::new("Menu").show(
            ui,
            |ui, _| f(ui, "Menu"),
            |ui, m| {
                m.item(ui, "One", false, |ui, _| f(ui, "One"));
                m.submenu(ui, "Two", false, |ui, _| f(ui, "Two"), |ui, m| drop(m.item(ui, "Three", false, |ui, _| f(ui, "Three"))));
            },
        )),
        "menubar" => drop(Menubar::new("App").show(ui, |ui, bar| {
            for name in ["File", "Edit"] {
                bar.menu(ui, name, false, |ui, _| f(ui, name), |ui, m| drop(m.item(ui, "One", false, |ui, _| f(ui, "One"))));
            }
        })),
        _ => unreachable!("{what}"),
    }
    v.spacing.extend(seen.into_inner());
}

pub fn scene(ui: &mut egui::Ui, v: &mut V) {
    // Boxes stand in for scripts the test fonts lack.
    ui.ctx().set_missing_glyph_policy(egui::MissingGlyphPolicy::Tofu);
    // For this frame, and for the popups, which start from the context's style.
    ui.ctx().all_styles_mut(|s| s.spacing.item_spacing = SPACING);
    ui.spacing_mut().item_spacing = SPACING;
    let mut style = egui::Style::default();
    for font in style.text_styles.values_mut() {
        font.size *= v.text_size;
    }
    ui.ctx().all_styles_mut(|s| s.text_styles.clone_from(&style.text_styles));
    ui.style_mut().text_styles = style.text_styles;
    if v.room == Room::Solid {
        ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
    }
    let dir = if matches!(v.room, Room::Rtl | Room::AmongRtl) { Direction::Rtl } else { Direction::Ltr };
    bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(dir));
    let body = |ui: &mut egui::Ui, v: &mut V| {
        // An overlay is measured before it is shown.
        let seen = ui.is_visible();
        ui.add_space(v.push);
        if let Some(id) = v.focus.take() {
            ui.ctx().memory_mut(|m| m.request_focus(id));
        }
        let before = ui.label("before").rect;
        v.room_for = ui.available_rect_before_wrap();
        let part = ui
            .scope(|ui| {
                if v.disabled {
                    ui.disable();
                }
                draw(ui, v);
            })
            .response
            .rect;
        let after = ui.label("after").rect;
        let frame = ui.ctx().cumulative_frame_nr();
        // A discarded pass is drawn again and never seen.
        v.places.retain(|p| p.0 != frame);
        if seen {
            v.places.push((frame, [before, part, after]));
        }
    };
    match v.room {
        Room::Plain | Room::Solid => body(ui, v),
        Room::Narrow => drop(ui.scope(|ui| {
            ui.set_max_width(120.0);
            body(ui, v);
        })),
        Room::Rtl => drop(ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| body(ui, v))),
        Room::Wrapped => drop(ui.horizontal_wrapped(|ui| {
            ui.allocate_space(egui::vec2(180.0, 10.0));
            body(ui, v);
        })),
        Room::Centered => drop(ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| body(ui, v))),
        Room::Justified => drop(ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| body(ui, v))),
        Room::Endless => drop(egui::ScrollArea::horizontal().show(ui, |ui| ui.horizontal(|ui| body(ui, v)))),
        Room::Nothing => drop(ui.scope(|ui| {
            ui.set_max_width(0.0);
            body(ui, v);
        })),
        Room::Cell => drop(egui::Grid::new("cells").show(ui, |ui| {
            ui.label("cell");
            ui.vertical(|ui| body(ui, v));
            ui.end_row();
        })),
        Room::Line => drop(ui.horizontal(|ui| body(ui, v))),
        Room::Among | Room::AmongRtl => {
            let layout = egui::Layout::top_down(if v.room == Room::Among { egui::Align::Min } else { egui::Align::Max });
            ui.with_layout(layout, |ui| {
                _ = ui.button("above");
                ui.horizontal(|ui| {
                    _ = ui.button("left");
                    ui.allocate_ui_with_layout(egui::vec2(200.0, 0.0), layout, |ui| {
                        if v.shown {
                            body(ui, v);
                        }
                    });
                    _ = ui.button("right");
                });
                _ = ui.button("below");
            });
        }
        Room::Dialog | Room::Popover | Room::Card => {
            let ctx = ui.ctx().clone();
            let about = ui.scope_builder(egui::UiBuilder::new().max_rect(ABOUT), |ui| {
                Button::new("About").show(ui, |ui, _| drop(ui.allocate_exact_size(ABOUT.size(), egui::Sense::hover()))).response
            });
            let (mut open, seconds) = (v.shown, v.animation);
            match v.room {
                Room::Card => {
                    let config = bisque_ui::core::hover::HoverConfig {
                        open_delay: 0.0,
                        close_delay: 0.0,
                        safe_polygon: false,
                        ..bisque_ui::core::hover::HoverConfig::HOVER_CARD
                    };
                    HoverCard::new("Card").config(config).animation(seconds).show(&ctx, &about.inner, |ui, _| body(ui, v));
                }
                room => {
                    let dialog = if room == Room::Dialog { Dialog::new("d", &mut open) } else { Dialog::popover("p", &mut open).trigger(&about.inner) };
                    // Only `shown` closes it: Escape is for what is in it.
                    dialog.label("Dialog").prevent_dismiss(|_| true).animation(seconds).show(&ctx, |ui, _| body(ui, v));
                }
            }
        }
        Room::Scrolled => drop(egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(150.0);
            body(ui, v);
        })),
    }
}

pub fn harness(what: &'static str, room: Room) -> Harness<'static, V> {
    harness_with(what, room, |_| {})
}

pub fn harness_with(what: &'static str, room: Room, set: impl FnOnce(&mut V)) -> Harness<'static, V> {
    let mut v = V {
        what,
        room,
        say: None,
        disabled: false,
        invalid: false,
        busy: false,
        options: 40,
        shown: true,
        animation: 0.0,
        text_size: 1.0,
        scale: 1.0,
        push: 0.0,
        focus: None,
        places: vec![],
        room_for: Rect::NOTHING,
        spacing: vec![],
        several: [true, false],
        on: false,
        open: false,
        one: None,
        many: Selection::from_keys([1, 3]),
        number: Some(3.0),
        numbers: vec![30.0],
        tab: Some(0),
        faq: vec![],
        text: String::new(),
        expanded: Expanded::from_keys([0]),
        order: None,
    };
    set(&mut v);
    let h = Harness::builder().with_size(egui::vec2(400.0, 460.0)).with_step_dt(1.0 / 60.0).with_pixels_per_point(v.scale).build_ui_state(scene, v);
    bisque_ui::install(&h.ctx);
    h
}

pub fn far(a: Rect, b: Rect) -> bool {
    (a.min - b.min).abs().max_elem() > 0.6 || (a.max - b.max).abs().max_elem() > 0.6
}

pub fn report(name: &str, problems: &[String]) {
    assert!(problems.is_empty(), "{name}: {} problems\n{}", problems.len(), problems.join("\n"));
}
