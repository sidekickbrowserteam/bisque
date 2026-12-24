//! Layout cases of single components (coverage plan, section 3) that the bench doesn't have.

use bisque_ui::core::locale::Direction;
use bisque_ui::core::tree::{Expanded, TreeData, TreeNode};
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Button, Collection, Combobox, Disclosure, Item, ListBox, Locale, MenuButton, NumberField, Selection, TagGroup, Tree};
use egui::accesskit::Role;
use egui::{vec2, Key, Rect, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

const LONG: &str = "Donaudampfschifffahrtselektrizitaetenhauptbetriebswerk";

fn harness<S>(size: Vec2, s: S, scene: impl FnMut(&mut egui::Ui, &mut S) + 'static) -> Harness<'static, S>
where
    S: 'static,
{
    let mut h = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    h.run_steps(5);
    h
}

fn rects<S>(h: &Harness<'_, S>, role: Role) -> Vec<Rect> {
    h.query_all_by_role(role).map(|n| n.rect()).collect()
}

#[test]
fn a_panel_that_grows_moves_only_what_is_below_it() {
    let mut h = harness(vec2(300.0, 400.0), (true, 1), |ui, (open, lines)| {
        Button::new("Above").show(ui, |ui, _| ui.label("Above"));
        let t = Disclosure::new("Details", open).trigger(ui, |ui, _| drop(ui.label("Details")));
        t.panel(ui, |ui| {
            for _ in 0..*lines {
                ui.label("A line");
            }
        });
        Button::new("Below").show(ui, |ui, _| ui.label("Below"));
    });
    let of = |h: &Harness<'_, (bool, i32)>| ["Above", "Details", "Below"].map(|n| h.get_by_role_and_label(Role::Button, n).rect());
    let before = of(&h);
    h.state_mut().1 = 6;
    h.run_steps(3);
    let after = of(&h);
    assert_eq!((before[0], before[1]), (after[0], after[1]));
    assert!(after[2].top() > before[2].top() + 60.0);
    h.state_mut().1 = 1;
    h.run_steps(3);
    assert_eq!(of(&h), before);
}

#[test]
fn a_tag_wider_than_the_group_keeps_its_button_in_it() {
    for width in [300.0, 120.0, 60.0] {
        let mut h = harness(vec2(400.0, 300.0), width, |ui, width: &mut f32| {
            let tags = Collection::new(vec![Item::new(0, "Cat"), Item::new(1, LONG), Item::new(2, "Dog")]);
            ui.scope(|ui| {
                ui.set_max_width(*width);
                TagGroup::new("Tags", &tags).removable(true).show(ui, |ui, i, tag| {
                    ui.add(egui::Label::new(&i.label).truncate());
                    tag.remove(ui, |ui, _| drop(ui.label("x")));
                });
            });
        });
        let check = |h: &Harness<'_, f32>, width: f32| {
            let cells = rects(h, Role::GridCell);
            let buttons = rects(h, Role::Button);
            assert_eq!((cells.len(), buttons.len()), (3, 3));
            for (c, b) in cells.iter().zip(&buttons) {
                assert!(c.expand(1.0).contains_rect(*b), "at {width}: button {b:?} of tag {c:?}");
            }
            for (i, c) in cells.iter().enumerate() {
                assert!(cells[..i].iter().all(|o| !o.shrink(0.5).intersects(*c)), "at {width}: {cells:?}");
            }
        };
        check(&h, width);
        // Resized, and back.
        let first = rects(&h, Role::GridCell);
        *h.state_mut() = 200.0;
        h.run_steps(4);
        check(&h, 200.0);
        *h.state_mut() = width;
        h.run_steps(4);
        assert_eq!(rects(&h, Role::GridCell), first, "back at {width}");
    }
}

#[test]
fn rows_of_different_heights_stay_apart_and_answer_where_they_are() {
    let mut h = harness(vec2(300.0, 500.0), None, |ui, one: &mut Option<usize>| {
        let items = Collection::new((0..5).map(|i| Item::new(i, format!("Item {i}"))).collect());
        ListBox::single("List", &items, one).show(ui, |ui, i, _| {
            for _ in 0..=(i.key % 3) {
                ui.label(&i.label);
            }
        });
    });
    let rows = rects(&h, Role::ListBoxOption);
    for (i, pair) in rows.windows(2).enumerate() {
        assert!(pair[1].top() >= pair[0].bottom() - 0.5, "{i}: {pair:?}");
    }
    for (i, row) in rows.iter().enumerate() {
        for at in [row.center_top() + vec2(0.0, 2.0), row.center_bottom() - vec2(0.0, 2.0)] {
            *h.state_mut() = None;
            h.hover_at(at);
            h.run_steps(1);
            h.drag_at(at);
            h.drop_at(at);
            h.run_steps(2);
            assert_eq!(*h.state(), Some(i), "at {at:?}");
        }
    }
}

#[test]
fn a_deep_tree_in_a_narrow_place_keeps_its_rows_and_answers() {
    for rtl in [false, true] {
        let mut h = harness(vec2(140.0, 500.0), None, move |ui, one: &mut Option<usize>| {
            if rtl {
                bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
            }
            let mut node = TreeNode::new(12, LONG);
            for i in (0..12).rev() {
                node = TreeNode::new(i, format!("Level {i}")).children([node]);
            }
            let data = TreeData::new([node]);
            let mut open = Expanded::from_keys(0..12);
            Tree::single("Tree", &data, &mut open, one).show_rows(ui, 20.0, 400.0, |ui, i, row| {
                ui.horizontal(|ui| {
                    ui.add_space(row.level as f32 * 16.0);
                    ui.add(egui::Label::new(&i.label).truncate());
                });
            });
        });
        let rows = rects(&h, Role::TreeItem);
        assert_eq!(rows.len(), 13);
        for (i, r) in rows.iter().enumerate() {
            assert!(r.left() >= -0.5 && r.right() <= 140.5 && r.height() >= 19.0, "rtl {rtl}, row {i}: {r:?}");
        }
        let at = egui::pos2(70.0, rows[0].top() + 12.5 * 20.0);
        h.hover_at(at);
        h.run_steps(1);
        h.drag_at(at);
        h.drop_at(at);
        h.run_steps(2);
        assert_eq!(*h.state(), Some(12), "rtl {rtl}");
    }
}

#[test]
fn a_number_longer_than_its_field_moves_nothing() {
    let mut h = harness(vec2(300.0, 100.0), Some(1.0), |ui, n: &mut Option<f64>| {
        NumberField::new("Size", n).show(ui, |ui, p| {
            p.decrement(ui, |ui, _| ui.label("-"));
            p.input(ui, 50.0);
            p.increment(ui, |ui, _| ui.label("+"));
        });
    });
    let all = |h: &Harness<'_, Option<f64>>| [rects(h, Role::Button), rects(h, Role::SpinButton)].concat();
    let before = all(&h);
    assert!(before.len() >= 3, "{before:?}");
    for n in [Some(123_456_789_012.0), None, Some(-0.123_456)] {
        *h.state_mut() = n;
        h.run_steps(3);
        assert_eq!(all(&h), before, "{n:?}");
    }
}

#[test]
fn the_list_follows_a_field_whose_chips_wrap() {
    let mut h = harness(vec2(200.0, 400.0), Selection::<usize>::new(), |ui, many| {
        let items = Collection::new((0..12).map(|i| Item::new(i, format!("Item {i}"))).collect());
        Combobox::multiple("Fruit", &items, many)
            .chips(|ui, item, tag| {
                ui.label(&item.label);
                tag.remove(ui, |ui, _| drop(ui.label("x")));
            })
            .show(ui, &mut Wireframe);
    });
    h.key_press(Key::Tab);
    h.key_press(Key::ArrowDown);
    h.run_steps(5);
    let mut last = 0.0;
    for i in 0..8 {
        h.key_press(Key::Enter);
        h.key_press(Key::ArrowDown);
        h.run_steps(6);
        let input = h.get_by_role(Role::EditableComboBox).rect();
        let list = h.get_by_role(Role::ListBox).rect();
        assert!(list.top() >= input.bottom() - 0.5 || list.bottom() <= input.top() + 0.5, "{i} chosen: list {list:?} over {input:?}");
        assert!(list.top() - input.bottom() < 20.0, "{i} chosen: list {list:?} far from {input:?}");
        assert!(input.top() >= last, "chips only add lines");
        last = input.top();
    }
    assert!(last > 20.0, "the chips wrapped: {last}");
}

#[test]
fn a_submenu_without_room_at_either_side_stays_in_the_window() {
    for width in [260.0, 170.0, 130.0] {
        let size = vec2(width, 300.0);
        let mut h = harness(size, (), |ui, ()| {
            MenuButton::new("Menu").show(
                ui,
                |ui, _| drop(ui.label("Menu")),
                |ui, m| {
                    m.item(ui, "First", false, |ui, _| drop(ui.label("The first of the items")));
                    m.submenu(
                        ui,
                        "More",
                        false,
                        |ui, _| drop(ui.label("More")),
                        |ui, m| {
                            m.item(ui, "Inner", false, |ui, _| drop(ui.label("An item inside it")));
                        },
                    );
                },
            );
        });
        for key in [Key::Tab, Key::Enter, Key::End, Key::ArrowRight] {
            h.key_press(key);
            h.run_steps(6);
        }
        let menus = rects(&h, Role::Menu);
        assert_eq!(menus.len(), 2, "at {width}");
        for m in menus {
            assert!(Rect::from_min_size(egui::Pos2::ZERO, size).expand(0.6).contains_rect(m), "at {width}: {m:?}");
        }
        assert_eq!(h.query_all_by(|n| n.is_focused()).next().and_then(|n| n.accesskit_node().label()).as_deref(), Some("Inner"));
    }
}
