//! Tooltip: ported cases from Radix, Base UI, React Aria/Spectrum and Ariakit
//! (docs/changes/0018), WCAG 1.4.13, plus battle tests. Frames are 50 ms.

use bisque_test::User;
use bisque_ui::{Button, Dialog, Tooltip};
use egui::accesskit::{Action, Role};
use egui::{Key, Pos2, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    disable_bold: bool,
    disable_tip: bool,
    dialog: bool,
    tips: Vec<(String, Rect)>,
    presses: Vec<String>,
}

fn tipped(ui: &mut egui::Ui, s: &mut S, label: &str, tip: &str, disabled: bool, tip_disabled: bool) -> egui::Response {
    let out = Button::new(label).disabled(disabled).show(ui, |ui, _| {
        egui::Frame::new().inner_margin(8).show(ui, |ui| ui.label(label));
    });
    if out.pressed.is_some() {
        s.presses.push(label.into());
    }
    let shown = Tooltip::new(tip).disabled(tip_disabled).show(ui.ctx(), &out.response, |ui, _| {
        egui::Frame::new().inner_margin(4).show(ui, |ui| ui.label(tip));
    });
    if let Some(r) = shown.rect {
        s.tips.push((tip.into(), r));
    }
    out.response
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    s.tips.clear();
    ui.add_space(120.0);
    ui.horizontal(|ui| {
        ui.add_space(100.0);
        tipped(ui, s, "Before", "", false, false);
        let (db, dt) = (s.disable_bold, s.disable_tip);
        tipped(ui, s, "Bold", "Bold text", db, dt);
        tipped(ui, s, "Italic", "Italic text", false, false);
        let open = tipped(ui, s, "Open", "Open a dialog", false, false);
        if s.presses.last().map(String::as_str) == Some("Open") && !s.dialog {
            s.presses.pop();
            s.dialog = true;
        }
        let ctx = ui.ctx().clone();
        let mut dialog = std::mem::take(&mut s.dialog);
        Dialog::new("d", &mut dialog).trigger(&open).label("Settings").show(&ctx, |ui, _| {
            tipped(ui, s, "Inside", "Inside tip", false, false);
        });
        s.dialog = dialog;
    });
    ui.add_space(150.0);
}

fn user() -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(600.0, 400.0)).with_step_dt(0.05).build_ui_state(scene, S::default());
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn shown(u: &User<'_, S>) -> Vec<String> {
    u.state().tips.iter().map(|(t, _)| t.clone()).collect()
}

fn tip_rect(u: &User<'_, S>, text: &str) -> Rect {
    u.state().tips.iter().find(|(t, _)| t == text).map(|(_, r)| *r).expect("tooltip shown")
}

fn now(u: &mut User<'_, S>) -> f64 {
    u.harness().ctx.input(|i| i.time)
}

/// Step frames until egui's clock reaches `t`.
fn wait_until(u: &mut User<'_, S>, t: f64) {
    while now(u) < t - 1e-6 {
        u.frames(1);
    }
}

/// Hover `name` and wait until `ms` after the pointer got there.
fn hover_for(u: &mut User<'_, S>, name: &str, ms: usize) {
    let p = u.rect(name).center();
    u.harness().event(egui::Event::PointerMoved(p));
    u.frames(1);
    let t0 = now(u);
    wait_until(u, t0 + ms as f64 / 1000.0);
}

/// Move away; returns the time it got there.
fn leave(u: &mut User<'_, S>) -> f64 {
    u.harness().event(egui::Event::PointerMoved(AWAY));
    u.frames(1);
    now(u)
}

const AWAY: Pos2 = Pos2::new(590.0, 390.0);

#[test]
fn hover_opens_after_600_ms_not_before() {
    // Base UI "should open after rest delay" (600 ms).
    let mut u = user();
    hover_for(&mut u, "Bold", 550);
    assert!(shown(&u).is_empty(), "not after 550 ms");
    u.frames(1);
    assert_eq!(shown(&u), ["Bold text"], "at 600 ms");
}

#[test]
fn it_is_a_tooltip_that_describes_its_trigger_only_while_shown() {
    // RX "appends the tooltip id to an existing aria-describedby"; S1 "has a trigger described
    // by the tooltip when open"; APG tooltip role.
    let mut u = user();
    assert!(u.find("Bold").accesskit_node().data().described_by().is_empty());
    hover_for(&mut u, "Bold", 800);
    let tip = u.get_by_role(Role::Tooltip).accesskit_node();
    assert_eq!(tip.label().as_deref(), Some("Bold text"));
    let b = u.find("Bold").accesskit_node();
    assert_eq!(b.data().described_by(), [tip.locate().0]);
    assert_eq!(b.description().as_deref(), Some("Bold text"), "the description comes from the tooltip");
    u.hover_at(AWAY);
    u.settle();
    assert!(u.query_by_role(Role::Tooltip).is_none());
    assert!(u.find("Bold").accesskit_node().data().described_by().is_empty());
}

#[test]
fn leaving_closes_but_moving_onto_the_tooltip_keeps_it() {
    // WCAG 1.4.13 hoverable; RA "keeps tooltip open when it gets hovered", "...when hover
    // returns to trigger from the tooltip"; BU "survives the trip from the trigger to the popup".
    let mut u = user();
    hover_for(&mut u, "Bold", 700);
    let tip = tip_rect(&u, "Bold text");
    let trigger = u.rect("Bold");
    // Through the gap, onto the tooltip, back to the trigger.
    for p in [Pos2::new(trigger.center().x, trigger.min.y - 2.0), tip.center(), Pos2::new(tip.center().x, tip.max.y + 1.0), trigger.center()] {
        u.hover_at(p);
        u.frames(2);
        assert_eq!(shown(&u), ["Bold text"], "at {p:?}");
    }
    u.hover_at(AWAY);
    u.frames(1);
    assert!(shown(&u).is_empty());
}

#[test]
fn moving_to_the_next_trigger_shows_it_at_once_one_at_a_time() {
    // RX "skips the delay when moving between triggers within skipDelayDuration"; BU "opens an
    // adjacent tooltip instantly while the group is active", "requires the full delay again
    // once the timeout elapses"; S1 "can only show one tooltip at a time".
    let mut u = user();
    hover_for(&mut u, "Bold", 700);
    hover_for(&mut u, "Italic", 0);
    assert_eq!(shown(&u), ["Italic text"], "at once, and Bold's is gone");
    // Off for 300 ms (< 400): still warm.
    let t = leave(&mut u);
    assert!(shown(&u).is_empty());
    wait_until(&mut u, t + 0.3);
    hover_for(&mut u, "Bold", 0);
    assert_eq!(shown(&u), ["Bold text"]);
    // Off for 450 ms: cold again.
    let t = leave(&mut u);
    wait_until(&mut u, t + 0.45);
    hover_for(&mut u, "Italic", 300);
    assert!(shown(&u).is_empty());
    wait_until(&mut u, t + 0.45 + 0.65);
    assert_eq!(shown(&u), ["Italic text"]);
}

#[test]
fn keyboard_focus_opens_at_once_and_blur_closes() {
    // S1 "opens immediately for focus"; AK "shows the tooltip on keyboard focus".
    let mut u = user();
    u.tab_to("Bold");
    u.frames(1);
    assert_eq!(shown(&u), ["Bold text"]);
    u.tab();
    u.frames(1);
    assert_eq!(shown(&u), ["Italic text"]);
    u.chord(egui::Modifiers::SHIFT, Key::Tab);
    u.tab();
    u.tab();
    u.frames(1);
    assert_eq!(shown(&u), ["Open a dialog"]);
}

#[test]
fn a_click_focus_does_not_open_it_and_the_press_closes_it() {
    // Radix isPointerDownRef, RA isFocusVisible; RX "dismissed when trigger is clicked"; BU
    // "closes on a pointerdown on the trigger", "reopens on hover after the trigger is clicked
    // closed".
    let mut u = user();
    hover_for(&mut u, "Bold", 700);
    assert_eq!(shown(&u), ["Bold text"]);
    u.click("Bold");
    u.frames(30);
    assert!(shown(&u).is_empty(), "pressed: closed, and stays closed while hovered");
    assert_eq!(u.focused().as_deref(), Some("Bold"));
    leave(&mut u);
    hover_for(&mut u, "Bold", 700);
    assert_eq!(shown(&u), ["Bold text"], "opens again after leaving");
}

#[test]
fn a_press_before_the_delay_cancels_it() {
    // BU "should not open when the trigger was clicked before delay duration".
    let mut u = user();
    hover_for(&mut u, "Bold", 300);
    u.click("Bold");
    u.frames(30);
    assert!(shown(&u).is_empty());
}

#[test]
fn activating_by_key_closes_it() {
    // S1 "is closed if the trigger is clicked with the keyboard".
    let mut u = user();
    u.tab_to("Bold");
    u.frames(1);
    u.key(Key::Enter);
    u.frames(2);
    assert!(shown(&u).is_empty());
    assert_eq!(u.state().presses, ["Bold"]);
}

#[test]
fn escape_closes_it_and_focus_stays() {
    // AK "hides it on Escape"; S1 "can be keyboard force closed".
    let mut u = user();
    u.tab_to("Bold");
    u.frames(1);
    u.key(Key::Escape);
    u.frames(5);
    assert!(shown(&u).is_empty());
    assert_eq!(u.focused().as_deref(), Some("Bold"));
    u.tab();
    u.frames(1);
    assert_eq!(shown(&u), ["Italic text"]);
}

#[test]
fn in_a_dialog_the_first_escape_closes_only_the_tooltip() {
    // BU "closes only a tooltip open inside it on the first Escape, and itself on the next".
    let mut u = user();
    u.tab_to("Open");
    u.key(Key::Enter);
    u.settle();
    assert!(u.state().dialog);
    assert_eq!(u.focused().as_deref(), Some("Inside"));
    u.frames(1);
    assert_eq!(shown(&u), ["Inside tip"]);
    u.key(Key::Escape);
    u.settle();
    assert!(shown(&u).is_empty());
    assert!(u.state().dialog, "the dialog stays");
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().dialog);
}

#[test]
fn escape_without_a_tooltip_is_left_for_others() {
    let mut u = user();
    u.tab_to("Open");
    u.key(Key::Enter);
    u.settle();
    // The tooltip was closed by the activation; Escape goes to the dialog.
    u.hover_at(AWAY);
    u.settle();
    u.tab();
    u.key(Key::Escape);
    u.settle();
    assert!(u.state().dialog, "first Escape closed the focused button's tooltip");
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().dialog);
}

#[test]
fn touch_never_opens_it() {
    // BU "does not open when a touch pointer hovers the trigger"; Radix ignores touch.
    let mut u = user();
    let c = u.rect("Bold").center();
    u.touch_down(c);
    u.frames(20);
    assert!(shown(&u).is_empty());
    u.touch_up(c);
    u.frames(20);
    assert!(shown(&u).is_empty());
}

#[test]
fn disabled_does_not_open_and_becoming_disabled_closes() {
    // BU "should not open when disabled", "should close if open when becoming disabled";
    // S1 "can be disabled from the TooltipTrigger".
    let mut u = user();
    u.state_mut().disable_tip = true;
    hover_for(&mut u, "Bold", 1000);
    assert!(shown(&u).is_empty());
    u.state_mut().disable_tip = false;
    leave(&mut u);
    hover_for(&mut u, "Bold", 700);
    assert_eq!(shown(&u), ["Bold text"]);
    u.state_mut().disable_bold = true;
    u.frames(2);
    assert!(shown(&u).is_empty());
}

#[test]
fn an_empty_tooltip_never_opens() {
    let mut u = user();
    hover_for(&mut u, "Before", 1000);
    assert!(shown(&u).is_empty());
    assert!(u.query_by_role(Role::Tooltip).is_none());
}

#[test]
fn window_blur_closes_and_hover_works_again_without_leaving() {
    // RX "closes on window blur and allows hovering again without a pointerleave".
    let mut u = user();
    hover_for(&mut u, "Bold", 700);
    u.blur_window();
    u.frames(1);
    assert!(shown(&u).is_empty());
    u.focus_window();
    u.frames(1);
    let t = now(&mut u);
    wait_until(&mut u, t + 0.65);
    assert_eq!(shown(&u), ["Bold text"]);
}

#[test]
fn it_takes_no_focus_and_no_presses() {
    let mut u = user();
    u.tab_to("Bold");
    u.frames(1);
    let tip = tip_rect(&u, "Bold text");
    u.tab();
    u.frames(1);
    assert_eq!(u.focused().as_deref(), Some("Italic"), "Tab skips the tooltip");
    u.shift_tab();
    u.frames(1);
    assert!(!u.find("Bold text").accesskit_node().data().supports_action(Action::Focus));
    u.click_at(tip.center());
    u.frames(2);
    assert!(u.state().presses.is_empty());
}

#[test]
fn a_fast_sweep_never_shows_two() {
    let mut u = user();
    for i in 0..120 {
        let name = ["Bold", "Italic", "Open", "Before"][i % 4];
        u.hover(name);
        u.frames(1 + i % 3);
        assert!(shown(&u).len() <= 1, "step {i}: {:?}", shown(&u));
        assert!(u.query_all_by_role(Role::Tooltip).count() <= 1);
    }
    u.hover_at(AWAY);
    u.settle();
    assert!(shown(&u).is_empty());
}

#[test]
fn every_point_of_the_gap_keeps_it_open() {
    // WCAG 1.4.13: the pointer can cross to the tooltip; Radix's grace area, Base UI's safe
    // polygon.
    let mut u = user();
    hover_for(&mut u, "Bold", 700);
    let (tip, trigger) = (tip_rect(&u, "Bold text"), u.rect("Bold"));
    assert!(trigger.min.y - tip.max.y >= 4.0, "a real gap");
    let mut y = tip.max.y + 0.5;
    while y < trigger.min.y {
        u.harness().event(egui::Event::PointerMoved(Pos2::new(trigger.center().x, y)));
        u.frames(1);
        assert_eq!(shown(&u), ["Bold text"], "at y = {y}");
        y += 1.0;
    }
    // In the gap's height but away from the strip (and every other trigger): closes.
    u.harness().event(egui::Event::PointerMoved(Pos2::new(580.0, tip.max.y + 3.0)));
    u.frames(1);
    assert!(shown(&u).is_empty());
}

#[test]
fn a_finger_dragged_onto_the_trigger_does_not_open_it() {
    // BU "does not open when a touch pointer hovers the trigger"; Radix ignores touch moves.
    let mut u = user();
    let (from, to) = (AWAY, u.rect("Bold").center());
    u.harness().event(egui::Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(1), phase: egui::TouchPhase::Start, pos: from, force: None });
    u.harness().event(egui::Event::PointerButton { pos: from, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE });
    u.frames(1);
    u.harness().event(egui::Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(1), phase: egui::TouchPhase::Move, pos: to, force: None });
    u.harness().event(egui::Event::PointerMoved(to));
    u.frames(20);
    assert!(shown(&u).is_empty());
}

#[test]
fn one_open_by_focus_closes_when_another_opens_by_hover() {
    // S1 "can only show one tooltip at a time"; RS "closes previus tooltip when opening a new
    // one"; BU "closes a tooltip that is still open when another tooltip in the group opens".
    let mut u = user();
    u.tab_to("Bold");
    u.frames(1);
    assert_eq!(shown(&u), ["Bold text"]);
    hover_for(&mut u, "Italic", 0);
    u.frames(1);
    assert_eq!(shown(&u), ["Italic text"], "warm: at once, and Bold's closed though Bold keeps focus");
    assert_eq!(u.focused().as_deref(), Some("Bold"));
}
