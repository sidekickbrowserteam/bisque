//! TextField: ported cases of Base UI `PasswordField`, Radix `PasswordToggleField`, React Aria `TextField`
//! and `SearchField` (docs/changes/0113), plus battle tests.

use bisque_test::User;
use bisque_ui::{Button, Dialog, TextField, TextFieldOutput};
use egui::accesskit::{Action, ActionData, Invalid, Role, Toggled};
use egui::{Event, Key, Modifiers, PointerButton, Vec2};
use egui_kittest::kittest::NodeT;
use egui_kittest::Harness;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Kind {
    #[default]
    Text,
    Lines,
    Search,
    Password,
}

#[derive(Default)]
struct S {
    kind: Kind,
    text: String,
    revealed: bool,
    disabled: bool,
    read_only: bool,
    required: bool,
    invalid: bool,
    about: &'static str,
    max: Option<usize>,
    /// The button is drawn before the input.
    first: bool,
    /// In a dialog that Escape closes.
    dialog: bool,
    no_input: bool,
    changes: usize,
    submitted: Vec<String>,
}

fn field(ui: &mut egui::Ui, s: &mut S) -> TextFieldOutput {
    let mut f = TextField::new("Field", &mut s.text).placeholder("Type here").description(s.about);
    f = f.disabled(s.disabled).read_only(s.read_only).required(s.required).invalid(s.invalid);
    if let Some(max) = s.max {
        f = f.max_length(max);
    }
    let f = match s.kind {
        Kind::Text => f,
        Kind::Lines => f.lines(3),
        Kind::Search => f.search(),
        Kind::Password => f.password(&mut s.revealed),
    };
    let (kind, first, no_input) = (s.kind, s.first, s.no_input);
    let button = move |ui: &mut egui::Ui, p: &mut bisque_ui::TextFieldParts<'_>| match kind {
        Kind::Password => drop(p.reveal(ui, |ui, _| ui.label("eye"))),
        Kind::Search => drop(p.clear(ui, |ui, _| ui.label("x"))),
        _ => assert!(p.reveal(ui, |ui, _| ui.label("eye")).is_none(), "only a password has one"),
    };
    ui.horizontal(|ui| {
        f.show(ui, |ui, p| {
            if first {
                button(ui, p);
            }
            if !no_input {
                p.input(ui, 120.0);
            }
            if !first {
                button(ui, p);
            }
        })
    })
    .inner
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let out = if s.dialog {
        let mut open = true;
        let ctx = ui.ctx().clone();
        let shown = Dialog::new("dialog", &mut open).label("Dialog").show(&ctx, |ui, _| field(ui, s));
        s.dialog = open;
        shown.inner
    } else {
        Some(field(ui, s))
    };
    if let Some(out) = out {
        s.changes += usize::from(out.changed);
        if out.submitted {
            s.submitted.push(s.text.clone());
        }
    }
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

type U = User<'static, S>;

fn user(s: S) -> U {
    let h = Harness::builder().with_size(egui::vec2(400.0, 300.0)).with_step_dt(0.02).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn of(kind: Kind, text: &str) -> S {
    S { kind, text: text.to_owned(), ..S::default() }
}

/// What a screen reader reads as its text.
fn heard(u: &U) -> String {
    u.find("Field").accesskit_node().data().value().unwrap_or_default().to_owned()
}

fn role(u: &U) -> Role {
    u.find("Field").accesskit_node().role()
}

fn selected(u: &mut U) -> Option<(usize, usize)> {
    let id = u.harness().ctx.memory(|m| m.focused())?;
    let range = egui::TextEdit::load_state(&u.harness().ctx, id)?.cursor.char_range()?;
    Some((range.primary.index.0.min(range.secondary.index.0), range.primary.index.0.max(range.secondary.index.0)))
}

// --- All kinds ----------------------------------------------------------------------------------

/// React Aria `useTextField`: type, `isDisabled`, `isRequired`, `isReadOnly`, `validationState`.
#[test]
fn react_aria_it_says_what_it_is() {
    for (kind, is) in
        [(Kind::Text, Role::TextInput), (Kind::Lines, Role::MultilineTextInput), (Kind::Search, Role::SearchInput), (Kind::Password, Role::PasswordInput)]
    {
        let mut u = user(of(kind, ""));
        assert_eq!(role(&u), is);
        let node = u.find("Field").accesskit_node();
        let data = node.data();
        assert_eq!((data.placeholder(), data.is_required(), data.invalid(), data.is_read_only()), (Some("Type here"), false, None, false));
        let s = u.state_mut();
        (s.required, s.invalid, s.about) = (true, true, "Too short");
        u.settle();
        let node = u.find("Field").accesskit_node();
        let data = node.data();
        assert_eq!((data.is_required(), data.invalid(), data.description()), (true, Some(Invalid::True), Some("Too short")));
    }
}

#[test]
fn typing_changes_the_text_and_says_so() {
    let mut u = user(S::default());
    u.tab_to("Field");
    u.type_slowly("abc");
    assert_eq!((u.state().text.as_str(), u.state().changes), ("abc", 3));
    u.chord(Modifiers::COMMAND, Key::A);
    u.key(Key::Backspace);
    assert_eq!((u.state().text.as_str(), u.state().changes), ("", 4));
    u.key(Key::Backspace);
    assert_eq!(u.state().changes, 4, "there was nothing to take away");
}

/// As browsers do: typing replaces what was there. The pointer puts the caret where it is.
#[test]
fn tab_selects_a_line_and_the_pointer_does_not() {
    let mut u = user(of(Kind::Text, "abc"));
    u.tab_to("Field");
    assert_eq!(selected(&mut u), Some((0, 3)));
    u.type_text("x");
    assert_eq!(u.state().text, "x");
    let mut u = user(of(Kind::Text, "abc"));
    let end = u.rect("Field").right_center() - Vec2::new(3.0, 0.0);
    u.click_at(end);
    assert_eq!(selected(&mut u), Some((3, 3)));
    // Several lines are not: a key would take them all away.
    let mut u = user(of(Kind::Lines, "abc"));
    u.tab_to("Field");
    assert!(selected(&mut u).is_none_or(|(a, b)| a == b));
    // A screen reader that brings the focus doesn't select either.
    let mut u = user(of(Kind::Text, "abc"));
    u.at("Field", Action::Focus);
    assert_eq!(u.focused().as_deref(), Some("Field"));
    assert!(selected(&mut u).is_none_or(|(a, b)| a == b));
}

#[test]
fn enter_submits_a_line_and_the_focus_stays() {
    for kind in [Kind::Text, Kind::Search, Kind::Password] {
        let mut u = user(of(kind, ""));
        u.tab_to("Field");
        u.type_text("abc");
        u.hold(Key::Enter, 5);
        u.let_go(Key::Enter);
        assert_eq!((u.state().submitted.clone(), u.focused().as_deref()), (vec!["abc".to_owned()], Some("Field")), "{kind:?}: once, also when it is held");
        u.chord(Modifiers::COMMAND, Key::Enter);
        assert_eq!(u.state().submitted.len(), 1, "{kind:?}: that is the app's");
    }
    let mut u = user(of(Kind::Lines, ""));
    u.tab_to("Field");
    u.type_text("a");
    u.key(Key::Enter);
    u.type_text("b");
    assert_eq!((u.state().text.as_str(), u.state().submitted.len()), ("a\nb", 0));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"), "Tab leaves it");
}

/// Enter that ends an input method's composition is not for the form.
#[test]
fn enter_in_a_composition_does_not_submit() {
    let mut u = user(S::default());
    u.tab_to("Field");
    u.one_frame([Event::Ime(egui::ImeEvent::Preedit { text: "ni".into(), active_range_chars: None })]);
    u.key(Key::Enter);
    u.one_frame([Event::Ime(egui::ImeEvent::Commit("é".into()))]);
    u.settle();
    assert!(u.state().submitted.is_empty());
    assert_eq!(u.state().text, "é");
    u.key(Key::Enter);
    assert_eq!(u.state().submitted, ["é"]);
}

/// React Aria: "should support read-only state"; the text can still be read and selected.
#[test]
fn react_aria_read_only_and_disabled() {
    for kind in [Kind::Text, Kind::Lines, Kind::Search, Kind::Password] {
        let mut u = user(S { read_only: true, ..of(kind, "abc") });
        assert!(u.find("Field").accesskit_node().data().is_read_only());
        u.tab_to("Field");
        u.type_text("x");
        u.key(Key::Backspace);
        u.key(Key::Escape);
        u.at_with("Field", Action::SetValue, Some(ActionData::Value("y".into())));
        assert_eq!((u.state().text.as_str(), u.state().changes, u.focused().as_deref()), ("abc", 0, Some("Field")), "{kind:?}");
        let mut u = user(S { disabled: true, ..of(kind, "abc") });
        assert!(u.find("Field").accesskit_node().is_disabled());
        u.tab_to("Before");
        u.tab();
        assert_eq!(u.focused().as_deref(), Some("After"), "{kind:?}");
        u.click_at(u.rect("Field").center());
        u.type_text("x");
        assert_eq!(u.state().text, "abc", "{kind:?}");
    }
}

#[test]
fn no_more_than_its_length_is_typed() {
    for kind in [Kind::Text, Kind::Lines] {
        let mut u = user(S { max: Some(4), ..of(kind, "") });
        u.tab_to("Field");
        u.type_slowly("héllo");
        assert_eq!(u.state().text, "héll", "{kind:?}: characters, not bytes");
        u.harness().event(Event::Paste("xyz".into()));
        u.settle();
        assert_eq!(u.state().text, "héll", "{kind:?}");
        // What the app put there stays as it is.
        u.state_mut().text = "longer".into();
        u.settle();
        assert_eq!((u.state().text.as_str(), u.state().changes), ("longer", 4), "{kind:?}");
    }
}

#[test]
fn a_screen_reader_sets_the_text() {
    let mut u = user(of(Kind::Text, "abc"));
    u.at_with("Field", Action::SetValue, Some(ActionData::Value("dictated".into())));
    assert_eq!((u.state().text.as_str(), u.state().changes), ("dictated", 1));
}

/// Escape is not used: it closes the dialog around it, once the search is empty.
#[test]
fn escape_is_for_what_is_around_it() {
    for kind in [Kind::Text, Kind::Lines, Kind::Password] {
        let mut u = user(S { dialog: true, ..of(kind, "abc") });
        u.tab_to("Field");
        u.key(Key::Escape);
        assert_eq!((u.state().dialog, u.state().text.as_str()), (false, "abc"), "{kind:?}");
        let mut u = user(of(kind, "abc"));
        u.tab_to("Field");
        u.key(Key::Escape);
        assert_eq!(u.focused().as_deref(), Some("Field"), "{kind:?}: a browser keeps the focus too");
    }
}

// --- Search -------------------------------------------------------------------------------------

/// `useSearchField`: "pressing the Escape key sets the state value to ''", "preventDefault and
/// stopPropagation are not called for Escape" (without a text).
#[test]
fn react_aria_escape_empties_a_search() {
    let mut u = user(S { dialog: true, ..of(Kind::Search, "abc") });
    u.tab_to("Field");
    u.key(Key::Escape);
    assert_eq!((u.state().text.as_str(), u.state().changes, u.state().dialog), ("", 1, true));
    assert_eq!(u.focused().as_deref(), Some("Field"));
    u.type_text("x");
    assert_eq!(u.state().text, "x");
    u.key(Key::Escape);
    u.key(Key::Escape);
    assert!(!u.state().dialog, "it had nothing to empty");
}

/// `useSearchField`: "with a localized aria-label", "clear button should not be tabbable", "sets the state to ''".
#[test]
fn react_aria_the_clear_button() {
    let mut u = user(of(Kind::Search, "abc"));
    u.tab_to("Field");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"), "no Tab stop");
    u.click("Clear");
    assert_eq!((u.state().text.as_str(), u.state().changes, u.focused().as_deref()), ("", 1, Some("Field")));
    assert!(u.find("Clear").accesskit_node().is_disabled(), "nothing to empty");
    u.type_text("de");
    assert_eq!(u.state().text, "de");
    u.at("Clear", Action::Click);
    assert_eq!((u.state().text.as_str(), u.focused().as_deref()), ("", Some("Field")));
    let mut u = user(S { read_only: true, ..of(Kind::Search, "abc") });
    u.click("Clear");
    assert_eq!(u.state().text, "abc");
}

// --- Password -----------------------------------------------------------------------------------

/// Base UI: "is hidden by default", "toggles the password visibility when clicked", "reflects the
/// visibility through aria-pressed"; Radix: "should retain its value when toggled".
#[test]
fn base_ui_the_button_shows_and_hides_the_password() {
    for first in [false, true] {
        let mut u = user(S { first, ..of(Kind::Password, "secret") });
        assert_eq!((role(&u), heard(&u)), (Role::PasswordInput, "••••••".to_owned()));
        let pressed = |u: &U| u.find("Show password").accesskit_node().toggled();
        assert_eq!(pressed(&u), Some(Toggled::False));
        u.click("Show password");
        assert_eq!((role(&u), heard(&u), pressed(&u)), (Role::TextInput, "secret".to_owned(), Some(Toggled::True)));
        assert!(u.state().revealed);
        u.at("Show password", Action::Click);
        assert_eq!((role(&u), pressed(&u), u.state().text.as_str()), (Role::PasswordInput, Some(Toggled::False), "secret"));
        assert_eq!(u.state().changes, 0);
        // It says which field it is for.
        let field = u.find("Field").accesskit_node().locate().0;
        assert!(u.find("Show password").accesskit_node().data().controls().contains(&field));
    }
}

/// Without the input nothing points at it: AccessKit would panic.
#[test]
fn a_button_without_its_input_points_at_nothing() {
    let u = user(S { no_input: true, ..of(Kind::Password, "secret") });
    assert!(u.find("Show password").accesskit_node().data().controls().is_empty());
}

/// Base UI: "keeps focus and the selection on the input when toggled with a pointer", "moves focus to
/// the toggle when it is pressed while the input is not focused"; Radix: "should restore the input's selection".
#[test]
fn base_ui_the_pointer_leaves_the_focus_and_the_caret_in_the_input() {
    for first in [false, true] {
        let mut u = user(S { first, ..of(Kind::Password, "secret") });
        u.tab_to("Field");
        u.key(Key::Home);
        u.key(Key::ArrowRight);
        u.chord(Modifiers::SHIFT, Key::ArrowRight);
        assert_eq!(selected(&mut u), Some((1, 2)));
        let at = u.rect("Show password").center();
        u.press_at(at, PointerButton::Primary);
        assert_eq!(u.focused().as_deref(), Some("Field"), "also while it is held");
        u.frames(20);
        u.release_at(at, PointerButton::Primary);
        assert!(u.state().revealed);
        assert_eq!((u.focused().as_deref(), selected(&mut u)), (Some("Field"), Some((1, 2))));
        u.type_text("E");
        assert_eq!(u.state().text, "sEcret");
        u.tap("Show password");
        assert_eq!((u.state().revealed, u.focused().as_deref()), (false, Some("Field")), "a finger as well");
        // It ends with that: the next press elsewhere is as always.
        u.click("After");
        assert_eq!(u.focused().as_deref(), Some("After"));
        u.click("Show password");
        assert_eq!((u.state().revealed, u.focused().as_deref()), (true, Some("Show password")));
    }
}

/// Base UI: "keeps focus on the toggle when activated with the keyboard".
#[test]
fn base_ui_the_keyboard_stays_on_the_button() {
    let mut u = user(of(Kind::Password, "secret"));
    u.tab_to("Show password");
    for (key, revealed) in [(Key::Space, true), (Key::Enter, false)] {
        u.key(key);
        assert_eq!((u.state().revealed, u.focused().as_deref()), (revealed, Some("Show password")));
    }
    assert!(u.state().submitted.is_empty(), "it is not a submit button");
}

/// Base UI: "hides a revealed password when the form submits"; Radix: "should reset visibility to hidden after submission".
#[test]
fn base_ui_submitting_hides_it() {
    let mut u = user(S { revealed: true, ..of(Kind::Password, "secret") });
    u.tab_to("Field");
    u.key(Key::Enter);
    assert_eq!((u.state().submitted.clone(), u.state().revealed, role(&u)), (vec!["secret".to_owned()], false, Role::PasswordInput));
}

/// Base UI: "disables the input and the toggle". One that can only be read can still be shown.
#[test]
fn base_ui_disabled_and_read_only_passwords() {
    let mut u = user(S { disabled: true, ..of(Kind::Password, "secret") });
    assert!(u.find("Show password").accesskit_node().is_disabled());
    u.click("Show password");
    assert!(!u.state().revealed);
    let mut u = user(S { read_only: true, ..of(Kind::Password, "secret") });
    u.click("Show password");
    assert!(u.state().revealed);
}

/// What is hidden reaches neither the clipboard nor a screen reader.
#[test]
fn a_hidden_password_is_not_given_away() {
    let mut u = user(of(Kind::Password, "secret"));
    u.tab_to("Field");
    for event in [Event::Copy, Event::Cut] {
        u.chord(Modifiers::COMMAND, Key::A);
        u.harness().event(event);
        u.harness().step();
        let copied = u.harness().output().platform_output.commands.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(t) if !t.is_empty()));
        assert!(!copied);
    }
    u.state_mut().text = "secret".into();
    u.settle();
    let said = u.spoken().join("\n");
    assert!(!said.contains("secret"), "{said}");
    assert!(!format!("{:?}", u.find("Field").accesskit_node().data()).contains("secret"));
}

// --- At random ----------------------------------------------------------------------------------

#[test]
fn a_storm_of_input_keeps_its_promises() {
    let mut rng = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = move |n: usize| {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng % n as u64) as usize
    };
    for kind in [Kind::Text, Kind::Lines, Kind::Search, Kind::Password] {
        let mut u = user(S { max: Some(12), ..of(kind, "") });
        for step in 0..250 {
            let keys = [Key::Tab, Key::Enter, Key::Escape, Key::Backspace, Key::ArrowLeft, Key::Home, Key::Space];
            let (rect, button) = (u.rect("Field").center(), ["Show password", "Clear"].into_iter().find(|n| u.exists(n)));
            let to = if next(3) == 0 { button.map_or(rect, |b| u.rect(b).center()) } else { rect };
            match next(9) {
                0 => u.click_at(to),
                1 => u.press_at(to, PointerButton::Primary),
                2 => u.release_at(to, PointerButton::Primary),
                3 => u.tap_at(to),
                4 | 5 => u.type_text(["a", "é ", "long text"][next(3)]),
                6 => u.state_mut().disabled ^= next(4) == 0,
                _ => u.key(keys[next(keys.len())]),
            }
            u.settle();
            let s = u.state();
            assert!(s.text.chars().count() <= 12, "{kind:?}, step {step}");
            if s.disabled {
                assert!(u.focused().is_none_or(|f| f == "Before" || f == "After"), "{kind:?}, step {step}: {:?}", u.focused());
            }
            if kind == Kind::Password && !u.state().revealed && !u.state().text.is_empty() {
                assert!(heard(&u).chars().all(|c| c == '•'), "step {step}");
            }
        }
    }
}
