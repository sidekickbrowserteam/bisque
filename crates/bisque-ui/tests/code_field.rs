//! CodeField: ported cases of Base UI `OTPField`, Radix `OneTimePasswordField` and Zag `pin-input`
//! (docs/changes/0115), plus battle tests.

use bisque_test::User;
use bisque_ui::{Button, CodeField};
use egui::accesskit::{Action, ActionData, Invalid, Role};
use egui::{Event, Key, Modifiers, Vec2};
use egui_kittest::kittest::NodeT;
use egui_kittest::Harness;

struct S {
    code: String,
    length: usize,
    capitals: bool,
    masked: bool,
    disabled: bool,
    read_only: bool,
    invalid: bool,
    changes: usize,
    completed: Vec<String>,
    submitted: Vec<String>,
    refused: usize,
    /// The boxes as painted: their characters, and which are marked.
    seen: Vec<(Option<char>, bool)>,
    at: Vec<egui::Rect>,
}

impl Default for S {
    fn default() -> Self {
        Self {
            code: String::new(),
            length: 4,
            capitals: false,
            masked: false,
            disabled: false,
            read_only: false,
            invalid: false,
            changes: 0,
            completed: vec![],
            submitted: vec![],
            refused: 0,
            seen: vec![],
            at: vec![],
        }
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    s.seen.clear();
    s.at.clear();
    let mut f = CodeField::new("Code", &mut s.code, s.length).masked(s.masked).disabled(s.disabled).read_only(s.read_only).invalid(s.invalid);
    if s.capitals {
        f = f.accept(|c| c.is_ascii_alphanumeric().then(|| c.to_ascii_uppercase()));
    }
    let (seen, at) = (&mut s.seen, &mut s.at);
    let out = ui
        .horizontal(|ui| {
            f.show(ui, |ui, p| {
                for i in 0..p.length() {
                    if i == 2 {
                        ui.label("-");
                    }
                    p.slot(ui, i, |ui, slot| {
                        seen.push((slot.character, slot.active));
                        at.push(ui.allocate_exact_size(Vec2::new(28.0, 32.0), egui::Sense::hover()).0);
                    });
                }
                assert!(p.slot(ui, p.length(), |_, _| ()).is_none());
            })
        })
        .inner;
    s.changes += usize::from(out.changed);
    s.refused += usize::from(out.refused);
    if out.completed {
        s.completed.push(s.code.clone());
    }
    if out.submitted {
        s.submitted.push(s.code.clone());
    }
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

type U = User<'static, S>;

fn user(s: S) -> U {
    let h = Harness::builder().with_size(egui::vec2(400.0, 200.0)).with_step_dt(0.02).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn with(code: &str) -> U {
    user(S { code: code.into(), ..S::default() })
}

fn code(u: &U) -> &str {
    &u.state().code
}

/// The box marked.
fn at(u: &U) -> Option<usize> {
    let marked: Vec<_> = u.state().seen.iter().enumerate().filter(|(_, s)| s.1).map(|(i, _)| i).collect();
    assert!(marked.len() <= 1, "{marked:?}");
    marked.first().copied()
}

fn click(u: &mut U, i: usize) {
    let to = u.state().at[i].center();
    u.click_at(to);
}

fn paste(u: &mut U, text: &str) {
    u.harness().event(Event::Paste(text.into()));
    u.settle();
}

/// Radix: "should have no accessibility violations"; Base UI: "splits the default value across inputs",
/// "supports grouped layouts", "clamps an overlong default value". Here it is one input.
#[test]
fn base_ui_one_input_with_a_box_for_each_character() {
    let mut u = with("12");
    let node = u.find("Code").accesskit_node();
    assert_eq!((node.role(), node.data().value()), (Role::TextInput, Some("12")));
    assert_eq!(u.state().seen, [(Some('1'), false), (Some('2'), false), (None, false), (None, false)]);
    let (first, last) = (u.state().at[0], u.state().at[3]);
    assert!(u.rect("Code").expand(0.5).contains_rect(first.union(last)));
    u.state_mut().invalid = true;
    u.state_mut().code = "123456".into();
    u.settle();
    let node = u.find("Code").accesskit_node();
    assert_eq!((node.data().value(), node.data().invalid()), (Some("1234"), Some(Invalid::True)));
    assert_eq!((u.state().changes, u.state().completed.len()), (0, 0), "the app did that");
}

/// Base UI: "moves focus to the next slot after typing", "fires when typing completes the OTP",
/// "does not fire before the OTP becomes complete"; Radix: "should type digits and advance focus".
#[test]
fn base_ui_typing_fills_the_boxes() {
    let mut u = user(S::default());
    u.tab_to("Code");
    assert_eq!(at(&u), Some(0));
    for (i, key) in ["1", "2", "3", "4"].into_iter().enumerate() {
        assert!(u.state().completed.is_empty());
        u.type_text(key);
        assert_eq!(at(&u), Some((i + 1).min(3)));
    }
    assert_eq!((code(&u), u.state().changes, u.state().completed.clone()), ("1234", 4, vec!["1234".to_owned()]));
    // Zag: "complete then type: should replace focused value"; "does not reselect the final slot when typing the same character".
    u.type_text("9");
    assert_eq!((code(&u), at(&u)), ("1239", Some(3)));
    u.type_text("9");
    assert_eq!((code(&u), u.state().completed.len()), ("1239", 2), "nothing changed");
}

/// Base UI: "moves focus to the next slot when typing the same character into a filled slot"; Zag: "[on edit]".
#[test]
fn base_ui_typing_replaces_what_is_there() {
    let mut u = with("1234");
    click(&mut u, 1);
    assert_eq!(at(&u), Some(1));
    u.type_text("2");
    assert_eq!((code(&u), at(&u), u.state().changes), ("1234", Some(2), 0));
    u.type_text("7");
    assert_eq!((code(&u), at(&u)), ("1274", Some(3)));
}

/// Zag: "non-numeric chars should be rejected", "sanitize value: should strip dashes"; Base UI:
/// `onValueInvalid`, `normalizeValue`.
#[test]
fn base_ui_only_what_the_code_can_have() {
    let mut u = user(S::default());
    u.tab_to("Code");
    u.type_text("a");
    assert_eq!((code(&u), at(&u), u.state().refused, u.state().changes), ("", Some(0), 1, 0));
    paste(&mut u, " 12-3 4 ");
    assert_eq!((code(&u), u.state().refused), ("1234", 1), "spaces and dashes are nothing wrong");
    u.chord(Modifiers::COMMAND, Key::Backspace);
    u.type_text("١２");
    assert_eq!(code(&u), "12", "digits of other scripts");
    let mut u = user(S { capitals: true, ..S::default() });
    u.tab_to("Code");
    u.type_text("a1é");
    assert_eq!((code(&u), u.state().refused), ("A1", 1));
}

/// Radix: "pastes the code into the input", "should truncate pasted characters"; Base UI: "replaces values
/// from the middle when pasting into a later slot", "when a complete paste replaces a complete OTP".
#[test]
fn radix_a_code_is_pasted() {
    let mut u = user(S::default());
    u.tab_to("Code");
    paste(&mut u, "123456");
    assert_eq!((code(&u), at(&u), u.state().completed.clone()), ("1234", Some(3), vec!["1234".to_owned()]));
    paste(&mut u, "5678");
    assert_eq!((code(&u), u.state().completed.len()), ("5678", 2), "a whole one, wherever the mark is");
    click(&mut u, 1);
    paste(&mut u, "00");
    assert_eq!((code(&u), at(&u)), ("5008", Some(3)));
    paste(&mut u, "xy");
    assert_eq!(code(&u), "5008");
}

/// Base UI: "moves focus with arrow keys", "Home", "End", "ArrowDown", `modifierKeys`; Zag: "arrow right:
/// should not go past insertion point", "arrow left: should not go before first input". In every
/// language: the boxes go from left to right.
#[test]
fn base_ui_the_arrows_move_the_mark() {
    for locale in ["en", "ar"] {
        let mut u = with("12");
        bisque_ui::set_locale(&u.harness().ctx, bisque_ui::Locale::new(locale));
        u.tab_to("Code");
        assert_eq!(at(&u), Some(2), "at the first empty one");
        for (key, to) in [
            (Key::ArrowRight, 2),
            (Key::ArrowLeft, 1),
            (Key::ArrowLeft, 0),
            (Key::ArrowLeft, 0),
            (Key::ArrowRight, 1),
            (Key::End, 2),
            (Key::Home, 0),
            (Key::ArrowDown, 2),
            (Key::ArrowUp, 0),
        ] {
            u.key(key);
            assert_eq!(at(&u), Some(to), "{locale}, {key:?}");
        }
        u.chord(Modifiers::COMMAND, Key::ArrowRight);
        assert_eq!(at(&u), Some(2));
        u.chord(Modifiers::COMMAND, Key::ArrowLeft);
        assert_eq!((at(&u), code(&u)), (Some(0), "12"));
    }
}

/// Base UI: "removes a character and moves focus to the previous slot with backspace", "deletes the previous
/// filled slot when backspacing on an empty non-first slot", "Delete without moving focus", "clears all
/// slots with %s + Backspace"; Zag: "should splice and shift values left (no holes)".
#[test]
fn base_ui_backspace_and_delete() {
    let mut u = with("1234");
    click(&mut u, 1);
    u.key(Key::Backspace);
    assert_eq!((code(&u), at(&u)), ("134", Some(0)));
    u.key(Key::Backspace);
    assert_eq!((code(&u), at(&u)), ("34", Some(0)));
    u.key(Key::End);
    u.key(Key::Backspace);
    assert_eq!((code(&u), at(&u)), ("3", Some(1)));
    let changes = u.state().changes;
    u.key(Key::Delete);
    assert_eq!((code(&u), u.state().changes), ("3", changes), "nothing there");
    u.key(Key::Home);
    u.key(Key::Delete);
    assert_eq!((code(&u), at(&u)), ("", Some(0)));
    let changes = u.state().changes;
    u.key(Key::Backspace);
    assert_eq!((u.state().changes, u.focused().as_deref()), (changes, Some("Code")));
    for modifiers in [Modifiers::COMMAND, Modifiers::CTRL] {
        let mut u = with("123");
        u.tab_to("Code");
        u.chord(modifiers, Key::Backspace);
        assert_eq!((code(&u), at(&u)), ("", Some(0)));
    }
}

#[test]
fn all_of_it_is_marked_and_replaced() {
    let mut u = with("123");
    u.tab_to("Code");
    u.chord(Modifiers::COMMAND, Key::A);
    assert_eq!(u.state().seen.iter().map(|s| s.1).collect::<Vec<_>>(), [true, true, true, false]);
    u.type_text("7");
    assert_eq!((code(&u), at(&u)), ("7", Some(1)));
    u.chord(Modifiers::COMMAND, Key::A);
    u.key(Key::Delete);
    assert_eq!(code(&u), "");
}

/// Base UI: "allows tabbing out of the field from the active slot"; Zag: "roving tabindex", "click: should
/// redirect to insertion point when clicking past filled".
/// Several keys in one frame, as a slow app gets them: each goes on from where the one before left the mark.
#[test]
fn keys_that_come_together() {
    let mut u = with("1");
    u.tab_to("Code");
    let key = |key| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
    u.one_frame([key(Key::End), Event::Text("2".into()), key(Key::Backspace)]);
    u.settle();
    assert_eq!((code(&u), at(&u)), ("1", Some(1)));
}

#[test]
fn zag_one_tab_stop_and_the_pointer() {
    let mut u = with("12");
    for name in ["Before", "Code", "After"] {
        u.tab();
        assert_eq!(u.focused().as_deref(), Some(name));
    }
    assert_eq!(at(&u), None, "no mark without the focus");
    click(&mut u, 0);
    assert_eq!((at(&u), u.focused().as_deref()), (Some(0), Some("Code")));
    click(&mut u, 3);
    assert_eq!(at(&u), Some(2));
    let to = u.state().at[1].center();
    u.tap_at(to);
    assert_eq!(at(&u), Some(1), "a finger");
    u.tab();
    u.tap_at(to);
    assert_eq!(at(&u), Some(1), "that also brings the focus");
    u.tab();
    u.shift_tab();
    assert_eq!(at(&u), Some(2), "back where it goes on");
    u.key(Key::Home);
    u.tab();
    u.shift_tab();
    assert_eq!(at(&u), Some(2), "not where it was left");
}

/// Zag: "enter: should submit a complete value"; Base UI: "blocks form submission while the code is incomplete" (the app's).
#[test]
fn enter_submits_and_escape_is_the_apps() {
    let mut u = with("12");
    u.tab_to("Code");
    u.hold(Key::Enter, 4);
    u.let_go(Key::Enter);
    assert_eq!(u.state().submitted, ["12"]);
    u.key(Key::Escape);
    assert_eq!((code(&u), u.focused().as_deref()), ("12", Some("Code")));
}

/// Base UI: "disables every slot and prevents value changes", "marks every slot as readonly", "keeps arrow and
/// home/end navigation working in readonly mode", "blocks Delete and Backspace", "blocks paste".
#[test]
fn base_ui_disabled_and_read_only() {
    let mut u = user(S { read_only: true, ..S { code: "1234".into(), ..S::default() } });
    assert!(u.find("Code").accesskit_node().data().is_read_only());
    u.tab_to("Code");
    u.key(Key::Home);
    assert_eq!(at(&u), Some(0));
    u.type_text("9");
    paste(&mut u, "5678");
    u.key(Key::Backspace);
    u.key(Key::Delete);
    u.chord(Modifiers::COMMAND, Key::Backspace);
    u.at_with("Code", Action::SetValue, Some(ActionData::Value("9".into())));
    assert_eq!((code(&u), u.state().changes), ("1234", 0));
    u.state_mut().disabled = true;
    u.settle();
    assert!(u.find("Code").accesskit_node().is_disabled());
    assert_eq!(at(&u), None);
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    click(&mut u, 1);
    u.type_text("9");
    assert_eq!((code(&u), at(&u)), ("1234", None));
}

/// Radix: "should mask input value when type is password"; Base UI: `mask`.
#[test]
fn radix_a_masked_code_is_not_given_away() {
    let mut u = user(S { masked: true, ..S { code: "1234".into(), ..S::default() } });
    assert_eq!(u.find("Code").accesskit_node().role(), Role::PasswordInput);
    assert!(u.state().seen.iter().all(|s| s.0 == Some('•')));
    assert!(!format!("{:?}", u.find("Code").accesskit_node().data()).contains("1234"));
    u.tab_to("Code");
    assert_eq!(copied(&mut u, Event::Copy), None);
    assert_eq!((copied(&mut u, Event::Cut), code(&u)), (None, "1234"));
}

fn copied(u: &mut U, event: Event) -> Option<String> {
    u.harness().event(event);
    u.harness().step();
    let text = u.harness().output().platform_output.commands.iter().find_map(|c| match c {
        egui::OutputCommand::CopyText(t) => Some(t.clone()),
        _ => None,
    });
    u.settle();
    text
}

#[test]
fn the_whole_code_is_copied_and_cut() {
    let mut u = with("1234");
    u.tab_to("Code");
    assert_eq!(copied(&mut u, Event::Copy).as_deref(), Some("1234"));
    assert_eq!(copied(&mut u, Event::Cut).as_deref(), Some("1234"));
    assert_eq!((code(&u), at(&u)), ("", Some(0)));
}

/// Base UI: "commits an IME composition once on compositionend", "ignores keyboard commands while a composition is buffered".
#[test]
fn base_ui_an_input_method() {
    let mut u = with("1");
    u.tab_to("Code");
    u.one_frame([Event::Ime(egui::ImeEvent::Preedit { text: "２".into(), active_range_chars: None })]);
    u.key(Key::Backspace);
    u.key(Key::Enter);
    assert_eq!((code(&u), u.state().submitted.len()), ("1", 0));
    u.one_frame([Event::Ime(egui::ImeEvent::Commit("２x３".into()))]);
    u.settle();
    assert_eq!((code(&u), at(&u), u.state().refused), ("123", Some(3), 1));
    u.one_frame([Event::Ime(egui::ImeEvent::Preedit { text: "４".into(), active_range_chars: None })]);
    u.state_mut().read_only = true;
    u.one_frame([Event::Ime(egui::ImeEvent::Commit("４".into()))]);
    u.settle();
    assert_eq!(code(&u), "123");
}

/// Base UI: "accepts typing and Backspace after a controlled clear while focused", "keeps focus on a slot that
/// is still reachable after a controlled value shrinks", "does not move focus into the field".
#[test]
fn base_ui_the_app_changes_the_code() {
    let mut u = with("1234");
    u.tab_to("Code");
    u.state_mut().code.clear();
    u.settle();
    assert_eq!((at(&u), u.focused().as_deref()), (Some(0), Some("Code")));
    u.type_text("56");
    assert_eq!(code(&u), "56");
    u.tab();
    u.state_mut().code.clear();
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("After"));
}

/// Base UI: "accepts valid hidden-input autofill"; here it is a screen reader, or dictation.
#[test]
fn a_screen_reader_sets_the_code() {
    let mut u = user(S::default());
    u.at_with("Code", Action::SetValue, Some(ActionData::Value("12 34 56".into())));
    assert_eq!((code(&u), u.state().completed.clone()), ("1234", vec!["1234".to_owned()]));
    u.at("Code", Action::Focus);
    assert_eq!(u.focused().as_deref(), Some("Code"));
}

#[test]
fn a_storm_of_input_keeps_its_promises() {
    let mut rng = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = move |n: usize| {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng % n as u64) as usize
    };
    for length in [1, 2, 4, 6] {
        let mut u = user(S { length, ..S::default() });
        for step in 0..300 {
            let keys = [Key::Tab, Key::Enter, Key::Escape, Key::Backspace, Key::Delete, Key::ArrowLeft, Key::ArrowRight, Key::Home, Key::End];
            match next(10) {
                0 | 1 => {
                    let i = next(length);
                    click(&mut u, i);
                }
                2..=4 => u.type_text(["1", "23", "x", "987654321"][next(4)]),
                5 => paste(&mut u, ["1-2", "", "12345678"][next(3)]),
                6 => u.chord(Modifiers::COMMAND, [Key::A, Key::Z, Key::Backspace][next(3)]),
                7 if next(3) == 0 => u.state_mut().disabled ^= true,
                8 if next(3) == 0 => u.state_mut().code = "42".into(),
                _ => u.key(keys[next(keys.len())]),
            }
            u.settle();
            let s = u.state();
            let len = s.code.len();
            assert!(s.code.chars().all(|c| c.is_ascii_digit()) && (len <= length || s.code == "42"), "{length}, step {step}: {}", s.code);
            let marked = s.seen.iter().filter(|s| s.1).count();
            assert_eq!(marked > 0, u.focused().as_deref() == Some("Code"), "{length}, step {step}");
            if marked == 1 {
                assert!(at(&u).unwrap() <= len, "{length}, step {step}: past the first empty one");
            }
        }
    }
}
