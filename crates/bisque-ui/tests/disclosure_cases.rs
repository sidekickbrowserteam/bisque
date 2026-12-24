//! Disclosure and Accordion: what the reference tests check that `disclosure.rs` doesn't: Radix
//! (items that change, nested ones), React Aria (controls beside a header), Base UI, Ariakit.

use bisque_test::User;
use bisque_ui::{Accordion, Button, Disclosure, NumberField};
use egui::accesskit::{Action, Role};
use egui::{vec2, Event, Key, Modifiers, PointerButton};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    keys: Vec<&'static str>,
    off: Vec<&'static str>,
    open: Vec<&'static str>,
    multiple: bool,
    size: Option<f64>,
    detail: bool,
    second: bool,
    inner: Vec<&'static str>,
    pressed: Vec<&'static str>,
    refuse: bool,
    banner: bool,
}

impl Default for S {
    fn default() -> Self {
        Self {
            keys: vec!["One", "Two", "Three"],
            off: vec![],
            open: vec![],
            multiple: false,
            size: Some(5.0),
            detail: false,
            second: false,
            inner: vec![],
            pressed: vec![],
            refuse: false,
            banner: false,
        }
    }
}

type U = User<'static, S>;

fn start(scene: fn(&mut egui::Ui, &mut S), f: impl FnOnce(&mut S)) -> U {
    let mut s = S::default();
    f(&mut s);
    let h = Harness::builder().with_size(vec2(400.0, 600.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn button(ui: &mut egui::Ui, s: &mut Vec<&'static str>, name: &'static str) {
    if Button::new(name).show(ui, |ui, _| ui.label(name)).pressed.is_some() {
        s.push(name);
    }
}

fn accordion(ui: &mut egui::Ui, s: &mut S) {
    if s.banner {
        button(ui, &mut s.pressed, "Banner");
    }
    let before = s.open.clone();
    let S { keys, off, open, multiple, size, inner, pressed, .. } = s;
    Accordion::new("A", open).multiple(*multiple).show(ui, |acc, ui| {
        for k in keys.clone() {
            let item = acc.item(ui, k, k, off.contains(&k), |ui, _| {
                ui.horizontal(|ui| {
                    ui.label(k);
                    if k == "Two" {
                        button(ui, pressed, "Remove");
                    }
                });
            });
            item.panel(ui, |ui| {
                if k == "One" {
                    NumberField::new("Size", size).show(ui, |ui, p| {
                        p.input(ui, 60.0);
                    });
                } else {
                    ui.label(format!("In {k}"));
                    // The same name and keys inside.
                    Accordion::new("A", inner).show(ui, |acc, ui| {
                        for k in ["One", "Two"] {
                            let label = format!("Inner {k}");
                            let item = acc.item(ui, k, &label, false, |ui, _| drop(ui.label(&label)));
                            item.panel(ui, |ui| ui.label("deep"));
                        }
                    });
                }
            });
        }
    });
    if s.refuse {
        s.open = before;
    }
    button(ui, &mut s.pressed, "After");
}

fn is_open(u: &U, name: &str) -> bool {
    u.get_by_role_and_label(Role::Button, name).accesskit_node().data().is_expanded().expect("a header")
}

/// Type in the field in "One", and don't leave it.
fn typing(u: &mut U) {
    u.click("One");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Size"));
    u.chord(Modifiers::CTRL, Key::A);
    u.type_text("42");
}

#[test]
fn base_ui_what_is_typed_in_a_panel_is_kept_however_it_closes() {
    // With the mouse, in one slow frame, by a screen reader; its own header or another.
    for header in ["One", "Three"] {
        for how in ["mouse", "slow frame", "screen reader", "collapse"] {
            let mut u = start(accordion, |_| {});
            typing(&mut u);
            let pos = u.rect(header).center();
            let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            match how {
                "mouse" => u.click(header),
                "slow frame" => u.one_frame([Event::PointerMoved(pos), button(true), button(false)]),
                "screen reader" => u.at(header, Action::Click),
                _ => u.at(header, if header == "One" { Action::Collapse } else { Action::Expand }),
            }
            u.settle();
            let case = format!("{header}, {how}");
            assert!(!is_open(&u, "One"), "{case}");
            assert_eq!(is_open(&u, "Three"), header == "Three", "{case}");
            assert_eq!(u.state().size, Some(42.0), "{case}");
            assert_eq!(u.focused().as_deref(), Some(header), "{case}: the header has the focus");
        }
    }
}

#[test]
fn ariakit_closed_by_the_app_the_focus_in_it_goes_to_the_header() {
    let mut u = start(accordion, |_| {});
    typing(&mut u);
    u.state_mut().open.clear();
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("One"));
    // A focus that is above it stays there, also one that gets there as it closes.
    u.state_mut().banner = true;
    u.settle();
    u.click("One");
    u.tab_to("Banner");
    assert!(is_open(&u, "One"));
    u.state_mut().open.clear();
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Banner"));
    typing(&mut u);
    u.state_mut().open.clear();
    u.at("Banner", Action::Focus);
    assert_eq!(u.focused().as_deref(), Some("Banner"));
    // A focus that is elsewhere stays there.
    u.click("One");
    u.tab_to("After");
    u.state_mut().open.clear();
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("After"));
}

#[test]
fn react_aria_a_control_in_a_header_is_its_own() {
    let mut u = start(accordion, |_| {});
    u.click("Remove");
    assert_eq!((u.state().pressed.as_slice(), is_open(&u, "Two")), (["Remove"].as_slice(), false));
    u.tab_to("Two");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Remove"));
    u.key(Key::Enter);
    assert_eq!((u.state().pressed.len(), is_open(&u, "Two")), (2, false));
}

#[test]
fn radix_items_may_come_go_change_places_and_be_disabled() {
    let mut u = start(accordion, |s| (s.open, s.multiple) = (vec!["Two", "Three"], true));
    u.tab_to("Two");
    u.state_mut().keys = vec!["Three", "New", "Two", "One"];
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Two"));
    assert_eq!(["One", "Two", "Three", "New"].map(|k| is_open(&u, k)), [false, true, true, false], "the open ones stay open");
    u.state_mut().off = vec!["New"];
    u.settle();
    u.tab_to("Three");
    u.key(Key::Enter);
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Two"), "past the disabled one");
    u.state_mut().keys = vec!["One"];
    u.settle();
    u.state_mut().keys = vec!["One", "Two"];
    u.settle();
    assert!(is_open(&u, "Two"), "it comes back as it was");
}

#[test]
fn radix_one_inside_another_is_on_its_own() {
    let mut u = start(accordion, |s| s.open = vec!["Two"]);
    u.click("Inner One");
    assert_eq!((u.state().open.as_slice(), u.state().inner.as_slice()), (["Two"].as_slice(), ["One"].as_slice()));
    u.click("Three");
    assert_eq!((u.state().open.as_slice(), is_open(&u, "Inner One")), (["Three"].as_slice(), true));
}

#[test]
fn base_ui_the_app_may_refuse() {
    let mut u = start(accordion, |s| (s.refuse, s.open) = (true, vec!["Three"]));
    u.click("Two");
    u.key(Key::Enter);
    u.click("Three");
    assert_eq!(["One", "Two", "Three"].map(|k| is_open(&u, k)), [false, false, true]);
}

#[test]
fn what_appears_above_takes_no_focus_from_it() {
    let mut u = start(accordion, |_| {});
    typing(&mut u);
    u.state_mut().banner = true;
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Size"));
}

fn twins(ui: &mut egui::Ui, s: &mut S) {
    for open in [&mut s.detail, &mut s.second] {
        let t = Disclosure::new("Details", open).description("Of the order.").trigger(ui, |ui, _| drop(ui.label("Details")));
        t.panel(ui, |ui| ui.label("text"));
    }
}

#[test]
fn ariakit_two_of_the_same_name_are_kept_apart_and_described() {
    let mut u = start(twins, |_| {});
    let all: Vec<_> = u.query_all_by_role(Role::Button).map(|n| (n.rect().center(), n.accesskit_node().data().description().map(str::to_owned))).collect();
    assert_eq!(all.len(), 2);
    assert_eq!(all[1].1.as_deref(), Some("Of the order."));
    u.click_at(all[1].0);
    assert_eq!((u.state().detail, u.state().second), (false, true));
    u.click_at(all[0].0);
    assert_eq!((u.state().detail, u.state().second), (true, true));
}

#[test]
fn a_storm_leaves_one_open_at_a_time_and_loses_no_focus() {
    let mut u = start(accordion, |_| {});
    let names = ["One", "Two", "Three"];
    let mut seed = 3_u32;
    let mut below = |n: u32| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        ((seed >> 16) % n) as usize
    };
    u.click("One");
    for step in 0..400 {
        match below(7) {
            0 | 1 => u.click(names[below(3)]),
            2 => u.tab(),
            3 => u.shift_tab(),
            4 => u.key(Key::Enter),
            5 => u.at(names[below(3)], Action::Click),
            _ => {
                let k = names[below(3)];
                u.state_mut().open = if below(2) == 0 { vec![] } else { vec![k] };
                u.settle();
            }
        }
        let open = names.iter().filter(|n| is_open(&u, n)).count();
        assert_eq!(open, u.state().open.len(), "step {step}");
        assert!(open <= 1, "step {step}");
        if u.focused().is_none() {
            // Only past the last or before the first one.
            u.tab();
            assert!(u.focused().is_some(), "step {step}");
        }
    }
}
