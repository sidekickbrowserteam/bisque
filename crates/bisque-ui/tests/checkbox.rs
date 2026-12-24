//! Checkbox, its group and "select all": APG checkbox (two and three states), React Aria and
//! Spectrum (`Checkbox`, `CheckboxGroup`), Radix, Base UI (`useCheckboxGroupParent`), Ariakit.

use bisque_test::User;
use bisque_ui::core::toggle::Checked;
use bisque_ui::{Button, CheckAll, Checkbox, CheckboxGroup, Item, Menubar, PointerType, RadioGroup, Switch, Toolbar};
use egui::accesskit::{Action, Invalid, Role, Toggled};
use egui::{vec2, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

type U = User<'static, S>;

const NAMES: [&str; 3] = ["Cheese", "Olives", "Basil"];

#[derive(Default)]
struct S {
    on: [bool; 3],
    lettuce: bool,
    mixed: bool,
    disabled: bool,
    read_only: bool,
    required: bool,
    invalid: bool,
    locked: [bool; 3],
    text: &'static str,
    toggled: Vec<(&'static str, PointerType)>,
    shown: Vec<Checked>,
    /// Something above.
    banner: bool,
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.banner {
        Button::new("Read").show(ui, |ui, _| ui.label("Read"));
    }
    s.shown.clear();
    let out =
        CheckboxGroup::new("Toppings").disabled(s.disabled).read_only(s.read_only).required(s.required).invalid(s.invalid).description(s.text).show(ui, |ui| {
            let all = CheckAll::new(&mut s.on, "All").locked(&s.locked).show(ui, |ui, st| {
                s.shown.push(st.checked);
                ui.label("All")
            });
            if let Some(how) = all.toggled {
                s.toggled.push(("All", how));
            }
            for (i, name) in NAMES.into_iter().enumerate() {
                let out = Checkbox::new(&mut s.on[i], name).disabled(s.locked[i]).show(ui, |ui, st| {
                    assert_eq!((st.read_only, st.invalid), (s.read_only, s.invalid));
                    ui.label(name)
                });
                if let Some(how) = out.toggled {
                    s.toggled.push((name, how));
                }
            }
        });
    assert!(out.response.rect.is_positive());
    let lettuce = Checkbox::new(&mut s.lettuce, "Lettuce").mixed(s.mixed).required(s.required).description(s.text).show(ui, |ui, _| ui.label("Lettuce"));
    if let Some(how) = lettuce.toggled {
        s.toggled.push(("Lettuce", how));
    }
}

fn user(f: impl FnOnce(&mut S)) -> U {
    let mut s = S::default();
    f(&mut s);
    let h = Harness::builder().with_size(vec2(300.0, 300.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn state(u: &U, name: &str) -> Toggled {
    u.get_by_role_and_label(Role::CheckBox, name).accesskit_node().data().toggled().expect("toggled")
}

#[test]
fn apg_semantics_of_the_group_and_its_checkboxes() {
    let u = user(|s| s.on[0] = true);
    let group = u.get_by_role_and_label(Role::Group, "Toppings").accesskit_node();
    assert_eq!(group.data().description(), None);
    let all = u.get_by_role_and_label(Role::CheckBox, "All").accesskit_node();
    assert_eq!(all.data().toggled(), Some(Toggled::Mixed));
    let ids: Vec<_> = NAMES.iter().map(|n| u.get_by_role_and_label(Role::CheckBox, n).accesskit_node().locate().0).collect();
    assert_eq!(all.data().controls(), ids, "it says which ones it stands for");
    assert_eq!((state(&u, "Cheese"), state(&u, "Olives")), (Toggled::True, Toggled::False));
    for node in u.query_all_by_role(Role::CheckBox) {
        let node = node.accesskit_node();
        let d = node.data();
        assert_eq!((d.is_read_only(), d.is_required(), d.invalid(), d.description()), (false, false, None, None));
    }
}

#[test]
fn apg_tab_goes_from_one_to_the_next_and_space_toggles_enter_does_not() {
    let mut u = user(|_| {});
    for name in ["All", "Cheese", "Olives", "Basil", "Lettuce"] {
        u.tab();
        assert_eq!(u.focused().as_deref(), Some(name));
    }
    u.key(Key::Enter);
    assert!(!u.state().lettuce);
    u.key(Key::Space);
    assert!(u.state().lettuce);
    u.key(Key::Space);
    assert!(!u.state().lettuce);
    u.chord(Modifiers::CTRL, Key::Space);
    assert_eq!(u.state().toggled, [("Lettuce", PointerType::Keyboard); 2]);
}

#[test]
fn radix_mouse_finger_and_screen_reader_toggle_it() {
    let mut u = user(|_| {});
    u.click("Lettuce");
    let p = u.rect("Lettuce").center();
    u.tap_at(p);
    u.at("Lettuce", Action::Click);
    assert!(u.state().lettuce);
    assert_eq!(u.state().toggled.iter().map(|t| t.1).collect::<Vec<_>>(), [PointerType::Mouse, PointerType::Touch, PointerType::Virtual]);
}

#[test]
fn base_ui_a_mixed_one_stays_mixed_until_the_app_says_otherwise() {
    let mut u = user(|s| s.mixed = true);
    assert_eq!(state(&u, "Lettuce"), Toggled::Mixed);
    u.click("Lettuce");
    assert!(u.state().lettuce, "mixed becomes checked");
    assert_eq!(state(&u, "Lettuce"), Toggled::Mixed);
    u.state_mut().mixed = false;
    u.settle();
    assert_eq!(state(&u, "Lettuce"), Toggled::True);
}

#[test]
fn react_aria_a_disabled_group_is_out_of_reach_the_rest_is_not() {
    let mut u = user(|s| s.disabled = true);
    assert!(u.get_by_role_and_label(Role::Group, "Toppings").accesskit_node().is_disabled());
    for name in ["All", "Cheese"] {
        u.click(name);
        u.at(name, Action::Click);
        assert!(u.get_by_role_and_label(Role::CheckBox, name).accesskit_node().is_disabled());
    }
    assert!(u.state().toggled.is_empty());
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Lettuce"));
}

#[test]
fn react_aria_read_only_ones_take_the_focus_and_never_change() {
    let mut u = user(|s| (s.read_only, s.on) = (true, [true, false, false]));
    for name in ["All", "Cheese", "Olives"] {
        assert!(u.get_by_role_and_label(Role::CheckBox, name).accesskit_node().data().is_read_only());
        u.click(name);
        assert_eq!(u.focused().as_deref(), Some(name));
        u.key(Key::Space);
        u.at(name, Action::Click);
    }
    assert_eq!((u.state().on, u.state().toggled.len()), ([true, false, false], 0));
    assert_eq!(state(&u, "All"), Toggled::Mixed);
}

#[test]
fn react_aria_required_invalid_and_help_are_said() {
    let u = user(|s| (s.required, s.invalid, s.text) = (true, true, "Choose at least one."));
    let group = u.get_by_role_and_label(Role::Group, "Toppings").accesskit_node();
    assert_eq!(group.data().description(), Some("required, Choose at least one."));
    assert_eq!(u.get_by_role_and_label(Role::CheckBox, "Olives").accesskit_node().data().invalid(), Some(Invalid::True));
    let lettuce = u.get_by_role_and_label(Role::CheckBox, "Lettuce").accesskit_node();
    assert_eq!((lettuce.data().is_required(), lettuce.data().description(), lettuce.data().invalid()), (true, Some("Choose at least one."), None));
}

#[test]
fn base_ui_all_goes_round_all_none_and_the_mix_before() {
    let mut u = user(|_| {});
    u.click("Olives");
    let mut seen = vec![];
    for _ in 0..4 {
        u.click("All");
        seen.push((u.state().on, u.state().shown[0]));
    }
    let mix = ([false, true, false], Checked::Mixed);
    assert_eq!(seen, [([true; 3], Checked::True), ([false; 3], Checked::False), mix, ([true; 3], Checked::True)]);
    // A child changed: that is the mix from now on.
    u.click("Cheese");
    for _ in 0..3 {
        u.click("All");
    }
    assert_eq!(u.state().on, [false, true, true]);
    // Checked and unchecked by hand after "none": nothing to come back to.
    u.state_mut().on = [false; 3];
    u.settle();
    u.click("Basil");
    u.click("Basil");
    u.click("All");
    assert_eq!(u.state().on, [true; 3]);
}

#[test]
fn base_ui_all_leaves_disabled_ones_as_they_are() {
    let mut u = user(|s| (s.locked, s.on) = ([true, false, false], [true, false, false]));
    u.click("All");
    assert_eq!(u.state().on, [true; 3]);
    u.click("All");
    assert_eq!((u.state().on, state(&u, "All")), ([true, false, false], Toggled::Mixed));
    u.click("All");
    assert_eq!(u.state().on, [true; 3]);
    u.state_mut().locked = [true; 3];
    u.settle();
    let n = u.state().toggled.len();
    u.click("All");
    assert_eq!((u.state().on, u.state().toggled.len()), ([true; 3], n), "nothing it could change");
}

#[test]
fn a_storm_of_clicks_keeps_all_and_its_parts_in_agreement() {
    let mut u = user(|_| {});
    let mut seed = 5_u32;
    let mut below = |n: u32| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (seed >> 16) % n
    };
    for step in 0..400 {
        match below(6) {
            0 | 1 => u.click("All"),
            2..=4 => u.click(NAMES[below(3) as usize]),
            _ => {
                let i = below(3) as usize;
                u.state_mut().locked[i] ^= true;
                u.settle();
            }
        }
        let on = u.state().on.iter().filter(|v| **v).count();
        let want = [Toggled::False, Toggled::Mixed, Toggled::Mixed, Toggled::True][on];
        assert_eq!(state(&u, "All"), want, "step {step}");
        for (i, n) in NAMES.iter().enumerate() {
            assert_eq!(state(&u, n) == Toggled::True, u.state().on[i], "step {step}");
        }
    }
}

#[test]
fn what_appears_above_takes_no_focus_from_a_group() {
    let mut u = user(|_| {});
    u.tab_to("Olives");
    u.state_mut().banner = true;
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Olives"));
}

/// The same for the other things that are one control of several parts.
#[test]
fn what_appears_above_takes_no_focus_from_radios_toolbars_and_menu_bars() {
    let h = Harness::builder().with_size(vec2(400.0, 300.0)).build_ui_state(
        |ui, s: &mut (bool, Option<u8>)| {
            if s.0 {
                Button::new("Read").show(ui, |ui, _| ui.label("Read"));
            }
            let items = [Item::new(0, "Red"), Item::new(1, "Blue")];
            RadioGroup::new("Colour", &items, &mut s.1).show(ui, |ui, it, _| {
                ui.label(it.label.as_str());
            });
            Toolbar::new("Tools").show(ui, |ui| {
                Button::new("Cut").show(ui, |ui, _| ui.label("Cut"));
            });
            Menubar::new("Menus").show(ui, |ui, bar| {
                bar.menu(
                    ui,
                    "File",
                    false,
                    |ui, _| {
                        ui.label("File");
                    },
                    |ui, m| {
                        m.item(ui, "New", false, |ui, _| ui.label("New"));
                    },
                );
            });
        },
        (false, Some(1)),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    for name in ["Blue", "Cut", "File"] {
        u.tab_to(name);
        for banner in [true, false] {
            u.state_mut().0 = banner;
            u.settle();
            assert_eq!(u.focused().as_deref(), Some(name), "banner {banner}");
        }
    }
}

#[test]
fn react_aria_a_switch_says_that_it_is_required_and_what_it_is_for() {
    let h = Harness::builder().build_ui_state(
        |ui, on: &mut bool| {
            Switch::new(on, "Wi-Fi").required(true).description("Uses the battery.").show(ui, |ui, _| ui.label("Wi-Fi"));
        },
        false,
    );
    let node = h.get_by_role_and_label(Role::Switch, "Wi-Fi").accesskit_node();
    assert_eq!((node.data().is_required(), node.data().description()), (true, Some("Uses the battery.")));
}
