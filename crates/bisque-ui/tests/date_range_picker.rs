//! Two date fields with a calendar for a range: cases ported from React Aria (`DateRangePicker.test.js` of React Spectrum
//! and of the React Aria Components), plus battle and stress tests.

use bisque_test::User;
use bisque_ui::core::{Date, DateRange, English, Strings};
use bisque_ui::{Button, DateField, DatePattern, DateRangePicker, PointerType};
use egui::accesskit::{Action, Role};
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

fn d(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

fn r(a: Date, b: Date) -> Option<DateRange> {
    Some(DateRange::new(a, b))
}

const START: [&str; 3] = ["month, Start date, Trip", "day, Start date, Trip", "year, Start date, Trip"];
const END: [&str; 3] = ["month, End date, Trip", "day, End date, Trip", "year, End date, Trip"];
const BUTTON: &str = "Calendar, Trip";

#[derive(Default)]
struct S {
    value: Option<DateRange>,
    min: Option<Date>,
    max: Option<Date>,
    taken: Option<Date>,
    read_only: bool,
    disabled: bool,
    keep_open: bool,
    reset: bool,
    rejects: bool,
    hidden: bool,
    rtl: bool,
    first: Option<egui::Id>,
    changes: Vec<PointerType>,
    commits: Vec<Option<DateRange>>,
    errors: [Option<String>; 2],
    /// The errors in the frame it was committed.
    saved_with: [Option<String>; 2],
    editing: bool,
    open: bool,
    drawn: [Vec<String>; 2],
    /// Where the line between the fields is.
    dash: Option<egui::Rect>,
}

fn with(a: Date, b: Date) -> S {
    S { value: r(a, b), ..S::default() }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    if !s.hidden {
        picker(ui, s);
    }
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn arabic(field: DateField<'_>) -> DateField<'_> {
    field.pattern(DatePattern::of("ar"))
}

fn required(field: DateField<'_>) -> DateField<'_> {
    field.required(true)
}

fn picker(ui: &mut egui::Ui, s: &mut S) {
    let mut value = s.value;
    let taken = s.taken;
    let mut picker = DateRangePicker::new("Trip", &mut value, d(2026, 12, 24)).min(s.min).max(s.max).read_only(s.read_only).disabled(s.disabled);
    picker = picker.keep_open(s.keep_open).reset(s.reset).fields(if s.rtl { arabic } else { required }).calendar(|c| c.outside_days(false));
    if taken.is_some() {
        picker = picker.unavailable(move |date| Some(date) == taken);
    }
    let (drawn, dash) = (&mut s.drawn, &mut s.dash);
    let out = picker.show(
        ui,
        |ui, p| {
            ui.horizontal(|ui| {
                let [a, b] = drawn;
                let lay = |ui: &mut egui::Ui, f: &mut bisque_ui::DateFieldParts<'_>, drawn: &mut Vec<String>| {
                    drawn.clear();
                    let part = |ui: &mut egui::Ui, part: &bisque_ui::DateSegment<'_>| {
                        drawn.push(part.text.to_string());
                        ui.label(&*part.text);
                    };
                    f.segments(ui, part, |ui, between| drop(ui.label(between)));
                };
                p.start(ui, |ui, f| lay(ui, f, a));
                *dash = Some(ui.allocate_exact_size(egui::vec2(40.0, 18.0), egui::Sense::hover()).0);
                p.end(ui, |ui, f| lay(ui, f, b));
                p.button(ui, |ui, _| ui.label("pick"));
            });
        },
        |ui, cal| {
            cal.previous(ui, |ui, _| ui.label("<"));
            cal.next(ui, |ui, _| ui.label(">"));
            cal.month(ui, 0, |ui, h| drop(ui.label(&*h.text)), |ui, day| drop(ui.label(day.date.day().to_string())));
        },
    );
    s.changes.extend(out.changed);
    (s.errors, s.editing, s.open, s.first) = (out.errors, out.editing, out.open, out.first);
    if out.committed {
        s.commits.push(value);
        s.saved_with.clone_from(&s.errors);
    }
    if !s.rejects {
        s.value = value;
    }
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(600.0, 500.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    User::new(h)
}

fn full(date: Date) -> String {
    English.full_date(date).into_owned()
}

fn day(u: &User<'_, S>) -> Option<String> {
    u.query_all_by_role(Role::Grid).find_map(|n| n.accesskit_node().active_descendant()).and_then(|n| n.label())
}

fn drawn(u: &User<'_, S>) -> [String; 2] {
    [0, 1].map(|i| u.state().drawn[i].join("/"))
}

fn errors<'a>(u: &'a User<'_, S>) -> [Option<&'a str>; 2] {
    [0, 1].map(|i| u.state().errors[i].as_deref())
}

/// Click the days that have these names, or begin with them.
fn click_day(u: &mut User<'_, S>, date: Date) {
    let name = full(date);
    let at = u.query_all_by(|n| n.label().is_some_and(|l| l.contains(&name)) && n.role() == Role::GridCell).next().map(|n| n.rect().center());
    u.click_at(at.unwrap_or_else(|| panic!("no {name}")));
    u.frames(5);
}

/// React Aria: "should render a DateRangePicker with a specified date range"; the labels.
#[test]
fn react_aria_two_fields_in_a_group_and_a_button() {
    let u = user(with(d(2019, 2, 3), d(2019, 5, 6)));
    assert_eq!(drawn(&u), ["2/3/2019", "5/6/2019"]);
    let group = |name: &str| u.query_all_by(|n| n.role() == Role::Group && n.label().as_deref() == Some(name)).count();
    assert_eq!(["Trip", "Start date, Trip", "End date, Trip"].map(group), [1; 3]);
    for name in START.iter().chain(&END) {
        assert!(u.find(name).accesskit_node().data().is_required(), "{name}");
    }
    let button = u.find(BUTTON);
    assert_eq!(button.accesskit_node().data().description(), Some("Selected Range: Sunday, February 3, 2019 to Monday, May 6, 2019"));
    let mut u = user(S::default());
    assert_eq!(drawn(&u), ["mm/dd/yyyy"; 2]);
    let first = u.state().first.unwrap();
    u.harness().ctx.memory_mut(|m| m.request_focus(first));
    u.frames(2);
    assert_eq!(u.focused().as_deref(), Some(START[0]), "for a label");
}

/// React Aria: "DateRangePicker should support arrow keys to move between segments in an RTL locale".
#[test]
fn react_aria_right_to_left() {
    let mut u = user(S { rtl: true, ..with(d(2019, 2, 3), d(2019, 5, 6)) });
    u.tab_to(START[1]);
    for name in [START[0], START[2], END[1], END[0]] {
        u.key(Key::ArrowLeft);
        assert_eq!(u.focused().as_deref(), Some(name));
    }
    u.key(Key::ArrowRight);
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some(START[2]));
}

/// React Aria: "should trigger right arrow key event for segment navigation"; the focus manager has both fields.
#[test]
fn react_aria_the_arrows_go_from_one_field_to_the_other() {
    let mut u = user(with(d(2019, 2, 3), d(2019, 5, 6)));
    u.tab_to(START[0]);
    for name in START[1..].iter().chain(&END).chain([&END[2]]) {
        u.key(Key::ArrowRight);
        assert_eq!(u.focused().as_deref(), Some(*name));
    }
    for name in END[..2].iter().rev().chain(START.iter().rev()).chain([&START[0]]) {
        u.key(Key::ArrowLeft);
        assert_eq!(u.focused().as_deref(), Some(*name));
    }
    // Tab goes through them all as well.
    for name in START[1..].iter().chain(&END).chain([&BUTTON, &"After"]) {
        u.tab();
        assert_eq!(u.focused().as_deref(), Some(*name));
    }
    // It went by with Tab: nothing is left of that for the next key.
    u.tab_to(START[2]);
    u.tab();
    u.key(Key::ArrowUp);
    assert_eq!((u.focused().as_deref(), u.state().value), (Some(END[0]), r(d(2019, 2, 3), d(2019, 6, 6))));
    u.shift_tab();
    u.key(Key::ArrowUp);
    assert_eq!((u.focused().as_deref(), u.state().value), (Some(START[2]), None));
    u.key(Key::ArrowDown);
    u.tab();
    u.key(Key::ArrowDown);
    assert_eq!((u.focused().as_deref(), u.state().value), (Some(END[0]), r(d(2019, 2, 3), d(2019, 5, 6))));
    u.tab_to("After");
    u.shift_tab();
    u.shift_tab();
    u.key(Key::ArrowUp);
    assert_eq!((u.focused().as_deref(), u.state().value), (Some(END[2]), r(d(2019, 2, 3), d(2020, 5, 6))));
    // Nor in an empty field, which has less to forget when it is left.
    let mut u = user(S::default());
    u.tab_to(START[2]);
    u.tab();
    u.shift_tab();
    u.key(Key::ArrowUp);
    assert_eq!((u.focused().as_deref(), drawn(&u)[0].as_str()), (Some(START[2]), "mm/dd/2026"));
}

/// React Aria: "should not fire onChange until both start and end dates have been entered", "by entering text".
#[test]
fn react_aria_a_range_is_typed_in_one_go() {
    for fast in [false, true] {
        let mut u = user(S::default());
        u.tab_to(START[0]);
        if fast {
            u.type_text("122420261231");
            u.frames(3);
        } else {
            u.type_slowly("12242026");
            assert_eq!((u.focused().as_deref(), u.state().changes.len()), (Some(END[0]), 0), "one day is no range");
            u.type_slowly("1231");
        }
        assert_eq!((u.focused().as_deref(), u.state().value), (Some(END[2]), None), "{fast}");
        u.type_text("2026");
        assert_eq!(u.state().value, r(d(2026, 12, 24), d(2026, 12, 31)), "{fast}");
        assert!(u.state().commits.is_empty(), "still in it");
        u.tab();
        assert_eq!(u.state().commits, [r(d(2026, 12, 24), d(2026, 12, 31))]);
        assert_eq!(errors(&u), [None, None]);
    }
}

/// React Aria: "should edit a date range with the arrow keys", "should support backspace".
#[test]
fn react_aria_each_day_is_edited() {
    let mut u = user(with(d(2019, 2, 3), d(2019, 5, 6)));
    u.tab_to(START[0]);
    u.key(Key::ArrowDown);
    assert_eq!(u.state().value, r(d(2019, 1, 3), d(2019, 5, 6)));
    u.tab_to(END[2]);
    u.key(Key::ArrowUp);
    assert_eq!((u.state().value, u.state().changes.len()), (r(d(2019, 1, 3), d(2020, 5, 6)), 2));
    assert!(u.state().commits.is_empty());
    // Backspace in an empty part goes back, into the other field too.
    u.tab_to(END[0]);
    assert_eq!(u.focused().as_deref(), Some(END[0]));
    u.key(Key::Backspace);
    assert_eq!((u.state().value, drawn(&u)[1].as_str()), (None, "mm/6/2020"));
    u.key(Key::Backspace);
    assert_eq!(u.focused().as_deref(), Some(START[2]));
    u.tab_to(BUTTON);
    assert_eq!((u.state().commits.last(), errors(&u)), (Some(&None), [None, Some("Enter the whole date.")]));
}

/// React Aria: "should emit onChange when selecting a date range in the calendar"; "should support close on select".
#[test]
fn react_aria_a_range_is_chosen_with_two_days() {
    let mut u = user(with(d(2019, 2, 3), d(2019, 2, 6)));
    u.click(BUTTON);
    u.frames(5);
    assert!(u.state().open && u.focused_role() == Some(Role::Grid));
    assert!(day(&u).is_some_and(|l| l.contains(&full(d(2019, 2, 3)))), "{:?}", day(&u));
    click_day(&mut u, d(2019, 2, 20));
    assert_eq!((u.state().open, u.state().value), (true, r(d(2019, 2, 3), d(2019, 2, 6))), "one day is no range");
    click_day(&mut u, d(2019, 2, 12));
    let range = r(d(2019, 2, 12), d(2019, 2, 20));
    assert_eq!((u.state().open, u.state().value, u.state().commits.as_slice()), (false, range, [range].as_slice()));
    assert_eq!((u.state().changes.as_slice(), u.focused().as_deref()), ([PointerType::Mouse].as_slice(), Some(BUTTON)));
    assert_eq!(drawn(&u), ["2/12/2019", "2/20/2019"]);

    let mut u = user(S { keep_open: true, ..S::default() });
    u.click(BUTTON);
    u.frames(5);
    u.key(Key::Enter);
    u.key(Key::ArrowRight);
    u.key(Key::Enter);
    u.frames(5);
    assert_eq!((u.state().open, u.state().value), (true, r(d(2026, 12, 24), d(2026, 12, 26))), "it goes on by a day by itself");
    assert_eq!((u.state().commits.len(), u.state().changes.as_slice()), (1, [PointerType::Keyboard].as_slice()));
}

/// The first Escape is for the range that was begun. Nothing of it is left.
#[test]
fn escape_gives_up_a_range_and_then_closes() {
    let mut u = user(with(d(2019, 2, 3), d(2019, 2, 6)));
    u.tab_to(END[1]);
    u.chord(Modifiers::ALT, Key::ArrowDown);
    u.frames(5);
    u.key(Key::Enter);
    u.key(Key::ArrowRight);
    u.key(Key::Escape);
    u.frames(5);
    assert!(u.state().open);
    u.key(Key::Escape);
    u.frames(5);
    assert_eq!((u.state().open, u.focused().as_deref()), (false, Some(END[1])));
    assert_eq!((u.state().value, u.state().changes.len(), u.state().commits.len()), (r(d(2019, 2, 3), d(2019, 2, 6)), 0, 0));
}

/// React Aria: "should display an error icon when the end date is less than the start date", and the limits.
#[test]
fn react_aria_what_is_wrong() {
    let reversed = Some("Start date must be before end date.");
    let mut u = user(with(d(1980, 2, 1), d(1980, 2, 3)));
    u.tab_to(END[2]);
    u.key(Key::ArrowDown);
    assert_eq!((errors(&u), u.state().value), ([None, reversed], None));
    assert_eq!(drawn(&u), ["2/1/1980", "2/3/1979"], "the days stay");
    u.key(Key::ArrowUp);
    assert_eq!((errors(&u), u.state().value), ([None, None], r(d(1980, 2, 1), d(1980, 2, 3))));
    // The first day after the last: also the last one is wrong. One and the same day is a range.
    u.tab_to(START[1]);
    u.type_text("4");
    assert_eq!(errors(&u), [None, reversed]);
    u.tab_to(START[1]);
    u.type_text("03");
    assert_eq!((errors(&u), u.state().value), ([None, None], r(d(1980, 2, 3), d(1980, 2, 3))));

    let limited = || S { min: Some(d(2026, 12, 5)), max: Some(d(2026, 12, 20)), taken: Some(d(2026, 12, 9)), ..with(d(2026, 12, 6), d(2026, 12, 7)) };
    let (early, late, taken) = ("Value must be 12/5/2026 or later.", "Value must be 12/20/2026 or earlier.", "Selected date unavailable.");
    for (typed, want) in [(["4", "8"], [Some(early), None]), (["6", "21"], [None, Some(late)]), (["9", "10"], [Some(taken), None])] {
        let mut u = user(limited());
        for (part, text) in [START[1], END[1]].into_iter().zip(typed) {
            u.tab_to(part);
            u.type_text(text);
        }
        u.tab_to(BUTTON);
        assert_eq!(errors(&u), want, "{typed:?}");
        // The calendar has the same limits, and what is chosen there is right.
        u.key(Key::Enter);
        u.frames(5);
        let disabled = |date| {
            u.query_all_by(|n| n.role() == Role::GridCell && n.label().is_some_and(|l| l.contains(&full(date))))
                .all(|n| n.accesskit_node().data().is_disabled())
        };
        assert!(disabled(d(2026, 12, 4)) && disabled(d(2026, 12, 21)) && !disabled(d(2026, 12, 12)));
        click_day(&mut u, d(2026, 12, 9)); // Taken: nothing begins.
        click_day(&mut u, d(2026, 12, 12));
        click_day(&mut u, d(2026, 12, 14));
        assert_eq!((errors(&u), u.state().value), ([None, None], r(d(2026, 12, 12), d(2026, 12, 14))));
        assert_eq!(u.state().saved_with, [None, None], "nor in the frame it was chosen");
    }
}

/// Only one of the days: that is said when the focus has left both fields, and not in the calendar.
#[test]
fn one_day_alone() {
    let whole = Some("Enter the whole date.");
    for (i, part) in [START[0], END[0]].into_iter().enumerate() {
        let mut u = user(S::default());
        u.tab_to(part);
        u.type_text("12282026");
        u.tab_to(if i == 0 { END[1] } else { END[2] });
        assert_eq!(errors(&u), [None, None], "still in it");
        u.chord(Modifiers::ALT, Key::ArrowDown);
        u.frames(5);
        assert_eq!((u.state().open, errors(&u)), (true, [None, None]));
        assert_eq!(day(&u).map(|l| l.contains(&full(d(2026, 12, 28)))), Some(true), "it opens at the day there is");
        u.key(Key::Escape);
        u.frames(5);
        u.tab_to("After");
        let mut want = [None, None];
        want[1 - i] = whole;
        assert_eq!((errors(&u), u.state().value, u.state().commits.len()), (want, None, 0));
        // Both empty is no mistake.
        u.state_mut().reset = true;
        u.frames(2);
        u.state_mut().reset = false;
        u.frames(2);
        assert_eq!((errors(&u), drawn(&u)), ([None, None], ["mm/dd/yyyy".to_owned(), "mm/dd/yyyy".to_owned()]));
    }
}

/// Also a part of one day goes with a reset.
#[test]
fn a_reset_empties_what_is_half_typed() {
    let mut u = user(S::default());
    u.tab_to(END[0]);
    u.type_text("5");
    u.tab_to("After");
    assert_eq!(drawn(&u)[1], "5/dd/yyyy");
    u.state_mut().reset = true;
    u.frames(2);
    assert_eq!((drawn(&u)[1].as_str(), errors(&u)), ("mm/dd/yyyy", [None, None]));
}

/// An empty part of the last day begins with that of the first.
#[test]
fn the_last_day_starts_from_the_first() {
    let mut u = user(S::default());
    u.tab_to(START[0]);
    u.type_text("5172030");
    u.key(Key::ArrowUp);
    u.tab();
    u.key(Key::ArrowUp);
    u.tab();
    u.key(Key::ArrowUp);
    assert_eq!(u.state().value, r(d(2030, 5, 17), d(2030, 5, 17)));
}

/// React Aria: "should focus the first segment of each field on mouse down", "... on the dash".
#[test]
fn react_aria_a_press_between_the_fields() {
    let dash = |u: &User<'_, S>| u.state().dash.unwrap();
    let mut u = user(S::default());
    let at = dash(&u).center();
    u.click_at(at);
    assert_eq!(u.focused().as_deref(), Some(START[0]), "it is empty");
    let mut u = user(with(d(2019, 2, 3), d(2019, 2, 6)));
    let at = dash(&u).center();
    u.click_at(at);
    assert_eq!(u.focused().as_deref(), Some(START[2]));
    u.tab_to(END[1]);
    u.type_text("8");
    let at = dash(&u).center();
    u.click_at(at);
    assert_eq!((u.focused().as_deref(), u.state().commits.len()), (Some(START[2]), 0), "it was never left");
    // As fast as a finger does it: egui takes such a click for one elsewhere.
    u.tab_to(END[1]);
    u.type_text("9");
    u.harness().event(Event::PointerMoved(at));
    for pressed in [true, false] {
        u.harness().event(Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    u.frames(6);
    assert_eq!((u.focused().as_deref(), u.state().commits.len()), (Some(START[2]), 0), "nor now");
    let mut u = user(S { disabled: true, ..S::default() });
    let at = dash(&u).center();
    u.click_at(at);
    assert_eq!(u.focused(), None);
}

#[test]
fn react_aria_disabled_and_read_only() {
    for (disabled, read_only) in [(true, false), (false, true)] {
        let mut u = user(S { disabled, read_only, ..with(d(2019, 2, 3), d(2019, 2, 6)) });
        u.click(BUTTON);
        assert!(!u.state().open && u.find(BUTTON).accesskit_node().data().is_disabled());
        if read_only {
            u.tab_to(START[1]);
            u.type_text("7");
            u.chord(Modifiers::ALT, Key::ArrowDown);
            u.frames(5);
            assert!(!u.state().open);
        } else {
            assert!(START.iter().chain(&END).all(|n| u.find(n).accesskit_node().data().is_disabled()));
        }
        assert_eq!(u.state().value, r(d(2019, 2, 3), d(2019, 2, 6)));
    }
}

/// React Aria: "should reset to the placeholder if controlled value is set to null", controlled values.
#[test]
fn react_aria_the_app_sets_and_refuses() {
    let mut u = user(with(d(2019, 2, 3), d(2019, 2, 6)));
    u.state_mut().value = r(d(2020, 1, 1), d(2020, 1, 2));
    u.frames(2);
    assert_eq!(drawn(&u), ["1/1/2020", "1/2/2020"]);
    u.state_mut().value = None;
    u.frames(2);
    assert_eq!((drawn(&u), u.state().commits.len()), (["mm/dd/yyyy".to_owned(), "mm/dd/yyyy".to_owned()], 0));

    let mut u = user(S { rejects: true, ..with(d(2019, 2, 3), d(2019, 2, 6)) });
    u.tab_to(START[0]);
    u.key(Key::ArrowDown);
    u.frames(2);
    assert_eq!((drawn(&u)[0].as_str(), u.state().changes.len()), ("2/3/2019", 1));
    u.click(BUTTON);
    u.frames(5);
    click_day(&mut u, d(2019, 2, 12));
    click_day(&mut u, d(2019, 2, 14));
    assert_eq!((u.state().open, drawn(&u)), (false, ["2/3/2019".to_owned(), "2/6/2019".to_owned()]));
    u.tab_to("After");
    assert_eq!(u.state().commits.len(), 1, "chosen once, and not again when it is left");

    // One that went begins anew.
    let mut u = user(S::default());
    u.tab_to(START[0]);
    u.type_text("12242026");
    u.state_mut().hidden = true;
    u.frames(2);
    u.state_mut().hidden = false;
    u.frames(2);
    assert_eq!(drawn(&u)[0], "mm/dd/yyyy");
}

#[test]
fn a_screen_reader_chooses_a_range() {
    let mut u = user(with(d(2019, 2, 3), d(2019, 2, 6)));
    u.at(END[1], Action::Increment);
    assert_eq!((u.state().value, u.state().changes.as_slice()), (r(d(2019, 2, 3), d(2019, 2, 7)), [PointerType::Virtual].as_slice()));
    assert_eq!(u.state().commits.len(), 1, "the focus isn't in it");
    u.at(BUTTON, Action::Expand);
    u.frames(5);
    assert!(u.state().open && u.focused_role() == Some(Role::Grid));
    let said = u.spoken().join(" | ");
    assert!(said.contains(BUTTON), "{said}");
}

#[test]
fn nothing_moves_and_it_rests() {
    let mut u = user(with(d(2019, 2, 3), d(2019, 2, 6)));
    let places = |u: &User<'_, S>| [START[0], START[2], END[0], END[2], BUTTON, "After"].map(|n| u.rect(n));
    let start = places(&u);
    u.tab_to(END[2]);
    u.key(Key::ArrowDown);
    assert_eq!(places(&u), start, "invalid");
    u.harness().event(Event::Key { key: Key::ArrowDown, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::ALT });
    for frame in 0..8 {
        u.frames(1);
        assert_eq!(u.rect(START[0]), start[0], "frame {frame}");
    }
    u.key(Key::Escape);
    u.frames(60);
    assert_eq!(places(&u), start);
    let delay = u.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay;
    assert!(delay > std::time::Duration::from_millis(500), "it rests: {delay:?}");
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

#[test]
fn a_storm_of_input_keeps_the_range_sound() {
    let keys = [Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::PageDown, Key::Enter, Key::Escape, Key::Tab, Key::Backspace];
    for seed in 1..=12u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut u = user(S { taken: Some(d(2026, 12, 25)), keep_open: seed % 3 == 0, ..S::default() });
        for step in 0..120 {
            let at = format!("seed {seed} step {step}");
            match rng.next(10) {
                0..=3 => u.key(keys[rng.next(keys.len())]),
                4 => u.chord(Modifiers::ALT, Key::ArrowDown),
                5 => u.type_text(&rng.next(100_000).to_string()),
                6 if u.exists(BUTTON) => u.click(BUTTON),
                7 => {
                    let pos = egui::pos2(rng.next(400) as f32, rng.next(300) as f32);
                    u.click_at(pos);
                }
                8 => {
                    let s = u.state_mut();
                    (s.read_only, s.disabled) = (rng.next(5) == 0, rng.next(5) == 0);
                }
                _ => u.state_mut().value = [None, r(d(2026, 12, 20), d(2026, 12, 24)), r(Date::MIN, Date::MAX)][rng.next(3)],
            }
            u.frames(4);
            u.settle();
            let s = u.state();
            assert_eq!(u.query_by_role(Role::Dialog).is_some(), s.open, "{at}");
            assert!(!(s.open && (s.disabled || s.read_only)), "{at}");
            // The value is what the fields show.
            if let (Some(value), false) = (s.value, s.editing) {
                let want = [value.start(), value.end()].map(|d| format!("{}/{}/{}", d.month(), d.day(), format!("{:04}", d.year()).trim_start_matches('0')));
                assert_eq!(drawn(&u).map(|t| t.replace("/000", "/").replace("/00", "/")), want, "{at}");
            }
            if s.open {
                assert!(u.focused().is_some(), "{at}: a modal dialog has the focus");
            }
        }
    }
}
