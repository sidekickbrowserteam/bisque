//! Tooltip: the reference tests that `tests/tooltip.rs` doesn't cover. Base UI (`TooltipRoot`,
//! `TooltipProvider`), Radix and React Spectrum (`TooltipTrigger.test.js`). Frames are 50 ms.

use bisque_core::tooltip::TooltipConfig;
use bisque_test::User;
use bisque_ui::{Button, Tooltip};
use egui::accesskit::Role;
use egui::{pos2, vec2, Event, Key, Pos2, Rect, Sense};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

type U = User<'static, S>;

#[derive(Default)]
struct S {
    /// The first trigger isn't there.
    gone: bool,
    /// The first trigger, or the tooltip of the button in the card, is disabled.
    disabled: bool,
    /// The first tooltip says why its trigger is disabled.
    why: bool,
    inner_disabled: bool,
    card_disabled: bool,
    /// Seconds before a tooltip opens; 0.6 if not set.
    delay: Option<f64>,
    scrolled: f32,
    shown: Vec<&'static str>,
    /// Every tooltip that opened, in order.
    opened: Vec<&'static str>,
    rects: Vec<(&'static str, Rect)>,
}

const CARD: Rect = Rect { min: Pos2::new(100.0, 200.0), max: Pos2::new(400.0, 300.0) };

fn tip(ui: &egui::Ui, s: &mut S, text: &'static str, trigger: &egui::Response, disabled: bool) {
    let config = TooltipConfig { delay: s.delay.unwrap_or(0.6), ..TooltipConfig::default() };
    let out = Tooltip::new(text).config(config).disabled(disabled).show(ui.ctx(), trigger, |ui, _| {
        ui.label(text);
    });
    if out.open {
        s.shown.push(text);
    }
    if matches!(out.change, Some(c) if format!("{c:?}") == "Opened") {
        s.opened.push(text);
    }
    if let Some(r) = out.rect {
        s.rects.push((text, r));
    }
}

fn button(ui: &mut egui::Ui, at: Rect, label: &str, disabled: bool) -> egui::Response {
    ui.scope_builder(egui::UiBuilder::new().max_rect(at).id_salt(label), |ui| Button::new(label).disabled(disabled).show(ui, |ui, _| ui.label(label)).response)
        .inner
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    s.shown.clear();
    s.rects.clear();
    let top = 100.0 - s.scrolled;
    if !s.gone {
        let r = button(ui, Rect::from_min_size(pos2(100.0, top), vec2(60.0, 20.0)), "One", s.disabled);
        if s.why {
            let out = Tooltip::new("First").on_disabled(true).show(ui.ctx(), &r, |ui, _| {
                ui.label("First");
            });
            if out.open {
                s.shown.push("First");
            }
        } else {
            tip(ui, s, "First", &r, false);
        }
    }
    let r = button(ui, Rect::from_min_size(pos2(200.0, top), vec2(60.0, 20.0)), "Two", false);
    tip(ui, s, "Second", &r, false);
    let r = button(ui, Rect::from_min_size(pos2(150.0, 230.0), vec2(60.0, 20.0)), "Edit", false);
    let off = s.inner_disabled;
    tip(ui, s, "Inner", &r, off);
    let card = ui.interact(CARD, egui::Id::unique("card"), Sense::hover());
    let off = s.card_disabled;
    tip(ui, s, "Outer", &card, off);
}

fn user(f: impl FnOnce(&mut S)) -> U {
    let mut s = S::default();
    f(&mut s);
    let h = Harness::builder().with_size(vec2(600.0, 400.0)).with_step_dt(0.05).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn to(u: &mut U, p: Pos2) {
    u.harness().event(Event::PointerMoved(p));
    u.frames(1);
}

fn over(u: &mut U, name: &str) {
    let p = u.rect(name).center();
    to(u, p);
}

/// A place of the card away from its button.
const PLAIN: Pos2 = pos2(350.0, 280.0);
const AWAY: Pos2 = pos2(590.0, 390.0);

#[test]
fn base_ui_a_trigger_that_goes_takes_its_tooltip_and_the_next_waits() {
    let mut u = user(|_| {});
    over(&mut u, "One");
    u.frames(13);
    assert_eq!(u.state().shown, ["First"]);
    u.state_mut().gone = true;
    u.frames(30);
    assert!(u.state().shown.is_empty());
    over(&mut u, "Two");
    u.frames(8);
    assert!(u.state().shown.is_empty(), "nothing was open for long: the full delay");
    u.frames(5);
    assert_eq!(u.state().shown, ["Second"]);
}

#[test]
fn base_ui_a_trigger_that_comes_back_does_not_bring_its_tooltip() {
    let mut u = user(|_| {});
    over(&mut u, "One");
    u.frames(13);
    u.state_mut().gone = true;
    u.frames(3);
    to(&mut u, AWAY);
    u.state_mut().gone = false;
    u.frames(1);
    assert_eq!(u.state().opened, ["First"]);
    assert!(u.state().shown.is_empty());
    u.frames(20);
    assert!(u.state().shown.is_empty());
}

#[test]
fn base_ui_one_open_by_focus_goes_with_its_trigger() {
    let mut u = user(|_| {});
    u.tab_to("One");
    assert_eq!(u.state().shown, ["First"]);
    u.state_mut().gone = true;
    u.frames(20);
    assert!(u.state().shown.is_empty());
    over(&mut u, "Two");
    u.frames(8);
    assert!(u.state().shown.is_empty());
}

#[test]
fn base_ui_of_nested_triggers_only_the_inner_opens() {
    let mut u = user(|_| {});
    over(&mut u, "Edit");
    u.frames(60);
    assert_eq!((u.state().shown.as_slice(), u.state().opened.as_slice()), (&["Inner"][..], &["Inner"][..]), "opened once, no flicker");
}

#[test]
fn base_ui_from_a_nested_trigger_to_its_parent_and_back() {
    let mut u = user(|_| {});
    to(&mut u, PLAIN);
    u.frames(13);
    assert_eq!(u.state().shown, ["Outer"]);
    over(&mut u, "Edit");
    u.frames(2);
    assert_eq!(u.state().shown, ["Inner"], "at once, and the outer closes");
    to(&mut u, PLAIN);
    u.frames(2);
    assert_eq!(u.state().shown, ["Outer"]);
    u.frames(40);
    assert_eq!(u.state().opened, ["Outer", "Inner", "Outer"]);
    to(&mut u, AWAY);
    u.frames(2);
    assert!(u.state().shown.is_empty());
}

#[test]
fn base_ui_a_nested_trigger_reached_before_the_delay_ends_cancels_the_outer() {
    let mut u = user(|_| {});
    to(&mut u, PLAIN);
    u.frames(8);
    over(&mut u, "Edit");
    u.frames(8);
    assert!(u.state().opened.is_empty(), "each has its own delay");
    u.frames(6);
    assert_eq!(u.state().opened, ["Inner"]);
    // And back: the parent's delay starts anew after the group has cooled down.
    to(&mut u, AWAY);
    u.frames(20);
    over(&mut u, "Edit");
    u.frames(6);
    to(&mut u, PLAIN);
    u.frames(8);
    assert_eq!(u.state().opened, ["Inner"]);
    u.frames(6);
    assert_eq!(u.state().opened, ["Inner", "Outer"]);
}

#[test]
fn base_ui_a_nested_trigger_without_a_tooltip_leaves_it_to_the_parent() {
    let mut u = user(|s| s.inner_disabled = true);
    over(&mut u, "Edit");
    u.frames(14);
    assert_eq!(u.state().shown, ["Outer"]);
}

#[test]
fn base_ui_hovering_a_disabled_neighbour_closes_it() {
    let mut u = user(|s| s.disabled = true);
    over(&mut u, "Two");
    u.frames(14);
    assert_eq!(u.state().shown, ["Second"]);
    over(&mut u, "One");
    u.frames(20);
    assert!(u.state().shown.is_empty());
}

#[test]
fn base_ui_one_open_by_focus_follows_a_trigger_that_scrolls() {
    let mut u = user(|_| {});
    u.tab_to("One");
    let before = u.state().rects[0].1;
    u.state_mut().scrolled = 30.0;
    u.frames(3);
    let after = u.state().rects[0].1;
    assert!((before.top() - after.top() - 30.0).abs() < 1.0, "{before:?} {after:?}");
}

#[test]
fn base_ui_once_a_click_closed_it_hovering_anew_opens_it() {
    let mut u = user(|_| {});
    over(&mut u, "One");
    u.frames(13);
    u.click("One");
    u.frames(30);
    assert!(u.state().shown.is_empty(), "still there: it stays closed");
    to(&mut u, AWAY);
    u.frames(20);
    over(&mut u, "One");
    u.frames(13);
    assert_eq!(u.state().shown, ["First"]);
}

#[test]
fn spectrum_leaving_while_it_warms_up_starts_the_delay_anew() {
    let mut u = user(|_| {});
    for _ in 0..4 {
        over(&mut u, "One");
        u.frames(8);
        to(&mut u, AWAY);
        u.frames(2);
    }
    assert!(u.state().opened.is_empty());
    // Focus opens at once, also while a delay runs.
    over(&mut u, "One");
    u.frames(3);
    u.tab_to("One");
    assert_eq!(u.state().shown, ["First"]);
    u.key(Key::Escape);
    assert!(u.state().shown.is_empty());
}

fn description(u: &U, name: &str) -> Option<String> {
    u.find(name).accesskit_node().data().description().map(str::to_owned)
}

#[test]
fn ariakit_a_disabled_button_says_why_if_asked_to() {
    let mut u = user(|s| (s.disabled, s.why) = (true, true));
    assert_eq!(description(&u, "One").as_deref(), Some("First"), "readable without a pointer");
    over(&mut u, "One");
    u.frames(8);
    assert!(u.state().shown.is_empty(), "after the usual delay");
    u.frames(5);
    assert_eq!(u.state().shown, ["First"]);
    assert_eq!(description(&u, "One").as_deref(), Some("First"), "said once");
    assert!(u.find("One").accesskit_node().is_disabled());
    u.state_mut().why = false;
    u.frames(2);
    assert!(u.state().shown.is_empty(), "not unless asked");
    assert_eq!(description(&u, "One"), None);
}

#[test]
fn ariakit_an_enabled_button_is_described_only_while_the_tooltip_shows() {
    let mut u = user(|s| s.why = true);
    assert_eq!(description(&u, "One"), None);
    u.tab_to("One");
    assert_eq!(description(&u, "One").as_deref(), Some("First"));
    assert_eq!(u.get_by_role(Role::Tooltip).accesskit_node().label().as_deref(), Some("First"));
}

#[test]
fn base_ui_coming_back_to_the_window_does_not_reopen_it() {
    let mut u = user(|_| {});
    for escape in [true, false] {
        u.tab_to("Two");
        u.tab_to("One");
        assert_eq!(u.state().shown, ["First"]);
        if escape {
            u.key(Key::Escape);
        }
        let before = u.state().opened.len();
        u.harness().event(Event::WindowFocused(false));
        u.frames(3);
        assert!(u.state().shown.is_empty());
        u.harness().event(Event::WindowFocused(true));
        u.frames(20);
        assert_eq!((u.state().shown.len(), u.state().opened.len()), (0, before), "escape: {escape}");
    }
}

#[test]
fn ariakit_a_key_after_a_click_does_not_open_it() {
    // The key makes the focus visible, but the focus came with the click.
    for key in [Key::Escape, Key::ArrowDown] {
        let mut u = user(|_| {});
        u.click("One");
        to(&mut u, AWAY);
        u.frames(5);
        u.key(key);
        u.frames(5);
        assert!(u.state().opened.is_empty(), "{key:?}");
    }
}

#[test]
fn react_aria_without_a_delay_it_opens_at_once() {
    let mut u = user(|s| s.delay = Some(0.0));
    over(&mut u, "One");
    u.frames(1);
    assert_eq!(u.state().shown, ["First"]);
    // Nested, and the outer one disabled.
    u.state_mut().card_disabled = true;
    over(&mut u, "Edit");
    u.frames(1);
    assert_eq!(u.state().shown, ["Inner"]);
    to(&mut u, PLAIN);
    u.frames(20);
    assert!(u.state().shown.is_empty());
}

#[test]
fn ariakit_one_open_by_focus_stays_while_the_pointer_moves_elsewhere() {
    let mut u = user(|_| {});
    u.tab_to("One");
    for x in [500.0, 520.0, 590.0] {
        to(&mut u, pos2(x, 380.0));
        u.frames(5);
        assert_eq!(u.state().shown, ["First"]);
    }
}

#[test]
fn ariakit_it_stays_while_its_trigger_is_partly_visible() {
    let mut u = user(|_| {});
    u.tab_to("One");
    u.state_mut().scrolled = 110.0;
    u.frames(5);
    assert_eq!(u.state().shown, ["First"], "half of it is in view");
    u.state_mut().scrolled = 130.0;
    u.frames(5);
    assert!(u.state().shown.is_empty());
}

#[test]
fn base_ui_the_next_opens_at_once_also_when_the_last_trigger_went() {
    let mut u = user(|_| {});
    over(&mut u, "One");
    u.frames(13);
    to(&mut u, AWAY);
    u.frames(1);
    u.state_mut().gone = true;
    u.frames(2);
    over(&mut u, "Two");
    u.frames(1);
    assert_eq!(u.state().shown, ["Second"], "it had closed by itself: the group is still warm");
}

#[test]
fn base_ui_a_mouse_opens_it_after_a_finger_was_there() {
    let mut u = user(|_| {});
    u.tap("One");
    u.frames(20);
    assert!(u.state().opened.is_empty());
    to(&mut u, AWAY);
    over(&mut u, "One");
    u.frames(13);
    assert_eq!(u.state().shown, ["First"]);
}

#[test]
fn a_trigger_that_comes_back_under_the_pointer_waits_its_delay_anew() {
    let mut u = user(|_| {});
    over(&mut u, "One");
    u.frames(8);
    u.state_mut().gone = true;
    u.frames(8);
    u.state_mut().gone = false;
    u.frames(6);
    assert!(u.state().opened.is_empty(), "it was only hovered for 300 ms");
    u.frames(8);
    assert_eq!(u.state().shown, ["First"]);
}

#[test]
fn after_a_click_the_keyboard_opens_it_again_once_the_focus_comes_back() {
    let mut u = user(|_| {});
    u.click("One");
    to(&mut u, AWAY);
    u.tab();
    assert_ne!(u.focused().as_deref(), Some("One"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("One"));
    assert_eq!(u.state().shown, ["First"]);
}
