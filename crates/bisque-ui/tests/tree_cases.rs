//! Tree: the reference tests that `tree.rs` didn't have. Ledger: `spec/ported/tree.tsv`.

use bisque_test::User;
use bisque_ui::core::tree::{Expanded, TreeData, TreeNode};
use bisque_ui::core::{SelectionConfig, SelectionMode};
use bisque_ui::{Dialog, Item, Selection, Tree, TreeRow};
use egui::accesskit::Role;
use egui::{Key, Modifiers, Sense, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

type Data = TreeData<&'static str>;

struct S {
    data: Data,
    open: Expanded<&'static str>,
    mode: SelectionMode,
    actions: bool,
    rows: Option<f32>,
    one: Option<&'static str>,
    many: Selection<&'static str>,
    /// Every node has a button, and "More" a disabled one.
    tools: bool,
    /// This node is being renamed.
    rename: Option<&'static str>,
    text: String,
    keep: bool,
    dialog: bool,
    banner: bool,
    log: Vec<String>,
    entered: Vec<&'static str>,
    /// Nodes that looked hovered, and pressed.
    hot: Vec<&'static str>,
    down: Vec<&'static str>,
}

fn leaf(k: &'static str) -> TreeNode<&'static str> {
    TreeNode::new(k, k)
}

fn data() -> Data {
    let docs = leaf("Docs").children(vec![leaf("Plan"), leaf("Notes")]);
    TreeData::new(vec![docs, leaf("Music").children(vec![leaf("Song")]), leaf("Readme")])
}

fn tree(ui: &mut egui::Ui, s: &mut S) {
    let S { data, open, mode, actions, rows, one, many, tools, rename, text, keep, log, entered, hot, down, .. } = s;
    entered.clear();
    hot.clear();
    down.clear();
    let t = match mode {
        SelectionMode::None => Tree::action("Files", data, open),
        SelectionMode::Single => Tree::single("Files", data, open, one),
        SelectionMode::Multiple => Tree::multiple("Files", data, open, many),
    };
    let mut said = Vec::new();
    let draw = |ui: &mut egui::Ui, item: &Item<&'static str>, row: &mut TreeRow<'_>| {
        if row.entered {
            entered.push(item.key);
        }
        if row.hovered {
            hot.push(item.key);
        }
        if row.pressed {
            down.push(item.key);
        }
        ui.horizontal(|ui| {
            ui.add_space(row.level as f32 * 16.0);
            row.toggle(ui, |ui, _| ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover()));
            if *rename == Some(item.key) {
                let r = ui.add(egui::TextEdit::singleline(text).desired_width(100.0));
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "New name"));
                if r.lost_focus() {
                    said.push(format!("renamed {text}"));
                    *rename = None;
                }
            } else {
                ui.label(&item.label);
            }
            if *tools {
                let name = format!("Share {}", item.label);
                if bisque_ui::Button::new(&name).show(ui, |ui, _| ui.label("Share")).pressed.is_some() {
                    said.push(name);
                }
                let name = format!("More {}", item.label);
                bisque_ui::Button::new(&name).disabled(true).show(ui, |ui, _| ui.label("More"));
            }
        });
    };
    let t = t.actions(*actions).keep_on_escape(*keep);
    let out = match *rows {
        Some(h) => t.show_rows(ui, 24.0, h, draw),
        None => t.show(ui, draw),
    };
    log.extend(said);
    if let Some((k, _)) = out.action {
        log.push(format!("action {k}"));
    }
    log.extend(out.toggled.into_iter().map(|(k, o)| format!("{} {k}", if o { "open" } else { "close" })));
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.banner {
        ui.label("Saved");
    }
    bisque_ui::Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    if s.dialog {
        let mut open = true;
        Dialog::new("Choose", &mut open).show(ui.ctx(), |ui, d| {
            d.title(ui, "Choose", |ui| ui.label("Choose"));
            tree(ui, s);
        });
        s.dialog = open;
    } else {
        tree(ui, s);
    }
    bisque_ui::Button::new("After").show(ui, |ui, _| ui.label("After"));
}

type U = User<'static, S>;

fn start(f: impl FnOnce(&mut S)) -> U {
    let mut s = S {
        data: data(),
        open: Expanded::from_keys(["Docs"]),
        mode: SelectionMode::Single,
        actions: false,
        rows: None,
        one: None,
        many: Selection::new(),
        tools: false,
        rename: None,
        text: String::new(),
        keep: false,
        dialog: false,
        banner: false,
        log: Vec::new(),
        entered: Vec::new(),
        hot: Vec::new(),
        down: Vec::new(),
    };
    f(&mut s);
    let h = Harness::builder().with_size(egui::vec2(500.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn active(u: &U) -> Option<String> {
    u.get_by_role(Role::Tree).accesskit_node().active_descendant().and_then(|n| n.label())
}

fn focus(u: &U) -> String {
    u.focused().unwrap_or_default()
}

#[test]
fn react_aria_tab_goes_through_the_current_nodes_controls_only() {
    for rows in [None, Some(200.0)] {
        let mut u = start(|s| (s.tools, s.rows) = (true, rows));
        u.tab_to("Files");
        u.key(Key::ArrowDown);
        assert_eq!(active(&u).as_deref(), Some("Plan"));
        u.tab();
        assert_eq!((focus(&u).as_str(), u.state().entered.clone()), ("Share Plan", vec!["Plan"]));
        u.key(Key::Enter);
        assert_eq!((u.state().log.clone(), u.state().one), (vec!["Share Plan".to_owned()], None), "the button's Enter");
        u.tab();
        assert_eq!((focus(&u).as_str(), u.state().entered.len()), ("After", 0), "one node's controls, not all");
        u.shift_tab();
        assert_eq!((focus(&u).as_str(), active(&u).as_deref()), ("Files", Some("Plan")));
        u.tab();
        u.shift_tab();
        assert_eq!((focus(&u).as_str(), active(&u).as_deref()), ("Files", Some("Plan")));
        u.tab();
        u.key(Key::Escape);
        assert_eq!((focus(&u).as_str(), active(&u).as_deref()), ("Files", Some("Plan")), "Escape goes back to the node");
    }
}

#[test]
fn react_aria_the_focus_comes_back_to_the_node_not_to_the_selected_one() {
    let mut u = start(|s| (s.tools, s.one) = (true, Some("Readme")));
    u.click("Share Notes");
    assert_eq!((focus(&u).as_str(), u.state().one), ("Share Notes", Some("Readme")));
    u.shift_tab();
    assert_eq!((focus(&u).as_str(), active(&u).as_deref()), ("Files", Some("Notes")));
    u.key(Key::ArrowUp);
    assert_eq!(active(&u).as_deref(), Some("Plan"));
}

#[test]
fn react_aria_a_press_on_a_control_neither_selects_nor_opens() {
    for (mode, actions) in [(SelectionMode::Single, false), (SelectionMode::Multiple, true), (SelectionMode::None, false)] {
        let mut u = start(|s| (s.tools, s.mode, s.actions) = (true, mode, actions));
        u.click("Share Docs");
        assert_eq!(u.state().log, ["Share Docs"], "{mode:?}");
        // Neither does a disabled one, twice.
        u.click("More Docs");
        u.click("More Docs");
        assert_eq!((u.state().log.len(), u.state().one), (1, None), "{mode:?}");
        assert_eq!(u.state().many.keys_in_order(u.state().data.items(), &SelectionConfig::MULTIPLE).count(), 0);
    }
}

#[test]
fn react_aria_keys_in_a_field_in_a_node_are_the_fields() {
    let mut u = start(|s| (s.rename, s.text) = (Some("Plan"), "Plan".into()));
    u.tab_to("Files");
    u.key(Key::ArrowDown);
    u.tab();
    assert_eq!((focus(&u).as_str(), u.state().entered.clone()), ("New name", vec!["Plan"]));
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("my docs");
    for key in [Key::ArrowLeft, Key::ArrowRight, Key::ArrowDown, Key::ArrowUp, Key::Home, Key::End] {
        u.key(key);
        assert_eq!((focus(&u).as_str(), u.state().entered.clone()), ("New name", vec!["Plan"]), "{key:?}");
    }
    assert_eq!((u.state().text.as_str(), u.state().one, u.state().log.len()), ("my docs", None, 0));
    // Enter ends it, and the tree goes on from there.
    u.key(Key::Enter);
    u.settle();
    assert_eq!((u.state().log.clone(), u.state().one), (vec!["renamed my docs".to_owned()], None));
    assert_eq!((focus(&u).as_str(), active(&u).as_deref()), ("Files", Some("Plan")));
    u.key(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Notes"));
}

#[test]
fn escape_in_a_field_in_a_node_closes_no_dialog() {
    let mut u = start(|s| (s.rename, s.text, s.dialog) = (Some("Plan"), "Plan".into(), true));
    u.click("New name");
    assert_eq!(focus(&u), "New name");
    u.key(Key::Escape);
    u.settle();
    assert!(u.state().dialog, "Escape was the field's");
    assert_eq!((focus(&u).as_str(), active(&u).as_deref()), ("Files", Some("Plan")));
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().dialog);
}

#[test]
fn a_control_that_goes_gives_the_focus_to_the_tree() {
    // Its node closes, its node is removed, or only the control goes.
    for how in 0..3 {
        let mut u = start(|s| s.tools = true);
        u.click("Share Notes");
        assert_eq!(focus(&u), "Share Notes");
        match how {
            0 => u.state_mut().open = Expanded::new(),
            1 => u.state_mut().data = TreeData::new(vec![leaf("Docs").children(vec![leaf("Plan")]), leaf("Readme")]),
            _ => u.state_mut().tools = false,
        }
        u.settle();
        let at = ["Docs", "Readme", "Notes"][how];
        assert_eq!(focus(&u), "Files", "{how}");
        if how != 1 {
            assert_eq!(active(&u).as_deref(), Some(at));
        } else {
            assert!(active(&u).is_some());
        }
    }
}

#[test]
fn react_aria_escape_can_be_kept_from_clearing() {
    let mut u = start(|s| (s.one, s.keep, s.dialog) = (Some("Plan"), true, true));
    u.tab_to("Files");
    u.key(Key::Escape);
    u.settle();
    assert_eq!((u.state().one, u.state().dialog), (Some("Plan"), false));
}

#[test]
fn react_aria_an_empty_tree_is_a_tab_stop_and_takes_nodes_that_arrive() {
    let mut u = start(|s| s.data = TreeData::new(vec![]));
    u.tab_to("Files");
    assert_eq!(active(&u), None);
    u.key(Key::ArrowDown);
    u.state_mut().data = data();
    u.settle();
    assert_eq!((focus(&u).as_str(), active(&u).as_deref()), ("Files", Some("Docs")));
    u.key(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Plan"));
}

#[test]
fn react_aria_a_node_is_described_and_what_appears_above_takes_no_focus() {
    let mut u = start(|s| s.data = TreeData::new(vec![leaf("Docs").description("2 files"), leaf("Readme")]));
    let said = u.get_by_role_and_label(Role::TreeItem, "Docs").accesskit_node().description();
    assert_eq!(said.as_deref(), Some("2 files"));
    u.click("Readme");
    u.state_mut().banner = true;
    u.settle();
    assert_eq!((focus(&u).as_str(), active(&u).as_deref(), u.state().one), ("Files", Some("Readme"), Some("Readme")));
}

#[test]
fn react_aria_a_current_node_that_is_disabled_hands_over() {
    let mut u = start(|_| {});
    u.click("Notes");
    u.tab();
    u.state_mut().data = TreeData::new(vec![leaf("Docs").children(vec![leaf("Plan"), leaf("Notes").disabled(true)]), leaf("Readme")]);
    u.settle();
    u.shift_tab();
    let at = active(&u);
    assert!(at.is_some() && at.as_deref() != Some("Notes"), "{at:?}");
}

#[test]
fn hovering_and_pressing_say_what_the_node_does() {
    let mut u = start(|s| s.tools = true);
    let at = u.rect("Plan").left_center() + Vec2::new(60.0, 0.0);
    u.hover_at(at);
    assert_eq!((u.state().hot.clone(), u.state().down.len()), (vec!["Plan"], 0));
    u.press_at(at, egui::PointerButton::Primary);
    assert_eq!((u.state().down.clone(), u.state().one), (vec!["Plan"], None), "chosen on release");
    // Leaving it takes the press back.
    let other = u.rect("Readme").left_center() + Vec2::new(60.0, 0.0);
    u.hover_at(other);
    assert!(u.state().down.is_empty());
    u.release_at(other, egui::PointerButton::Primary);
    assert_eq!((u.state().one, u.state().hot.clone()), (None, vec!["Readme"]));
    // A press on a control in it doesn't look like one on the node.
    let share = u.rect("Share Plan").center();
    u.hover_at(share);
    u.press_at(share, egui::PointerButton::Primary);
    assert!(u.state().down.is_empty());
    u.release_at(share, egui::PointerButton::Primary);
    assert_eq!((u.state().log.clone(), u.state().one), (vec!["Share Plan".to_owned()], None));
}
