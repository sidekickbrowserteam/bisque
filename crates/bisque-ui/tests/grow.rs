//! A list that grows and is scrolled in the same frame stays where it was scrolled to. egui takes
//! the new place for one past the old end, and would spring back from it.

use bisque_test::User;
use bisque_ui::combobox::{ComboboxLook, InputState, OptionState, TriggerState};
use bisque_ui::core::Collection;
use bisque_ui::{Column, Combobox, Expanded, Grid, Item, ListBox, Tree, TreeData, TreeNode};
use egui::{Event, Key, Modifiers, Rect};
use egui_kittest::Harness;

/// Says which options it draws.
struct Look<F>(F);

impl<F: FnMut(&egui::Ui, Rect, &str)> ComboboxLook<usize> for Look<F> {
    fn input(&mut self, _: &egui::Ui, _: Rect, _: &InputState) {}
    fn trigger(&mut self, _: &egui::Ui, _: Rect, _: &TriggerState) {}
    fn popup(&mut self, _: &egui::Ui, _: Rect) {}
    fn empty(&mut self, _: &egui::Ui, _: Rect, _: &str) {}
    fn option(&mut self, ui: &egui::Ui, rect: Rect, item: &Item<usize>, _: &OptionState) {
        self.0(ui, rect, &item.label);
    }
}

struct S {
    what: &'static str,
    items: Collection<usize>,
    tree: TreeData<usize>,
    chosen: Option<usize>,
    open: Expanded<usize>,
    /// The last row, if it is in view.
    last: Option<Rect>,
}

fn grown(what: &'static str, n: usize) -> S {
    let label = |i| format!("Row {i}");
    S {
        what,
        items: Collection::new((0..n).map(|i| Item::new(i, label(i))).collect()),
        tree: TreeData::new((0..n).map(|i| TreeNode::new(i, label(i)))),
        chosen: None,
        open: Default::default(),
        last: None,
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    let S { what, items, tree, chosen, open, last } = s;
    *last = None;
    let end = format!("Row {}", items.len() - 1);
    let mut at = |ui: &egui::Ui, r: Rect, label: &str| {
        if label == end && ui.clip_rect().expand(0.5).contains_rect(r) {
            *last = Some(r);
        }
    };
    let mut row = |ui: &mut egui::Ui, label: &str| {
        let r = ui.label(label).rect;
        at(ui, r, label);
    };
    match *what {
        "list" => drop(ListBox::single("It", items, chosen).show_rows(ui, 24.0, 120.0, |ui, i, _| row(ui, &i.label))),
        "tree" => drop(Tree::single("It", tree, open, chosen).show_rows(ui, 24.0, 120.0, |ui, i, _| row(ui, &i.label))),
        "grid" => {
            let columns = [Column::new("A")];
            let look = |ui: &mut egui::Ui, h: &bisque_ui::GridHeader<'_>| drop(ui.label(h.label));
            Grid::single("It", &columns, items, chosen).max_height(120.0).show(ui, look, |ui, c| row(ui, &c.row.label));
        }
        _ => drop(Combobox::new("It", items.items(), chosen).show(ui, &mut Look(at))),
    }
}

#[test]
fn it_stays_at_the_end_it_was_sent_to_while_growing() {
    for what in ["list", "tree", "grid", "combobox"] {
        let h = Harness::builder().with_size(egui::vec2(300.0, 200.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, grown(what, 60));
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        u.tab_to("It");
        u.key(Key::PageDown);
        if what == "combobox" {
            u.key(Key::ArrowDown);
            u.key(Key::Escape);
        }
        *u.state_mut() = grown(what, 500);
        let end = Event::Key { key: Key::End, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND };
        let plain = Event::Key { key: Key::End, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
        // On a closed one Up opens the list at its last option.
        let up = Event::Key { key: Key::ArrowUp, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
        u.one_frame(match what {
            "grid" => vec![end],
            "combobox" => vec![up],
            _ => vec![plain],
        });
        u.frames(60);
        assert!(u.state().last.is_some(), "{what}: the last row is in view");
    }
}
