//! Tree (Phase 2, group 7, step 2): APG Tree View (file directory and navigation examples), cases
//! ported from React Aria (`Tree.test.tsx`), plus battle, stress and model tests.

use bisque_test::{assert_snapshot, User};
use bisque_ui::core::locale::Direction;
use bisque_ui::core::{SelectionConfig, SelectionMode};
use bisque_ui::{Expanded, Item, Locale, PointerType, Selection, Toolbar, Tree, TreeData, TreeNode, TreeRow};
use egui::accesskit::{Action, Role};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Sense, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use std::collections::BTreeSet;

type N = TreeNode<usize>;

/// The APG file directory in small. Keys count in reading order.
fn files() -> TreeData<usize> {
    TreeData::new([
        N::new(0, "Projects").children([
            N::new(1, "project-1.docx"),
            N::new(2, "project-2.docx").disabled(true),
            N::new(3, "project-3").children([N::new(4, "project-3A.docx"), N::new(5, "project-3B.docx")]),
        ]),
        N::new(6, "Reports").children([N::new(7, "report-1").children([N::new(8, "report-1A.docx")]), N::new(9, "report-2.docx")]),
        N::new(10, "Letters").children([N::new(11, "letter-1A.docx")]),
    ])
}

struct S {
    data: TreeData<usize>,
    open: Expanded<usize>,
    mode: SelectionMode,
    follow: bool,
    keep_one: bool,
    actions: bool,
    disabled: bool,
    rtl: bool,
    /// Rows in a scroll area this high.
    rows: Option<f32>,
    one: Option<usize>,
    many: Selection<usize>,
    log: Vec<String>,
    /// Keys and text still there for the app after the tree.
    left: Vec<String>,
    /// Rows that looked pressed or current.
    busy: usize,
    rings: usize,
    /// The pointer is over this node's toggle.
    over: Option<usize>,
}

impl Default for S {
    fn default() -> Self {
        S {
            data: files(),
            open: Expanded::new(),
            mode: SelectionMode::Single,
            follow: false,
            keep_one: false,
            actions: false,
            disabled: false,
            rtl: false,
            rows: None,
            one: None,
            many: Selection::new(),
            log: Vec::new(),
            left: Vec::new(),
            busy: 0,
            rings: 0,
            over: None,
        }
    }
}

const INDENT: f32 = 16.0;

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    bisque_ui::Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let S { data, open, mode, follow, keep_one, actions, disabled, rows, one, many, log, busy, rings, over, .. } = s;
    (*busy, *rings, *over) = (0, 0, None);
    let t = match mode {
        SelectionMode::None => Tree::action("Files", data, open),
        SelectionMode::Single => Tree::single("Files", data, open, one),
        SelectionMode::Multiple => Tree::multiple("Files", data, open, many),
    };
    let t = t.follow_focus(*follow).disallow_empty(*keep_one).actions(*actions).disabled(*disabled);
    let draw = |ui: &mut egui::Ui, item: &Item<usize>, row: &mut TreeRow<'_>| {
        *busy += usize::from(row.pressed || row.active);
        *rings += usize::from(row.focus_visible);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(row.level as f32 * INDENT);
            row.toggle(ui, |ui, hot| {
                if hot {
                    *over = Some(item.key);
                }
                ui.allocate_exact_size(Vec2::splat(INDENT), Sense::hover());
            });
            ui.label(&item.label);
        });
    };
    let out = match *rows {
        Some(h) => t.show_rows(ui, 20.0, h, draw),
        None => t.show(ui, draw),
    };
    if let Some(how) = out.changed {
        log.push(format!("changed {how:?}"));
    }
    if let Some((k, how)) = out.action {
        log.push(format!("action {k} {how:?}"));
    }
    for (k, open) in out.toggled {
        log.push(format!("{} {k}", if open { "open" } else { "close" }));
    }
    let left = ui.input(|i| {
        let of = |e: &Event| match e {
            Event::Key { key, pressed: true, .. } => Some(format!("{key:?}")),
            Event::Text(t) => Some(t.clone()),
            _ => None,
        };
        i.events.iter().filter_map(of).collect::<Vec<_>>()
    });
    s.left.extend(left);
    bisque_ui::Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn harness(s: S) -> Harness<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(500.0, 500.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    h
}

fn user(s: S) -> User<'static, S> {
    User::new(harness(s))
}

fn on_tree(s: S) -> User<'static, S> {
    let mut u = user(s);
    u.tab_to("Files");
    u
}

fn open(keys: &[usize]) -> Expanded<usize> {
    Expanded::from_keys(keys.iter().copied())
}

/// The current node as a screen reader gets it: the focused tree's active descendant.
fn active(u: &User<'_, S>) -> Option<String> {
    u.get_by_role(Role::Tree).accesskit_node().active_descendant().and_then(|n| n.label())
}

fn at(u: &User<'_, S>) -> String {
    active(u).unwrap_or_default()
}

fn shown(u: &User<'_, S>) -> Vec<String> {
    u.query_all_by_role(Role::TreeItem).filter_map(|n| n.accesskit_node().label()).collect()
}

fn many(u: &User<'_, S>) -> Vec<usize> {
    let s = u.state();
    s.many.keys_in_order(s.data.items(), &SelectionConfig::MULTIPLE).copied().collect()
}

/// The middle of a node's toggle.
fn toggle(u: &User<'_, S>, name: &str) -> Pos2 {
    let s = u.state();
    let level = s.data.items().items().iter().position(|i| i.label == name).map(|i| s.data.place(i).level).unwrap();
    let r = u.rect(name);
    egui::pos2(r.left() + (level as f32 + 0.5) * INDENT, r.center().y)
}

fn numbered(roots: usize, each: usize) -> TreeData<usize> {
    let root =
        |r: usize| N::new(r * (each + 1), format!("Folder {r}")).children((0..each).map(move |c| N::new(r * (each + 1) + c + 1, format!("File {r}.{c}"))));
    TreeData::new((0..roots).map(root))
}

// --- what it says ---------------------------------------------------------------------------

#[test]
fn apg_the_tree_and_its_nodes_say_what_they_are() {
    let mut u = user(S { open: open(&[0, 3]), one: Some(4), ..S::default() });
    let t = u.get_by_role(Role::Tree).accesskit_node();
    assert_eq!((t.label().as_deref(), t.is_multiselectable()), (Some("Files"), false));
    let of = |name: &str| {
        let n = u.get_by_role_and_label(Role::TreeItem, name).accesskit_node();
        (n.level(), bisque_test::set_position(&n), n.data().is_expanded(), n.data().is_selected())
    };
    assert_eq!(of("Projects"), (Some(0), Some((1, 3)), Some(true), Some(false)), "AccessKit counts levels from 0");
    assert_eq!(of("project-3"), (Some(1), Some((3, 3)), Some(true), Some(false)));
    assert_eq!(of("project-3A.docx"), (Some(2), Some((1, 2)), None, Some(true)), "no expanded state on an end node");
    assert_eq!(of("Letters"), (Some(0), Some((3, 3)), Some(false), Some(false)));
    assert!(u.get_by_role_and_label(Role::TreeItem, "project-2.docx").accesskit_node().is_disabled());
    let bounds = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.data().bounds().unwrap();
    let child = u.get_by_role_and_label(Role::TreeItem, "project-3B.docx").accesskit_node();
    let (inner, outer) = (child.parent().unwrap(), child.parent().unwrap().parent().unwrap().parent().unwrap());
    assert_eq!((inner.role(), outer.role()), (Role::Group, Role::Group));
    let first = u.get_by_role_and_label(Role::TreeItem, "project-1.docx").accesskit_node();
    assert_eq!(bounds(&inner).y1, bounds(&child).y1, "a group is as large as what is in it");
    assert_eq!((bounds(&outer).y0, bounds(&outer).y1), (bounds(&first).y0, bounds(&child).y1));
    u.state_mut().mode = SelectionMode::Multiple;
    u.settle();
    assert!(u.get_by_role(Role::Tree).accesskit_node().is_multiselectable());
    u.state_mut().mode = SelectionMode::None;
    u.settle();
    assert!(u.query_all_by_role(Role::TreeItem).all(|n| n.accesskit_node().data().is_selected().is_none()), "nothing to select");
}

#[test]
fn apg_children_are_grouped_inside_their_parent() {
    let u = on_tree(S { open: open(&[0, 3, 6]), ..S::default() });
    assert_snapshot!("tree_tree", bisque_test::tree(&u.root().accesskit_node()));
}

#[test]
fn a_disabled_tree_is_no_tab_stop_and_ignores_everything() {
    let mut u = user(S { disabled: true, open: open(&[0]), one: Some(1), ..S::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.click("Reports");
    let chevron = toggle(&u, "Projects");
    u.click_at(chevron);
    for action in [Action::Click, Action::Focus, Action::Collapse] {
        u.at("Projects", action);
    }
    assert_eq!((u.state().one, u.state().log.len()), (Some(1), 0));
    assert!(u.state().open.contains(&0));
    assert_eq!(u.focused(), None, "a press on it focuses nothing");
}

// --- keyboard -------------------------------------------------------------------------------

#[test]
fn apg_one_tab_stop_that_enters_on_the_selection_or_the_first_node() {
    let mut u = user(S::default());
    u.tab_to("Before");
    u.tab();
    assert_eq!((u.focused().as_deref(), active(&u).as_deref()), (Some("Files"), Some("Projects")));
    u.tab();
    assert_eq!((u.focused().as_deref(), active(&u)), (Some("After"), None));
    u.state_mut().one = Some(8);
    u.shift_tab();
    assert_eq!(at(&u), "Reports", "the closed node the selected one is in");
    u.tab();
    u.state_mut().open = open(&[6, 7]);
    u.shift_tab();
    assert_eq!(at(&u), "report-1A.docx");
    assert_eq!(u.state().one, Some(8), "entering selects nothing");
}

#[test]
fn apg_right_opens_then_enters_and_left_leaves_then_closes() {
    let mut u = on_tree(S::default());
    for (key, expected, log) in [
        (Key::ArrowRight, "Projects", Some("open 0")),
        (Key::ArrowRight, "project-1.docx", None),
        (Key::ArrowRight, "project-1.docx", None),
        (Key::ArrowDown, "project-3", None),
        (Key::ArrowRight, "project-3", Some("open 3")),
        (Key::ArrowRight, "project-3A.docx", None),
        (Key::ArrowLeft, "project-3", None),
        (Key::ArrowLeft, "project-3", Some("close 3")),
        (Key::ArrowLeft, "Projects", None),
        (Key::ArrowLeft, "Projects", Some("close 0")),
        (Key::ArrowLeft, "Projects", None),
    ] {
        u.state_mut().log.clear();
        u.key(key);
        assert_eq!((at(&u).as_str(), u.state().log.first().map(String::as_str)), (expected, log), "{key:?}");
        assert_eq!(u.focused().as_deref(), Some("Files"));
    }
    assert_eq!(u.state().one, None, "none of it selects");
}

#[test]
fn react_aria_left_and_right_swap_in_rtl() {
    let mut u = on_tree(S { rtl: true, ..S::default() });
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowLeft);
    assert_eq!(at(&u), "project-1.docx");
    u.key(Key::ArrowRight);
    u.key(Key::ArrowRight);
    assert_eq!((at(&u).as_str(), u.state().open.contains(&0)), ("Projects", false));
}

#[test]
fn react_aria_arrows_home_and_end_go_through_what_shows() {
    let mut u = on_tree(S { open: open(&[0, 10]), ..S::default() });
    for (key, expected) in [
        (Key::ArrowUp, "Projects"),
        (Key::ArrowDown, "project-1.docx"),
        (Key::ArrowDown, "project-3"),
        (Key::ArrowDown, "Reports"),
        (Key::End, "letter-1A.docx"),
        (Key::ArrowDown, "letter-1A.docx"),
        (Key::Home, "Projects"),
        (Key::ArrowLeft, "Projects"),
        (Key::ArrowDown, "Reports"),
    ] {
        u.key(key);
        assert_eq!(at(&u), expected, "{key:?}");
    }
}

#[test]
fn apg_asterisk_opens_every_sibling() {
    let mut u = on_tree(S::default());
    u.key(Key::ArrowDown);
    u.type_text("*");
    assert_eq!(u.state().log, ["open 0", "open 6", "open 10"]);
    assert_eq!((at(&u).as_str(), u.state().open.contains(&7)), ("Reports", false));
    u.state_mut().left.clear();
    u.type_text("*");
    assert_eq!(u.state().left, ["*"], "nothing left to open: the app may use it");
}

#[test]
fn react_aria_typeahead_finds_only_what_shows() {
    let mut u = on_tree(S { open: open(&[0]), ..S::default() });
    u.type_text("rep");
    assert_eq!(at(&u), "Reports");
    u.frames(70);
    u.type_text("report-2");
    assert_eq!(at(&u), "Reports", "closed: its children aren't found");
    u.frames(70);
    u.state_mut().open = open(&[0, 6]);
    u.settle();
    u.type_text("report-2");
    assert_eq!(at(&u), "report-2.docx");
    assert_eq!(u.state().one, None);
}

#[test]
fn react_aria_enter_and_space_select_and_open_nothing() {
    let mut u = on_tree(S { mode: SelectionMode::Multiple, ..S::default() });
    u.key(Key::Enter);
    assert_eq!((many(&u), u.state().log.clone()), (vec![0], vec!["changed Keyboard".to_owned()]));
    u.key(Key::Space);
    assert_eq!((many(&u), u.state().open.contains(&0)), (vec![], false));
}

#[test]
fn react_aria_with_an_action_enter_acts_and_opens_nothing() {
    for mode in [SelectionMode::None, SelectionMode::Single] {
        let mut u = on_tree(S { mode, actions: true, ..S::default() });
        u.key(Key::Enter);
        assert_eq!(u.state().log, ["action 0 Keyboard"], "{mode:?}");
        u.key(Key::ArrowRight);
        assert!(u.state().open.contains(&0), "the arrows still open it");
    }
}

#[test]
fn apg_without_selection_enter_and_a_click_open_a_parent_and_run_an_end_node() {
    let mut u = on_tree(S { mode: SelectionMode::None, ..S::default() });
    u.key(Key::Enter);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.click("Letters");
    u.click("letter-1A.docx");
    u.click("Letters");
    assert_eq!(u.state().log, ["open 0", "action 1 Keyboard", "open 10", "action 11 Mouse", "close 10"]);
}

#[test]
fn apg_multiple_selection_over_open_and_closed_nodes() {
    let mut u = on_tree(S { mode: SelectionMode::Multiple, open: open(&[0]), ..S::default() });
    u.key(Key::Space);
    for _ in 0..3 {
        u.chord(Modifiers::SHIFT, Key::ArrowDown);
    }
    assert_eq!(many(&u), [0, 1, 3, 6], "what shows, without the disabled one");
    u.key(Key::Home);
    u.key(Key::ArrowLeft);
    assert_eq!(many(&u), [0, 1, 3, 6], "closing deselects nothing");
    u.chord(Modifiers::COMMAND, Key::A);
    assert_eq!(many(&u), [0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11], "Ctrl+A: the whole tree");
    u.key(Key::Space);
    assert_eq!(many(&u), [1, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    u.key(Key::Escape);
    assert!(many(&u).is_empty());
}

#[test]
fn selection_follows_focus_when_asked() {
    let mut u = on_tree(S { follow: true, ..S::default() });
    u.key(Key::ArrowRight);
    assert_eq!(u.state().one, None, "opening isn't moving");
    u.key(Key::ArrowRight);
    assert_eq!(u.state().one, Some(1));
    u.key(Key::ArrowLeft);
    assert_eq!(u.state().one, Some(0));
}

#[test]
fn keys_the_tree_does_not_use_reach_the_app() {
    let mut u = on_tree(S::default());
    u.state_mut().left.clear();
    u.key(Key::ArrowLeft);
    u.key(Key::Escape);
    u.chord(Modifiers::ALT, Key::ArrowRight);
    u.key(Key::F2);
    assert_eq!(u.state().left, ["ArrowLeft", "Escape", "ArrowRight", "F2"]);
    assert!(u.state().log.is_empty());
    u.state_mut().left.clear();
    u.key(Key::ArrowRight);
    u.key(Key::ArrowDown);
    assert!(u.state().left.is_empty(), "used ones don't: {:?}", u.state().left);
}

// --- pointer --------------------------------------------------------------------------------

#[test]
fn react_aria_the_toggle_opens_and_closes_without_selecting() {
    let mut u = user(S { mode: SelectionMode::Multiple, ..S::default() });
    let chevron = toggle(&u, "Reports");
    u.hover_at(chevron);
    assert_eq!(u.state().over, Some(6));
    u.click_at(chevron);
    assert_eq!((u.state().log.clone(), many(&u)), (vec!["open 6".to_owned()], vec![]));
    assert_eq!((u.focused().as_deref(), at(&u).as_str()), (Some("Files"), "Reports"), "it becomes current");
    u.click_at(chevron);
    assert!(!u.state().open.contains(&6));
    u.tap_at(chevron);
    assert!(u.state().open.contains(&6) && many(&u).is_empty());
    // Where an end node has none, the node is pressed.
    let nothing = toggle(&u, "report-2.docx");
    u.click_at(nothing);
    assert_eq!(many(&u), [9]);
}

#[test]
fn a_click_on_the_node_selects_it_and_keeps_focus() {
    let mut u = user(S::default());
    u.click("Reports");
    assert_eq!((u.state().one, u.focused().as_deref(), at(&u).as_str()), (Some(6), Some("Files"), "Reports"));
    assert!(!u.state().open.contains(&6));
    assert_eq!(u.state().rings, 0, "no ring for the pointer");
    u.key(Key::ArrowUp);
    assert_eq!(u.state().rings, 1);
}

#[test]
fn a_double_click_on_a_toggle_opens_and_closes_and_never_acts() {
    let mut u = user(S { actions: true, ..S::default() });
    let chevron = toggle(&u, "Projects");
    u.click_at(chevron);
    u.click_at(chevron);
    assert_eq!(u.state().log, ["open 0", "close 0"]);
}

#[test]
fn a_disabled_parents_toggle_does_nothing() {
    let data = TreeData::new([N::new(0, "Locked").disabled(true).children([N::new(1, "Inside")]), N::new(2, "Free")]);
    let mut u = user(S { data, ..S::default() });
    let chevron = toggle(&u, "Locked");
    u.hover_at(chevron);
    assert_eq!(u.state().over, None, "it doesn't light up");
    u.click_at(chevron);
    assert_eq!((shown(&u).len(), u.state().log.len()), (2, 0));
}

#[test]
fn a_press_that_leaves_the_toggle_for_its_node_does_nothing() {
    let mut u = user(S::default());
    let (chevron, label) = (toggle(&u, "Projects"), u.rect("Projects").center() + egui::vec2(20.0, 0.0));
    u.drag(chevron, label, 4);
    assert_eq!((u.state().one, u.state().log.len()), (None, 0));
}

#[test]
fn a_finger_that_scrolls_neither_selects_nor_opens() {
    let mut u = user(S { data: numbered(40, 3), rows: Some(100.0), ..S::default() });
    for x in [toggle(&u, "Folder 3").x, u.rect("Folder 3").center().x] {
        let from = egui::pos2(x, u.get_by_role(Role::Tree).rect().bottom() - 10.0);
        u.touch_down(from);
        for i in 1..=6 {
            u.harness().event(Event::PointerMoved(from - egui::vec2(0.0, 8.0 * i as f32)));
            u.harness().step();
        }
        u.touch_up(from - egui::vec2(0.0, 48.0));
        u.frames(40);
    }
    // Not Folder 0: the press focused the tree, and the current node stays in it.
    assert!(!u.exists("Folder 1"), "it scrolled");
    assert_eq!((u.state().one, u.state().log.len()), (None, 0));
}

// --- screen readers -------------------------------------------------------------------------

#[test]
fn a_screen_reader_can_open_close_focus_and_choose() {
    let mut u = user(S { mode: SelectionMode::Multiple, ..S::default() });
    u.at("Reports", Action::Expand);
    assert_eq!((u.state().log.clone(), shown(&u).len()), (vec!["open 6".to_owned()], 5));
    u.at("report-1", Action::Focus);
    u.settle();
    assert_eq!((u.focused().as_deref(), at(&u).as_str()), (Some("Files"), "report-1"));
    u.at("report-2.docx", Action::Click);
    assert_eq!(many(&u), [9]);
    u.at("Reports", Action::Collapse);
    u.settle();
    assert_eq!((at(&u).as_str(), many(&u)), ("Reports", vec![9]));
    // Asking for what it already is does nothing.
    u.state_mut().log.clear();
    u.at("Reports", Action::Collapse);
    assert!(u.state().log.is_empty());
}

#[test]
fn apg_tree_session() {
    let mut u = user(S { open: open(&[6]), ..S::default() });
    u.tab_to("Files");
    assert_eq!(u.sr().last(), Some("Projects, tree view item, collapsed, 1 of 3, level 1"));
    u.spoken();
    u.key(Key::ArrowRight);
    assert_eq!(u.spoken(), ["expanded"]);
    u.key(Key::ArrowRight);
    assert_eq!(u.spoken().last().map(String::as_str), Some("project-1.docx, tree view item, 1 of 3, level 2"));
    u.key(Key::Space);
    assert_eq!(u.spoken(), ["selected"]);
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowLeft);
    u.key(Key::End);
    assert_snapshot!("sr_tree", u.sr().log().join("\n"));
}

// --- nodes that change, scrolling, containers ------------------------------------------------

#[test]
fn react_aria_children_loaded_when_a_node_opens() {
    let lazy = |kids: usize| TreeData::new([N::new(0, "Lazy").parent(true).children((1..=kids).map(|i| N::new(i, format!("Child {i}")))), N::new(9, "Last")]);
    let mut u = on_tree(S { data: lazy(0), ..S::default() });
    u.key(Key::ArrowRight);
    assert_eq!((u.state().log.clone(), at(&u).as_str()), (vec!["open 0".to_owned()], "Lazy"));
    assert_eq!(u.get_by_role_and_label(Role::TreeItem, "Lazy").accesskit_node().data().is_expanded(), Some(true));
    u.key(Key::ArrowRight);
    assert_eq!(at(&u), "Lazy", "nothing there yet");
    u.state_mut().data = lazy(3);
    u.settle();
    u.key(Key::ArrowRight);
    assert_eq!(at(&u), "Child 1");
}

#[test]
fn react_aria_closing_or_removing_around_the_current_node_keeps_a_current_node() {
    let mut u = on_tree(S { open: open(&[0, 3]), ..S::default() });
    for _ in 0..4 {
        u.key(Key::ArrowDown);
    }
    assert_eq!(at(&u), "project-3B.docx");
    u.state_mut().open = Expanded::new();
    u.settle();
    assert_eq!((u.focused().as_deref(), at(&u).as_str()), (Some("Files"), "Projects"));
    u.state_mut().data = TreeData::new([N::new(6, "Reports"), N::new(10, "Letters")]);
    u.settle();
    assert_eq!(at(&u), "Reports");
    u.state_mut().data = TreeData::new([]);
    u.settle();
    assert_eq!((u.focused().as_deref(), active(&u)), (Some("Files"), None), "empty: the tree keeps focus");
    u.state_mut().data = files();
    u.settle();
    assert_eq!(at(&u), "Projects", "filled again");
}

#[test]
fn a_long_tree_shows_only_its_rows_with_their_parents_and_follows_the_keyboard() {
    let mut u = on_tree(S { data: numbered(100, 100), open: Expanded::from_keys((0..100).map(|r| r * 101)), rows: Some(100.0), ..S::default() });
    let laid_out = shown(&u).len();
    assert!(laid_out <= 8, "{laid_out} nodes for 5 rows");
    let tree = u.get_by_role(Role::Tree).rect();
    for key in [Key::End, Key::ArrowUp, Key::Home, Key::PageDown, Key::PageDown] {
        u.key(key);
        let name = at(&u);
        assert!(tree.expand(0.5).contains_rect(u.rect(&name)), "{key:?}: {name} is in view");
        let n = u.get_by_role_and_label(Role::TreeItem, &name).accesskit_node();
        if name.starts_with("File") {
            assert_eq!((n.level(), bisque_test::set_position(&n).map(|p| p.1)), (Some(1), Some(100)), "{name}");
        }
    }
    u.key(Key::End);
    u.key(Key::ArrowLeft);
    assert_eq!(at(&u), "Folder 99", "from its last file to a parent far out of view");
    assert!(tree.expand(0.5).contains_rect(u.rect("Folder 99")));
    // Scrolled away with the wheel, the current node stays in the tree and keys go on from it.
    u.key(Key::Home);
    for _ in 0..10 {
        u.wheel_at(tree.center(), egui::vec2(0.0, -300.0));
    }
    assert!(!u.exists("File 0.0"), "scrolled away");
    assert_eq!(at(&u), "Folder 0");
    u.key(Key::ArrowDown);
    assert!(tree.expand(0.5).contains_rect(u.rect("File 0.0")));
}

#[test]
fn a_parent_scrolled_out_of_view_still_answers_a_screen_reader() {
    let mut u = user(S { data: numbered(3, 100), open: open(&[0, 101]), rows: Some(100.0), ..S::default() });
    let tree = u.get_by_role(Role::Tree).rect();
    for _ in 0..3 {
        u.wheel_at(tree.center(), egui::vec2(0.0, -300.0));
    }
    let far = shown(&u);
    assert!(!far.contains(&"File 0.0".to_owned()), "scrolled: {far:?}");
    let child = u.query_all_by_role(Role::TreeItem).find(|n| n.accesskit_node().level() == Some(1)).unwrap().accesskit_node();
    assert_eq!(child.parent().and_then(|g| g.parent()).and_then(|p| p.label()).as_deref(), Some("Folder 0"));
    assert_eq!(bisque_test::set_position(&child).map(|p| p.1), Some(100));
    u.at("Folder 0", Action::Click);
    assert_eq!(u.state().one, Some(0));
    u.at("Folder 0", Action::Collapse);
    assert!(!u.state().open.contains(&0));
}

#[derive(Default)]
struct Two {
    open: Expanded<usize>,
    inner: Expanded<usize>,
    a: Option<usize>,
    b: Option<usize>,
}

#[test]
fn two_trees_with_one_name_and_a_tree_in_a_toolbar_stay_apart() {
    let data = files();
    let h = Harness::builder().with_size(egui::vec2(500.0, 600.0)).build_ui_state(
        move |ui, s: &mut Two| {
            Tree::single("Files", &data, &mut s.open, &mut s.a).show(ui, |ui, i, _| drop(ui.label(&i.label)));
            Toolbar::new("Tools").show(ui, |ui| {
                bisque_ui::Button::new("Cut").show(ui, |ui, _| ui.label("Cut"));
                Tree::single("Files", &data, &mut s.inner, &mut s.b).show(ui, |ui, i, _| drop(ui.label(&i.label)));
            });
        },
        Two::default(),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab();
    u.key(Key::Space);
    u.key(Key::ArrowRight);
    assert_eq!((u.state().a, u.state().b, u.state().open.contains(&0)), (Some(0), None, true));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Files"), "the toolbar's other item");
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    u.key(Key::ArrowRight);
    assert_eq!((u.state().a, u.state().b, u.state().inner.contains(&6)), (Some(0), Some(6), true), "its keys are its own");
}

// --- battle ---------------------------------------------------------------------------------

fn press(key: Key) -> [Event; 2] {
    [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE })
}

#[test]
fn many_keys_in_one_frame_all_count_in_order() {
    let mut u = on_tree(S { mode: SelectionMode::Multiple, ..S::default() });
    let keys = [Key::ArrowRight, Key::ArrowRight, Key::Space, Key::ArrowDown, Key::ArrowRight, Key::ArrowRight, Key::Space, Key::ArrowLeft, Key::ArrowLeft];
    u.one_frame(keys.into_iter().flat_map(press));
    assert_eq!((many(&u), at(&u).as_str()), (vec![1, 4], "project-3"));
    assert_eq!(u.state().log, ["changed Keyboard", "open 0", "open 3", "close 3"]);
}

#[test]
fn two_clicks_on_a_toggle_in_one_frame_cancel_out() {
    let mut u = user(S::default());
    let pos = toggle(&u, "Projects");
    u.hover_at(pos);
    let click = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    u.one_frame([click(true), click(false), click(true), click(false)]);
    assert!(!u.state().open.contains(&0));
    u.frames(40);
    u.one_frame([click(true), click(false)]);
    assert!(u.state().open.contains(&0));
}

#[test]
fn held_keys_walk_in_and_out_but_select_once() {
    let mut u = on_tree(S { mode: SelectionMode::Multiple, ..S::default() });
    u.hold(Key::Space, 20);
    u.let_go(Key::Space);
    assert_eq!((many(&u), u.state().log.len()), (vec![0], 1));
    u.hold(Key::ArrowRight, 20);
    u.let_go(Key::ArrowRight);
    assert_eq!(at(&u), "project-1.docx");
    u.hold(Key::ArrowLeft, 20);
    u.let_go(Key::ArrowLeft);
    assert_eq!((at(&u).as_str(), u.state().open.contains(&0)), ("Projects", false));
}

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// A random forest as (parent of each node, the tree); keys count in reading order.
fn random(r: &mut Rng, n: usize, off: usize) -> (Vec<Option<usize>>, Vec<bool>, TreeData<usize>) {
    let (mut parents, mut path) = (Vec::new(), Vec::<usize>::new());
    for i in 0..n {
        path.truncate(r.next(path.len() + 1));
        parents.push(path.last().copied());
        path.push(i);
    }
    let disabled: Vec<bool> = (0..n).map(|_| r.next(off) == 0).collect();
    fn build(i: usize, parents: &[Option<usize>], off: &[bool]) -> N {
        let kids: Vec<N> = (i + 1..parents.len()).filter(|&c| parents[c] == Some(i)).map(|c| build(c, parents, off)).collect();
        N::new(i, format!("Node {i}")).disabled(off[i]).children(kids)
    }
    let roots: Vec<N> = (0..n).filter(|&i| parents[i].is_none()).map(|i| build(i, &parents, &disabled)).collect();
    let data = TreeData::new(roots);
    (parents, disabled, data)
}

/// The widget against a model a few lines long, on random trees with disabled nodes.
#[test]
fn keys_on_random_trees_match_the_model() {
    for seed in 1..=30u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let n = 2 + r.next(12);
        let (parents, off, data) = random(&mut r, n, 6);
        let mut opened: BTreeSet<usize> = (0..n).filter(|_| r.next(2) == 0).collect();
        let rows = (r.next(2) == 0).then_some(60.0);
        let up = |i: usize| std::iter::successors(parents[i], |&p| parents[p]);
        let has_kids = |i: usize| parents.contains(&Some(i));
        let usable = |opened: &BTreeSet<usize>| (0..n).filter(|&i| !off[i] && up(i).all(|p| opened.contains(&p))).collect::<Vec<_>>();
        let s = S { data, open: Expanded::from_keys(opened.iter().copied()), mode: SelectionMode::Multiple, rows, ..S::default() };
        let mut u = on_tree(s);
        let Some(mut at) = usable(&opened).first().copied() else {
            assert_eq!(active(&u), None);
            continue;
        };
        let mut chosen = BTreeSet::new();
        for step in 0..40 {
            let on = usable(&opened);
            let i = on.iter().position(|&k| k == at).unwrap();
            let key = [Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::ArrowRight, Key::Home, Key::End, Key::Space][r.next(8)];
            u.key(key);
            match key {
                Key::ArrowUp => at = on[i.saturating_sub(1)],
                Key::ArrowDown => at = on[(i + 1).min(on.len() - 1)],
                Key::Home => at = on[0],
                Key::End => at = on[on.len() - 1],
                Key::ArrowRight if has_kids(at) && opened.insert(at) => {}
                Key::ArrowRight => at = (0..n).find(|&c| has_kids(at) && parents[c] == Some(at) && !off[c]).unwrap_or(at),
                Key::ArrowLeft if has_kids(at) && opened.remove(&at) => {}
                Key::ArrowLeft => at = up(at).find(|&p| !off[p]).unwrap_or(at),
                _ => {
                    if !chosen.remove(&at) {
                        chosen.insert(at);
                    }
                }
            }
            assert_eq!(active(&u), Some(format!("Node {at}")), "seed {seed} step {step} {key:?}");
            assert_eq!(many(&u), chosen.iter().copied().collect::<Vec<_>>(), "seed {seed} step {step}");
            assert!((0..n).all(|k| !has_kids(k) || u.state().open.contains(&k) == opened.contains(&k)), "seed {seed} step {step}");
        }
    }
}

/// Keys, clicks, wheel, taps, screen-reader actions and changing nodes: every frame is linted by
/// the driver, nothing disabled is ever selected, and focus never gets stuck.
#[test]
fn a_storm_of_input_keeps_the_tree_valid_and_the_selection_legal() {
    let keys = [
        Key::ArrowDown,
        Key::ArrowUp,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::Home,
        Key::End,
        Key::PageDown,
        Key::Space,
        Key::Enter,
        Key::Escape,
        Key::A,
        Key::Tab,
    ];
    let mods = [Modifiers::NONE, Modifiers::NONE, Modifiers::SHIFT, Modifiers::COMMAND, Modifiers::COMMAND | Modifiers::SHIFT];
    for seed in 1..=10u64 {
        let mut r = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let mode = [SelectionMode::Multiple, SelectionMode::Multiple, SelectionMode::None][seed as usize % 3];
        let mut u = user(S { mode, follow: seed % 2 == 0, rows: (seed % 4 != 0).then_some(80.0), rtl: seed % 5 == 0, ..S::default() });
        for step in 0..100 {
            let pos = egui::pos2(r.next(160) as f32, r.next(260) as f32);
            match r.next(11) {
                0..=3 => u.chord(mods[r.next(mods.len())], keys[r.next(keys.len())]),
                4 | 5 => u.click_at(pos),
                6 => u.wheel_at(pos, egui::vec2(0.0, r.next(200) as f32 - 100.0)),
                7 => u.tap_at(pos),
                8 => u.type_text(["p", "n", "r", " ", "*"][r.next(5)]),
                9 => {
                    let names = shown(&u);
                    if !names.is_empty() {
                        let action = [Action::Expand, Action::Collapse, Action::Click, Action::Focus][r.next(4)];
                        u.at(&names[r.next(names.len())], action);
                    }
                }
                _ => {
                    let n = r.next(30);
                    let data = random(&mut r, n, 4).2;
                    u.state_mut().many = Selection::new();
                    u.state_mut().data = data;
                    u.settle();
                }
            }
            let s = u.state();
            assert!(many(&u).iter().all(|k| !s.data.items().item(k).unwrap().disabled), "seed {seed} step {step}");
        }
        u.tab_to("Before");
        u.tab_to("After");
        assert_eq!(u.state().busy, 0, "seed {seed}: nothing stuck");
    }
}

#[test]
fn speed_a_ten_thousand_node_tree_stays_fast() {
    let open = Expanded::from_keys((0..100).map(|r| r * 100));
    let mut h =
        harness(S { data: numbered(100, 99), open, rows: Some(200.0), mode: SelectionMode::Multiple, many: Selection::from_keys(0..10_000), ..S::default() });
    h.key_press(Key::Tab);
    h.key_press(Key::Tab);
    h.run_steps(3);
    let mut timed = |what: &str, key: Key| {
        let start = std::time::Instant::now();
        for _ in 0..60 {
            h.event(Event::Key { key, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE });
            h.step();
        }
        let per = start.elapsed() / 60;
        eprintln!("10k nodes, all selected, {what}: {per:?} per frame");
        assert!(per < std::time::Duration::from_millis(8), "{what}: {per:?} per frame");
    };
    timed("arrow held", Key::ArrowDown);
    timed("a wide tree walked closed", Key::ArrowLeft);
}

#[test]
fn how_it_was_pressed_is_reported() {
    let mut u = user(S::default());
    u.at("Projects", Action::Click);
    assert_eq!(u.focused().as_deref(), Some("Files"), "it takes the focus along");
    u.tap("Reports");
    u.click("Letters");
    u.key(Key::Home);
    u.key(Key::Space);
    let how = [PointerType::Virtual, PointerType::Touch, PointerType::Mouse, PointerType::Keyboard].map(|p| format!("changed {p:?}"));
    assert_eq!(u.state().log, how);
}
