//! HoverCard: Radix `hover-card.test.tsx`, Base UI `PreviewCard*.test.tsx`, Ariakit
//! `hovercard-*`, WCAG 1.4.13. Frames are 50 ms.

use bisque_test::User;
use bisque_ui::core::position::Placement;
use bisque_ui::{Button, HoverCard, Link};
use egui::accesskit::Role;
use egui::{pos2, vec2, Event, Key, PointerButton, Pos2, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

type U = User<'static, S>;

#[derive(Default)]
struct S {
    disabled: bool,
    gone: bool,
    empty: bool,
    scrolled: f32,
    animation: f32,
    open: Vec<&'static str>,
    opened: Vec<&'static str>,
    closed: usize,
    pressed: Vec<&'static str>,
    cards: Vec<(&'static str, Rect)>,
}

fn at(ui: &mut egui::Ui, pos: Pos2, name: &'static str) -> egui::Response {
    let r = Rect::from_min_size(pos, vec2(80.0, 20.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(r).id_salt(name), |ui| {
        Link::new(name).show(ui, |ui, _| {
            ui.set_width(70.0);
            ui.label(name)
        })
    })
    .inner
    .response
}

fn press(ui: &mut egui::Ui, s: &mut S, name: &'static str) {
    if Button::new(name).show(ui, |ui, _| ui.label(name)).pressed.is_some() {
        s.pressed.push(name);
    }
}

fn note<R>(s: &mut S, name: &'static str, out: &bisque_ui::HoverCardOutput<R>) {
    if out.open {
        s.open.push(name);
    }
    if out.opened {
        s.opened.push(name);
    }
    s.closed += usize::from(out.closed);
    if let Some(r) = out.rect {
        s.cards.push((name, r));
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    s.open.clear();
    s.cards.clear();
    let ctx = ui.ctx().clone();
    let y = 100.0 - s.scrolled;
    ui.put(Rect::from_min_size(pos2(20.0, y), vec2(60.0, 20.0)), |ui: &mut egui::Ui| Button::new("Before").show(ui, |ui, _| ui.label("Before")).response);
    if !s.gone {
        let ada = at(ui, pos2(100.0, y), "Ada");
        let out = HoverCard::new("About Ada").disabled(s.disabled).animation(s.animation).show(&ctx, &ada, |ui, _| {
            ui.set_min_size(vec2(220.0, 80.0));
            ui.label("Wrote the first program.");
            if s.empty {
                return;
            }
            press(ui, s, "Follow");
            let team = Link::new("Team").show(ui, |ui, _| ui.label("Team")).response;
            let out = HoverCard::new("About the team").placement(Placement::RIGHT, 6.0).show(&ctx, &team, |ui, _| {
                ui.set_min_size(vec2(100.0, 60.0));
                press(ui, s, "Join");
            });
            note(s, "Team", &out);
        });
        note(s, "Ada", &out);
    }
    // Below Ada and on the way to her card's far corner.
    let bob = at(ui, pos2(180.0, y), "Bob");
    let out = HoverCard::new("About Bob").show(&ctx, &bob, |ui, _| {
        ui.set_min_size(vec2(100.0, 60.0));
        ui.label("Builds.");
    });
    note(s, "Bob", &out);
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

fn open(u: &mut U, name: &'static str) {
    over(u, name);
    u.frames(14);
    assert!(u.state().open.contains(&name), "{:?}", u.state().open);
}

fn card(u: &U, name: &str) -> Rect {
    u.state().cards.iter().find(|c| c.0 == name).expect("card").1
}

const AWAY: Pos2 = pos2(590.0, 390.0);

#[test]
fn base_ui_hover_opens_it_after_600_ms_and_leaving_closes_it_after_300() {
    let mut u = user(|_| {});
    over(&mut u, "Ada");
    u.frames(10);
    assert!(u.state().open.is_empty(), "not after 500 ms");
    u.frames(3);
    assert_eq!(u.state().open, ["Ada"]);
    to(&mut u, AWAY);
    u.frames(4);
    assert_eq!(u.state().open, ["Ada"], "not after 200 ms");
    u.frames(4);
    assert!(u.state().open.is_empty());
    assert_eq!((u.state().opened.len(), u.state().closed), (1, 1));
}

#[test]
fn radix_leaving_before_the_delay_or_sweeping_across_opens_nothing() {
    let mut u = user(|_| {});
    for _ in 0..3 {
        over(&mut u, "Ada");
        u.frames(8);
        over(&mut u, "Bob");
        u.frames(8);
    }
    to(&mut u, AWAY);
    u.frames(20);
    assert!(u.state().opened.is_empty());
}

#[test]
fn ariakit_a_pointer_that_quickly_returns_keeps_it() {
    let mut u = user(|_| {});
    open(&mut u, "Ada");
    for back in ["Ada", "Follow"] {
        to(&mut u, AWAY);
        u.frames(3);
        over(&mut u, back);
        u.frames(12);
        assert_eq!(u.state().open, ["Ada"], "{back}");
    }
    assert_eq!(u.state().opened.len(), 1);
}

#[test]
fn ariakit_the_way_to_the_card_leads_across_another_trigger() {
    let mut u = user(|_| {});
    open(&mut u, "Ada");
    let (from, end) = (u.rect("Ada").right_top() + vec2(-1.0, 6.0), card(&u, "Ada").right_top() + vec2(-3.0, 6.0));
    to(&mut u, from);
    let mut crossed = false;
    for i in 1..=8 {
        let p = from + (end - from) * (i as f32 / 8.0);
        crossed |= u.rect("Bob").contains(p);
        to(&mut u, p);
        assert_eq!(u.state().open, ["Ada"], "{p:?}");
    }
    assert!(crossed, "the test's way must cross Bob: {from:?} {end:?} {:?}", u.rect("Bob"));
    u.frames(20);
    assert_eq!(u.state().opened, ["Ada"]);
}

#[test]
fn base_ui_going_on_to_another_trigger_opens_its_card_at_once() {
    let mut u = user(|_| {});
    open(&mut u, "Ada");
    let above = u.rect("Bob").center_top() + vec2(20.0, -30.0);
    to(&mut u, above);
    u.frames(2);
    over(&mut u, "Bob");
    // It is on the way to Ada's card: once the pointer rests there, it is meant.
    u.frames(6);
    assert_eq!(u.state().open, ["Bob"], "one at a time, and before its own delay");
    // Once it has closed, the delay counts again.
    to(&mut u, AWAY);
    u.frames(20);
    over(&mut u, "Ada");
    u.frames(8);
    assert!(u.state().open.is_empty());
}

/// Every frame counts: looking only once a card has settled doesn't show two that met for a frame.
#[test]
fn never_two_in_a_frame_going_to_and_fro() {
    let mut u = user(|_| {});
    let above = u.rect("Bob").center_top() + vec2(20.0, -30.0);
    for round in 0..3 {
        for name in ["Ada", "Bob"] {
            let mut shown = false;
            to(&mut u, above);
            u.frames(2);
            over(&mut u, name);
            for frame in 0..14 {
                let (open, cards) = (u.state().open.clone(), u.state().cards.len());
                assert!(open.len() <= 1 && cards <= 1, "round {round}, to {name}, frame {frame}: {open:?}, {cards} drawn");
                shown |= open == [name];
                u.frames(1);
            }
            assert!(shown, "round {round}: {name} opens");
        }
    }
}

#[test]
fn base_ui_focus_opens_it_after_the_delay_and_leaving_closes_it() {
    let mut u = user(|_| {});
    u.tab_to("Ada");
    assert!(u.state().open.is_empty());
    u.frames(14);
    assert_eq!(u.state().open, ["Ada"]);
    assert_eq!(u.focused().as_deref(), Some("Ada"), "the focus doesn't move");
    u.shift_tab();
    u.frames(2);
    assert!(u.state().open.is_empty());
    assert_eq!(u.focused().as_deref(), Some("Before"));
    // Focus that a click brought opens nothing, nor does a key after it.
    let mut u = user(|_| {});
    u.click("Ada");
    to(&mut u, AWAY);
    u.key(Key::ArrowDown);
    u.frames(20);
    assert!(u.state().opened.is_empty());
}

#[test]
fn ariakit_tab_goes_into_the_card_and_on_from_its_trigger() {
    let mut u = user(|_| {});
    u.tab_to("Ada");
    u.frames(14);
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Follow"));
    u.frames(20);
    assert_eq!(u.state().open, ["Ada"], "it stays while the focus is inside");
    // Back to the trigger closes it, and it doesn't come back by itself.
    u.shift_tab();
    u.frames(20);
    assert_eq!(u.focused().as_deref(), Some("Ada"));
    assert!(u.state().open.is_empty());
    // In again, and out at the end.
    u.shift_tab();
    u.tab();
    u.frames(14);
    u.tab();
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Team"));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Bob"));
    u.frames(3);
    assert!(!u.state().open.contains(&"Ada"));
}

#[test]
fn tab_out_of_one_the_pointer_opened_goes_on_from_its_trigger_not_from_the_focus_before() {
    let mut u = user(|_| {});
    u.tab_to("Before");
    open(&mut u, "Ada");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Ada"));
    for name in ["Follow", "Team", "Bob"] {
        u.tab();
        assert_eq!(u.focused().as_deref(), Some(name));
    }
}

#[test]
fn ariakit_with_nothing_to_focus_in_it_tab_goes_on() {
    let mut u = user(|s| s.empty = true);
    u.tab_to("Ada");
    u.frames(14);
    assert_eq!(u.state().open, ["Ada"]);
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Bob"));
}

#[test]
fn ariakit_a_click_in_the_card_keeps_it_while_the_focus_is_there() {
    let mut u = user(|_| {});
    open(&mut u, "Ada");
    u.click("Follow");
    assert_eq!(u.state().pressed, ["Follow"]);
    to(&mut u, AWAY);
    u.frames(20);
    assert_eq!(u.state().open, ["Ada"]);
    u.key(Key::Escape);
    u.frames(2);
    assert!(u.state().open.is_empty());
    assert_eq!(u.focused().as_deref(), Some("Ada"));
    u.frames(20);
    assert!(u.state().open.is_empty(), "and stays closed");
}

#[test]
fn ariakit_escape_closes_it_until_the_pointer_has_left() {
    let mut u = user(|_| {});
    open(&mut u, "Ada");
    u.key(Key::Escape);
    u.frames(2);
    assert!(u.state().open.is_empty());
    assert_eq!(u.focused(), None, "it doesn't move the focus");
    let p = u.rect("Ada").left_top();
    for i in 1..4 {
        to(&mut u, p + vec2(4.0 * i as f32, 5.0));
        u.frames(8);
    }
    assert_eq!(u.state().opened.len(), 1);
    to(&mut u, AWAY);
    u.frames(2);
    open(&mut u, "Ada");
}

#[test]
fn ariakit_a_press_on_the_trigger_leaves_it_open_and_one_outside_closes_it() {
    let mut u = user(|_| {});
    open(&mut u, "Ada");
    u.click("Ada");
    u.frames(20);
    assert_eq!(u.state().open, ["Ada"]);
    // A press that starts in it and ends outside closes nothing while it is held.
    let p = u.rect("Follow").center();
    u.press_at(p, PointerButton::Primary);
    u.release_at(p, PointerButton::Primary);
    assert_eq!(u.state().open, ["Ada"]);
    u.click_at(AWAY);
    u.frames(2);
    assert!(u.state().open.is_empty());
}

#[test]
fn ariakit_a_drag_that_starts_in_it_keeps_it_until_it_ends() {
    let mut u = user(|_| {});
    open(&mut u, "Ada");
    let grip = card(&u, "Ada").right_bottom() - vec2(12.0, 12.0);
    to(&mut u, grip);
    u.press_at(grip, PointerButton::Primary);
    to(&mut u, AWAY);
    u.frames(20);
    assert_eq!(u.state().open, ["Ada"]);
    u.release_at(AWAY, PointerButton::Primary);
    u.frames(20);
    assert!(u.state().open.is_empty());
}

#[test]
fn a_finger_never_opens_it() {
    let mut u = user(|_| {});
    let p = u.rect("Ada").center();
    u.touch_down(p);
    u.frames(20);
    u.touch_up(p);
    u.frames(20);
    assert!(u.state().opened.is_empty());
}

#[test]
fn base_ui_a_card_in_a_card_keeps_the_outer_one() {
    let mut u = user(|_| {});
    open(&mut u, "Ada");
    over(&mut u, "Follow");
    over(&mut u, "Team");
    u.frames(14);
    assert_eq!(u.state().open, ["Team", "Ada"]);
    over(&mut u, "Join");
    u.frames(20);
    assert_eq!(u.state().open, ["Team", "Ada"], "the pointer is in the inner card");
    u.click("Join");
    assert_eq!(u.state().pressed, ["Join"]);
    u.key(Key::Escape);
    u.frames(2);
    assert_eq!(u.state().open, ["Ada"], "one Escape, one card");
    u.key(Key::Escape);
    u.frames(2);
    assert!(u.state().open.is_empty());
    // Leaving both closes both.
    to(&mut u, AWAY);
    u.frames(2);
    open(&mut u, "Ada");
    over(&mut u, "Team");
    u.frames(14);
    to(&mut u, AWAY);
    u.frames(20);
    assert!(u.state().open.is_empty());
}

#[test]
fn base_ui_a_trigger_that_goes_or_is_disabled_takes_it_along() {
    let mut u = user(|_| {});
    open(&mut u, "Ada");
    u.state_mut().disabled = true;
    u.frames(2);
    assert!(u.state().open.is_empty());
    u.state_mut().disabled = false;
    u.frames(20);
    assert!(u.state().open.is_empty(), "the pointer must come anew");
    to(&mut u, AWAY);
    open(&mut u, "Ada");
    u.state_mut().gone = true;
    u.frames(2);
    assert!(u.query_by_role(Role::Dialog).is_none());
    over(&mut u, "Bob");
    u.frames(8);
    assert!(u.state().open.is_empty(), "the full delay");
    to(&mut u, AWAY);
    u.state_mut().gone = false;
    u.frames(20);
    assert!(u.state().open.is_empty());
}

#[test]
fn ariakit_it_goes_when_its_trigger_is_scrolled_away() {
    let mut u = user(|_| {});
    u.tab_to("Ada");
    u.frames(14);
    let before = card(&u, "Ada");
    u.state_mut().scrolled = 30.0;
    u.frames(3);
    assert!((before.top() - card(&u, "Ada").top() - 30.0).abs() < 1.0, "it follows");
    u.state_mut().scrolled = 200.0;
    u.frames(3);
    assert!(u.state().open.is_empty());
}

#[test]
fn base_ui_leaving_the_window_and_coming_back_opens_nothing() {
    let mut u = user(|_| {});
    u.tab_to("Ada");
    u.frames(14);
    u.key(Key::Escape);
    u.blur_window();
    u.frames(3);
    u.focus_window();
    u.frames(20);
    assert_eq!((u.state().opened.len(), u.state().open.len()), (1, 0));
}

#[test]
fn it_is_a_named_dialog_that_its_trigger_controls() {
    let mut u = user(|_| {});
    assert!(u.find("Ada").accesskit_node().data().controls().is_empty());
    open(&mut u, "Ada");
    let node = u.get_by_role(Role::Dialog).accesskit_node();
    assert_eq!(node.label().as_deref(), Some("About Ada"));
    assert!(!node.data().is_modal());
    assert_eq!(u.find("Ada").accesskit_node().data().controls(), [node.locate().0]);
}

#[test]
fn it_animates_out_and_comes_back_meanwhile() {
    let mut u = user(|s| s.animation = 1.0);
    open(&mut u, "Ada");
    u.frames(20);
    u.key(Key::Escape);
    assert!(u.state().open.is_empty() && !u.state().cards.is_empty(), "still drawn");
    to(&mut u, AWAY);
    assert!(!u.state().cards.is_empty(), "still drawn");
    open(&mut u, "Ada");
    u.frames(20);
    to(&mut u, AWAY);
    u.frames(40);
    assert!(u.state().open.is_empty() && u.state().cards.is_empty());
}

#[test]
fn a_storm_of_input_leaves_at_most_one_card_per_layer() {
    let mut u = user(|_| {});
    let mut seed = 7_u32;
    let mut next = |n: u32| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (seed >> 16) % n
    };
    for step in 0..1500 {
        match next(9) {
            0..=3 => {
                let p = pos2(next(600) as f32, next(300) as f32);
                to(&mut u, p);
            }
            4 => over(&mut u, if next(2) == 0 { "Bob" } else { "Before" }),
            5 => u.tab(),
            6 => u.key(Key::Escape),
            7 => {
                let n = next(20) as usize;
                u.frames(n);
            }
            _ => {
                let p = pos2(80.0 + next(200) as f32, 90.0 + next(120) as f32);
                u.click_at(p);
            }
        }
        let open = &u.state().open;
        assert!(!(open.contains(&"Ada") && open.contains(&"Bob")), "step {step}: {open:?}");
        assert!(!open.contains(&"Team") || open.contains(&"Ada"), "step {step}: {open:?}");
    }
    u.key(Key::Escape);
    u.key(Key::Escape);
    to(&mut u, AWAY);
    u.frames(30);
    assert!(u.state().open.is_empty());
}

#[test]
fn one_held_by_the_pointer_stays_while_the_focus_moves_on_the_page() {
    let mut u = user(|_| {});
    open(&mut u, "Ada");
    u.at("Before", egui::accesskit::Action::Focus);
    u.frames(3);
    assert_eq!(u.state().open, ["Ada"]);
}

#[test]
fn base_ui_a_trigger_that_comes_back_starts_closed() {
    let mut u = user(|_| {});
    open(&mut u, "Ada");
    u.state_mut().gone = true;
    u.frames(3);
    to(&mut u, AWAY);
    u.state_mut().gone = false;
    u.frames(1);
    assert!(u.state().open.is_empty());
}

#[test]
fn ariakit_a_drag_that_starts_on_the_trigger_does_not_keep_it() {
    let mut u = user(|_| {});
    open(&mut u, "Ada");
    let p = u.rect("Ada").center();
    u.press_at(p, PointerButton::Primary);
    to(&mut u, AWAY);
    u.frames(20);
    assert!(u.state().open.is_empty());
}

#[test]
fn base_ui_the_focus_in_a_card_in_a_card_keeps_both() {
    let mut u = user(|_| {});
    u.tab_to("Ada");
    u.frames(14);
    u.tab_to("Team");
    u.frames(14);
    assert_eq!(u.state().open, ["Team", "Ada"]);
    u.tab();
    u.frames(20);
    assert_eq!(u.focused().as_deref(), Some("Join"));
    assert_eq!(u.state().open, ["Team", "Ada"]);
    u.key(Key::Escape);
    u.frames(3);
    assert_eq!(u.state().open, ["Ada"]);
    assert_eq!(u.focused().as_deref(), Some("Team"));
}

#[test]
fn tab_from_the_end_of_a_card_in_a_card_goes_on_from_the_outer_trigger() {
    let mut u = user(|_| {});
    u.tab_to("Ada");
    u.frames(14);
    u.tab_to("Team");
    u.frames(14);
    u.tab();
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Join"));
    u.tab();
    u.frames(5);
    assert_eq!(u.focused().as_deref(), Some("Bob"));
    // The focus is on the next trigger, whose card follows at once.
    assert_eq!(u.state().open, ["Bob"]);
}

/// Its text takes no focus: egui drops the focus on such a press, and the card was open for the focus.
/// (Ariakit and Base UI focus the card; Radix keeps it open while it is pressed and under the pointer.)
#[test]
fn radix_a_press_on_text_in_a_card_the_focus_opened_keeps_it_until_the_pointer_leaves() {
    // The focus on the trigger, or in the card.
    for inside in [false, true] {
        let pressed = || {
            let mut u = user(|_| {});
            u.tab_to("Ada");
            u.frames(20);
            if inside {
                u.tab();
                assert_eq!(u.focused().as_deref(), Some("Follow"));
            }
            let text = u.query_all_by_label("Wrote the first program.").next().unwrap().rect().center();
            u.click_at(text);
            u.frames(20);
            assert_eq!((u.state().open.as_slice(), u.focused()), (&["Ada"][..], None), "inside {inside}");
            assert!(!u.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay.is_zero(), "inside {inside}: asks for frames for ever");
            u
        };
        // Leaving closes it after the delay, coming back meanwhile keeps it.
        let mut u = pressed();
        let c = card(&u, "Ada");
        to(&mut u, AWAY);
        u.frames(3);
        assert_eq!(u.state().open, ["Ada"], "inside {inside}");
        to(&mut u, c.center());
        u.frames(20);
        assert_eq!(u.state().open, ["Ada"], "inside {inside}");
        to(&mut u, AWAY);
        // Without input: it asks for the frame itself.
        u.settle();
        u.frames(8);
        assert!(u.state().open.is_empty(), "inside {inside}");
        // It was one press: the next time the focus opens and closes it as ever.
        u.tab_to("Ada");
        u.frames(20);
        assert_eq!(u.state().open, ["Ada"], "inside {inside}");
        u.at("Before", egui::accesskit::Action::Focus);
        u.frames(2);
        assert!(u.state().open.is_empty(), "inside {inside}");

        let mut u = pressed();
        u.key(Key::Escape);
        u.frames(2);
        assert!(u.state().open.is_empty(), "inside {inside}");
        u.frames(20);
        assert!(u.state().open.is_empty(), "inside {inside}: and stays closed");

        let mut u = pressed();
        u.click_at(AWAY);
        u.frames(2);
        assert!(u.state().open.is_empty(), "inside {inside}: a press outside");

        let mut u = pressed();
        u.state_mut().disabled = true;
        u.frames(2);
        u.state_mut().disabled = false;
        u.frames(2);
        assert!(u.state().open.is_empty(), "inside {inside}: disabled meanwhile");
    }
}

/// A finger that is lifted is not a pointer that leaves.
#[test]
fn a_finger_on_text_in_a_card_keeps_it_until_a_press_outside() {
    let mut u = user(|_| {});
    u.tab_to("Ada");
    u.frames(20);
    let text = u.query_all_by_label("Wrote the first program.").next().unwrap().rect().center();
    u.tap_at(text);
    u.frames(40);
    assert_eq!((u.state().open.as_slice(), u.focused()), (&["Ada"][..], None));
    u.tap_at(AWAY);
    u.frames(20);
    assert!(u.state().open.is_empty());
}
