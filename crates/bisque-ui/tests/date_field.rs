//! A date typed part by part: cases ported from React Aria (`DateField.test.js`, `DatePicker.test.js` and the
//! React Aria Components' `DateField.test.js`), the APG's date spin buttons, plus battle, stress and model tests.

use bisque_test::User;
use bisque_ui::core::locale::Direction;
use bisque_ui::core::Date;
use bisque_ui::{Button, DateField, DatePart, DatePattern, Dialog, Locale, PointerType};
use egui::accesskit::{Action, ActionData, Invalid, Role};
use egui::{Event, Id, ImeEvent, Key, Modifiers, PointerButton, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

fn d(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).unwrap()
}

const MONTH: &str = "month, Birth date";
const DAY: &str = "day, Birth date";
const YEAR: &str = "year, Birth date";

struct S {
    value: Option<Date>,
    tag: &'static str,
    pattern: Option<&'static str>,
    min: Option<Date>,
    max: Option<Date>,
    taken: Option<Date>,
    description: &'static str,
    required: bool,
    invalid: bool,
    read_only: bool,
    disabled: bool,
    reset: bool,
    /// The app keeps its value, whatever is typed.
    rejects: bool,
    changes: Vec<(Option<Date>, PointerType)>,
    commits: Vec<Option<Date>>,
    editing: bool,
    settled: Option<Date>,
    error: Option<String>,
    first: Option<Id>,
    drawn: Vec<(DatePart, String, bool)>,
    between: Vec<String>,
    /// Enter, and shortcuts, that the field left for the app.
    left: Vec<Key>,
}

impl Default for S {
    fn default() -> Self {
        S {
            value: None,
            tag: "en-US",
            pattern: None,
            min: None,
            max: None,
            taken: None,
            description: "",
            required: false,
            invalid: false,
            read_only: false,
            disabled: false,
            reset: false,
            rejects: false,
            changes: Vec::new(),
            commits: Vec::new(),
            editing: false,
            settled: None,
            error: None,
            first: None,
            drawn: Vec::new(),
            between: Vec::new(),
            left: Vec::new(),
        }
    }
}

fn with(date: Date) -> S {
    S { value: Some(date), ..S::default() }
}

fn field(ui: &mut egui::Ui, s: &mut S) {
    let mut value = s.value;
    let taken = s.taken;
    let mut field = DateField::new("Birth date", &mut value, d(2026, 12, 24)).min(s.min).max(s.max).description(s.description);
    field = field.required(s.required).invalid(s.invalid).read_only(s.read_only).disabled(s.disabled).reset(s.reset);
    if taken.is_some() {
        field = field.unavailable(move |date| Some(date) == taken);
    }
    if let Some(pattern) = s.pattern {
        field = field.pattern(DatePattern::new(pattern).unwrap());
    }
    let (drawn, between) = (&mut s.drawn, &mut s.between);
    drawn.clear();
    between.clear();
    let out = field.show(ui, |ui, field| {
        field.segments(
            ui,
            |ui, part| {
                drawn.push((part.part, part.text.to_string(), part.focused));
                ui.label(&*part.text);
            },
            |ui, text| {
                between.push(text.to_owned());
                ui.label(text);
            },
        );
    });
    (s.editing, s.settled, s.error, s.first) = (out.editing, out.settled, out.error, Some(out.first));
    if let Some(how) = out.changed {
        s.changes.push((value, how));
    }
    if out.committed {
        s.commits.push(value);
    }
    if !s.rejects {
        s.value = value;
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    let locale = Locale::new(s.tag);
    bisque_ui::set_locale(ui.ctx(), if s.tag == "ar" { locale.direction(Direction::Rtl) } else { locale });
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    field(ui, s);
    ui.input(|i| {
        s.left.extend(i.events.iter().filter_map(|e| match e {
            Event::Key { key, pressed: true, .. } if *key != Key::Tab => Some(*key),
            _ => None,
        }));
    });
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn harness(s: S) -> Harness<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(500.0, 200.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    h
}

fn user(s: S) -> User<'static, S> {
    User::new(harness(s))
}

/// A field whose part of this name has the focus.
fn on(part: &str, s: S) -> User<'static, S> {
    let mut u = user(s);
    u.tab_to(part);
    u
}

fn text(u: &User<'_, S>) -> String {
    let s = u.state();
    let mut out = String::new();
    for (i, (_, text, _)) in s.drawn.iter().enumerate() {
        out += text;
        out += s.between.get(i).map_or("", String::as_str);
    }
    out
}

fn value(u: &User<'_, S>, part: &str) -> Option<String> {
    value_of(u, part)
}

fn value_of<T>(u: &User<'_, T>, part: &str) -> Option<String> {
    u.find(part).accesskit_node().data().value().map(str::to_owned)
}

fn description(u: &User<'_, S>, part: &str) -> String {
    u.find(part).accesskit_node().data().description().unwrap_or_default().to_owned()
}

fn invalid(u: &User<'_, S>, part: &str) -> bool {
    u.find(part).accesskit_node().data().invalid() == Some(Invalid::True)
}

fn press(key: Key) -> [Event; 2] {
    [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE })
}

// --- what it is -----------------------------------------------------------------------------

/// APG: three spin buttons in a group. React Aria: "should support labeling", "should support aria-describedby".
#[test]
fn apg_three_named_spin_buttons_in_a_group() {
    let u = user(S { description: "As in your passport", required: true, ..with(d(2019, 2, 3)) });
    let group = u.query_all_by_role(Role::Group).find(|n| n.accesskit_node().label().as_deref() == Some("Birth date"));
    let about = "Selected date: Sunday, February 3, 2019. As in your passport";
    assert_eq!(group.expect("a group").accesskit_node().data().description(), None, "said with the first part");
    for (name, shown, now, max) in [(MONTH, "2 – February", 2.0, 12.0), (DAY, "3", 3.0, 31.0), (YEAR, "2019", 2019.0, 9999.0)] {
        let node = u.find(name);
        let n = node.accesskit_node();
        let n = n.data();
        assert_eq!((n.role(), n.value(), n.numeric_value()), (Role::SpinButton, Some(shown), Some(now)));
        assert_eq!((n.min_numeric_value(), n.max_numeric_value(), n.numeric_value_step()), (Some(1.0), Some(max), Some(1.0)));
        assert!(n.is_required() && !n.is_disabled() && !n.is_read_only(), "{name}");
        for action in [Action::Focus, Action::Increment, Action::Decrement, Action::SetValue] {
            assert!(n.supports_action(action), "{name} {action:?}");
        }
    }
    assert_eq!((description(&u, MONTH), description(&u, DAY)), (about.to_owned(), String::new()), "said once");
}

/// React Aria: "should use placeholder", "should have aria-valuetext Empty".
#[test]
fn react_aria_an_empty_field_says_so() {
    let u = user(S::default());
    assert_eq!(text(&u), "mm/dd/yyyy");
    for name in [MONTH, DAY, YEAR] {
        let node = u.find(name);
        let n = node.accesskit_node();
        assert_eq!((n.data().value(), n.data().numeric_value()), (Some("Empty"), None));
    }
}

/// React Aria: "should support format options" by locale; the order also for Tab.
#[test]
fn react_aria_the_order_is_that_of_the_language() {
    for (tag, shown, first) in [("en-US", "2/3/2019", MONTH), ("en-GB", "03/02/2019", DAY), ("de", "03.02.2019", DAY), ("ko", "2019. 2. 3.", YEAR)] {
        let mut u = user(S { tag, ..with(d(2019, 2, 3)) });
        assert_eq!(text(&u), shown, "{tag}");
        u.tab();
        u.tab();
        assert_eq!(u.focused().as_deref(), Some(first), "{tag}");
    }
    let u = user(S { pattern: Some("y/MM/dd"), ..with(d(2019, 2, 3)) });
    assert_eq!(text(&u), "2019/02/03", "the app's own");
}

/// Arabic dates go from right to left, and so do the arrows; Hebrew ones don't.
#[test]
fn react_aria_right_to_left_by_the_pattern() {
    let mut u = on(DAY, S { tag: "ar", ..with(d(2019, 2, 3)) });
    let x = |u: &User<'_, S>| [DAY, MONTH, YEAR].map(|n| u.rect(n).center().x);
    let [day, month, year] = x(&u);
    assert!(day > month && month > year, "{day} {month} {year}");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some(MONTH));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some(DAY));
    let u = user(S { tag: "he", ..with(d(2019, 2, 3)) });
    let [day, month, year] = x(&u);
    assert!(day < month && month < year);
}

// --- keys -----------------------------------------------------------------------------------

/// React Aria: "should focus each segment in turn with Tab / the arrow keys", and the ends.
#[test]
fn react_aria_each_part_is_a_tab_stop_and_arrows_go_between() {
    let mut u = on("Before", with(d(2019, 2, 3)));
    for name in [MONTH, DAY, YEAR, "After"] {
        u.tab();
        assert_eq!(u.focused().as_deref(), Some(name));
    }
    for name in [YEAR, DAY, MONTH, "Before"] {
        u.shift_tab();
        assert_eq!(u.focused().as_deref(), Some(name));
    }
    u.tab();
    for (key, name) in [(Key::ArrowLeft, MONTH), (Key::ArrowRight, DAY), (Key::ArrowRight, YEAR), (Key::ArrowRight, YEAR), (Key::ArrowLeft, DAY)] {
        u.key(key);
        assert_eq!(u.focused().as_deref(), Some(name), "{key:?}");
    }
    assert!(u.state().changes.is_empty());
}

/// APG date spin buttons: Up, Down, Page Up, Page Down, Home, End.
#[test]
fn apg_the_keys_of_a_spin_button() {
    let keys = [(Key::ArrowUp, 3), (Key::PageUp, 5), (Key::ArrowDown, 4), (Key::PageDown, 2), (Key::End, 12), (Key::ArrowUp, 1), (Key::Home, 1)];
    let mut u = on(MONTH, with(d(2019, 2, 3)));
    for (key, month) in keys {
        u.key(key);
        assert_eq!((u.state().value, u.focused().as_deref()), (Some(d(2019, month, 3)), Some(MONTH)), "{key:?}");
    }
    assert!(u.state().left.is_empty(), "they are the field's");
    u.key(Key::Enter);
    u.chord(Modifiers::ALT, Key::ArrowDown);
    u.chord(Modifiers::CTRL, Key::ArrowUp);
    assert_eq!(u.state().left, [Key::Enter, Key::ArrowDown, Key::ArrowUp], "these are the app's");
    u.key(Key::Escape);
    assert_eq!(u.state().left.last(), Some(&Key::Escape), "for a dialog around it");
    assert_eq!((u.state().value, u.focused().as_deref()), (Some(d(2019, 1, 3)), Some(MONTH)));
}

/// React Aria: "should enter a date to modify placeholder".
#[test]
fn react_aria_a_date_is_typed_from_the_first_part_to_the_last() {
    let mut u = on(MONTH, S::default());
    u.type_slowly("4");
    assert_eq!((text(&u).as_str(), u.focused().as_deref()), ("4/dd/yyyy", Some(DAY)));
    u.type_slowly("5");
    assert_eq!((u.state().value, u.state().editing), (None, true));
    u.type_slowly("202");
    assert_eq!((u.state().value, u.state().settled, u.state().editing), (Some(d(202, 4, 5)), None, true));
    u.type_slowly("6");
    let date = Some(d(2026, 4, 5));
    assert_eq!((u.state().value, u.state().settled, u.state().editing), (date, date, false));
    assert_eq!(u.focused().as_deref(), Some(YEAR), "there is nothing after it");
    assert_eq!(u.state().commits, []);
    u.tab();
    assert_eq!((u.state().commits.as_slice(), u.state().error.as_deref()), ([date].as_slice(), None));
    u.shift_tab();
    u.tab();
    assert_eq!(u.state().commits.len(), 1, "only a new one");
}

/// All of it in one frame, with Tabs in between, as a slow frame has it.
#[test]
fn everything_in_one_frame_counts_in_order() {
    let mut u = on(MONTH, S::default());
    let typed = |t: &str| Event::Text(t.to_owned());
    let events = [vec![typed("1")], press(Key::Tab).to_vec(), vec![typed("2")], press(Key::Tab).to_vec(), vec![typed("2026")]];
    u.one_frame(events.into_iter().flatten());
    assert_eq!((u.state().value, u.focused().as_deref()), (Some(d(2026, 1, 2)), Some(YEAR)));
    // Two Tabs: past the year and out. What comes after them is not the field's.
    u.key(Key::ArrowLeft);
    u.one_frame(press(Key::Tab).into_iter().chain(press(Key::Tab)).chain([typed("7")]));
    assert_eq!((u.focused().as_deref(), u.state().value), (Some("After"), Some(d(2026, 1, 2))));
}

/// "1/2/2026" as it is written: the separator goes on.
#[test]
fn a_separator_goes_to_the_next_part() {
    let mut u = on(MONTH, S::default());
    u.type_slowly("1/2/2026");
    assert_eq!(u.state().value, Some(d(2026, 1, 2)));
    let mut u = on(DAY, S { tag: "de", ..S::default() });
    u.type_text("3.2.2026");
    assert_eq!(u.state().value, Some(d(2026, 2, 3)));
}

/// React Aria: "should support backspace", then to the part before.
#[test]
fn react_aria_backspace_takes_digits_and_goes_back() {
    let mut u = on(YEAR, with(d(2019, 2, 3)));
    for year in [201, 20, 2] {
        u.key(Key::Backspace);
        assert_eq!((u.state().value, u.state().settled), (Some(d(year, 2, 3)), Some(d(2019, 2, 3))));
    }
    u.key(Key::Backspace);
    assert_eq!((u.state().value, text(&u).as_str(), u.focused().as_deref()), (None, "2/3/yyyy", Some(YEAR)));
    u.key(Key::Backspace);
    assert_eq!(u.focused().as_deref(), Some(DAY));
    u.key(Key::Delete);
    assert_eq!(text(&u), "2/dd/yyyy");
    assert_eq!(u.state().settled, Some(d(2019, 2, 3)));
}

/// React Aria: "should constrain on blur". The app and a screen reader get the date that it became.
#[test]
fn react_aria_february_30_ends_with_the_focus() {
    let mut u = on(DAY, with(d(2026, 2, 27)));
    u.type_text("30");
    assert_eq!((text(&u).as_str(), u.state().value, u.state().editing), ("2/30/2026", Some(d(2026, 2, 27)), true));
    u.spoken();
    u.tab();
    assert_eq!((text(&u).as_str(), u.state().value), ("2/28/2026", Some(d(2026, 2, 28))));
    assert_eq!(u.state().commits, [Some(d(2026, 2, 28))]);
    let said = u.spoken();
    assert!(said.iter().any(|s| s == "Selected date: Saturday, February 28, 2026"), "{said:?}");
}

#[test]
fn a_held_arrow_goes_on_and_nothing_is_said_wrong() {
    let mut u = on(DAY, with(d(2026, 1, 1)));
    u.hold(Key::ArrowUp, 40);
    u.let_go(Key::ArrowUp);
    assert_eq!(u.state().value, Some(d(2026, 1, 11)), "41 steps, around 31");
    assert_eq!(u.focused().as_deref(), Some(DAY));
}

// --- wrong dates ----------------------------------------------------------------------------

/// React Aria: "minValue", "maxValue", "isDateUnavailable" with their messages; not while a year is typed.
#[test]
fn react_aria_dates_that_are_not_allowed() {
    let (min, max, taken) = (Some(d(2000, 1, 1)), Some(d(2030, 12, 31)), Some(d(2026, 5, 5)));
    for (year, error) in
        [("1999", "Value must be 1/1/2000 or later."), ("2031", "Value must be 12/31/2030 or earlier."), ("2026", "Selected date unavailable.")]
    {
        let mut u = on(YEAR, S { min, max, taken, ..with(d(2020, 5, 5)) });
        u.type_slowly(&year[..3]);
        assert_eq!((u.state().error.as_deref(), invalid(&u, YEAR)), (None, false), "{year}: not yet");
        u.type_slowly(&year[3..]);
        assert_eq!((u.state().error.as_deref(), u.state().settled.map(|d| d.year().to_string()).as_deref()), (Some(error), Some(year)));
        for part in [MONTH, DAY, YEAR] {
            assert!(invalid(&u, part) && description(&u, part).ends_with(error), "{part}");
        }
        assert_eq!(u.state().value.map(Date::year), Some(year.parse().unwrap()), "it is the value all the same");
    }
    for date in [min, max] {
        assert_eq!(user(S { min, max, value: date, ..S::default() }).state().error, None, "the ends are allowed");
    }
}

/// Some parts empty: not wrong while the focus is there.
#[test]
fn a_field_left_half_filled_is_invalid() {
    let mut u = on(MONTH, S::default());
    u.type_text("4");
    assert_eq!((u.state().error.as_deref(), u.state().editing), (None, true));
    u.tab_to("After");
    assert_eq!((u.state().error.as_deref(), invalid(&u, MONTH)), (Some("Enter the whole date."), true));
    assert!(u.state().commits.is_empty(), "it was nothing and is nothing");
    u.tab_to(DAY);
    assert!(u.state().error.is_some(), "until it is whole");
    u.type_text("52026");
    assert_eq!((u.state().error.as_deref(), u.state().value), (None, Some(d(2026, 4, 5))));
}

#[test]
fn the_app_can_say_that_it_is_invalid() {
    let u = user(S { invalid: true, description: "Too young", ..with(d(2020, 1, 1)) });
    assert!(invalid(&u, YEAR) && description(&u, YEAR).ends_with("Too young"));
    assert_eq!(u.state().error, None);
}

// --- the app's value ------------------------------------------------------------------------

/// React Aria: "should support controlled value", "should support form reset".
#[test]
fn react_aria_the_app_changes_the_value() {
    let mut u = on(MONTH, S::default());
    u.type_text("4");
    u.state_mut().value = Some(d(2020, 6, 7));
    u.settle();
    assert_eq!((text(&u).as_str(), u.state().editing), ("6/7/2020", false));
    u.tab_to("After");
    assert_eq!(u.state().commits, [], "the app knows its own value");
    u.tab_to(DAY);
    u.key(Key::ArrowUp);
    assert_eq!(u.state().value, Some(d(2020, 6, 8)), "the focus stays, on the day");
    u.state_mut().value = None;
    u.settle();
    assert_eq!(text(&u), "mm/dd/yyyy");
    // Half typed, the value is None before and after: only a reset says it.
    u.type_text("4");
    u.state_mut().reset = true;
    u.settle();
    u.state_mut().reset = false;
    u.settle();
    assert_eq!((text(&u).as_str(), u.state().editing), ("mm/dd/yyyy", false));
}

#[test]
fn an_app_can_refuse_a_date() {
    let mut u = on(MONTH, S { rejects: true, ..with(d(2020, 6, 7)) });
    u.key(Key::ArrowUp);
    u.settle();
    assert_eq!((text(&u).as_str(), u.state().changes.len()), ("6/7/2020", 1));
    u.tab_to("After");
    assert!(u.state().commits.is_empty(), "{:?}", u.state().commits);
}

/// React Aria: "does not change with isReadOnly", "isDisabled".
#[test]
fn react_aria_read_only_and_disabled() {
    let mut u = on(MONTH, S { read_only: true, ..with(d(2020, 6, 7)) });
    for key in [Key::ArrowUp, Key::PageDown, Key::End, Key::Backspace] {
        u.key(key);
    }
    u.type_text("5");
    u.one_frame([Event::Paste("2026-01-02".to_owned()), Event::Cut]);
    assert_eq!((u.state().value, u.state().changes.len(), u.focused().as_deref()), (Some(d(2020, 6, 7)), 0, Some(MONTH)));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some(DAY));
    let node = u.find(DAY);
    assert!(node.accesskit_node().data().is_read_only() && !node.accesskit_node().data().supports_action(Action::Increment));

    let mut u = on("Before", S { disabled: true, ..with(d(2020, 6, 7)) });
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"), "no stop");
    assert!(u.find(DAY).accesskit_node().data().is_disabled());
    u.click(DAY);
    assert_ne!(u.focused().as_deref(), Some(DAY));
}

// --- clipboard and input methods ------------------------------------------------------------

#[test]
fn a_whole_date_is_copied_cut_and_pasted() {
    let mut u = on(DAY, with(d(2020, 6, 7)));
    let copied = |u: &mut User<'_, S>, event| {
        u.harness().event(event);
        u.harness().step();
        let commands = u.output().platform_output.commands.clone();
        u.settle();
        commands.into_iter().find_map(|c| if let egui::OutputCommand::CopyText(t) = c { Some(t) } else { None })
    };
    assert_eq!(copied(&mut u, Event::Copy).as_deref(), Some("6/7/2020"));
    assert_eq!(copied(&mut u, Event::Cut).as_deref(), Some("6/7/2020"));
    assert_eq!((u.state().value, text(&u).as_str()), (None, "mm/dd/yyyy"));
    for (pasted, date) in [("6/7/2020", d(2020, 6, 7)), (" 2026-12-24\n", d(2026, 12, 24)), ("1.2.2025", d(2025, 1, 2))] {
        u.one_frame([Event::Paste(pasted.to_owned())]);
        assert_eq!(u.state().value, Some(date), "{pasted:?}");
    }
    u.one_frame([Event::Paste("no date".to_owned())]);
    assert_eq!(u.state().value, Some(d(2025, 1, 2)));
}

/// A keyboard on the screen, and digits of other scripts, come through an input method.
#[test]
fn an_input_method_can_type_it() {
    let mut u = on(MONTH, S::default());
    u.one_frame([Event::Ime(ImeEvent::Commit("4".to_owned()))]);
    u.one_frame([Event::Ime(ImeEvent::Commit("٥".to_owned()))]);
    u.one_frame([Event::Ime(ImeEvent::Commit("２０２６".to_owned()))]);
    assert_eq!(u.state().value, Some(d(2026, 4, 5)));
    // While it composes the keys are its own.
    let preedit = |t: &str| Event::Ime(ImeEvent::Preedit { text: t.to_owned(), active_range_chars: None });
    u.one_frame([preedit("ni")]);
    u.key(Key::ArrowUp);
    assert_eq!(u.state().value, Some(d(2026, 4, 5)));
}

// --- pointer --------------------------------------------------------------------------------

/// React Aria: "should focus the first empty segment / the last one when clicking beside them".
#[test]
fn react_aria_a_press_on_a_part_or_beside_it() {
    let mut u = user(S::default());
    u.click(DAY);
    assert_eq!(u.focused().as_deref(), Some(DAY));
    let between = |u: &User<'_, S>| egui::pos2((u.rect(DAY).right() + u.rect(YEAR).left()) / 2.0, u.rect(DAY).center().y);
    let pos = between(&u);
    u.click_at(pos);
    assert_eq!(u.focused().as_deref(), Some(MONTH), "all are empty: the first");
    let mut u = user(with(d(2020, 6, 7)));
    let pos = between(&u);
    u.click_at(pos);
    assert_eq!(u.focused().as_deref(), Some(DAY), "the one before");
    // It is let go on the same place, and the focus is still there.
    u.press_at(pos, PointerButton::Primary);
    u.release_at(pos, PointerButton::Primary);
    u.frames(5);
    assert_eq!(u.focused().as_deref(), Some(DAY));
    u.tap(YEAR);
    assert_eq!(u.focused().as_deref(), Some(YEAR));
    assert!(u.state().changes.is_empty());
}

/// Digits come and go, and nothing changes its place.
#[test]
fn nothing_moves_while_it_is_typed() {
    let mut u = on(MONTH, S::default());
    let places = |u: &User<'_, S>| -> Vec<Rect> { [MONTH, DAY, YEAR, "After"].map(|n| u.rect(n)).to_vec() };
    let start = places(&u);
    for c in "12302026".chars() {
        u.harness().event(Event::Text(c.to_string()));
        for frame in 0..4 {
            u.frames(1);
            assert_eq!(places(&u), start, "{c}, frame {frame}");
        }
    }
    let narrow = user(with(d(2, 1, 1)));
    assert_eq!(places(&narrow), start);
    for name in [MONTH, DAY, YEAR] {
        let size = narrow.rect(name).size();
        assert!(size.x >= 24.0 && size.y >= 24.0, "{name} {size:?}");
    }
}

#[test]
fn a_year_has_as_much_room_beside_it_as_a_day() {
    let mut u = user(with(d(2026, 12, 26)));
    let digit = u.harness().ctx.fonts_mut(|f| {
        let font = egui::FontId::proportional(egui::TextStyle::Body.resolve(&egui::Style::default()).size);
        ('0'..='9').map(|c| f.glyph_width(&font, c)).fold(0.0, f32::max)
    });
    let beside = |name: &str, digits: f32| u.rect(name).width() - digits * digit;
    let (day, year) = (beside(DAY, 2.0), beside(YEAR, 4.0));
    assert!((day - year).abs() <= 1.0, "{day} beside a day, {year} beside a year");
}

// --- assistive technologies -----------------------------------------------------------------

#[test]
fn a_screen_reader_can_change_every_part() {
    let mut u = user(with(d(2019, 2, 3)));
    u.at(MONTH, Action::Increment);
    assert_eq!((u.state().value, u.focused()), (Some(d(2019, 3, 3)), None), "without the focus");
    u.at(YEAR, Action::Decrement);
    u.at_with(DAY, Action::SetValue, Some(ActionData::NumericValue(20.0)));
    u.at_with(YEAR, Action::SetValue, Some(ActionData::Value("2026".into())));
    assert_eq!(u.state().value, Some(d(2026, 3, 20)));
    assert!(u.state().changes.iter().all(|c| c.1 == PointerType::Virtual));
    assert_eq!(u.state().commits.len(), 4, "nobody is in the field: each is final");
    u.at(DAY, Action::Focus);
    assert_eq!(u.focused().as_deref(), Some(DAY));
    u.at_with(DAY, Action::SetValue, Some(ActionData::NumericValue(1e9)));
    u.at_with(DAY, Action::SetValue, Some(ActionData::Value("x".into())));
    assert_eq!(u.state().value, Some(d(2026, 3, 31)));
}

#[test]
fn what_a_screen_reader_says() {
    let mut u = on("Before", with(d(2019, 2, 3)));
    u.spoken();
    u.tab();
    let said = u.spoken().join(" | ");
    assert!(said.contains("month, Birth date, spin button") && said.contains("2 – February"), "{said}");
    assert_eq!(said.matches("Selected date: Sunday, February 3, 2019").count(), 1, "{said}");
    u.key(Key::ArrowUp);
    assert_eq!((value(&u, MONTH).as_deref(), u.spoken().iter().any(|s| s.contains("3 – March"))), (Some("3 – March"), true));
}

// --- the look -------------------------------------------------------------------------------

/// React Aria Components: "should support hover / focus visible / disabled / readonly state"; and two digits for months and days.
#[test]
fn react_aria_the_look_follows_the_state() {
    #[derive(Default)]
    struct Look {
        read_only: bool,
        disabled: bool,
        zeros: bool,
        /// Text, focused, focus visible, hovered.
        parts: Vec<(String, bool, bool, bool)>,
        field: Vec<bool>,
    }
    let mut value = Some(d(2019, 2, 3));
    let scene = move |ui: &mut egui::Ui, s: &mut Look| {
        let field = DateField::new("Birth date", &mut value, d(2026, 12, 24)).read_only(s.read_only).disabled(s.disabled).leading_zeros(s.zeros);
        field.show(ui, |ui, f| {
            let st = f.state();
            s.field = vec![st.focused, st.focus_visible, st.disabled, st.read_only, st.invalid];
            s.parts.clear();
            f.segments(
                ui,
                |ui, p| {
                    assert_eq!((p.disabled, p.read_only, p.invalid), (st.disabled, st.read_only, st.invalid));
                    s.parts.push((p.text.to_string(), p.focused, p.focus_visible, p.hovered));
                    ui.label(&*p.text);
                },
                |ui, t| drop(ui.label(t)),
            );
        });
    };
    let h = Harness::builder().with_size(egui::vec2(300.0, 100.0)).build_ui_state(scene, Look::default());
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    let part = |t: &str, focused, visible, hovered| (t.to_owned(), focused, visible, hovered);
    u.click(DAY);
    assert_eq!(u.state().parts, [part("2", false, false, false), part("3", true, false, true), part("2019", false, false, false)]);
    assert_eq!(u.state().field, [true, false, false, false, false]);
    u.pointer_gone();
    u.tab();
    assert_eq!(u.state().parts, [part("2", false, false, false), part("3", false, false, false), part("2019", true, true, false)]);
    assert_eq!(u.state().field, [true, true, false, false, false]);
    u.state_mut().zeros = true;
    u.state_mut().read_only = true;
    u.settle();
    assert_eq!((u.state().parts[0].0.as_str(), u.state().parts[1].0.as_str()), ("02", "03"));
    assert_eq!(u.state().field, [true, true, false, true, false]);
    u.state_mut().disabled = true;
    u.frames(1);
    assert!(!u.state().field[0], "in the same frame");
    u.hover(DAY);
    assert_eq!(u.state().field, [false, false, true, true, false]);
    assert!(u.state().parts.iter().all(|p| !p.1 && !p.2 && !p.3), "{:?}", u.state().parts);
}

// --- in other things ------------------------------------------------------------------------

#[derive(Default)]
struct Form {
    open: bool,
    from: Option<Date>,
    to: Option<Date>,
    first: Option<Id>,
}

/// It takes the first focus, Tab goes round, and Escape closes the dialog. Two fields side by side stay apart.
#[test]
fn two_fields_in_a_dialog() {
    let h = Harness::builder().with_size(egui::vec2(500.0, 300.0)).build_ui_state(
        |ui, s: &mut Form| {
            let button = Button::new("Dates").show(ui, |ui, _| ui.label("Dates"));
            s.open |= button.pressed.is_some();
            let mut dialog = Dialog::new("dates", &mut s.open).label("Dates").trigger(&button.response);
            if let Some(first) = s.first {
                dialog = dialog.initial_focus(first);
            }
            dialog.show(ui.ctx(), |ui, _| {
                for (label, value) in [("From", &mut s.from), ("To", &mut s.to)] {
                    let out = DateField::new(label, value, d(2026, 12, 24)).show(ui, |ui, f| {
                        f.segments(ui, |ui, p| drop(ui.label(&*p.text)), |ui, t| drop(ui.label(t)));
                    });
                    s.first.get_or_insert(out.first);
                }
            });
        },
        Form::default(),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.click("Dates");
    u.frames(5);
    u.key(Key::Escape);
    u.frames(5);
    u.click("Dates");
    u.frames(5);
    assert_eq!(u.focused().as_deref(), Some("month, From"));
    u.type_text("01212026");
    u.tab();
    u.type_text("01312026");
    assert_eq!((u.state().from, u.state().to), (Some(d(2026, 1, 21)), Some(d(2026, 1, 31))));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("month, From"), "round");
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("year, To"));
    u.key(Key::Escape);
    u.frames(5);
    assert!(!u.state().open);
    assert_eq!(u.focused().as_deref(), Some("Dates"));
}

// --- battle ---------------------------------------------------------------------------------

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Keys, digits, clicks, screen-reader actions, the clipboard, and an app that changes everything: every frame is linted by the
/// driver, what is shown and what is told agree, and a date that was left is whole.
#[test]
fn a_storm_of_input_keeps_the_field_sound() {
    let keys = [Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::PageUp, Key::PageDown, Key::Home, Key::End, Key::Backspace, Key::Tab];
    let tags = ["en-US", "de", "ko", "ar", "hu", "ja"];
    for seed in 1..=12u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut u = user(S { tag: tags[seed as usize % 6], ..S::default() });
        for step in 0..150 {
            let at = format!("seed {seed} step {step}");
            match r.next(12) {
                0..=2 => u.key(keys[r.next(keys.len())]),
                3..=5 => u.type_text(&r.next(100).to_string()),
                6 => u.click([MONTH, DAY, YEAR, "After"][r.next(4)]),
                7 => {
                    let pos = egui::pos2(r.next(300) as f32, r.next(80) as f32);
                    u.click_at(pos);
                }
                8 => {
                    let part = [MONTH, DAY, YEAR][r.next(3)];
                    if !u.state().disabled {
                        u.at(part, [Action::Focus, Action::Increment, Action::Decrement][r.next(3)]);
                    }
                }
                9 => u.one_frame([[Event::Cut, Event::Copy, Event::Paste("2024-02-29".to_owned())][r.next(3)].clone()]),
                10 => {
                    let s = u.state_mut();
                    (s.read_only, s.disabled) = (r.next(4) == 0, r.next(6) == 0);
                    s.max = (r.next(2) == 0).then(|| d(2025, 1, 1));
                    u.settle();
                }
                _ => {
                    u.state_mut().value = [None, Some(Date::MIN), Some(Date::MAX), Some(d(2024, 2, 29))][r.next(4)];
                    u.settle();
                }
            }
            let s = u.state();
            assert_eq!(s.drawn.len(), 3, "{at}");
            assert!(s.drawn.iter().filter(|p| p.2).count() <= 1, "{at}");
            let inside = [MONTH, DAY, YEAR].contains(&u.focused().as_deref().unwrap_or_default());
            assert_eq!(s.drawn.iter().any(|p| p.2), inside, "{at}");
            if !inside {
                let empty = s.drawn.iter().filter(|p| p.1.parse::<u16>().is_err()).count();
                assert_eq!(s.value.is_some(), empty == 0, "{at}: {:?} {:?}", s.value, s.drawn);
                assert_eq!(s.settled, s.value, "{at}");
            }
            if let (Some(date), false) = (s.value, s.editing) {
                for (part, text, _) in &s.drawn {
                    assert_eq!(text.parse::<u16>().ok(), Some(part.of(date)), "{at}");
                }
            }
        }
    }
}

/// React Aria: "does not try to shift focus when the entire datepicker is unmounted while focused".
#[test]
fn react_aria_a_field_can_go_while_it_has_the_focus() {
    let h = Harness::builder().with_size(egui::vec2(300.0, 100.0)).build_ui_state(
        |ui, s: &mut (bool, Option<Date>)| {
            Button::new("Before").show(ui, |ui, _| ui.label("Before"));
            if s.0 {
                DateField::new("Birth date", &mut s.1, d(2026, 12, 24)).show(ui, |ui, f| {
                    f.segments(ui, |ui, p| drop(ui.label(&*p.text)), |ui, t| drop(ui.label(t)));
                });
            }
        },
        (true, None),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab_to(DAY);
    u.type_text("7");
    u.state_mut().0 = false;
    u.settle();
    assert_eq!((u.focused(), u.state().1), (None, None));
    u.state_mut().0 = true;
    u.settle();
    assert_eq!(value_of(&u, DAY).as_deref(), Some("Empty"), "it starts anew");
    u.tab_to(MONTH);
    u.type_text("4");
    assert_eq!(u.focused().as_deref(), Some(DAY));
}

#[test]
fn it_rests_when_nothing_happens() {
    let mut u = on(MONTH, S::default());
    u.type_text("4");
    for name in [DAY, "After"] {
        u.tab_to(name);
        u.frames(60);
        let out = u.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        assert!(out > std::time::Duration::from_millis(500), "{name}: it asks for a frame in {out:?}");
    }
}

/// Two hundred fields, a screen reader listening.
#[test]
fn speed_two_hundred_fields() {
    let mut h = Harness::builder().with_size(egui::vec2(400.0, 7000.0)).build_ui_state(
        |ui, dates: &mut Vec<Option<Date>>| {
            for (i, date) in dates.iter_mut().enumerate() {
                DateField::new(format!("Date {i}"), date, d(2026, 12, 24)).show(ui, |ui, f| {
                    f.segments(ui, |ui, p| drop(ui.label(&*p.text)), |ui, t| drop(ui.label(t)));
                });
            }
        },
        vec![Some(d(2026, 1, 2)); 200],
    );
    bisque_ui::install(&h.ctx);
    h.key_press(Key::Tab);
    h.run_steps(5);
    let start = std::time::Instant::now();
    for _ in 0..30 {
        h.key_press(Key::ArrowUp);
        h.step();
    }
    let per = start.elapsed() / 30;
    eprintln!("200 date fields: {per:?} per frame");
    assert!(per < std::time::Duration::from_millis(60), "{per:?} per frame");
}
