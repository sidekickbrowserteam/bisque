//! A date field with a calendar: cases ported from React Aria (`DatePicker.test.js`, `DatePickerBase.test.js` and the React
//! Aria Components' `DatePicker.test.js`) and the APG's date picker dialog, plus battle and stress tests.

use bisque_test::User;
use bisque_ui::core::Date;
use bisque_ui::{Button, DatePicker, Dialog, PointerType};
use egui::accesskit::{Action, HasPopup, Role};
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

fn d(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

const MONTH: &str = "month, Departure";
const DAY: &str = "day, Departure";
const YEAR: &str = "year, Departure";
const BUTTON: &str = "Calendar, Departure";

#[derive(Default)]
struct S {
    value: Option<Date>,
    placeholder: Option<Date>,
    min: Option<Date>,
    max: Option<Date>,
    taken: Option<Date>,
    read_only: bool,
    disabled: bool,
    keep_open: bool,
    no_button: bool,
    /// The app keeps its value, whatever is chosen.
    rejects: bool,
    changes: Vec<PointerType>,
    commits: Vec<Option<Date>>,
    settled: Option<Date>,
    error: Option<String>,
    /// The error in the frame it was committed.
    saved_with: Option<String>,
    editing: bool,
    open: bool,
    drawn: Vec<String>,
}

fn with(date: Date) -> S {
    S { value: Some(date), ..S::default() }
}

fn picker(ui: &mut egui::Ui, s: &mut S) {
    let mut value = s.value;
    let taken = s.taken;
    let today = d(2026, 12, 24);
    let mut picker = DatePicker::new("Departure", &mut value, today).min(s.min).max(s.max).read_only(s.read_only).disabled(s.disabled);
    picker = picker.placeholder(s.placeholder.unwrap_or(today)).keep_open(s.keep_open);
    picker = picker.field(|f| f.description("The day you leave")).calendar(|c| c.week_numbers(true));
    if taken.is_some() {
        picker = picker.unavailable(move |date| Some(date) == taken);
    }
    let drawn = &mut s.drawn;
    drawn.clear();
    let out = picker.show(
        ui,
        |ui, p| {
            ui.horizontal(|ui| {
                p.field.segments(
                    ui,
                    |ui, part| {
                        drawn.push(part.text.to_string());
                        ui.label(&*part.text);
                    },
                    |ui, between| drop(ui.label(between)),
                );
                if !s.no_button {
                    p.button(ui, |ui, _| ui.label("pick"));
                }
            });
        },
        |ui, cal| {
            cal.previous(ui, |ui, _| ui.label("<"));
            cal.next(ui, |ui, _| ui.label(">"));
            cal.month(ui, 0, |ui, h| drop(ui.label(&*h.text)), |ui, day| drop(ui.label(day.date.day().to_string())));
        },
    );
    s.changes.extend(out.changed);
    (s.settled, s.error, s.editing, s.open) = (out.settled, out.error, out.editing, out.open);
    if !s.rejects {
        s.value = value;
    }
    if out.committed {
        s.commits.push(value);
        s.saved_with.clone_from(&s.error);
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    picker(ui, s);
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(500.0, 500.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    User::new(h)
}

/// The day the calendar is on, as a screen reader gets it.
fn day(u: &User<'_, S>) -> Option<String> {
    u.query_all_by_role(Role::Grid).find_map(|n| n.accesskit_node().active_descendant()).and_then(|n| n.label())
}

fn full(date: Date) -> String {
    use bisque_ui::core::{English, Strings};
    English.full_date(date).into_owned()
}

fn grid_has_focus(u: &User<'_, S>) -> bool {
    u.focused_role() == Some(Role::Grid)
}

/// React Aria: "should open a calendar popover when clicking the button"; APG: the dialog and its button.
#[test]
fn react_aria_the_button_opens_the_calendar() {
    let mut u = user(with(d(2019, 2, 3)));
    let state = |u: &User<'_, S>| {
        let node = u.find(BUTTON);
        let n = node.accesskit_node();
        (n.data().has_popup(), n.data().is_expanded(), n.data().description().map(str::to_owned))
    };
    let said = Some("Selected date: Sunday, February 3, 2019".to_owned());
    assert_eq!(state(&u), (Some(HasPopup::Dialog), Some(false), said));
    let about = u.find(MONTH).accesskit_node().data().description().unwrap_or_default().to_owned();
    assert!(about.contains("The day you leave"), "the field is set up: {about}");
    assert!(u.query_by_role(Role::Dialog).is_none());
    u.click(BUTTON);
    u.frames(5);
    assert!(u.state().open && grid_has_focus(&u));
    let dialog = u.get_by_role(Role::Dialog);
    assert_eq!((dialog.accesskit_node().label().as_deref(), dialog.accesskit_node().data().is_modal()), (Some(BUTTON), true));
    assert_eq!(day(&u), Some(full(d(2019, 2, 3))), "on the date");
    assert!(u.exists("Week 6"), "the calendar is set up");
}

/// React Aria: "should open a calendar popover pressing Alt + ArrowDown on the keyboard". The focus goes back to the part.
#[test]
fn react_aria_alt_down_opens_it_from_every_part() {
    for name in [MONTH, DAY, YEAR, BUTTON] {
        for key in [Key::ArrowDown, Key::ArrowUp] {
            let mut u = user(with(d(2019, 2, 3)));
            u.tab_to(name);
            u.chord(Modifiers::ALT, key);
            u.frames(5);
            assert!(u.state().open && grid_has_focus(&u), "{name} {key:?}");
            u.key(Key::Escape);
            u.frames(5);
            assert_eq!((u.state().open, u.focused().as_deref()), (false, Some(name)), "{key:?}");
            assert_eq!((u.state().value, u.state().changes.len()), (Some(d(2019, 2, 3)), 0));
        }
    }
    let mut u = user(S::default());
    for name in ["Before", "After"] {
        u.tab_to(name);
        u.chord(Modifiers::ALT, Key::ArrowDown);
        assert!(!u.state().open, "{name} is not in it");
    }
    u.tab_to(BUTTON);
    u.key(Key::ArrowDown);
    assert_eq!((u.state().open, u.focused().as_deref()), (false, Some(BUTTON)), "without Alt it does nothing");
}

/// React Aria: "should emit onChange when selecting a date in the calendar"; "should support close on select".
#[test]
fn react_aria_choosing_a_day_closes_it() {
    let mut u = user(with(d(2019, 2, 3)));
    u.click(BUTTON);
    u.frames(5);
    u.key(Key::ArrowRight);
    u.key(Key::Enter);
    u.frames(5);
    let date = Some(d(2019, 2, 4));
    assert_eq!((u.state().open, u.state().value, u.state().settled), (false, date, date));
    assert_eq!((u.state().commits.as_slice(), u.state().changes.as_slice()), ([date].as_slice(), [PointerType::Keyboard].as_slice()));
    assert_eq!(u.state().drawn, ["2", "4", "2019"]);
    assert_eq!(u.focused().as_deref(), Some(BUTTON));
    let node = u.find(BUTTON);
    assert_eq!(node.accesskit_node().data().description(), Some("Selected date: Monday, February 4, 2019"));
    // The same day again: it closes, and nothing changed.
    u.click(BUTTON);
    u.frames(5);
    u.click(&full(d(2019, 2, 4)));
    u.frames(5);
    assert_eq!((u.state().open, u.state().commits.len()), (false, 1));
    u.click(BUTTON);
    u.frames(5);
    u.click(&full(d(2019, 2, 20)));
    u.frames(5);
    assert_eq!((u.state().value, u.state().changes.last()), (Some(d(2019, 2, 20)), Some(&PointerType::Mouse)));

    let mut u = user(S { keep_open: true, ..with(d(2019, 2, 3)) });
    u.click(BUTTON);
    u.frames(5);
    u.click(&full(d(2019, 2, 20)));
    u.frames(5);
    assert_eq!((u.state().open, u.state().value), (true, Some(d(2019, 2, 20))));
}

/// React Aria: "should focus placeholderValue in calendar", "should focus selected date over placeholderValue".
#[test]
fn react_aria_where_the_calendar_starts() {
    let placeholder = Some(d(2030, 5, 6));
    for (value, at) in [(None, d(2030, 5, 6)), (Some(d(2019, 2, 3)), d(2019, 2, 3))] {
        let mut u = user(S { value, placeholder, ..S::default() });
        u.tab_to(MONTH);
        if value.is_none() {
            u.key(Key::ArrowUp);
            assert_eq!(u.state().drawn[0], "5", "for the field too");
        }
        u.chord(Modifiers::ALT, Key::ArrowDown);
        u.frames(5);
        assert_eq!(day(&u), Some(full(at)));
        // Gone elsewhere and closed: it starts there again.
        u.key(Key::PageDown);
        u.key(Key::Escape);
        u.frames(5);
        u.click(BUTTON);
        u.frames(5);
        assert_eq!(day(&u), Some(full(at)));
    }
    let mut u = user(S::default());
    u.click(BUTTON);
    u.frames(5);
    assert_eq!(day(&u), Some(format!("Today, {}", full(d(2026, 12, 24)))));
}

/// A date that is typed, also half of one, and then the calendar.
#[test]
fn typing_and_choosing_go_together() {
    let mut u = user(S::default());
    u.tab_to(MONTH);
    u.type_text("4");
    u.chord(Modifiers::ALT, Key::ArrowDown);
    u.frames(5);
    u.click(&full(d(2026, 12, 9)));
    u.frames(5);
    assert_eq!((u.state().value, u.state().error.as_deref(), u.state().editing), (Some(d(2026, 12, 9)), None, false));
    assert_eq!(u.state().drawn, ["12", "9", "2026"]);
    assert_eq!(u.focused().as_deref(), Some(DAY), "where it was");
    u.type_text("7");
    assert_eq!(u.state().value, Some(d(2026, 12, 7)));
    u.chord(Modifiers::ALT, Key::ArrowDown);
    u.frames(5);
    assert_eq!(day(&u), Some(full(d(2026, 12, 7))));
}

/// React Aria: "minValue", "maxValue", "isDateUnavailable" for both of them.
#[test]
fn react_aria_the_limits_are_for_both() {
    let mut u = user(S { min: Some(d(2026, 12, 5)), max: Some(d(2026, 12, 20)), taken: Some(d(2026, 12, 9)), ..with(d(2026, 12, 7)) });
    u.click(BUTTON);
    u.frames(5);
    let disabled = |u: &User<'_, S>, date| {
        u.query_all_by(|n| n.role() == Role::GridCell && n.label().is_some_and(|l| l.contains(&full(date)))).all(|n| n.accesskit_node().data().is_disabled())
    };
    assert!(disabled(&u, d(2026, 12, 4)) && disabled(&u, d(2026, 12, 21)) && !disabled(&u, d(2026, 12, 8)));
    u.key(Key::ArrowRight);
    u.key(Key::ArrowRight);
    u.key(Key::Enter);
    u.frames(5);
    assert_eq!((u.state().open, u.state().value), (true, Some(d(2026, 12, 7))), "taken");
    u.key(Key::Escape);
    u.frames(5);
    for (typed, error) in [("9", "Selected date unavailable."), ("4", "Value must be 12/5/2026 or later."), ("21", "Value must be 12/20/2026 or earlier.")] {
        u.tab_to(DAY);
        u.type_text(typed);
        u.tab();
        assert_eq!(u.state().error.as_deref(), Some(error), "{typed}");
    }
    // What is chosen instead is right again.
    u.click(BUTTON);
    u.frames(5);
    u.click(&full(d(2026, 12, 8)));
    u.frames(5);
    assert_eq!((u.state().error.as_deref(), u.state().value), (None, Some(d(2026, 12, 8))));
    assert_eq!(u.state().saved_with, None, "nor in the frame it was chosen");
}

/// React Aria: "should disable button and date input when DatePicker is disabled"; read-only too.
#[test]
fn react_aria_disabled_and_read_only_do_not_open() {
    for (disabled, read_only) in [(true, false), (false, true)] {
        let mut u = user(S { disabled, read_only, ..with(d(2019, 2, 3)) });
        assert!(u.find(BUTTON).accesskit_node().data().is_disabled());
        u.click(BUTTON);
        if read_only {
            u.tab_to(MONTH);
            u.type_text("7");
            u.key(Key::ArrowUp);
            assert_eq!(u.state().value, Some(d(2019, 2, 3)));
            u.chord(Modifiers::ALT, Key::ArrowDown);
        } else {
            assert!([MONTH, DAY, YEAR].iter().all(|n| u.find(n).accesskit_node().data().is_disabled()));
        }
        u.frames(5);
        assert!(!u.state().open);
        // In the middle it closes.
        let mut u = user(with(d(2019, 2, 3)));
        u.click(BUTTON);
        u.frames(5);
        (u.state_mut().disabled, u.state_mut().read_only) = (disabled, read_only);
        u.frames(5);
        assert!(!u.state().open && u.query_by_role(Role::Dialog).is_none());
        (u.state_mut().disabled, u.state_mut().read_only) = (false, false);
        u.frames(5);
        assert!(!u.state().open, "and stays closed");
    }
}

/// The button closes it again, and so does a press beside it. Tab goes round.
#[test]
fn apg_it_is_a_modal_dialog() {
    let mut u = user(with(d(2019, 2, 3)));
    u.click(BUTTON);
    u.frames(5);
    let mut seen = Vec::new();
    for _ in 0..6 {
        u.tab();
        seen.push(u.focused().unwrap_or_default());
    }
    assert_eq!(seen[..3], seen[3..], "round");
    assert!(seen.iter().any(|n| n == "Previous month") && seen.iter().any(|n| n == "Next month"), "{seen:?}");
    u.click_at(egui::pos2(480.0, 480.0));
    u.frames(5);
    assert!(!u.state().open);
    assert_eq!(u.focused().as_deref(), Some(BUTTON));
    for open in [true, false, true, false] {
        u.key(if open { Key::Enter } else { Key::Escape });
        u.frames(5);
        assert_eq!(u.state().open, open);
    }
}

/// The popup belongs to the button: there is none without it.
#[test]
fn without_its_button_it_does_not_open() {
    let mut u = user(S { no_button: true, ..with(d(2019, 2, 3)) });
    u.tab_to(MONTH);
    u.chord(Modifiers::ALT, Key::ArrowDown);
    u.frames(5);
    assert!(!u.state().open && u.query_by_role(Role::Dialog).is_none());
    u.state_mut().no_button = false;
    u.frames(5);
    u.click(BUTTON);
    u.frames(5);
    assert!(u.state().open);
    u.state_mut().no_button = true;
    u.frames(5);
    assert!(!u.state().open && u.query_by_role(Role::Dialog).is_none());
}

#[test]
fn an_app_can_refuse_what_was_chosen() {
    let mut u = user(S { rejects: true, ..with(d(2019, 2, 3)) });
    u.click(BUTTON);
    u.frames(5);
    u.click(&full(d(2019, 2, 20)));
    u.frames(5);
    assert_eq!((u.state().open, u.state().drawn.join("/").as_str(), u.state().commits.len()), (false, "2/3/2019", 1));
}

#[test]
fn a_screen_reader_opens_it_and_chooses() {
    let mut u = user(with(d(2019, 2, 3)));
    u.at(BUTTON, Action::Expand);
    u.frames(5);
    assert!(u.state().open && grid_has_focus(&u));
    u.at(&full(d(2019, 2, 12)), Action::Click);
    u.frames(5);
    assert_eq!((u.state().open, u.state().value, u.state().changes.as_slice()), (false, Some(d(2019, 2, 12)), [PointerType::Virtual].as_slice()));
    u.tab_to(DAY);
    u.spoken();
    u.chord(Modifiers::ALT, Key::ArrowDown);
    u.frames(5);
    let said = u.spoken().join(" | ");
    assert!(said.contains(BUTTON) && said.contains(&full(d(2019, 2, 12))), "{said}");
}

/// Escape closes the calendar, and only the next one the dialog around it.
#[test]
fn a_picker_in_a_dialog() {
    let h = Harness::builder().with_size(egui::vec2(600.0, 600.0)).build_ui_state(
        |ui, (open, s): &mut (bool, S)| {
            let button = Button::new("Trip").show(ui, |ui, _| ui.label("Trip"));
            *open |= button.pressed.is_some();
            Dialog::new("trip", open).label("Trip").trigger(&button.response).show(ui.ctx(), |ui, _| picker(ui, s));
        },
        (false, with(d(2019, 2, 3))),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.click("Trip");
    u.frames(5);
    assert_eq!(u.focused().as_deref(), Some(MONTH));
    u.chord(Modifiers::ALT, Key::ArrowDown);
    u.frames(5);
    assert_eq!((u.state().1.open, u.focused_role()), (true, Some(Role::Grid)));
    u.key(Key::Escape);
    u.frames(5);
    assert_eq!((u.state().1.open, u.state().0, u.focused().as_deref()), (false, true, Some(MONTH)));
    u.key(Key::Escape);
    u.frames(5);
    assert_eq!((u.state().0, u.focused().as_deref()), (false, Some("Trip")));
}

/// Nothing on the page changes its place when it opens and closes.
#[test]
fn nothing_moves_when_it_opens() {
    let mut u = user(with(d(2019, 2, 3)));
    let places = |u: &User<'_, S>| [MONTH, DAY, YEAR, BUTTON, "After"].map(|n| u.rect(n));
    let start = places(&u);
    u.tab_to(MONTH);
    u.harness().event(Event::Key { key: Key::ArrowDown, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::ALT });
    for frame in 0..8 {
        u.frames(1);
        assert_eq!(u.rect(MONTH), start[0], "frame {frame}");
    }
    u.key(Key::Escape);
    u.frames(5);
    assert_eq!(places(&u), start);
    u.frames(60);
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

/// Keys, digits, clicks and an app that changes things: every frame is linted, only allowed days are chosen, and when it is closed the
/// focus is on something.
#[test]
fn a_storm_of_input_keeps_the_picker_sound() {
    let keys = [Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::PageDown, Key::Enter, Key::Escape, Key::Tab, Key::Backspace];
    for seed in 1..=12u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut u = user(S { taken: Some(d(2026, 12, 25)), keep_open: seed % 3 == 0, ..S::default() });
        for step in 0..120 {
            let at = format!("seed {seed} step {step}");
            let was_open = u.state().open;
            match r.next(10) {
                0..=3 => u.key(keys[r.next(keys.len())]),
                4 => u.chord(Modifiers::ALT, Key::ArrowDown),
                5 => u.type_text(&r.next(40).to_string()),
                6 if u.exists(BUTTON) => u.click(BUTTON),
                7 => {
                    let pos = egui::pos2(r.next(300) as f32, r.next(300) as f32);
                    u.click_at(pos);
                }
                8 => {
                    let s = u.state_mut();
                    (s.read_only, s.disabled) = (r.next(5) == 0, r.next(5) == 0);
                }
                _ => u.state_mut().value = [None, Some(d(2026, 12, 24)), Some(Date::MAX)][r.next(3)],
            }
            let before = u.state().commits.len();
            u.frames(4);
            u.settle();
            let s = u.state();
            assert_eq!(u.query_by_role(Role::Dialog).is_some(), s.open, "{at}");
            assert!(!(s.open && (s.disabled || s.read_only)), "{at}");
            if s.open {
                assert!(u.focused().is_some(), "{at}: a modal dialog has the focus");
            }
            if was_open && s.commits.len() > before {
                assert_ne!(s.commits.last(), Some(&s.taken), "{at}");
            }
        }
    }
}

/// Fifty closed ones cost little more than their fields.
#[test]
fn speed_fifty_pickers() {
    let mut h = Harness::builder().with_size(egui::vec2(400.0, 3000.0)).build_ui_state(
        |ui, dates: &mut Vec<Option<Date>>| {
            for (i, date) in dates.iter_mut().enumerate() {
                DatePicker::new(format!("Date {i}"), date, d(2026, 12, 24)).show(
                    ui,
                    |ui, p| {
                        p.field.segments(ui, |ui, part| drop(ui.label(&*part.text)), |ui, t| drop(ui.label(t)));
                        p.button(ui, |ui, _| ui.label("v"));
                    },
                    |_, _| unreachable!("closed"),
                );
            }
        },
        vec![Some(d(2026, 1, 2)); 50],
    );
    bisque_ui::install(&h.ctx);
    h.run_steps(5);
    let start = std::time::Instant::now();
    for _ in 0..30 {
        h.step();
    }
    let per = start.elapsed() / 30;
    eprintln!("50 date pickers: {per:?} per frame");
    assert!(per < std::time::Duration::from_millis(40), "{per:?} per frame");
}
