//! A calendar for a range of dates: cases ported from React Aria (`RangeCalendar.test.js`, the React Aria
//! Components' `RangeCalendar.test.tsx`), plus battle, stress and model tests.

use bisque_test::User;
use bisque_ui::core::locale::Direction;
use bisque_ui::core::{Date, DateRange, English, Strings, Weekday};
use bisque_ui::{Button, Calendar, CalendarDay, Dialog, Locale};
use egui::accesskit::{Action, Role};
use egui::{Event, Id, Key, Modifiers, PointerButton, Pos2, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

/// A day of December 2026, which begins on a Tuesday. After the 31st it goes on in January.
fn dec(day: i32) -> Date {
    Date::new(2026, 12, 1).unwrap().plus_days(day - 1)
}

fn range(from: i32, to: i32) -> DateRange {
    DateRange::new(dec(from), dec(to))
}

fn name(day: i32) -> String {
    English.full_date(dec(day)).into_owned()
}

struct S {
    value: Option<DateRange>,
    today: Date,
    months: usize,
    min: Option<Date>,
    max: Option<Date>,
    taken: Vec<Date>,
    across: bool,
    /// The fewest nights.
    nights: u32,
    give_up: bool,
    read_only: bool,
    disabled: bool,
    outside: Option<bool>,
    weeks: bool,
    rtl: bool,
    scroll: bool,
    /// The app keeps its value, whatever is chosen.
    rejects: bool,
    /// Something of the app opened over the calendar.
    popup: bool,
    log: Vec<String>,
    chosen: usize,
    /// How often the calendar left Escape for the app.
    escapes: usize,
    days: Vec<CalendarDay>,
    began: Option<Date>,
    current: Option<Date>,
    offset: f32,
}

impl Default for S {
    fn default() -> Self {
        S {
            value: None,
            today: dec(4),
            months: 1,
            min: None,
            max: None,
            taken: Vec::new(),
            across: false,
            nights: 0,
            give_up: false,
            read_only: false,
            disabled: false,
            outside: None,
            weeks: false,
            rtl: false,
            scroll: false,
            rejects: false,
            popup: false,
            log: Vec::new(),
            chosen: 0,
            escapes: 0,
            days: Vec::new(),
            began: None,
            current: None,
            offset: 0.0,
        }
    }
}

fn with(from: i32, to: i32) -> S {
    S { value: Some(range(from, to)), ..S::default() }
}

fn calendar(ui: &mut egui::Ui, s: &mut S) {
    s.days.clear();
    let mut value = s.value;
    let S { months, taken, days, nights, .. } = s;
    let mut calendar = Calendar::range("Stay", &mut value, s.today).months(*months).page(1).min(s.min).max(s.max).week_numbers(s.weeks);
    calendar = calendar.read_only(s.read_only).disabled(s.disabled).across_unavailable(s.across).give_up_on_leave(s.give_up);
    if !taken.is_empty() {
        calendar = calendar.unavailable(|date| taken.contains(&date));
    }
    if *nights > 0 {
        calendar = calendar.can_end(|from, to| from.number().abs_diff(to.number()) >= *nights);
    }
    if let Some(outside) = s.outside {
        calendar = calendar.outside_days(outside);
    }
    let out = calendar.show(ui, |ui, cal| {
        ui.horizontal(|ui| {
            cal.previous(ui, |ui, _| ui.label("<"));
            cal.next(ui, |ui, _| ui.label(">"));
        });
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
    (s.began, s.current) = (out.began, Some(out.current));
    if let Some(how) = out.changed {
        s.log.push(format!("{} {how:?}", value.expect("a range")));
    }
    s.chosen += usize::from(out.chosen.is_some());
    if !s.rejects {
        s.value = value;
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    let locale = Locale::new("en-US");
    bisque_ui::set_locale(ui.ctx(), if s.rtl { locale.direction(Direction::Rtl) } else { locale });
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    if s.scroll {
        let out = egui::ScrollArea::vertical().max_height(120.0).show(ui, |ui| calendar(ui, s));
        s.offset = out.state.clamped_offset().y;
    } else {
        calendar(ui, s);
    }
    s.escapes += ui.input(|i| i.events.iter().filter(|e| matches!(e, Event::Key { key: Key::Escape, pressed: true, .. })).count());
    Button::new("After").show(ui, |ui, _| ui.label("After"));
    if s.popup {
        egui::Area::new(Id::unique("popup")).order(egui::Order::Foreground).fixed_pos(egui::pos2(500.0, 300.0)).show(ui.ctx(), |ui| {
            Button::new("Over it").show(ui, |ui, _| ui.label("Over it"));
        });
    }
}

fn harness_at(s: S, scale: f32) -> Harness<'static, S> {
    let size = egui::vec2(900.0, 420.0);
    let h = Harness::builder().with_size(size).with_pixels_per_point(scale).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    h
}

fn user(s: S) -> User<'static, S> {
    User::new(harness_at(s, 1.0))
}

fn on_days(s: S) -> User<'static, S> {
    let mut u = user(s);
    to_days(&mut u);
    u
}

fn to_days(u: &mut User<'_, S>) {
    for _ in 0..8 {
        if u.focused_role() == Some(Role::Grid) {
            return;
        }
        u.tab();
    }
    panic!("no way to the days");
}

/// The current day as a screen reader gets it: the active descendant of what has the focus.
fn at(u: &User<'_, S>) -> String {
    let active = u.query_all_by_role(Role::Grid).find_map(|n| n.accesskit_node().active_descendant());
    active.and_then(|n| n.label()).unwrap_or_default()
}

fn center(u: &User<'_, S>, day: i32) -> Pos2 {
    // Today is called "Today, ...".
    let name = if dec(day) == u.state().today { English.today(&name(day)).into_owned() } else { name(day) };
    u.rect(&name).center()
}

fn click(u: &mut User<'_, S>, day: i32) {
    let pos = center(u, day);
    u.click_at(pos);
}

/// Presses on one day and lets go on another, by way of `over`.
fn drag(u: &mut User<'_, S>, from: i32, over: &[i32], to: i32) {
    let from = center(u, from);
    u.press_at(from, PointerButton::Primary);
    for day in over {
        let pos = center(u, *day);
        u.hover_at(pos);
    }
    let to = center(u, to);
    u.hover_at(to);
    u.release_at(to, PointerButton::Primary);
}

/// The first and the last day that look like the range.
fn drawn(u: &User<'_, S>) -> Option<DateRange> {
    let days: Vec<_> = u.state().days.iter().filter(|d| d.in_range && !d.outside).map(|d| d.date).collect();
    Some(DateRange::new(*days.first()?, *days.last()?))
}

fn days(u: &User<'_, S>, what: fn(&CalendarDay) -> bool) -> Vec<u8> {
    u.state().days.iter().filter(|d| !d.outside && what(d)).map(|d| d.date.day()).collect()
}

fn selected(u: &User<'_, S>) -> usize {
    u.query_all_by_role(Role::GridCell).filter(|n| n.accesskit_node().data().is_selected() == Some(true)).count()
}

fn description(u: &User<'_, S>, name: &str) -> String {
    u.find(name).accesskit_node().data().description().unwrap_or_default().to_owned()
}

// --- keyboard -------------------------------------------------------------------------------

/// React Aria: "selects a range with the keyboard".
#[test]
fn react_aria_keys_choose_a_range() {
    for key in [Key::Enter, Key::Space] {
        let mut u = on_days(S::default());
        u.key(key);
        assert_eq!((u.state().began, u.state().value, at(&u)), (Some(dec(4)), None, name(5)), "on to the next day");
        assert_eq!((drawn(&u), selected(&u)), (Some(range(4, 5)), 2));
        for _ in 0..4 {
            u.key(Key::ArrowRight);
        }
        assert_eq!((drawn(&u), days(&u, |d| d.preview)), (Some(range(4, 9)), vec![4, 5, 6, 7, 8, 9]));
        assert_eq!(u.state().chosen, 0);
        u.key(key);
        assert_eq!((u.state().value, u.state().log.clone()), (Some(range(4, 9)), vec!["2026-12-04/2026-12-09 Keyboard".to_owned()]));
        assert_eq!((u.state().began, days(&u, |d| d.preview).len(), selected(&u)), (None, 0, 6));
    }
}

/// Zag: "Enter on a completed range starts a new one".
#[test]
fn zag_enter_on_a_range_begins_another() {
    let mut u = on_days(with(10, 12));
    u.key(Key::Enter);
    assert_eq!((drawn(&u), u.state().value), (Some(range(10, 11)), Some(range(10, 12))));
    u.key(Key::ArrowUp);
    u.key(Key::Enter);
    assert_eq!(u.state().value, Some(range(4, 10)));
}

/// It is the calendar's while there is something to give up, with all its repeats, and then the app's.
#[test]
fn escape_gives_up_what_was_begun_and_nothing_else() {
    let mut u = on_days(with(10, 12));
    u.key(Key::Escape);
    assert_eq!(u.state().escapes, 1);
    u.key(Key::Enter);
    u.key(Key::PageDown);
    u.spoken();
    u.hold(Key::Escape, 5);
    u.let_go(Key::Escape);
    assert_eq!((u.state().escapes, u.state().began, u.state().value), (1, None, Some(range(10, 12))));
    assert_eq!(u.focused_role(), Some(Role::Grid));
    assert!(u.spoken().iter().any(|s| s == "Date range selection canceled"));
    u.key(Key::Escape);
    assert_eq!((u.state().escapes, u.state().chosen), (2, 0));
}

#[test]
fn escape_on_a_button_of_the_calendar_gives_up_too() {
    let mut u = on_days(S::default());
    u.key(Key::Enter);
    u.shift_tab();
    assert_eq!((u.focused().as_deref(), u.state().began), (Some("Next month"), Some(dec(4))), "still in the calendar");
    u.hold(Key::Escape, 3);
    u.let_go(Key::Escape);
    assert_eq!((u.state().began, u.state().escapes), (None, 0));
    assert_eq!(u.focused().as_deref(), Some("Next month"));
    u.key(Key::Escape);
    assert_eq!(u.state().escapes, 1);
}

// --- mouse ----------------------------------------------------------------------------------

/// React Aria: "selects a range by clicking with the mouse", first the end and then the start.
#[test]
fn react_aria_two_clicks_choose_a_range() {
    let mut u = user(S::default());
    click(&mut u, 17);
    assert_eq!((u.state().began, drawn(&u), u.state().chosen), (Some(dec(17)), Some(range(17, 17)), 0));
    for day in [20, 10, 7] {
        let pos = center(&u, day);
        u.hover_at(pos);
        assert_eq!(drawn(&u), Some(range(day, 17)), "it goes along");
    }
    click(&mut u, 7);
    assert_eq!((u.state().value, u.state().log.clone()), (Some(range(7, 17)), vec!["2026-12-07/2026-12-17 Mouse".to_owned()]));
    let pos = center(&u, 25);
    u.hover_at(pos);
    assert_eq!(drawn(&u), Some(range(7, 17)));
    click(&mut u, 9);
    click(&mut u, 9);
    assert_eq!(u.state().value, Some(range(9, 9)), "a single day");
}

/// React Aria: "selects a range by dragging with the mouse".
#[test]
fn react_aria_dragging_chooses_a_range() {
    let mut u = user(S::default());
    drag(&mut u, 17, &[18, 20], 23);
    assert_eq!((u.state().value, u.state().chosen, u.state().began), (Some(range(17, 23)), 1, None));
    assert_eq!(u.state().log, ["2026-12-17/2026-12-23 Mouse"]);
    drag(&mut u, 9, &[3], 2);
    assert_eq!((u.state().value, u.state().chosen), (Some(range(2, 9)), 2));
}

/// React Aria: "allows dragging the start / the end of the highlighted range to modify it".
#[test]
fn react_aria_the_ends_can_be_dragged() {
    for (from, to, expected) in [(10, 8, range(8, 20)), (20, 19, range(10, 19)), (10, 22, range(20, 22)), (20, 3, range(3, 10))] {
        let mut u = user(with(10, 20));
        drag(&mut u, from, &[], to);
        assert_eq!((u.state().value, u.state().chosen), (Some(expected), 1), "{from} to {to}");
    }
}

/// React Aria: "clicking on the start / end of a range starts a new selection".
#[test]
fn react_aria_a_click_on_an_end_begins_anew() {
    for day in [10, 20] {
        let mut u = user(with(10, 20));
        let pos = center(&u, day);
        u.press_at(pos, PointerButton::Primary);
        assert_eq!(drawn(&u), Some(range(10, 20)));
        u.release_at(pos, PointerButton::Primary);
        assert_eq!((u.state().began, drawn(&u), u.state().chosen), (Some(dec(day)), Some(range(day, day)), 0));
        click(&mut u, 24);
        assert_eq!(u.state().value, Some(range(day, 24)));
    }
}

/// React Aria: "mouse down in the middle of the highlighted range starts a new selection".
#[test]
fn react_aria_a_press_in_the_middle_begins_anew() {
    let mut u = user(with(10, 20));
    let pos = center(&u, 15);
    u.press_at(pos, PointerButton::Primary);
    assert_eq!((u.state().began, drawn(&u)), (Some(dec(15)), Some(range(15, 15))));
    u.release_at(pos, PointerButton::Primary);
    click(&mut u, 17);
    assert_eq!((u.state().value, u.state().chosen), (Some(range(15, 17)), 1));
}

/// React Aria: "releasing drag outside calendar commits it".
#[test]
fn react_aria_a_drag_let_go_elsewhere_chooses() {
    let mut u = user(S::default());
    let (from, to, out) = (center(&u, 17), center(&u, 23), egui::pos2(700.0, 380.0));
    u.press_at(from, PointerButton::Primary);
    u.hover_at(to);
    u.hover_at(out);
    assert_eq!(drawn(&u), Some(range(17, 23)));
    u.release_at(out, PointerButton::Primary);
    assert_eq!((u.state().value, u.state().chosen), (Some(range(17, 23)), 1));
}

/// A slow frame: the button goes down, moves and is let go all at once.
#[test]
fn a_drag_in_one_frame_counts() {
    let mut u = user(S::default());
    let button = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    let (a, b) = (center(&u, 8), center(&u, 11));
    u.one_frame([Event::PointerMoved(a), button(a, true), Event::PointerMoved(b), button(b, false)]);
    assert_eq!((u.state().value, u.state().chosen), (Some(range(8, 11)), 1));
}

/// The mouse can go out of the window with its button down. When the window goes, so does the press.
#[test]
fn a_mouse_that_leaves_and_a_window_that_does() {
    let mut u = user(with(10, 20));
    let (from, to) = (center(&u, 20), center(&u, 24));
    u.press_at(from, PointerButton::Primary);
    u.pointer_gone();
    u.hover_at(to);
    u.release_at(to, PointerButton::Primary);
    assert_eq!(u.state().value, Some(range(10, 24)));
    u.press_at(to, PointerButton::Primary);
    u.blur_window();
    assert_eq!((u.state().began, u.state().value), (None, Some(range(10, 24))));
    u.focus_window();
    u.release_at(from, PointerButton::Primary);
    assert_eq!((u.state().chosen, u.state().value), (1, Some(range(10, 24))));
}

/// The place under the pointer is the day that is drawn there, however it is laid out.
#[test]
fn every_day_can_be_dragged_from() {
    for (scale, rtl, weeks, months) in [(1.0, false, false, 1), (2.0, true, true, 2), (1.5, true, false, 1), (2.0, false, true, 2)] {
        let mut u = User::new(harness_at(S { rtl, weeks, months, today: Date::MIN, ..S::default() }, scale));
        u.state_mut().value = Some(range(1, 1));
        u.settle();
        for day in 2..=if months == 2 { 62 } else { 31 } {
            let r = u.rect(&name(day));
            // Near its corners as well.
            let pos = [r.center(), r.shrink(1.0).left_top(), r.shrink(1.0).right_bottom()][day as usize % 3];
            u.press_at(pos, PointerButton::Primary);
            assert_eq!(u.state().began, Some(dec(day)), "{scale} {rtl} {weeks}");
            u.release_at(pos, PointerButton::Primary);
            u.click_at(pos);
            assert_eq!(u.state().value, Some(range(day, day)), "{scale} {rtl} {weeks}");
        }
    }
}

/// Months side by side in a row that wraps: one that doesn't fit goes below, also from right to left.
#[test]
fn a_month_that_does_not_fit_goes_below() {
    for (width, below) in [(500.0, false), (300.0, true), (150.0, true)] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let scene = move |ui: &mut egui::Ui, s: &mut Option<DateRange>| {
                bisque_ui::set_locale(ui.ctx(), Locale::new("en-US").direction(direction));
                let rtl = direction == Direction::Rtl;
                let layout = if rtl { egui::Layout::right_to_left(egui::Align::TOP) } else { egui::Layout::left_to_right(egui::Align::TOP) };
                ui.set_max_width(width);
                Calendar::range("Stay", s, dec(4)).months(2).show(ui, |ui, cal| {
                    ui.with_layout(layout.with_main_wrap(true), |ui| {
                        for month in 0..2 {
                            cal.month(ui, month, |ui, h| drop(ui.label(&*h.text)), |ui, day| drop(ui.label(day.date.day().to_string())));
                        }
                    });
                });
            };
            let h = Harness::builder().with_size(egui::vec2(600.0, 500.0)).build_ui_state(scene, None);
            bisque_ui::install(&h.ctx);
            let u = User::new(h);
            let grids: Vec<Rect> = u.query_all_by_role(Role::Grid).map(|n| n.rect()).collect();
            let [first, second] = grids[..] else { panic!("{grids:?}") };
            assert_eq!(second.top() >= first.bottom(), below, "{width} {direction:?}: {grids:?}");
            assert_eq!(second.left() == first.left(), below, "{width} {direction:?}: {grids:?}");
        }
    }
}

#[test]
fn a_window_around_it_stays_where_it_is() {
    let h = Harness::builder().with_size(egui::vec2(600.0, 500.0)).build_ui_state(
        |ui, s: &mut Option<DateRange>| {
            egui::Window::new("Trip").show(ui.ctx(), |ui| {
                Calendar::range("Stay", s, dec(4)).show(ui, |ui, cal| {
                    cal.month(ui, 0, |ui, h| drop(ui.label(&*h.text)), |ui, day| drop(ui.label(day.date.day().to_string())));
                });
            });
        },
        None,
    );
    bisque_ui::install(&h.ctx);
    // egui gives its window no name.
    let mut u = User::new_unchecked(h);
    let (from, to) = (u.rect(&name(8)).center(), u.rect(&name(24)).center());
    u.drag(from, to, 6);
    assert_eq!((*u.state(), u.rect(&name(8)).center()), (Some(range(8, 24)), from));
}

// --- touch ----------------------------------------------------------------------------------

/// React Aria: "selects a range with touch": a tap each.
#[test]
fn react_aria_two_taps_choose_a_range() {
    let mut u = user(S::default());
    for day in [17, 23] {
        let pos = center(&u, day);
        u.tap_at(pos);
    }
    assert_eq!(u.state().log, ["2026-12-17/2026-12-23 Touch"]);
}

/// React Aria: "selection isn't prematurely finalized when touching a day / a disabled day / a weekday to
/// scroll": a finger that moves at once scrolls, also over a range that was begun.
#[test]
fn a_finger_that_scrolls_changes_nothing() {
    for (on, browser) in ["a day", "a disabled day", "a weekday"].into_iter().flat_map(|on| [(on, false), (on, true)]) {
        let mut u = user(S { scroll: true, min: Some(dec(3)), ..S::default() });
        if browser {
            u.in_a_browser();
        }
        click(&mut u, 4);
        let from = match on {
            "a day" => center(&u, 8),
            "a disabled day" => center(&u, 2),
            _ => center(&u, 2) - egui::vec2(0.0, 26.0),
        };
        u.touch_down(from);
        for step in 1..=4 {
            u.touch_move(from - egui::vec2(0.0, 10.0 * step as f32));
        }
        u.frames(30);
        u.touch_up(from - egui::vec2(0.0, 40.0));
        assert!(u.state().offset > 5.0, "{on}: {}", u.state().offset);
        assert_eq!((u.state().began, drawn(&u), u.state().chosen), (Some(dec(4)), Some(range(4, 4)), 0), "{on}");
    }
}

/// React Aria: "long press and drag": held for 200 ms it chooses, and what is around doesn't scroll.
#[test]
fn react_aria_a_finger_that_is_held_drags() {
    for browser in [false, true] {
        let mut u = user(S { scroll: true, ..S::default() });
        if browser {
            u.in_a_browser();
        }
        let (from, to) = (center(&u, 2), center(&u, 10));
        u.touch_down(from);
        assert_eq!(u.state().began, None);
        u.frames(20);
        assert_eq!(u.state().began, Some(dec(2)));
        u.touch_move(to);
        assert_eq!(drawn(&u), Some(range(2, 10)));
        u.touch_up(to);
        assert_eq!((u.state().log.clone(), u.state().offset), (vec!["2026-12-02/2026-12-10 Touch".to_owned()], 0.0));
    }
}

/// Nothing else has to happen for it: the calendar asks for the frame it needs.
#[test]
fn a_finger_that_is_held_is_seen_in_time() {
    let mut u = user(S::default());
    let pos = center(&u, 15);
    u.touch_down(pos);
    let wait = u.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay;
    assert!(wait <= std::time::Duration::from_millis(200), "{wait:?}");
    u.frames(20);
    u.touch_up(pos);
    assert_eq!((u.state().began, u.state().chosen), (Some(dec(15)), 0), "without a drag it is a tap");
}

// --- going elsewhere ------------------------------------------------------------------------

/// React Aria: "selects the current range on blur", and commitBehavior="clear".
#[test]
fn react_aria_going_elsewhere_chooses_what_is_shown() {
    for give_up in [false, true] {
        let mut u = on_days(S { give_up, ..with(20, 21) });
        u.key(Key::Home);
        u.key(Key::Enter);
        u.key(Key::ArrowDown);
        let shown = drawn(&u);
        assert_eq!(shown, Some(range(20, 28)));
        u.spoken();
        u.tab();
        assert_eq!((u.focused().as_deref(), u.state().began), (Some("After"), None));
        let expected = if give_up { Some(range(20, 21)) } else { shown };
        assert_eq!((u.state().value, u.state().chosen), (expected, usize::from(!give_up)));
        let said = if give_up { "Date range selection canceled" } else { "Selected Range: Sunday, December 20, 2026 to Monday, December 28, 2026" };
        assert_eq!(u.spoken().iter().filter(|s| *s == said).count(), 1);
    }
}

/// React Aria: "clicking outside calendar commits it", on nothing or on a button.
#[test]
fn react_aria_a_click_elsewhere_chooses() {
    for button in [false, true] {
        let mut u = user(S::default());
        click(&mut u, 17);
        let pos = center(&u, 23);
        u.hover_at(pos);
        let out = if button { u.rect("After").center() } else { egui::pos2(700.0, 380.0) };
        u.click_at(out);
        assert_eq!((u.state().value, u.state().chosen, u.state().began), (Some(range(17, 23)), 1, None), "button: {button}");
    }
}

/// React Aria: "clicking on next or previous buttons doesn't commit it".
#[test]
fn react_aria_the_buttons_go_on_with_it() {
    let mut u = user(S::default());
    click(&mut u, 17);
    u.click("Next month");
    assert_eq!((u.state().began, u.state().chosen, u.state().current), (Some(dec(17)), 0, Some(dec(48))));
    let day = English.full_date(dec(40)).into_owned();
    u.click(&day);
    assert_eq!(u.state().value, Some(range(17, 40)));
}

/// React Aria: a list of months over the calendar takes the focus and gives it back.
#[test]
fn react_aria_a_popup_over_it_is_not_elsewhere() {
    let mut u = on_days(S { popup: true, ..S::default() });
    u.key(Key::Enter);
    u.click("Over it");
    assert_eq!((u.focused().as_deref(), u.state().began, u.state().chosen), (Some("Over it"), Some(dec(4)), 0));
    u.click("After");
    assert_eq!((u.state().began, u.state().value), (None, Some(range(4, 5))));
}

// --- days that can't be chosen --------------------------------------------------------------

/// React Aria: "does not allow selecting a range that contains unavailable dates".
#[test]
fn react_aria_days_behind_an_unavailable_one_are_disabled() {
    let mut u = on_days(S { taken: vec![dec(2), dec(15)], today: dec(10), ..S::default() });
    assert_eq!(days(&u, |d| d.disabled).len(), 0);
    u.key(Key::Enter);
    let disabled: Vec<u8> = (1..=31).filter(|d| !(3..=14).contains(d)).collect();
    assert_eq!(days(&u, |d| d.disabled), disabled);
    assert!(u.find("Next month").accesskit_node().is_disabled() && u.find("Previous month").accesskit_node().is_disabled());
    u.key(Key::ArrowDown);
    assert_eq!(at(&u), name(14));
    assert_eq!(description(&u, &name(14)), "Last available date, Click to finish selecting date range");
    click(&mut u, 20);
    assert_eq!((drawn(&u), u.state().chosen), (Some(range(10, 14)), 0));
    drag(&mut u, 12, &[14, 15, 18], 20);
    assert_eq!(u.state().value, Some(range(10, 14)));
    assert_eq!(days(&u, |d| d.disabled).len(), 0);
}

/// React Aria: "allowsNonContiguousRanges".
#[test]
fn react_aria_a_range_across_unavailable_days() {
    let mut u = user(S { taken: vec![dec(15)], across: true, ..S::default() });
    click(&mut u, 10);
    click(&mut u, 15);
    assert_eq!(u.state().chosen, 0, "not as an end");
    click(&mut u, 20);
    assert_eq!((u.state().value, drawn(&u)), (Some(range(10, 20)), Some(range(10, 20))));
    assert_eq!((selected(&u), days(&u, |d| d.selected).contains(&15), days(&u, |d| d.in_range).contains(&15)), (10, false, true));
}

/// React Aria: "isDateUnavailable depends on the anchor".
#[test]
fn react_aria_the_least_number_of_nights() {
    let mut u = user(S { nights: 3, ..S::default() });
    assert_eq!(days(&u, |d| d.unavailable).len(), 0, "any day can begin it");
    click(&mut u, 10);
    assert_eq!(days(&u, |d| d.unavailable), [8, 9, 10, 11, 12]);
    assert!(description(&u, &name(12)).contains("unavailable"), "{}", description(&u, &name(12)));
    click(&mut u, 12);
    assert_eq!(u.state().chosen, 0);
    click(&mut u, 13);
    assert_eq!(u.state().value, Some(range(10, 13)));
    drag(&mut u, 20, &[21], 21);
    assert_eq!((u.state().value, u.state().began), (Some(range(10, 13)), Some(dec(20))), "too short: it goes on");
}

#[test]
fn read_only_and_disabled_choose_nothing() {
    for disabled in [false, true] {
        let mut u = user(S { disabled, read_only: !disabled, ..with(10, 12) });
        drag(&mut u, 17, &[18], 20);
        drag(&mut u, 12, &[], 14);
        click(&mut u, 5);
        let pos = center(&u, 6);
        u.touch_down(pos);
        u.frames(30);
        u.touch_up(pos);
        assert_eq!((u.state().chosen, u.state().began, drawn(&u)), (0, None, Some(range(10, 12))));
        // Also when it becomes so in the middle.
        let mut u = user(S::default());
        click(&mut u, 17);
        (u.state_mut().disabled, u.state_mut().read_only) = (disabled, !disabled);
        u.settle();
        (u.state_mut().disabled, u.state_mut().read_only) = (false, false);
        u.settle();
        assert_eq!((u.state().began, drawn(&u)), (None, None));
    }
}

// --- the app's value ------------------------------------------------------------------------

/// React Aria: "should clear the range when the value is reset", and a value that comes from elsewhere.
#[test]
fn react_aria_the_app_changes_the_value_in_the_middle() {
    for value in [None, Some(range(40, 42))] {
        let mut u = on_days(with(10, 12));
        u.key(Key::Enter);
        u.spoken();
        u.state_mut().value = value;
        u.settle();
        assert_eq!((u.state().began, drawn(&u), u.state().chosen), (None, value, 0));
        assert!(!u.spoken().iter().any(|s| s.contains("canceled")), "the app knows");
    }
}

#[test]
fn an_app_can_refuse_a_range() {
    let mut u = user(S { rejects: true, ..with(10, 12) });
    drag(&mut u, 17, &[], 20);
    assert_eq!((u.state().chosen, drawn(&u), u.state().began), (1, Some(range(10, 12)), None));
    drag(&mut u, 12, &[], 14);
    assert_eq!((u.state().chosen, drawn(&u)), (2, Some(range(10, 12))));
}

// --- what it says ---------------------------------------------------------------------------

/// React Aria components: "should support selected range states".
#[test]
fn react_aria_the_look_of_the_days() {
    let mut u = user(with(10, 13));
    let starts_and_ends = |u: &User<'_, S>| (days(u, |d| d.range_start), days(u, |d| d.range_end));
    assert_eq!((starts_and_ends(&u), days(&u, |d| d.selected)), ((vec![10], vec![13]), vec![10, 11, 12, 13]));
    assert_eq!(days(&u, |d| d.preview).len(), 0);
    click(&mut u, 20);
    assert_eq!((starts_and_ends(&u), days(&u, |d| d.preview)), ((vec![20], vec![20]), vec![20]), "both at once");
    let pos = center(&u, 18);
    u.hover_at(pos);
    assert_eq!((starts_and_ends(&u), days(&u, |d| d.preview)), ((vec![18], vec![20]), vec![18, 19, 20]));
    assert_eq!((days(&u, |d| d.hovered), days(&u, |d| d.active)), (vec![18], vec![18]));
}

/// Days of the months around are drawn in it too, and pressing one goes there.
#[test]
fn a_range_goes_on_into_the_next_month() {
    let mut u = user(with(29, 33));
    let drawn: Vec<_> = u.state().days.iter().filter(|d| d.in_range).map(|d| (d.date, d.outside)).collect();
    assert_eq!(drawn, [(dec(29), false), (dec(30), false), (dec(31), false), (dec(32), true), (dec(33), true)]);
    click(&mut u, 20);
    // The 1st of January is a Friday, as is Christmas.
    let pos = center(&u, 25) + (center(&u, 25) - center(&u, 18));
    u.click_at(pos);
    assert_eq!((u.state().value, u.state().current), (Some(range(20, 32)), Some(dec(32))));
}

/// React Aria: "announces when the selected date range changes" once, and the descriptions of the days.
#[test]
fn react_aria_what_a_screen_reader_says() {
    let mut u = on_days(S::default());
    let grid = u.query_all_by_role(Role::Grid).next().unwrap().accesskit_node().data().is_multiselectable();
    assert!(grid);
    assert_eq!(description(&u, &format!("Today, {}", name(4))), "Click to start selecting date range");
    assert_eq!(description(&u, &name(8)), "", "only where a press would be");
    u.spoken();
    u.key(Key::Enter);
    assert_eq!(u.spoken(), [format!("{}, selected, Click to finish selecting date range", name(5))]);
    u.key(Key::ArrowDown);
    assert_eq!(u.spoken(), [format!("{}, selected, Click to finish selecting date range", name(12))]);
    u.key(Key::Enter);
    u.frames(30);
    let whole = "Selected Range: Friday, December 4, 2026 to Saturday, December 12, 2026";
    let spoken = u.spoken();
    assert_eq!(spoken.iter().filter(|s| *s == whole).count(), 1, "{spoken:?}");
    assert_eq!(description(&u, &name(12)), format!("{whole}, Click to start selecting date range"));
    assert_eq!(description(&u, &format!("Today, {}", name(4))), whole);
    assert_eq!(description(&u, &name(8)), "");
    // The days are the same and it isn't said again.
    u.frames(30);
    assert!(u.spoken().is_empty());
}

/// React Aria: "selects a range with virtual clicks": there is no hovering in between.
#[test]
fn react_aria_a_screen_reader_can_choose_a_range() {
    let mut u = user(S::default());
    u.at(&name(17), Action::Click);
    assert_eq!((u.state().began, u.focused_role(), at(&u)), (Some(dec(17)), Some(Role::Grid), name(17)));
    u.at(&name(20), Action::Focus);
    assert_eq!(drawn(&u), Some(range(17, 20)));
    u.at(&name(23), Action::Click);
    assert_eq!(u.state().log, ["2026-12-17/2026-12-23 Virtual"]);
}

// --- in other things ------------------------------------------------------------------------

#[derive(Default)]
struct Picker {
    open: bool,
    stay: Option<DateRange>,
    grid: Option<Id>,
}

/// The first Escape gives up the range, the second closes the dialog. Closed in the middle, nothing is
/// chosen, and it starts anew.
#[test]
fn a_range_calendar_in_a_dialog() {
    let h = Harness::builder().with_size(egui::vec2(500.0, 500.0)).build_ui_state(
        |ui, s: &mut Picker| {
            let button = Button::new("Choose dates").show(ui, |ui, _| ui.label("Choose dates"));
            s.open |= button.pressed.is_some();
            let mut dialog = Dialog::new("picker", &mut s.open).label("Stay").trigger(&button.response);
            if let Some(grid) = s.grid {
                dialog = dialog.initial_focus(grid);
            }
            dialog.show(ui.ctx(), |ui, _| {
                let out = Calendar::range("Stay", &mut s.stay, dec(4)).show(ui, |ui, cal| {
                    cal.previous(ui, |ui, _| ui.label("<"));
                    cal.month(ui, 0, |ui, h| drop(ui.label(&*h.text)), |ui, day| drop(ui.label(day.date.day().to_string())));
                });
                s.grid = Some(out.grid);
            });
        },
        Picker::default(),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.click("Choose dates");
    u.frames(5);
    u.key(Key::Enter);
    u.key(Key::Escape);
    u.frames(5);
    assert!(u.state().open, "only the range is given up");
    u.key(Key::Enter);
    let out = egui::pos2(5.0, 495.0);
    u.click_at(out);
    u.frames(5);
    assert_eq!((u.state().open, u.state().stay), (false, None), "closed in the middle");
    u.click("Choose dates");
    u.frames(5);
    u.key(Key::Escape);
    u.frames(5);
    assert!(!u.state().open, "nothing was begun");
}

// --- battle ---------------------------------------------------------------------------------

#[test]
fn many_keys_in_one_frame_count_in_order() {
    let mut u = on_days(S::default());
    let press = |key| [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
    u.one_frame([Key::Space, Key::ArrowDown, Key::Space, Key::Space, Key::Escape, Key::ArrowLeft].into_iter().flat_map(press));
    assert_eq!((u.state().value, u.state().began, at(&u)), (Some(range(4, 12)), None, name(12)));
}

#[test]
fn a_held_key_begins_and_does_not_finish() {
    let mut u = on_days(S::default());
    u.hold(Key::Enter, 20);
    u.let_go(Key::Enter);
    assert_eq!((u.state().began, u.state().chosen, at(&u)), (Some(dec(4)), 0, name(5)));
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

/// The widget against a model a few lines long: a day where it began, the current day and the value.
#[test]
fn keys_and_clicks_match_the_model() {
    for seed in 1..=20u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let (min, max) = (dec(2 + r.next(5) as i32), dec(25 + r.next(6) as i32));
        let rtl = r.next(2) == 0;
        let mut u = on_days(S { rtl, min: Some(min), max: Some(max), today: dec(12), ..S::default() });
        let (mut now, mut began, mut value) = (dec(12), None::<Date>, None);
        for step in 0..40 {
            let choose = |day: Date, began: &mut Option<Date>, value: &mut Option<DateRange>| match began.take() {
                Some(first) => *value = Some(DateRange::new(first, day)),
                None => *began = Some(day),
            };
            let what = r.next(8);
            match what {
                0..=3 => {
                    let forward = if rtl { -1 } else { 1 };
                    let (key, days) = [(Key::ArrowUp, -7), (Key::ArrowDown, 7), (Key::ArrowLeft, -forward), (Key::ArrowRight, forward)][what];
                    u.key(key);
                    now = now.plus_days(days).clamp(min, max);
                }
                4 | 5 => {
                    u.key(Key::Enter);
                    choose(now, &mut began, &mut value);
                    if began.is_some() {
                        now = if now == max { now.plus_days(-1) } else { now.plus_days(1) };
                    }
                }
                6 => {
                    u.key(Key::Escape);
                    began = None;
                }
                _ => {
                    now = min.plus_days(r.next((max.number() - min.number()) as usize) as i32);
                    // The ends of a range are held on to: that is tested by itself.
                    if began.is_none() && value.is_some_and(|v: DateRange| v.start() == now || v.end() == now) {
                        u.key(Key::Enter);
                        now = u.state().current.unwrap();
                        began = u.state().began;
                        continue;
                    }
                    click(&mut u, now.day().into());
                    choose(now, &mut began, &mut value);
                }
            }
            let shown = began.map(|b| DateRange::new(b, now)).or(value);
            assert_eq!((u.state().current, u.state().began, u.state().value), (Some(now), began, value), "seed {seed} step {step}");
            assert_eq!(drawn(&u), shown, "seed {seed} step {step}");
        }
    }
}

/// Keys, clicks, drags, fingers, screen-reader actions and an app that changes everything: every frame is
/// linted by the driver, only a legal range is chosen, and nothing gets stuck.
#[test]
fn a_storm_of_input_keeps_the_tree_valid_and_the_range_legal() {
    let all = [
        Key::ArrowDown,
        Key::ArrowUp,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::End,
        Key::PageDown,
        Key::PageUp,
        Key::Space,
        Key::Enter,
        Key::Enter,
        Key::Escape,
        Key::Tab,
    ];
    for seed in 1..=10u64 {
        let mut r = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let start = [dec(24), Date::MIN, Date::MAX][r.next(3)];
        let mut u = user(S {
            today: start,
            months: 1 + r.next(3),
            rtl: seed % 4 == 0,
            weeks: seed % 3 == 0,
            outside: Some(seed % 2 == 0),
            give_up: seed % 5 == 0,
            ..S::default()
        });
        for step in 0..120 {
            let mut pos = || egui::pos2(r.next(720) as f32, r.next(260) as f32);
            let (from, to) = (pos(), pos());
            let before = u.state().chosen;
            match r.next(13) {
                0..=4 => u.key(all[r.next(all.len())]),
                5 => u.click_at(from),
                6 => u.drag(from, to, 3),
                7 => u.hover_at(from),
                8 => u.tap_at(from),
                9 => {
                    u.touch_down(from);
                    u.frames(r.next(20));
                    u.touch_move(to);
                    u.touch_up(to);
                }
                10 => {
                    let cells: Vec<String> = u.query_all_by_role(Role::GridCell).filter_map(|n| n.accesskit_node().label()).collect();
                    u.at(&cells[r.next(cells.len())], [Action::Focus, Action::Click][r.next(2)]);
                }
                11 => {
                    let near = u.state().current.unwrap();
                    let s = u.state_mut();
                    s.taken = (0..5).map(|i| near.plus_days(i * 9 - 20)).collect();
                    s.min = (r.next(2) == 0).then(|| near.plus_days(-(r.next(60) as i32)));
                    s.max = (r.next(2) == 0).then(|| near.plus_days(r.next(60) as i32 - 5));
                    (s.across, s.nights) = (r.next(2) == 0, r.next(4) as u32);
                    u.settle();
                    continue;
                }
                _ => {
                    u.state_mut().value = [None, Some(DateRange::new(start, start))][r.next(2)];
                    u.state_mut().months = 1 + r.next(3);
                    u.settle();
                    continue;
                }
            }
            let s = u.state();
            if s.chosen > before {
                let value = s.value.unwrap();
                let min = s.min.unwrap_or(Date::MIN);
                let max = s.max.unwrap_or(Date::MAX).max(min);
                assert!(min <= value.start() && value.end() <= max && value.days() > s.nights, "seed {seed} step {step}: {value}");
                assert!(!s.taken.contains(&value.start()) && !s.taken.contains(&value.end()), "seed {seed} step {step}: {value}");
                assert!(s.across || !s.taken.iter().any(|d| value.contains(*d)), "seed {seed} step {step}: {value}");
            }
        }
        u.pointer_gone();
        u.tab_to("Before");
        assert!(!u.state().days.iter().any(|d| d.active || d.pressed || d.hovered || d.preview), "seed {seed}: nothing stuck");
        assert_eq!(u.state().began, None, "seed {seed}");
    }
}

/// Beginning, extending and finishing change how days look, not where anything is.
#[test]
fn nothing_moves_while_a_range_is_chosen() {
    for months in [1, 2] {
        let mut u = on_days(S { months, today: dec(10), taken: vec![dec(15)], ..S::default() });
        let places = |u: &User<'_, S>| -> Vec<Rect> {
            let cells = u.query_all_by_role(Role::GridCell).map(|n| n.rect());
            cells.chain(["Before", "After", "Previous month", "Next month"].map(|n| u.rect(n))).collect()
        };
        let start = places(&u);
        for key in [Key::Enter, Key::ArrowRight, Key::PageDown, Key::Enter, Key::Enter, Key::Escape] {
            u.harness().key_press(key);
            for frame in 0..6 {
                u.frames(1);
                assert_eq!(places(&u), start, "{key:?}, frame {frame}");
            }
        }
    }
}

/// Also with a range that was begun, the pointer on a day, and after a finger was held.
#[test]
fn it_rests_when_nothing_happens() {
    let mut u = on_days(S { taken: vec![dec(25)], ..S::default() });
    let rests = |u: &mut User<'_, S>, what: &str| {
        u.frames(60);
        let out = u.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        assert!(out > std::time::Duration::from_millis(500), "{what}: it asks for a frame in {out:?}");
    };
    u.key(Key::Enter);
    rests(&mut u, "begun");
    let pos = center(&u, 9);
    u.hover_at(pos);
    rests(&mut u, "hovered");
    u.click_at(pos);
    rests(&mut u, "finished");
    u.touch_down(pos);
    u.frames(20);
    u.touch_up(pos);
    rests(&mut u, "held");
}

/// A year at once, a screen reader listening, a range over all of it that grows with an arrow held.
#[test]
fn speed_a_range_over_twelve_months_stays_fast() {
    let mut h = harness_at(S { months: 12, taken: vec![dec(-40)], outside: Some(true), weeks: true, today: dec(1), ..S::default() }, 1.0);
    for _ in 0..4 {
        h.key_press(Key::Tab);
    }
    h.key_press(Key::Enter);
    h.run_steps(14);
    let before = h.state().current;
    assert!(h.state().began.is_some());
    let start = std::time::Instant::now();
    for _ in 0..60 {
        h.event(Event::Key { key: Key::ArrowDown, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE });
        h.step();
    }
    let per = start.elapsed() / 60;
    eprintln!("12 months, a range that grows: {per:?} per frame");
    assert_eq!(h.state().current, before.map(|d| d.plus_days(60 * 7)));
    assert!(per < std::time::Duration::from_millis(40), "{per:?} per frame");
}

/// The first day of the week moves the columns, and the pointer finds them there.
#[test]
fn a_week_can_start_on_any_day() {
    for first in Weekday::ALL {
        let h = Harness::builder().with_size(egui::vec2(400.0, 300.0)).build_ui_state(
            move |ui, s: &mut Option<DateRange>| {
                Calendar::range("Stay", s, dec(1)).first_day(first).show(ui, |ui, cal| {
                    cal.month(ui, 0, |ui, h| drop(ui.label(&*h.text)), |ui, day| drop(ui.label(day.date.day().to_string())));
                });
            },
            None,
        );
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        let (from, to) = (u.rect(&name(9)).center(), u.rect(&name(26)).center());
        u.drag(from, to, 1);
        assert_eq!(*u.state(), Some(range(9, 26)), "{first:?}");
    }
}
