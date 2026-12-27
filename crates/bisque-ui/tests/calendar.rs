//! Calendar (issue 13, first part): the date grid of the APG's date picker dialog, cases ported from
//! React Aria (`Calendar.test.js`, `CalendarBase.test.js`, `useCalendar.test.js`), plus battle,
//! stress and model tests.

use bisque_test::User;
use bisque_ui::core::locale::Direction;
use bisque_ui::core::{Date, English, Strings, Weekday};
use bisque_ui::{Button, Calendar, CalendarDay, Dialog, Locale, PointerType, Select};
use egui::accesskit::{Action, AriaCurrent, Role};
use egui::{Event, Id, Key, Modifiers, PointerButton, Rect, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

fn d(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap_or_else(|| panic!("{year}-{month}-{day}"))
}

/// What a day is called.
fn name(year: i32, month: u8, day: u8) -> String {
    English.full_date(d(year, month, day)).into_owned()
}

struct S {
    value: Option<Date>,
    today: Date,
    months: usize,
    page: Option<usize>,
    min: Option<Date>,
    max: Option<Date>,
    taken: Vec<Date>,
    read_only: bool,
    disabled: bool,
    first_day: Option<Weekday>,
    outside: Option<bool>,
    weeks: bool,
    start_at: Option<Date>,
    tag: &'static str,
    rtl: bool,
    /// The app keeps its value, whatever is chosen.
    rejects: bool,
    /// A button for today.
    go: Option<Date>,
    /// Lists of months and of years.
    pickers: bool,
    scroll: bool,
    log: Vec<String>,
    chosen: usize,
    /// Keys that the calendar left.
    left: Vec<String>,
    /// This frame's days, and the title above them.
    days: Vec<CalendarDay>,
    title: String,
    current: Option<Date>,
    frames: usize,
}

impl Default for S {
    fn default() -> Self {
        S {
            value: Some(d(2026, 12, 10)),
            today: d(2026, 12, 24),
            months: 1,
            page: None,
            min: None,
            max: None,
            taken: Vec::new(),
            read_only: false,
            disabled: false,
            first_day: None,
            outside: None,
            weeks: false,
            start_at: None,
            tag: "en-US",
            rtl: false,
            rejects: false,
            go: None,
            pickers: false,
            scroll: false,
            log: Vec::new(),
            chosen: 0,
            left: Vec::new(),
            days: Vec::new(),
            title: String::new(),
            current: None,
            frames: 0,
        }
    }
}

fn at_value(value: Date) -> S {
    S { value: Some(value), ..S::default() }
}

fn calendar(ui: &mut egui::Ui, s: &mut S) {
    s.days.clear();
    let mut value = s.value;
    let off = s.disabled;
    let S { months, page, taken, days, title, go, pickers, .. } = s;
    let mut calendar = Calendar::new("Departure", &mut value, s.today).months(*months).min(s.min).max(s.max).unavailable(|date| taken.contains(&date));
    calendar = calendar.read_only(s.read_only).disabled(s.disabled).week_numbers(s.weeks);
    if let Some(page) = page {
        calendar = calendar.page(*page);
    }
    if let Some(day) = s.first_day {
        calendar = calendar.first_day(day);
    }
    if let Some(outside) = s.outside {
        calendar = calendar.outside_days(outside);
    }
    if let Some(date) = s.start_at {
        calendar = calendar.start_at(date);
    }
    let out = calendar.show(ui, |ui, cal| {
        ui.horizontal(|ui| {
            cal.previous(ui, |ui, _| ui.label("<"));
            cal.next(ui, |ui, _| ui.label(">"));
            if let Some(date) = *go {
                if Button::new("Go").show(ui, |ui, _| ui.label("Go")).pressed.is_some() {
                    cal.go_to(date);
                }
            }
        });
        if *pickers {
            ui.horizontal(|ui| {
                // For a list that is no `Select`: the calendar says that it is disabled.
                cal.month_picker(|p| {
                    assert_eq!(p.disabled, off);
                    Select::single(&p.label, &p.items, &mut p.value).disabled(p.disabled).ui(ui)
                });
                cal.year_picker(20, |p| Select::single(&p.label, &p.items, &mut p.value).disabled(p.disabled).ui(ui));
            });
        }
        *title = cal.title();
        ui.horizontal(|ui| {
            for month in 0..*months {
                let head = |ui: &mut egui::Ui, h: &bisque_ui::CalendarHeading<'_>| drop(ui.label(&*h.text));
                cal.month(ui, month, head, |ui, day| {
                    days.push(*day);
                    ui.label(day.date.day().to_string());
                });
            }
        });
    });
    s.current = Some(out.current);
    if let Some(how) = out.changed {
        s.log.push(format!("{} {how:?}", value.expect("a date")));
    }
    s.chosen += usize::from(out.chosen.is_some());
    if !s.rejects {
        s.value = value;
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    s.frames += 1;
    let locale = Locale::new(s.tag);
    bisque_ui::set_locale(ui.ctx(), if s.rtl { locale.direction(Direction::Rtl) } else { locale });
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    if s.scroll {
        egui::ScrollArea::vertical().max_height(90.0).show(ui, |ui| calendar(ui, s));
    } else {
        calendar(ui, s);
    }
    let left = ui.input(|i| {
        let of = |e: &Event| match e {
            Event::Key { key, pressed: true, .. } => Some(format!("{key:?}")),
            _ => None,
        };
        i.events.iter().filter_map(of).collect::<Vec<_>>()
    });
    s.left.extend(left);
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn harness(s: S) -> Harness<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(900.0, 420.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    h
}

fn user(s: S) -> User<'static, S> {
    User::new(harness(s))
}

fn on_days(s: S) -> User<'static, S> {
    let mut u = user(s);
    u.tab_to("Next month");
    u.tab();
    assert_eq!(u.focused_role(), Some(Role::Grid));
    u
}

/// The current day as a screen reader gets it: the active descendant of what has the focus.
fn at(u: &User<'_, S>) -> String {
    let active = u.query_all_by_role(Role::Grid).find_map(|n| n.accesskit_node().active_descendant());
    active.and_then(|n| n.label()).unwrap_or_default()
}

/// The names of the months.
fn grids(u: &User<'_, S>) -> Vec<String> {
    u.query_all_by_role(Role::Grid).filter_map(|n| n.accesskit_node().label()).collect()
}

/// The days that aren't disabled, for a screen reader.
fn enabled(u: &User<'_, S>) -> usize {
    u.query_all_by_role(Role::GridCell).filter(|n| !n.accesskit_node().is_disabled()).count()
}

fn selected(u: &User<'_, S>) -> Vec<String> {
    let cells = u.query_all_by_role(Role::GridCell).map(|n| n.accesskit_node());
    cells.filter(|n| n.data().is_selected() == Some(true)).filter_map(|n| n.label()).collect()
}

fn can(u: &User<'_, S>, name: &str, action: Action) -> bool {
    u.find(name).accesskit_node().data().supports_action(action)
}

fn keys(u: &mut User<'_, S>, steps: &[(Key, String)]) {
    for (key, expected) in steps {
        u.key(*key);
        assert_eq!(at(u), *expected, "{key:?}");
    }
}

// --- what it says ---------------------------------------------------------------------------

#[test]
fn apg_the_grid_its_headings_and_days_say_what_they_are() {
    let u = user(S::default());
    let group = u.find("Departure").accesskit_node();
    assert_eq!(group.role(), Role::Group);
    let grid = u.get_by_role(Role::Grid).accesskit_node();
    assert_eq!((grid.label().as_deref(), grid.data().row_count(), grid.data().column_count()), (Some("December 2026"), Some(6), Some(7)));
    let rows: Vec<_> = grid.children().filter(|n| n.role() == Role::Row).collect();
    let indices: Vec<_> = rows.iter().map(|r| r.data().row_index()).collect();
    assert_eq!(indices, (0..6).map(Some).collect::<Vec<_>>(), "the headings and five weeks");
    let heads: Vec<_> = rows[0].children().map(|n| (n.role(), n.label().unwrap(), n.data().column_index())).collect();
    let days = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
    assert_eq!(heads, days.iter().enumerate().map(|(i, d)| (Role::ColumnHeader, (*d).to_owned(), Some(i))).collect::<Vec<_>>());
    let cells: Vec<_> = rows[1..].iter().flat_map(|r| r.children()).filter(|n| n.role() == Role::GridCell).collect();
    assert_eq!(cells.len(), 31, "each day once, and none of the months around");
    for (i, cell) in cells.iter().enumerate() {
        let day = i as u8 + 1;
        let (full, today) = (name(2026, 12, day), day == 24);
        assert_eq!(cell.label(), Some(if today { format!("Today, {full}") } else { full }));
        assert_eq!((cell.data().row_index(), cell.data().column_index()), (Some((i + 2) / 7 + 1), Some((i + 2) % 7)), "{day}");
        assert_eq!(cell.data().is_selected(), Some(day == 10));
        assert_eq!(cell.data().aria_current(), today.then_some(AriaCurrent::Date));
        assert!(cell.data().supports_action(Action::Click) && cell.data().supports_action(Action::Focus));
    }
}

/// The number that is drawn is not said once more after the date.
#[test]
fn a_day_is_read_once() {
    let u = user(S::default());
    let said = bisque_test::sr::read_all(&u.root().accesskit_node());
    let with = |text: &str| said.iter().filter(|s| s.contains(text)).count();
    assert_eq!(with("December 1, 2026"), 1);
    assert!(!said.iter().any(|s| s == "1" || s == "Sun"), "{said:?}");
    assert_eq!((with("November"), with("January")), (0, 0), "{said:?}");
}

/// React Aria: "should set aria-readonly when isReadOnly".
#[test]
fn react_aria_read_only_is_gone_through_and_nothing_is_chosen() {
    let mut u = on_days(S { read_only: true, ..S::default() });
    assert!(u.get_by_role(Role::Grid).accesskit_node().data().is_read_only());
    keys(&mut u, &[(Key::ArrowLeft, name(2026, 12, 9))]);
    u.key(Key::Enter);
    u.key(Key::Space);
    u.click(&name(2026, 12, 17));
    assert_eq!((u.state().value, u.state().chosen, at(&u)), (Some(d(2026, 12, 10)), 0, name(2026, 12, 17)));
    assert!(!can(&u, &name(2026, 12, 16), Action::Click));
}

/// React Aria: "should set aria-disabled when isDisabled", "does not select a date on click if
/// isDisabled".
#[test]
fn react_aria_disabled_is_no_tab_stop_and_ignores_everything() {
    let mut u = user(S { disabled: true, go: Some(d(2000, 1, 1)), ..S::default() });
    assert!(u.get_by_role(Role::Grid).accesskit_node().is_disabled());
    assert_eq!(enabled(&u), 0);
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    for what in [name(2026, 12, 17), "Next month".to_owned(), "Previous month".to_owned(), "Go".to_owned()] {
        u.click(&what);
        u.at(&what, Action::Click);
    }
    assert_eq!((u.state().value, u.state().chosen, grids(&u)), (Some(d(2026, 12, 10)), 0, vec!["December 2026".to_owned()]));
    assert!(u.state().days.iter().all(|d| d.disabled && !d.active && !d.hovered && !d.pressed));
}

/// React Aria: "should set aria-disabled on cells outside the valid date range", "First available
/// date", "Last available date".
#[test]
fn react_aria_days_outside_the_minimum_and_maximum_are_disabled() {
    let mut u = user(S { min: Some(d(2019, 2, 5)), max: Some(d(2019, 2, 15)), ..at_value(d(2019, 2, 8)) });
    assert_eq!(enabled(&u), 11);
    for day in [3, 4, 16, 17] {
        u.click(&name(2019, 2, day));
        u.at(&name(2019, 2, day), Action::Focus);
    }
    assert_eq!((u.state().value, u.state().chosen), (Some(d(2019, 2, 8)), 0));
    let more = |u: &User<'_, S>, day| u.find(&name(2019, 2, day)).accesskit_node().description();
    assert_eq!((more(&u, 5).as_deref(), more(&u, 6), more(&u, 15).as_deref()), (Some("First available date"), None, Some("Last available date")));
    u.click(&name(2019, 2, 5));
    u.click(&name(2019, 2, 15));
    assert_eq!(u.state().log, ["2019-02-05 Mouse", "2019-02-15 Mouse"]);
    u.key(Key::ArrowRight);
    assert_eq!(at(&u), name(2019, 2, 15), "nothing after it");
}

/// React Aria: "should set aria-disabled on cells for which isDateUnavailable returns true"; here they
/// can still be gone to (APG: a disabled cell stays focusable).
#[test]
fn react_aria_unavailable_days_are_reachable_but_not_chosen() {
    let mut u = on_days(S { taken: vec![d(2026, 12, 11), d(2026, 12, 24)], ..S::default() });
    u.spoken();
    u.key(Key::ArrowRight);
    assert_eq!(u.spoken(), [format!("{}, unavailable", name(2026, 12, 11))]);
    u.key(Key::Enter);
    u.key(Key::Space);
    let today = format!("Today, {}", name(2026, 12, 24));
    u.click(&today);
    u.at(&name(2026, 12, 11), Action::Click);
    assert_eq!((u.state().value, u.state().chosen), (Some(d(2026, 12, 10)), 0));
    assert!(!can(&u, &today, Action::Click) && can(&u, &today, Action::Focus));
    let seen: Vec<_> = u.state().days.iter().filter(|d| d.unavailable).map(|d| (d.date, d.disabled)).collect();
    assert_eq!(seen, [(d(2026, 12, 11), false), (d(2026, 12, 24), false)]);
    u.click(&name(2026, 12, 12));
    assert_eq!(u.state().value, Some(d(2026, 12, 12)));
}

#[test]
fn the_words_come_from_the_locale() {
    struct German;
    impl Strings for German {
        fn month_name(&self, _: u8) -> std::borrow::Cow<'_, str> {
            "Dezember".into()
        }
        fn full_date(&self, date: Date) -> std::borrow::Cow<'_, str> {
            format!("{}. {} {}", date.day(), self.month_name(date.month()), date.year()).into()
        }
        fn today(&self, date: &str) -> std::borrow::Cow<'_, str> {
            format!("Heute, {date}").into()
        }
        fn next_months(&self, _: usize) -> std::borrow::Cow<'_, str> {
            "Weiter".into()
        }
    }
    let h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).build_ui_state(
        |ui, s: &mut S| {
            bisque_ui::set_locale(ui.ctx(), Locale::new("de").strings(German));
            calendar(ui, s);
        },
        S::default(),
    );
    bisque_ui::install(&h.ctx);
    let u = User::new(h);
    assert_eq!((grids(&u), u.state().title.as_str()), (vec!["Dezember 2026".to_owned()], "Dezember 2026"));
    assert!(u.exists("Heute, 24. Dezember 2026") && u.exists("Weiter"));
    assert_eq!(u.state().days[0].date.weekday(), Weekday::Monday, "as in Germany");
}

/// React Aria `useCalendar.test.js`, "firstDayOfWeek".
#[test]
fn react_aria_the_first_day_of_the_week() {
    use Weekday::*;
    let first = |tag, day| {
        let u = user(S { tag, first_day: day, ..at_value(d(2024, 1, 1)) });
        u.state().days[0].date
    };
    for (tag, day, date) in [
        ("en-US", None, d(2023, 12, 31)),
        ("en-US", Some(Sunday), d(2023, 12, 31)),
        ("en-US", Some(Monday), d(2024, 1, 1)),
        ("en-US", Some(Tuesday), d(2023, 12, 26)),
        ("en-US", Some(Saturday), d(2023, 12, 30)),
        ("fr-FR", None, d(2024, 1, 1)),
        ("fr-FR", Some(Friday), d(2023, 12, 29)),
    ] {
        assert_eq!(first(tag, day), date, "{tag} {day:?}");
    }
}

#[test]
fn week_numbers_are_those_of_iso_8601() {
    for first_day in [Weekday::Monday, Weekday::Sunday, Weekday::Saturday] {
        let u = user(S { weeks: true, first_day: Some(first_day), ..S::default() });
        let grid = u.get_by_role(Role::Grid).accesskit_node();
        assert_eq!(grid.data().column_count(), Some(8));
        // A sixth row with days of January only is for the eye.
        let shown = |n: &egui_kittest::Node<'_>| !n.accesskit_node().parent().is_some_and(|row| row.data().is_hidden());
        let heads: Vec<_> = u.query_all_by_role(Role::RowHeader).filter(shown).filter_map(|n| n.accesskit_node().label()).collect();
        assert_eq!(heads, ["Week 49", "Week 50", "Week 51", "Week 52", "Week 53"], "{first_day:?}");
        assert!(u.get_by_role_and_label(Role::ColumnHeader, "Week").rect().right() <= u.rect("Sunday").left().min(u.rect("Monday").left()));
        let column = u.find(&name(2026, 12, 10)).accesskit_node().data().column_index();
        assert_eq!(column, Some(1 + Weekday::Thursday.days_after(first_day)));
    }
}

// --- keyboard -------------------------------------------------------------------------------

/// APG: one Tab stop, on the chosen day, else today; React Aria: "should focus the selected date if
/// autoFocus is set", "should focus today if autoFocus is set and there is no selected value".
#[test]
fn apg_the_days_are_one_tab_stop() {
    let mut u = user(S { months: 2, page: Some(1), ..S::default() });
    u.tab_to("Before");
    for stop in ["Previous month", "Next month", "December 2026", "After"] {
        u.tab();
        assert_eq!(u.focused().as_deref(), Some(stop));
        assert_eq!(at(&u), if stop == "December 2026" { name(2026, 12, 10) } else { String::new() }, "{stop}");
    }
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("December 2026"));
    let u = on_days(S { value: None, ..S::default() });
    assert_eq!(at(&u), format!("Today, {}", name(2026, 12, 24)));
    let u = on_days(S { value: None, start_at: Some(d(2019, 6, 5)), ..S::default() });
    assert_eq!(at(&u), name(2019, 6, 5), "React Aria: defaultFocusedValue");
    let u = on_days(S { value: None, start_at: Some(d(2019, 6, 5)), min: Some(d(2019, 7, 5)), ..S::default() });
    assert_eq!(at(&u), name(2019, 7, 5), "React Aria: should constrain defaultFocusedValue");
}

#[test]
fn apg_keys_of_the_date_grid() {
    let mut u = on_days(S::default());
    let steps = [
        (Key::ArrowRight, name(2026, 12, 11)),
        (Key::ArrowDown, name(2026, 12, 18)),
        (Key::ArrowLeft, name(2026, 12, 17)),
        (Key::ArrowUp, name(2026, 12, 10)),
        (Key::Home, name(2026, 12, 6)),
        (Key::End, name(2026, 12, 12)),
        (Key::PageDown, name(2027, 1, 12)),
        (Key::PageUp, name(2026, 12, 12)),
    ];
    keys(&mut u, &steps);
    for (modifiers, key, to) in [
        (Modifiers::SHIFT, Key::PageDown, name(2027, 12, 12)),
        (Modifiers::SHIFT, Key::PageUp, name(2026, 12, 12)),
        (Modifiers::COMMAND, Key::Home, name(2026, 12, 1)),
        (Modifiers::COMMAND, Key::End, name(2026, 12, 31)),
    ] {
        u.chord(modifiers, key);
        assert_eq!(at(&u), to, "{key:?}");
    }
    keys(&mut u, &[(Key::ArrowRight, name(2027, 1, 1))]);
    assert_eq!((grids(&u), u.state().title.as_str()), (vec!["January 2027".to_owned()], "January 2027"));
    assert_eq!((u.state().value, u.state().chosen), (Some(d(2026, 12, 10)), 0), "moving chooses nothing");
    assert_eq!(u.focused().as_deref(), Some("January 2027"));
}

/// React Aria: "selects a date on keyDown Enter/Space (uncontrolled)" and "(controlled)".
#[test]
fn react_aria_enter_and_space_choose() {
    for rejects in [false, true] {
        let mut u = on_days(S { rejects, ..at_value(d(2019, 6, 5)) });
        u.key(Key::ArrowLeft);
        u.key(Key::Enter);
        u.key(Key::ArrowLeft);
        u.key(Key::Space);
        assert_eq!(u.state().log, ["2019-06-04 Keyboard", "2019-06-03 Keyboard"]);
        assert_eq!((at(&u), selected(&u)), (name(2019, 6, 3), vec![name(2019, 6, if rejects { 5 } else { 3 })]));
        u.key(Key::Space);
        assert_eq!(u.state().chosen, 3, "the same one again is chosen, for a popup to close");
        assert_eq!(u.state().log.len(), if rejects { 3 } else { 2 }, "but it didn't change");
    }
}

#[test]
fn react_aria_right_to_left_mirrors_the_arrows_and_the_columns() {
    let mut u = on_days(S { rtl: true, weeks: true, ..S::default() });
    keys(&mut u, &[(Key::ArrowLeft, name(2026, 12, 11)), (Key::ArrowRight, name(2026, 12, 10)), (Key::Home, name(2026, 12, 6))]);
    let x = |n: &str| u.rect(n).center().x;
    assert!(x("Week 50") > x(&name(2026, 12, 6)) && x(&name(2026, 12, 6)) > x(&name(2026, 12, 7)));
    assert!((x("Sunday") - x(&name(2026, 12, 6))).abs() < 0.1, "under its heading");
}

#[test]
fn keys_the_calendar_does_not_use_reach_the_app() {
    let mut u = on_days(S::default());
    u.state_mut().left.clear();
    u.key(Key::Escape);
    u.key(Key::A);
    u.chord(Modifiers::ALT, Key::ArrowRight);
    u.chord(Modifiers::COMMAND, Key::PageDown);
    u.chord(Modifiers::COMMAND, Key::ArrowRight);
    assert_eq!(u.state().left, ["Escape", "A", "ArrowRight", "PageDown", "ArrowRight"]);
    assert_eq!((at(&u), u.focused_role()), (name(2026, 12, 10), Some(Role::Grid)));
    u.state_mut().left.clear();
    for key in [Key::ArrowRight, Key::ArrowUp, Key::PageDown, Key::Home, Key::Enter, Key::Space] {
        u.key(key);
    }
    assert!(u.state().left.is_empty(), "{:?}", u.state().left);
}

// --- pointer and buttons --------------------------------------------------------------------

/// React Aria: "selects a date on click (uncontrolled)" and "(controlled)".
#[test]
fn react_aria_a_click_chooses_and_focuses_the_days() {
    for rejects in [false, true] {
        let mut u = user(S { rejects, ..at_value(d(2019, 6, 5)) });
        u.click(&name(2019, 6, 17));
        assert_eq!(u.state().log, ["2019-06-17 Mouse"]);
        assert_eq!(selected(&u), [name(2019, 6, if rejects { 5 } else { 17 })]);
        assert_eq!((u.focused_role(), at(&u)), (Some(Role::Grid), name(2019, 6, 17)));
        assert!(u.state().days.iter().all(|d| !d.focus_visible), "no ring for the pointer");
        u.key(Key::ArrowRight);
        assert_eq!(at(&u), name(2019, 6, 18));
        assert_eq!(u.state().days.iter().filter(|d| d.focus_visible).count(), 1);
    }
}

#[test]
fn a_press_on_a_day_outside_the_month_goes_there() {
    let mut u = user(S::default());
    let day = |u: &User<'_, S>, date| u.state().days.iter().find(|d| d.date == date).copied();
    assert!(day(&u, d(2027, 1, 2)).unwrap().outside);
    // It is two rows below December 19, in the last column.
    let place = u.rect(&name(2026, 12, 19)).center() + egui::vec2(0.0, 2.0 * 28.0);
    u.click_at(place);
    assert_eq!((u.state().value, grids(&u)), (Some(d(2027, 1, 2)), vec!["January 2027".to_owned()]));
    assert_eq!((at(&u), u.focused_role()), (name(2027, 1, 2), Some(Role::Grid)));
    assert!(!day(&u, d(2027, 1, 2)).unwrap().outside);

    let mut u = user(S { outside: Some(false), ..S::default() });
    assert_eq!(u.state().days.len(), 31);
    u.click_at(place);
    assert_eq!((u.state().value, grids(&u)), (Some(d(2026, 12, 10)), vec!["December 2026".to_owned()]));
}

/// React Aria: "should change the month when previous or next buttons are clicked", "announces when
/// the current month changes", "should move focus when the previous or next buttons become disabled":
/// here the button keeps it.
#[test]
fn react_aria_the_buttons_turn_the_month_and_say_it() {
    let mut u = user(S { min: Some(d(2019, 5, 3)), max: Some(d(2019, 7, 20)), ..at_value(d(2019, 6, 5)) });
    assert_eq!((enabled(&u), selected(&u).len()), (30, 1));
    u.tab_to("Next month");
    u.spoken();
    u.key(Key::Enter);
    u.frames(20);
    assert_eq!((grids(&u), enabled(&u), selected(&u).len()), (vec!["July 2019".to_owned()], 20, 0));
    assert_eq!(u.focused().as_deref(), Some("Next month"));
    let said = u.spoken();
    assert_eq!(said.iter().filter(|s| *s == "July 2019").count(), 1, "{said:?}");
    assert!(u.find("Next month").accesskit_node().is_disabled());
    u.key(Key::Enter);
    u.frames(20);
    assert_eq!((grids(&u), u.focused().as_deref()), (vec!["July 2019".to_owned()], Some("Next month")));
    assert!(u.spoken().is_empty(), "nothing happened");
    u.click("Previous month");
    u.click("Previous month");
    assert_eq!((grids(&u), u.focused().as_deref()), (vec!["May 2019".to_owned()], Some("Previous month")));
    u.click("Previous month");
    assert_eq!((grids(&u), u.state().value), (vec!["May 2019".to_owned()], Some(d(2019, 6, 5))));
    u.tab();
    u.tab();
    assert_eq!(at(&u), name(2019, 5, 5), "the day went along");
}

#[test]
fn two_clicks_on_next_in_one_frame_turn_two_months() {
    let mut u = user(S::default());
    let pos = u.rect("Next month").center();
    u.hover_at(pos);
    let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    u.one_frame([button(true), button(false), button(true), button(false)]);
    assert_eq!(grids(&u), ["February 2027"]);
}

/// A button for today, or a list of months.
#[test]
fn an_app_can_go_to_a_date() {
    let mut u = user(S { go: Some(d(2024, 2, 29)), max: Some(d(2030, 1, 1)), ..S::default() });
    u.spoken();
    u.click("Go");
    u.frames(20);
    assert_eq!((grids(&u), u.state().current, u.state().chosen), (vec!["February 2024".to_owned()], Some(d(2024, 2, 29)), 0));
    assert!(u.spoken().iter().any(|s| s == "February 2024"));
    u.state_mut().go = Some(d(2099, 1, 1));
    u.click("Go");
    assert_eq!(u.state().current, Some(d(2030, 1, 1)), "the nearest one");
}

/// React Aria components: "should support month and year dropdowns".
#[test]
fn react_aria_month_and_year_pickers() {
    let mut u = user(S { pickers: true, value: Some(d(2026, 1, 31)), ..S::default() });
    u.tab_to("month");
    u.key(Key::Enter);
    assert_eq!(u.query_all_by_role(Role::ListBoxOption).count(), 12);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.frames(20);
    assert_eq!((grids(&u), u.state().current), (vec!["February 2026".to_owned()], Some(d(2026, 2, 28))));
    assert_eq!(u.focused().as_deref(), Some("month"), "the focus stays");
    assert!(u.spoken().iter().any(|s| s == "February 2026"));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("year"));
    u.key(Key::Enter);
    u.key(Key::Home);
    u.key(Key::Enter);
    u.frames(20);
    assert_eq!((grids(&u), u.state().current), (vec!["February 2016".to_owned()], Some(d(2016, 2, 28))));
    // By name, as in any list.
    u.key(Key::Enter);
    u.type_text("2024");
    u.key(Key::Enter);
    u.frames(20);
    assert_eq!(grids(&u), ["February 2024"]);
    assert_eq!((u.state().chosen, u.state().value), (0, Some(d(2026, 1, 31))), "no day is chosen by it");
}

#[test]
fn the_pickers_keep_to_the_limits() {
    let limits = S { pickers: true, value: Some(d(2026, 12, 10)), min: Some(d(2025, 11, 20)), max: Some(d(2027, 2, 3)), ..S::default() };
    let mut u = user(limits);
    u.click("year");
    let years: Vec<_> = u.query_all_by_role(Role::ListBoxOption).filter_map(|n| n.accesskit_node().label()).collect();
    assert_eq!(years, ["2025", "2026", "2027"]);
    u.click("2027");
    u.frames(20);
    assert_eq!(u.state().current, Some(d(2027, 2, 3)), "the nearest day there is");
    u.click("month");
    let open = u.query_all_by_role(Role::ListBoxOption).filter(|n| !n.accesskit_node().is_disabled()).filter_map(|n| n.accesskit_node().label());
    assert_eq!(open.collect::<Vec<_>>(), ["January", "February"]);
    u.key(Key::Escape);
    u.state_mut().disabled = true;
    u.settle();
    for name in ["month", "year"] {
        u.click(name);
        assert_eq!(u.query_all_by_role(Role::ListBoxOption).count(), 0, "{name}: disabled with the calendar");
    }
}

#[test]
fn with_two_months_the_one_that_was_picked_is_shown() {
    let mut u = user(S { pickers: true, months: 2, ..S::default() });
    for (month, shown) in [("March", "March 2026"), ("November", "November 2026")] {
        u.click("month");
        u.click(month);
        u.frames(20);
        assert!(grids(&u).iter().any(|g| g == shown), "{month}: {:?}", grids(&u));
    }
}

#[test]
fn a_finger_that_scrolls_chooses_nothing() {
    let mut u = user(S::default());
    let pos = u.rect(&name(2026, 12, 15)).center();
    u.touch_down(pos);
    // It ends on the day where it began.
    u.touch_move(pos - egui::vec2(0.0, 30.0));
    u.touch_move(pos);
    u.touch_up(pos);
    assert_eq!(u.state().chosen, 0);
    u.tap(&name(2026, 12, 15));
    assert_eq!(u.state().log, ["2026-12-15 Touch"]);
}

/// React Aria components: "should support hover", "press state", "selected state", "unavailable state",
/// "disabled state".
#[test]
fn the_look_of_a_day_follows_its_state() {
    fn of(u: &User<'_, S>, what: fn(&CalendarDay) -> bool) -> Vec<u8> {
        u.state().days.iter().filter(|d| !d.outside && what(d)).map(|d| d.date.day()).collect()
    }
    let mut u = user(S { min: Some(d(2026, 12, 3)), taken: vec![d(2026, 12, 25)], ..S::default() });
    let none: [u8; 0] = [];
    assert_eq!((of(&u, |d| d.in_range), of(&u, |d| d.range_start && d.range_end), of(&u, |d| d.preview)), (vec![10], vec![10], none.to_vec()));
    assert_eq!((of(&u, |d| d.selected), of(&u, |d| d.today), of(&u, |d| d.unavailable)), (vec![10], vec![24], vec![25]));
    assert_eq!((of(&u, |d| d.disabled), of(&u, |d| d.hovered)), (vec![1, 2], none.to_vec()));
    for (day, hovered) in [(15, vec![15]), (25, none.to_vec()), (2, none.to_vec())] {
        let pos = u.rect(&name(2026, 12, day)).center();
        u.hover_at(pos);
        assert_eq!(of(&u, |d| d.hovered), hovered, "December {day}");
        u.press_at(pos, PointerButton::Primary);
        assert_eq!(of(&u, |d| d.pressed), hovered, "December {day}");
        u.release_at(pos, PointerButton::Primary);
        assert_eq!(of(&u, |d| d.pressed), none, "December {day}");
    }
    assert_eq!(u.state().value, Some(d(2026, 12, 15)));
}

#[test]
fn a_press_let_go_elsewhere_chooses_nothing() {
    let mut u = user(S::default());
    let (from, to) = (u.rect(&name(2026, 12, 15)).center(), u.rect(&name(2026, 12, 16)).center());
    u.press_at(from, PointerButton::Primary);
    assert_eq!(u.state().days.iter().filter(|d| d.pressed).map(|d| d.date).collect::<Vec<_>>(), [d(2026, 12, 15)]);
    u.release_at(to, PointerButton::Primary);
    assert_eq!((u.state().chosen, u.state().days.iter().filter(|d| d.pressed).count()), (0, 0));
}

// --- several months -------------------------------------------------------------------------

/// React Aria: "should change the month when previous or next buttons are clicked and multiple months
/// are visible" and "when keyboard navigating".
#[test]
fn react_aria_three_months() {
    let mut u = user(S { months: 3, ..at_value(d(2019, 6, 5)) });
    let of = |months: [&str; 3]| months.map(|m| format!("{m} 2019")).to_vec();
    assert_eq!(grids(&u), of(["May", "June", "July"]));
    assert_eq!((enabled(&u), u.state().days.len()), (31 + 30 + 31, 31 + 30 + 31), "each day once");
    assert_eq!(u.state().title, "May to July 2019");
    u.click("Next 3 months");
    assert_eq!(grids(&u), of(["August", "September", "October"]));
    u.click("Previous 3 months");
    assert_eq!(grids(&u), of(["May", "June", "July"]));
    u.click(&name(2019, 7, 31));
    assert_eq!((u.focused().as_deref(), at(&u)), (Some("May 2019"), name(2019, 7, 31)), "one thing has the focus for all");
    u.key(Key::ArrowRight);
    assert_eq!((grids(&u), at(&u)), (of(["August", "September", "October"]), name(2019, 8, 1)));
    u.key(Key::ArrowLeft);
    assert_eq!((grids(&u), at(&u)), (of(["May", "June", "July"]), name(2019, 7, 31)));
}

#[test]
fn a_day_shown_twice_has_two_nodes() {
    let mut u = user(S { months: 3, outside: Some(true), ..S::default() });
    let twice = u.state().days.iter().filter(|c| c.date == d(2026, 12, 1)).count();
    assert_eq!(twice, 2, "in December, and after November");
    assert_eq!(enabled(&u), 30 + 31 + 31, "screen readers get it once");
    u.click(&name(2026, 12, 1));
    assert_eq!(u.state().value, Some(d(2026, 12, 1)));
}

// --- values and places ----------------------------------------------------------------------

#[test]
fn a_value_that_the_app_changes_is_shown() {
    let mut u = user(S::default());
    u.state_mut().value = Some(d(2030, 5, 1));
    u.spoken();
    u.settle();
    assert_eq!((grids(&u), selected(&u)), (vec!["May 2030".to_owned()], vec![name(2030, 5, 1)]));
    u.state_mut().value = None;
    u.settle();
    assert_eq!((grids(&u), selected(&u).len()), (vec!["May 2030".to_owned()], 0));
    u.frames(20);
    assert!(u.spoken().is_empty(), "the app knows");
}

#[test]
fn the_ends_of_the_calendar() {
    let mut u = on_days(at_value(Date::MAX));
    assert_eq!((at(&u), enabled(&u)), (name(9999, 12, 31), 31));
    for key in [Key::ArrowRight, Key::ArrowDown, Key::PageDown, Key::End] {
        u.key(key);
        assert_eq!(at(&u), name(9999, 12, 31), "{key:?}");
    }
    assert!(u.find("Next month").accesskit_node().is_disabled());
    let u = on_days(S { months: 3, page: Some(1), weeks: true, ..at_value(Date::MIN) });
    assert_eq!((grids(&u)[0].as_str(), at(&u)), ("January 1", name(1, 1, 1)));
    assert!(u.find("Previous month").accesskit_node().is_disabled());
}

/// Months of 4, 5 and 6 weeks: nothing changes its place, neither on the frame of the press nor
/// after it.
#[test]
fn nothing_moves_when_the_month_changes() {
    for (months, weeks, rtl) in [(1, false, false), (1, true, true), (2, false, false)] {
        let mut u = on_days(S { months, page: Some(1), weeks, rtl, first_day: Some(Weekday::Monday), ..at_value(d(2021, 1, 15)) });
        let places = |u: &User<'_, S>| -> Vec<Rect> {
            let grids = u.query_all_by_role(Role::Grid).map(|n| n.rect());
            grids.chain(["Before", "After", "Previous month", "Next month", "Departure"].map(|n| u.rect(n))).collect()
        };
        let (start, mut rows) = (places(&u), std::collections::BTreeSet::new());
        for step in 0..24 {
            // February 2021 has four weeks, May 2021 has six.
            if step % 2 == 0 {
                u.harness().key_press(Key::PageDown);
            } else {
                let pos = u.rect("Next month").center();
                for pressed in [true, false] {
                    u.harness().event(Event::PointerMoved(pos));
                    u.harness().event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
                }
            }
            for frame in 0..8 {
                u.frames(1);
                assert_eq!(places(&u), start, "step {step}, frame {frame}");
            }
            rows.insert(u.query_all_by_role(Role::Grid).next().unwrap().accesskit_node().data().row_count());
            if step % 2 == 1 {
                u.tab();
            }
        }
        assert_eq!(rows.len(), 3, "{rows:?}");
    }
}

#[test]
fn days_are_as_large_as_the_app_says_and_side_by_side() {
    for scale in [1.0, 2.0] {
        let h = Harness::builder().with_size(egui::vec2(700.0, 500.0)).with_pixels_per_point(scale).build_ui_state(
            |ui, size: &mut Vec2| {
                let mut value = None;
                let calendar = Calendar::new("C", &mut value, d(2026, 12, 24)).day_size(*size).heading_height(20.0).week_numbers(true);
                calendar.show(ui, |ui, cal| {
                    // Far more than fits, and nothing: the same place.
                    let long = |ui: &mut egui::Ui, day: &CalendarDay| {
                        if day.date.day().is_multiple_of(2) {
                            ui.label("much more than there is room for\nin so small a place");
                        }
                    };
                    cal.month(ui, 0, |ui, h| drop(ui.label(&*h.text)), long);
                });
            },
            Vec2::new(40.0, 30.0),
        );
        bisque_ui::install(&h.ctx);
        let u = User::new(h);
        let grid = u.get_by_role(Role::Grid).rect();
        assert!((grid.size() - Vec2::new(8.0 * 40.0, 20.0 + 6.0 * 30.0)).length() < 0.1, "{grid:?}");
        let cells: Vec<Rect> = u.query_all_by_role(Role::GridCell).map(|n| n.rect()).collect();
        for (i, a) in cells.iter().enumerate() {
            assert!((a.size() - Vec2::new(40.0, 30.0)).length() < 0.1 && grid.expand(0.1).contains_rect(*a), "{a:?}");
            assert!(cells[..i].iter().all(|b| !a.shrink(0.1).intersects(*b)));
        }
    }
}

#[test]
fn the_current_day_is_scrolled_into_view() {
    let mut u = on_days(S { scroll: true, ..S::default() });
    for key in [Key::ArrowDown, Key::ArrowDown, Key::ArrowDown, Key::Home, Key::PageDown] {
        u.key(key);
        u.frames(30);
        let current = u.rect(&at(&u));
        assert!(u.rect("After").top() >= current.bottom() - 0.5, "{key:?}: {current:?}");
        assert!(current.top() >= u.rect("Before").bottom() - 0.5, "{key:?}: {current:?}");
    }
}

// --- screen readers -------------------------------------------------------------------------

#[test]
fn a_screen_reader_can_focus_choose_and_turn() {
    let mut u = user(S::default());
    u.at(&name(2026, 12, 3), Action::Focus);
    assert_eq!((u.focused_role(), at(&u), u.state().chosen), (Some(Role::Grid), name(2026, 12, 3), 0));
    u.at(&name(2026, 12, 4), Action::Click);
    assert_eq!((u.state().log.clone(), at(&u)), (vec!["2026-12-04 Virtual".to_owned()], name(2026, 12, 4)));
    u.at("Next month", Action::Click);
    assert_eq!(grids(&u), ["January 2027"]);
}

/// React Aria: "ensures that the active descendant is announced when the focused date changes".
#[test]
fn apg_calendar_session() {
    let mut u = user(S::default());
    u.tab_to("Next month");
    u.spoken();
    u.tab();
    assert_eq!(u.spoken(), ["December 2026, table".to_owned(), format!("{}, selected", name(2026, 12, 10))]);
    u.key(Key::ArrowRight);
    assert_eq!(u.spoken(), [name(2026, 12, 11)]);
    u.key(Key::Space);
    assert_eq!(u.spoken(), ["selected"]);
    u.key(Key::PageDown);
    u.frames(20);
    assert_eq!(u.spoken(), [name(2027, 1, 11)], "it says its month, which isn't said twice");
}

// --- in other things ------------------------------------------------------------------------

#[derive(Default)]
struct Picker {
    open: bool,
    date: Option<Date>,
    grid: Option<Id>,
}

/// APG date picker dialog: it opens on the date, choosing closes it, and it starts there again.
#[test]
fn apg_a_calendar_in_a_dialog() {
    let h = Harness::builder().with_size(egui::vec2(500.0, 500.0)).build_ui_state(
        |ui, s: &mut Picker| {
            let button = Button::new("Choose date").show(ui, |ui, _| ui.label("Choose date"));
            s.open |= button.pressed.is_some();
            let mut open = s.open;
            let mut dialog = Dialog::new("picker", &mut open).label("Departure").trigger(&button.response);
            if let Some(grid) = s.grid {
                dialog = dialog.initial_focus(grid);
            }
            let mut chosen = false;
            dialog.show(ui.ctx(), |ui, _| {
                let out = Calendar::new("Departure", &mut s.date, d(2026, 12, 24)).show(ui, |ui, cal| {
                    cal.previous(ui, |ui, _| ui.label("<"));
                    cal.next(ui, |ui, _| ui.label(">"));
                    cal.month(ui, 0, |ui, h| drop(ui.label(&*h.text)), |ui, day| drop(ui.label(day.date.day().to_string())));
                });
                s.grid = Some(out.grid);
                chosen = out.chosen.is_some();
            });
            s.open = open && !chosen;
        },
        Picker::default(),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    let current = |u: &User<'_, Picker>| u.query_all_by_role(Role::Grid).find_map(|n| n.accesskit_node().active_descendant()).and_then(|n| n.label());
    u.click("Choose date");
    u.frames(5);
    assert_eq!((u.focused_role(), current(&u)), (Some(Role::Grid), Some(format!("Today, {}", name(2026, 12, 24)))));
    u.key(Key::ArrowRight);
    u.key(Key::Enter);
    u.frames(5);
    assert_eq!((u.state().open, u.state().date, u.focused().as_deref()), (false, Some(d(2026, 12, 25)), Some("Choose date")));
    u.key(Key::Enter);
    u.frames(5);
    u.key(Key::PageDown);
    u.key(Key::Escape);
    u.frames(5);
    assert!(!u.state().open, "Escape is the dialog's");
    u.key(Key::Enter);
    u.frames(5);
    assert_eq!(current(&u), Some(name(2026, 12, 25)), "at the date, not where it was left");
    u.key(Key::Space);
    u.frames(5);
    assert!(!u.state().open, "the same date again closes it too");
}

#[test]
fn two_calendars_with_one_name_and_one_in_a_toolbar_stay_apart() {
    let h = Harness::builder().with_size(egui::vec2(600.0, 700.0)).build_ui_state(
        |ui, s: &mut [Option<Date>; 2]| {
            let show = |ui: &mut egui::Ui, value: &mut Option<Date>| {
                Calendar::new("Date", value, d(2026, 12, 24)).show(ui, |ui, cal| {
                    cal.month(ui, 0, |ui, h| drop(ui.label(&*h.text)), |ui, day| drop(ui.label(day.date.day().to_string())));
                });
            };
            show(ui, &mut s[0]);
            bisque_ui::Toolbar::new("Tools").show(ui, |ui| {
                Button::new("Cut").show(ui, |ui, _| ui.label("Cut"));
                show(ui, &mut s[1]);
            });
            Button::new("End").show(ui, |ui, _| ui.label("End"));
        },
        [None; 2],
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab();
    u.key(Key::ArrowRight);
    u.key(Key::Space);
    assert_eq!(*u.state(), [Some(d(2026, 12, 25)), None]);
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused_role(), Some(Role::Grid), "the toolbar's other item");
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    assert_eq!(*u.state(), [Some(d(2026, 12, 25)), Some(d(2026, 12, 31))]);
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("End"));
}

// --- battle ---------------------------------------------------------------------------------

#[test]
fn many_keys_in_one_frame_all_count_in_order() {
    let mut u = on_days(S::default());
    let press = |key| [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
    u.one_frame([Key::ArrowRight, Key::Space, Key::PageDown, Key::ArrowDown].into_iter().flat_map(press));
    assert_eq!((u.state().value, at(&u)), (Some(d(2026, 12, 11)), name(2027, 1, 18)), "it isn't gone back to");
}

#[test]
fn held_keys_move_on_but_choose_once() {
    let mut u = on_days(S::default());
    u.key(Key::ArrowRight);
    u.hold(Key::Space, 20);
    u.let_go(Key::Space);
    assert_eq!(u.state().chosen, 1);
    u.hold(Key::ArrowRight, 50);
    u.let_go(Key::ArrowRight);
    assert_eq!(at(&u), name(2027, 1, 31));
}

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// The widget against a model a few lines long: a date and keys.
#[test]
fn keys_on_random_calendars_match_the_model() {
    for seed in 1..=20u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let start = d(2000 + r.next(40) as i32, 1 + r.next(12) as u8, 1 + r.next(28) as u8);
        let (min, max) = (start.plus_days(-(r.next(200) as i32)), start.plus_days(r.next(200) as i32));
        let (months, rtl) = (1 + r.next(3), r.next(2) == 0);
        let mut u = on_random(S { months, rtl, page: Some(1), min: Some(min), max: Some(max), first_day: Some(Weekday::Monday), ..at_value(start) });
        let (mut now, mut value) = (start, start);
        for step in 0..40 {
            let key = [Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::Home, Key::End, Key::Space, Key::Enter][r.next(8)];
            u.key(key);
            let forward = if rtl { -1 } else { 1 };
            let to = match key {
                Key::ArrowUp => now.plus_days(-7),
                Key::ArrowDown => now.plus_days(7),
                Key::ArrowLeft => now.plus_days(-forward),
                Key::ArrowRight => now.plus_days(forward),
                Key::Home => now.first_of_week(Weekday::Monday),
                Key::End => now.last_of_week(Weekday::Monday),
                _ => {
                    value = now;
                    now
                }
            };
            now = to.clamp(min, max);
            assert_eq!((u.state().current, u.state().value), (Some(now), Some(value)), "seed {seed} step {step} {key:?}");
            let active: Vec<_> = u.state().days.iter().filter(|d| d.active).map(|d| d.date).collect();
            assert_eq!(active, [now], "seed {seed} step {step} {key:?}");
        }
    }
}

fn on_random(s: S) -> User<'static, S> {
    let mut u = user(s);
    while u.focused_role() != Some(Role::Grid) {
        u.tab();
    }
    u
}

/// Keys, clicks, wheel, taps, screen-reader actions and changing limits: every frame is linted by the
/// driver, only what can be chosen is, and focus never gets stuck.
#[test]
fn a_storm_of_input_keeps_the_tree_valid_and_the_choice_legal() {
    let all = [
        Key::ArrowDown,
        Key::ArrowUp,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::Home,
        Key::End,
        Key::PageDown,
        Key::PageUp,
        Key::Space,
        Key::Enter,
        Key::Escape,
        Key::Tab,
    ];
    let mods = [Modifiers::NONE, Modifiers::NONE, Modifiers::SHIFT, Modifiers::COMMAND, Modifiers::ALT];
    for seed in 1..=10u64 {
        let mut r = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let start = [d(2026, 12, 24), Date::MIN, Date::MAX][r.next(3)];
        let mut u = user(S {
            value: None,
            today: start,
            months: 1 + r.next(3),
            page: Some(1),
            rtl: seed % 4 == 0,
            weeks: seed % 3 == 0,
            outside: Some(seed % 2 == 0),
            ..S::default()
        });
        for step in 0..100 {
            let pos = egui::pos2(r.next(800) as f32, r.next(260) as f32);
            let before = u.state().chosen;
            match r.next(12) {
                0..=4 => u.chord(mods[r.next(mods.len())], all[r.next(all.len())]),
                5 | 6 => u.click_at(pos),
                7 => u.wheel_at(pos, egui::vec2(0.0, r.next(200) as f32 - 100.0)),
                8 => u.tap_at(pos),
                9 => {
                    let cells: Vec<String> = u.query_all_by_role(Role::GridCell).filter_map(|n| n.accesskit_node().label()).collect();
                    u.at(&cells[r.next(cells.len())], [Action::Focus, Action::Click][r.next(2)]);
                }
                10 => {
                    let near = u.state().current.unwrap();
                    let s = u.state_mut();
                    s.taken = (0..10).map(|i| near.plus_days(i * 3 - 15)).collect();
                    s.min = (r.next(2) == 0).then(|| near.plus_days(-(r.next(60) as i32)));
                    s.max = (r.next(2) == 0).then(|| near.plus_days(r.next(60) as i32 - 5));
                    u.settle();
                    continue;
                }
                _ => {
                    u.state_mut().value = [None, Some(start)][r.next(2)];
                    u.state_mut().months = 1 + r.next(3);
                    u.settle();
                    continue;
                }
            }
            let s = u.state();
            if s.chosen > before {
                let value = s.value.unwrap();
                let max = s.max.unwrap_or(Date::MAX).max(s.min.unwrap_or(Date::MIN));
                assert!(value >= s.min.unwrap_or(Date::MIN) && value <= max && !s.taken.contains(&value), "seed {seed} step {step}: {value}");
            }
            assert!(s.days.iter().filter(|d| d.active).count() <= 1, "seed {seed} step {step}");
        }
        u.tab_to("Before");
        u.tab_to("After");
        u.pointer_gone();
        assert!(!u.state().days.iter().any(|d| d.active || d.pressed || d.hovered), "seed {seed}: nothing stuck");
    }
}

#[test]
fn it_rests_when_nothing_happens() {
    let mut u = on_days(S::default());
    for key in [Key::ArrowRight, Key::PageDown, Key::Space] {
        u.key(key);
    }
    u.click("Next month");
    u.frames(60);
    let out = u.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay;
    assert!(out > std::time::Duration::from_millis(100), "it asks for a frame in {out:?}");
}

/// A year at once, with a screen reader listening and an arrow held.
#[test]
fn speed_twelve_months_stay_fast() {
    let mut h = harness(S { months: 12, page: Some(1), outside: Some(true), weeks: true, ..S::default() });
    for _ in 0..4 {
        h.key_press(Key::Tab);
    }
    h.run_steps(12);
    let before = h.state().current;
    let start = std::time::Instant::now();
    for _ in 0..60 {
        h.event(Event::Key { key: Key::ArrowRight, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE });
        h.step();
    }
    let per = start.elapsed() / 60;
    eprintln!("12 months, arrow held: {per:?} per frame");
    assert_eq!(h.state().current, before.map(|d| d.plus_days(60)));
    assert!(per < std::time::Duration::from_millis(40), "{per:?} per frame");
}

#[test]
fn how_it_was_chosen_is_reported() {
    let mut u = user(S::default());
    u.at(&name(2026, 12, 1), Action::Click);
    u.tap(&name(2026, 12, 2));
    u.click(&name(2026, 12, 3));
    u.key(Key::ArrowRight);
    u.key(Key::Space);
    let how = [PointerType::Virtual, PointerType::Touch, PointerType::Mouse, PointerType::Keyboard];
    let expected: Vec<_> = how.iter().enumerate().map(|(i, p)| format!("2026-12-0{} {p:?}", i + 1)).collect();
    assert_eq!(u.state().log, expected);
}
