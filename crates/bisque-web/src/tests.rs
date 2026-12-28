//! The half without a browser. What the elements are in one is `crates/bisque-web-lab`'s to check.

use std::collections::{HashMap, HashSet};

use bisque_ui::{Button, Collection, Dialog, Item, SearchList, Select};
use egui::accesskit::{Action, Affine, Live, Node, NodeId, Rect, Role, Toggled, TreeId, TreeInfo, TreeUpdate};
use egui::{Event, Id, Key, Modifiers, Ui};

use crate::keys::{field_keeps, is_ours_alone, Field};
use crate::tab::Tab;
use crate::tree::{rewrite, Rest, Value};

/// What egui gives after some frames, `scale` physical pixels to a point.
fn tree_of(scale: f32, mut ui: impl FnMut(&mut Ui)) -> TreeUpdate {
    let ctx = egui::Context::default();
    bisque_ui::install(&ctx);
    ctx.enable_accesskit();
    let mut last = None;
    for i in 0..6 {
        let mut input = egui::RawInput { time: Some(f64::from(i) * 0.1), focused: true, ..Default::default() };
        input.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)));
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(scale);
        let mut out = ctx.run_ui(input, &mut ui);
        last = out.platform_output.accesskit_update.take();
        out.drop_without_applying_deltas();
    }
    last.expect("AccessKit is on")
}

fn by_name<'a>(update: &'a TreeUpdate, role: Role, name: &str) -> &'a (NodeId, Node) {
    let mut found = update.nodes.iter().filter(|(_, n)| n.role() == role && n.label() == Some(name));
    let one = found.next().unwrap_or_else(|| panic!("no {role:?} {name:?}"));
    assert!(found.next().is_none(), "two {role:?} {name:?}");
    one
}

fn extra<'a>(rest: &'a Rest, node: NodeId, name: &str) -> Option<&'a Value> {
    let mut found = rest.extras.iter().filter(|e| e.node == node && e.name == name);
    let one = found.next();
    assert!(found.next().is_none(), "{name} twice");
    one.map(|e| &e.value)
}

fn text(t: &str) -> Value {
    Value::Text(t.to_owned())
}

/// AccessKit's rules, which the crate's consumer panics about: every child is there, and has one parent.
fn check_tree(update: &TreeUpdate) {
    let root = update.tree.as_ref().expect("a root").root;
    let mut parents: HashMap<NodeId, usize> = update.nodes.iter().map(|n| (n.0, 0)).collect();
    assert_eq!(parents.len(), update.nodes.len(), "a node twice");
    for c in update.nodes.iter().flat_map(|(_, n)| n.children()) {
        *parents.get_mut(c).expect("a child that isn't there") += 1;
    }
    for (id, count) in &parents {
        assert_eq!(*count, usize::from(*id != root), "parents of {id:?}");
    }
    assert!(parents.contains_key(&update.focus), "the focus is on nothing");
}

fn button(ui: &mut Ui, label: &str) -> egui::Response {
    Button::new(label).show(ui, |ui, _| egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(label))).response
}

fn fruit(n: usize) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, format!("Fruit {i}"))).collect())
}

#[test]
fn a_buttons_text_is_only_its_name() {
    let mut update = tree_of(1.0, |ui| {
        button(ui, "Save");
        ui.label("Free text");
    });
    let before = update.nodes.len();
    assert!(!by_name(&update, Role::Button, "Save").1.children().is_empty(), "nothing to leave out");
    rewrite(&mut update);
    check_tree(&update);
    assert!(by_name(&update, Role::Button, "Save").1.children().is_empty());
    assert!(update.nodes.len() < before);
    assert!(update.nodes.iter().any(|(_, n)| n.value() == Some("Free text")), "a label of its own stays");
}

/// A small tree by hand: the root with these below it, `(id, role, children)`.
fn by_hand(nodes: &[(u64, Role, &[u64])]) -> TreeUpdate {
    let ids = |c: &[u64]| c.iter().map(|c| NodeId(*c)).collect::<Vec<_>>();
    let inner: Vec<u64> = nodes.iter().flat_map(|n| n.2).copied().collect();
    let mut root = Node::new(Role::Window);
    root.set_children(ids(&nodes.iter().map(|n| n.0).filter(|n| !inner.contains(n)).collect::<Vec<_>>()));
    let mut all = vec![(NodeId(0), root)];
    for (id, role, children) in nodes {
        let mut n = Node::new(*role);
        n.set_children(ids(children));
        all.push((NodeId(*id), n));
    }
    TreeUpdate { nodes: all, tree: Some(TreeInfo::new(NodeId(0))), tree_id: TreeId::ROOT, focus: NodeId(0) }
}

fn node(update: &mut TreeUpdate, id: u64) -> &mut Node {
    update.nodes.iter_mut().find(|n| n.0 == NodeId(id)).map(|n| &mut n.1).expect("the node")
}

#[test]
fn what_is_more_than_text_stays_in_a_button() {
    // A field in it, a label that something points at, one with the focus.
    for case in 0..4 {
        let role = if case == 0 { Role::TextInput } else { Role::Label };
        let mut update = by_hand(&[(1, Role::Button, &[2]), (2, Role::GenericContainer, &[3]), (3, role, &[]), (4, Role::Group, &[])]);
        match case {
            1 => node(&mut update, 4).push_labelled_by(NodeId(3)),
            2 => node(&mut update, 4).push_described_by(NodeId(3)),
            3 => update.focus = NodeId(3),
            _ => {}
        }
        rewrite(&mut update);
        check_tree(&update);
        assert_eq!(update.nodes.len(), 5, "case {case}");
    }
}

#[test]
fn an_items_set_size_is_on_the_item() {
    let items = fruit(5000);
    let mut query = String::new();
    let mut update = tree_of(1.0, |ui| {
        SearchList::new("Fruit", &items, &mut query).rows(20.0, 100.0).show(
            ui,
            |ui, edit| ui.add(edit),
            |ui, item, _| {
                ui.label(&item.label);
            },
        );
    });
    rewrite(&mut update);
    check_tree(&update);
    let options: Vec<&Node> = update.nodes.iter().map(|n| &n.1).filter(|n| n.role() == Role::ListBoxOption).collect();
    assert!((3..50).contains(&options.len()), "{}", options.len());
    assert!(options.iter().all(|o| o.size_of_set() == Some(5000) && o.position_in_set().is_some()));
    assert!(update.nodes.iter().all(|(_, n)| n.role() == Role::ListBoxOption || n.size_of_set().is_none()));
}

#[test]
fn a_nested_set_counts_from_the_nearest() {
    // As a tree has it: an item gives the size of the set below it, never its own.
    let mut update =
        by_hand(&[(1, Role::Tree, &[2]), (2, Role::TreeItem, &[3]), (3, Role::GenericContainer, &[4]), (4, Role::TreeItem, &[]), (5, Role::Group, &[])]);
    node(&mut update, 1).set_size_of_set(7);
    node(&mut update, 2).set_size_of_set(3);
    node(&mut update, 2).set_position_in_set(0);
    node(&mut update, 4).set_position_in_set(1);
    node(&mut update, 5).set_size_of_set(9);
    rewrite(&mut update);
    let sizes: Vec<_> = (1..6).map(|i| node(&mut update, i).size_of_set()).collect();
    assert_eq!(sizes, [None, Some(7), None, Some(3), None]);
    // An empty list.
    let mut update = by_hand(&[(1, Role::ListBox, &[])]);
    node(&mut update, 1).set_size_of_set(0);
    rewrite(&mut update);
    assert_eq!(node(&mut update, 1).size_of_set(), None);
}

#[test]
fn the_field_points_at_the_option_and_keeps_the_focus() {
    let items = fruit(20);
    let mut query = String::new();
    let mut update = tree_of(1.0, |ui| {
        SearchList::new("Fruit", &items, &mut query)
            .rows(20.0, 100.0)
            .show(
                ui,
                |ui, edit| ui.add(edit),
                |ui, item, _| {
                    ui.label(&item.label);
                },
            )
            .response
            .request_focus();
    });
    let (field, _) = *by_name(&update, Role::SearchInput, "Fruit");
    let (option, _) = *by_name(&update, Role::ListBoxOption, "Fruit 0");
    let (list, _) = *by_name(&update, Role::ListBox, "Fruit");
    let rest = rewrite(&mut update);
    assert_eq!(rest.focus, Some(field));
    assert_eq!(extra(&rest, field, "aria-activedescendant"), Some(&Value::Nodes(vec![option])));
    assert_eq!(extra(&rest, field, "aria-controls"), Some(&Value::Nodes(vec![list])));
    assert!(update.nodes.iter().all(|(_, n)| n.active_descendant().is_none()), "the crate would move the focus there");
}

#[test]
fn nothing_points_at_what_is_not_there() {
    let mut update = by_hand(&[(1, Role::ComboBox, &[]), (2, Role::TextInput, &[])]);
    node(&mut update, 1).add_action(Action::Focus);
    node(&mut update, 1).push_controlled(NodeId(77));
    node(&mut update, 2).set_active_descendant(NodeId(78));
    let rest = rewrite(&mut update);
    assert_eq!(rest.extras, []);
    assert!(node(&mut update, 2).active_descendant().is_none());
}

#[test]
fn selected_is_told_as_the_crate_reads_it() {
    let items = fruit(4);
    let mut value = Some(2);
    let mut update = tree_of(1.0, |ui| {
        Select::single("Fruit", &items, &mut value).show(
            ui,
            |ui, st| {
                ui.label(st.text.clone());
            },
            |ui, item, _| {
                ui.label(&item.label);
            },
        );
    });
    let rest = rewrite(&mut update);
    let (select, n) = by_name(&update, Role::ComboBox, "Fruit");
    assert_eq!(extra(&rest, *select, "aria-haspopup"), Some(&text("listbox")));
    assert!(n.children().is_empty());
    // By hand for all roles.
    for role in [Role::ListBoxOption, Role::Tab, Role::TreeItem, Role::GridCell, Role::Row] {
        let mut update = by_hand(&[(1, role, &[]), (2, role, &[]), (3, role, &[])]);
        node(&mut update, 1).set_selected(true);
        node(&mut update, 2).set_selected(false);
        rewrite(&mut update);
        let toggled: Vec<_> = (1..4).map(|i| node(&mut update, i).toggled()).collect();
        assert_eq!(toggled, [Some(Toggled::True), Some(Toggled::False), None], "{role:?}");
    }
    // A pressed button isn't selected.
    let mut update = by_hand(&[(1, Role::Button, &[])]);
    node(&mut update, 1).set_selected(true);
    rewrite(&mut update);
    assert_eq!(node(&mut update, 1).toggled(), None);
}

#[test]
fn messages_are_said_outside_of_the_tree() {
    let mut open = true;
    let mut frame = 0;
    let mut update = tree_of(1.0, |ui| {
        frame += 1;
        let ctx = ui.ctx().clone();
        if frame == 3 {
            bisque_ui::announce(&ctx, "Saved.", bisque_ui::Politeness::Polite);
            bisque_ui::announce(&ctx, "It broke.", bisque_ui::Politeness::Assertive);
        }
        Dialog::new("d", &mut open).label("Rename").show(&ctx, |ui, _| button(ui, "Do it"));
    });
    let rest = rewrite(&mut update);
    check_tree(&update);
    assert_eq!((rest.say[0].text.as_str(), rest.say[1].text.as_str()), ("Saved.", "It broke."));
    assert_eq!((rest.say[0].language.as_str(), rest.say[0].rtl), ("en", false));
    assert!(update.nodes.iter().all(|(_, n)| n.live().is_none()), "said twice");
    assert!(update.nodes.iter().all(|(_, n)| n.label() != Some("Saved.")), "readable twice");
}

#[test]
fn a_message_with_a_button_stays_an_element() {
    let mut update = by_hand(&[(1, Role::Status, &[2]), (2, Role::Button, &[]), (3, Role::Alert, &[]), (4, Role::Alert, &[])]);
    for (id, live, label) in [(1, Live::Polite, "Deleted"), (3, Live::Assertive, "One"), (4, Live::Assertive, "Two")] {
        node(&mut update, id).set_live(live);
        node(&mut update, id).set_label(label);
    }
    let rest = rewrite(&mut update);
    assert_eq!(extra(&rest, NodeId(1), "aria-hidden"), None);
    assert_eq!((node(&mut update, 1).live(), node(&mut update, 1).label()), (Some(Live::Polite), Some("Deleted")));
    assert_eq!((rest.say[0].text.as_str(), rest.say[1].text.as_str()), ("", "One\nTwo"));
    assert_eq!(extra(&rest, NodeId(3), "aria-hidden"), Some(&text("true")));
}

#[test]
fn the_scale_is_in_the_bounds() {
    let place = |scale: f32| {
        let mut save = egui::Rect::NOTHING;
        let mut update = tree_of(scale, |ui| save = button(ui, "Save").rect);
        rewrite(&mut update);
        assert!(update.nodes.iter().all(|(_, n)| n.transform().is_none()));
        (by_name(&update, Role::Button, "Save").1.bounds().expect("bounds"), save)
    };
    for scale in [1.0, 1.5, 2.0] {
        let (Rect { x0, y0, x1, y1 }, drawn) = place(scale);
        let is = [x0, y0, x1, y1];
        let want = [drawn.min.x, drawn.min.y, drawn.max.x, drawn.max.y].map(|v| f64::from(v * scale));
        assert!(is.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.1), "{scale}: {is:?}, not {want:?}");
    }
    // A transform of another node stays: the crate knows those.
    let mut update = by_hand(&[(1, Role::Group, &[])]);
    node(&mut update, 1).set_transform(Affine::scale(3.0));
    rewrite(&mut update);
    assert!(node(&mut update, 1).transform().is_some());
}

#[test]
fn every_other_attribute_is_noted() {
    use egui::accesskit::{AriaCurrent, HasPopup, SortDirection, TextDirection};
    let mut update = by_hand(&[(1, Role::Group, &[])]);
    let n = node(&mut update, 1);
    n.set_multiselectable();
    n.set_busy();
    n.set_hidden();
    n.set_aria_current(AriaCurrent::Page);
    n.set_sort_direction(SortDirection::Descending);
    n.set_has_popup(HasPopup::Menu);
    n.set_language("ar");
    n.set_text_direction(TextDirection::RightToLeft);
    let rest = rewrite(&mut update);
    for (name, value) in [
        ("aria-multiselectable", "true"),
        ("aria-busy", "true"),
        ("aria-hidden", "true"),
        ("aria-current", "page"),
        ("aria-sort", "descending"),
        ("aria-haspopup", "menu"),
        ("lang", "ar"),
        ("dir", "rtl"),
    ] {
        assert_eq!(extra(&rest, NodeId(1), name), Some(&text(value)), "{name}");
    }
    assert_eq!(rest.extras.len(), 8);
    assert_eq!(rest.focus, None, "the root is no focus");
}

#[test]
fn levels_count_from_one() {
    let mut update = by_hand(&[(1, Role::Group, &[2, 3]), (2, Role::Heading, &[]), (3, Role::TreeItem, &[])]);
    node(&mut update, 2).set_level(2);
    node(&mut update, 3).set_level(0);
    rewrite(&mut update);
    assert_eq!([2, 3, 1].map(|id| node(&mut update, id).level()), [Some(3), Some(1), None]);
}

/// Else the browser stops where egui doesn't, and the two have the focus on different controls.
#[test]
fn only_what_egui_focuses_is_a_stop() {
    let mut update =
        by_hand(&[(1, Role::Group, &[2, 3, 4, 5]), (2, Role::Button, &[]), (3, Role::MenuItem, &[]), (4, Role::Button, &[]), (5, Role::Label, &[])]);
    node(&mut update, 2).add_action(Action::Focus);
    // It is no stop anyway, and it must not get one when it is on again.
    node(&mut update, 4).set_disabled();
    let rest = rewrite(&mut update);
    let stops = [1, 2, 3, 4, 5].map(|id| extra(&rest, NodeId(id), "tabindex").cloned());
    assert_eq!(stops, [None, None, Some(text("-1")), None, None]);
}

#[test]
fn a_link_that_is_off_is_still_a_link() {
    let mut update = by_hand(&[(1, Role::Group, &[2, 3]), (2, Role::Link, &[]), (3, Role::Link, &[])]);
    node(&mut update, 2).set_disabled();
    let rest = rewrite(&mut update);
    assert_eq!([2, 3].map(|id| extra(&rest, NodeId(id), "role").cloned()), [Some(text("link")), None]);
}

#[test]
fn a_value_without_a_number_is_told_in_words() {
    let mut update = by_hand(&[(1, Role::Group, &[2, 3, 4]), (2, Role::SpinButton, &[]), (3, Role::SpinButton, &[]), (4, Role::Button, &[])]);
    for id in [2, 3, 4] {
        node(&mut update, id).set_value("Empty");
    }
    node(&mut update, 3).set_numeric_value(3.0);
    let rest = rewrite(&mut update);
    let words = [2, 3, 4].map(|id| extra(&rest, NodeId(id), "aria-valuetext").cloned());
    assert_eq!(words, [Some(text("Empty")), None, None], "the crate does it for those with a number");
}

/// Random trees stay trees.
#[test]
fn random_trees_stay_valid() {
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    let roles = [Role::Button, Role::Label, Role::GenericContainer, Role::Tab, Role::Status, Role::ListBoxOption, Role::TextInput, Role::Image];
    for _ in 0..3000 {
        let count = 1 + next(20);
        let mut root = Node::new(Role::Window);
        let mut nodes: Vec<(NodeId, Node)> = Vec::new();
        for id in 1..=count {
            let mut n = Node::new(roles[next(8) as usize]);
            if next(4) == 0 {
                n.set_size_of_set(next(9) as usize);
            }
            if next(3) == 0 {
                n.set_position_in_set(next(9) as usize);
            }
            if next(6) == 0 {
                n.push_labelled_by(NodeId(1 + next(count)));
            }
            if next(6) == 0 {
                n.set_active_descendant(NodeId(1 + next(count + 3)));
            }
            if next(3) == 0 {
                n.set_live(Live::Polite);
                n.set_label("x");
            }
            let parent = next(id);
            let above = if parent == 0 { &mut root } else { &mut nodes[parent as usize - 1].1 };
            above.push_child(NodeId(id));
            nodes.push((NodeId(id), n));
        }
        nodes.push((NodeId(0), root));
        let mut update = TreeUpdate { nodes, tree: Some(TreeInfo::new(NodeId(0))), tree_id: TreeId::ROOT, focus: NodeId(next(count + 1)) };
        check_tree(&update);
        let named: Vec<NodeId> = update.nodes.iter().flat_map(|(_, n)| n.labelled_by().to_vec()).collect();
        let rest = rewrite(&mut update);
        check_tree(&update);
        let there = |id: &NodeId| update.nodes.iter().any(|n| n.0 == *id);
        assert!(rest.extras.iter().all(|e| there(&e.node) && if let Value::Nodes(to) = &e.value { to.iter().all(there) } else { true }));
        assert!(named.iter().all(there), "a name is gone");
    }
}

/// 3,000 buttons, as in the lab. A guard against something that grows with the square, not a measurement.
#[test]
fn speed_many_nodes() {
    let update = tree_of(1.0, |ui| {
        for i in 0..3000 {
            button(ui, &format!("Button {i}"));
        }
    });
    assert!(update.nodes.len() > 6000);
    let mut best = f64::MAX;
    for _ in 0..5 {
        let mut again = update.clone();
        let began = std::time::Instant::now();
        rewrite(&mut again);
        best = best.min(began.elapsed().as_secs_f64() * 1000.0);
    }
    println!("{} nodes: {best:.2} ms", update.nodes.len());
    assert!(best < 60.0, "{best:.1} ms");
}

#[test]
fn a_text_field_keeps_what_edits() {
    let (none, ctrl) = (Modifiers::NONE, Modifiers { ctrl: true, command: true, ..Modifiers::NONE });
    let alt_gr = Modifiers { alt: true, ..ctrl };
    let (line, list, lines) = (Field::Line { list: false }, Field::Line { list: true }, Field::Lines);
    for field in [line, list, lines] {
        for key in [Key::A, Key::Space, Key::Backspace, Key::ArrowLeft, Key::Home, Key::End, Key::Num1] {
            assert!(field_keeps(field, Some(key), none), "{field:?} {key:?}");
        }
        assert!(field_keeps(field, None, none), "another script");
        assert!(field_keeps(field, Some(Key::Q), alt_gr), "AltGr writes @");
        for key in [Key::C, Key::V, Key::X, Key::Z, Key::A, Key::ArrowLeft, Key::Backspace] {
            assert!(field_keeps(field, Some(key), ctrl), "{field:?} Ctrl+{key:?}");
        }
        for (key, m) in [(Key::Tab, none), (Key::Escape, none), (Key::S, ctrl), (Key::Enter, ctrl), (Key::F2, none)] {
            assert!(!field_keeps(field, Some(key), m), "{field:?} {key:?}");
        }
        assert!(!field_keeps(field, Some(Key::ArrowDown), Modifiers::ALT), "opens a list");
    }
    for key in [Key::ArrowDown, Key::ArrowUp, Key::PageDown, Key::PageUp] {
        assert!(field_keeps(line, Some(key), none) && field_keeps(lines, Some(key), none) && !field_keeps(list, Some(key), none), "{key:?}");
    }
    assert!(field_keeps(lines, Some(Key::Enter), none) && !field_keeps(line, Some(Key::Enter), none));
    assert!(Key::ALL.iter().all(|k| !field_keeps(Field::No, Some(*k), none)), "a button keeps nothing");
}

#[test]
fn the_browser_keeps_its_own_shortcuts() {
    let (none, command) = (Modifiers::NONE, Modifiers { ctrl: true, command: true, ..Modifiers::NONE });
    for key in [Key::Tab, Key::Space, Key::Enter, Key::ArrowDown, Key::Home, Key::A] {
        assert!(is_ours_alone(Some(key), none), "{key:?} would scroll, click or move the focus");
    }
    assert!(is_ours_alone(Some(Key::ArrowDown), Modifiers::ALT));
    for (key, m) in [(Key::F5, none), (Key::F12, none), (Key::R, command), (Key::C, command), (Key::ArrowLeft, Modifiers::ALT)] {
        assert!(!is_ours_alone(Some(key), m), "{key:?}");
    }
}

#[test]
fn a_screen_readers_click_still_has_its_node() {
    let mut update = tree_of(1.0, |ui| {
        button(ui, "Save");
    });
    let id = by_name(&update, Role::Button, "Save").0;
    rewrite(&mut update);
    let (after, n) = by_name(&update, Role::Button, "Save");
    assert!(*after == id && n.supports_action(Action::Click));
}

/// An app that is used with real Tabs. `ui` gives the controls it showed that can have the focus.
struct App<F> {
    ctx: egui::Context,
    tab: Tab,
    ui: F,
    stops: Vec<Id>,
    frame: u32,
}

impl<F: FnMut(&mut Ui) -> Vec<Id>> App<F> {
    fn new(ui: F) -> Self {
        let ctx = egui::Context::default();
        bisque_ui::install(&ctx);
        let mut app = Self { ctx, tab: Tab::default(), ui, stops: Vec::new(), frame: 0 };
        for _ in 0..4 {
            app.pass(vec![]);
        }
        app
    }

    fn pass(&mut self, events: Vec<Event>) {
        self.frame += 1;
        let mut input = egui::RawInput { time: Some(f64::from(self.frame) * 0.1), focused: true, events, ..Default::default() };
        input.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)));
        let (ui, stops) = (&mut self.ui, &mut self.stops);
        self.ctx.run_ui(input, |root| *stops = ui(root)).drop_without_applying_deltas();
        self.tab.after(&self.ctx);
    }

    fn focused(&self) -> Option<Id> {
        self.ctx.memory(|m| m.focused())
    }

    fn focus(&mut self, id: Id) {
        self.ctx.memory_mut(|m| m.request_focus(id));
        self.pass(vec![]);
        self.pass(vec![]);
        assert_eq!(self.focused(), Some(id));
    }

    /// Does it leave? If not, egui has moved the focus.
    fn tab(&mut self, back: bool, lines: bool) -> bool {
        if self.tab.leaves(&self.ctx, back, lines) {
            return true;
        }
        let modifiers = if back { Modifiers::SHIFT } else { Modifiers::NONE };
        let key = |pressed| Event::Key { key: Key::Tab, physical_key: None, pressed, repeat: false, modifiers };
        self.pass(vec![key(true)]);
        self.pass(vec![key(false)]);
        self.pass(vec![]);
        false
    }
}

#[test]
fn tab_leaves_at_the_ends_only() {
    let mut app = App::new(|ui| {
        let all = [button(ui, "A"), button(ui, "B"), button(ui, "C")].map(|r| r.id).to_vec();
        ui.add_enabled(false, egui::Button::new("Not now"));
        ui.label("Text");
        all
    });
    let [a, b, c] = app.stops[..] else { panic!("three buttons") };
    app.focus(a);
    assert!(app.tab(true, false), "back from the first");
    assert!(!app.tab(false, false));
    assert_eq!(app.focused(), Some(b));
    assert!(!app.tab(false, false));
    assert_eq!(app.focused(), Some(c));
    assert!(app.tab(false, false), "on from the last");
    assert_eq!(app.focused(), Some(c), "egui didn't get that one");
    assert!(!app.tab(true, false));
    assert_eq!(app.focused(), Some(b));
}

#[test]
fn an_app_can_keep_tab() {
    let mut app = App::new(|ui| [button(ui, "A"), button(ui, "B")].map(|r| r.id).to_vec());
    app.tab.keep = true;
    let [a, b] = app.stops[..] else { panic!("two buttons") };
    app.focus(b);
    assert!(!app.tab(false, false));
    assert_eq!(app.focused(), Some(a));
    assert!(!app.tab(true, false));
    assert_eq!(app.focused(), Some(b));
}

#[test]
fn a_dialog_keeps_tab() {
    for behind in [true, false] {
        let mut open = true;
        let mut app = App::new(move |ui| {
            if behind {
                button(ui, "Behind");
            }
            let ctx = ui.ctx().clone();
            let mut inside = Vec::new();
            Dialog::new("d", &mut open).show(&ctx, |ui, parts| {
                parts.title(ui, "Sure?", |ui| ui.label("Sure?"));
                inside = [button(ui, "Yes"), button(ui, "No")].map(|r| r.id).to_vec();
            });
            inside
        });
        let inside = app.stops.clone();
        assert_eq!(inside.len(), 2);
        app.focus(inside[0]);
        for back in [false, false, false, false, false, true, true, true, true, true] {
            assert!(!app.tab(back, false), "it left a dialog, {behind}");
            assert!(app.focused().is_some_and(|f| inside.contains(&f)), "the focus is behind it");
        }
    }
}

#[test]
fn a_text_of_several_lines_may_want_tab() {
    for locked in [false, true] {
        let mut text = String::new();
        let mut app = App::new(move |ui| {
            let first = button(ui, "A").id;
            vec![first, ui.add(egui::TextEdit::multiline(&mut text).lock_focus(locked)).id]
        });
        let [first, field] = app.stops[..] else { panic!("two") };
        app.focus(field);
        // It isn't known yet whether it writes a tab.
        assert!(!app.tab(false, true), "{locked}");
        assert_eq!(app.focused() == Some(field), locked);
        for _ in 0..5 {
            app.pass(vec![]);
        }
        // A click elsewhere tells nothing about its Tab.
        app.focus(first);
        app.focus(field);
        assert_eq!(app.tab(false, true), !locked);
    }
}

/// The controls are in `layers` layers, in any order. Whoever only uses Tab gets to each of them, and then out.
#[test]
fn tab_goes_everywhere_and_then_out() {
    let mut seed = 7_u64;
    let mut random = move |n: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % n
    };
    for round in 0..300 {
        let (layers, back) = (1 + random(3), random(2) == 0);
        // A layer that is shown again would be a second one with the same id, so each window has its controls together.
        // Those of the page are before, between and after them.
        let page: Vec<u64> = (0..layers).map(|_| random(3)).collect();
        let windows: Vec<u64> = (1..layers).map(|_| random(4)).collect();
        let shown = (page.clone(), windows.clone());
        let mut app = App::new(move |ui| {
            let mut all = Vec::new();
            for (i, n) in shown.0.iter().enumerate() {
                all.extend((0..*n).map(|k| button(ui, &format!("Page {i} {k}")).id));
                if let Some(n) = shown.1.get(i) {
                    let order = if i == 0 { egui::Order::Middle } else { egui::Order::Foreground };
                    egui::Area::new(Id::unique(("window", i))).order(order).sense(egui::Sense::hover()).show(ui.ctx(), |ui| {
                        all.extend((0..*n).map(|k| button(ui, &format!("Window {i} {k}")).id));
                    });
                }
            }
            all
        });
        let all: HashSet<Id> = app.stops.iter().copied().collect();
        let about = format!("round {round}: page {page:?}, windows {windows:?}, back {back}");
        if all.is_empty() {
            assert!(!app.tab(back, false), "{about}");
            continue;
        }
        let one_layer = page.iter().sum::<u64>() == 0 && windows.iter().filter(|n| **n > 0).count() == 1 || windows.iter().sum::<u64>() == 0;
        for again in 0..2 {
            // As the browser comes in: at an end, or where a click was.
            let ends = if back { app.stops.last() } else { app.stops.first() };
            let start = if again == 0 { *ends.expect("not empty") } else { app.stops[random(all.len() as u64) as usize] };
            app.focus(start);
            let mut been = HashSet::from([start]);
            let mut presses = 1;
            while !app.tab(back, false) {
                been.insert(app.focused().expect("the focus is somewhere"));
                presses += 1;
                assert!(presses <= all.len(), "it never leaves: {about}");
            }
            if again == 0 || !one_layer {
                assert_eq!(been, all, "it left too early: {about}");
            }
        }
    }
}

/// A page of 40 buttons in a window that shows some ten of them: how far it is scrolled after the browser asked to show
/// `target`, with the focus on `focused`, that came by `by`.
fn asked_to_show(focused: usize, target: usize, by: Event) -> f32 {
    let ctx = egui::Context::default();
    let mut view = crate::view::View::default();
    let mut ids = Vec::new();
    let mut frame = |mut events: Vec<Event>| {
        view.before(&ctx, &mut events);
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 300.0));
        let input = egui::RawInput { focused: true, screen_rect: Some(screen), events, ..Default::default() };
        let mut offset = 0.0;
        let out = ctx.run_ui(input, |ui| {
            let area = egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ids = (0..40).map(|i| ui.add_sized([100.0, 26.0], egui::Button::new(i.to_string())).id).collect::<Vec<Id>>();
            });
            offset = area.state.clamped_offset().y;
        });
        out.drop_without_applying_deltas();
        (offset, ids.clone())
    };
    ctx.enable_accesskit();
    frame(vec![]);
    let (_, ids) = frame(vec![by]);
    ctx.memory_mut(|m| m.request_focus(ids[focused]));
    frame(vec![]);
    let ask = |action| {
        let target_node = ids[target].accesskit_id();
        Event::AccessKitActionRequest(egui::accesskit::ActionRequest { action, target_tree: TreeId::ROOT, target_node, data: None })
    };
    frame(vec![ask(Action::Focus), ask(Action::ScrollIntoView)]);
    frame(vec![]).0
}

#[test]
fn what_gets_the_focus_in_view_stays_where_it_is() {
    let key = || Event::Key { key: Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
    // Beside the buttons, and not on the scroll bar.
    let press = || Event::PointerButton { pos: egui::pos2(200.0, 150.0), button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE };
    assert_eq!(asked_to_show(7, 7, key()), 0.0, "Tab went to what is in view");
    assert_eq!(asked_to_show(7, 7, press()), 0.0, "a click on what is in view");
    assert_eq!(asked_to_show(30, 30, press()), 0.0, "a finger scrolled away from it");
    assert!(asked_to_show(30, 30, key()) > 100.0, "Tab went out of view");
    assert!(asked_to_show(7, 30, press()) > 100.0, "a screen reader goes elsewhere");
}
