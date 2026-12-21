//! The lint itself: every rule fires on a bad tree and stays quiet on a good one.

use egui::accesskit::{Live, Role};
use egui_kittest::kittest::NodeT;
use egui_kittest::Harness;

/// A tree with one extra node built by `f` (on a widget so it has an AccessKit node).
fn lint_of(f: fn(&mut egui::accesskit::Node)) -> Vec<String> {
    let mut h = Harness::new_ui(move |ui| {
        // A plain, non-focusable widget to hang the node on.
        let r = ui.allocate_response(egui::vec2(10.0, 10.0), egui::Sense::hover());
        ui.ctx().accesskit_node_builder(r.id, f);
    });
    h.run();
    bisque_test::lint(&h.root().accesskit_node())
}

fn fires(problems: &[String], what: &str) -> bool {
    problems.iter().any(|p| p.contains(what))
}

#[test]
fn apg_dialogs_need_a_name() {
    assert!(fires(&lint_of(|n| n.set_role(Role::Dialog)), "dialog without a name"));
    assert!(lint_of(|n| {
        n.set_role(Role::Dialog);
        n.set_label("Settings");
    })
    .is_empty());
    assert!(lint_of(|n| {
        n.set_role(Role::Dialog);
        n.set_hidden();
    })
    .is_empty(), "a hidden (exiting) dialog isn't announced");
}

#[test]
fn apg_alert_dialogs_need_their_message_as_description() {
    let p = lint_of(|n| {
        n.set_role(Role::AlertDialog);
        n.set_label("Delete?");
    });
    assert!(fires(&p, "alert dialog without a description"), "{p:?}");
    assert!(lint_of(|n| {
        n.set_role(Role::AlertDialog);
        n.set_label("Delete?");
        n.set_description("This can't be undone.");
    })
    .is_empty());
}

#[test]
fn aria_modal_belongs_on_dialogs_only() {
    assert!(fires(&lint_of(|n| {
        n.set_role(Role::Button);
        n.set_label("x");
        n.set_modal();
    }), "modal on a role"));
}

#[test]
fn hidden_live_regions_are_reported() {
    assert!(fires(&lint_of(|n| {
        n.set_role(Role::Status);
        n.set_live(Live::Polite);
        n.set_hidden();
    }), "hidden live region"));
    assert!(lint_of(|n| {
        n.set_role(Role::Status);
        n.set_live(Live::Polite);
    })
    .is_empty());
}
