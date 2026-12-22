use super::*;
use proptest::prelude::*;

type N = TreeNode<&'static str>;
const NONE: Modifiers = Modifiers { shift: false, toggle: false };
const SHIFT: Modifiers = Modifiers { shift: true, toggle: false };

/// The APG file tree in small: two folders, one of them nested, and a file.
fn files() -> TreeData<&'static str> {
    TreeData::new([
        N::new("projects", "Projects").children([
            N::new("p1", "project-1.docx"),
            N::new("p3", "project-3").children([N::new("p3a", "project-3A.docx"), N::new("p3b", "project-3B.docx")]),
            N::new("p4", "project-4").disabled(true),
        ]),
        N::new("reports", "Reports").children([N::new("r1", "report-1.docx")]),
        N::new("letter", "Letter"),
    ])
}

struct T {
    data: TreeData<&'static str>,
    mode: SelectionMode,
    actions: bool,
    tree: Tree<&'static str>,
    selection: Selection<&'static str>,
    expanded: Expanded<&'static str>,
}

impl T {
    fn new(open: &[&'static str], mode: SelectionMode) -> Self {
        let mut t =
            T { data: files(), mode, actions: false, tree: Tree::default(), selection: Selection::new(), expanded: Expanded::from_keys(open.iter().copied()) };
        t.sync();
        let data = t.data.clone();
        t.tree.focus_in(&props(&data, mode, false), &t.selection);
        t
    }
    fn sync(&mut self) -> bool {
        self.tree.sync(&props(&self.data, self.mode, self.actions), &self.expanded)
    }
    fn key(&mut self, key: Key) -> Outcome<&'static str> {
        self.key_with(key, NONE)
    }
    fn key_with(&mut self, key: Key, m: Modifiers) -> Outcome<&'static str> {
        self.tree.key(&props(&self.data, self.mode, self.actions), &mut self.selection, &mut self.expanded, key, m)
    }
    fn press(&mut self, key: &'static str) -> Outcome<&'static str> {
        self.tree.press(&props(&self.data, self.mode, self.actions), &mut self.selection, &mut self.expanded, &key, PointerType::Mouse, NONE, false)
    }
    fn at(&self) -> &'static str {
        self.tree.active().copied().unwrap_or("-")
    }
    fn shown(&self) -> Vec<&'static str> {
        self.tree.visible().items.items().iter().map(|i| i.key).collect()
    }
    fn chosen(&self) -> Vec<&'static str> {
        self.selection.keys_in_order(self.data.items(), &config(self.mode)).copied().collect()
    }
}

fn config(mode: SelectionMode) -> SelectionConfig {
    SelectionConfig { mode, ..SelectionConfig::MULTIPLE }
}

fn props<'a>(data: &'a TreeData<&'static str>, mode: SelectionMode, actions: bool) -> Props<'a, &'static str> {
    Props { data, selection: config(mode), page: 3, actions }
}

use listbox::Key as L;
use Key::{Close, List, Open, OpenSiblings};

#[test]
fn nodes_know_their_place() {
    let d = files();
    let p = |k| d.place_of(&k).unwrap();
    assert_eq!((p("projects").level, p("projects").position, p("projects").siblings, p("projects").end), (0, 0, 3, 6));
    assert_eq!((p("p3b").level, p("p3b").position, p("p3b").siblings, p("p3b").parent), (2, 1, 2, d.items().index_of(&"p3")));
    assert_eq!((p("letter").is_parent, p("reports").is_parent, p("letter").position), (false, true, 2));
    let at = d.items().index_of(&"p3a").unwrap();
    assert_eq!(d.ancestors(at).map(|i| d.items().items()[i].key).collect::<Vec<_>>(), ["p3", "projects"]);
}

#[test]
fn only_nodes_in_open_parents_show() {
    let mut t = T::new(&["p3"], SelectionMode::Single);
    assert_eq!(t.shown(), ["projects", "reports", "letter"], "open inside a closed one doesn't show");
    t.expanded.set(&"projects", true);
    t.sync();
    assert_eq!(t.shown(), ["projects", "p1", "p3", "p3a", "p3b", "p4", "reports", "letter"]);
}

#[test]
fn apg_right_opens_then_goes_to_the_first_child() {
    let mut t = T::new(&[], SelectionMode::Single);
    let out = t.key(Open);
    assert_eq!((t.at(), out.toggled.as_slice(), out.handled), ("projects", &[("projects", true)][..], true));
    t.key(Open);
    assert_eq!(t.at(), "p1");
    let out = t.key(Open);
    assert_eq!((t.at(), out.handled), ("p1", false), "an end node: nothing");
}

#[test]
fn apg_left_closes_then_goes_to_the_parent() {
    let mut t = T::new(&["projects", "p3"], SelectionMode::Single);
    t.tree.activate(&props(&t.data, t.mode, false), &"p3b");
    t.key(Close);
    assert_eq!(t.at(), "p3");
    let out = t.key(Close);
    assert_eq!((t.at(), out.toggled.as_slice()), ("p3", &[("p3", false)][..]));
    t.key(Close);
    assert_eq!(t.at(), "projects");
    t.key(Close);
    let out = t.key(Close);
    assert_eq!((t.at(), out.handled), ("projects", false), "a closed root: nothing");
}

#[test]
fn apg_star_opens_the_siblings_only() {
    let mut t = T::new(&[], SelectionMode::Single);
    let out = t.key(OpenSiblings);
    assert_eq!(out.toggled, [("projects", true), ("reports", true)]);
    assert_eq!((t.at(), t.expanded.contains(&"p3")), ("projects", false));
    t.key(Open);
    let out = t.key(OpenSiblings);
    assert_eq!(out.toggled, [("p3", true)]);
    assert!(!t.key(OpenSiblings).handled, "all open: the app may have it");
    // Below the top too: not what is in the siblings.
    let folder = |k: &'static str, inner: &'static str| N::new(k, k).children([N::new(inner, inner).parent(true)]);
    t.data = TreeData::new([N::new("top", "top").children([folder("a", "a1"), folder("b", "b1")])]);
    t.expanded.set(&"top", true);
    t.sync();
    t.tree.activate(&props(&t.data, t.mode, false), &"a");
    assert_eq!(t.key(OpenSiblings).toggled, [("a", true), ("b", true)]);
}

#[test]
fn apg_moving_skips_what_does_not_show_and_what_is_disabled() {
    let mut t = T::new(&["projects"], SelectionMode::Single);
    t.key(List(L::End));
    assert_eq!(t.at(), "letter");
    t.key(List(L::Prev));
    t.key(List(L::Prev));
    assert_eq!(t.at(), "p3", "past the disabled project-4 and nothing of the closed ones");
}

#[test]
fn closing_around_the_current_node_makes_the_closed_one_current() {
    let mut t = T::new(&["projects", "p3"], SelectionMode::Single);
    t.tree.activate(&props(&t.data, t.mode, false), &"p3a");
    // The app closes the outermost.
    t.expanded.set(&"projects", false);
    assert!(t.sync());
    assert_eq!(t.at(), "projects");
}

#[test]
fn a_removed_current_node_hands_over_to_the_one_in_its_place() {
    let mut t = T::new(&["projects"], SelectionMode::Single);
    t.tree.activate(&props(&t.data, t.mode, false), &"p1");
    t.data = TreeData::new([N::new("projects", "Projects").children([N::new("p3", "project-3")]), N::new("letter", "Letter")]);
    assert!(t.sync());
    assert_eq!(t.at(), "p3");
}

#[test]
fn apg_entering_goes_to_the_selected_node_or_the_closed_one_around_it() {
    let mut t = T::new(&["projects"], SelectionMode::Single);
    t.selection = Selection::from_keys(["p3b"]);
    let data = t.data.clone();
    t.tree.focus_in(&props(&data, t.mode, false), &t.selection);
    assert_eq!(t.at(), "p3");
    t.selection = Selection::from_keys(["letter"]);
    t.tree.focus_in(&props(&data, t.mode, false), &t.selection);
    assert_eq!(t.at(), "letter");
}

#[test]
fn without_selection_a_press_opens_a_parent_and_acts_on_an_end_node() {
    let mut t = T::new(&[], SelectionMode::None);
    assert_eq!(t.press("projects").toggled, [("projects", true)]);
    assert_eq!(t.key(List(L::Enter)).toggled, [("projects", false)]);
    let out = t.press("letter");
    assert_eq!((out.action, out.toggled.len()), (Some("letter"), 0));
    t.actions = true;
    let out = t.press("projects");
    assert_eq!((out.action, out.toggled.len()), (Some("projects"), 0), "with actions it acts (React Aria)");
}

#[test]
fn react_aria_with_selection_a_press_selects_and_opens_nothing() {
    let mut t = T::new(&["projects"], SelectionMode::Multiple);
    let out = t.press("projects");
    assert_eq!((out.changed, out.toggled.len(), t.chosen()), (true, 0, vec!["projects"]));
    t.key(List(L::Enter));
    assert!(t.chosen().is_empty() && t.expanded.contains(&"projects"));
}

#[test]
fn apg_select_all_takes_closed_nodes_and_deselecting_one_keeps_them() {
    let mut t = T::new(&[], SelectionMode::Multiple);
    assert!(t.key(List(L::SelectAll)).changed);
    assert_eq!(t.chosen(), ["projects", "p1", "p3", "p3a", "p3b", "reports", "r1", "letter"]);
    t.key(List(L::Next));
    assert!(t.selection.is_all(), "moving changes nothing");
    t.key(List(L::Space));
    assert_eq!(t.chosen(), ["projects", "p1", "p3", "p3a", "p3b", "r1", "letter"], "only reports is dropped");
}

#[test]
fn a_range_runs_over_what_shows() {
    let mut t = T::new(&["projects"], SelectionMode::Multiple);
    t.key(List(L::Space));
    for _ in 0..3 {
        t.key_with(List(L::Next), SHIFT);
    }
    assert_eq!(t.chosen(), ["projects", "p1", "p3", "reports"], "not project-3's hidden children");
    t.expanded.set(&"projects", false);
    t.sync();
    assert_eq!(t.chosen(), ["projects", "p1", "p3", "reports"], "closing deselects nothing");
}

#[test]
fn typeahead_only_finds_what_shows() {
    let mut t = T::new(&[], SelectionMode::Single);
    let data = t.data.clone();
    let p = props(&data, SelectionMode::Single, false);
    assert!(t.tree.type_char(&p, &mut t.selection, 'r', 0.0).handled);
    assert_eq!(t.at(), "reports");
    let mut u = T::new(&["reports"], SelectionMode::Single);
    for ch in "report-".chars() {
        u.tree.type_char(&p, &mut u.selection, ch, 0.1);
    }
    assert_eq!(u.at(), "r1");
}

#[test]
fn a_parent_without_children_yet_opens_and_a_disabled_one_does_not() {
    let mut t = T::new(&[], SelectionMode::None);
    t.data = TreeData::new([N::new("lazy", "Lazy").parent(true), N::new("off", "Off").disabled(true).children([N::new("in", "In")])]);
    t.sync();
    t.tree.activate(&props(&t.data, t.mode, false), &"lazy");
    assert_eq!(t.key(Open).toggled, [("lazy", true)]);
    assert!(!t.key(Open).handled, "no children to go to");
    t.key(OpenSiblings);
    assert!(!t.expanded.contains(&"off"));
    // The app opens it: its children can be used, and Left has no parent to go to.
    t.expanded.set(&"off", true);
    t.sync();
    t.key(List(L::End));
    assert_eq!(t.at(), "in");
    assert!(!t.key(Close).handled);
}

#[test]
fn a_very_deep_tree_is_fine() {
    let mut node = TreeNode::new(0u32, "0");
    for i in 1..100_000u32 {
        node = TreeNode::new(i, "n").children([node]);
    }
    let d = TreeData::new([node]);
    assert_eq!((d.items().len(), d.place(99_999).level, d.place(0).end), (100_000, 99_999, 100_000));
    let mut open = Expanded::new();
    open.reveal(&d, &0);
    assert_eq!(open.keys().count(), 99_999);
}

/// A random forest: each node's parent is an earlier node or none.
fn forest(parents: &[usize], off: &[bool]) -> TreeData<usize> {
    fn build(at: usize, parents: &[usize], off: &[bool]) -> TreeNode<usize> {
        let kids = (at + 1..parents.len()).filter(|&c| parents[c] % (c + 1) == at + 1).map(|c| build(c, parents, off));
        TreeNode::new(at, format!("n{at}")).disabled(off[at]).children(kids.collect::<Vec<_>>())
    }
    TreeData::new((0..parents.len()).filter(|&c| parents[c].is_multiple_of(c + 1)).map(|c| build(c, parents, off)).collect::<Vec<_>>())
}

proptest! {
    /// Whatever is pressed: the current node shows and is enabled, the visible list is exactly the
    /// nodes whose ancestors are open, and each open or close is reported.
    #[test]
    fn any_keys_keep_the_tree_consistent(
        parents in prop::collection::vec(0usize..40, 1..14),
        off in prop::collection::vec(prop::bool::weighted(0.15), 14),
        open in prop::collection::vec(any::<bool>(), 14),
        mode in 0usize..3,
        steps in prop::collection::vec((0usize..14, any::<bool>(), any::<bool>(), 0usize..14), 1..40),
    ) {
        let data = forest(&parents, &off);
        let n = parents.len();
        prop_assert_eq!(data.items().len(), n);
        let config = config([SelectionMode::None, SelectionMode::Single, SelectionMode::Multiple][mode]);
        let props = Props { data: &data, selection: config, page: 2, actions: false };
        let mut expanded = Expanded::from_keys((0..n).filter(|&i| open[i]));
        let (mut tree, mut selection) = (Tree::default(), Selection::new());
        tree.sync(&props, &expanded);
        tree.focus_in(&props, &selection);
        for (what, shift, toggle, at) in steps {
            let m = Modifiers { shift, toggle };
            let (was, chosen) = (expanded.clone(), selection.clone());
            let keys = [L::Next, L::Prev, L::Home, L::End, L::PageDown, L::PageUp, L::Space, L::Enter, L::SelectAll, L::Escape];
            let out = match what {
                0..=9 => tree.key(&props, &mut selection, &mut expanded, List(keys[what]), m),
                10 => tree.key(&props, &mut selection, &mut expanded, Open, m),
                11 => tree.key(&props, &mut selection, &mut expanded, Close, m),
                12 => tree.key(&props, &mut selection, &mut expanded, OpenSiblings, m),
                _ => {
                    expanded.set(&(at % n), shift);
                    tree.sync(&props, &expanded);
                    // As the egui layer does while it has focus: nodes may show only now.
                    if tree.active().is_none() {
                        tree.focus_in(&props, &selection);
                    }
                    continue;
                }
            };
            let mut expect = was;
            for (k, open) in &out.toggled {
                prop_assert!(expect.set(k, *open), "reported a change that wasn't one");
                prop_assert!(!data.items().item(k).unwrap().disabled);
            }
            prop_assert_eq!(&expect, &expanded);
            prop_assert_eq!(out.changed, chosen.keys_in_order(data.items(), &config).ne(selection.keys_in_order(data.items(), &config)));
            prop_assert!(!(out.changed && !out.toggled.is_empty()), "one key does one thing");
            let show: Vec<usize> = (0..n).filter(|&i| data.ancestors(i).all(|a| expanded.contains(&data.items().items()[a].key))).collect();
            prop_assert_eq!(&tree.visible().nodes, &show);
            let usable = show.iter().any(|&i| !data.items().is_disabled(i));
            match tree.active() {
                Some(k) => prop_assert!(tree.visible().items.item(k).is_some_and(|i| !i.disabled)),
                None => prop_assert!(!usable, "nothing current though something could be"),
            }
            prop_assert!(selection.keys_in_order(data.items(), &config).all(|k| !data.items().item(k).unwrap().disabled));
            prop_assert!(config.mode != SelectionMode::Single || selection.keys_in_order(data.items(), &config).count() <= 1);
        }
    }
}
