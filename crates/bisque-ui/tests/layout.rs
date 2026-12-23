//! Where things are: every component with a plain look whose size doesn't depend on its state, in
//! several kinds of layout. What moves, sticks out or loses its spacing here is the library's fault.

mod bench_scene;

use bench_scene::*;
use bisque_test::User;
use bisque_ui::combobox::{InputState, OptionState, TriggerState};
use bisque_ui::core::locale::Direction;
use bisque_ui::*;
use egui::accesskit::Role;
use egui::{Key, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

const ROOMS: [Room; 6] = [Room::Plain, Room::Narrow, Room::Rtl, Room::Line, Room::Scrolled, Room::Solid];

/// It appears where it stays: the first frame shown is already right.
#[test]
fn nothing_jumps_after_the_first_frame() {
    let mut problems = vec![];
    for room in ROOMS {
        for what in ALL {
            let mut h = harness(what, room);
            for _ in 0..6 {
                h.step();
            }
            let places = &h.state().places;
            let last = places.last().unwrap().1;
            if let Some((n, p)) = places.iter().enumerate().find(|(_, p)| (0..3).any(|i| far(p.1[i], last[i]))).filter(|(n, _)| *n < places.len() - 1) {
                problems.push(format!("{what} in {room:?}: frame {n} {:?} then {last:?}", p.1));
            }
        }
    }
    report("first frame", &problems);
}

/// Focus, hover, a press and a choice change no size and move nothing.
#[test]
fn no_state_moves_anything() {
    let mut problems = vec![];
    for room in ROOMS {
        for what in ALL {
            let mut u = User::new(harness(what, room)).unchecked();
            u.settle();
            let start = u.state().places.last().unwrap().1;
            let mut done = false;
            let mut check = |u: &User<'_, V>, did: &str| {
                // Every frame since, not only the last.
                if let Some(p) = u.state().places.iter().rev().take(6).find(|p| (0..3).any(|i| far(p.1[i], start[i]))).filter(|_| !done) {
                    problems.push(format!("{what} in {room:?}, {did}: {start:?} -> {:?}", p.1));
                    done = true;
                }
            };
            for i in 0..4 {
                u.tab();
                check(&u, &format!("tab {i}"));
            }
            for key in [Key::ArrowDown, Key::ArrowRight, Key::ArrowUp] {
                u.key(key);
                if what != "tree" {
                    check(&u, &format!("{key:?}"));
                }
            }
            u.key(Key::Escape);
            let spots: Vec<_> = u
                .query_all_by(|n| {
                    matches!(
                        n.role(),
                        Role::Button
                            | Role::CheckBox
                            | Role::Switch
                            | Role::RadioButton
                            | Role::Tab
                            | Role::Link
                            | Role::ListBoxOption
                            | Role::TreeItem
                            | Role::GridCell
                            | Role::Slider
                            | Role::EditableComboBox
                            | Role::ColumnHeader
                    )
                })
                .filter_map(|n| n.accesskit_node().bounding_box())
                .map(|b| egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32))
                .take(6)
                .collect();
            for (i, at) in spots.into_iter().enumerate() {
                u.hover_at(at);
                check(&u, &format!("hover {i}"));
                u.press_at(at, egui::PointerButton::Primary);
                check(&u, &format!("press {i}"));
                // Opening a panel or a node may move what follows.
                if ["disclosure", "accordion", "tree"].contains(&what) {
                    u.hover_at(egui::pos2(395.0, 455.0));
                    u.release_at(egui::pos2(395.0, 455.0), egui::PointerButton::Primary);
                } else {
                    u.release_at(at, egui::PointerButton::Primary);
                    check(&u, &format!("click {i}"));
                }
                if what == "chips" {
                    break;
                }
            }
        }
    }
    report("states", &problems);
}

/// It stays in the room it has, also when that is narrow.
#[test]
fn nothing_sticks_out_of_its_room() {
    let mut problems = vec![];
    for room in ROOMS {
        for what in ALL {
            let mut h = harness(what, room);
            h.run_steps(5);
            let (v, part) = (h.state(), h.state().places.last().unwrap().1[1]);
            if part.right() > v.room_for.right() + 0.6 || part.left() < v.room_for.left() - 0.6 {
                problems.push(format!("{what} in {room:?}: {part:?} in {:?}", v.room_for.x_range()));
            }
            if part.width() < 4.0 || part.height() < 4.0 {
                problems.push(format!("{what} in {room:?}: only {:?}", part.size()));
            }
        }
    }
    report("room", &problems);
}

/// What the app draws in an item has the app's own spacing, not what the component uses between
/// its items.
#[test]
fn content_keeps_the_apps_spacing() {
    let mut problems = vec![];
    for what in ALL {
        let mut u = User::new(harness(what, Room::Plain)).unchecked();
        u.settle();
        u.tab();
        u.key(Key::ArrowDown);
        u.settle();
        u.key(Key::ArrowDown);
        u.key(Key::ArrowRight);
        u.settle();
        if let Some(s) = u.state().spacing.first() {
            problems.push(format!("{}: {:?}", s.0, s.1));
        }
    }
    report("spacing", &problems);
}

/// A popup lines up with its trigger and stays where it first shows.
#[test]
fn popups_line_up_and_do_not_jump() {
    let mut problems = vec![];
    for room in ROOMS {
        for (what, trigger, popup) in [
            ("select", Role::ComboBox, Role::ListBox),
            ("combobox", Role::EditableComboBox, Role::ListBox),
            ("autocomplete", Role::EditableComboBox, Role::ListBox),
            ("menu", Role::Button, Role::Menu),
            ("menubar", Role::MenuItem, Role::Menu),
        ] {
            let mut h = harness(what, room);
            h.run_steps(3);
            let rect = |h: &Harness<'_, V>, role| {
                let b = h.query_all_by_role(role).next()?.accesskit_node().bounding_box()?;
                Some(Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32)))
            };
            let Some(anchor) = rect(&h, trigger) else {
                problems.push(format!("{what}: no {trigger:?}"));
                continue;
            };
            h.key_press(Key::Tab);
            h.step();
            h.step();
            h.key_press(Key::ArrowDown);
            let mut seen = vec![];
            for _ in 0..12 {
                h.step();
                seen.extend(rect(&h, popup));
            }
            let Some(last) = seen.last().copied() else {
                problems.push(format!("{what} in {room:?}: didn't open"));
                continue;
            };
            if let Some(n) = seen.iter().position(|r| far(*r, last)) {
                problems.push(format!("{what} in {room:?}: popup frame {n} {:?} then {last:?}", seen[n]));
            }
            // The input's node is its text only; the popup goes with the whole field.
            let anchor = if trigger == Role::EditableComboBox { h.state().places.last().unwrap().1[1] } else { anchor };
            let (a, b) = if room == Room::Rtl { (anchor.right(), last.right()) } else { (anchor.left(), last.left()) };
            if (a - b).abs() > 1.1 {
                problems.push(format!("{what} in {room:?}: starts at {b}, its trigger at {a}"));
            }
            if ["select", "combobox", "autocomplete"].contains(&what) && (anchor.width() - last.width()).abs() > 1.1 && room != Room::Line {
                problems.push(format!("{what} in {room:?}: {} wide, its trigger {}", last.width(), anchor.width()));
            }
            if !Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 460.0)).contains_rect(last) {
                problems.push(format!("{what} in {room:?}: out of the window: {last:?}"));
            }
        }
    }
    report("popups", &problems);
}

/// Which parts of a field a look was told to paint, and where.
#[derive(Default)]
struct Spy {
    field: Option<Rect>,
    trigger: Option<Rect>,
}

impl ComboboxLook<usize> for Spy {
    fn input(&mut self, _: &egui::Ui, rect: Rect, _: &InputState) {
        self.field = Some(rect);
    }
    fn trigger(&mut self, _: &egui::Ui, rect: Rect, _: &TriggerState) {
        self.trigger = Some(rect);
    }
    fn popup(&mut self, _: &egui::Ui, _: Rect) {}
    fn option(&mut self, _: &egui::Ui, _: Rect, _: &Item<usize>, _: &OptionState) {}
    fn empty(&mut self, _: &egui::Ui, _: Rect, _: &str) {}
}

/// A right-to-left field has its trigger at the left and its text at the right.
#[test]
fn a_field_is_mirrored_in_right_to_left() {
    for rtl in [false, true] {
        let h = Harness::builder().with_size(egui::vec2(400.0, 200.0)).build_ui_state(
            move |ui, (one, spy): &mut (Option<usize>, Spy)| {
                bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(if rtl { Direction::Rtl } else { Direction::Ltr }));
                Combobox::new("Combo", items(4).items(), one).placeholder("Pick").show(ui, spy);
            },
            (None, Spy::default()),
        );
        let (field, trigger) = (h.state().1.field.unwrap(), h.state().1.trigger.unwrap());
        assert_eq!(if rtl { trigger.left() - field.left() } else { field.right() - trigger.right() }, 0.0, "rtl {rtl}: {trigger} in {field}");
        assert!(trigger.width() < field.width() / 2.0);
        // Where the text is painted.
        let text = h.output().shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == "Pick" => Some(Rect::from_min_size(t.pos + t.galley.rect.min.to_vec2(), t.galley.size())),
            _ => None,
        });
        let text = text.expect("the placeholder is painted");
        let from_start = if rtl { field.right() - text.right() } else { text.left() - field.left() };
        assert!((from_start - 6.0).abs() < 1.0, "rtl {rtl}: text {text} in {field}");
    }
}

/// In a line that wraps, a field that doesn't fit goes to the next line in its full width.
#[test]
fn a_field_wraps_before_it_shrinks() {
    let h = Harness::builder().with_size(egui::vec2(400.0, 200.0)).build_ui_state(
        |ui, (one, spy): &mut (Option<usize>, Spy)| {
            ui.horizontal_wrapped(|ui| {
                ui.allocate_space(egui::vec2(200.0, 20.0));
                Combobox::new("Combo", items(4).items(), one).show(ui, spy);
            });
        },
        (None, Spy::default()),
    );
    let field = h.state().1.field.unwrap();
    assert_eq!((field.left(), field.width()), (8.0, 280.0));
}

/// Popovers, dialogs and tooltips, opened from a corner: in the window, and where they stay from
/// the first frame they can be seen.
#[test]
fn overlays_do_not_jump_and_stay_in_the_window() {
    let window = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 240.0));
    let mut problems = vec![];
    for kind in ["popover", "dialog", "tooltip"] {
        for corner in [egui::pos2(0.0, 0.0), egui::pos2(260.0, 0.0), egui::pos2(0.0, 220.0), egui::pos2(260.0, 220.0)] {
            let mut h = Harness::builder().with_size(window.size()).with_step_dt(1.0 / 60.0).build_ui_state(
                move |ui, (open, seen): &mut (bool, Vec<Rect>)| {
                    let ctx = ui.ctx().clone();
                    let at = Rect::from_min_size(corner, egui::vec2(40.0, 20.0));
                    let trigger = ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| Button::new("Open").show(ui, |ui, _| ui.label("Open"))).inner;
                    let mut content = |ui: &mut egui::Ui| {
                        for _ in 0..3 {
                            ui.label("Some words in it");
                        }
                        if ui.is_visible() && !ui.is_sizing_pass() {
                            seen.push(ui.min_rect());
                        }
                    };
                    match kind {
                        "popover" => drop(
                            Overlay::popover("p", open)
                                .trigger(&trigger.response)
                                .anchor(trigger.response.rect, bisque_ui::core::position::Placement::BOTTOM_START, 4.0)
                                .show(&ctx, |ui, _| content(ui)),
                        ),
                        "dialog" => drop(Overlay::dialog("d", open).label("D").show(&ctx, |ui, _| content(ui))),
                        _ => drop(Tooltip::new("T").show(&ctx, &trigger.response, |ui, _| content(ui))),
                    }
                },
                (false, vec![]),
            );
            bisque_ui::install(&h.ctx);
            h.run_steps(3);
            h.state_mut().0 = true;
            if kind == "tooltip" {
                h.key_press(Key::Tab);
            }
            h.run_steps(12);
            let seen = &h.state().1;
            let Some(&last) = seen.last() else {
                problems.push(format!("{kind} at {corner}: not shown"));
                continue;
            };
            if let Some(r) = seen.iter().find(|r| far(**r, last)) {
                problems.push(format!("{kind} at {corner}: {r} then {last}"));
            }
            if !window.contains_rect(last) {
                problems.push(format!("{kind} at {corner}: {last} is out of the window"));
            }
        }
    }
    report("overlays", &problems);
}

/// Chips and input are one control: the chips are above, also in a line.
#[test]
fn chips_stay_above_the_input_in_a_line() {
    for rtl in [false, true] {
        let h = Harness::builder().with_size(egui::vec2(600.0, 200.0)).build_ui_state(
            move |ui, (many, spy, chips): &mut (Selection<usize>, Spy, Vec<Rect>)| {
                bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(if rtl { Direction::Rtl } else { Direction::Ltr }));
                chips.clear();
                ui.horizontal(|ui| {
                    ui.label("before");
                    Combobox::multiple("Combo", &items(4), many).chips(|ui, i, _| chips.push(ui.label(&i.label).rect)).show(ui, spy);
                });
            },
            (Selection::from_keys([1, 3]), Spy::default(), vec![]),
        );
        let (_, spy, chips) = h.state();
        let field = spy.field.unwrap();
        assert_eq!(chips.len(), 2);
        assert!(chips.iter().all(|c| c.bottom() <= field.top()), "rtl {rtl}: {chips:?} above {field}");
        assert_eq!(field.width(), 280.0);
    }
}
