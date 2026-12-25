//! Every single frame, not only settled ones, must give a valid tree: a screen reader's adapter
//! reads each update as it comes, and AccessKit panics on some invalid trees (a `controls`
//! relation to a node that isn't there crashed `bisque-probe`, see 0014). These tests step one
//! frame at a time through the probe's sequence and other ways to open and close things, and
//! lint after each frame.

use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Button, Checkbox, Combobox, Item, Link, Overlay, RadioGroup, Switch, ToggleButton};
use egui::accesskit::{Action, ActionRequest, Role};
use egui::{Event, Key, Modifiers, PointerButton};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    wifi: bool,
    dialog: bool,
    alert: bool,
    fruit: Option<&'static str>,
    bold: bool,
    bluetooth: bool,
    size: Option<&'static str>,
}

fn button(ui: &mut egui::Ui, label: &str) -> bool {
    Button::new(label)
        .show(ui, |ui, _| {
            egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(label));
        })
        .pressed
        .is_some()
}

fn fixture(ui: &mut egui::Ui, s: &mut S) {
    let ctx = ui.ctx().clone();
    let items = [Item::new("apple", "Apple"), Item::new("banana", "Banana"), Item::new("blueberry", "Blueberry").disabled(true), Item::new("cherry", "Cherry")];
    ui.horizontal(|ui| {
        if button(ui, "Settings") {
            s.dialog = true;
        }
        if button(ui, "Delete file") {
            s.alert = true;
        }
    });
    Checkbox::new(&mut s.wifi, "Wi-Fi").show(ui, |ui, _| ui.label("Wi-Fi"));
    Combobox::new("Fruit", &items, &mut s.fruit).show(ui, &mut Wireframe);
    ToggleButton::new(&mut s.bold, "Bold").show(ui, |ui, _| ui.label("Bold"));
    Switch::new(&mut s.bluetooth, "Bluetooth").show(ui, |ui, _| ui.label("Bluetooth"));
    let sizes = [Item::new("s", "Small"), Item::new("m", "Medium"), Item::new("l", "Large")];
    RadioGroup::new("Size", &sizes, &mut s.size).show(ui, |ui, item, _| {
        ui.label(item.label.as_str());
    });
    Link::new("Docs").url("https://example.com/docs").show(ui, |ui, _| ui.label("Docs"));
    let mut open = s.dialog;
    Overlay::dialog("settings", &mut open).label("Settings").description("Changes apply at once.").show(&ctx, |ui, _| {
        button(ui, "Dark mode");
        if button(ui, "Close") {
            s.dialog = false;
        }
    });
    s.dialog &= open;
    let mut open = s.alert;
    Overlay::alert_dialog("delete", &mut open).label("Delete file?").description("This can't be undone.").show(&ctx, |ui, _| {
        if button(ui, "Cancel") {
            s.alert = false;
        }
        if button(ui, "Delete") {
            s.alert = false;
        }
    });
    s.alert &= open;
}

/// Lint the tree as it is now; panic with the frame number.
fn lint(h: &Harness<'_, S>, frame: usize, what: &str) {
    let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
    assert!(
        problems.is_empty(),
        "{what}, frame {frame}: {:?}\n{}",
        problems.iter().map(ToString::to_string).collect::<Vec<_>>(),
        bisque_test::tree(&h.root().accesskit_node())
    );
}

/// Step `n` frames one by one, linting each.
fn frames(h: &mut Harness<'_, S>, n: usize, what: &str) {
    for f in 0..n {
        h.step();
        lint(h, f, what);
    }
}

fn harness() -> Harness<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(460.0, 480.0)).build_ui_state(fixture, S::default());
    bisque_ui::install(&h.ctx);
    h
}

fn at(h: &mut Harness<'_, S>, role: Role, name: &str, action: Action) {
    let node = h.get_by_role_and_label(role, name).accesskit_node().locate();
    h.event(Event::AccessKitActionRequest(ActionRequest { action, target_node: node.0, target_tree: node.1, data: None }));
}

#[test]
fn the_first_frames_are_valid() {
    let mut h = harness();
    frames(&mut h, 6, "start");
}

#[test]
fn the_probe_sequence_is_valid_on_every_frame() {
    let mut h = harness();
    frames(&mut h, 4, "start");
    at(&mut h, Role::CheckBox, "Wi-Fi", Action::Click);
    frames(&mut h, 4, "toggle");
    at(&mut h, Role::EditableComboBox, "Fruit", Action::Expand);
    frames(&mut h, 6, "expand");
    at(&mut h, Role::EditableComboBox, "Fruit", Action::Collapse);
    frames(&mut h, 6, "collapse");
    at(&mut h, Role::Button, "Settings", Action::Click);
    frames(&mut h, 6, "open dialog");
    at(&mut h, Role::Button, "Delete file", Action::Click);
    frames(&mut h, 4, "page under modal");
    at(&mut h, Role::Button, "Close", Action::Click);
    frames(&mut h, 6, "close dialog");
    at(&mut h, Role::Button, "Delete file", Action::Click);
    frames(&mut h, 6, "open alert");
    at(&mut h, Role::Button, "Delete", Action::Click);
    frames(&mut h, 6, "close alert");
    at(&mut h, Role::Button, "Bold", Action::Click);
    frames(&mut h, 4, "toggle button");
    at(&mut h, Role::Switch, "Bluetooth", Action::Click);
    frames(&mut h, 4, "switch");
    at(&mut h, Role::RadioButton, "Medium", Action::Click);
    frames(&mut h, 4, "radio");
    at(&mut h, Role::RadioButton, "Large", Action::Focus);
    frames(&mut h, 4, "radio focus");
    h.key_press(Key::ArrowDown);
    frames(&mut h, 4, "radio arrow");
    at(&mut h, Role::Link, "Docs", Action::Click);
    frames(&mut h, 4, "link");
}

#[test]
fn every_way_of_opening_the_combobox_is_valid_on_every_frame() {
    // Typing, Down, Alt+Down, the trigger, then closing by Escape, Enter, Tab and outside.
    let mut h = harness();
    frames(&mut h, 3, "start");
    let input = h.get_by_role(Role::EditableComboBox).rect().center();
    let trigger = h.get_by_role_and_label(Role::Button, "Show suggestions").rect().center();
    let click = |h: &mut Harness<'_, S>, pos: egui::Pos2, what: &str| {
        h.event(Event::PointerMoved(pos));
        h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
        frames(h, 2, what);
        h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
        frames(h, 4, what);
    };
    click(&mut h, input, "focus input");
    h.event(Event::Text("b".into()));
    frames(&mut h, 4, "typing opens");
    h.key_press(Key::Escape);
    frames(&mut h, 4, "escape");
    h.key_press(Key::ArrowDown);
    frames(&mut h, 4, "down opens");
    h.key_press(Key::Enter);
    frames(&mut h, 4, "enter chooses");
    h.key_press_modifiers(Modifiers::ALT, Key::ArrowDown);
    frames(&mut h, 4, "alt+down opens");
    h.key_press(Key::Tab);
    frames(&mut h, 4, "tab away");
    click(&mut h, trigger, "trigger opens");
    click(&mut h, egui::pos2(440.0, 340.0), "outside closes");
}

// --- Group 2 widgets: their relations (controls, labelled_by) must hold on every frame --------

#[derive(Default)]
struct G {
    tab: Option<&'static str>,
    faq: Vec<&'static str>,
    open: bool,
    bold: bool,
}

fn group2(ui: &mut egui::Ui, g: &mut G) {
    use bisque_ui::{Accordion, Disclosure, Tabs, Toolbar};
    let out = Tabs::new("Settings", &mut g.tab).show(ui, |list, ui| {
        ui.horizontal(|ui| {
            for (k, l) in [("a", "Alpha"), ("b", "Beta"), ("c", "Gamma")] {
                list.tab(ui, k, l, false, |ui, _| {
                    ui.label(l);
                });
            }
        });
    });
    out.panel(ui, |ui, k| {
        ui.label(format!("Panel {k}"));
    });
    let t = Disclosure::new("Details", &mut g.open).heading(2).trigger(ui, |ui, _| {
        ui.label("Details");
    });
    t.panel(ui, |ui| {
        ui.label("More");
    });
    Accordion::new("FAQ", &mut g.faq).show(ui, |acc, ui| {
        for (k, l) in [("x", "One"), ("y", "Two")] {
            acc.item(ui, k, l, false, |ui, _| {
                ui.label(l);
            })
            .panel(ui, |ui| {
                ui.label(format!("About {l}"));
            });
        }
    });
    Toolbar::new("Format").show(ui, |ui| {
        ui.horizontal(|ui| {
            ToggleButton::new(&mut g.bold, "Bold").show(ui, |ui, _| ui.label("Bold"));
            Button::new("Cut").show(ui, |ui, _| ui.label("Cut"));
        });
    });
}

fn lint_g(h: &Harness<'_, G>, frame: usize, what: &str) {
    let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
    assert!(
        problems.is_empty(),
        "{what}, frame {frame}: {:?}\n{}",
        problems.iter().map(ToString::to_string).collect::<Vec<_>>(),
        bisque_test::tree(&h.root().accesskit_node())
    );
}

fn frames_g(h: &mut Harness<'_, G>, n: usize, what: &str) {
    for f in 0..n {
        h.step();
        lint_g(h, f, what);
    }
}

fn at_g(h: &mut Harness<'_, G>, role: Role, name: &str, action: Action) {
    let node = h.get_by_role_and_label(role, name).accesskit_node().locate();
    h.event(Event::AccessKitActionRequest(ActionRequest { action, target_node: node.0, target_tree: node.1, data: None }));
}

#[test]
fn group_2_widgets_are_valid_on_every_frame() {
    let mut h = Harness::builder().with_size(egui::vec2(460.0, 480.0)).build_ui_state(group2, G::default());
    bisque_ui::install(&h.ctx);
    frames_g(&mut h, 4, "start");
    at_g(&mut h, Role::Tab, "Beta", Action::Click);
    frames_g(&mut h, 4, "tab click");
    at_g(&mut h, Role::Tab, "Gamma", Action::Focus);
    frames_g(&mut h, 3, "tab focus");
    h.key_press(Key::ArrowRight);
    frames_g(&mut h, 4, "tab arrow");
    h.key_press(Key::End);
    frames_g(&mut h, 4, "tab end");
    at_g(&mut h, Role::Button, "Details", Action::Click);
    frames_g(&mut h, 4, "disclosure open");
    at_g(&mut h, Role::Button, "Details", Action::Click);
    frames_g(&mut h, 4, "disclosure close");
    at_g(&mut h, Role::Button, "One", Action::Click);
    frames_g(&mut h, 4, "accordion open");
    at_g(&mut h, Role::Button, "Two", Action::Click);
    frames_g(&mut h, 4, "accordion switch");
    at_g(&mut h, Role::Button, "Cut", Action::Focus);
    frames_g(&mut h, 3, "toolbar focus");
    h.key_press(Key::ArrowLeft);
    frames_g(&mut h, 4, "toolbar arrow");
    h.state_mut().tab = Some("zzz");
    frames_g(&mut h, 4, "tab value from outside, invalid");
}

#[test]
fn a_range_slider_is_valid_on_every_frame() {
    let mut h = Harness::builder().with_size(egui::vec2(400.0, 200.0)).build_ui_state(
        |ui, v: &mut Vec<f64>| {
            bisque_ui::Slider::new("Price", v).min_steps_between(2).thumb_labels(["Min", "Max"]).show(ui, egui::vec2(200.0, 20.0), |_, _| {});
        },
        vec![20.0, 70.0],
    );
    bisque_ui::install(&h.ctx);
    let lint = |h: &Harness<'_, Vec<f64>>, f: usize, what: &str| {
        let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
        assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
    };
    for f in 0..4 {
        h.step();
        lint(&h, f, "start");
    }
    for (name, action) in [("Min", Action::Increment), ("Max", Action::Decrement), ("Min", Action::Focus)] {
        let node = h.get_by_role_and_label(Role::Slider, name).accesskit_node().locate();
        h.event(Event::AccessKitActionRequest(ActionRequest { action, target_node: node.0, target_tree: node.1, data: None }));
        for f in 0..3 {
            h.step();
            lint(&h, f, name);
        }
    }
    for key in [Key::End, Key::PageDown, Key::Home] {
        h.key_press(key);
        for f in 0..3 {
            h.step();
            lint(&h, f, "keys");
        }
    }
    *h.state_mut() = vec![500.0, f64::NAN, -3.0];
    for f in 0..4 {
        h.step();
        lint(&h, f, "values from outside: three, unordered, NaN");
    }
    h.state_mut().clear();
    for f in 0..3 {
        h.step();
        lint(&h, f, "no thumbs");
    }
}

#[test]
fn a_number_field_is_valid_on_every_frame() {
    let mut h = Harness::builder().with_size(egui::vec2(400.0, 200.0)).build_ui_state(
        |ui, v: &mut Option<f64>| {
            ui.horizontal(|ui| {
                bisque_ui::NumberField::new("Qty", v).range(Some(0.0), Some(10.0), Some(0.5)).show(ui, |ui, p| {
                    p.decrement(ui, |ui, _| ui.label("-"));
                    p.input(ui, 60.0);
                    p.increment(ui, |ui, _| ui.label("+"));
                });
            });
        },
        Some(9.5),
    );
    bisque_ui::install(&h.ctx);
    let lint = |h: &Harness<'_, Option<f64>>, f: usize, what: &str| {
        let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
        assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
    };
    for f in 0..4 {
        h.step();
        lint(&h, f, "start");
    }
    for (role, name, action) in
        [(Role::Button, "Increase Qty", Action::Click), (Role::SpinButton, "Qty", Action::Focus), (Role::SpinButton, "Qty", Action::Decrement)]
    {
        let node = h.get_by_role_and_label(role, name).accesskit_node().locate();
        h.event(Event::AccessKitActionRequest(ActionRequest { action, target_node: node.0, target_tree: node.1, data: None }));
        for f in 0..3 {
            h.step();
            lint(&h, f, name);
        }
    }
    for key in [Key::End, Key::ArrowUp, Key::Home, Key::Backspace, Key::Tab] {
        h.key_press(key);
        for f in 0..3 {
            h.step();
            lint(&h, f, "keys");
        }
    }
    for v in [None, Some(f64::NAN), Some(1e308), Some(-4.0)] {
        *h.state_mut() = v;
        for f in 0..3 {
            h.step();
            lint(&h, f, "value from outside");
        }
    }
}

#[test]
fn meters_and_progress_bars_are_valid_on_every_frame() {
    let mut h = Harness::builder().with_size(egui::vec2(400.0, 200.0)).build_ui_state(
        |ui, v: &mut (f64, Option<f64>, f64, f64)| {
            bisque_ui::Meter::new("Disk", v.0).range(v.2, v.3).show(ui, egui::vec2(100.0, 8.0), |_, _| {});
            bisque_ui::ProgressBar::new("Upload", v.1).range(v.2, v.3).show(ui, egui::vec2(100.0, 8.0), |_, _| {});
        },
        (25.0, Some(40.0), 0.0, 100.0),
    );
    bisque_ui::install(&h.ctx);
    let cases = [
        (25.0, Some(40.0), 0.0, 100.0),
        (f64::NAN, None, 0.0, 100.0),
        (500.0, Some(f64::INFINITY), 5.0, 5.0),
        (-3.0, Some(-1.0), 100.0, -100.0),
        (1.0, Some(1.0), f64::NAN, f64::NEG_INFINITY),
    ];
    for (i, c) in cases.into_iter().enumerate() {
        *h.state_mut() = c;
        for f in 0..3 {
            h.step();
            let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
            assert!(problems.is_empty(), "case {i}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
        }
    }
}

#[test]
fn dialogs_popovers_tooltips_and_toasts_are_valid_on_every_frame() {
    struct G {
        dialog: bool,
        alert: bool,
        popover: bool,
        toasts: bisque_ui::Toasts<()>,
        add: bool,
    }
    let mut h = Harness::builder().with_size(egui::vec2(600.0, 400.0)).with_step_dt(0.05).build_ui_state(
        |ui, g: &mut G| {
            let ctx = ui.ctx().clone();
            if std::mem::take(&mut g.add) {
                g.toasts.add(&ctx, "Saved", (), bisque_ui::ToastOptions::default());
            }
            let b = |ui: &mut egui::Ui, l: &str| bisque_ui::Button::new(l).show(ui, |ui, _| ui.label(l)).response;
            let d = b(ui, "Dialog");
            bisque_ui::Tooltip::new("Opens a dialog").show(&ctx, &d, |ui, _| {
                ui.label("Opens a dialog");
            });
            let a = b(ui, "Alert");
            let p = b(ui, "Popover");
            bisque_ui::Dialog::new("d", &mut g.dialog).trigger(&d).animation(0.15).show(&ctx, |ui, parts| {
                parts.title(ui, "Title", |ui| ui.label("Title"));
                parts.close(ui, "Close", |ui, _| ui.label("Close"));
            });
            bisque_ui::Dialog::alert("a", &mut g.alert).trigger(&a).animation(0.15).show(&ctx, |ui, parts| {
                parts.title(ui, "Sure?", |ui| ui.label("Sure?"));
                parts.description(ui, "It can't be undone.", |ui| ui.label("It can't be undone."));
                parts.cancel(ui, "Cancel", |ui, _| ui.label("Cancel"));
            });
            bisque_ui::Dialog::popover("p", &mut g.popover).trigger(&p).animation(0.15).show(&ctx, |ui, _| {
                bisque_ui::Button::new("Item").show(ui, |ui, _| ui.label("Item"));
            });
            g.toasts.show(&ctx, egui::Align2::RIGHT_BOTTOM, egui::Vec2::ZERO, |ui, t| {
                ui.label(t.text);
                t.close(ui, |ui, _| ui.label("x"));
            });
        },
        G { dialog: false, alert: false, popover: false, toasts: bisque_ui::Toasts::new("t", 3), add: false },
    );
    bisque_ui::install(&h.ctx);
    let check = |h: &Harness<'_, G>, what: &str, f: usize| {
        let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
        assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
    };
    type Step = fn(&mut G);
    let steps: [(&str, Step); 9] = [
        ("open dialog", |g| g.dialog = true),
        ("close dialog", |g| g.dialog = false),
        ("open alert", |g| g.alert = true),
        ("close alert", |g| g.alert = false),
        ("open popover", |g| g.popover = true),
        ("toast", |g| g.add = true),
        ("close popover", |g| g.popover = false),
        ("open and close at once", |g| {
            g.dialog = true;
            g.popover = true;
        }),
        ("all closed", |g| {
            g.dialog = false;
            g.popover = false;
        }),
    ];
    for (what, step) in steps {
        step(h.state_mut());
        for f in 0..8 {
            h.step();
            check(&h, what, f);
        }
    }
    // A tooltip appearing (hover for 0.8 s) and going.
    let at = h.get_by_label("Dialog").rect().center();
    h.event(egui::Event::PointerMoved(at));
    let mut saw = false;
    for f in 0..20 {
        h.step();
        check(&h, "tooltip", f);
        saw |= h.query_by_role(egui::accesskit::Role::Tooltip).is_some();
    }
    assert!(saw, "the tooltip appeared");
    h.event(egui::Event::PointerMoved(egui::pos2(590.0, 390.0)));
    for f in 0..4 {
        h.step();
        check(&h, "tooltip gone", f);
    }
}

#[test]
fn menus_are_valid_on_every_frame() {
    // EF9: every way of opening, moving in and closing a menu, linted on every single frame
    // (the first frame of the menu is egui's invisible sizing pass: the trigger must not
    // point `controls` at it).
    struct M {
        check: bool,
        zoom: u8,
    }
    let mut h = Harness::builder().with_size(egui::vec2(500.0, 360.0)).with_step_dt(1.0 / 60.0).build_ui_state(
        |ui, m: &mut M| {
            ui.horizontal(|ui| {
                bisque_ui::MenuButton::new("File").show(
                    ui,
                    |ui, _| {
                        ui.label("File");
                    },
                    |ui, p| {
                        p.item(ui, "New", false, |ui, _| ui.label("New"));
                        p.item(ui, "Open", true, |ui, _| ui.label("Open"));
                        p.separator(ui, |ui| {
                            ui.separator();
                        });
                        p.checkbox(ui, &mut m.check, "Autosave", false, |ui, _| ui.label("Autosave"));
                        p.group(ui, "Zoom", |ui, p| {
                            for (k, l) in [(1u8, "Small"), (2, "Large")] {
                                p.radio(ui, &mut m.zoom, k, l, false, |ui, _| ui.label(l));
                            }
                        });
                    },
                );
                bisque_ui::Button::new("After").show(ui, |ui, _| ui.label("After"));
            });
        },
        M { check: false, zoom: 1 },
    );
    bisque_ui::install(&h.ctx);
    let check = |h: &Harness<'_, M>, what: &str, f: usize| {
        let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
        assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
    };
    let run = |h: &mut Harness<'_, M>, what: &str| {
        for f in 0..8 {
            h.step();
            check(h, what, f);
        }
    };
    run(&mut h, "start");
    h.get_by_label("File").focus();
    run(&mut h, "focus");
    for key in [Key::Enter, Key::ArrowDown, Key::ArrowDown, Key::Space, Key::ArrowUp, Key::End, Key::Home, Key::Escape, Key::ArrowUp, Key::Tab] {
        h.key_press(key);
        run(&mut h, &format!("{key:?}"));
    }
    let file = h.get_by_label("File").rect().center();
    h.event(Event::PointerButton { pos: file, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    run(&mut h, "mouse down opens");
    let new = h.get_by_label("New").rect().center();
    h.event(Event::PointerMoved(new));
    run(&mut h, "drag onto New");
    h.event(Event::PointerButton { pos: new, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    run(&mut h, "release chooses");
    let (target_node, target_tree) = h.get_by_label("File").accesskit_node().locate();
    h.event(Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_node, target_tree, data: None }));
    run(&mut h, "screen reader opens");
    h.key_press(Key::Escape);
    run(&mut h, "closed");
}

#[test]
fn nested_and_context_menus_are_valid_on_every_frame() {
    // EF10: submenus opened by keys and by hover, closed by Left and Escape, a choice deep
    // inside, and a context menu by right-click and Shift+F10, linted on every frame.
    let mut h = Harness::builder().with_size(egui::vec2(600.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui(|ui| {
        ui.horizontal(|ui| {
            bisque_ui::MenuButton::new("File").show(
                ui,
                |ui, _| {
                    ui.label("File");
                },
                |ui, p| {
                    p.item(ui, "New", false, |ui, _| ui.label("New"));
                    p.submenu(
                        ui,
                        "Share",
                        false,
                        |ui, _| {
                            ui.label("Share >");
                        },
                        |ui, p| {
                            p.item(ui, "Email", false, |ui, _| ui.label("Email"));
                            p.submenu(
                                ui,
                                "More",
                                false,
                                |ui, _| {
                                    ui.label("More >");
                                },
                                |ui, p| {
                                    p.item(ui, "Print", false, |ui, _| ui.label("Print"));
                                },
                            );
                        },
                    );
                    p.item(ui, "Close", false, |ui, _| ui.label("Close"));
                },
            );
            let canvas = bisque_ui::Button::new("Canvas").show(ui, |ui, _| {
                egui::Frame::new().inner_margin(20).show(ui, |ui| ui.label("Canvas"));
            });
            bisque_ui::ContextMenu::new("Canvas actions").show(&canvas.response, |ui, p| {
                p.item(ui, "Cut", false, |ui, _| ui.label("Cut"));
                p.submenu(
                    ui,
                    "Arrange",
                    false,
                    |ui, _| {
                        ui.label("Arrange >");
                    },
                    |ui, p| {
                        p.item(ui, "Front", false, |ui, _| ui.label("Front"));
                    },
                );
            });
        });
    });
    bisque_ui::install(&h.ctx);
    let run = |h: &mut Harness<'_>, what: &str| {
        for f in 0..8 {
            h.step();
            let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
            assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
        }
    };
    run(&mut h, "start");
    h.get_by_label("File").focus();
    run(&mut h, "focus");
    for key in
        [Key::Enter, Key::ArrowDown, Key::ArrowRight, Key::ArrowDown, Key::ArrowRight, Key::ArrowLeft, Key::Escape, Key::ArrowLeft, Key::ArrowRight, Key::Enter]
    {
        h.key_press(key);
        run(&mut h, &format!("{key:?}"));
    }
    h.get_by_label("File").focus();
    h.key_press(Key::Enter);
    run(&mut h, "reopen");
    let share = h.get_by_label("Share").rect().center();
    h.event(Event::PointerMoved(share));
    run(&mut h, "hover Share");
    let email = h.get_by_label("Email").rect().center();
    h.event(Event::PointerMoved(email));
    run(&mut h, "into the submenu");
    h.event(Event::PointerButton { pos: email, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.event(Event::PointerButton { pos: email, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    run(&mut h, "click Email");
    let canvas = h.get_by_label("Canvas").rect().center();
    h.event(Event::PointerMoved(canvas));
    h.event(Event::PointerButton { pos: canvas, button: PointerButton::Secondary, pressed: true, modifiers: Modifiers::NONE });
    h.event(Event::PointerButton { pos: canvas, button: PointerButton::Secondary, pressed: false, modifiers: Modifiers::NONE });
    run(&mut h, "right-click");
    h.key_press(Key::Escape);
    run(&mut h, "Escape");
    h.get_by_label("Canvas").focus();
    h.key_press_modifiers(Modifiers::SHIFT, Key::F10);
    run(&mut h, "Shift+F10");
    h.key_press(Key::End);
    h.key_press(Key::ArrowRight);
    run(&mut h, "Arrange");
    h.key_press(Key::Enter);
    run(&mut h, "choose Front");
}

#[test]
fn menubars_are_valid_on_every_frame() {
    // EF11: a menubar moved along, opened, switched by keys and by the pointer, a submenu in it,
    // and a choice, linted on every frame.
    let mut h = Harness::builder().with_size(egui::vec2(600.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui(|ui| {
        bisque_ui::Menubar::new("App").show(ui, |ui, bar| {
            bar.menu(
                ui,
                "File",
                false,
                |ui, _| {
                    ui.label("File");
                },
                |ui, p| {
                    p.item(ui, "New", false, |ui, _| ui.label("New"));
                    p.submenu(
                        ui,
                        "Recent",
                        false,
                        |ui, _| {
                            ui.label("Recent >");
                        },
                        |ui, p| {
                            p.item(ui, "a.txt", false, |ui, _| ui.label("a.txt"));
                        },
                    );
                },
            );
            bar.menu(
                ui,
                "Edit",
                false,
                |ui, _| {
                    ui.label("Edit");
                },
                |ui, p| {
                    p.item(ui, "Undo", false, |ui, _| ui.label("Undo"));
                },
            );
            bar.menu(
                ui,
                "Help",
                true,
                |ui, _| {
                    ui.label("Help");
                },
                |ui, p| {
                    p.item(ui, "About", false, |ui, _| ui.label("About"));
                },
            );
        });
    });
    bisque_ui::install(&h.ctx);
    let run = |h: &mut Harness<'_>, what: &str| {
        for f in 0..8 {
            h.step();
            let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
            assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
        }
    };
    run(&mut h, "start");
    h.get_by_label("File").focus();
    run(&mut h, "focus");
    for key in [
        Key::ArrowRight,
        Key::ArrowLeft,
        Key::ArrowDown,
        Key::ArrowDown,
        Key::ArrowRight,
        Key::ArrowRight,
        Key::ArrowRight,
        Key::ArrowLeft,
        Key::Escape,
        Key::End,
        Key::Home,
        Key::Enter,
        Key::Enter,
    ] {
        h.key_press(key);
        run(&mut h, &format!("{key:?}"));
    }
    let file = h.get_by_label("File").rect().center();
    h.event(Event::PointerMoved(file));
    h.event(Event::PointerButton { pos: file, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.event(Event::PointerButton { pos: file, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    run(&mut h, "click File");
    let edit = h.get_by_label("Edit").rect().center();
    h.event(Event::PointerMoved(edit));
    run(&mut h, "slide to Edit");
    let undo = h.get_by_label("Undo").rect().center();
    h.event(Event::PointerMoved(undo));
    h.event(Event::PointerButton { pos: undo, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.event(Event::PointerButton { pos: undo, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    run(&mut h, "choose Undo");
}

/// The active descendant must be in every frame's tree while rows come and go.
#[test]
fn a_virtualized_grouped_listbox_is_valid_on_every_frame() {
    struct L(bisque_ui::Collection<u32>, bisque_ui::Selection<u32>);
    let sections = |n: u32| {
        bisque_ui::Collection::with_sections((0..n).map(|s| (format!("S{s}"), (0..5).map(|i| Item::new(s * 5 + i, format!("Row {}", s * 5 + i))).collect())))
    };
    let mut h = Harness::builder().with_size(egui::vec2(300.0, 200.0)).build_ui_state(
        |ui, l: &mut L| {
            bisque_ui::ListBox::multiple("Rows", &l.0, &mut l.1).show_rows(ui, 20.0, 80.0, |ui, i, _| drop(ui.label(&i.label)));
        },
        L(sections(40), Default::default()),
    );
    bisque_ui::install(&h.ctx);
    let frames = |h: &mut Harness<'_, L>, what: &str| {
        for f in 0..4 {
            h.step();
            let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
            assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
        }
    };
    frames(&mut h, "start");
    for key in [Key::Tab, Key::End, Key::ArrowUp, Key::Home, Key::PageDown, Key::Space] {
        h.key_press(key);
        frames(&mut h, &format!("{key:?}"));
    }
    h.event(Event::PointerMoved(egui::pos2(50.0, 50.0)));
    h.event(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -900.0),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    frames(&mut h, "wheel");
    for n in [1, 0, 3] {
        h.state_mut().0 = sections(n);
        frames(&mut h, "other items");
        h.key_press(Key::End);
        frames(&mut h, "End");
    }
    let node = h.get_by_role_and_label(Role::ListBoxOption, "Row 14").accesskit_node().locate();
    h.event(Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_node: node.0, target_tree: node.1, data: None }));
    frames(&mut h, "AT click");
}

/// Opening and closing: `controls`, the active descendant and focus must point at nodes that are
/// there, also in the frame egui spends sizing the popup.
#[test]
fn a_select_is_valid_on_every_frame() {
    struct L(bisque_ui::Collection<u32>, Option<u32>);
    let items = |n: u32| bisque_ui::Collection::new((0..n).map(|i| Item::new(i, format!("Row {i}"))).collect());
    let mut h = Harness::builder().with_size(egui::vec2(300.0, 260.0)).build_ui_state(
        |ui, l: &mut L| {
            let s = bisque_ui::Select::single("Rows", &l.0, &mut l.1).placeholder("None").rows(20.0, 100.0);
            s.show(ui, |ui, s| drop(ui.label(&s.text)), |ui, i, _| drop(ui.label(&i.label)));
        },
        L(items(50), None),
    );
    bisque_ui::install(&h.ctx);
    let frames = |h: &mut Harness<'_, L>, what: &str| {
        for f in 0..4 {
            h.step();
            let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
            assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
        }
    };
    frames(&mut h, "start");
    for key in [Key::Tab, Key::ArrowDown, Key::End, Key::Enter, Key::Space, Key::Home, Key::Escape, Key::ArrowUp, Key::Tab] {
        h.key_press(key);
        frames(&mut h, &format!("{key:?}"));
    }
    for action in [Action::Expand, Action::Collapse, Action::Click] {
        let node = h.get_by_role(Role::ComboBox).accesskit_node().locate();
        h.event(Event::AccessKitActionRequest(ActionRequest { action, target_node: node.0, target_tree: node.1, data: None }));
        frames(&mut h, &format!("{action:?}"));
    }
    h.state_mut().0 = items(2);
    frames(&mut h, "fewer options");
    h.state_mut().0 = items(0);
    frames(&mut h, "none");
}

#[test]
fn a_search_list_is_valid_on_every_frame() {
    struct L(bisque_ui::Collection<u32>, String, bool);
    let items = |n: u32| {
        let of = |r: std::ops::Range<u32>| r.map(|i| Item::new(i, format!("Row {i}"))).collect::<Vec<_>>();
        bisque_ui::Collection::with_sections([("First".to_owned(), of(0..n / 2)), ("Second".to_owned(), of(n / 2..n))])
    };
    let mut h = Harness::builder().with_size(egui::vec2(300.0, 260.0)).build_ui_state(
        |ui, l: &mut L| {
            let list = bisque_ui::SearchList::new("Rows", &l.0, &mut l.1).rows(20.0, 100.0).loading(l.2);
            list.show(ui, |ui, edit| ui.add(edit), |ui, i, _| drop(ui.label(&i.label)));
        },
        L(items(50), String::new(), false),
    );
    bisque_ui::install(&h.ctx);
    let frames = |h: &mut Harness<'_, L>, what: &str| {
        for f in 0..4 {
            h.step();
            let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
            assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
        }
    };
    frames(&mut h, "start");
    for key in [Key::Tab, Key::ArrowDown, Key::End, Key::Enter, Key::Home] {
        h.key_press(key);
        frames(&mut h, &format!("{key:?}"));
    }
    for text in ["4", "9", "9"] {
        h.event(Event::Text(text.into()));
        frames(&mut h, text);
    }
    h.key_press(Key::Escape);
    frames(&mut h, "Escape");
    h.key_press(Key::End);
    for (n, loading) in [(20, false), (20, true), (0, true), (0, false), (3, false)] {
        (h.state_mut().0, h.state_mut().2) = (items(n), loading);
        frames(&mut h, &format!("{n} options, loading {loading}"));
    }
}

#[test]
fn a_multiple_combobox_with_sections_is_valid_on_every_frame() {
    struct L(bisque_ui::Collection<u32>, bisque_ui::core::Selection<u32>);
    let items = |n: u32| {
        let part = |r: std::ops::Range<u32>| r.map(|i| Item::new(i, format!("Row {i}")).disabled(i % 7 == 3)).collect::<Vec<_>>();
        bisque_ui::Collection::with_sections([("One".to_owned(), part(0..n / 3)), (String::new(), part(n / 3..n / 2)), ("Three".to_owned(), part(n / 2..n))])
    };
    let mut h = Harness::builder()
        .with_size(egui::vec2(300.0, 260.0))
        .build_ui_state(|ui, l: &mut L| drop(Combobox::multiple("Rows", &l.0, &mut l.1).show(ui, &mut Wireframe)), L(items(50), Default::default()));
    bisque_ui::install(&h.ctx);
    let frames = |h: &mut Harness<'_, L>, what: &str| {
        for f in 0..4 {
            h.step();
            let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
            assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
        }
    };
    frames(&mut h, "start");
    for key in [Key::Tab, Key::ArrowDown, Key::PageDown, Key::PageDown, Key::Enter, Key::ArrowUp, Key::Escape, Key::ArrowUp, Key::Enter] {
        h.key_press(key);
        frames(&mut h, &format!("{key:?}"));
    }
    for text in ["4", "9", "z"] {
        h.event(Event::Text(text.to_owned()));
        frames(&mut h, text);
    }
    h.state_mut().0 = items(4);
    frames(&mut h, "fewer options");
    h.state_mut().0 = items(0);
    frames(&mut h, "no options");
}

#[test]
fn an_autocomplete_is_valid_on_every_frame() {
    for inline in [false, true] {
        struct L(Vec<Item<u32>>, String);
        let items = |n: u32| (0..n).map(|i| Item::new(i, format!("Row {i}")).disabled(i % 7 == 3)).collect::<Vec<_>>();
        let mut h = Harness::builder().with_size(egui::vec2(300.0, 260.0)).build_ui_state(
            |ui, l: &mut L| drop(bisque_ui::Autocomplete::new("Rows", &l.0, &mut l.1).inline(inline).show(ui, &mut Wireframe)),
            L(items(50), String::new()),
        );
        bisque_ui::install(&h.ctx);
        let frames = |h: &mut Harness<'_, L>, what: &str| {
            for f in 0..4 {
                h.step();
                let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
                assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
            }
        };
        frames(&mut h, "start");
        for key in [Key::Tab, Key::ArrowDown, Key::PageDown, Key::PageDown, Key::Escape, Key::ArrowUp, Key::Enter, Key::Backspace] {
            h.key_press(key);
            frames(&mut h, &format!("{key:?}"));
        }
        h.key_press(Key::ArrowDown);
        frames(&mut h, "a suggestion");
        h.state_mut().0 = vec![];
        frames(&mut h, "no suggestions");
        h.state_mut().0 = items(50);
        frames(&mut h, "suggestions again");
        h.state_mut().1 = "zz".to_owned();
        frames(&mut h, "a value without a match");
    }
}

#[test]
fn a_scroll_area_is_valid_on_every_frame() {
    use bisque_ui::{ScrollArea, ShowBars};
    for show in [ShowBars::Auto, ShowBars::Always, ShowBars::Hover, ShowBars::Scroll] {
        let mut h = Harness::builder().with_size(egui::vec2(300.0, 260.0)).build_ui_state(
            |ui, rows: &mut usize| {
                ScrollArea::both("Rows").bars(show).max_height(150.0).show(ui, Wireframe::scroll_bar, |ui| {
                    for i in 0..*rows {
                        drop(Button::new(format!("Row {i}")).show(ui, |ui, _| ui.label(format!("Row {i} {}", "wide ".repeat(20)))));
                    }
                });
            },
            30,
        );
        bisque_ui::install(&h.ctx);
        let frames = |h: &mut Harness<'_, usize>, what: &str| {
            for f in 0..4 {
                h.step();
                let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
                assert!(problems.is_empty(), "{show:?}, {what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
            }
        };
        frames(&mut h, "start");
        for key in [Key::Tab, Key::PageDown, Key::End, Key::ArrowRight, Key::Tab, Key::Tab, Key::Home] {
            h.key_press(key);
            frames(&mut h, &format!("{key:?}"));
        }
        for rows in [0, 1, 200] {
            *h.state_mut() = rows;
            frames(&mut h, &format!("{rows} rows"));
        }
    }
}

/// Opening, closing, scrolling parents out of view and replacing the nodes: valid on each frame.
#[test]
fn a_tree_is_valid_on_every_frame() {
    use bisque_ui::{Expanded, Tree, TreeData, TreeNode};
    let nodes = |roots: usize, each: usize| {
        TreeData::new((0..roots).map(|r| {
            TreeNode::new(r * 1000, format!("Folder {r}"))
                .children((1..=each).map(|i| TreeNode::new(r * 1000 + i, format!("File {r}.{i}")).disabled(i % 5 == 0)))
        }))
    };
    for rows in [None, Some(100.0)] {
        let mut h = Harness::builder().with_size(egui::vec2(300.0, 260.0)).build_ui_state(
            |ui, (data, open, one): &mut (TreeData<usize>, Expanded<usize>, Option<usize>)| {
                let tree = Tree::single("Files", data, open, one);
                match rows {
                    Some(h) => tree.show_rows(ui, 20.0, h, |ui, i, _| drop(ui.label(&i.label))),
                    None => tree.show(ui, |ui, i, _| drop(ui.label(&i.label))),
                };
            },
            (nodes(4, 12), Expanded::new(), None),
        );
        bisque_ui::install(&h.ctx);
        let frames = |h: &mut Harness<'_, _>, what: &str| {
            for f in 0..4 {
                h.step();
                let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
                assert!(problems.is_empty(), "{rows:?}, {what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
            }
        };
        frames(&mut h, "start");
        for key in [
            Key::Tab,
            Key::ArrowRight,
            Key::ArrowRight,
            Key::PageDown,
            Key::PageDown,
            Key::ArrowLeft,
            Key::ArrowLeft,
            Key::End,
            Key::ArrowRight,
            Key::End,
            Key::Tab,
        ] {
            h.key_press(key);
            frames(&mut h, &format!("{key:?}"));
        }
        for (roots, each) in [(0, 0), (1, 0), (2, 200), (1, 1)] {
            h.state_mut().0 = nodes(roots, each);
            frames(&mut h, &format!("{roots} roots of {each}"));
        }
    }
}

/// Removing, wrapping, and tags that come and go: valid on each frame. Also as a combobox's chips.
#[test]
fn tags_and_chips_are_valid_on_every_frame() {
    use bisque_ui::{Collection, Combobox, Item, Selection, TagGroup};
    let numbered = |r: std::ops::Range<usize>| Collection::new(r.map(|i| Item::new(i, format!("Tag {i}")).disabled(i % 5 == 1)).collect());
    let options = Collection::new((0..9).map(|i| Item::new(i, format!("Option {i}"))).collect());
    let scene = move |ui: &mut egui::Ui, (tags, many): &mut (Collection<usize>, Selection<usize>)| {
        let removed = TagGroup::new("Tags", tags).removable(true).show(ui, |ui, item, tag| {
            ui.label(&item.label);
            tag.remove(ui, |ui, _| drop(ui.label("x")));
        });
        if !removed.removed.is_empty() {
            *tags = Collection::new(tags.items().iter().filter(|t| !removed.removed.contains(&t.key)).cloned().collect());
        }
        let chips = Combobox::multiple("Options", &options, many).chips(|ui, item, tag| {
            ui.label(&item.label);
            tag.remove(ui, |ui, _| drop(ui.label("x")));
        });
        chips.show(ui, &mut bisque_ui::wireframe::Wireframe);
    };
    let mut h = Harness::builder().with_size(egui::vec2(300.0, 400.0)).build_ui_state(scene, (numbered(0..12), Selection::from_keys(0..6)));
    bisque_ui::install(&h.ctx);
    let frames = |h: &mut Harness<'_, _>, what: &str| {
        for f in 0..4 {
            h.step();
            let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
            assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
        }
    };
    frames(&mut h, "start");
    for key in [Key::Tab, Key::Delete, Key::End, Key::Backspace, Key::Tab, Key::Enter, Key::Tab, Key::Tab, Key::Backspace, Key::ArrowLeft] {
        h.key_press(key);
        frames(&mut h, &format!("{key:?}"));
    }
    for key in [Key::Delete, Key::ArrowLeft, Key::Backspace, Key::ArrowDown, Key::Enter, Key::Escape] {
        h.key_press(key);
        frames(&mut h, &format!("chips, {key:?}"));
    }
    for (tags, many) in [(0..0, 0..0), (0..30, 0..9), (5..6, 3..4), (40..60, 0..0), (0..0, 0..9)] {
        let what = format!("{tags:?} {many:?}");
        *h.state_mut() = (numbered(tags), Selection::from_keys(many));
        frames(&mut h, &what);
    }
}

/// Sorting, scrolling both ways, editing, and rows and columns that come and go: valid on each frame.
#[test]
fn a_grid_is_valid_on_every_frame() {
    use bisque_ui::{Collection, Column, ColumnWidths, Grid, Item, NumberField, Sort};
    struct S {
        rows: usize,
        columns: usize,
        widths: Option<ColumnWidths>,
        sort: Option<Sort>,
        one: Option<usize>,
        number: Option<f64>,
    }
    let scene = |ui: &mut egui::Ui, s: &mut S| {
        let rows = Collection::new((0..s.rows).map(|i| Item::new(i, format!("Row {i}")).disabled(i % 5 == 1)).collect());
        let columns: Vec<Column> = (0..s.columns).map(|i| Column::new(format!("Column {i}")).sortable(i == 0).resizable(true)).collect();
        let S { sort, one, number, widths, .. } = s;
        let mut grid = Grid::single("Table", &columns, &rows, one).sort(sort).row_height(20.0).max_height(100.0);
        if let Some(widths) = widths {
            grid = grid.widths(widths);
        }
        grid.show(
            ui,
            |ui, h| drop(ui.label(h.label)),
            |ui, c| {
                if c.column == 1 && c.edit() {
                    NumberField::new("Number", number).show(ui, |ui, f| drop(f.input(ui, 50.0)));
                } else {
                    let text = format!("Cell {}.{}", c.row.key, c.column);
                    c.text(ui, text);
                }
            },
        );
    };
    let start = |widths| S { rows: 50, columns: 6, widths, sort: None, one: None, number: Some(1.0) };
    let new = |s: S| {
        let h = Harness::builder().with_size(egui::vec2(300.0, 260.0)).build_ui_state(scene, s);
        bisque_ui::install(&h.ctx);
        h
    };
    let mut h = new(start(None));
    let frames = |h: &mut Harness<'_, _>, what: &str| {
        for f in 0..4 {
            h.step();
            let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
            assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
        }
    };
    frames(&mut h, "start");
    let keys = [Key::Tab, Key::ArrowUp, Key::Space, Key::ArrowDown, Key::PageDown, Key::End, Key::PageDown, Key::Home, Key::ArrowRight, Key::F2];
    for key in keys.into_iter().chain([Key::Num5, Key::F2, Key::Enter, Key::Escape, Key::Enter, Key::Tab]) {
        h.key_press(key);
        frames(&mut h, &format!("{key:?}"));
    }
    h.key_press(Key::Tab);
    for (rows, columns) in [(3, 6), (0, 6), (0, 0), (50, 0), (50, 1), (50, 6)] {
        (h.state_mut().rows, h.state_mut().columns) = (rows, columns);
        frames(&mut h, &format!("{rows} rows of {columns}"));
    }

    // Resizing: by keys, and columns that go away under the focus.
    let mut h = new(start(Some(ColumnWidths::new())));
    frames(&mut h, "resizable");
    let keys = [Key::Tab, Key::ArrowUp, Key::F2, Key::ArrowRight, Key::Space, Key::Escape, Key::ArrowRight, Key::Enter, Key::End, Key::Home, Key::Enter];
    for key in keys.into_iter().chain([Key::End, Key::F2, Key::PageUp]) {
        h.key_press(key);
        frames(&mut h, &format!("resizing, {key:?}"));
    }
    for columns in [2, 0, 6] {
        h.state_mut().columns = columns;
        frames(&mut h, &format!("resizing, {columns} columns"));
    }
}

/// A date that is typed, emptied, left half filled, refused and replaced: the focus and the tree are right on each frame.
#[test]
fn a_date_field_is_valid_on_every_frame() {
    use bisque_ui::core::Date;
    use bisque_ui::DateField;
    #[derive(Default)]
    struct S {
        value: Option<Date>,
        max: Option<Date>,
        read_only: bool,
        disabled: bool,
        gone: bool,
    }
    let today = Date::new(2026, 12, 24).unwrap();
    let scene = move |ui: &mut egui::Ui, s: &mut S| {
        if !s.gone {
            let field = DateField::new("Date", &mut s.value, today).max(s.max).read_only(s.read_only).disabled(s.disabled);
            field.show(ui, |ui, f| f.segments(ui, |ui, p| drop(ui.label(&*p.text)), |ui, t| drop(ui.label(t))));
        }
        let _ = ui.button("After");
    };
    let mut h = Harness::builder().with_size(egui::vec2(400.0, 200.0)).build_ui_state(scene, S::default());
    bisque_ui::install(&h.ctx);
    let frames = |h: &mut Harness<'_, S>, what: &str| {
        for f in 0..4 {
            h.step();
            let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
            assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
            // From one part to the next, the focus is never nowhere in between.
            assert!(what == "start" || h.state().disabled || h.state().gone || h.ctx.memory(|m| m.focused()).is_some(), "{what}, frame {f}: no focus");
        }
    };
    frames(&mut h, "start");
    let changes: [fn(&mut S); 6] = [
        |s| s.max = Date::new(2020, 1, 1),
        |s| s.value = Some(Date::MAX),
        |s| s.read_only = true,
        |s| (s.read_only, s.value) = (false, None),
        |s| s.disabled = true,
        |s| s.gone = true,
    ];
    for (n, change) in changes.into_iter().enumerate() {
        for key in [Key::Tab, Key::Tab, Key::ArrowRight, Key::ArrowUp, Key::ArrowLeft, Key::Backspace, Key::End] {
            h.key_press(key);
            frames(&mut h, &format!("{key:?} before change {n}"));
        }
        for text in ["1", "23", "1/2", "0", "99999"] {
            h.event(egui::Event::Text(text.to_owned()));
            frames(&mut h, &format!("{text} before change {n}"));
        }
        change(h.state_mut());
        frames(&mut h, &format!("change {n}"));
    }
}

/// Turning pages, going past the months shown, limits and months that come and go: valid on each frame.
/// Between two frames of a range that is begun, dragged, given up and left.
#[test]
fn a_range_calendar_is_valid_on_every_frame() {
    use bisque_ui::core::{Date, DateRange};
    use bisque_ui::Calendar;
    let today = Date::new(2026, 12, 24).unwrap();
    let scene = move |ui: &mut egui::Ui, (value, months): &mut (Option<DateRange>, usize)| {
        let months = *months;
        Calendar::range("Stay", value, today).months(months).page(1).unavailable(|d| d.day() == 28).show(ui, |ui, cal| {
            cal.next(ui, |ui, _| ui.label(">"));
            for month in 0..months {
                cal.month(ui, month, |ui, h| drop(ui.label(&*h.text)), |ui, d| drop(ui.label(d.date.day().to_string())));
            }
        });
        let _ = ui.button("After");
    };
    let mut h = Harness::builder().with_size(egui::vec2(400.0, 600.0)).build_ui_state(scene, (None, 1));
    bisque_ui::install(&h.ctx);
    let frames = |h: &mut Harness<'_, _>, what: &str| {
        for f in 0..4 {
            h.step();
            let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
            assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
        }
    };
    frames(&mut h, "start");
    let keys = [Key::Tab, Key::Tab, Key::Enter, Key::ArrowDown, Key::PageDown, Key::Escape, Key::Space, Key::ArrowUp, Key::Space, Key::Enter, Key::Tab];
    for months in [1, 2, 1] {
        h.state_mut().1 = months;
        for key in keys {
            h.key_press(key);
            frames(&mut h, &format!("{key:?} with {months} months"));
        }
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        let (from, to) = (egui::pos2(60.0, 80.0), egui::pos2(150.0, 140.0));
        for event in [egui::Event::PointerMoved(from), button(from, true), egui::Event::PointerMoved(to), button(to, false)] {
            h.event(event);
            frames(&mut h, &format!("a drag with {months} months"));
        }
    }
}

#[test]
fn a_calendar_is_valid_on_every_frame() {
    use bisque_ui::core::Date;
    use bisque_ui::Calendar;
    struct S {
        months: usize,
        value: Option<Date>,
        min: Option<Date>,
        outside: bool,
        disabled: bool,
    }
    let today = Date::new(2026, 12, 24).unwrap();
    let scene = move |ui: &mut egui::Ui, s: &mut S| {
        let months = s.months;
        let calendar = Calendar::new("Date", &mut s.value, today).months(months).page(1).min(s.min).outside_days(s.outside).week_numbers(true);
        calendar.unavailable(|d| d.day() == 25).disabled(s.disabled).show(ui, |ui, cal| {
            cal.previous(ui, |ui, _| ui.label("<"));
            cal.next(ui, |ui, _| ui.label(">"));
            // The app may leave out a month, also the one with the current day.
            for month in 0..months.min(2) {
                cal.month(ui, month, |ui, h| drop(ui.label(&*h.text)), |ui, d| drop(ui.label(d.date.day().to_string())));
            }
        });
    };
    let start = S { months: 1, value: None, min: None, outside: true, disabled: false };
    let mut h = Harness::builder().with_size(egui::vec2(400.0, 600.0)).build_ui_state(scene, start);
    bisque_ui::install(&h.ctx);
    let frames = |h: &mut Harness<'_, _>, what: &str| {
        for f in 0..4 {
            h.step();
            let problems = bisque_test::Lint::default().check(&h.root().accesskit_node());
            assert!(problems.is_empty(), "{what}, frame {f}: {:?}", problems.iter().map(ToString::to_string).collect::<Vec<_>>());
        }
    };
    frames(&mut h, "start");
    let keys = [Key::Tab, Key::Enter, Key::Tab, Key::Space, Key::Tab, Key::ArrowRight, Key::Space, Key::PageDown, Key::Home, Key::PageUp, Key::PageUp];
    for months in [1, 2, 3, 1] {
        h.state_mut().months = months;
        frames(&mut h, &format!("{months} months"));
        for key in keys {
            h.key_press(key);
            frames(&mut h, &format!("{key:?} with {months} months"));
        }
    }
    let changes: [fn(&mut S); 6] = [
        |s| s.min = Date::new(2027, 6, 10),
        |s| s.value = Date::new(2030, 1, 1),
        |s| s.outside = false,
        |s| s.disabled = true,
        |s| s.disabled = false,
        |s| s.value = Some(Date::MAX),
    ];
    for (n, change) in changes.into_iter().enumerate() {
        change(h.state_mut());
        frames(&mut h, &format!("change {n}"));
    }
}
