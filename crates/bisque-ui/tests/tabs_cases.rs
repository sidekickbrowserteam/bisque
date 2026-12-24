//! Tabs: the reference tests that `tests/tabs.rs` doesn't cover: closing tabs, what is inside a tab
//! or a panel, tabs within tabs and in a dialog. Radix, Base UI, React Aria, Ariakit (`closable`).

use bisque_test::User;
use bisque_ui::{Button, Dialog, NumberField, ScrollArea, Tabs};
use egui::accesskit::Role;
use egui::{vec2, Key, Rect, Sense};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

type U = User<'static, S>;

#[derive(Default)]
struct S {
    tabs: Vec<(&'static str, bool)>,
    value: Option<&'static str>,
    manual: bool,
    /// Every tab has a close mark: a plain click area, or a button.
    marks: bool,
    mark_buttons: bool,
    /// Something above the tabs.
    banner: bool,
    /// Controls in the panel of "B": how many, and are they disabled?
    inside: usize,
    inside_disabled: bool,
    /// A number field in the panel of "A".
    field: bool,
    number: Option<f64>,
    changes: Vec<&'static str>,
    mark_rects: Vec<(&'static str, Rect)>,
}

fn button(ui: &mut egui::Ui, label: &str, disabled: bool) -> bool {
    Button::new(label).disabled(disabled).show(ui, |ui, _| ui.label(label)).pressed.is_some()
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.banner {
        ui.label("News");
        button(ui, "Read", false);
    }
    button(ui, "Before", false);
    let (tabs, marks, mark_buttons) = (s.tabs.clone(), s.marks, s.mark_buttons);
    let mut close = None;
    let mut rects = vec![];
    let mut focused = None;
    let out = Tabs::new("Notes", &mut s.value).manual(s.manual).show(ui, |list, ui| {
        ui.horizontal(|ui| {
            for (k, disabled) in tabs {
                list.tab(ui, k, k, disabled, |ui, st| {
                    if st.control.focused {
                        focused = Some(k);
                    }
                    ui.label(k);
                    if marks {
                        let r = ui.allocate_response(vec2(12.0, 12.0), Sense::CLICK);
                        rects.push((k, r.rect));
                        if r.clicked() {
                            close = Some(k);
                        }
                    }
                    if mark_buttons && button(ui, &format!("Close {k}"), false) {
                        close = Some(k);
                    }
                });
            }
        });
    });
    s.mark_rects = rects;
    if let Some((k, _)) = out.changed {
        s.changes.push(k);
    }
    if ui.input(|i| i.key_pressed(Key::Delete)) {
        close = close.or(focused);
    }
    out.panel(ui, |ui, k| {
        ui.label(format!("Text of {k}"));
        if *k == "B" {
            for i in 0..s.inside {
                button(ui, &format!("Inside {i}"), s.inside_disabled);
            }
        }
        if *k == "A" && s.field {
            NumberField::new("Amount", &mut s.number).show(ui, |ui, parts| {
                parts.input(ui, 80.0);
            });
        }
    });
    button(ui, "After", false);
    if let Some(k) = close {
        s.tabs.retain(|t| t.0 != k);
    }
}

fn user(tabs: &[&'static str], s: S) -> U {
    let s = S { tabs: tabs.iter().map(|t| (*t, false)).collect(), ..s };
    let h = Harness::builder().with_size(vec2(500.0, 300.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn both(u: &U) -> (Option<String>, Option<&'static str>) {
    (u.focused(), u.state().value)
}

#[test]
fn ariakit_closing_the_focused_tab_goes_to_the_next_one_or_from_the_last_to_the_one_before() {
    let mut u = user(&["A", "B", "C"], S { value: Some("B"), ..S::default() });
    u.tab_to("B");
    u.key(Key::Delete);
    assert_eq!(both(&u), (Some("C".into()), Some("C")));
    u.key(Key::Delete);
    assert_eq!(both(&u), (Some("A".into()), Some("A")));
    u.key(Key::Delete);
    assert_eq!(both(&u), (None, None), "none left");
    u.state_mut().tabs = vec![("D", true), ("E", false)];
    u.settle();
    assert_eq!(both(&u), (None, Some("E")));
}

#[test]
fn base_ui_in_manual_mode_closing_a_focused_tab_keeps_the_selection() {
    let mut u = user(&["A", "B", "C"], S { value: Some("A"), manual: true, ..S::default() });
    u.tab_to("A");
    u.key(Key::ArrowRight);
    u.key(Key::Delete);
    assert_eq!(both(&u), (Some("C".into()), Some("A")));
}

#[test]
fn closing_the_focused_tab_passes_over_disabled_ones() {
    let mut u = user(&["A", "B", "C", "D"], S { value: Some("B"), ..S::default() });
    u.state_mut().tabs[2].1 = true;
    u.tab_to("B");
    u.key(Key::Delete);
    assert_eq!(both(&u), (Some("D".into()), Some("D")));
    u.key(Key::Delete);
    assert_eq!(both(&u), (Some("A".into()), Some("A")));
}

#[test]
fn ariakit_a_close_mark_closes_and_leaves_focus_and_selection() {
    let mut u = user(&["A", "B", "C"], S { value: Some("A"), marks: true, ..S::default() });
    u.tab_to("A");
    let mark = u.state().mark_rects[1].1.center();
    u.click_at(mark);
    u.settle();
    assert_eq!(u.state().tabs.len(), 2);
    assert_eq!(both(&u), (Some("A".into()), Some("A")));
    assert!(u.state().changes.is_empty(), "{:?}", u.state().changes);
    let mark = u.state().mark_rects[0].1.center();
    u.click_at(mark);
    u.settle();
    assert_eq!(both(&u), (Some("C".into()), Some("C")), "it had the focus");
}

#[test]
fn radix_a_button_inside_a_tab_is_its_own() {
    let mut u = user(&["A", "B", "C"], S { value: Some("A"), mark_buttons: true, ..S::default() });
    u.tab_to("A");
    u.key(Key::ArrowRight);
    assert_eq!(both(&u), (Some("B".into()), Some("B")), "arrows go from tab to tab");
    u.key(Key::ArrowLeft);
    u.tab_to("Close C");
    assert_eq!(u.state().value, Some("A"));
    u.key(Key::Space);
    assert_eq!((u.state().tabs.len(), u.state().value), (2, Some("A")), "Space is the button's");
}

#[test]
fn react_aria_the_panel_is_a_tab_stop_only_without_one_inside() {
    let mut u = user(&["A", "B"], S { value: Some("B"), inside: 2, ..S::default() });
    u.tab_to("B");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Inside 0"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("B"));
    u.key(Key::ArrowLeft);
    u.tab();
    assert_eq!(u.focused_role(), Some(Role::TabPanel), "A has only text");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.state_mut().value = Some("B");
    u.state_mut().inside_disabled = true;
    u.settle();
    u.tab_to("B");
    u.tab();
    assert_eq!(u.focused_role(), Some(Role::TabPanel), "nothing inside can take the focus");
    // It gets one while it has the focus: the focus stays, and the panel leaves the order after.
    u.state_mut().inside_disabled = false;
    u.settle();
    assert_eq!(u.focused_role(), Some(Role::TabPanel));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Inside 0"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("B"));
}

#[test]
fn radix_what_is_being_typed_in_a_panel_counts_when_another_tab_is_pressed() {
    let mut u = user(&["A", "B"], S { value: Some("A"), field: true, number: Some(5.0), ..S::default() });
    u.tab_to("Amount");
    u.chord(egui::Modifiers::COMMAND, Key::A);
    u.type_text("42");
    u.click("B");
    assert_eq!((u.state().value, u.state().number), (Some("B"), Some(42.0)));
    assert_eq!(u.focused().as_deref(), Some("B"));
    assert_eq!(u.state().changes, ["B"], "reported once");
}

#[test]
fn what_appears_above_the_tabs_takes_no_focus_from_them() {
    let mut u = user(&["A", "B", "C"], S { value: Some("B"), ..S::default() });
    u.tab_to("B");
    u.state_mut().banner = true;
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("B"));
    u.key(Key::ArrowRight);
    u.state_mut().banner = false;
    u.settle();
    assert_eq!(both(&u), (Some("C".into()), Some("C")));
    // And from a control in the panel.
    u.state_mut().value = Some("B");
    u.state_mut().inside = 1;
    u.settle();
    u.tab_to("Inside 0");
    u.state_mut().banner = true;
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Inside 0"));
}

#[test]
fn react_aria_tabs_within_tabs_each_have_their_own_keys_and_names_may_repeat() {
    let h = Harness::builder().with_size(vec2(500.0, 300.0)).build_ui_state(
        |ui, s: &mut (Option<u8>, Option<u8>)| {
            let row = |list: &mut bisque_ui::TabList<u8>, ui: &mut egui::Ui, names: [&str; 2]| {
                ui.horizontal(|ui| {
                    for (i, n) in names.into_iter().enumerate() {
                        list.tab(ui, i as u8, n, false, |ui, _| ui.label(n));
                    }
                });
            };
            let outer = Tabs::new("Tabs", &mut s.0).show(ui, |l, ui| row(l, ui, ["One", "Two"]));
            outer.panel(ui, |ui, _| {
                let inner = Tabs::new("Tabs", &mut s.1).show(ui, |l, ui| row(l, ui, ["In one", "In two"]));
                inner.panel(ui, |ui, k| ui.label(format!("Inner {k}")));
            });
        },
        (Some(0), Some(0)),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u.tab_to("One");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("In one"));
    u.key(Key::ArrowRight);
    assert_eq!(*u.state(), (Some(0), Some(1)));
    u.tab();
    assert_eq!(u.focused_role(), Some(Role::TabPanel));
    u.shift_tab();
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("One"));
    u.key(Key::End);
    assert_eq!(*u.state(), (Some(1), Some(1)));
    assert_eq!(u.query_all_by_role(Role::TabPanel).count(), 2);
}

#[test]
fn base_ui_tabs_in_a_dialog() {
    tabs_in_a_dialog(false);
}

/// One whose size changes as it opens is laid out again, which would hide a wrong first choice.
#[test]
fn tabs_in_a_dialog_that_keeps_its_size() {
    tabs_in_a_dialog(true);
}

fn tabs_in_a_dialog(keeps_size: bool) {
    let h = Harness::builder().with_size(vec2(500.0, 400.0)).build_ui_state(
        move |ui, s: &mut (bool, Option<&'static str>)| {
            let mut open = s.0;
            let value = &mut s.1;
            Dialog::new("settings", &mut open).label("Settings").show(ui.ctx(), |ui, _| {
                if keeps_size {
                    ui.set_min_size(vec2(300.0, 150.0));
                }
                let out = Tabs::new("Pages", value).show(ui, |list, ui| {
                    ui.horizontal(|ui| {
                        for k in ["A", "B"] {
                            list.tab(ui, k, k, false, |ui, _| ui.label(k));
                        }
                    });
                });
                out.panel(ui, |ui, k| ui.label(format!("Text of {k}")));
            });
            s.0 = open;
        },
        (true, Some("B")),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("B"), "it opens on the selected tab");
    u.key(Key::ArrowLeft);
    assert_eq!(u.state().1, Some("A"));
    u.tab();
    assert_eq!(u.focused_role(), Some(Role::TabPanel));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("A"), "round inside the dialog");
    u.key(Key::Escape);
    assert!(!u.state().0);
}

#[test]
fn ariakit_a_row_that_scrolls_brings_the_focused_tab_into_view() {
    let h = Harness::builder().with_size(vec2(240.0, 200.0)).build_ui_state(
        |ui, s: &mut (Option<usize>, Rect)| {
            Tabs::new("Notes", &mut s.0).show(ui, |list, ui| {
                let out = ScrollArea::horizontal("Row").show(
                    ui,
                    |_, _| {},
                    |ui| {
                        ui.horizontal(|ui| {
                            for i in 0..12 {
                                list.tab(ui, i, format!("Note {i}"), false, |ui, _| ui.label(format!("Note {i}")));
                            }
                        });
                    },
                );
                s.1 = out.response.rect;
            });
        },
        (Some(0), Rect::NOTHING),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u.tab_to("Note 0");
    for (key, name) in [(Key::End, "Note 11"), (Key::ArrowLeft, "Note 10"), (Key::Home, "Note 0")] {
        u.key(key);
        u.frames(40);
        assert_eq!(u.focused().as_deref(), Some(name));
        let (tab, view) = (u.find(name).rect(), u.state().1);
        assert!(view.expand(1.0).contains_rect(tab), "{name}: {tab:?} in {view:?}");
    }
}

#[test]
fn a_storm_of_closing_and_opening_never_loses_the_focus() {
    let names = ["A", "B", "C", "D", "E", "F", "G", "H"];
    for seed in 0..12u64 {
        let mut state = seed as u32 + 7;
        let mut below = |n: usize| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (state >> 16) as usize % n
        };
        let mut u = user(&names[..4], S { value: Some("A"), manual: seed % 3 == 0, ..S::default() });
        u.tab_to("A");
        for step in 0..60 {
            match below(6) {
                0 | 1 => u.key(Key::ArrowRight),
                2 => u.key(Key::ArrowLeft),
                3 if u.state().tabs.len() > 1 => u.key(Key::Delete),
                4 => {
                    let n = names[below(8)];
                    if u.state().tabs.iter().all(|t| t.0 != n) {
                        let at = below(u.state().tabs.len() + 1);
                        u.state_mut().tabs.insert(at, (n, false));
                        u.settle();
                    }
                }
                _ => {
                    // The app closes any of them.
                    if u.state().tabs.len() > 1 {
                        let at = below(u.state().tabs.len());
                        u.state_mut().tabs.remove(at);
                        u.settle();
                    }
                }
            }
            let (focus, value) = both(&u);
            let focus = focus.unwrap_or_else(|| panic!("seed {seed} step {step}: the focus is gone"));
            assert!(u.state().tabs.iter().any(|t| t.0 == focus), "seed {seed} step {step}: {focus}");
            assert!(u.state().tabs.iter().any(|t| Some(t.0) == value), "seed {seed} step {step}: {value:?}");
            if !u.state().manual && step == 59 {
                u.key(Key::Home);
                assert_eq!(u.focused().as_deref(), u.state().value);
            }
        }
    }
}
