//! The plain look of menus, tabs, sliders, meters, tooltips, disclosures, links and toggles: it can be used, keeps its
//! size, can be read and says nothing twice.

use bisque_test::{Lint, User};
use bisque_ui::core::roving::Orientation;
use bisque_ui::{
    plain, Accordion, Button, ControlState, Disclosure, DisclosureState, Item, Link, Locale, MenuButton, MenuButtonState, MenuItemState, Meter, NumberField,
    ProgressBar, Separator, Slider, TabState, Tabs, ToggleButton, ToggleGroup, ToggleState, Tooltip,
};
use egui::accesskit::Role;
use egui::{vec2, Color32, Key, Rect, Shape, Theme, Ui, Visuals};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

const LONG: &str = "Everything that was said about it, in one long name";

struct S {
    log: Vec<String>,
    wrap: bool,
    long: bool,
    tab: Option<u32>,
    volume: [f64; 1],
    price: [f64; 2],
    bold: bool,
    align: Option<u32>,
    more: bool,
    open: Vec<u32>,
    guests: Option<f64>,
    disabled: bool,
}

impl Default for S {
    fn default() -> Self {
        Self {
            log: Vec::new(),
            wrap: true,
            long: false,
            tab: Some(1),
            volume: [30.0],
            price: [20.0, 60.0],
            bold: false,
            align: Some(1),
            more: false,
            open: Vec::new(),
            guests: Some(2.0),
            disabled: false,
        }
    }
}

fn items(names: [&str; 3]) -> Vec<Item<u32>> {
    (1..).zip(names).map(|(k, n)| Item::new(k, n)).collect()
}

fn scene(ui: &mut Ui, s: &mut S) {
    let off = s.disabled;
    MenuButton::new("Edit").disabled(off).ui(ui, |ui, m| {
        if m.add(ui, "Undo") {
            s.log.push("Undo".into());
        }
        if m.item(ui, "Copy", false, |ui, st| plain::menu_item(ui, st, "Copy", "Ctrl+C")).chosen.is_some() {
            s.log.push("Copy".into());
        }
        m.separator(ui, plain::separator);
        m.checkbox(ui, &mut s.wrap, "Word wrap", false, |ui, st| plain::menu_item(ui, st, "Word wrap", ""));
        let look = |ui: &mut Ui, st: &MenuItemState| _ = plain::menu_item(ui, st, "Share", "");
        m.submenu(ui, "Share", false, look, |ui, m| plain::menu(ui, |ui| m.add(ui, "By mail")));
        if s.long {
            m.add(ui, LONG);
        }
    });
    let tabs = Tabs::new("Settings", &mut s.tab).ui(ui, &items(["General", "Privacy", "About"]));
    tabs.panel(ui, |ui, key| ui.label(format!("Panel {key}")));
    Slider::new("Volume", &mut s.volume).disabled(off).ui(ui);
    Slider::new("Price", &mut s.price).disabled(off).ui(ui);
    Meter::new("Disk", 70.0).ui(ui);
    ProgressBar::new("Upload", Some(40.0)).ui(ui);
    ProgressBar::new("Waiting", None).ui(ui);
    ToggleButton::new(&mut s.bold, "Bold").disabled(off).ui(ui);
    ToggleGroup::one("Align", &items(["Left", "Center", "Right"]), &mut s.align).disabled(off).ui(ui);
    Separator::new().ui(ui);
    Disclosure::new("Details", &mut s.more).disabled(off).ui(ui, |ui| ui.label("What was hidden"));
    Accordion::new("Questions", &mut s.open).disabled(off).ui(ui, &items(["Why", "How", "When"]), |ui, key| _ = ui.label(format!("Answer {key}")));
    if Link::new("Read more").disabled(off).ui(ui).followed.is_some() {
        s.log.push("Read more".into());
    }
    NumberField::new("Guests", &mut s.guests).disabled(off).ui(ui);
    let save = Button::new("Save").ui(ui).response;
    Tooltip::new("Writes it to the disk").ui(&save);
}

fn user_of(s: S, width: f32) -> User<'static, S> {
    let h = Harness::builder().with_size(vec2(width, 1100.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

#[test]
fn all_can_be_used() {
    let mut u = user_of(S::default(), 420.0);
    u.click("Edit");
    u.click("Undo");
    u.click("Edit");
    u.click("Copy");
    u.click("Edit");
    u.click("Word wrap");
    assert_eq!((u.state().log.join(" "), u.state().wrap), ("Undo Copy".to_owned(), false));
    u.click("Privacy");
    u.click("Bold");
    u.click("Center");
    u.click("Details");
    u.click("How");
    u.click("Read more");
    let s = u.state();
    assert_eq!((s.tab, s.bold, s.align, s.more, s.open.as_slice()), (Some(2), true, Some(2), true, [2].as_slice()));
    assert_eq!(s.log.last().map(String::as_str), Some("Read more"));
    u.tab_to("Volume");
    u.key(Key::ArrowRight);
    assert_eq!(u.state().volume, [31.0]);
}

#[test]
fn it_is_accessible_and_says_nothing_twice() {
    for theme in [Theme::Dark, Theme::Light] {
        let mut u = user_of(S::default(), 420.0);
        u.harness().ctx.set_theme(theme);
        u.settle();
        Lint::default().target_size(24.0).assert(&u.root().accesskit_node());
        for label in ["Edit", "General", "Volume", "Disk", "70%", "Upload", "Bold", "Left", "Details", "Why", "Read more", "Guests"] {
            assert_eq!(u.query_all_by_role(Role::Label).filter(|n| n.accesskit_node().value().as_deref() == Some(label)).count(), 0, "{label}");
        }
        u.click("Edit");
        // Without the size of targets: what is half behind the menu counts as if it were beside it.
        Lint::default().assert(&u.root().accesskit_node());
        for item in ["Undo", "Copy", "Word wrap", "Share"] {
            assert!(u.rect(item).height() >= 24.0, "{item}");
        }
    }
}

/// Every state there is of these yes-or-no parts.
fn every(n: u32) -> impl Iterator<Item = Vec<bool>> {
    (0..1u32 << n).map(move |bits| (0..n).map(|i| bits & (1 << i) != 0).collect())
}

#[test]
fn no_state_changes_the_size() {
    let mut h = Harness::builder().with_size(vec2(400.0, 300.0)).build_ui_state(
        |ui: &mut Ui, seen: &mut Vec<(&'static str, egui::Vec2)>| {
            let mut at = |what, ui: &mut Ui, add: &mut dyn FnMut(&mut Ui) -> Rect| {
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(egui::pos2(10.0, 10.0), vec2(300.0, 40.0))));
                seen.push((what, add(&mut child).size()));
            };
            for b in every(6) {
                let control = ControlState { hovered: b[0], pressed: b[1], focused: b[2], focus_visible: b[3], disabled: b[4] };
                at("link", ui, &mut |ui| plain::link(ui, &control, "Read more"));
                at("toggle", ui, &mut |ui| plain::toggle(ui, &ToggleState { on: b[5], control, read_only: false }, "Bold"));
                at("tab", ui, &mut |ui| plain::tab(ui, &TabState { selected: b[5], control }, "General"));
                at("disclosure", ui, &mut |ui| plain::disclosure(ui, &DisclosureState { open: b[5], control }, "Details"));
                let st = MenuButtonState { open: b[5], hovered: b[0], pressed: b[1], focused: b[2], focus_visible: b[3], disabled: b[4] };
                at("menu button", ui, &mut |ui| plain::menu_button(ui, &st, "Edit"));
                let st =
                    MenuItemState { highlighted: b[5], hovered: b[0], pressed: b[1], focus_visible: b[3], disabled: b[4], checked: Some(b[2]), expanded: None };
                at("menu item", ui, &mut |ui| plain::menu_item(ui, &st, "Word wrap", "Alt+Z"));
            }
        },
        Vec::new(),
    );
    h.step();
    for what in ["link", "toggle", "tab", "disclosure", "menu button", "menu item"] {
        let of: Vec<_> = h.state().iter().filter(|s| s.0 == what).map(|s| s.1).collect();
        assert!(of.len() >= 64, "{what}");
        assert!(of.iter().all(|s| *s == of[0]), "{what}: {of:?}");
        assert!(of[0].min_elem() >= 24.0, "{what}: {:?}", of[0]);
    }
}

#[test]
fn links_and_what_is_on_can_be_read_in_both_themes() {
    for v in [Visuals::dark(), Visuals::light()] {
        for (what, a, b) in [
            ("a link", plain::link_color(&v), v.panel_fill),
            ("what is on", plain::on_text(&v), plain::on(&v)),
            ("a row under the pointer", v.widgets.hovered.text_color(), v.widgets.hovered.weak_bg_fill),
        ] {
            assert!(plain::contrast(a, b) >= 4.5, "{what}, dark {}: {}", v.dark_mode, plain::contrast(a, b));
        }
    }
}

#[test]
fn a_menu_is_as_wide_as_its_widest_row_from_the_first_frame() {
    for long in [false, true] {
        let mut u = user_of(S { long, ..S::default() }, 700.0);
        u.tab_to("Edit");
        u.key(Key::Enter);
        for frame in 0..4 {
            let of: Vec<_> = ["Undo", "Copy", "Word wrap", "Share"].map(|n| u.rect(n).x_range()).to_vec();
            assert!(of.iter().all(|r| *r == of[0]), "frame {frame}: {of:?}");
            assert_eq!(of[0].span() > 200.0, long, "frame {frame}: {of:?}");
            u.frames(1);
        }
    }
}

/// Also when a wider row comes later, and in no popup: a popup is measured again anyway.
#[test]
fn the_rows_of_a_menu_are_as_wide_as_one_that_comes_later() {
    let mut h = Harness::builder().with_size(vec2(600.0, 200.0)).build_ui_state(
        |ui: &mut Ui, (long, rows): &mut (bool, Vec<f32>)| {
            plain::menu(ui, |ui| {
                rows.clear();
                for text in ["Undo", if *long { LONG } else { "Copy" }] {
                    rows.push(plain::menu_item(ui, &MenuItemState::default(), text, "").width());
                }
            });
        },
        (false, Vec::new()),
    );
    h.run();
    h.state_mut().0 = true;
    h.step();
    let rows = &h.state().1;
    assert!(rows[0] > 200.0 && rows[0] == rows[1], "{rows:?}");
}

/// What a painter paints in a `Ui` that the app made.
fn painted(width: f32, paint: impl Fn(&mut Ui)) -> Vec<(String, Rect, Option<Color32>)> {
    let mut h = Harness::builder().with_size(vec2(width, 200.0)).build_ui(|ui| paint(ui));
    h.run();
    let shapes = h.output().shapes.iter();
    let text = |s: &egui::epaint::ClippedShape| match &s.shape {
        Shape::Text(t) => Some((t.galley.text().to_owned(), t.visual_bounding_rect(), t.override_text_color)),
        _ => None,
    };
    shapes.filter_map(text).collect()
}

#[test]
fn a_shortcut_has_room_beside_a_long_name() {
    let all = painted(600.0, |ui| {
        ui.set_max_width(120.0);
        plain::menu_item(ui, &MenuItemState::default(), LONG, "Ctrl+Shift+S");
    });
    let at = |t: &str| all.iter().find(|x| x.0 == t).unwrap_or_else(|| panic!("{t}: {all:?}")).1;
    assert!(at(LONG).right() + 8.0 < at("Ctrl+Shift+S").left(), "{all:?}");
}

#[test]
fn a_painter_fades_what_is_disabled_also_where_the_app_disabled_nothing() {
    let color = |disabled: bool| {
        let all = painted(300.0, |ui| {
            plain::link(ui, &ControlState { disabled, ..ControlState::default() }, "Read more");
        });
        all[0].2.expect("a colour")
    };
    assert!(color(true).a() < 160 && color(false).a() == 255);
}

fn texts(u: &mut User<'_, S>) -> Vec<(String, Rect, bool)> {
    fn all(shape: &Shape, out: &mut Vec<(String, Rect, bool)>) {
        match shape {
            Shape::Vec(v) => v.iter().for_each(|s| all(s, out)),
            Shape::Text(t) => out.push((t.galley.text().to_owned(), t.visual_bounding_rect(), t.galley.elided)),
            _ => (),
        }
    }
    let mut out = Vec::new();
    u.harness().output().shapes.iter().for_each(|s| all(&s.shape, &mut out));
    out
}

#[test]
fn it_stays_in_a_narrow_place() {
    let mut u = user_of(S { more: true, open: vec![1], ..S::default() }, 180.0);
    for (text, rect, _) in texts(&mut u).into_iter().filter(|t| !t.0.is_empty()) {
        assert!(rect.left() >= 0.0 && rect.right() <= 180.5, "{text}: {rect:?}");
    }
    for name in ["Edit", "Volume", "Disk", "Left", "Center", "Right", "Details", "Why", "Guests", "Decrease Guests"] {
        let rect = u.rect(name);
        assert!(rect.right() <= 180.5, "{name}: {rect:?}");
    }
    assert!(u.rect("Right").top() > u.rect("Left").bottom(), "a group that has no room in a row");
    let tops = ["General", "Privacy", "About"].map(|n| u.rect(n).top());
    assert!(tops[2] > tops[0], "the tabs go on in the next line: {tops:?}");
}

#[test]
fn right_to_left_all_is_the_other_way_round() {
    for (tag, rtl) in [("en-US", false), ("ar-EG", true)] {
        let mut u = user_of(S::default(), 420.0);
        bisque_ui::set_locale(&u.harness().ctx, Locale::new(tag));
        u.settle();
        u.click("Edit");
        let (row, all) = (u.rect("Copy"), texts(&mut u));
        let at = |t: &str| all.iter().find(|x| x.0 == t).unwrap_or_else(|| panic!("{t}")).1.center().x;
        assert_eq!(at("Copy") > row.center().x, rtl, "{tag}: the name is at the start");
        assert_eq!(at("Ctrl+C") < row.center().x, rtl, "{tag}: the shortcut at the end");
        assert_eq!(at("Disk") > 210.0, rtl, "{tag}: a meter's name");
        assert_eq!(at("Why") > 210.0, rtl, "{tag}: a question");
    }
}

#[test]
fn what_is_disabled_is_faded_and_does_nothing() {
    let mut u = user_of(S { disabled: true, ..S::default() }, 420.0);
    for name in ["Bold", "Center", "Details", "Why", "Read more", "Edit"] {
        let at = u.rect(name).center();
        u.click_at(at);
    }
    let s = u.state();
    assert!(!s.bold && s.align == Some(1) && !s.more && s.open.is_empty() && s.log.is_empty());
    let faded = |u: &mut User<'_, S>, text: &str| {
        u.harness()
            .output()
            .shapes
            .iter()
            .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == text && t.override_text_color.is_some_and(|c| (100..=140).contains(&c.a()))))
    };
    for text in ["Bold", "Center", "Details", "Why", "Read more", "Edit"] {
        assert!(faded(&mut u, text), "{text}");
    }
    assert!(!faded(&mut u, "General"), "a tab that can be used");
}

#[test]
fn nothing_moves_when_nothing_happens() {
    let mut u = user_of(S { more: true, ..S::default() }, 420.0);
    let shapes = |u: &mut User<'_, S>| {
        u.harness().step();
        format!("{:?}", u.harness().output().shapes)
    };
    let first = shapes(&mut u);
    for _ in 0..30 {
        assert!(shapes(&mut u) == first, "also a progress bar that doesn't know how far it is");
    }
}

#[test]
fn a_bar_is_as_full_as_its_value() {
    for (value, share) in [(0.0, 0.0), (25.0, 0.25), (100.0, 1.0)] {
        let mut h = Harness::builder().with_size(vec2(300.0, 80.0)).build_ui(move |ui| _ = Meter::new("Disk", value).ui(ui));
        h.run();
        let on = plain::on(&h.ctx.global_style().visuals);
        let full: f32 =
            h.output().shapes.iter().filter_map(|s| if let Shape::Rect(r) = &s.shape { (r.fill == on).then_some(r.rect.width()) } else { None }).sum();
        let whole = h
            .output()
            .shapes
            .iter()
            .filter_map(|s| {
                if let Shape::Rect(r) = &s.shape {
                    (r.stroke.color != Color32::TRANSPARENT && r.rect.height() < 10.0).then_some(r.rect.width())
                } else {
                    None
                }
            })
            .fold(0.0, f32::max);
        assert!((full - whole * share).abs() < 1.0, "{value}: {full} of {whole}");
    }
}

#[test]
fn vertical_tabs_are_below_each_other() {
    let mut h = Harness::builder().with_size(vec2(300.0, 300.0)).build_ui_state(
        |ui: &mut Ui, tab: &mut Option<u32>| _ = Tabs::new("Settings", tab).orientation(Orientation::Vertical).ui(ui, &items(["General", "Privacy", "About"])),
        Some(1),
    );
    bisque_ui::install(&h.ctx);
    h.run();
    let u = User::new(h);
    let [a, b, c] = ["General", "Privacy", "About"].map(|n| u.rect(n));
    assert!(a.bottom() <= b.top() && b.bottom() <= c.top() && a.left() == b.left(), "{a:?} {b:?} {c:?}");
}
