//! The virtual screen reader, on hand-built trees: what it says for each role and state (NVDA's
//! words and order), and what it says as the tree changes frame by frame.

use egui::accesskit::{Live, Node, Role, Toggled};
use egui::{Id, Sense, UiBuilder};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

use bisque_test::sr::{self, VirtualSr};

/// The phrase for one node built by `f`.
fn phrase_of(f: fn(&mut Node)) -> String {
    let mut h = Harness::new_ui(move |ui| {
        let r = ui.allocate_response(egui::vec2(10.0, 10.0), Sense::hover());
        ui.ctx().accesskit_node_builder(r.id, f);
    });
    h.run();
    let node = h.query_by(|n| n.role() != Role::Window && n.role() != Role::GenericContainer).map(|n| sr::phrase(&n.accesskit_node()));
    node.expect("the node")
}

#[test]
fn nvda_order_name_role_states_value_position_description() {
    let p = phrase_of(|n| {
        n.set_role(Role::EditableComboBox);
        n.set_label("Fruit");
        n.set_expanded(true);
        n.set_value("Cherry");
        n.set_description("Pick one");
    });
    assert_eq!(p, "Fruit, combo box, expanded, Cherry, Pick one");
    let p = phrase_of(|n| {
        n.set_role(Role::ListBoxOption);
        n.set_label("Banana");
        n.set_selected(true);
        n.set_position_in_set(1);
        n.set_size_of_set(6);
    });
    assert_eq!(p, "Banana, option, selected", "a size on the item itself is never read (AccessKit)");
}

#[test]
fn role_words_and_states() {
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::CheckBox);
            n.set_label("Wi-Fi");
            n.set_toggled(Toggled::True);
        }),
        "Wi-Fi, check box, checked"
    );
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::CheckBox);
            n.set_label("All");
            n.set_toggled(Toggled::Mixed);
        }),
        "All, check box, half checked"
    );
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::CheckBox);
            n.set_label("A");
            n.set_toggled(Toggled::False);
        }),
        "A, check box, not checked"
    );
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::Switch);
            n.set_label("Dark");
            n.set_toggled(Toggled::True);
        }),
        "Dark, switch, on"
    );
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::Button);
            n.set_label("Bold");
            n.set_toggled(Toggled::False);
        }),
        "Bold, toggle button, not pressed"
    );
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::Button);
            n.set_label("Save");
            n.set_disabled();
        }),
        "Save, button, unavailable"
    );
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::Heading);
            n.set_label("Settings");
            n.set_level(1); // AccessKit counts from 0
        }),
        "Settings, heading, level 2"
    );
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::Slider);
            n.set_label("Volume");
            n.set_numeric_value(5.0);
        }),
        "Volume, slider, 5"
    );
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::Slider);
            n.set_label("Speed");
            n.set_numeric_value(1.5);
        }),
        "Speed, slider, 1.5"
    );
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::TextInput);
            n.set_label("Name");
        }),
        "Name, edit, blank"
    );
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::TextInput);
            n.set_label("Name");
            n.set_value("Ada");
            n.set_read_only();
            n.set_required();
        }),
        "Name, edit, read only, required, Ada"
    );
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::AlertDialog);
            n.set_label("Delete?");
            n.set_description("Can't be undone.");
        }),
        "Delete?, alert dialog, Can't be undone."
    );
}

#[test]
fn static_text_is_read_once_and_whitespace_is_collapsed() {
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::Label);
            n.set_label("Hello");
            n.set_value("Hello");
        }),
        "Hello"
    );
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::Button);
            n.set_label("  Save\u{a0} ");
        }),
        "Save, button"
    );
}

#[test]
fn a_nan_value_is_not_read() {
    assert_eq!(
        phrase_of(|n| {
            n.set_role(Role::Slider);
            n.set_label("V");
            n.set_numeric_value(f64::NAN);
        }),
        "V, slider"
    );
}

// --- listening frame by frame ------------------------------------------------------------------

#[derive(Default)]
struct Scene {
    /// Which button has focus (by index), if any.
    focus: Option<usize>,
    in_dialog: bool,
    checked: bool,
    expanded: bool,
    live: String,
    live_hidden: bool,
    live_born: Option<String>,
    active: Option<usize>,
}

fn scene(ui: &mut egui::Ui, s: &mut Scene) {
    let ctx = ui.ctx().clone();
    let mut buttons = Vec::new();
    let page = ui.button("Page");
    buttons.push(page.id);
    let check = ui.allocate_response(egui::vec2(40.0, 20.0), Sense::click());
    let (checked, expanded) = (s.checked, s.expanded);
    ctx.accesskit_node_builder(check.id, move |n| {
        n.set_role(Role::CheckBox);
        n.set_label("Wi-Fi");
        n.set_toggled(if checked { Toggled::True } else { Toggled::False });
        if expanded {
            n.set_expanded(true);
        }
    });
    buttons.push(check.id);
    // A listbox whose option is the input's active descendant.
    let input = ui.allocate_response(egui::vec2(80.0, 20.0), Sense::click());
    let mut options = Vec::new();
    let list = egui::UiBuilder::new().id_salt("list").accessibility_role(Role::ListBox).accessibility_label("Fruit");
    ui.scope_builder(list, |ui| {
        ctx.accesskit_node_builder(ui.unique_id(), |n| n.set_size_of_set(2));
        for (i, name) in ["Apple", "Banana"].into_iter().enumerate() {
            let o = ui.allocate_response(egui::vec2(80.0, 20.0), Sense::hover());
            ctx.accesskit_node_builder(o.id, move |n| {
                n.set_role(Role::ListBoxOption);
                n.set_label(name);
                n.set_position_in_set(i);
            });
            options.push(o.id);
        }
    });
    let active = s.active.map(|i| options[i]);
    ctx.accesskit_node_builder(input.id, move |n| {
        n.set_role(Role::EditableComboBox);
        n.set_label("Fruit");
        n.set_expanded(active.is_some());
        if let Some(a) = active {
            n.set_active_descendant(a.accesskit_id());
        }
    });
    buttons.push(input.id);
    if s.in_dialog {
        egui::Area::new(Id::unique("dialog")).show(&ctx, |ui| {
            let b = UiBuilder::new().accessibility_role(Role::Dialog).accessibility_label("Settings".to_owned());
            ui.scope_builder(b, |ui| {
                let r = ui.button("OK");
                buttons.push(r.id);
            });
        });
    }
    let live = ui.allocate_response(egui::vec2(1.0, 1.0), Sense::hover());
    let (text, hidden) = (s.live.clone(), s.live_hidden);
    ctx.accesskit_node_builder(live.id, move |n| {
        n.set_role(Role::Status);
        n.set_live(Live::Polite);
        n.set_label(text);
        if hidden {
            n.set_hidden();
        }
    });
    if let Some(born) = &s.live_born {
        let r = ui.allocate_response(egui::vec2(1.0, 1.0), Sense::hover());
        let born = born.clone();
        ctx.accesskit_node_builder(r.id, move |n| {
            n.set_role(Role::Alert);
            n.set_live(Live::Assertive);
            n.set_label(born);
        });
    }
    match s.focus {
        Some(i) if i < buttons.len() => ctx.memory_mut(|m| m.request_focus(buttons[i])),
        _ => ctx.memory_mut(|m| {
            if let Some(f) = m.focused() {
                m.surrender_focus(f)
            }
        }),
    }
}

struct Sim {
    h: Harness<'static, Scene>,
    sr: VirtualSr,
}

impl Sim {
    fn new() -> Self {
        let mut h = Harness::new_ui_state(scene, Scene::default());
        h.run();
        let mut sr = VirtualSr::new();
        sr.observe(&h.root().accesskit_node());
        Self { h, sr }
    }
    fn set(&mut self, f: impl FnOnce(&mut Scene)) -> Vec<String> {
        f(self.h.state_mut());
        self.h.run();
        self.h.run();
        self.sr.observe(&self.h.root().accesskit_node());
        self.sr.take()
    }
}

#[test]
fn focus_moves_are_spoken_and_staying_put_is_silent() {
    let mut s = Sim::new();
    assert!(s.sr.log().is_empty(), "nothing focused, nothing said: {:?}", s.sr.log());
    assert_eq!(s.set(|s| s.focus = Some(0)), ["Page, button"]);
    assert_eq!(s.set(|_| {}), Vec::<String>::new());
    assert_eq!(s.set(|s| s.focus = Some(1)), ["Wi-Fi, check box, not checked"]);
}

#[test]
fn state_changes_on_the_focused_control_are_spoken_alone() {
    let mut s = Sim::new();
    s.set(|s| s.focus = Some(1));
    assert_eq!(s.set(|s| s.checked = true), ["checked"]);
    assert_eq!(s.set(|s| s.checked = false), ["not checked"]);
    assert_eq!(s.set(|s| s.expanded = true), ["expanded"]);
}

#[test]
fn entering_a_dialog_reads_the_dialog_first_once() {
    let mut s = Sim::new();
    s.set(|s| s.focus = Some(0));
    assert_eq!(
        s.set(|s| {
            s.in_dialog = true;
            s.focus = Some(3);
        }),
        ["Settings, dialog", "OK, button"]
    );
    assert_eq!(s.set(|s| s.focus = Some(0)), ["Page, button"]);
}

#[test]
fn the_active_descendant_is_read_as_it_moves() {
    let mut s = Sim::new();
    assert_eq!(s.set(|s| s.focus = Some(2)), ["Fruit, combo box, collapsed, blank"], "an empty editable combobox is blank, as NVDA says");
    assert_eq!(s.set(|s| s.active = Some(0)), ["expanded", "Apple, option, 1 of 2"]);
    assert_eq!(s.set(|s| s.active = Some(1)), ["Banana, option, 2 of 2"]);
    assert_eq!(s.set(|s| s.active = None), ["collapsed"]);
}

#[test]
fn live_regions_read_changes_not_their_first_text_and_repeats_need_a_change() {
    let mut s = Sim::new();
    assert_eq!(s.set(|s| s.live = "3 results".into()), ["3 results"]);
    assert_eq!(s.set(|_| {}), Vec::<String>::new(), "unchanged: silent");
    assert_eq!(s.set(|s| s.live = "3 results\u{a0}".into()), ["3 results"], "the announcer's repeat trick");
    assert_eq!(s.set(|s| s.live = String::new()), Vec::<String>::new(), "cleared: silent");
    assert_eq!(s.set(|s| s.live_born = Some("Saved".into())), Vec::<String>::new(), "born with text: NVDA ignores it");
    assert_eq!(s.set(|s| s.live_born = Some("Failed".into())), ["Failed"]);
}

#[test]
fn hidden_live_regions_are_silent() {
    let mut s = Sim::new();
    s.set(|s| s.live_hidden = true);
    assert_eq!(s.set(|s| s.live = "3 results".into()), Vec::<String>::new());
}

#[test]
fn assertive_regions_are_read_before_polite_ones() {
    let mut s = Sim::new();
    s.set(|s| s.live_born = Some(String::new()));
    assert_eq!(
        s.set(|s| {
            s.live = "polite".into();
            s.live_born = Some("assertive".into());
        }),
        ["assertive", "polite"]
    );
}

#[test]
fn read_all_walks_in_order_and_skips_hidden_and_containers() {
    let mut s = Sim::new();
    s.set(|s| s.live = "3 results".into());
    let all = sr::read_all(&s.h.root().accesskit_node());
    assert_eq!(all[0], "Page, button");
    assert_eq!(all[1], "Wi-Fi, check box, not checked");
    assert!(all.contains(&"Banana, option, 2 of 2".to_owned()), "{all:?}");
    assert!(all.contains(&"3 results".to_owned()), "{all:?}");
    s.set(|s| s.live_hidden = true);
    let all = sr::read_all(&s.h.root().accesskit_node());
    assert!(!all.iter().any(|p| p.contains("3 results")), "{all:?}");
}
