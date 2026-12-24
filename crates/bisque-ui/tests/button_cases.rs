//! Button and ToggleGroup: what the reference tests check that `press.rs`, `battle_press.rs` and
//! `toggle_link.rs` don't: Base UI (`focusableWhenDisabled`, `ToggleGroup`), Ariakit
//! (`accessibleWhenDisabled`), React Aria (`isPending`, `ToggleButtonGroup`), Radix `ToggleGroup`.

use bisque_test::User;
use bisque_ui::core::locale::Direction;
use bisque_ui::{Button, Dialog, Item, Locale, Orientation, ToggleButton, ToggleGroup, Toolbar, Tooltip};
use egui::accesskit::{Action, Role, Toggled};
use egui::{vec2, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    disabled: bool,
    unavailable: bool,
    busy: bool,
    text: &'static str,
    /// Pressing it makes it busy.
    works: bool,
    presses: usize,
    look: (bool, bool, bool, bool),
    // The group.
    names: Vec<&'static str>,
    off: Vec<&'static str>,
    one: Option<&'static str>,
    many: Vec<&'static str>,
    keep: bool,
    group_off: bool,
    several: bool,
    no_wrap: bool,
    vertical: bool,
    rtl: bool,
    changes: Vec<&'static str>,
    banner: bool,
    open: bool,
}

type U = User<'static, S>;

fn start(scene: impl FnMut(&mut egui::Ui, &mut S) + 'static, f: impl FnOnce(&mut S)) -> U {
    let mut s = S { names: vec!["Left", "Center", "Right"], ..S::default() };
    f(&mut s);
    let h = Harness::builder().with_size(vec2(400.0, 300.0)).with_step_dt(0.1).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn plain(ui: &mut egui::Ui, name: &str) {
    Button::new(name).show(ui, |ui, _| ui.label(name));
}

fn buttons(ui: &mut egui::Ui, s: &mut S) {
    ui.add_space(60.0);
    plain(ui, "Before");
    let out = Button::new("Save").disabled(s.disabled).unavailable(s.unavailable).busy(s.busy).description(s.text).show(ui, |ui, st| {
        s.look = (st.disabled, st.busy, st.hovered, st.pressed);
        ui.label("Save");
    });
    s.presses += out.presses;
    if out.pressed.is_some() && s.works {
        s.busy = true;
    }
    Tooltip::new("Nothing to save").show(ui.ctx(), &out.response, |ui, _| {
        ui.label("Nothing to save");
    });
    plain(ui, "After");
}

fn node_is(u: &U, name: &str) -> (bool, bool, Option<String>) {
    let n = u.get_by_role_and_label(Role::Button, name).accesskit_node();
    (n.is_disabled(), n.data().is_busy(), n.data().description().map(str::to_owned))
}

fn tip(u: &U) -> bool {
    u.query_by_role(Role::Tooltip).is_some()
}

// --- A button that can't be used, but takes the focus ------------------------------------------

#[test]
fn base_ui_an_unavailable_one_takes_the_focus_and_does_nothing() {
    let mut u = start(buttons, |s| (s.unavailable, s.text) = (true, "Nothing has changed."));
    assert_eq!(node_is(&u, "Save"), (true, false, Some("Nothing has changed.".into())));
    u.tab();
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Save"));
    u.key(Key::Enter);
    u.key(Key::Space);
    u.at("Save", Action::Click);
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Before"));
    u.click("Save");
    assert_eq!(u.focused().as_deref(), Some("Save"), "a press focuses it");
    let p = u.rect("Save").center();
    u.press_at(p, egui::PointerButton::Primary);
    assert_eq!(u.state().look, (true, false, true, false), "disabled and hovered, never pressed");
    u.release_at(p, egui::PointerButton::Primary);
    u.tap("Save");
    assert_eq!(u.state().presses, 0);
    u.at("Before", Action::Focus);
    u.at("Save", Action::Focus);
    assert_eq!(u.focused().as_deref(), Some("Save"), "a screen reader gets there too");
}

#[test]
fn ariakit_its_tooltip_says_why() {
    let mut u = start(buttons, |s| s.unavailable = true);
    u.tab_to("Save");
    u.frames(10);
    assert!(tip(&u), "with the keyboard");
    u.tab();
    u.frames(10);
    assert!(!tip(&u));
    u.hover("Save");
    u.frames(15);
    assert!(tip(&u), "with the pointer");
}

#[test]
fn ariakit_one_disabled_while_its_tooltip_is_awaited_shows_none() {
    let mut u = start(buttons, |s| s.unavailable = true);
    u.hover("Save");
    u.frames(1);
    assert!(!tip(&u), "not yet");
    u.state_mut().disabled = true;
    u.frames(20);
    assert!(!tip(&u));
    u.state_mut().disabled = false;
    let away = u.rect("After").center();
    u.hover_at(away);
    u.hover("Save");
    u.frames(15);
    assert!(tip(&u));
}

#[test]
fn base_ui_a_disabled_one_wins_over_unavailable() {
    let mut u = start(buttons, |s| (s.disabled, s.unavailable) = (true, true));
    u.tab();
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.click("Save");
    assert_ne!(u.focused().as_deref(), Some("Save"));
}

#[test]
fn react_aria_a_busy_one_keeps_the_focus_says_so_once_and_can_not_be_pressed_again() {
    let mut u = start(buttons, |s| s.works = true);
    u.tab_to("Save");
    u.spoken();
    u.key(Key::Enter);
    u.key(Key::Enter);
    u.key(Key::Space);
    u.click("Save");
    assert_eq!((u.state().presses, u.state().busy), (1, true));
    assert_eq!(u.focused().as_deref(), Some("Save"));
    assert_eq!(node_is(&u, "Save"), (true, true, None));
    assert_eq!((u.state().look.0, u.state().look.1), (true, true));
    u.frames(40);
    let said = u.spoken();
    assert_eq!(said.iter().filter(|t| t.contains("Save, busy")).count(), 1, "{said:?}");
    (u.state_mut().busy, u.state_mut().works) = (false, false);
    u.settle();
    assert_eq!(node_is(&u, "Save"), (false, false, None));
    u.key(Key::Enter);
    assert_eq!((u.state().presses, u.focused().as_deref()), (2, Some("Save")));
}

#[test]
fn react_aria_one_that_gets_busy_while_nobody_is_on_it_says_nothing() {
    let mut u = start(buttons, |_| {});
    u.tab_to("After");
    u.state_mut().busy = true;
    u.frames(3);
    assert!(!u.query_all_by_role(Role::Status).any(|n| n.accesskit_node().label().is_some_and(|t| t.contains("busy"))));
}

#[test]
fn base_ui_one_that_becomes_unavailable_while_pressed_is_not_pressed() {
    let mut u = start(buttons, |_| {});
    let p = u.rect("Save").center();
    u.press_at(p, egui::PointerButton::Primary);
    assert!(u.state().look.3);
    u.state_mut().unavailable = true;
    u.frames(1);
    assert!(!u.state().look.3);
    u.release_at(p, egui::PointerButton::Primary);
    assert_eq!((u.state().presses, u.focused().as_deref()), (0, Some("Save")));
}

#[test]
fn base_ui_an_unavailable_one_is_still_a_stop_for_a_toolbars_arrows() {
    let mut u = start(
        |ui, s| {
            Toolbar::new("Tools").show(ui, |ui| {
                plain(ui, "Cut");
                s.presses += Button::new("Paste").unavailable(true).show(ui, |ui, _| ui.label("Paste")).presses;
                Button::new("Print").disabled(true).show(ui, |ui, _| ui.label("Print"));
            });
        },
        |_| {},
    );
    u.tab();
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Paste"));
    u.key(Key::Enter);
    u.key(Key::ArrowRight);
    assert_eq!((u.focused().as_deref(), u.state().presses), (Some("Cut"), 0));
}

#[test]
fn react_aria_a_toggle_button_can_be_described() {
    let u = start(
        |ui, s| {
            ToggleButton::new(&mut s.open, "Pin").description("Keeps it on top.").show(ui, |ui, _| ui.label("Pin"));
        },
        |_| {},
    );
    assert_eq!(node_is(&u, "Pin").2.as_deref(), Some("Keeps it on top."));
}

// --- ToggleGroup -------------------------------------------------------------------------------

fn the_group(ui: &mut egui::Ui, s: &mut S) {
    let items: Vec<_> = s.names.iter().map(|n| Item::new(*n, *n).disabled(s.off.contains(n))).collect();
    let group = if s.several { ToggleGroup::several("Align", &items, &mut s.many) } else { ToggleGroup::one("Align", &items, &mut s.one) };
    let group = group.keep_one(s.keep).disabled(s.group_off).wrap(!s.no_wrap).description(s.text);
    let group = group.orientation(if s.vertical { Orientation::Vertical } else { Orientation::Horizontal });
    let out = group.show(ui, |ui, it, _| {
        ui.label(it.label.as_str());
    });
    assert_eq!(out.toggles.len(), items.len());
    s.changes.extend(out.changed.map(|(k, _)| k));
}

fn groups(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    if s.banner {
        plain(ui, "Banner");
    }
    plain(ui, "Before");
    the_group(ui, s);
    plain(ui, "After");
}

fn on(u: &U) -> Vec<String> {
    u.query_all_by_role(Role::Button).map(|n| n.accesskit_node()).filter(|n| n.toggled() == Some(Toggled::True)).filter_map(|n| n.label()).collect()
}

#[test]
fn base_ui_the_group_is_named_and_its_buttons_are_toggles() {
    let mut u = start(groups, |s| (s.one, s.text) = (Some("Center"), "Of the paragraph."));
    let g = u.get_by_role_and_label(Role::Group, "Align").accesskit_node();
    assert_eq!(g.data().description(), Some("Of the paragraph."));
    let states: Vec<_> = g.children().filter(|c| c.role() == Role::Button).map(|c| c.toggled()).collect();
    assert_eq!(states, [Some(Toggled::False), Some(Toggled::True), Some(Toggled::False)]);
    u.state_mut().group_off = true;
    u.settle();
    assert!(u.get_by_role_and_label(Role::Group, "Align").accesskit_node().is_disabled());
    assert!(node_is(&u, "Left").0);
    u.click("Left");
    u.tab();
    u.tab();
    assert_eq!((u.state().one, u.focused().as_deref()), (Some("Center"), Some("After")));
}

#[test]
fn radix_one_at_a_time_the_other_goes_off_and_the_same_again_turns_it_off() {
    let mut u = start(groups, |_| {});
    u.click("Left");
    assert_eq!((u.state().one, on(&u)), (Some("Left"), vec!["Left".to_owned()]));
    u.click("Right");
    assert_eq!((u.state().one, on(&u)), (Some("Right"), vec!["Right".to_owned()]));
    u.key(Key::Space);
    assert_eq!((u.state().one, on(&u).len()), (None, 0));
    u.at("Center", Action::Click);
    assert_eq!(u.state().one, Some("Center"));
    assert_eq!(u.state().changes, ["Left", "Right", "Right", "Center"]);
}

#[test]
fn radix_several_can_be_on() {
    let mut u = start(groups, |s| s.several = true);
    for n in ["Right", "Left", "Right", "Right"] {
        u.click(n);
    }
    assert_eq!(u.state().many, ["Left", "Right"], "in the order they were pressed");
    assert_eq!(on(&u), ["Left", "Right"]);
}

#[test]
fn react_aria_the_last_one_can_be_made_to_stay_on() {
    let mut u = start(groups, |s| (s.keep, s.one, s.many) = (true, Some("Left"), vec!["Left", "Right"]));
    u.click("Left");
    assert_eq!((u.state().one, on(&u), u.state().changes.len()), (Some("Left"), vec!["Left".to_owned()], 0));
    u.click("Right");
    assert_eq!(u.state().one, Some("Right"));
    u.state_mut().several = true;
    u.settle();
    u.click("Left");
    u.click("Right");
    assert_eq!((u.state().many.as_slice(), on(&u)), (["Right"].as_slice(), vec!["Right".to_owned()]));
}

#[test]
fn base_ui_arrows_home_and_end_move_and_press_nothing() {
    for (vertical, rtl) in [(false, false), (false, true), (true, false)] {
        let mut u = start(groups, |s| (s.vertical, s.rtl, s.off) = (vertical, rtl, vec!["Center"]));
        let (next, back, other) = match (vertical, rtl) {
            (true, _) => (Key::ArrowDown, Key::ArrowUp, Key::ArrowRight),
            (_, true) => (Key::ArrowLeft, Key::ArrowRight, Key::ArrowDown),
            _ => (Key::ArrowRight, Key::ArrowLeft, Key::ArrowDown),
        };
        u.tab_to("Left");
        for (key, want) in [(next, "Right"), (next, "Left"), (back, "Right"), (other, "Right"), (Key::Home, "Left"), (Key::End, "Right")] {
            u.key(key);
            assert_eq!(u.focused().as_deref(), Some(want), "{key:?} {vertical} {rtl}");
        }
        u.state_mut().no_wrap = true;
        u.key(next);
        assert_eq!(u.focused().as_deref(), Some("Right"));
        assert!(u.state().changes.is_empty());
    }
}

#[test]
fn radix_tab_enters_on_the_pressed_one_and_leaves_with_one_press() {
    let mut u = start(groups, |s| s.one = Some("Right"));
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Right"));
    u.key(Key::Home);
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Right"), "the pressed one, not the last");
    // With several it is the last one focused.
    (u.state_mut().several, u.state_mut().many) = (true, vec!["Center", "Right"]);
    u.key(Key::Home);
    u.tab();
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Left"));
}

#[test]
fn radix_with_several_tab_enters_first_on_a_pressed_one() {
    let mut u = start(groups, |s| (s.several, s.many) = (true, vec!["Right", "Center"]));
    u.tab();
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Center"));
}

#[test]
fn radix_in_a_toolbar_they_are_the_toolbars() {
    let mut u = start(
        |ui, s| {
            Toolbar::new("Tools").show(ui, |ui| {
                plain(ui, "Cut");
                the_group(ui, s);
                plain(ui, "Print");
            });
        },
        |_| {},
    );
    u.tab();
    let mut seen = vec![];
    for _ in 0..5 {
        seen.extend(u.focused());
        u.key(Key::ArrowRight);
    }
    assert_eq!(seen, ["Cut", "Left", "Center", "Right", "Print"]);
    u.click("Center");
    assert_eq!(u.state().one, Some("Center"));
}

#[test]
fn base_ui_one_that_goes_leaves_the_focus_to_the_next() {
    let mut u = start(groups, |_| {});
    u.tab_to("Left");
    u.key(Key::ArrowRight);
    u.state_mut().banner = true;
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Center"), "something above changes nothing");
    u.state_mut().names = vec!["Left", "Right"];
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Right"));
    u.state_mut().names = vec!["Left"];
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Left"));
}

#[test]
fn react_aria_a_dialog_opens_on_the_pressed_one() {
    opens_on_the_pressed_one(false);
}

/// One whose size changes as it opens is laid out again, which would hide a wrong first choice.
#[test]
fn a_dialog_that_keeps_its_size_opens_on_the_pressed_one() {
    opens_on_the_pressed_one(true);
}

fn opens_on_the_pressed_one(keeps_size: bool) {
    let mut u = start(
        move |ui, s| {
            if Button::new("Open").show(ui, |ui, _| ui.label("Open")).pressed.is_some() {
                s.open = true;
            }
            let mut open = s.open;
            Dialog::new("d", &mut open).label("Layout").show(ui.ctx(), |ui, _| {
                if keeps_size {
                    ui.set_min_size(vec2(300.0, 150.0));
                }
                the_group(ui, s);
            });
            s.open = open;
        },
        |s| s.one = Some("Right"),
    );
    u.click("Open");
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Right"));
}

#[test]
fn a_storm_keeps_one_on_at_a_time_and_the_focus_inside() {
    let mut u = start(groups, |s| s.keep = true);
    let names = ["Left", "Center", "Right"];
    let mut seed = 9_u32;
    let mut below = |n: u32| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        ((seed >> 16) % n) as usize
    };
    u.click("Left");
    for step in 0..500 {
        match below(6) {
            0 => u.click(names[below(3)]),
            1 => u.key(Key::Space),
            2 => u.key(Key::ArrowRight),
            3 => u.key(Key::ArrowLeft),
            4 => u.at(names[below(3)], Action::Click),
            _ => {
                let n = names[below(3)];
                let off = &mut u.state_mut().off;
                if off.contains(&n) {
                    off.retain(|x| *x != n);
                } else if off.len() < 2 {
                    off.push(n);
                }
                u.settle();
                let f = u.focused();
                if f.is_none() {
                    // The focused one was disabled.
                    let next = names.into_iter().find(|n| !u.state().off.contains(n)).unwrap();
                    u.click(next);
                }
            }
        }
        assert_eq!(on(&u), [u.state().one.expect("one stays on")], "step {step}");
        let f = u.focused().unwrap_or_default();
        assert!(names.contains(&f.as_str()), "step {step}: {f:?}");
    }
}
