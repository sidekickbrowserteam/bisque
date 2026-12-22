//! Menu button and menu (Phase 2, group 5, step 1): APG Menu Button and Menu, cases ported from
//! React Aria (useMenuTrigger, useMenu, useMenuItem tests), Radix (DropdownMenu) and Base UI
//! (Menu), plus battle tests.

use std::collections::HashMap;

use bisque_test::{assert_snapshot, User};
use bisque_ui::core::layer::DismissReason;
use bisque_ui::{Button, MenuButton, MenuItemState, PointerType};
use egui::accesskit::{Action, HasPopup, Role, Toggled};
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    wrap_off: bool,
    keep_open: bool,
    disabled_trigger: bool,
    word_wrap: bool,
    zoom: &'static str,
    chosen: Vec<(String, PointerType)>,
    dismissed: Vec<DismissReason>,
    looks: HashMap<String, MenuItemState>,
    page: Vec<&'static str>,
    open: bool,
}

fn btn(ui: &mut egui::Ui, label: &'static str, s: &mut S) {
    if Button::new(label).show(ui, |ui, _| egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(label))).pressed.is_some() {
        s.page.push(label);
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.zoom.is_empty() {
        s.zoom = "medium";
    }
    ui.horizontal(|ui| {
        btn(ui, "Before", s);
        let out = MenuButton::new("Edit").wrap(!s.wrap_off).keep_open(s.keep_open).disabled(s.disabled_trigger).show(
            ui,
            |ui, _| {
                egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label("Edit"));
            },
            |ui, m| {
                ui.set_width(160.0);
                let item = |ui: &mut egui::Ui, m: &mut bisque_ui::MenuParts, label: &'static str, disabled: bool, s: &mut S| {
                    let o = m.item(ui, label, disabled, |ui, st| {
                        s.looks.insert(label.into(), *st);
                        egui::Frame::new().inner_margin(4).show(ui, |ui| {
                            ui.set_width(150.0);
                            ui.label(label)
                        });
                    });
                    if let Some(how) = o.chosen {
                        s.chosen.push((label.into(), how));
                    }
                };
                item(ui, m, "Cut", false, s);
                item(ui, m, "Copy", false, s);
                item(ui, m, "Paste", true, s);
                m.separator(ui, |ui| {
                    ui.separator();
                });
                let looks = &mut s.looks;
                let o = m.checkbox(ui, &mut s.word_wrap, "Word wrap", false, |ui, st| {
                    looks.insert("Word wrap".into(), *st);
                    egui::Frame::new().inner_margin(4).show(ui, |ui| ui.label(format!("{} Word wrap", if st.checked == Some(true) { "x" } else { " " })));
                });
                if let Some(how) = o.chosen {
                    s.chosen.push(("Word wrap".into(), how));
                }
                m.group(ui, "Zoom", |ui, m| {
                    for (key, label) in [("small", "Small"), ("medium", "Medium"), ("large", "Large")] {
                        let looks = &mut s.looks;
                        let o = m.radio(ui, &mut s.zoom, key, label, false, |ui, st| {
                            looks.insert(label.into(), *st);
                            egui::Frame::new().inner_margin(4).show(ui, |ui| ui.label(label));
                        });
                        if let Some(how) = o.chosen {
                            s.chosen.push((label.into(), how));
                        }
                    }
                });
                item(ui, m, "Delete", false, s);
            },
        );
        s.open = out.open;
        if let Some(r) = out.dismissed {
            s.dismissed.push(r);
        }
        MenuButton::new("View").show(
            ui,
            |ui, _| {
                egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label("View"));
            },
            |ui, m| {
                for label in ["Zoom in", "Zoom out"] {
                    if m.item(ui, label, false, |ui, _| ui.label(label)).chosen.is_some() {
                        s.chosen.push((label.into(), PointerType::Mouse));
                    }
                }
            },
        );
        btn(ui, "After", s);
    });
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(700.0, 420.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

const OUTSIDE: Pos2 = Pos2::new(690.0, 410.0);
const ITEMS: [&str; 8] = ["Cut", "Copy", "Paste", "Word wrap", "Small", "Medium", "Large", "Delete"];

fn menu_open(u: &User<'_, S>) -> bool {
    u.query_by_role(Role::Menu).is_some()
}

fn open_with(u: &mut User<'_, S>, key: Key) {
    u.tab_to("Edit");
    u.key(key);
    u.settle();
}

fn chosen(u: &User<'_, S>) -> Vec<String> {
    u.state().chosen.iter().map(|(l, _)| l.clone()).collect()
}

#[test]
fn the_trigger_says_it_opens_a_menu_and_controls_it_only_while_open() {
    // APG Menu Button: aria-haspopup, aria-expanded, aria-controls; RX useMenuTrigger.
    let mut u = user(S::default());
    let t = u.find("Edit").accesskit_node();
    assert_eq!(t.role(), Role::Button);
    assert_eq!(t.data().has_popup(), Some(HasPopup::Menu));
    assert_eq!(t.data().is_expanded(), Some(false));
    assert!(t.data().controls().is_empty());
    open_with(&mut u, Key::Enter);
    let menu = u.get_by_role(Role::Menu);
    assert_eq!(menu.accesskit_node().label().as_deref(), Some("Edit"), "named by its trigger");
    let menu_id = menu.accesskit_node().locate().0;
    let t = u.find("Edit").accesskit_node();
    assert_eq!(t.data().is_expanded(), Some(true));
    assert_eq!(t.data().controls(), &[menu_id]);
}

#[test]
fn enter_space_and_down_open_on_the_first_item_and_up_on_the_last() {
    // APG Menu Button keys; RX "opens on the first item with Enter/Space/ArrowDown, last with ArrowUp".
    for (key, first) in [(Key::Enter, "Cut"), (Key::Space, "Cut"), (Key::ArrowDown, "Cut"), (Key::ArrowUp, "Delete")] {
        let mut u = user(S::default());
        open_with(&mut u, key);
        assert!(menu_open(&u), "{key:?}");
        assert_eq!(u.focused().as_deref(), Some(first), "{key:?}");
    }
}

#[test]
fn a_mouse_press_opens_with_no_item_focused_and_arrows_then_enter_the_menu() {
    // RX: a mouse press opens with focusStrategy null; Radix: the content is focused, no item
    // highlighted. Then Down/Up go to the first/last item.
    let mut u = user(S::default());
    let at = u.rect("Edit").center();
    u.press_at(at, PointerButton::Primary);
    assert!(menu_open(&u), "opens on press, not release");
    u.release_at(at, PointerButton::Primary);
    assert!(menu_open(&u), "its own release doesn't close it");
    assert_eq!(u.focused().as_deref(), Some("Edit"), "focus stays on the trigger");
    assert!(u.state().looks.values().all(|l| !l.highlighted), "no item highlighted");
    u.key(Key::ArrowDown);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.key(Key::Escape);
    u.click("Edit");
    u.key(Key::ArrowUp);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Delete"));
}

#[test]
fn clicking_the_trigger_again_closes_it() {
    let mut u = user(S::default());
    u.click("Edit");
    assert!(menu_open(&u));
    u.click("Edit");
    u.settle();
    assert!(!menu_open(&u));
    assert_eq!(u.focused().as_deref(), Some("Edit"));
    assert!(u.state().chosen.is_empty());
}

#[test]
fn arrows_move_skip_disabled_items_and_wrap_and_home_end_go_to_the_ends() {
    // APG Menu: Down/Up, Home/End; disabled items skipped (RX, Radix); wraps (APG examples).
    let mut u = user(S::default());
    open_with(&mut u, Key::Enter);
    let mut seen = vec![u.focused().unwrap()];
    for _ in 0..7 {
        u.key(Key::ArrowDown);
        seen.push(u.focused().unwrap());
    }
    assert_eq!(seen, ["Cut", "Copy", "Word wrap", "Small", "Medium", "Large", "Delete", "Cut"], "Paste skipped, wraps");
    u.key(Key::ArrowUp);
    assert_eq!(u.focused().as_deref(), Some("Delete"), "wraps up too");
    u.key(Key::Home);
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.key(Key::End);
    assert_eq!(u.focused().as_deref(), Some("Delete"));
    assert!(u.state().chosen.is_empty(), "moving chooses nothing");
}

#[test]
fn without_wrap_the_ends_stop() {
    let mut u = user(S { wrap_off: true, ..S::default() });
    open_with(&mut u, Key::Enter);
    u.key(Key::ArrowUp);
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.key(Key::End);
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Delete"));
}

#[test]
fn enter_chooses_an_item_closes_the_menu_and_focus_returns_to_the_trigger() {
    // APG Menu: Enter activates and closes; focus returns to the menu button.
    let mut u = user(S::default());
    open_with(&mut u, Key::Enter);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.settle();
    assert_eq!(u.state().chosen, vec![("Copy".to_string(), PointerType::Keyboard)]);
    assert!(!menu_open(&u));
    assert_eq!(u.focused().as_deref(), Some("Edit"));
    assert_eq!(u.find("Edit").accesskit_node().data().is_expanded(), Some(false));
}

#[test]
fn space_on_a_checkbox_or_radio_item_keeps_the_menu_open_and_enter_closes_it() {
    // APG Menu: Space on menuitemcheckbox / menuitemradio changes it without closing.
    let mut u = user(S::default());
    open_with(&mut u, Key::Enter);
    u.key(Key::End);
    u.key(Key::ArrowUp); // Large
    u.key(Key::ArrowUp); // Medium
    u.key(Key::ArrowUp); // Small
    u.key(Key::ArrowUp); // Word wrap
    assert_eq!(u.focused().as_deref(), Some("Word wrap"));
    u.key(Key::Space);
    u.settle();
    assert!(u.state().word_wrap);
    assert!(menu_open(&u), "Space keeps it open");
    assert_eq!(u.find("Word wrap").accesskit_node().data().toggled(), Some(Toggled::True));
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    u.settle();
    assert_eq!(u.state().zoom, "small");
    assert!(menu_open(&u));
    assert_eq!(u.find("Small").accesskit_node().data().toggled(), Some(Toggled::True));
    assert_eq!(u.find("Medium").accesskit_node().data().toggled(), Some(Toggled::False));
    u.key(Key::ArrowUp);
    u.key(Key::Enter);
    u.settle();
    assert!(!u.state().word_wrap, "Enter toggles back");
    assert!(!menu_open(&u), "and closes");
    assert_eq!(u.focused().as_deref(), Some("Edit"));
    // Space on an action closes.
    open_with(&mut u, Key::Enter);
    u.key(Key::Space);
    u.settle();
    assert!(!menu_open(&u));
    assert_eq!(chosen(&u), ["Word wrap", "Small", "Word wrap", "Cut"]);
}

#[test]
fn a_click_chooses_and_a_disabled_item_does_nothing() {
    let mut u = user(S::default());
    u.click("Edit");
    u.click("Paste");
    u.settle();
    assert!(menu_open(&u), "a disabled item keeps the menu open");
    assert!(u.state().chosen.is_empty());
    u.click("Word wrap");
    u.settle();
    assert!(u.state().word_wrap);
    assert!(!menu_open(&u), "a click on a checkbox item closes it (Radix)");
    assert_eq!(u.state().chosen, vec![("Word wrap".to_string(), PointerType::Mouse)]);
}

#[test]
fn press_on_the_trigger_drag_to_an_item_and_release_chooses_it() {
    // Radix / Base UI / native menus: one gesture.
    let mut u = user(S::default());
    let from = u.rect("Edit").center();
    u.press_at(from, PointerButton::Primary);
    let to = u.rect("Copy").center();
    for i in 1..=5 {
        u.harness().event(Event::PointerMoved(from + (to - from) * (i as f32 / 5.0)));
        u.settle();
    }
    assert_eq!(u.focused().as_deref(), Some("Copy"), "highlighted on the way");
    u.release_at(to, PointerButton::Primary);
    u.settle();
    assert_eq!(chosen(&u), ["Copy"]);
    assert!(!menu_open(&u));
}

#[test]
fn a_drag_released_on_a_disabled_item_or_off_the_menu_chooses_nothing() {
    let mut u = user(S::default());
    let from = u.rect("Edit").center();
    u.press_at(from, PointerButton::Primary);
    let paste = u.rect("Paste").center();
    u.harness().event(Event::PointerMoved(paste));
    u.settle();
    u.release_at(paste, PointerButton::Primary);
    assert!(menu_open(&u));
    assert!(u.state().chosen.is_empty());
    // A later plain release over an item (no press) chooses nothing either.
    let cut = u.rect("Cut").center();
    u.release_at(cut, PointerButton::Primary);
    assert!(u.state().chosen.is_empty(), "disarmed after the first release");
}

#[test]
fn the_pointer_moving_onto_an_item_makes_it_current_without_a_focus_ring() {
    // Radix onPointerMove focuses the item; RX useMenuItem onHoverStart.
    let mut u = user(S::default());
    u.click("Edit");
    u.hover("Copy");
    assert_eq!(u.focused().as_deref(), Some("Copy"));
    let look = u.state().looks["Copy"];
    assert!(look.highlighted);
    assert!(!look.focus_visible, "pointer focus shows no ring");
    u.hover("Paste");
    assert_eq!(u.focused().as_deref(), Some("Copy"), "a disabled item doesn't take it");
    u.hover("Delete");
    assert_eq!(u.focused().as_deref(), Some("Delete"));
    // Keys carry on from there, now with a ring.
    u.key(Key::ArrowUp);
    assert_eq!(u.focused().as_deref(), Some("Large"));
    assert!(u.state().looks["Large"].focus_visible);
}

#[test]
fn a_menu_opening_under_a_resting_pointer_highlights_nothing() {
    let mut u = user(S::default());
    u.hover_at(Pos2::new(40.0, 120.0)); // where the menu will be
    u.tab_to("Edit");
    u.key(Key::ArrowDown);
    u.settle();
    u.frames(3);
    assert_eq!(u.focused().as_deref(), Some("Cut"), "the pointer didn't move: the keyboard decides");
}

#[test]
fn escape_closes_and_returns_focus_to_the_trigger() {
    let mut u = user(S::default());
    open_with(&mut u, Key::Enter);
    u.key(Key::ArrowDown);
    u.key(Key::Escape);
    u.settle();
    assert!(!menu_open(&u));
    assert_eq!(u.focused().as_deref(), Some("Edit"));
    assert_eq!(u.state().dismissed, [DismissReason::Escape]);
    // A second Escape is left for others (nothing open).
    u.key(Key::Escape);
    assert_eq!(u.focused().as_deref(), Some("Edit"));
}

#[test]
fn tab_closes_the_menu_and_moves_on_as_if_it_followed_its_trigger() {
    // APG Menu: Tab closes the menu and moves focus to the next element.
    let mut u = user(S::default());
    open_with(&mut u, Key::Enter);
    u.key(Key::ArrowDown);
    u.tab();
    u.settle();
    assert!(!menu_open(&u));
    assert_eq!(u.focused().as_deref(), Some("View"));
    // Shift+Tab: closes, and goes back from the trigger.
    open_with(&mut u, Key::Enter);
    u.shift_tab();
    u.settle();
    assert!(!menu_open(&u));
    assert_eq!(u.focused().as_deref(), Some("Before"));
}

#[test]
fn tab_from_a_mouse_opened_menu_skips_its_items() {
    // Focus is on the trigger; the items aren't Tab stops.
    let mut u = user(S::default());
    u.click("Edit");
    u.tab();
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("View"));
    assert!(!menu_open(&u), "focus left: it closes");
}

#[test]
fn a_press_outside_closes_and_a_press_on_another_menu_button_switches() {
    let mut u = user(S::default());
    u.click("Edit");
    u.click_at(OUTSIDE);
    u.settle();
    assert!(!menu_open(&u));
    assert_eq!(u.state().dismissed, [DismissReason::OutsidePress]);
    u.click("Edit");
    u.click("View");
    u.settle();
    let menus: Vec<_> = u.query_all_by_role(Role::Menu).map(|n| n.accesskit_node().label()).collect();
    assert_eq!(menus, [Some("View".to_string())], "one menu, the new one");
    assert!(u.state().page.is_empty());
}

#[test]
fn typeahead_jumps_cycles_skips_disabled_and_space_is_part_of_a_search() {
    // APG Menu typeahead; RX useTypeSelect.
    let mut u = user(S::default());
    open_with(&mut u, Key::Enter);
    u.type_text("c");
    assert_eq!(u.focused().as_deref(), Some("Copy"), "from Cut, the next starting with c");
    u.type_text("c");
    assert_eq!(u.focused().as_deref(), Some("Cut"), "same letter cycles");
    u.type_text("p");
    assert_eq!(u.focused().as_deref(), Some("Cut"), "Paste is disabled: nothing moves");
    u.frames(80); // let the search time out
    u.type_text("de");
    assert_eq!(u.focused().as_deref(), Some("Delete"));
    u.frames(80);
    u.type_text("word");
    assert_eq!(u.focused().as_deref(), Some("Word wrap"));
    // Space while searching: a key press with its text, as a keyboard sends it.
    u.harness().event(Event::Key { key: Key::Space, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
    u.harness().event(Event::Text(" ".into()));
    u.harness().event(Event::Key { key: Key::Space, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE });
    u.settle();
    assert!(!u.state().word_wrap, "Space was part of the search");
    assert!(menu_open(&u));
    assert!(u.state().chosen.is_empty());
}

#[test]
fn typeahead_works_from_the_trigger_of_a_mouse_opened_menu() {
    let mut u = user(S::default());
    u.click("Edit");
    u.type_text("l");
    assert_eq!(u.focused().as_deref(), Some("Large"));
}

#[test]
fn a_screen_reader_click_opens_on_the_first_item_and_chooses_items() {
    // RX: a virtual click opens with focusStrategy "first".
    let mut u = user(S::default());
    u.at("Edit", Action::Click);
    u.settle();
    assert!(menu_open(&u));
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.at("Delete", Action::Click);
    u.settle();
    assert_eq!(u.state().chosen, vec![("Delete".to_string(), PointerType::Virtual)]);
    assert!(!menu_open(&u));
    assert_eq!(u.focused().as_deref(), Some("Edit"));
}

#[test]
fn items_have_roles_positions_states_and_groups() {
    let mut u = user(S::default());
    open_with(&mut u, Key::Enter);
    u.frames(2);
    for (i, name) in ITEMS.iter().enumerate() {
        let n = u.find(name).accesskit_node();
        let role = match *name {
            "Word wrap" => Role::MenuItemCheckBox,
            "Small" | "Medium" | "Large" => Role::MenuItemRadio,
            _ => Role::MenuItem,
        };
        assert_eq!(n.role(), role, "{name}");
        assert_eq!(n.data().position_in_set(), Some(i + 1), "{name}");
        assert_eq!(n.data().size_of_set(), Some(ITEMS.len()), "{name}");
    }
    assert!(u.find("Paste").accesskit_node().is_disabled());
    assert_eq!(u.find("Medium").accesskit_node().data().toggled(), Some(Toggled::True));
    assert_eq!(u.find("Word wrap").accesskit_node().data().toggled(), Some(Toggled::False));
    let group = u.get_by_role(Role::Group);
    assert_eq!(group.accesskit_node().label().as_deref(), Some("Zoom"));
    assert_eq!(group.accesskit_node().children().filter(|c| c.role() == Role::MenuItemRadio).count(), 3);
    assert_eq!(u.query_all_by_role(Role::Splitter).count(), 1, "the separator");
}

#[test]
fn a_disabled_trigger_never_opens() {
    let mut u = user(S { disabled_trigger: true, ..S::default() });
    u.click("Edit");
    assert!(!menu_open(&u));
    u.at("Edit", Action::Click);
    assert!(!menu_open(&u));
    assert!(u.find("Edit").accesskit_node().is_disabled());
}

#[test]
fn keep_open_menus_stay_open_after_choosing() {
    let mut u = user(S { keep_open: true, ..S::default() });
    open_with(&mut u, Key::Enter);
    u.key(Key::Enter);
    u.settle();
    assert!(menu_open(&u));
    u.click("Delete");
    u.settle();
    assert!(menu_open(&u));
    assert_eq!(chosen(&u), ["Cut", "Delete"]);
}

#[test]
fn the_screen_reader_hears_the_menu_and_each_item() {
    let mut u = user(S::default());
    u.tab_to("Edit");
    u.spoken();
    u.key(Key::Enter);
    u.settle();
    u.frames(2);
    let spoken = u.spoken().join(" | ");
    assert!(spoken.contains("Cut") && spoken.contains("menu item"), "{spoken}");
    u.key(Key::End);
    u.key(Key::ArrowUp);
    let spoken = u.spoken().join(" | ");
    assert!(spoken.contains("Large") && spoken.contains("radio menu item"), "{spoken}");
}

#[test]
fn apg_menu_button_session() {
    let mut u = user(S::default());
    u.tab_to("Edit");
    u.spoken();
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    assert_eq!(u.sr().last(), Some("checked"), "Space on a checkbox item changes it in place");
    for _ in 0..3 {
        u.key(Key::ArrowDown);
    }
    u.type_text("s");
    u.key(Key::Enter);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Edit"));
    assert_eq!(u.state().zoom, "small");
    assert_snapshot!("sr_menu", u.sr().log().join("\n"));
}

#[test]
fn tree_of_an_open_menu() {
    let mut u = user(S::default());
    open_with(&mut u, Key::Enter);
    assert_snapshot!("tree_menu_open", bisque_test::tree(&u.root().accesskit_node()));
}

// --- battle -----------------------------------------------------------------------------------

#[test]
fn opening_and_closing_fifty_times_in_every_way_leaves_nothing_behind() {
    let mut u = user(S::default());
    for i in 0..50 {
        match i % 5 {
            0 => {
                u.click("Edit");
                u.click("Edit");
            }
            1 => {
                open_with(&mut u, Key::Enter);
                u.key(Key::Escape);
            }
            2 => {
                u.click("Edit");
                u.click_at(OUTSIDE);
            }
            3 => {
                open_with(&mut u, Key::ArrowUp);
                u.tab();
            }
            _ => {
                u.at("Edit", Action::Click);
                u.key(Key::Enter);
            }
        }
        u.settle();
        assert!(!menu_open(&u), "round {i}");
    }
    assert!(!bisque_ui::overlay::any_open(&u.harness().ctx), "no overlay left on the stack");
    assert_eq!(chosen(&u), vec!["Cut"; 10], "only the screen-reader rounds chose");
}

#[test]
fn holding_down_cycles_the_menu_without_breaking() {
    let mut u = user(S::default());
    open_with(&mut u, Key::Enter);
    u.hold(Key::ArrowDown, 40);
    u.let_go(Key::ArrowDown);
    assert!(menu_open(&u));
    // 40 repeats + the press: 41 steps over 7 enabled items from Cut.
    let order = ["Cut", "Copy", "Word wrap", "Small", "Medium", "Large", "Delete"];
    assert_eq!(u.focused().as_deref(), Some(order[41 % 7]));
}

#[test]
fn mashing_keys_and_clicks_keeps_one_menu_at_most_and_a_valid_tree() {
    let keys = [Key::Enter, Key::Space, Key::ArrowDown, Key::ArrowUp, Key::Escape, Key::Tab, Key::Home, Key::End];
    let mut u = user(S::default());
    let mut x: u64 = 0x2545_F491_4F6C_DD1D;
    let points: Vec<Pos2> =
        ["Edit", "View", "Before"].iter().map(|n| u.rect(n).center()).chain([OUTSIDE, Pos2::new(60.0, 100.0), Pos2::new(60.0, 160.0)]).collect();
    for _ in 0..300 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        if x.is_multiple_of(3) {
            u.click_at(points[(x >> 8) as usize % points.len()]);
        } else {
            u.key(keys[(x >> 8) as usize % keys.len()]);
        }
        assert!(u.query_all_by_role(Role::Menu).count() <= 1);
    }
}
