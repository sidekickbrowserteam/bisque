//! Menubar (Phase 2, group 5, step 3): APG Menubar (Navigation Menubar and Editor Menubar
//! examples), Radix `Menubar`, plus battle tests.

use bisque_test::{assert_snapshot, User};
use bisque_ui::core::locale::Direction;
use bisque_ui::{Button, Locale, MenuParts, Menubar, PointerType};
use egui::accesskit::{Action, HasPopup, Role};
use egui::{Event, Key, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    rtl: bool,
    no_wrap: bool,
    hidden: bool,
    edit_disabled: bool,
    bold: bool,
    chosen: Vec<(String, PointerType)>,
    open: Option<usize>,
}

fn item(ui: &mut egui::Ui, m: &mut MenuParts, label: &'static str, s: &mut S) {
    let o = m.item(ui, label, false, |ui, _| {
        egui::Frame::new().inner_margin(4).show(ui, |ui| {
            ui.set_width(120.0);
            ui.label(label)
        });
    });
    if let Some(how) = o.chosen {
        s.chosen.push((label.into(), how));
    }
}

fn trigger(ui: &mut egui::Ui, label: &str) {
    egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(label));
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    if !s.hidden {
        let layout = if s.rtl { egui::Layout::right_to_left(egui::Align::Min) } else { egui::Layout::left_to_right(egui::Align::Min) };
        ui.with_layout(layout, |ui| {
            let out = Menubar::new("App").wrap(!s.no_wrap).show(ui, |ui, bar| {
                bar.menu(
                    ui,
                    "File",
                    false,
                    |ui, _| trigger(ui, "File"),
                    |ui, m| {
                        item(ui, m, "New", s);
                        item(ui, m, "Open", s);
                        m.submenu(
                            ui,
                            "Recent",
                            false,
                            |ui, _| {
                                ui.label("Recent >");
                            },
                            |ui, m| {
                                item(ui, m, "notes.txt", s);
                                item(ui, m, "todo.md", s);
                            },
                        );
                        item(ui, m, "Quit", s);
                    },
                );
                bar.menu(
                    ui,
                    "Edit",
                    s.edit_disabled,
                    |ui, _| trigger(ui, "Edit"),
                    |ui, m| {
                        item(ui, m, "Undo", s);
                        item(ui, m, "Redo", s);
                    },
                );
                bar.menu(ui, "Help", true, |ui, _| trigger(ui, "Help"), |ui, m| item(ui, m, "About", s));
                bar.menu(
                    ui,
                    "Format",
                    false,
                    |ui, _| trigger(ui, "Format"),
                    |ui, m| {
                        let bold = &mut s.bold;
                        m.checkbox(ui, bold, "Bold", false, |ui, _| {
                            ui.label("Bold");
                        });
                        item(ui, m, "Clear", s);
                    },
                );
            });
            s.open = out.open;
        });
    }
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(800.0, 500.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn menus(u: &User<'_, S>) -> Vec<String> {
    u.query_all_by_role(Role::Menu).map(|n| n.accesskit_node().label().unwrap_or_default()).collect()
}

fn chosen(u: &User<'_, S>) -> Vec<String> {
    u.state().chosen.iter().map(|(l, _)| l.clone()).collect()
}

fn glide(u: &mut User<'_, S>, from: Pos2, to: Pos2, steps: usize) {
    for i in 1..=steps {
        u.harness().event(Event::PointerMoved(from + (to - from) * (i as f32 / steps as f32)));
        u.harness().step();
    }
    u.settle();
}

#[test]
fn the_bar_is_a_named_menubar_of_menuitems_that_open_menus() {
    let u = user(S::default());
    let bar = u.get_by_role(Role::MenuBar);
    assert_eq!(bar.accesskit_node().label().as_deref(), Some("App"));
    for name in ["File", "Edit", "Help", "Format"] {
        let n = u.find(name).accesskit_node();
        assert_eq!(n.role(), Role::MenuItem, "{name}");
        assert_eq!(n.data().has_popup(), Some(HasPopup::Menu), "{name}");
        assert_eq!(n.data().is_expanded(), Some(false), "{name}");
    }
    assert!(u.find("Help").accesskit_node().is_disabled());
}

#[test]
fn the_bar_is_one_tab_stop_that_remembers_the_last_item() {
    let mut u = user(S::default());
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("File"));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"), "one Tab stop");
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("File"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Edit"));
    u.tab();
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Edit"), "the bar remembers");
}

#[test]
fn arrows_home_and_end_move_on_the_bar_skipping_disabled_and_wrapping() {
    let mut u = user(S::default());
    u.tab_to("File");
    u.key(Key::ArrowRight);
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Format"), "Help is disabled");
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("File"), "wraps");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Format"));
    u.key(Key::Home);
    assert_eq!(u.focused().as_deref(), Some("File"));
    u.key(Key::End);
    assert_eq!(u.focused().as_deref(), Some("Format"));
    assert!(menus(&u).is_empty(), "moving opens nothing");
}

#[test]
fn down_enter_and_space_open_on_the_first_item_and_up_on_the_last() {
    for (key, first) in [(Key::ArrowDown, "New"), (Key::Enter, "New"), (Key::Space, "New"), (Key::ArrowUp, "Quit")] {
        let mut u = user(S::default());
        u.tab_to("File");
        u.key(key);
        u.settle();
        assert_eq!(menus(&u), ["File"], "{key:?}");
        assert_eq!(u.focused().as_deref(), Some(first), "{key:?}");
        assert_eq!(u.find("File").accesskit_node().data().is_expanded(), Some(true));
    }
}

#[test]
fn right_and_left_inside_a_menu_open_the_neighbouring_menu_on_its_first_item() {
    let mut u = user(S::default());
    u.tab_to("File");
    u.key(Key::ArrowDown);
    u.settle();
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["Edit"]);
    assert_eq!(u.focused().as_deref(), Some("Undo"));
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["Format"], "Help is disabled");
    assert_eq!(u.focused().as_deref(), Some("Bold"));
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["File"], "wraps");
    u.key(Key::ArrowLeft);
    u.settle();
    assert_eq!(menus(&u), ["Format"]);
    assert_eq!(u.focused().as_deref(), Some("Bold"));
    assert!(u.state().chosen.is_empty());
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Format"), "Escape: this menu's bar item, not the first menu's");
    u.key(Key::Home);
    u.key(Key::ArrowDown);
    u.settle();
    u.key(Key::ArrowRight);
    u.settle();
    u.key(Key::Enter);
    u.settle();
    assert_eq!(chosen(&u), ["Undo"]);
    assert_eq!(u.focused().as_deref(), Some("Edit"), "a choice: this menu's bar item");
}

#[test]
fn right_on_a_submenu_item_opens_it_and_right_inside_it_goes_to_the_next_menu() {
    let mut u = user(S::default());
    u.tab_to("File");
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Recent"));
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["File", "Recent"]);
    assert_eq!(u.focused().as_deref(), Some("notes.txt"));
    u.key(Key::ArrowLeft);
    u.settle();
    assert_eq!(menus(&u), ["File"], "Left in a submenu closes only it");
    assert_eq!(u.focused().as_deref(), Some("Recent"));
    u.key(Key::ArrowRight);
    u.settle();
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["Edit"], "Right on an item without a submenu: the next menu");
    assert_eq!(u.focused().as_deref(), Some("Undo"));
}

#[test]
fn escape_closes_the_menu_and_focuses_its_bar_item() {
    let mut u = user(S::default());
    u.tab_to("File");
    u.key(Key::ArrowRight);
    u.key(Key::ArrowDown);
    u.settle();
    assert_eq!(menus(&u), ["Edit"]);
    u.key(Key::Escape);
    u.settle();
    assert!(menus(&u).is_empty());
    assert_eq!(u.focused().as_deref(), Some("Edit"));
    assert_eq!(u.state().open, None);
}

#[test]
fn choosing_closes_and_focus_returns_to_the_bar_item() {
    let mut u = user(S::default());
    u.tab_to("File");
    u.key(Key::ArrowRight);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.settle();
    assert_eq!(chosen(&u), ["Redo"]);
    assert!(menus(&u).is_empty());
    assert_eq!(u.focused().as_deref(), Some("Edit"));
}

#[test]
fn with_a_menu_open_arrows_on_the_bar_switch_the_open_menu() {
    let mut u = user(S::default());
    u.click("File");
    u.settle();
    assert_eq!(menus(&u), ["File"]);
    assert_eq!(u.focused().as_deref(), Some("File"), "a click leaves focus on the bar");
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["Edit"]);
    assert_eq!(u.focused().as_deref(), Some("Edit"));
    u.key(Key::ArrowDown);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Undo"));
}

#[test]
fn a_click_toggles_and_the_pointer_moving_along_the_bar_switches_menus() {
    let mut u = user(S::default());
    let file = u.rect("File").center();
    let before = u.rect("Before").center();
    u.hover_at(before);
    glide(&mut u, before, file, 4);
    let edit = u.rect("Edit").center();
    glide(&mut u, file, edit, 3);
    glide(&mut u, edit, file, 3);
    u.frames(20);
    assert!(menus(&u).is_empty(), "moving over the bar with nothing open opens nothing");
    u.click("File");
    u.settle();
    assert_eq!(menus(&u), ["File"]);
    let edit = u.rect("Edit").center();
    glide(&mut u, file, edit, 3);
    assert_eq!(menus(&u), ["Edit"], "moving along the bar switches");
    assert_eq!(u.focused().as_deref(), Some("Edit"));
    let help = u.rect("Help").center();
    glide(&mut u, edit, help, 3);
    assert_eq!(menus(&u), ["Edit"], "a disabled menu doesn't take over");
    u.click("Edit");
    u.settle();
    assert!(menus(&u).is_empty(), "a click on the open menu's item closes it");
}

#[test]
fn press_on_the_bar_drag_into_the_menu_and_release_chooses() {
    let mut u = user(S::default());
    let file = u.rect("File").center();
    u.press_at(file, egui::PointerButton::Primary);
    u.settle();
    let open = u.rect("Open").center();
    glide(&mut u, file, open, 4);
    u.release_at(open, egui::PointerButton::Primary);
    u.settle();
    assert_eq!(chosen(&u), ["Open"]);
    assert!(menus(&u).is_empty());
}

#[test]
fn in_right_to_left_layouts_the_arrows_are_mirrored() {
    let mut u = user(S { rtl: true, ..S::default() });
    u.tab_to("File");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Edit"), "Left is 'next' in RTL");
    u.key(Key::ArrowDown);
    u.settle();
    u.key(Key::ArrowLeft);
    u.settle();
    assert_eq!(menus(&u), ["Format"]);
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["Edit"]);
}

#[test]
fn without_wrap_the_ends_stop() {
    let mut u = user(S { no_wrap: true, ..S::default() });
    u.tab_to("File");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("File"));
    u.key(Key::ArrowDown);
    u.settle();
    u.key(Key::ArrowLeft);
    u.settle();
    assert_eq!(menus(&u), ["File"], "Left at the first menu stays");
}

#[test]
fn space_on_a_checkbox_item_keeps_the_menu_open() {
    let mut u = user(S::default());
    u.tab_to("File");
    u.key(Key::End);
    u.key(Key::ArrowDown);
    u.settle();
    u.key(Key::Space);
    u.settle();
    assert!(u.state().bold);
    assert_eq!(menus(&u), ["Format"]);
}

#[test]
fn a_screen_reader_click_opens_a_bar_menu_on_its_first_item() {
    let mut u = user(S::default());
    u.at("Edit", Action::Click);
    u.settle();
    assert_eq!(menus(&u), ["Edit"]);
    assert_eq!(u.focused().as_deref(), Some("Undo"));
}

#[test]
fn a_bar_hidden_with_a_menu_open_comes_back_closed() {
    let mut u = user(S::default());
    u.tab_to("File");
    u.key(Key::ArrowDown);
    u.settle();
    u.state_mut().hidden = true;
    u.frames(3);
    u.state_mut().hidden = false;
    u.settle();
    assert!(menus(&u).is_empty());
    assert_eq!(u.state().open, None);
}

#[test]
fn a_press_outside_closes_the_open_menu() {
    let mut u = user(S::default());
    u.click("File");
    u.settle();
    u.click_at(Pos2::new(790.0, 490.0));
    u.settle();
    assert!(menus(&u).is_empty());
    assert_eq!(u.state().open, None);
}

// --- battle -------------------------------------------------------------------------------

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

#[test]
fn random_keys_on_the_bar_keep_at_most_one_menu_chain_and_focus_in_the_bar_or_its_menus() {
    let keys = [Key::ArrowDown, Key::ArrowUp, Key::ArrowRight, Key::ArrowLeft, Key::Home, Key::End, Key::Escape, Key::Enter, Key::Space];
    for seed in 1..=12u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut u = user(S { rtl: seed.is_multiple_of(4), no_wrap: seed.is_multiple_of(3), ..S::default() });
        u.tab_to("File");
        for step in 0..150 {
            let key = keys[(rng.next() % keys.len() as u64) as usize];
            u.key(key);
            u.settle();
            let open = menus(&u);
            let valid = open.is_empty() || matches!(open.iter().map(String::as_str).collect::<Vec<_>>().as_slice(), [_] | ["File", "Recent"]);
            assert!(valid, "seed {seed} step {step}: {open:?}");
            assert_ne!(open.first().map(String::as_str), Some("Help"), "seed {seed}: the disabled menu");
            let role = u.focused_role();
            assert!(
                matches!(role, Some(Role::MenuItem | Role::MenuItemCheckBox | Role::Button)),
                "seed {seed} step {step}: focus on {:?} ({role:?})",
                u.focused()
            );
            if u.focused_role() == Some(Role::Button) {
                // Enter on a plain button (After/Before) is fine; go back to the bar.
                u.tab_to("File");
            }
        }
        for _ in 0..3 {
            u.key(Key::Escape);
        }
        u.settle();
        assert!(menus(&u).is_empty(), "seed {seed}");
        assert!(!bisque_ui::overlay::any_open(&u.harness().ctx), "seed {seed}: nothing left on the stack");
    }
}

#[test]
fn random_pointer_moves_and_clicks_on_the_bar_keep_one_menu() {
    for seed in 1..=8u64 {
        let mut rng = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let mut u = user(S::default());
        let names = ["File", "Edit", "Help", "Format"];
        for step in 0..100 {
            let name = names[(rng.next() % 4) as usize];
            let at = u.rect(name).center();
            if rng.next().is_multiple_of(3) {
                u.click(name);
            } else {
                u.hover_at(at);
            }
            u.settle();
            let open = menus(&u);
            assert!(open.len() <= 1, "seed {seed} step {step}: {open:?}");
            assert_ne!(open.first().map(String::as_str), Some("Help"));
            assert_eq!(u.state().open.is_some(), !open.is_empty(), "seed {seed} step {step}: the output agrees");
        }
        assert!(u.state().chosen.is_empty());
    }
}

#[test]
fn the_output_names_the_open_menu_on_every_frame_of_a_switch() {
    let mut u = user(S::default());
    u.tab_to("File");
    u.key(Key::ArrowDown);
    u.settle();
    assert_eq!(u.state().open, Some(0));
    // The raw event, so the frame that handles it is the first one checked.
    u.harness().event(Event::Key { key: Key::ArrowRight, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
    for f in 0..6 {
        if f == 1 {
            u.harness().event(Event::Key { key: Key::ArrowRight, physical_key: None, pressed: false, repeat: false, modifiers: egui::Modifiers::NONE });
        }
        u.harness().step();
        assert_eq!(u.state().open, Some(1), "frame {f}: Edit is the open menu, even before it shows");
    }
}

#[test]
fn a_menu_disabled_while_open_closes() {
    let mut u = user(S::default());
    u.tab_to("File");
    u.key(Key::ArrowRight);
    u.key(Key::ArrowDown);
    u.settle();
    assert_eq!(menus(&u), ["Edit"]);
    u.state_mut().edit_disabled = true;
    u.settle();
    assert!(menus(&u).is_empty());
    assert_eq!(u.state().open, None);
}

#[test]
fn apg_menubar_session() {
    let mut u = user(S::default());
    u.tab_to("File");
    u.spoken();
    u.key(Key::ArrowRight);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    u.settle();
    u.key(Key::Space);
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Format"));
    assert!(u.state().bold);
    assert_snapshot!("sr_menubar", u.sr().log().join("\n"));
}

#[test]
fn tree_of_a_menubar_with_a_menu_open() {
    let mut u = user(S::default());
    u.tab_to("File");
    u.key(Key::Enter);
    u.settle();
    assert_snapshot!("tree_menubar_open", bisque_test::tree(&u.root().accesskit_node()));
}
