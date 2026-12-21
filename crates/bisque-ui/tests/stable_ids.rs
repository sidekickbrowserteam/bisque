//! Control ids don't depend on what comes before them (0016): egui's `id_salt` mixes in a
//! position counter, so adding or removing a control above a focused one used to change its id
//! and drop focus. Twins with the same label still get distinct ids.

use bisque_test::User;
use bisque_ui::{Button, Checkbox, Link, Switch};
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    above: usize,
    twins: bool,
    presses: Vec<String>,
    a: bool,
    b: bool,
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    for i in 0..s.above {
        let name = format!("Extra {i}");
        Button::new(&name).show(ui, |ui, _| ui.label(&name));
        ui.label("text in between");
    }
    if Button::new("Save").show(ui, |ui, _| ui.label("Save")).pressed.is_some() {
        s.presses.push("Save".into());
    }
    Checkbox::new(&mut s.a, "Agree").show(ui, |ui, _| ui.label("Agree"));
    Switch::new(&mut s.b, "Sync").show(ui, |ui, _| ui.label("Sync"));
    Link::new("Help").show(ui, |ui, _| ui.label("Help"));
    if s.twins {
        for n in 0..2 {
            if Button::new("Twin").show(ui, |ui, _| ui.label("Twin")).pressed.is_some() {
                s.presses.push(format!("Twin {n}"));
            }
        }
    }
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(300.0, 600.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

#[test]
fn adding_and_removing_controls_above_keeps_focus() {
    for name in ["Save", "Agree", "Sync", "Help"] {
        let mut u = user(S { above: 3, ..S::default() });
        u.tab_to(name);
        u.state_mut().above = 0;
        u.settle();
        assert_eq!(u.focused().as_deref(), Some(name), "removed above {name}");
        u.state_mut().above = 5;
        u.settle();
        assert_eq!(u.focused().as_deref(), Some(name), "added above {name}");
    }
}

#[test]
fn a_press_in_progress_survives_a_control_appearing_above() {
    let mut u = user(S::default());
    u.tab_to("Save");
    u.harness().key_down(Key::Space);
    u.settle();
    u.state_mut().above = 2;
    u.settle();
    u.let_go(Key::Space);
    assert_eq!(u.state().presses, ["Save"]);
}

#[test]
fn twins_with_the_same_label_stay_distinct() {
    let mut u = user(S { twins: true, ..S::default() });
    let twins: Vec<_> = u.query_all_by_role_and_label(Role::Button, "Twin").map(|n| (n.accesskit_node().locate().0, n.rect().center())).collect();
    assert_eq!(twins.len(), 2);
    assert_ne!(twins[0].0, twins[1].0);
    u.click_at(twins[1].1);
    u.click_at(twins[0].1);
    assert_eq!(u.state().presses, ["Twin 1", "Twin 0"]);
}
