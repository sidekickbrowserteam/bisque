//! Toasts: ported cases from React Aria/Spectrum, Base UI and Radix (docs/changes/0018), WCAG
//! 2.2.1, plus battle tests. Frames are 100 ms.

use bisque_test::User;
use bisque_ui::{Button, Dialog, Priority, ToastOptions, Toasts};
use egui::accesskit::{Action, Role};
use egui::{Align2, Key, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    toasts: Toasts<bool>,
    popover: bool,
    closed: Vec<u64>,
    undone: usize,
    /// Toasts to add next frame: (text, options, has an action).
    add: Vec<(String, ToastOptions, bool)>,
}

impl Default for S {
    fn default() -> Self {
        Self { toasts: Toasts::new("t", 3), popover: false, closed: Vec::new(), undone: 0, add: Vec::new() }
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    let ctx = ui.ctx().clone();
    for (text, opts, action) in s.add.drain(..) {
        s.toasts.add(&ctx, text, action, opts);
    }
    ui.horizontal(|ui| {
        Button::new("Before").show(ui, |ui, _| ui.label("Before"));
        let p = Button::new("Menu").show(ui, |ui, _| ui.label("Menu"));
        if p.pressed.is_some() {
            s.popover = !s.popover;
        }
        Dialog::popover("p", &mut s.popover).trigger(&p.response).label("Menu").show(&ctx, |ui, _| {
            Button::new("Item").show(ui, |ui, _| ui.label("Item"));
        });
        Button::new("After").show(ui, |ui, _| ui.label("After"));
    });
    let mut undone = 0;
    let closed = s.toasts.show(&ctx, Align2::RIGHT_BOTTOM, egui::vec2(-10.0, -10.0), |ui, t| {
        egui::Frame::new().inner_margin(8).show(ui, |ui| {
            ui.set_width(220.0);
            ui.label(t.text);
            if *t.content && t.action(ui, "Undo", |ui, _| ui.label("Undo")).pressed.is_some() {
                undone += 1;
            }
            t.close(ui, |ui, _| ui.label("x"));
        });
    });
    s.undone += undone;
    s.closed.extend(closed);
}

fn user() -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(700.0, 500.0)).with_step_dt(0.1).build_ui_state(scene, S::default());
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

/// Add a toast; returns the time it was added.
fn add(u: &mut User<'_, S>, text: &str, opts: ToastOptions) -> f64 {
    u.state_mut().add.push((text.into(), opts, false));
    u.frames(1);
    now(u)
}

/// Move the pointer in one frame (no settling: settling runs frames the timers count).
fn move_to(u: &mut User<'_, S>, p: Pos2) {
    u.harness().event(egui::Event::PointerMoved(p));
    u.frames(1);
}

fn add_action(u: &mut User<'_, S>, text: &str) {
    u.state_mut().add.push((text.into(), ToastOptions { timeout: None, ..ToastOptions::default() }, true));
    u.frames(1);
}

fn now(u: &mut User<'_, S>) -> f64 {
    u.harness().ctx.input(|i| i.time)
}

fn wait(u: &mut User<'_, S>, seconds: f64) {
    let t = now(u) + seconds;
    wait_until(u, t);
}

fn wait_until(u: &mut User<'_, S>, t: f64) {
    while now(u) < t - 1e-6 {
        u.frames(1);
    }
}

fn names(u: &User<'_, S>) -> Vec<String> {
    let mut v: Vec<String> = u
        .query_all_by(|n| matches!(n.role(), Role::Dialog | Role::AlertDialog) && n.parent().is_some_and(|p| p.role() == Role::Region))
        .map(|n| n.accesskit_node().label().unwrap_or_default())
        .collect();
    v.dedup();
    v
}

const AWAY: Pos2 = Pos2::new(5.0, 300.0);

#[test]
fn a_toast_is_announced_politely_and_an_urgent_one_assertively() {
    // Base UI priority; Radix foreground = assertive. Through the shared live regions.
    let mut u = user();
    u.spoken();
    add(&mut u, "File saved", ToastOptions::default());
    u.settle();
    let spoken = u.spoken().join(" | ");
    assert!(spoken.contains("File saved"), "{spoken}");
    add(&mut u, "Upload failed", ToastOptions { priority: Priority::High, ..ToastOptions::default() });
    u.settle();
    let alert = u.get_by(|n| n.role() == Role::Alert && n.live() != egui::accesskit::Live::Off).accesskit_node();
    assert!(alert.label().unwrap_or_default().contains("Upload failed"));
}

#[test]
fn the_region_and_toast_semantics() {
    // RAC "should trigger a toast" (region, alertdialog / dialog, "Close" button); Base UI
    // "Notifications"; BU "applies correct ARIA attributes for high priority toasts".
    let mut u = user();
    assert!(u.query_by_role(Role::Region).is_none(), "no region without toasts");
    add(&mut u, "File saved", ToastOptions::default());
    add(&mut u, "Upload failed", ToastOptions { priority: Priority::High, ..ToastOptions::default() });
    u.settle();
    let region = u.get_by_role(Role::Region).accesskit_node();
    assert_eq!(region.label().as_deref(), Some("Notifications"));
    let normal = u.get_by(|n| n.role() == Role::Dialog && n.label().as_deref() == Some("File saved")).accesskit_node();
    assert!(!normal.data().is_modal());
    let high = u.get_by_role(Role::AlertDialog).accesskit_node();
    assert_eq!(high.label().as_deref(), Some("Upload failed"));
    assert_eq!(high.data().description(), Some("Upload failed"));
    assert!(!high.data().is_modal());
    assert_eq!(u.query_all_by(|n| n.role() == Role::Button && n.label().as_deref() == Some("Close")).count(), 2);
    assert_eq!(names(&u), ["Upload failed", "File saved"], "newest first");
}

#[test]
fn it_closes_after_five_seconds_and_not_before() {
    // BU "auto-dismisses after 5s by default"; RAC "removes a toast via timeout".
    let mut u = user();
    move_to(&mut u, AWAY);
    let t = add(&mut u, "File saved", ToastOptions::default());
    wait_until(&mut u, t + 4.9);
    assert_eq!(names(&u), ["File saved"]);
    wait_until(&mut u, t + 5.0);
    u.settle();
    assert!(names(&u).is_empty());
    assert_eq!(u.state().closed.len(), 1);
    assert!(u.query_by_role(Role::Region).is_none());
}

#[test]
fn short_timeouts_are_raised_to_five_seconds_and_none_stays() {
    // S1 enforces a 5000 ms minimum; BU "does not auto-dismiss when timeout is set to 0" (ours:
    // `None`).
    let mut u = user();
    move_to(&mut u, AWAY);
    let t = add(&mut u, "Quick", ToastOptions { timeout: Some(1.0), ..ToastOptions::default() });
    add(&mut u, "Sticky", ToastOptions { timeout: None, ..ToastOptions::default() });
    wait_until(&mut u, t + 4.8);
    assert_eq!(names(&u), ["Sticky", "Quick"]);
    wait(&mut u, 60.0);
    assert_eq!(names(&u), ["Sticky"]);
}

#[test]
fn hovering_pauses_and_leaving_resumes_with_the_time_left() {
    // RAC "pauses timers when hovering"; BU "resumes timers when not hovering"; WCAG 2.2.1.
    let mut u = user();
    move_to(&mut u, AWAY);
    let t = add(&mut u, "File saved", ToastOptions::default());
    wait_until(&mut u, t + 3.0);
    let c = u.rect("File saved").center();
    move_to(&mut u, c);
    assert!(u.state().toasts.is_paused());
    wait(&mut u, 30.0);
    assert_eq!(names(&u), ["File saved"]);
    move_to(&mut u, AWAY);
    let back = now(&mut u);
    wait_until(&mut u, back + 1.8);
    assert_eq!(names(&u), ["File saved"], "about 2 s were left");
    wait_until(&mut u, back + 2.2);
    assert!(names(&u).is_empty());
}

#[test]
fn focus_inside_and_a_background_window_pause_too() {
    // RAC "pauses timers when focusing"; BU "pauses timers when the viewport is focused",
    // "resumes timers when the window regains focus"; Radix pauses on window blur.
    let mut u = user();
    move_to(&mut u, AWAY);
    add(&mut u, "File saved", ToastOptions::default());
    u.key(Key::F6);
    wait(&mut u, 20.0);
    assert_eq!(names(&u), ["File saved"]);
    u.key(Key::F6);
    u.blur_window();
    wait(&mut u, 20.0);
    assert_eq!(names(&u), ["File saved"]);
    u.focus_window();
    wait(&mut u, 5.5);
    assert!(names(&u).is_empty());
}

#[test]
fn at_most_three_show_and_the_rest_wait_their_turn() {
    // RS "should queue toasts"; BU "marks toasts as limited when the limit is exceeded".
    let mut u = user();
    move_to(&mut u, AWAY);
    for i in 1..=5 {
        u.state_mut().add.push((format!("T{i}"), ToastOptions::default(), false));
    }
    let t = add(&mut u, "T6", ToastOptions::default());
    u.frames(1);
    assert_eq!(names(&u), ["T6", "T5", "T4"]);
    // T1..T3 waited from the start with their whole time: when the three shown close at 5 s,
    // they show for 5 s more.
    wait_until(&mut u, t + 5.0);
    u.frames(1);
    assert_eq!(names(&u), ["T3", "T2", "T1"]);
    wait_until(&mut u, t + 9.8);
    assert_eq!(names(&u), ["T3", "T2", "T1"]);
    wait_until(&mut u, t + 10.2);
    assert!(names(&u).is_empty());
}

#[test]
fn f6_goes_to_the_region_and_back() {
    // RAC "can focus toast region using F6"; BU "gets focused when F6 is pressed", "returns
    // focus to previous element when F6 is pressed from inside the viewport", "ignores F6 while
    // the viewport is empty", "focuses first toast upon tab after viewport is focused".
    let mut u = user();
    u.tab_to("After");
    u.key(Key::F6);
    assert_eq!(u.focused().as_deref(), Some("After"), "no toasts: F6 does nothing");
    add_action(&mut u, "Message deleted");
    u.key(Key::F6);
    u.settle();
    assert_eq!(u.focused_role(), Some(Role::Region));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Message deleted"));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Undo"));
    u.key(Key::F6);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("After"));
}

#[test]
fn escape_closes_the_focused_toast_and_focus_moves_on_then_back() {
    // RX "closes only the focused (non-topmost) toast on Escape"; RAC "should move focus to
    // remaining toast when a toast exits", "should restore focus when a toast exits".
    let mut u = user();
    u.tab_to("After");
    add_action(&mut u, "One");
    add_action(&mut u, "Two");
    u.key(Key::F6);
    u.tab();
    u.tab();
    u.tab();
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("One"), "the older, second toast");
    u.key(Key::Escape);
    u.settle();
    assert_eq!(names(&u), ["Two"]);
    assert_eq!(u.focused().as_deref(), Some("Two"), "focus moved to the toast left");
    u.key(Key::Escape);
    u.settle();
    assert!(names(&u).is_empty());
    assert_eq!(u.focused().as_deref(), Some("After"), "back where it was");
}

#[test]
fn escape_outside_the_toasts_is_left_alone() {
    let mut u = user();
    add_action(&mut u, "One");
    u.click("Menu");
    u.settle();
    assert!(u.state().popover);
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().popover, "the popover got the Escape");
    assert_eq!(names(&u), ["One"]);
}

#[test]
fn close_and_action_buttons_close_it() {
    // BU ToastClose "closes the toast when clicked"; S1 "closes toast on action"; RAC "should
    // support programmatically closing toasts".
    let mut u = user();
    add_action(&mut u, "Message deleted");
    u.settle();
    u.click("Undo");
    u.settle();
    assert_eq!(u.state().undone, 1);
    assert!(names(&u).is_empty());
    add_action(&mut u, "Two");
    u.settle();
    u.at("Close", Action::Click);
    assert!(names(&u).is_empty());
    add_action(&mut u, "Three");
    let key = u.state().toasts.keys()[0];
    let ctx = u.harness().ctx.clone();
    assert!(u.state_mut().toasts.close(&ctx, key));
    u.settle();
    assert!(names(&u).is_empty());
    assert_eq!(u.state().closed.len(), 2, "programmatic closes aren't reported as closed by the toast");
}

#[test]
fn closing_a_focused_toast_with_its_button_moves_focus_on() {
    // RAC "should move focus from the last toast to remaining toast".
    let mut u = user();
    u.tab_to("Before");
    add_action(&mut u, "One");
    add_action(&mut u, "Two");
    u.key(Key::F6);
    u.tab(); // Two
    u.tab(); // Undo
    u.tab(); // Close
    assert_eq!(u.focused().as_deref(), Some("Close"));
    u.key(Key::Enter);
    u.settle();
    assert_eq!(names(&u), ["One"]);
    assert_eq!(u.focused().as_deref(), Some("One"));
}

#[test]
fn a_press_on_a_toast_does_not_close_a_popover() {
    let mut u = user();
    add_action(&mut u, "One");
    u.click("Menu");
    u.settle();
    let c = u.rect("One").center();
    u.click_at(c);
    u.settle();
    assert!(u.state().popover);
}

#[test]
fn a_flood_of_toasts_stays_bounded_and_drains_in_order() {
    let mut u = user();
    move_to(&mut u, AWAY);
    for i in 0..60 {
        u.state_mut().add.push((format!("N{i}"), ToastOptions::default(), false));
        if i % 7 == 0 {
            u.frames(1);
        }
    }
    u.frames(1);
    assert_eq!(names(&u), ["N59", "N58", "N57"]);
    assert_eq!(u.state().toasts.keys().len(), 60);
    let mut seen = Vec::new();
    for _ in 0..200 {
        wait(&mut u, 1.0);
        assert!(names(&u).len() <= 3);
        seen.append(&mut u.state_mut().closed);
        if u.state().toasts.keys().is_empty() {
            break;
        }
    }
    assert_eq!(seen.len(), 60, "every toast closed once");
    let mut sorted = seen.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), 60);
}
