//! TagGroup: the reference tests that `tag_group.rs` didn't have, and Escape in a grid. Ledger:
//! `spec/ported/taggroup.tsv`.

use bisque_test::User;
use bisque_ui::{Collection, Column, Dialog, Grid, GridCell, Item, TagGroup};
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    tags: Collection<&'static str>,
    one: Option<&'static str>,
    removable: bool,
    keep: bool,
    grid: bool,
    dialog: bool,
    banner: bool,
    size: Option<f64>,
    log: Vec<String>,
}

fn tags(names: &[&'static str]) -> Collection<&'static str> {
    Collection::new(names.iter().map(|n| Item::new(*n, *n)).collect())
}

fn group(ui: &mut egui::Ui, s: &mut S) {
    if s.grid {
        let columns = [Column::new("Name")];
        let cell = |ui: &mut egui::Ui, c: &mut GridCell<'_, &'static str>| c.text(ui, c.row.key);
        Grid::single("Animals", &columns, &s.tags, &mut s.one).keep_on_escape(s.keep).show(ui, |ui, h| drop(ui.label(h.label)), |ui, c| drop(cell(ui, c)));
        return;
    }
    let out = TagGroup::single("Animals", &s.tags, &mut s.one).removable(s.removable).keep_on_escape(s.keep).show(ui, |ui, item, tag| {
        ui.label(&item.label);
        tag.remove(ui, |ui, _| drop(ui.label("x")));
    });
    if !out.removed.is_empty() {
        s.log.push(format!("removed {:?}", out.removed));
        s.tags = Collection::new(s.tags.items().iter().filter(|t| !out.removed.contains(&t.key)).cloned().collect());
    }
    if out.changed.is_some() {
        s.log.push(format!("chose {:?} at size {}", s.one, s.size.unwrap_or_default()));
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.banner {
        ui.label("Saved");
    }
    bisque_ui::NumberField::new("Size", &mut s.size).show(ui, |ui, f| drop(f.input(ui, 60.0)));
    if s.dialog {
        let mut open = true;
        Dialog::new("Choose", &mut open).show(ui.ctx(), |ui, d| {
            d.title(ui, "Choose", |ui| ui.label("Choose"));
            group(ui, s);
        });
        s.dialog = open;
    } else {
        group(ui, s);
    }
    bisque_ui::Button::new("After").show(ui, |ui, _| ui.label("After"));
}

type U = User<'static, S>;

fn start(f: impl FnOnce(&mut S)) -> U {
    let mut s = S {
        tags: tags(&["Cat", "Dog", "Fox"]),
        one: None,
        removable: true,
        keep: false,
        grid: false,
        dialog: false,
        banner: false,
        size: Some(1.0),
        log: Vec::new(),
    };
    f(&mut s);
    let h = Harness::builder().with_size(egui::vec2(500.0, 300.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn at(u: &U) -> Option<String> {
    u.get_by_role(Role::Grid).accesskit_node().active_descendant().and_then(|n| n.label())
}

fn shown(u: &U) -> Vec<String> {
    u.query_all_by_role(Role::GridCell).filter_map(|n| n.accesskit_node().label()).collect()
}

fn focus(u: &U) -> String {
    u.focused().unwrap_or_default()
}

#[test]
fn react_aria_new_tags_come_in_order_and_the_current_one_stays() {
    let mut u = start(|_| {});
    u.click("Dog");
    u.state_mut().tags = tags(&["Ant", "Cat", "Cow", "Dog", "Fox", "Owl"]);
    u.settle();
    assert_eq!(shown(&u), ["Ant", "Cat", "Cow", "Dog", "Fox", "Owl"]);
    assert_eq!((focus(&u).as_str(), at(&u).as_deref(), u.state().one), ("Animals", Some("Dog"), Some("Dog")));
    u.key(Key::ArrowLeft);
    assert_eq!(at(&u).as_deref(), Some("Cow"));
}

#[test]
fn spectrum_the_group_remembers_its_tag_and_is_reached_both_ways() {
    let mut u = start(|s| s.removable = false);
    u.tab_to("Animals");
    u.key(Key::ArrowRight);
    assert_eq!(at(&u).as_deref(), Some("Dog"));
    u.tab();
    assert_eq!(focus(&u), "After");
    u.shift_tab();
    assert_eq!((focus(&u).as_str(), at(&u).as_deref()), ("Animals", Some("Dog")));
    u.shift_tab();
    assert_eq!(focus(&u), "Size");
    u.tab();
    assert_eq!((focus(&u).as_str(), at(&u).as_deref()), ("Animals", Some("Dog")));
}

#[test]
fn spectrum_space_removes_nothing_and_selects() {
    let mut u = start(|_| {});
    u.tab_to("Animals");
    u.key(Key::Space);
    assert_eq!((shown(&u).len(), u.state().one), (3, Some("Cat")));
    u.key(Key::Delete);
    u.settle();
    assert_eq!((shown(&u), at(&u).as_deref()), (vec!["Dog".to_owned(), "Fox".to_owned()], Some("Dog")));
}

#[test]
fn react_aria_the_last_tag_gone_the_one_before_it_is_current() {
    let mut u = start(|_| {});
    u.click("Fox");
    u.key(Key::Backspace);
    u.settle();
    assert_eq!((focus(&u).as_str(), at(&u).as_deref()), ("Animals", Some("Dog")));
    // Two at once, the app's doing.
    u.state_mut().tags = tags(&["Cat"]);
    u.settle();
    assert_eq!((focus(&u).as_str(), at(&u).as_deref()), ("Animals", Some("Cat")));
}

#[test]
fn react_aria_escape_can_be_kept_from_clearing_in_tags_and_in_a_grid() {
    for grid in [false, true] {
        for keep in [false, true] {
            let mut u = start(|s| (s.grid, s.keep, s.one, s.dialog) = (grid, keep, Some("Dog"), true));
            u.tab_to("Animals");
            u.key(Key::Escape);
            u.settle();
            let want = if keep { (Some("Dog"), false) } else { (None, true) };
            assert_eq!((u.state().one, u.state().dialog), want, "grid {grid}, keep {keep}");
        }
    }
}

#[test]
fn a_tag_and_a_row_are_described() {
    for grid in [false, true] {
        let u = start(|s| {
            s.grid = grid;
            s.removable = false;
            s.tags = Collection::new(vec![Item::new("Cat", "Cat").description("Purrs."), Item::new("Dog", "Dog")]);
        });
        let said: Vec<String> = u.query_all_by(|_| true).filter_map(|n| n.accesskit_node().description()).collect();
        assert!(said.iter().any(|d| d.contains("Purrs.")), "grid {grid}: {said:?}");
    }
}

#[test]
fn what_is_typed_elsewhere_counts_before_a_press_on_a_tag_and_nothing_takes_the_focus() {
    let mut u = start(|_| {});
    u.tab_to("Size");
    u.type_text("42");
    u.click("Dog");
    u.settle();
    assert_eq!(u.state().log, ["chose Some(\"Dog\") at size 42"]);
    u.state_mut().banner = true;
    u.settle();
    assert_eq!((focus(&u).as_str(), at(&u).as_deref()), ("Animals", Some("Dog")));
}

/// Tags are placed by the height they had, to be centered in it: it has to follow the text down too.
#[test]
fn a_tag_is_as_high_as_one_that_was_always_so() {
    #[derive(Clone, Default)]
    struct P {
        label: &'static str,
        /// Text that isn't the tag's name.
        extra: &'static str,
        size: f32,
        framed: bool,
        dialog: bool,
    }
    fn draw(ui: &mut egui::Ui, (p, seen): &mut (P, Vec<egui::Rect>)) {
        let tags = Collection::new(vec![Item::new(0, p.label), Item::new(1, "Dog")]);
        let show = |ui: &mut egui::Ui| {
            let out = TagGroup::new("Animals", &tags).show(ui, |ui, item, _| {
                let say = |ui: &mut egui::Ui| {
                    ui.label(egui::RichText::new(&item.label).size(ui.text_style_height(&egui::TextStyle::Body)));
                    if item.key == 0 && !p.extra.is_empty() {
                        ui.label(p.extra);
                    }
                };
                if p.framed {
                    egui::Frame::new().inner_margin(2).show(ui, say);
                } else {
                    say(ui);
                }
            });
            out.response.rect
        };
        let (dialog, size) = (p.dialog, p.size);
        let styled = |ui: &mut egui::Ui| {
            ui.style_mut().text_styles.get_mut(&egui::TextStyle::Body).unwrap().size = size;
            show(ui)
        };
        let rect = if dialog { Dialog::new("d", &mut true).label("D").show(ui.ctx(), |ui, _| styled(ui)).inner } else { Some(ui.scope(styled).inner) };
        seen.extend(rect);
    }
    let start = |p: P| {
        let mut h = Harness::builder().with_size(egui::vec2(500.0, 300.0)).build_ui_state(draw, (p, vec![]));
        bisque_ui::install(&h.ctx);
        h.run_steps(6);
        h
    };
    let small = P { label: "Cat", size: 13.0, ..P::default() };
    let high = [
        ("the name", P { label: "Cat\nand\nkittens", ..small.clone() }, small.clone(), 0),
        ("larger text", P { size: 40.0, ..small.clone() }, small.clone(), 0),
        // (Seen by the width, which is known when the frame is drawn: one frame later.)
        ("other text", P { extra: "two\nlines\nmore", ..small.clone() }, small.clone(), 1),
        ("as wide", P { extra: "same\nsame\nsame", ..small.clone() }, P { extra: "same", ..small.clone() }, 1),
    ];
    let mut problems = vec![];
    for (framed, dialog) in [(false, false), (true, false), (false, true), (true, true)] {
        for (case, from, small, late) in &high {
            let case = format!("{case}, framed {framed}, in a dialog {dialog}");
            let set = |p: &P| P { framed, dialog, ..p.clone() };
            let (want, tall) = (start(set(small)).state().1.last().copied().unwrap(), start(set(from)).state().1.last().copied().unwrap());
            assert!(tall.height() > want.height() + 10.0, "{case}: {tall:?}, {want:?}");
            let mut h = start(set(from));
            // Down, up and down again.
            for (to, want) in [(small, want), (from, tall), (small, want)] {
                h.state_mut().0 = set(to);
                let mut settled = None;
                for frame in 0..6 {
                    h.step();
                    let is = h.state().1.last().copied().unwrap();
                    if (is.size() - want.size()).abs().max_elem() < 0.6 {
                        settled = settled.or(Some(frame));
                    } else {
                        settled = None;
                    }
                }
                // (A dialog that gets wider is measured on the next frame.)
                if settled.is_none_or(|f| f > (*late).max(usize::from(dialog))) {
                    problems.push(format!("{case}: {:?}, not {:?} (right from frame {settled:?})", h.state().1.last().unwrap().size(), want.size()));
                }
                let out = h.output();
                let asks = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay.is_zero();
                if asks || out.platform_output.num_completed_passes > 1 {
                    problems.push(format!("{case}: goes on for ever"));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
