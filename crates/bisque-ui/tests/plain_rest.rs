//! The plain look of calendars, date fields, colours, codes, grids, bars and rows of buttons.

use bisque_test::{Lint, User};
use bisque_ui::core::{Date, DateRange};
use bisque_ui::{
    plain, Button, ButtonGroup, Calendar, Channel, CodeField, Collection, Color, ColorArea, ColorField, ColorSlider, ColorSwatch, ColorWheel, Column,
    ContextMenu, DateField, DatePicker, DateRangePicker, Grid, Item, Locale, Menubar, Sort, Toolbar,
};
use egui::accesskit::Role;
use egui::{vec2, Key, Theme, Ui};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

fn date(y: i32, m: u8, d: u8) -> Date {
    Date::new(y, m, d).expect("a day")
}

struct S {
    day: Option<Date>,
    stay: Option<DateRange>,
    typed: Option<Date>,
    picked: Option<Date>,
    trip: Option<DateRange>,
    color: Color,
    code: String,
    row: Option<u32>,
    sort: Option<Sort>,
    months: usize,
    rows: Collection<u32>,
    wrap: bool,
    side: u32,
    log: Vec<&'static str>,
}

impl Default for S {
    fn default() -> Self {
        Self {
            day: Some(date(2026, 12, 9)),
            stay: Some(DateRange::new(date(2026, 12, 15), date(2026, 12, 18))),
            typed: Some(date(2026, 12, 9)),
            picked: Some(date(2026, 12, 9)),
            trip: Some(DateRange::new(date(2026, 12, 15), date(2026, 12, 18))),
            color: Color::parse_hex("#2f6fed").expect("a colour"),
            code: "12".into(),
            row: None,
            sort: None,
            months: 1,
            rows: Collection::new([(1, "Plan"), (2, "Notes")].into_iter().map(|(k, n)| Item::new(k, n)).collect()),
            wrap: true,
            side: 1,
            log: Vec::new(),
        }
    }
}

fn dates(ui: &mut Ui, s: &mut S) {
    ui.spacing_mut().item_spacing.y = 8.0;
    let today = date(2026, 12, 10);
    Calendar::new("Day", &mut s.day, today).months(s.months).ui(ui);
    Calendar::range("Stay", &mut s.stay, today).unavailable(|d| d.day() == 24).ui(ui);
    DateField::new("Born", &mut s.typed, today).max(today).ui(ui);
    DatePicker::new("Meeting", &mut s.picked, today).ui(ui);
    DateRangePicker::new("Trip", &mut s.trip, today).ui(ui);
}

fn others(ui: &mut Ui, s: &mut S) {
    ui.spacing_mut().item_spacing.y = 12.0;
    Menubar::new("App").ui(ui, |ui, bar| {
        bar.add(ui, "File", |ui, m| {
            if m.add(ui, "New") {
                s.log.push("new");
            }
            m.add_separator(ui);
            m.add_checkbox(ui, &mut s.wrap, "Word wrap");
        });
        bar.add(ui, "View", |ui, m| {
            m.add_radio(ui, &mut s.side, 1, "Left side");
            m.add_radio(ui, &mut s.side, 2, "Right side");
            m.add_menu(ui, "Zoom", |ui, m| m.add(ui, "Larger"));
        });
    });
    Toolbar::new("Edit").ui(ui, |ui| {
        if Button::new("Cut").ui(ui).pressed.is_some() {
            s.log.push("cut");
        }
        Button::new("Paste").ui(ui);
    });
    ButtonGroup::new("Answer").ui(ui, |ui| {
        Button::new("Yes").ui(ui);
        Button::new("No").ui(ui);
    });
    ColorArea::new("Colour", &mut s.color).ui(ui, vec2(200.0, 100.0));
    ColorSlider::new(Channel::Hue, &mut s.color).ui(ui, 200.0);
    ColorSlider::new(Channel::Alpha, &mut s.color).ui(ui, 200.0);
    ColorWheel::new(&mut s.color).label("Wheel").ui(ui, 120.0);
    ColorSwatch::new(&s.color).ui(ui, vec2(32.0, 32.0));
    ColorField::new("Hex", &mut s.color).ui(ui);
    CodeField::new("Code", &mut s.code, 6).description("It is in the mail.").ui(ui);
    let columns = [Column::new("Name").sortable(true), Column::new("Size")];
    let of = |item: &Item<u32>, column: usize| if column == 0 { item.label.to_string() } else { format!("{} KB", item.key) };
    Grid::single("Files", &columns, &s.rows, &mut s.row).sort(&mut s.sort).ui(ui, of);
    let target = Button::new("Right here").ui(ui).response;
    ContextMenu::new("Actions").ui(&target, |ui, m| {
        if m.add(ui, "Rename") {
            s.log.push("rename");
        }
    });
}

fn user(scene: fn(&mut Ui, &mut S), width: f32) -> User<'static, S> {
    let h = Harness::builder().with_size(vec2(width, 1200.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, S::default());
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

#[test]
fn a_date_is_chosen_and_typed() {
    let mut u = user(dates, 480.0);
    u.tab_to("month, Meeting");
    u.type_text("11");
    let opener = u.query_all_by(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.contains("Meeting"))).map(|n| n.rect().center()).next();
    u.click_at(opener.expect("the button that opens the calendar"));
    u.key(Key::ArrowRight);
    u.key(Key::Enter);
    assert_eq!(u.state().picked, Some(date(2026, 11, 10)));
}

#[test]
fn it_is_accessible_and_says_nothing_twice() {
    for (scene, labels) in [
        (dates as fn(&mut Ui, &mut S), ["Born", "Meeting", "Trip", "December 2026"].as_slice()),
        (others, ["File", "Cut", "Yes", "Hex", "Code", "It is in the mail."].as_slice()),
    ] {
        for theme in [Theme::Dark, Theme::Light] {
            let mut u = user(scene, 480.0);
            u.harness().ctx.set_theme(theme);
            // Each month has a title then.
            u.state_mut().months = 2;
            u.settle();
            Lint::default().target_size(24.0).assert(&u.root().accesskit_node());
            for label in labels {
                assert_eq!(u.query_all_by_role(Role::Label).filter(|n| n.accesskit_node().value().as_deref() == Some(label)).count(), 0, "{label}");
            }
        }
    }
}

#[test]
fn it_stays_in_a_narrow_place_and_right_to_left() {
    for (scene, months) in [(dates as fn(&mut Ui, &mut S), 1), (dates, 3), (others, 1)] {
        for tag in ["en-US", "ar-EG"] {
            for width in [240.0, 480.0, 900.0] {
                let mut u = user(scene, width);
                bisque_ui::set_locale(&u.harness().ctx, Locale::new(tag));
                u.state_mut().months = months;
                u.settle();
                u.frames(2);
                let screen = u.harness().ctx.content_rect().expand(0.5);
                for node in u.query_all_by(|n| matches!(n.role(), Role::Button | Role::SpinButton | Role::Slider | Role::MenuItem | Role::ComboBox)) {
                    let r = node.rect();
                    assert!(r.left() >= screen.left() && r.right() <= screen.right(), "{tag} {width} {months}: {:?} {r:?}", node.accesskit_node().label());
                }
            }
        }
    }
}

#[test]
fn months_are_beside_each_other_where_there_is_room() {
    let first_days = |width: f32| {
        let mut u = user(dates, width);
        u.state_mut().months = 2;
        u.settle();
        u.frames(2);
        let mut grids: Vec<_> = u.query_all_by_role(Role::Grid).map(|n| n.rect()).collect();
        grids.truncate(2);
        (grids[0], grids[1])
    };
    let (a, b) = first_days(600.0);
    assert!((a.top() - b.top()).abs() < 1.0 && b.left() > a.right(), "{a:?} {b:?}");
    let (a, b) = first_days(300.0);
    assert!((a.left() - b.left()).abs() < 1.0 && b.top() > a.bottom(), "{a:?} {b:?}");
}

#[test]
fn menus_and_buttons_do_what_they_say() {
    let mut u = user(others, 480.0);
    u.click("File");
    u.click("New");
    u.click("File");
    u.click("Word wrap");
    u.click("View");
    u.click("Right side");
    u.click("Cut");
    u.right_click("Right here");
    u.click("Rename");
    let s = u.state();
    assert_eq!((s.log.as_slice(), s.wrap, s.side), (["new", "cut", "rename"].as_slice(), false, 2));
}

#[test]
fn a_column_sorts_and_a_row_is_chosen() {
    let mut u = user(others, 480.0);
    u.click("Name");
    assert!(u.state().sort.is_some());
    u.click("Notes");
    assert_eq!(u.state().row, Some(2));
}

#[test]
fn a_range_is_as_wide_as_one_date() {
    let mut u = user(dates, 480.0);
    let opener = |u: &mut User<'_, S>, name: &str| {
        let all = u.query_all_by(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.contains(name))).map(|n| n.rect().right()).next();
        all.unwrap_or_else(|| panic!("{name}"))
    };
    let (one, two) = (opener(&mut u, "Meeting"), opener(&mut u, "Trip"));
    assert!((one - two).abs() < 0.6, "{one} {two}");
}

#[test]
fn a_chosen_day_can_be_read() {
    for v in [egui::Visuals::dark(), egui::Visuals::light()] {
        assert!(plain::contrast(plain::on(&v), plain::on_text(&v)) >= 4.5);
    }
}
