//! ToggleButton, Switch and Link: APG button (pressed), switch and link; ported cases from
//! React Aria, Radix and Base UI (docs/changes/0015), plus battle and stress tests.

use bisque_test::User;
use bisque_ui::{Button, Link, Switch, ToggleButton};
use egui::accesskit::{Action, Role, Toggled};
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    bold: bool,
    wifi: bool,
    disabled: bool,
    read_only: bool,
    /// Controlled: the app refuses changes (RSP "supports isSelected").
    locked: bool,
    toggles: usize,
    switches: usize,
    followed: usize,
    /// Frames where `response.changed()` was true, as egui apps check it.
    changed: usize,
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let before = (s.bold, s.wifi);
    let t = ToggleButton::new(&mut s.bold, "Bold").disabled(s.disabled).read_only(s.read_only).show(ui, |ui, st| {
        ui.label(if st.on { "[B]" } else { " B " });
    });
    if t.toggled.is_some() {
        s.toggles += 1;
    }
    s.changed += usize::from(t.response.changed());
    let w = Switch::new(&mut s.wifi, "Wi-Fi").disabled(s.disabled).read_only(s.read_only).show(ui, |ui, st| {
        ui.label(if st.on { "Wi-Fi on" } else { "Wi-Fi off" });
    });
    if w.toggled.is_some() {
        s.switches += 1;
    }
    s.changed += usize::from(w.response.changed());
    if s.locked {
        (s.bold, s.wifi) = before;
    }
    let l = Link::new("Docs").url("https://example.com/docs").disabled(s.disabled).show(ui, |ui, _| ui.label("Read the docs"));
    if l.followed.is_some() {
        s.followed += 1;
    }
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(300.0, 300.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn toggled(u: &User<'_, S>, name: &str) -> Option<Toggled> {
    u.find(name).accesskit_node().toggled()
}

// --- ToggleButton (APG "aria-pressed reflects button state"; RAC/RSP ToggleButton) -------------

#[test]
fn toggle_button_semantics() {
    let u = user(S::default());
    let n = u.find("Bold").accesskit_node();
    assert_eq!(n.role(), Role::Button);
    assert_eq!(n.toggled(), Some(Toggled::False), "pressed=false is exposed, not missing");
}

#[test]
fn toggle_button_click_toggles_both_ways() {
    // RAC "should support selected state"; RSP "handles defaults".
    let mut u = user(S::default());
    u.click("Bold");
    assert!(u.state().bold);
    assert_eq!(toggled(&u, "Bold"), Some(Toggled::True));
    u.click("Bold");
    assert!(!u.state().bold);
    assert_eq!(u.state().toggles, 2);
}

#[test]
fn toggle_button_enter_and_space_toggle() {
    // APG "key ENTER/SPACE activates button".
    let mut u = user(S::default());
    u.tab_to("Bold");
    u.key(Key::Enter);
    assert!(u.state().bold);
    u.key(Key::Space);
    assert!(!u.state().bold);
}

#[test]
fn toggle_button_held_space_toggles_once() {
    // RAC "should activate once per keyboard press".
    let mut u = user(S::default());
    u.tab_to("Bold");
    u.hold(Key::Space, 10);
    u.let_go(Key::Space);
    assert_eq!(u.state().toggles, 1);
}

#[test]
fn controlled_toggle_reports_but_does_not_change() {
    // RSP "supports isSelected": onChange fires but aria-pressed stays.
    let mut u = user(S { bold: true, locked: true, ..S::default() });
    u.click("Bold");
    assert_eq!(u.state().toggles, 1);
    assert!(u.state().bold);
    assert_eq!(toggled(&u, "Bold"), Some(Toggled::True));
}

// --- Switch (APG switch; Base UI SwitchRoot; ariakit switch) --------------------------------

#[test]
fn switch_semantics() {
    // APG "role=switch", "aria-checked on switch element".
    let u = user(S { wifi: true, ..S::default() });
    let n = u.find("Wi-Fi").accesskit_node();
    assert_eq!(n.role(), Role::Switch);
    assert_eq!(n.toggled(), Some(Toggled::True));
}

#[test]
fn switch_space_and_enter_turn_it_on_and_off() {
    // APG "key SPACE/Enter turns switch on and off"; Base UI "can be activated with $key key".
    // (React Aria leaves Enter to the form; we follow APG, Radix and Base UI.)
    let mut u = user(S::default());
    u.tab_to("Wi-Fi");
    u.key(Key::Space);
    assert!(u.state().wifi);
    u.key(Key::Enter);
    assert!(!u.state().wifi);
}

#[test]
fn switch_click_and_tap_toggle() {
    let mut u = user(S::default());
    u.click("Wi-Fi");
    assert!(u.state().wifi);
    u.tap("Wi-Fi");
    assert!(!u.state().wifi);
}

#[test]
fn shortcuts_with_ctrl_do_not_toggle() {
    let mut u = user(S::default());
    u.tab_to("Wi-Fi");
    u.chord(Modifiers::CTRL, Key::Space);
    u.chord(Modifiers::CTRL, Key::Enter);
    assert!(!u.state().wifi);
}

// --- Both: read-only and disabled -------------------------------------------------------------

#[test]
fn read_only_is_focusable_announced_and_never_changes() {
    // RAC/RSP/Base UI "supports readOnly", "should not change its state when clicked".
    let mut u = user(S { read_only: true, ..S::default() });
    for name in ["Bold", "Wi-Fi"] {
        assert!(u.find(name).accesskit_node().is_read_only(), "{name}");
        u.click(name);
        u.tab_to(name);
        u.key(Key::Space);
        u.key(Key::Enter);
        u.at(name, Action::Click);
    }
    assert!(!u.state().bold && !u.state().wifi);
    assert_eq!(u.state().toggles + u.state().switches, 0);
}

#[test]
fn disabled_is_skipped_and_inert() {
    // RAC "should support disabled state"; Radix disabled Toggle; useLink "handles isDisabled"
    // (a disabled link is not focusable).
    let mut u = user(S { disabled: true, ..S::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    for name in ["Bold", "Wi-Fi", "Docs"] {
        assert!(u.find(name).accesskit_node().is_disabled(), "{name}");
        u.click(name);
        u.at(name, Action::Click);
    }
    assert_eq!((u.state().toggles, u.state().switches, u.state().followed), (0, 0, 0));
}

#[test]
fn screen_reader_activation_toggles() {
    let mut u = user(S::default());
    u.at("Bold", Action::Click);
    u.at("Wi-Fi", Action::Click);
    assert!(u.state().bold && u.state().wifi);
}

#[test]
fn screen_reader_hears_the_states() {
    let mut u = user(S { wifi: true, ..S::default() });
    u.tab_to("Before");
    u.spoken();
    u.tab();
    u.tab();
    let said = u.spoken().join(" | ");
    assert!(said.contains("Bold, toggle button, not pressed"), "{said}");
    assert!(said.contains("Wi-Fi, switch, on"), "{said}");
}

// --- Link (APG link; React Aria usePress/useLink) ---------------------------------------------

#[test]
fn link_semantics() {
    let u = user(S::default());
    let n = u.find("Docs").accesskit_node();
    assert_eq!(n.role(), Role::Link);
    assert_eq!(n.data().url(), Some("https://example.com/docs"));
}

#[test]
fn link_enter_follows_space_does_not() {
    // usePress "should fire press events on Enter when the element role is link"; "Links should
    // only trigger with Enter key".
    let mut u = user(S::default());
    u.tab_to("Docs");
    u.key(Key::Space);
    assert_eq!(u.state().followed, 0);
    u.key(Key::Enter);
    assert_eq!(u.state().followed, 1);
}

#[test]
fn link_click_tap_and_screen_reader_follow() {
    let mut u = user(S::default());
    u.click("Docs");
    u.tap("Docs");
    u.at("Docs", Action::Click);
    assert_eq!(u.state().followed, 3);
}

#[test]
fn link_held_enter_follows_once() {
    let mut u = user(S::default());
    u.tab_to("Docs");
    u.hold(Key::Enter, 10);
    u.let_go(Key::Enter);
    assert_eq!(u.state().followed, 1);
}

// --- Stress -----------------------------------------------------------------------------------

#[test]
fn fast_clicking_toggles_exactly_once_per_click() {
    let mut u = user(S::default());
    for _ in 0..51 {
        u.click("Bold");
        u.click("Wi-Fi");
    }
    assert!(u.state().bold && u.state().wifi);
    assert_eq!((u.state().toggles, u.state().switches), (51, 51));
}

#[test]
fn drag_off_cancels_the_toggle() {
    let mut u = user(S::default());
    let from = u.rect("Wi-Fi").center();
    let to = egui::pos2(290.0, 290.0);
    u.drag(from, to, 5);
    assert!(!u.state().wifi, "released outside: no toggle");
}

#[test]
fn toggling_disabled_while_pressed_cancels() {
    let mut u = user(S::default());
    let at = u.rect("Bold").center();
    u.press_at(at, egui::PointerButton::Primary);
    u.state_mut().disabled = true;
    u.settle();
    u.state_mut().disabled = false;
    u.settle();
    u.release_at(at, egui::PointerButton::Primary);
    assert!(!u.state().bold);
}

#[test]
fn each_control_has_one_node_with_its_own_role() {
    // Before, Bold and After are buttons; the switch is not one of them.
    let u = user(S::default());
    assert_eq!(u.query_all_by_role(Role::Button).count(), 3);
    let _ = u.get_by_role(Role::Switch);
}

#[test]
fn a_toggle_marks_the_response_changed_as_egui_widgets_do() {
    let mut u = user(S::default());
    u.click("Bold");
    u.tab_to("Wi-Fi");
    u.key(Key::Space);
    assert_eq!(u.state().changed, 2);
    u.hover("Bold");
    assert_eq!(u.state().changed, 2, "hovering and focus are not changes");
}
