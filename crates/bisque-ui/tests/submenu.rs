//! Submenus and context menus (Phase 2, group 5, step 2): APG Menu (submenu keys), Radix
//! `DropdownMenu.Sub` and `ContextMenu`, React Aria `SubmenuTrigger` and `useMenuTrigger` with
//! `trigger="longPress"`, Floating UI `safePolygon`, plus battle tests.

use bisque_test::{assert_snapshot, User};
use bisque_ui::core::locale::Direction;
use bisque_ui::{Button, ContextMenu, Locale, MenuButton, MenuParts, PointerType};
use egui::accesskit::{Action, HasPopup, Role};
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    rtl: bool,
    context_disabled: bool,
    /// The app stops showing the menus (another page).
    hidden: bool,
    chosen: Vec<(String, PointerType)>,
    looks: std::collections::HashMap<String, bisque_ui::MenuItemState>,
}

fn item(ui: &mut egui::Ui, m: &mut MenuParts, label: &'static str, s: &mut S) {
    let looks = &mut s.looks;
    let o = m.item(ui, label, false, |ui, st| {
        looks.insert(label.into(), *st);
        egui::Frame::new().inner_margin(4).show(ui, |ui| {
            ui.set_width(130.0);
            ui.label(label)
        });
    });
    if let Some(how) = o.chosen {
        s.chosen.push((label.into(), how));
    }
}

fn sub(ui: &mut egui::Ui, m: &mut MenuParts, label: &'static str, s: &mut S, add: impl FnOnce(&mut egui::Ui, &mut MenuParts, &mut S)) {
    let mut look = None;
    m.submenu(
        ui,
        label,
        false,
        |ui, st| {
            look = Some(*st);
            egui::Frame::new().inner_margin(4).show(ui, |ui| {
                ui.set_width(130.0);
                ui.label(format!("{label} >"))
            });
        },
        |ui, m| add(ui, m, s),
    );
    if let Some(l) = look {
        s.looks.insert(label.into(), l);
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    let layout = if s.rtl { egui::Layout::right_to_left(egui::Align::Min) } else { egui::Layout::left_to_right(egui::Align::Min) };
    if s.hidden {
        return;
    }
    ui.with_layout(layout, |ui| {
        if s.rtl {
            // Room on both sides, so the submenu's side is its placement's, not a flip.
            ui.add_space(320.0);
        }
        MenuButton::new("File").show(
            ui,
            |ui, _| {
                egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label("File"));
            },
            |ui, m| {
                item(ui, m, "New", s);
                sub(ui, m, "Share", s, |ui, m, s| {
                    item(ui, m, "Email", s);
                    item(ui, m, "Messages", s);
                    item(ui, m, "Airdrop", s);
                    sub(ui, m, "More", s, |ui, m, s| {
                        item(ui, m, "Print", s);
                        item(ui, m, "Export", s);
                    });
                    item(ui, m, "Copy link", s);
                });
                item(ui, m, "Rename", s);
                item(ui, m, "Duplicate", s);
                item(ui, m, "Delete", s);
            },
        );
        let canvas = Button::new("Canvas").show(ui, |ui, _| {
            egui::Frame::new().inner_margin(30).show(ui, |ui| ui.label("Canvas"));
        });
        ContextMenu::new("Canvas actions").disabled(s.context_disabled).show(&canvas.response, |ui, m| {
            item(ui, m, "Cut", s);
            item(ui, m, "Paste", s);
            sub(ui, m, "Arrange", s, |ui, m, s| {
                item(ui, m, "Bring to front", s);
                item(ui, m, "Send to back", s);
            });
        });
        Button::new("After").show(ui, |ui, _| ui.label("After"));
    });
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

fn open_file(u: &mut User<'_, S>) {
    u.tab_to("File");
    u.key(Key::Enter);
    u.settle();
}

/// Move the pointer to `to` in `steps` frames.
fn glide(u: &mut User<'_, S>, from: Pos2, to: Pos2, steps: usize) {
    for i in 1..=steps {
        u.harness().event(Event::PointerMoved(from + (to - from) * (i as f32 / steps as f32)));
        u.harness().step();
    }
    u.settle();
}

// --- submenus -----------------------------------------------------------------------------

#[test]
fn a_submenu_item_says_it_opens_a_menu_and_controls_it_while_open() {
    let mut u = user(S::default());
    open_file(&mut u);
    let n = u.find("Share").accesskit_node();
    assert_eq!(n.role(), Role::MenuItem);
    assert_eq!(n.data().has_popup(), Some(HasPopup::Menu));
    assert_eq!(n.data().is_expanded(), Some(false));
    assert!(n.data().controls().is_empty());
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    u.settle();
    let share = u.query_all_by_role(Role::Menu).find(|m| m.accesskit_node().label().as_deref() == Some("Share")).expect("the Share menu");
    let id = share.accesskit_node().locate().0;
    let n = u.find("Share").accesskit_node();
    assert_eq!(n.data().is_expanded(), Some(true));
    assert_eq!(n.data().controls(), &[id]);
}

#[test]
fn right_opens_on_the_first_item_left_and_escape_close_and_focus_the_item_again() {
    // APG Menu: Right opens a submenu and focuses its first item; Left / Escape close it and
    // return focus to its parent item.
    let mut u = user(S::default());
    open_file(&mut u);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["File", "Share"]);
    assert_eq!(u.focused().as_deref(), Some("Email"));
    assert!(u.state().looks["Share"].highlighted, "its item stays highlighted while focus is inside");
    assert_eq!(u.state().looks["Share"].expanded, Some(true));
    u.key(Key::ArrowLeft);
    u.settle();
    assert_eq!(menus(&u), ["File"]);
    assert_eq!(u.focused().as_deref(), Some("Share"));
    u.key(Key::ArrowRight);
    u.settle();
    u.key(Key::Escape);
    u.settle();
    assert_eq!(menus(&u), ["File"], "Escape closes only the submenu");
    assert_eq!(u.focused().as_deref(), Some("Share"));
    u.key(Key::Escape);
    u.settle();
    assert!(menus(&u).is_empty());
    assert_eq!(u.focused().as_deref(), Some("File"));
    assert!(u.state().chosen.is_empty());
}

#[test]
fn left_in_the_top_menu_does_nothing() {
    let mut u = user(S::default());
    open_file(&mut u);
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["File"], "Right on a plain item opens nothing");
    assert_eq!(u.focused().as_deref(), Some("New"));
}

#[test]
fn enter_and_space_open_a_submenu_instead_of_choosing() {
    for key in [Key::Enter, Key::Space] {
        let mut u = user(S::default());
        open_file(&mut u);
        u.key(Key::ArrowDown);
        u.key(key);
        u.settle();
        assert_eq!(menus(&u), ["File", "Share"], "{key:?}");
        assert_eq!(u.focused().as_deref(), Some("Email"), "{key:?}");
        assert!(u.state().chosen.is_empty(), "{key:?}");
    }
}

#[test]
fn choosing_in_a_submenu_closes_every_menu_and_focus_returns_to_the_trigger() {
    let mut u = user(S::default());
    open_file(&mut u);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.settle();
    assert_eq!(chosen(&u), ["Messages"]);
    assert!(menus(&u).is_empty());
    assert_eq!(u.focused().as_deref(), Some("File"));
    // Reopened, the submenu is closed again.
    open_file(&mut u);
    assert_eq!(menus(&u), ["File"]);
}

#[test]
fn three_levels_open_with_keys_and_choosing_at_the_bottom_closes_them_all() {
    let mut u = user(S::default());
    open_file(&mut u);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    u.key(Key::End);
    u.key(Key::ArrowUp);
    assert_eq!(u.focused().as_deref(), Some("More"));
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["File", "Share", "More"]);
    assert_eq!(u.focused().as_deref(), Some("Print"));
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.settle();
    assert_eq!(chosen(&u), ["Export"]);
    assert!(menus(&u).is_empty());
    assert_eq!(u.focused().as_deref(), Some("File"));
    assert!(!bisque_ui::overlay::any_open(&u.harness().ctx));
}

#[test]
fn in_right_to_left_layouts_left_opens_right_closes_and_the_submenu_opens_to_the_left() {
    let mut u = user(S { rtl: true, ..S::default() });
    open_file(&mut u);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["File"], "Right is 'back' in RTL");
    u.key(Key::ArrowLeft);
    u.settle();
    assert_eq!(menus(&u), ["File", "Share"]);
    let share_item = u.rect("Share");
    let email = u.rect("Email");
    assert!(email.right() <= share_item.left() + 4.0, "opens on the left: {email:?} vs {share_item:?}");
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["File"]);
    assert_eq!(u.focused().as_deref(), Some("Share"));
}

#[test]
fn resting_on_a_submenu_item_opens_it_after_a_moment_without_moving_focus_in() {
    // Radix / Floating UI: hover opens after a delay; the item is current, nothing inside is.
    let mut u = user(S::default());
    u.click("File");
    let share = u.rect("Share").center();
    u.hover_at(share);
    assert_eq!(u.focused().as_deref(), Some("Share"));
    u.frames(12); // > 100 ms
    assert_eq!(menus(&u), ["File", "Share"]);
    assert_eq!(u.focused().as_deref(), Some("Share"), "focus stays on the item");
    assert!(u.state().looks["Share"].highlighted, "the open submenu's item stays highlighted");
    // Into the submenu: its items take focus.
    let to = u.rect("Messages").center();
    glide(&mut u, share, to, 6);
    assert_eq!(u.focused().as_deref(), Some("Messages"));
    assert_eq!(menus(&u), ["File", "Share"]);
}

#[test]
fn moving_straight_to_another_item_closes_the_submenu() {
    let mut u = user(S::default());
    u.click("File");
    let share = u.rect("Share").center();
    u.hover_at(share);
    u.frames(12);
    assert_eq!(menus(&u), ["File", "Share"]);
    let new = u.rect("New").center();
    glide(&mut u, share, new, 3);
    u.frames(4);
    assert_eq!(menus(&u), ["File"], "moving away from the submenu closes it");
    assert_eq!(u.focused().as_deref(), Some("New"));
}

#[test]
fn moving_diagonally_towards_the_submenu_across_other_items_keeps_it_open() {
    // Floating UI safePolygon: the triangle from the pointer to the submenu.
    let mut u = user(S::default());
    u.click("File");
    let share_rect = u.rect("Share");
    let from = Pos2::new(share_rect.left() + 8.0, share_rect.center().y);
    u.hover_at(from);
    u.frames(12);
    assert_eq!(menus(&u), ["File", "Share"]);
    // To the submenu's last item, well below Share: the path crosses Rename.
    let to = u.rect("Copy link").center();
    for i in 1..=8 {
        u.harness().event(Event::PointerMoved(from + (to - from) * (i as f32 / 8.0)));
        u.harness().step();
        assert_eq!(menus(&u), ["File", "Share"], "step {i}: still open");
        assert_ne!(u.focused().as_deref(), Some("Rename"), "step {i}: crossed items don't take focus");
    }
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Copy link"));
}

#[test]
fn a_click_on_a_submenu_item_opens_it_and_a_click_inside_chooses() {
    let mut u = user(S::default());
    u.click("File");
    u.click("Share");
    u.settle();
    assert_eq!(menus(&u), ["File", "Share"], "a click opens, the parent stays");
    u.click("Airdrop");
    u.settle();
    assert_eq!(chosen(&u), ["Airdrop"]);
    assert!(menus(&u).is_empty());
}

#[test]
fn press_drag_through_a_submenu_and_release_chooses() {
    let mut u = user(S::default());
    let file = u.rect("File").center();
    u.press_at(file, PointerButton::Primary);
    let share = u.rect("Share").center();
    glide(&mut u, file, share, 4);
    u.frames(12);
    assert_eq!(menus(&u), ["File", "Share"]);
    let email = u.rect("Email").center();
    glide(&mut u, share, email, 4);
    u.release_at(email, PointerButton::Primary);
    u.settle();
    assert_eq!(chosen(&u), ["Email"]);
    assert!(menus(&u).is_empty());
}

#[test]
fn moving_focus_to_another_item_of_the_parent_closes_the_submenu() {
    let mut u = user(S::default());
    u.click("File");
    u.hover("Share");
    u.frames(12);
    assert_eq!(menus(&u), ["File", "Share"]);
    u.key(Key::ArrowDown);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Rename"));
    assert_eq!(menus(&u), ["File"]);
}

#[test]
fn tab_in_a_submenu_closes_every_menu() {
    let mut u = user(S::default());
    open_file(&mut u);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    u.tab();
    u.settle();
    assert!(menus(&u).is_empty());
    let f = u.focused();
    assert!(f.is_some() && !["Email", "Share", "New"].contains(&f.as_deref().unwrap()), "focus moved on: {f:?}");
}

#[test]
fn a_screen_reader_click_on_a_submenu_item_opens_it_on_its_first_item() {
    let mut u = user(S::default());
    u.at("File", Action::Click);
    u.settle();
    u.at("Share", Action::Click);
    u.settle();
    assert_eq!(menus(&u), ["File", "Share"]);
    assert_eq!(u.focused().as_deref(), Some("Email"));
}

#[test]
fn submenu_items_count_in_their_own_menu_and_typeahead_reaches_them() {
    let mut u = user(S::default());
    open_file(&mut u);
    u.frames(2);
    let n = u.find("Share").accesskit_node();
    assert_eq!(bisque_test::set_position(&n), Some((2, 5)));
    u.type_text("s");
    assert_eq!(u.focused().as_deref(), Some("Share"));
    u.key(Key::ArrowRight);
    u.settle();
    u.frames(2);
    let n = u.find("More").accesskit_node();
    assert_eq!(bisque_test::set_position(&n), Some((4, 5)));
    u.type_text("c");
    assert_eq!(u.focused().as_deref(), Some("Copy link"), "typeahead in the submenu");
}

// --- context menu -------------------------------------------------------------------------

#[test]
fn a_right_click_opens_the_context_menu_at_the_pointer_with_nothing_focused() {
    // Radix ContextMenu: at the pointer; React Aria: menu at the press point.
    let mut u = user(S::default());
    let canvas = u.rect("Canvas");
    let at = canvas.left_top() + egui::vec2(20.0, 25.0);
    u.press_at(at, PointerButton::Secondary);
    assert!(menus(&u).is_empty(), "opens on release (Windows)");
    u.release_at(at, PointerButton::Secondary);
    u.settle();
    assert_eq!(menus(&u), ["Canvas actions"]);
    let menu = u.get_by_role(Role::Menu).rect();
    assert!((menu.left() - at.x).abs() < 4.0 && (menu.top() - at.y).abs() < 6.0, "at the pointer: {menu:?} vs {at:?}");
    assert!(u.state().looks.get("Cut").is_none_or(|l| !l.highlighted));
    u.key(Key::ArrowDown);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.key(Key::Enter);
    u.settle();
    assert_eq!(chosen(&u), ["Cut"]);
    assert!(menus(&u).is_empty());
}

#[test]
fn shift_f10_and_the_menu_key_open_it_on_the_first_item_and_escape_returns_focus() {
    for (mods, key) in [(Modifiers::SHIFT, Key::F10), (Modifiers::NONE, Key::Menu)] {
        let mut u = user(S::default());
        u.tab_to("Canvas");
        u.chord(mods, key);
        u.settle();
        assert_eq!(menus(&u), ["Canvas actions"], "{key:?}");
        assert_eq!(u.focused().as_deref(), Some("Cut"), "{key:?}");
        u.key(Key::Escape);
        u.settle();
        assert!(menus(&u).is_empty());
        assert_eq!(u.focused().as_deref(), Some("Canvas"), "{key:?}");
    }
}

#[test]
fn a_screen_reader_can_show_the_context_menu() {
    let mut u = user(S::default());
    let n = u.find("Canvas").accesskit_node();
    assert!(n.data().supports_action(Action::ShowContextMenu), "the action is offered");
    u.at("Canvas", Action::ShowContextMenu);
    u.settle();
    assert_eq!(menus(&u), ["Canvas actions"]);
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    // Nothing had the focus; what the menu is of gets it, as with the mouse.
    u.key(Key::Escape);
    u.settle();
    assert_eq!((menus(&u).len(), u.focused().as_deref()), (0, Some("Canvas")));
    // What had it gets it back.
    u.tab_to("After");
    u.at("Canvas", Action::ShowContextMenu);
    u.settle();
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("After"));
}

/// Something that never takes the focus doesn't get it from its menu either.
#[test]
fn the_menu_of_a_picture_leaves_the_focus_nowhere() {
    let h = Harness::builder().with_size(egui::vec2(400.0, 300.0)).build_ui_state(
        |ui, open: &mut bool| {
            let picture = ui.allocate_response(egui::vec2(100.0, 50.0), egui::Sense::hover());
            ContextMenu::new("Picture").open(open).show(&picture, |ui, m| drop(m.item(ui, "Copy", false, |ui, _| ui.label("Copy"))));
        },
        false,
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    *u.state_mut() = true;
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Copy"));
    u.key(Key::Escape);
    u.settle();
    assert!(!*u.state());
    assert_eq!(u.harness().ctx.memory(|m| m.focused()), None);
}

#[test]
fn a_second_right_click_moves_it_and_a_click_outside_closes_it() {
    let mut u = user(S::default());
    let canvas = u.rect("Canvas");
    // The second click must be outside the first menu (a right-click on a menu is the menu's).
    let a = canvas.right_bottom() - egui::vec2(8.0, 8.0);
    let b = canvas.left_top() + egui::vec2(6.0, 6.0);
    u.press_at(a, PointerButton::Secondary);
    u.release_at(a, PointerButton::Secondary);
    u.settle();
    u.press_at(b, PointerButton::Secondary);
    u.release_at(b, PointerButton::Secondary);
    u.settle();
    assert_eq!(menus(&u), ["Canvas actions"], "one menu");
    let menu = u.get_by_role(Role::Menu).rect();
    assert!((menu.left() - b.x).abs() < 4.0, "moved to the second click: {menu:?}");
    u.click_at(Pos2::new(790.0, 490.0));
    u.settle();
    assert!(menus(&u).is_empty());
}

#[test]
fn a_right_click_elsewhere_or_a_disabled_context_menu_opens_nothing() {
    let mut u = user(S::default());
    let at = Pos2::new(790.0, 490.0);
    u.press_at(at, PointerButton::Secondary);
    u.release_at(at, PointerButton::Secondary);
    assert!(menus(&u).is_empty());
    let mut u = user(S { context_disabled: true, ..S::default() });
    u.right_click("Canvas");
    u.tab_to("Canvas");
    u.chord(Modifiers::SHIFT, Key::F10);
    u.settle();
    assert!(menus(&u).is_empty());
}

#[test]
fn a_context_menu_has_submenus_too() {
    let mut u = user(S::default());
    u.tab_to("Canvas");
    u.chord(Modifiers::SHIFT, Key::F10);
    u.key(Key::End);
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["Canvas actions", "Arrange"]);
    u.key(Key::Enter);
    u.settle();
    assert_eq!(chosen(&u), ["Bring to front"]);
    assert!(menus(&u).is_empty());
    assert_eq!(u.focused().as_deref(), Some("Canvas"));
}

// --- what is heard ----------------------------------------------------------------------------

#[test]
fn apg_submenu_session() {
    let mut u = user(S::default());
    u.tab_to("File");
    u.spoken();
    u.key(Key::Enter);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    u.key(Key::End);
    u.key(Key::ArrowUp);
    u.key(Key::ArrowRight);
    u.key(Key::ArrowLeft);
    u.key(Key::Escape);
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.sr().last(), Some("File, button, collapsed"), "back on the trigger");
    assert_snapshot!("sr_submenu", u.sr().log().join("\n"));
}

#[test]
fn context_menu_session() {
    let mut u = user(S::default());
    u.tab_to("Canvas");
    u.spoken();
    u.chord(Modifiers::SHIFT, Key::F10);
    u.key(Key::ArrowDown);
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.sr().last(), Some("Canvas, button"));
    assert_snapshot!("sr_context_menu", u.sr().log().join("\n"));
}

#[test]
fn tree_of_open_submenus() {
    let mut u = user(S::default());
    open_file(&mut u);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    u.settle();
    assert_snapshot!("tree_submenu_open", bisque_test::tree(&u.root().accesskit_node()));
}

#[test]
fn tree_of_an_open_context_menu() {
    let mut u = user(S::default());
    u.right_click("Canvas");
    u.settle();
    assert_snapshot!("tree_context_menu_open", bisque_test::tree(&u.root().accesskit_node()));
}

// --- long press (React Aria `trigger="longPress"`, Radix ContextMenu on touch) ---------------

/// Hold a finger at `at` for `frames` frames (60 per second; egui's long press is 0.8 s).
fn hold_finger(u: &mut User<'_, S>, at: Pos2, frames: usize) {
    u.touch_down(at);
    u.frames(frames);
}

#[test]
fn a_long_press_opens_the_context_menu_under_the_finger_and_lifting_chooses_nothing() {
    let mut u = user(S::default());
    let at = u.rect("Canvas").center();
    hold_finger(&mut u, at, 60);
    assert_eq!(menus(&u), ["Canvas actions"], "open while the finger is still down");
    let menu = u.get_by_role(Role::Menu).rect();
    assert!((menu.left() - at.x).abs() < 4.0 && (menu.top() - at.y).abs() < 6.0, "at the finger: {menu:?} vs {at:?}");
    assert!(u.state().looks.values().all(|l| !l.highlighted), "nothing is current");
    u.frames(60);
    assert_eq!(menus(&u), ["Canvas actions"], "holding on doesn't reopen or close it");
    u.touch_up(at);
    u.frames(5);
    assert_eq!(menus(&u), ["Canvas actions"], "lifting the finger is not a tap outside");
    assert!(chosen(&u).is_empty(), "and chooses nothing");
    u.tap("Paste");
    u.settle();
    assert_eq!(chosen(&u), ["Paste"]);
    assert_eq!(u.state().chosen[0].1, PointerType::Touch);
    assert!(menus(&u).is_empty());
}

#[test]
fn a_tap_or_a_finger_that_moves_away_opens_no_context_menu() {
    let mut u = user(S::default());
    let canvas = u.rect("Canvas");
    u.tap_at(canvas.center());
    u.frames(60);
    assert!(menus(&u).is_empty(), "a tap is a click");
    // A scroll or a drag: it moves before the time is up.
    u.touch_down(canvas.center());
    u.frames(10);
    u.harness().event(Event::PointerMoved(canvas.center() + egui::vec2(25.0, 0.0)));
    u.frames(80);
    u.touch_up(canvas.center() + egui::vec2(25.0, 0.0));
    assert!(menus(&u).is_empty(), "a drag isn't a long press");
    // Elsewhere, and disabled.
    hold_finger(&mut u, Pos2::new(790.0, 490.0), 80);
    u.touch_up(Pos2::new(790.0, 490.0));
    assert!(menus(&u).is_empty());
    let mut u = user(S { context_disabled: true, ..S::default() });
    hold_finger(&mut u, canvas.center(), 80);
    u.touch_up(canvas.center());
    assert!(menus(&u).is_empty(), "disabled");
}

#[test]
fn a_long_press_menu_closes_on_a_tap_outside_and_opens_again() {
    let mut u = user(S::default());
    let at = u.rect("Canvas").center();
    for round in 0..5 {
        hold_finger(&mut u, at, 60);
        u.touch_up(at);
        u.settle();
        assert_eq!(menus(&u), ["Canvas actions"], "round {round}");
        u.tap_at(Pos2::new(790.0, 490.0));
        u.settle();
        assert!(menus(&u).is_empty(), "round {round}");
    }
    assert!(chosen(&u).is_empty());
}

#[test]
fn a_long_mouse_press_is_not_a_long_press() {
    let mut u = user(S::default());
    let at = u.rect("Canvas").center();
    u.press_at(at, PointerButton::Primary);
    u.frames(80);
    assert!(menus(&u).is_empty(), "a mouse has a second button");
    u.release_at(at, PointerButton::Primary);
    assert!(menus(&u).is_empty());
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

/// Which menus may be open together: a chain from a root.
fn valid_chain(open: &[String]) -> bool {
    let chains: [&[&str]; 2] = [&["File", "Share", "More"], &["Canvas actions", "Arrange"]];
    chains.iter().any(|c| open.len() <= c.len() && open.iter().zip(c.iter()).all(|(a, b)| a == b))
}

#[test]
fn random_keys_through_nested_menus_keep_one_chain_and_focus_inside_it() {
    let keys = [Key::ArrowDown, Key::ArrowUp, Key::ArrowRight, Key::ArrowLeft, Key::Home, Key::End, Key::Escape, Key::Enter, Key::Space];
    for seed in 1..=12u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut u = user(S { rtl: seed.is_multiple_of(4), ..S::default() });
        for step in 0..120 {
            if menus(&u).is_empty() {
                if rng.next().is_multiple_of(2) {
                    open_file(&mut u);
                } else {
                    u.tab_to("Canvas");
                    u.chord(Modifiers::SHIFT, Key::F10);
                }
            }
            let key = keys[(rng.next() % keys.len() as u64) as usize];
            u.key(key);
            u.settle();
            let open = menus(&u);
            assert!(valid_chain(&open), "seed {seed} step {step}: {open:?}");
            if !open.is_empty() {
                let role = u.focused_role();
                assert!(
                    matches!(role, Some(Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio | Role::Button)),
                    "seed {seed} step {step}: focus on {:?} ({role:?})",
                    u.focused()
                );
            }
        }
        for _ in 0..4 {
            u.key(Key::Escape);
        }
        u.settle();
        assert!(menus(&u).is_empty(), "seed {seed}: Escapes close everything");
        assert!(!bisque_ui::overlay::any_open(&u.harness().ctx), "seed {seed}: nothing left on the stack");
    }
}

#[test]
fn random_pointer_wandering_over_open_menus_keeps_one_chain() {
    for seed in 1..=8u64 {
        let mut rng = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let mut u = user(S::default());
        u.click("File");
        let mut at = u.rect("File").center();
        for step in 0..150 {
            let to = Pos2::new((rng.next() % 800) as f32, (rng.next() % 500) as f32);
            // Mostly small moves (over the menus), sometimes a jump.
            let to = if rng.next().is_multiple_of(4) { to } else { at + (to - at) * 0.15 };
            u.harness().event(Event::PointerMoved(to));
            u.harness().step();
            at = to;
            let open = menus(&u);
            assert!(valid_chain(&open), "seed {seed} step {step}: {open:?}");
            assert!(u.state().chosen.is_empty(), "seed {seed}: moving chooses nothing");
            if open.is_empty() {
                u.click("File");
            }
        }
    }
}

#[test]
fn the_pointer_leaving_for_empty_space_closes_a_hover_opened_submenu() {
    let mut u = user(S::default());
    u.click("File");
    let share = u.rect("Share").center();
    u.hover_at(share);
    u.frames(12);
    assert_eq!(menus(&u), ["File", "Share"]);
    // Away from the submenu, onto nothing.
    let away = Pos2::new(2.0, 490.0);
    glide(&mut u, share, away, 4);
    u.frames(4);
    assert_eq!(menus(&u), ["File"], "the pointer left: the submenu closes");
    assert_eq!(u.focused().as_deref(), Some("Share"), "focus stays where it was");
}

#[test]
fn a_menu_hidden_with_its_submenu_open_comes_back_closed() {
    let mut u = user(S::default());
    open_file(&mut u);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(menus(&u), ["File", "Share"]);
    u.state_mut().hidden = true;
    u.frames(3);
    u.state_mut().hidden = false;
    u.settle();
    assert!(menus(&u).is_empty(), "nothing reopens by itself");
    open_file(&mut u);
    assert_eq!(menus(&u), ["File"], "the submenu doesn't come back with its parent");
}
