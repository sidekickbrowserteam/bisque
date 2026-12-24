//! The test kit against real widgets: the user-event driver's own behaviour, and the virtual
//! screen reader battle-tested (a random storm with it listening every frame, and its cost on a
//! big tree).

use std::time::{Duration, Instant};

use bisque_test::{sr, User};
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Button, Combobox, Item, Overlay};
use egui::accesskit::{Action, Role};
use egui::{Key, Pos2};
use egui_kittest::kittest::NodeT;
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    items: Vec<Item<usize>>,
    selected: Option<usize>,
    dialog: bool,
    popover: bool,
    presses: Vec<String>,
    twins: bool,
}

fn button(ui: &mut egui::Ui, s: &mut S, label: &str) -> egui::Response {
    let out = Button::new(label).show(ui, |ui, _| {
        egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(label));
    });
    if out.pressed.is_some() {
        s.presses.push(label.to_owned());
    }
    out.response
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    let ctx = ui.ctx().clone();
    let more = ui
        .horizontal(|ui| {
            if button(ui, s, "Open").clicked() || s.presses.last().is_some_and(|p| p == "Open") && !s.dialog {
                s.dialog = true;
                s.presses.retain(|p| p != "Open");
            }
            let more = button(ui, s, "More");
            if s.presses.last().is_some_and(|p| p == "More") {
                s.popover = !s.popover;
                s.presses.pop();
            }
            if s.twins {
                button(ui, s, "Twin");
                button(ui, s, "Twin");
            }
            more
        })
        .inner;
    let items = std::mem::take(&mut s.items);
    Combobox::new("Item", &items, &mut s.selected).show(ui, &mut Wireframe);
    s.items = items;
    ui.add_space(150.0);
    let mut open = s.dialog;
    Overlay::dialog("d", &mut open).label("Dialog").show(&ctx, |ui, _| {
        button(ui, s, "One");
        if button(ui, s, "Done").clicked() || s.presses.last().is_some_and(|p| p == "Done") {
            s.dialog = false;
        }
    });
    s.dialog &= open;
    let mut open = s.popover;
    Overlay::popover("p", &mut open).label("Menu").trigger(&more).show(&ctx, |ui, _| {
        button(ui, s, "Copy");
    });
    s.popover = open;
}

fn user(n: usize) -> User<'static, S> {
    let items = (0..n).map(|i| Item::new(i, format!("Item {i:05}")).disabled(i % 97 == 50)).collect();
    let h = Harness::builder().with_size(egui::vec2(500.0, 500.0)).build_ui_state(scene, S { items, ..S::default() });
    bisque_ui::install(&h.ctx);
    User::new(h)
}

// --- the driver ----------------------------------------------------------------------------------

#[test]
fn controls_are_found_by_name_and_their_text_is_not_a_second_match() {
    let mut u = user(3);
    u.click("More");
    assert!(u.state().popover, "the button, not its inner label, was found and clicked");
}

#[test]
#[should_panic(expected = "2 nodes are named \"Twin\" (expected one control)")]
fn an_ambiguous_name_fails_with_the_candidates() {
    let mut u = user(3);
    u.state_mut().twins = true;
    u.settle();
    u.click("Twin");
}

#[test]
#[should_panic(expected = "0 nodes are named \"Nope\"")]
fn a_missing_name_fails_with_the_tree() {
    let mut u = user(3);
    u.click("Nope");
}

#[test]
#[should_panic(expected = "couldn't Tab to \"Copy\"")]
fn tab_to_something_unreachable_fails_instead_of_looping() {
    let mut u = user(3);
    u.tab_to("Copy");
}

#[test]
fn a_held_arrow_with_repeats_walks_the_list() {
    let mut u = user(50);
    u.tab_to("Item");
    u.key(Key::ArrowDown);
    u.spoken();
    u.hold(Key::ArrowDown, 5);
    u.let_go(Key::ArrowDown);
    let said = u.spoken();
    assert_eq!(said.len(), 6, "the press and five repeats each move one option: {said:?}");
    assert_eq!(said.last().map(String::as_str), Some("Item 00006, option, 7 of 50"));
}

#[test]
fn a_tap_outside_closes_a_popover_on_the_tap() {
    let mut u = user(3);
    u.click("More");
    u.touch_down(Pos2::new(480.0, 480.0));
    assert!(u.state().popover);
    u.touch_up(Pos2::new(480.0, 480.0));
    assert!(!u.state().popover);
}

#[test]
fn after_a_tap_the_mouse_is_a_mouse_again() {
    // The tap ends its touch: the next mouse press outside dismisses on press, not on release.
    let mut u = user(3);
    u.tap_at(Pos2::new(480.0, 480.0));
    u.click("More");
    u.press_at(Pos2::new(480.0, 480.0), egui::PointerButton::Primary);
    assert!(!u.state().popover, "closed on the mouse press");
    u.release_at(Pos2::new(480.0, 480.0), egui::PointerButton::Primary);
}

#[test]
fn a_drag_out_of_a_dialog_does_not_close_it() {
    let mut u = user(3);
    u.click("Open");
    let from = u.rect("One").center();
    u.drag(from, Pos2::new(490.0, 490.0), 4);
    assert!(u.state().dialog);
}

#[test]
fn screen_reader_actions_go_through_the_driver() {
    let mut u = user(3);
    u.at("Open", Action::Click);
    assert!(u.state().dialog);
    assert_eq!(u.focused().as_deref(), Some("One"));
    u.at("Done", Action::Click);
    assert!(!u.state().dialog);
}

#[test]
#[should_panic(expected = "accessibility problems")]
fn the_driver_lints_every_step() {
    // kittest's own name check is off: the kit's lint is what's under test.
    let h = Harness::builder().with_accessibility_check(false).build_ui(|ui| {
        let r = ui.allocate_response(egui::vec2(20.0, 20.0), egui::Sense::click());
        ui.ctx().accesskit_node_builder(r.id, |n| n.set_role(Role::Button));
    });
    User::new(h);
}

#[test]
#[should_panic(expected = "accessibility problems")]
fn the_driver_lints_frames_in_between_too() {
    // Broken for exactly one frame, then fine: only per-frame linting sees it (0014: the
    // probe's crash came from such a frame).
    let h = Harness::builder().with_accessibility_check(false).build_ui_state(
        |ui, glitch: &mut u8| {
            let r = ui.allocate_response(egui::vec2(20.0, 20.0), egui::Sense::click());
            let broken = *glitch == 1;
            ui.ctx().accesskit_node_builder(r.id, move |n| {
                n.set_role(Role::Button);
                if !broken {
                    n.set_label("OK");
                }
            });
            if *glitch > 0 {
                *glitch -= 1;
                ui.ctx().request_repaint();
            }
        },
        0u8,
    );
    let mut u = User::new(h);
    *u.state_mut() = 2;
    u.settle();
}

#[test]
fn unchecked_skips_the_lint() {
    // kittest's own name check is off: the kit's lint is what's under test.
    let h = Harness::builder().with_accessibility_check(false).build_ui(|ui| {
        let r = ui.allocate_response(egui::vec2(20.0, 20.0), egui::Sense::click());
        ui.ctx().accesskit_node_builder(r.id, |n| n.set_role(Role::Button));
    });
    let _ = User::new_unchecked(h);
}

// --- the screen reader, battle-tested ------------------------------------------------------------

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// A phrase is well formed: no empty parts, no stray separators, no "NaN", no raw debug text.
fn well_formed(p: &str) -> bool {
    !p.is_empty() && !p.starts_with(", ") && !p.ends_with(',') && !p.contains(", ,") && !p.contains("NaN") && !p.contains("Some(") && p.trim() == p
}

#[test]
fn a_random_storm_with_the_screen_reader_listening_every_step() {
    for seed in 1..=4u64 {
        let mut u = user(40);
        let mut rng = Rng(seed * 0x9E37_79B9_7F4A_7C15);
        let names = ["Open", "More", "Item", "One", "Done", "Copy"];
        for step in 0..250 {
            match rng.below(9) {
                0 => u.tab(),
                1 => u.shift_tab(),
                2 => u.key([Key::ArrowDown, Key::ArrowUp, Key::Enter, Key::Escape, Key::Space, Key::PageDown][rng.below(6) as usize]),
                3 => u.type_text(["I", "t", "0", "x"][rng.below(4) as usize]),
                4 | 5 => {
                    let name = names[rng.below(names.len() as u64) as usize];
                    if u.exists(name) {
                        u.click(name);
                    }
                }
                6 => u.click_at(Pos2::new(rng.below(500) as f32, rng.below(500) as f32)),
                7 => u.tap_at(Pos2::new(rng.below(500) as f32, rng.below(500) as f32)),
                _ => {
                    let name = names[rng.below(names.len() as u64) as usize];
                    if u.exists(name) {
                        u.at(name, Action::Click);
                    }
                }
            }
            for p in u.spoken() {
                assert!(well_formed(&p), "seed {seed} step {step}: {p:?}");
            }
            // While the modal is open, the reader never lands on the page.
            if u.state().dialog && u.exists("Dialog") {
                if let Some(f) = u.focused() {
                    assert!(["One", "Done"].contains(&f.as_str()), "seed {seed} step {step}: focus on {f:?} under the modal");
                }
            }
        }
        // Everything the page reads is well formed too.
        for p in sr::read_all(&u.root().accesskit_node()) {
            assert!(well_formed(&p), "seed {seed}: {p:?}");
        }
    }
}

#[test]
fn speed_listening_to_a_big_open_list_is_cheap() {
    let mut u = user(10_000);
    u.tab_to("Item");
    u.key(Key::ArrowDown);
    let root = u.root();
    let node = root.accesskit_node();
    let mut reader = sr::VirtualSr::new();
    let start = Instant::now();
    for _ in 0..50 {
        reader.observe(&node);
    }
    let per = start.elapsed() / 50;
    let start = Instant::now();
    let all = sr::read_all(&node);
    let read = start.elapsed();
    eprintln!("observe: {per:?} per frame, read_all: {read:?} for {} phrases", all.len());
    assert!(per < Duration::from_millis(5), "{per:?}");
    assert!(read < Duration::from_millis(20), "{read:?}");
}
