//! Where things are: every component with a plain look whose size doesn't depend on its state, in
//! several kinds of layout. What moves, sticks out or loses its spacing here is the library's fault.

use bisque_test::User;
use bisque_ui::combobox::{InputState, OptionState, TriggerState};
use bisque_ui::core::locale::Direction;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::*;
use egui::accesskit::Role;
use egui::{Key, Rect, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct V {
    what: &'static str,
    room: Room,
    /// Each frame: before it, the component, after it.
    places: Vec<(u64, [Rect; 3])>,
    /// Room there was for it, and the spacing the app chose.
    room_for: Rect,
    /// Item content that got another spacing than the app's.
    spacing: Vec<(&'static str, Vec2)>,
    on: bool,
    open: bool,
    one: Option<usize>,
    many: Selection<usize>,
    number: Option<f64>,
    numbers: Vec<f64>,
    tab: Option<usize>,
    faq: Vec<usize>,
    text: String,
    expanded: Expanded<usize>,
    order: Option<Sort>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Room {
    Plain,
    Narrow,
    Rtl,
    /// In a line with other things.
    Line,
    Scrolled,
    /// Solid scroll bars, which take room.
    Solid,
}

const ALL: [&str; 31] = [
    "button",
    "toggle",
    "link",
    "checkbox",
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
    "combobox",
    "combobox several",
    "chips",
    "autocomplete",
    "tags",
    "menu",
    "menubar",
    "tags selectable",
];

const SPACING: Vec2 = Vec2::new(9.0, 5.0);

fn items(n: usize) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, format!("Item {i}")).disabled(i == 2)).collect())
}

fn sections() -> Collection<usize> {
    let of = |r: std::ops::Range<usize>| r.map(|i| Item::new(i, format!("Item {i}"))).collect::<Vec<_>>();
    Collection::with_sections([("First".to_owned(), of(0..3)), ("Second".to_owned(), of(3..6))])
}

fn face(ui: &mut egui::Ui, text: &str, seen: &std::cell::RefCell<Vec<(&'static str, Vec2)>>, what: &'static str) {
    if ui.spacing().item_spacing != SPACING {
        seen.borrow_mut().push((what, ui.spacing().item_spacing));
    }
    ui.label(text);
}

fn draw(ui: &mut egui::Ui, v: &mut V) {
    let what = v.what;
    let seen = std::cell::RefCell::new(Vec::new());
    let f = |ui: &mut egui::Ui, t: &str| face(ui, t, &seen, what);
    let few = items(4);
    let lots = items(40);
    let tree = TreeData::new(
        (0..3).map(|r| TreeNode::new(r * 10, format!("Node {r}")).children((1..4).map(move |i| TreeNode::new(r * 10 + i, format!("Leaf {r}.{i}"))))),
    );
    match what {
        "button" => drop(Button::new("B").show(ui, |ui, _| f(ui, "B"))),
        "toggle" => drop(ToggleButton::new(&mut v.on, "T").show(ui, |ui, _| f(ui, "T"))),
        "link" => drop(Link::new("L").show(ui, |ui, _| f(ui, "L"))),
        "checkbox" => drop(Checkbox::new(&mut v.on, "C").show(ui, |ui, _| f(ui, "C"))),
        "switch" => drop(Switch::new(&mut v.on, "S").show(ui, |ui, _| f(ui, "S"))),
        "radio" => drop(RadioGroup::new("R", few.items(), &mut v.one).show(ui, |ui, i, _| f(ui, &i.label))),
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
        "select" => drop(Select::single("Select", &lots, &mut v.one).placeholder("None").rows(24.0, 120.0).show(
            ui,
            |ui, _| f(ui, "Select"),
            |ui, i, _| f(ui, &i.label),
        )),
        "combobox" => drop(Combobox::new("Combo", lots.items(), &mut v.one).show(ui, &mut Wireframe)),
        "combobox several" => drop(Combobox::multiple("Combo", &lots, &mut v.many).show(ui, &mut Wireframe)),
        "chips" => drop(Combobox::multiple("Combo", &lots, &mut v.many).chips(|ui, i, _| f(ui, &i.label)).show(ui, &mut Wireframe)),
        "autocomplete" => drop(Autocomplete::new("Auto", lots.items(), &mut v.text).show(ui, &mut Wireframe)),
        "tags" | "tags selectable" => {
            let tags = items(12);
            let group = if what == "tags" { TagGroup::new("Tags", &tags) } else { TagGroup::multiple("Tags", &tags, &mut v.many) };
            group.removable(true).show(ui, |ui, i, tag| {
                f(ui, &i.label);
                tag.remove(ui, |ui, _| f(ui, "x"));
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

fn scene(ui: &mut egui::Ui, v: &mut V) {
    // For this frame, and for the popups, which start from the context's style.
    ui.ctx().all_styles_mut(|s| s.spacing.item_spacing = SPACING);
    ui.spacing_mut().item_spacing = SPACING;
    if v.room == Room::Solid {
        ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
    }
    let dir = if v.room == Room::Rtl { Direction::Rtl } else { Direction::Ltr };
    bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(dir));
    let body = |ui: &mut egui::Ui, v: &mut V| {
        let before = ui.label("before").rect;
        v.room_for = ui.available_rect_before_wrap();
        let part = ui.scope(|ui| draw(ui, v)).response.rect;
        let after = ui.label("after").rect;
        let frame = ui.ctx().cumulative_frame_nr();
        // A discarded pass is drawn again and never seen.
        v.places.retain(|p| p.0 != frame);
        v.places.push((frame, [before, part, after]));
    };
    match v.room {
        Room::Plain | Room::Solid => body(ui, v),
        Room::Narrow => drop(ui.scope(|ui| {
            ui.set_max_width(120.0);
            body(ui, v);
        })),
        Room::Rtl => drop(ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| body(ui, v))),
        Room::Line => drop(ui.horizontal(|ui| body(ui, v))),
        Room::Scrolled => drop(egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(150.0);
            body(ui, v);
        })),
    }
}

fn harness(what: &'static str, room: Room) -> Harness<'static, V> {
    let v = V {
        what,
        room,
        places: vec![],
        room_for: Rect::NOTHING,
        spacing: vec![],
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
    let h = Harness::builder().with_size(egui::vec2(400.0, 460.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, v);
    bisque_ui::install(&h.ctx);
    h
}

fn far(a: Rect, b: Rect) -> bool {
    (a.min - b.min).abs().max_elem() > 0.6 || (a.max - b.max).abs().max_elem() > 0.6
}

fn report(name: &str, problems: &[String]) {
    assert!(problems.is_empty(), "{name}: {} problems\n{}", problems.len(), problems.join("\n"));
}

const ROOMS: [Room; 6] = [Room::Plain, Room::Narrow, Room::Rtl, Room::Line, Room::Scrolled, Room::Solid];

/// It appears where it stays: the first frame shown is already right.
#[test]
fn nothing_jumps_after_the_first_frame() {
    let mut problems = vec![];
    for room in ROOMS {
        for what in ALL {
            let mut h = harness(what, room);
            for _ in 0..6 {
                h.step();
            }
            let places = &h.state().places;
            let last = places.last().unwrap().1;
            if let Some((n, p)) = places.iter().enumerate().find(|(_, p)| (0..3).any(|i| far(p.1[i], last[i]))).filter(|(n, _)| *n < places.len() - 1) {
                problems.push(format!("{what} in {room:?}: frame {n} {:?} then {last:?}", p.1));
            }
        }
    }
    report("first frame", &problems);
}

/// Focus, hover, a press and a choice change no size and move nothing.
#[test]
fn no_state_moves_anything() {
    let mut problems = vec![];
    for room in ROOMS {
        for what in ALL {
            let mut u = User::new(harness(what, room)).unchecked();
            u.settle();
            let start = u.state().places.last().unwrap().1;
            let mut done = false;
            let mut check = |u: &User<'_, V>, did: &str| {
                // Every frame since, not only the last.
                if let Some(p) = u.state().places.iter().rev().take(6).find(|p| (0..3).any(|i| far(p.1[i], start[i]))).filter(|_| !done) {
                    problems.push(format!("{what} in {room:?}, {did}: {start:?} -> {:?}", p.1));
                    done = true;
                }
            };
            for i in 0..4 {
                u.tab();
                check(&u, &format!("tab {i}"));
            }
            for key in [Key::ArrowDown, Key::ArrowRight, Key::ArrowUp] {
                u.key(key);
                if what != "tree" {
                    check(&u, &format!("{key:?}"));
                }
            }
            u.key(Key::Escape);
            let spots: Vec<_> = u
                .query_all_by(|n| {
                    matches!(
                        n.role(),
                        Role::Button
                            | Role::CheckBox
                            | Role::Switch
                            | Role::RadioButton
                            | Role::Tab
                            | Role::Link
                            | Role::ListBoxOption
                            | Role::TreeItem
                            | Role::GridCell
                            | Role::Slider
                            | Role::EditableComboBox
                            | Role::ColumnHeader
                    )
                })
                .filter_map(|n| n.accesskit_node().bounding_box())
                .map(|b| egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32))
                .take(6)
                .collect();
            for (i, at) in spots.into_iter().enumerate() {
                u.hover_at(at);
                check(&u, &format!("hover {i}"));
                u.press_at(at, egui::PointerButton::Primary);
                check(&u, &format!("press {i}"));
                // Opening a panel or a node may move what follows.
                if ["disclosure", "accordion", "tree"].contains(&what) {
                    u.hover_at(egui::pos2(395.0, 455.0));
                    u.release_at(egui::pos2(395.0, 455.0), egui::PointerButton::Primary);
                } else {
                    u.release_at(at, egui::PointerButton::Primary);
                    check(&u, &format!("click {i}"));
                }
                if what == "chips" {
                    break;
                }
            }
        }
    }
    report("states", &problems);
}

/// It stays in the room it has, also when that is narrow.
#[test]
fn nothing_sticks_out_of_its_room() {
    let mut problems = vec![];
    for room in ROOMS {
        for what in ALL {
            let mut h = harness(what, room);
            h.run_steps(5);
            let (v, part) = (h.state(), h.state().places.last().unwrap().1[1]);
            if part.right() > v.room_for.right() + 0.6 || part.left() < v.room_for.left() - 0.6 {
                problems.push(format!("{what} in {room:?}: {part:?} in {:?}", v.room_for.x_range()));
            }
            if part.width() < 4.0 || part.height() < 4.0 {
                problems.push(format!("{what} in {room:?}: only {:?}", part.size()));
            }
        }
    }
    report("room", &problems);
}

/// What the app draws in an item has the app's own spacing, not what the component uses between
/// its items.
#[test]
fn content_keeps_the_apps_spacing() {
    let mut problems = vec![];
    for what in ALL {
        let mut u = User::new(harness(what, Room::Plain)).unchecked();
        u.settle();
        u.tab();
        u.key(Key::ArrowDown);
        u.settle();
        u.key(Key::ArrowDown);
        u.key(Key::ArrowRight);
        u.settle();
        if let Some(s) = u.state().spacing.first() {
            problems.push(format!("{}: {:?}", s.0, s.1));
        }
    }
    report("spacing", &problems);
}

/// A popup lines up with its trigger and stays where it first shows.
#[test]
fn popups_line_up_and_do_not_jump() {
    let mut problems = vec![];
    for room in ROOMS {
        for (what, trigger, popup) in [
            ("select", Role::ComboBox, Role::ListBox),
            ("combobox", Role::EditableComboBox, Role::ListBox),
            ("autocomplete", Role::EditableComboBox, Role::ListBox),
            ("menu", Role::Button, Role::Menu),
            ("menubar", Role::MenuItem, Role::Menu),
        ] {
            let mut h = harness(what, room);
            h.run_steps(3);
            let rect = |h: &Harness<'_, V>, role| {
                let b = h.query_all_by_role(role).next()?.accesskit_node().bounding_box()?;
                Some(Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32)))
            };
            let Some(anchor) = rect(&h, trigger) else {
                problems.push(format!("{what}: no {trigger:?}"));
                continue;
            };
            h.key_press(Key::Tab);
            h.step();
            h.step();
            h.key_press(Key::ArrowDown);
            let mut seen = vec![];
            for _ in 0..12 {
                h.step();
                seen.extend(rect(&h, popup));
            }
            let Some(last) = seen.last().copied() else {
                problems.push(format!("{what} in {room:?}: didn't open"));
                continue;
            };
            if let Some(n) = seen.iter().position(|r| far(*r, last)) {
                problems.push(format!("{what} in {room:?}: popup frame {n} {:?} then {last:?}", seen[n]));
            }
            // The input's node is its text only; the popup goes with the whole field.
            let anchor = if trigger == Role::EditableComboBox { h.state().places.last().unwrap().1[1] } else { anchor };
            let (a, b) = if room == Room::Rtl { (anchor.right(), last.right()) } else { (anchor.left(), last.left()) };
            if (a - b).abs() > 1.1 {
                problems.push(format!("{what} in {room:?}: starts at {b}, its trigger at {a}"));
            }
            if ["select", "combobox", "autocomplete"].contains(&what) && (anchor.width() - last.width()).abs() > 1.1 && room != Room::Line {
                problems.push(format!("{what} in {room:?}: {} wide, its trigger {}", last.width(), anchor.width()));
            }
            if !Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 460.0)).contains_rect(last) {
                problems.push(format!("{what} in {room:?}: out of the window: {last:?}"));
            }
        }
    }
    report("popups", &problems);
}

/// Which parts of a field a look was told to paint, and where.
#[derive(Default)]
struct Spy {
    field: Option<Rect>,
    trigger: Option<Rect>,
}

impl ComboboxLook<usize> for Spy {
    fn input(&mut self, _: &egui::Ui, rect: Rect, _: &InputState) {
        self.field = Some(rect);
    }
    fn trigger(&mut self, _: &egui::Ui, rect: Rect, _: &TriggerState) {
        self.trigger = Some(rect);
    }
    fn popup(&mut self, _: &egui::Ui, _: Rect) {}
    fn option(&mut self, _: &egui::Ui, _: Rect, _: &Item<usize>, _: &OptionState) {}
    fn empty(&mut self, _: &egui::Ui, _: Rect, _: &str) {}
}

/// A right-to-left field has its trigger at the left and its text at the right.
#[test]
fn a_field_is_mirrored_in_right_to_left() {
    for rtl in [false, true] {
        let h = Harness::builder().with_size(egui::vec2(400.0, 200.0)).build_ui_state(
            move |ui, (one, spy): &mut (Option<usize>, Spy)| {
                bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(if rtl { Direction::Rtl } else { Direction::Ltr }));
                Combobox::new("Combo", items(4).items(), one).placeholder("Pick").show(ui, spy);
            },
            (None, Spy::default()),
        );
        let (field, trigger) = (h.state().1.field.unwrap(), h.state().1.trigger.unwrap());
        assert_eq!(if rtl { trigger.left() - field.left() } else { field.right() - trigger.right() }, 0.0, "rtl {rtl}: {trigger} in {field}");
        assert!(trigger.width() < field.width() / 2.0);
        // Where the text is painted.
        let text = h.output().shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == "Pick" => Some(Rect::from_min_size(t.pos + t.galley.rect.min.to_vec2(), t.galley.size())),
            _ => None,
        });
        let text = text.expect("the placeholder is painted");
        let from_start = if rtl { field.right() - text.right() } else { text.left() - field.left() };
        assert!((from_start - 6.0).abs() < 1.0, "rtl {rtl}: text {text} in {field}");
    }
}

/// In a line that wraps, a field that doesn't fit goes to the next line in its full width.
#[test]
fn a_field_wraps_before_it_shrinks() {
    let h = Harness::builder().with_size(egui::vec2(400.0, 200.0)).build_ui_state(
        |ui, (one, spy): &mut (Option<usize>, Spy)| {
            ui.horizontal_wrapped(|ui| {
                ui.allocate_space(egui::vec2(200.0, 20.0));
                Combobox::new("Combo", items(4).items(), one).show(ui, spy);
            });
        },
        (None, Spy::default()),
    );
    let field = h.state().1.field.unwrap();
    assert_eq!((field.left(), field.width()), (8.0, 280.0));
}

/// Popovers, dialogs and tooltips, opened from a corner: in the window, and where they stay from
/// the first frame they can be seen.
#[test]
fn overlays_do_not_jump_and_stay_in_the_window() {
    let window = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 240.0));
    let mut problems = vec![];
    for kind in ["popover", "dialog", "tooltip"] {
        for corner in [egui::pos2(0.0, 0.0), egui::pos2(260.0, 0.0), egui::pos2(0.0, 220.0), egui::pos2(260.0, 220.0)] {
            let mut h = Harness::builder().with_size(window.size()).with_step_dt(1.0 / 60.0).build_ui_state(
                move |ui, (open, seen): &mut (bool, Vec<Rect>)| {
                    let ctx = ui.ctx().clone();
                    let at = Rect::from_min_size(corner, egui::vec2(40.0, 20.0));
                    let trigger = ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| Button::new("Open").show(ui, |ui, _| ui.label("Open"))).inner;
                    let mut content = |ui: &mut egui::Ui| {
                        for _ in 0..3 {
                            ui.label("Some words in it");
                        }
                        if ui.is_visible() && !ui.is_sizing_pass() {
                            seen.push(ui.min_rect());
                        }
                    };
                    match kind {
                        "popover" => drop(
                            Overlay::popover("p", open)
                                .trigger(&trigger.response)
                                .anchor(trigger.response.rect, bisque_ui::core::position::Placement::BOTTOM_START, 4.0)
                                .show(&ctx, |ui, _| content(ui)),
                        ),
                        "dialog" => drop(Overlay::dialog("d", open).label("D").show(&ctx, |ui, _| content(ui))),
                        _ => drop(Tooltip::new("T").show(&ctx, &trigger.response, |ui, _| content(ui))),
                    }
                },
                (false, vec![]),
            );
            bisque_ui::install(&h.ctx);
            h.run_steps(3);
            h.state_mut().0 = true;
            if kind == "tooltip" {
                h.key_press(Key::Tab);
            }
            h.run_steps(12);
            let seen = &h.state().1;
            let Some(&last) = seen.last() else {
                problems.push(format!("{kind} at {corner}: not shown"));
                continue;
            };
            if let Some(r) = seen.iter().find(|r| far(**r, last)) {
                problems.push(format!("{kind} at {corner}: {r} then {last}"));
            }
            if !window.contains_rect(last) {
                problems.push(format!("{kind} at {corner}: {last} is out of the window"));
            }
        }
    }
    report("overlays", &problems);
}

/// Chips and input are one control: the chips are above, also in a line.
#[test]
fn chips_stay_above_the_input_in_a_line() {
    for rtl in [false, true] {
        let h = Harness::builder().with_size(egui::vec2(600.0, 200.0)).build_ui_state(
            move |ui, (many, spy, chips): &mut (Selection<usize>, Spy, Vec<Rect>)| {
                bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(if rtl { Direction::Rtl } else { Direction::Ltr }));
                chips.clear();
                ui.horizontal(|ui| {
                    ui.label("before");
                    Combobox::multiple("Combo", &items(4), many).chips(|ui, i, _| chips.push(ui.label(&i.label).rect)).show(ui, spy);
                });
            },
            (Selection::from_keys([1, 3]), Spy::default(), vec![]),
        );
        let (_, spy, chips) = h.state();
        let field = spy.field.unwrap();
        assert_eq!(chips.len(), 2);
        assert!(chips.iter().all(|c| c.bottom() <= field.top()), "rtl {rtl}: {chips:?} above {field}");
        assert_eq!(field.width(), 280.0);
    }
}
