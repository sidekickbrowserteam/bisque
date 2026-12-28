//! A finger that scrolls the page presses nothing, though the control under it moves along with it.

use bisque_test::User;
use bisque_ui::core::PointerType;
use bisque_ui::{Button, Checkbox, Tabs};
use egui::{pos2, vec2, Event, PointerButton, Pos2, Vec2};
use egui_kittest::Harness;

struct S {
    /// How long the page is, below the controls.
    below: f32,
    offset: f32,
    presses: Vec<PointerType>,
    checked: bool,
    tab: Option<&'static str>,
}

const PAGE: S = S { below: 900.0, offset: 0.0, presses: Vec::new(), checked: false, tab: Some("One") };

fn page(ui: &mut egui::Ui, s: &mut S) {
    let big = |ui: &mut egui::Ui, text: &str| {
        ui.allocate_exact_size(vec2(120.0, 60.0), egui::Sense::hover());
        ui.label(text);
    };
    let out = egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        s.presses.extend(Button::new("Save").show(ui, |ui, _| big(ui, "Save")).pressed);
        Checkbox::new(&mut s.checked, "Agree").show(ui, |ui, _| big(ui, "Agree"));
        Tabs::new("Views", &mut s.tab).show(ui, |list, ui| {
            for name in ["One", "Two"] {
                list.tab(ui, name, name, false, |ui, _| big(ui, name));
            }
        });
        ui.allocate_exact_size(vec2(10.0, s.below), egui::Sense::hover());
    });
    s.offset = out.state.clamped_offset().y;
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(vec2(300.0, 420.0)).with_step_dt(1.0 / 60.0).build_ui_state(page, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

/// Down at `from`, up by `by` in steps, and lifted.
fn swipe(u: &mut User<'_, S>, from: Pos2, by: f32) {
    u.touch_down(from);
    for part in [0.25, 0.5, 0.75, 1.0] {
        u.touch_move(from - vec2(0.0, by * part));
    }
    u.touch_up(from - vec2(0.0, by));
}

#[test]
fn a_finger_that_scrolls_presses_nothing() {
    for (name, browser) in ["Save", "Agree", "Two"].into_iter().flat_map(|name| [(name, false), (name, true)]) {
        let mut u = user(PAGE);
        if browser {
            u.in_a_browser();
        }
        let from = u.rect(name).center();
        swipe(&mut u, from, 40.0);
        let s = u.state();
        assert!(s.offset > 25.0, "{name}: the page follows the finger: {}", s.offset);
        assert_eq!((s.presses.len(), s.checked, s.tab), (0, false, Some("One")), "{name}");
    }
}

#[test]
fn a_tap_presses_also_with_a_shaky_finger() {
    let mut u = user(PAGE);
    for name in ["Save", "Agree", "Two"] {
        let from = u.rect(name).center();
        swipe(&mut u, from, 4.0);
    }
    let s = u.state();
    assert_eq!((&s.presses[..], s.checked, s.tab), (&[PointerType::Touch][..], true, Some("Two")));
}

/// Nothing takes the finger there: it stays a press while it is over the control (React Aria `usePress`).
#[test]
fn on_a_page_that_does_not_scroll_a_moving_finger_still_presses() {
    let mut u = user(S { below: 1.0, ..PAGE });
    let from = u.rect("Save").center();
    swipe(&mut u, from, 20.0);
    assert_eq!(u.state().offset, 0.0);
    assert_eq!(u.state().presses, [PointerType::Touch]);
}

/// A press after one that scrolled is a press again, and a mouse is never taken for a finger.
#[test]
fn the_next_press_counts_again() {
    let mut u = user(PAGE);
    let from = u.rect("Save").center();
    swipe(&mut u, from, 40.0);
    // The page may still roll on for a moment.
    for _ in 0..240 {
        u.harness().step();
    }
    swipe(&mut u, from, -900.0);
    for _ in 0..240 {
        u.harness().step();
    }
    assert_eq!((u.state().offset, u.state().presses.len()), (0.0, 0));
    u.tap("Save");
    let at = u.rect("Save").center();
    u.press_at(at, PointerButton::Primary);
    u.release_at(at + vec2(0.0, 20.0), PointerButton::Primary);
    assert_eq!(u.state().presses, [PointerType::Touch, PointerType::Mouse]);
}

/// A slow frame: the whole move and the release come at once.
#[test]
fn also_when_the_moves_and_the_release_come_in_one_frame() {
    let mut u = user(PAGE);
    let from = u.rect("Save").center();
    u.touch_down(from);
    let to = from - Vec2::new(0.0, 25.0);
    let touch = |phase, pos| Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(1), phase, pos, force: None };
    let modifiers = egui::Modifiers::NONE;
    let up = Event::PointerButton { pos: to, button: PointerButton::Primary, pressed: false, modifiers };
    u.one_frame([touch(egui::TouchPhase::Move, to), Event::PointerMoved(to), touch(egui::TouchPhase::End, to), up, Event::PointerGone]);
    assert!(u.state().presses.is_empty());
    assert!(u.rect("Save").contains(pos2(to.x, to.y)), "it was lifted over the button");
}
