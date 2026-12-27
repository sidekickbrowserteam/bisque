//! The lint itself: every rule fires on a bad tree and stays quiet on a good one.

use egui::accesskit::{Live, Role};
use egui::UiBuilder;
use egui_kittest::kittest::{NodeT, Queryable};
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
    assert!(
        lint_of(|n| {
            n.set_role(Role::Dialog);
            n.set_hidden();
        })
        .is_empty(),
        "a hidden (exiting) dialog isn't announced"
    );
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
    assert!(fires(
        &lint_of(|n| {
            n.set_role(Role::Button);
            n.set_label("x");
            n.set_modal();
        }),
        "modal on a role"
    ));
}

#[test]
fn hidden_live_regions_are_reported() {
    assert!(fires(
        &lint_of(|n| {
            n.set_role(Role::Status);
            n.set_live(Live::Polite);
            n.set_hidden();
        }),
        "hidden live region"
    ));
    assert!(lint_of(|n| {
        n.set_role(Role::Status);
        n.set_live(Live::Polite);
    })
    .is_empty());
}

// --- rule ids, allow-lists, hidden subtrees ----------------------------------------------------

#[test]
fn problems_carry_their_rule_id_and_can_be_allowed() {
    let mut h = Harness::new_ui(|ui| {
        let r = ui.allocate_response(egui::vec2(10.0, 10.0), egui::Sense::hover());
        ui.ctx().accesskit_node_builder(r.id, |n| n.set_role(Role::Dialog));
    });
    h.run();
    let root = h.root().accesskit_node();
    let p = bisque_test::Lint::new().check(&root);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].rule, bisque_test::Rule::DialogName);
    assert!(p[0].to_string().starts_with("[dialog-name] "), "{}", p[0]);
    assert!(bisque_test::Lint::new().allow(bisque_test::Rule::DialogName).check(&root).is_empty());
}

#[test]
fn a_hidden_subtree_is_not_checked() {
    // An exiting dialog's content is hidden: its unnamed parts aren't exposed, so not wrong.
    let mut h = Harness::new_ui(|ui| {
        let outer = ui.allocate_response(egui::vec2(10.0, 10.0), egui::Sense::hover());
        ui.ctx().accesskit_node_builder(outer.id, |n| {
            n.set_role(Role::Dialog);
            n.set_hidden();
        });
        let b = UiBuilder::new().accessibility_role(Role::Dialog);
        ui.scope_builder(b, |ui| {
            ui.ctx().accesskit_node_builder(ui.unique_id(), |n| n.set_hidden());
            let _ = ui.allocate_response(egui::vec2(10.0, 10.0), egui::Sense::click());
        });
    });
    h.run();
    assert!(bisque_test::lint(&h.root().accesskit_node()).is_empty());
}

// --- WCAG 2.5.8 target size ----------------------------------------------------------------------

/// Clickable rects at these positions and sizes; the target-size problems.
fn targets(rects: Vec<egui::Rect>) -> Vec<String> {
    let mut h = Harness::new_ui(move |ui| {
        for (i, r) in rects.iter().enumerate() {
            let resp = ui.interact(*r, egui::Id::unique(("t", i)), egui::Sense::click());
            ui.ctx().accesskit_node_builder(resp.id, move |n| {
                n.set_role(Role::Button);
                n.set_label(format!("t{i}"));
            });
        }
    });
    h.run();
    bisque_test::Lint::new().target_size(24.0).check(&h.root().accesskit_node()).iter().map(ToString::to_string).collect()
}

fn r(x: f32, y: f32, w: f32, h: f32) -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, h))
}

#[test]
fn wcag_2_5_8_big_targets_pass() {
    assert!(targets(vec![r(10.0, 10.0, 24.0, 24.0), r(34.0, 10.0, 40.0, 30.0)]).is_empty());
}

#[test]
fn wcag_2_5_8_small_targets_pass_when_spaced() {
    // 16×16 targets 24 apart centre to centre: the 24-diameter circles only touch.
    assert!(targets(vec![r(10.0, 10.0, 16.0, 16.0), r(34.0, 10.0, 16.0, 16.0)]).is_empty());
    // Alone.
    assert!(targets(vec![r(100.0, 100.0, 8.0, 8.0)]).is_empty());
}

#[test]
fn wcag_2_5_8_crowded_small_targets_fail() {
    let p = targets(vec![r(10.0, 10.0, 16.0, 16.0), r(28.0, 10.0, 16.0, 16.0)]);
    assert_eq!(p.len(), 2, "{p:?}");
    assert!(p[0].starts_with("[target-size] 16×16"), "{p:?}");
    // A small target next to a big one: the circle reaches into the big one.
    let p = targets(vec![r(10.0, 10.0, 10.0, 10.0), r(22.0, 0.0, 40.0, 40.0)]);
    assert_eq!(p.len(), 1, "{p:?}");
}

/// Two small targets 18 apart, one of them in a dialog.
#[test]
fn wcag_2_5_8_what_is_behind_a_modal_dialog_is_not_beside_it() {
    for modal in [true, false] {
        let mut h = Harness::new_ui(move |ui| {
            let small = |ui: &egui::Ui, x: f32| {
                let resp = ui.interact(r(x, 10.0, 16.0, 16.0), egui::Id::unique(("m", x as i32)), egui::Sense::click());
                ui.ctx().accesskit_node_builder(resp.id, |n| {
                    n.set_role(Role::Button);
                    n.set_label("x");
                });
            };
            small(ui, 10.0);
            ui.scope(|ui| {
                ui.ctx().accesskit_node_builder(ui.unique_id(), |n| {
                    n.set_role(Role::Dialog);
                    n.set_label("Ask");
                    if modal {
                        n.set_modal();
                    }
                });
                small(ui, 28.0);
            });
        });
        h.run();
        let found = bisque_test::Lint::new().target_size(24.0).check(&h.root().accesskit_node());
        assert_eq!(found.len(), if modal { 0 } else { 2 }, "{modal}: {found:?}");
    }
}

#[test]
fn wcag_2_5_8_disabled_and_scrollbars_are_not_targets() {
    let mut h = Harness::new_ui(|ui| {
        for (i, role) in [Role::ScrollBar, Role::Button].into_iter().enumerate() {
            let resp = ui.interact(r(10.0 + 10.0 * i as f32, 10.0, 6.0, 6.0), egui::Id::unique(("s", i)), egui::Sense::click());
            ui.ctx().accesskit_node_builder(resp.id, move |n| {
                n.set_role(role);
                n.set_label("x");
                if role == Role::Button {
                    n.set_disabled();
                }
            });
        }
    });
    h.run();
    assert!(bisque_test::Lint::new().target_size(24.0).check(&h.root().accesskit_node()).is_empty());
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(48))]
    /// Every target at least 24×24 never fails, wherever it is; a flagged target is undersized.
    #[test]
    fn wcag_2_5_8_only_undersized_targets_are_ever_flagged(
        rects in proptest::collection::vec((0.0f32..300.0, 0.0f32..300.0, 4.0f32..60.0, 4.0f32..60.0), 1..8)
    ) {
        let rects: Vec<egui::Rect> = rects.into_iter().map(|(x, y, w, h)| r(x, y, w, h)).collect();
        let problems = targets(rects.clone());
        for p in &problems {
            let size = p.trim_start_matches("[target-size] ").split(' ').next().unwrap();
            let (w, h) = size.split_once('×').unwrap();
            let (w, h): (f32, f32) = (w.parse().unwrap(), h.parse().unwrap());
            proptest::prop_assert!(w < 24.5 || h < 24.5, "{p}");
        }
        if rects.iter().all(|r| r.width() >= 24.0 && r.height() >= 24.0) {
            proptest::prop_assert!(problems.is_empty(), "{problems:?}");
        }
    }
}

#[test]
fn dangling_relations_are_reported_without_panicking() {
    // AccessKit's `NodeRef::controls()` unwraps each target; the lint must not, and must say
    // what would crash a screen reader's adapter (0014).
    let p = lint_of(|n| {
        n.set_role(Role::Button);
        n.set_label("Open");
        n.push_controlled(egui::accesskit::NodeId(0xDEAD));
        n.push_described_by(egui::accesskit::NodeId(0xBEEF));
    });
    assert!(p.iter().any(|x| x.contains("`controls` points at a missing node")), "{p:?}");
    assert!(p.iter().any(|x| x.contains("`described_by` points at a missing node")), "{p:?}");
}

#[test]
fn something_that_expands_must_offer_expand_or_collapse() {
    use egui::accesskit::Action;
    let node = |open: bool, action: Option<Action>, disabled: bool| {
        let mut h = Harness::new_ui(move |ui| {
            let r = ui.allocate_response(egui::vec2(10.0, 10.0), egui::Sense::hover());
            ui.ctx().accesskit_node_builder(r.id, |n| {
                n.set_role(Role::Button);
                n.set_label("Menu");
                n.set_expanded(open);
                if let Some(a) = action {
                    n.add_action(a);
                }
                if disabled {
                    n.set_disabled();
                }
            });
        });
        h.run();
        bisque_test::lint(&h.root().accesskit_node())
    };
    assert!(fires(&node(false, None, false), "[expand-action] no Expand action"));
    assert!(fires(&node(true, Some(Action::Expand), false), "no Collapse action"), "the wrong way round");
    assert!(node(false, Some(Action::Expand), false).is_empty());
    assert!(node(true, Some(Action::Collapse), false).is_empty());
    assert!(node(false, None, true).is_empty(), "disabled: nothing to do");
}

#[test]
fn options_may_sit_in_a_group_but_only_inside_a_listbox() {
    let tree = |list: Role| {
        let mut h = Harness::new_ui(move |ui| {
            let ctx = ui.ctx().clone();
            let node = |ui: &egui::Ui, role: Role, name: &'static str| {
                ctx.accesskit_node_builder(ui.unique_id(), |n| {
                    n.set_role(role);
                    n.set_label(name);
                });
            };
            let scope = |id: &'static str| egui::UiBuilder::new().id_salt(id).sense(egui::Sense::hover());
            ui.scope_builder(scope("list"), |ui| {
                node(ui, list, "Food");
                ui.scope_builder(scope("group"), |ui| {
                    node(ui, Role::Group, "Fruit");
                    ui.scope_builder(scope("option"), |ui| node(ui, Role::ListBoxOption, "Apple"));
                });
            });
        });
        h.run();
        bisque_test::lint(&h.root().accesskit_node())
    };
    assert!(!fires(&tree(Role::ListBox), "[option-parent]"));
    assert!(fires(&tree(Role::Group), "[option-parent]"));
}

/// An item at `position` (from 0, as AccessKit counts) in a list that says it has `size` items.
fn lint_of_item(position: usize, size: Option<usize>, own_size: Option<usize>) -> (Vec<String>, Option<(usize, usize)>) {
    let mut h = Harness::new_ui(move |ui| {
        let ctx = ui.ctx().clone();
        ui.scope_builder(UiBuilder::new().id_salt("list").accessibility_role(Role::List).accessibility_label("Fruit"), |ui| {
            ctx.accesskit_node_builder(ui.unique_id(), |n| {
                if let Some(s) = size {
                    n.set_size_of_set(s);
                }
            });
            let r = ui.allocate_response(egui::vec2(10.0, 10.0), egui::Sense::hover());
            ctx.accesskit_node_builder(r.id, |n| {
                n.set_role(Role::ListItem);
                n.set_label("Apple");
                n.set_position_in_set(position);
                if let Some(s) = own_size {
                    n.set_size_of_set(s);
                }
            });
        });
    });
    h.run();
    let item = h.get_by_role(Role::ListItem).accesskit_node();
    let position = bisque_test::set_position(&item);
    (bisque_test::lint(&h.root().accesskit_node()), position)
}

/// What a screen reader is told on Windows ("2 of 0" before 0029): the position counts from 0, and
/// the size is the container's.
#[test]
fn accesskit_positions_count_from_zero_and_the_container_has_the_size() {
    let (p, at) = lint_of_item(0, Some(2), None);
    assert!(p.is_empty(), "{p:?}");
    assert_eq!(at, Some((1, 2)));
    let (p, at) = lint_of_item(1, Some(2), Some(9));
    assert_eq!((p.len(), at), (0, Some((2, 2))), "the item's own size isn't used");
    assert!(fires(&lint_of_item(2, Some(2), None).0, "position 3 of 2"));
    assert!(fires(&lint_of_item(0, None, Some(2)).0, "no container with a set size"));
}
