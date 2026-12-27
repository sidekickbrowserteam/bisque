//! A search field in a menu. Ported from Base UI (`Menu.FilterProvider`: `MenuFilterRoot`,
//! `MenuFilterSubmenuRoot`, `MenuList`, `useMenuFilterItem`).

use bisque_test::User;
use bisque_ui::core::hover::HoverConfig;
use bisque_ui::core::locale::Direction;
use bisque_ui::{Button, Locale, MenuButton, MenuParts, Menubar, Overlay};
use egui::accesskit::{HasPopup, Role};
use egui::{pos2, vec2, Event, ImeEvent, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

type U = User<'static, S>;

#[derive(Default)]
struct S {
    disabled: &'static str,
    gone: &'static str,
    many: usize,
    wrapped: bool,
    /// The submenu has no field; the menu has none.
    plain_sub: bool,
    plain: bool,
    rtl: bool,
    hover: bool,
    /// The app matches the start of the name itself.
    starts: bool,
    dialog: bool,
    size: usize,
    chosen: Vec<String>,
}

fn row(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new().inner_margin(4).show(ui, |ui| {
        ui.set_width(110.0);
        ui.label(text)
    });
}

fn items(ui: &mut egui::Ui, m: &mut MenuParts, names: &[&str], s: &mut S) {
    for name in names {
        let found = if s.starts { name.to_lowercase().starts_with(&m.query().to_lowercase()) } else { m.matches(name) };
        if *name != s.gone && found && m.item(ui, *name, *name == s.disabled, |ui, _| row(ui, name)).chosen.is_some() {
            s.chosen.push((*name).into());
        }
    }
}

fn body(ui: &mut egui::Ui, m: &mut MenuParts, s: &mut S) {
    items(ui, m, &["Rename", "Remove", "Délete"], s);
    if m.matches("Move to") {
        m.submenu(
            ui,
            "Move to",
            false,
            |ui, _| row(ui, "Move to"),
            |ui, m| {
                let names = ["Archive", "Documents"];
                if s.plain_sub {
                    items(ui, m, &names, s);
                } else {
                    m.search(ui, |ui, e| ui.add(e.desired_width(110.0)), |ui, m| items(ui, m, &names, s));
                }
            },
        );
    }
    if !s.plain && !s.dialog && s.hover {
        // A group goes with its last item: the app leaves it out.
        let sizes: Vec<_> = ["Small", "Large"].into_iter().enumerate().filter(|(_, n)| m.matches(n)).collect();
        if !sizes.is_empty() {
            m.group(ui, "Size", |ui, m| {
                for (i, name) in sizes {
                    m.radio(ui, &mut s.size, i, name, false, |ui, _| row(ui, name));
                }
            });
        }
    }
    if m.matches("Wrap") {
        m.checkbox(ui, &mut s.wrapped, "Wrap", false, |ui, _| row(ui, "Wrap"));
    }
    for i in 0..s.many {
        let name = format!("Item {i}");
        items(ui, m, &[&name], s);
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.dialog {
        let mut open = true;
        Overlay::dialog(egui::Id::unique("palette"), &mut open).label("Palette").show(ui.ctx(), |ui, _| page(ui, s));
        assert!(open);
    } else {
        page(ui, s);
    }
}

fn page(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::default().direction(Direction::Rtl));
    }
    ui.horizontal(|ui| {
        Button::new("Before").show(ui, |ui, _| row(ui, "Before"));
        let mut button = MenuButton::new("Actions");
        if s.hover {
            button = button.open_on_hover(HoverConfig::SUBMENU);
        }
        button.show(
            ui,
            |ui, _| row(ui, "Actions"),
            |ui, m| {
                if s.plain {
                    body(ui, m, s);
                } else {
                    let margin = if s.many > 0 { 9 } else { 0 };
                    egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                        m.search(ui, |ui, e| ui.add(e.desired_width(110.0)), |ui, m| body(ui, m, s));
                    });
                }
            },
        );
        Button::new("After").show(ui, |ui, _| row(ui, "After"));
    });
}

fn user(f: impl FnOnce(&mut S)) -> U {
    let mut s = S::default();
    f(&mut s);
    let h = Harness::builder().with_size(vec2(600.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn by_key(u: &mut U) {
    u.tab_to("Actions");
    u.key(Key::Enter);
}

fn by_mouse(u: &mut U) {
    let at = u.get_by_role_and_label(Role::Button, "Actions").rect().center();
    u.click_at(at);
}

/// How many search fields there are, what the focused one says is current, and its text.
fn at(u: &mut U) -> (usize, String, String) {
    let focus = u.harness().ctx.memory(|m| m.focused()).map(|f| f.accesskit_id());
    let fields: Vec<_> = u.query_all_by_role(Role::SearchInput).collect();
    // egui's focus: to a screen reader the current item has it.
    let held = fields.iter().find(|f| Some(f.accesskit_node().locate().0) == focus);
    let current = held.and_then(|f| f.accesskit_node().active_descendant()).and_then(|n| n.label()).unwrap_or_default();
    let text = held.and_then(|f| f.accesskit_node().value()).unwrap_or("no field has the focus".into());
    (fields.len(), current, text)
}

fn is(u: &mut U, fields: usize, current: &str, text: &str) {
    assert_eq!(at(u), (fields, current.to_owned(), text.to_owned()));
}

fn shown(u: &U) -> Vec<String> {
    u.query_all_by_role(Role::MenuItem).filter_map(|n| n.accesskit_node().label()).collect()
}

#[test]
fn a_key_opens_it_in_the_field_with_the_first_item_current() {
    let mut u = user(|_| {});
    by_key(&mut u);
    is(&mut u, 1, "Rename", "");
    assert_eq!((u.query_all_by_role(Role::Dialog).count(), u.query_all_by_role(Role::Menu).count()), (1, 1));
}

#[test]
fn the_mouse_opens_it_in_the_field_with_nothing_current() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    is(&mut u, 1, "", "");
}

#[test]
fn typing_filters_and_makes_the_first_match_current() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    u.type_text("rem");
    is(&mut u, 1, "Remove", "rem");
    assert_eq!(shown(&u), ["Remove"]);
    u.key(Key::Enter);
    assert_eq!((u.state().chosen.clone(), at(&mut u).0), (vec!["Remove".to_owned()], 0));
}

#[test]
fn accents_and_case_do_not_matter() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    u.type_text("DEL");
    assert_eq!(shown(&u), ["Délete"]);
}

#[test]
fn clearing_the_query_makes_nothing_current() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    u.type_text("d");
    u.key(Key::Backspace);
    is(&mut u, 1, "", "");
    assert_eq!(shown(&u).len(), 4);
}

#[test]
fn nothing_matches_and_enter_does_nothing() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    u.type_text("zz");
    u.key(Key::Enter);
    is(&mut u, 1, "", "zz");
    assert!(shown(&u).is_empty() && u.state().chosen.is_empty());
}

#[test]
fn the_arrows_walk_the_list_and_stop_at_the_field_between_its_ends() {
    let mut u = user(|s| s.disabled = "Remove");
    by_mouse(&mut u);
    for name in ["Rename", "Délete", "Move to", "Wrap", "", "Rename"] {
        u.key(Key::ArrowDown);
        is(&mut u, 1, name, "");
    }
    for name in ["", "Wrap"] {
        u.key(Key::ArrowUp);
        is(&mut u, 1, name, "");
    }
}

#[test]
fn home_and_end_are_the_texts_while_there_is_some() {
    let mut u = user(|_| {});
    by_key(&mut u);
    u.key(Key::End);
    is(&mut u, 1, "Wrap", "");
    u.key(Key::Home);
    is(&mut u, 1, "Rename", "");
    u.type_text("re");
    u.key(Key::ArrowDown);
    u.key(Key::Home);
    u.type_text("x");
    assert_eq!(at(&mut u).2, "xre", "Home moved the caret");
}

#[test]
fn right_opens_a_submenu_from_the_end_of_the_text_only_and_left_closes_it_from_the_start() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    u.type_text("mo");
    is(&mut u, 1, "Remove", "mo");
    u.key(Key::ArrowDown);
    is(&mut u, 1, "Move to", "mo");
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowRight);
    is(&mut u, 1, "Move to", "mo");
    u.key(Key::ArrowRight);
    is(&mut u, 2, "Archive", "");
    u.type_text("do");
    is(&mut u, 2, "Documents", "do");
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowLeft);
    is(&mut u, 2, "Documents", "do");
    u.key(Key::ArrowLeft);
    is(&mut u, 1, "Move to", "mo");
}

#[test]
fn escape_closes_a_submenu_then_the_menu_and_its_query_is_gone() {
    let mut u = user(|_| {});
    by_key(&mut u);
    u.type_text("move");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!(at(&mut u).0, 2);
    u.key(Key::Escape);
    assert_eq!((at(&mut u).0, at(&mut u).2.as_str()), (1, "move"));
    u.key(Key::Escape);
    assert_eq!((at(&mut u).0, u.focused().as_deref()), (0, Some("Actions")));
    u.key(Key::Enter);
    is(&mut u, 1, "Rename", "");
}

#[test]
fn tab_leaves_the_menu_and_closes_it() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    u.key(Key::Tab);
    assert_eq!((at(&mut u).0, u.focused().as_deref()), (0, Some("After")));
}

#[test]
fn the_pointer_makes_an_item_current_and_the_field_keeps_the_focus() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    let wrap = u.get_by_role(Role::MenuItemCheckBox).rect().center();
    u.hover_at(wrap);
    u.hover_at(wrap + vec2(2.0, 0.0));
    is(&mut u, 1, "Wrap", "");
    u.hover_at(pos2(590.0, 390.0));
    is(&mut u, 1, "", "");
    u.key(Key::ArrowDown);
    is(&mut u, 1, "Rename", "");
}

#[test]
fn a_current_item_that_goes_passes_it_to_its_neighbour() {
    let mut u = user(|_| {});
    by_key(&mut u);
    u.key(Key::ArrowDown);
    u.state_mut().gone = "Remove";
    u.settle();
    is(&mut u, 1, "Délete", "");
}

#[test]
fn a_long_list_scrolls_under_the_field_to_the_current_item() {
    let mut u = user(|s| s.many = 40);
    by_key(&mut u);
    let field = u.get_by_role(Role::SearchInput).rect();
    u.key(Key::ArrowUp);
    u.key(Key::ArrowUp);
    u.settle();
    is(&mut u, 1, "Item 39", "");
    let list = u.get_by_role(Role::Dialog).rect();
    assert!(list.bottom() <= 400.0, "{list:?}");
    // Only the list scrolls, not the frame around it.
    u.wheel_at(field.center(), vec2(0.0, -50.0));
    let last = u.get_by_role_and_label(Role::MenuItem, "Item 39").rect();
    assert_eq!(u.get_by_role(Role::SearchInput).rect(), field);
    assert!(last.top() >= field.bottom() && last.bottom() <= 400.0, "{last:?}");
}

fn over(u: &mut U, name: &str) {
    let to = u.get_by_role_and_label(Role::MenuItem, name).rect().center();
    u.hover_at(to);
    u.hover_at(to + vec2(2.0, 0.0));
}

#[test]
fn a_submenu_opened_by_hovering_gets_the_focus_when_the_pointer_enters_it() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    over(&mut u, "Move to");
    u.frames(20);
    is(&mut u, 2, "Move to", "");
    over(&mut u, "Archive");
    is(&mut u, 2, "Archive", "");
    // And back: the menu's own field has it again.
    over(&mut u, "Rename");
    u.frames(30);
    is(&mut u, 1, "Rename", "");
}

#[test]
fn a_click_on_a_submenus_item_goes_to_its_field() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    let to = u.get_by_role_and_label(Role::MenuItem, "Move to").rect().center();
    u.click_at(to);
    u.type_text("arch");
    is(&mut u, 2, "Archive", "arch");
    u.key(Key::Enter);
    assert_eq!((u.state().chosen.clone(), at(&mut u).0), (vec!["Archive".to_owned()], 0));
}

#[test]
fn a_submenu_without_a_field_is_an_ordinary_menu() {
    let mut u = user(|s| s.plain_sub = true);
    by_key(&mut u);
    for _ in 0..3 {
        u.key(Key::ArrowDown);
    }
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Archive"));
    u.type_text("d");
    assert_eq!(u.focused().as_deref(), Some("Documents"));
    u.key(Key::ArrowLeft);
    is(&mut u, 1, "Move to", "");
}

#[test]
fn a_field_in_a_submenu_of_an_ordinary_menu() {
    let mut u = user(|s| s.plain = true);
    by_key(&mut u);
    u.type_text("m");
    assert_eq!(u.focused().as_deref(), Some("Move to"));
    u.key(Key::ArrowRight);
    is(&mut u, 1, "Archive", "");
    u.type_text("do");
    is(&mut u, 1, "Documents", "do");
    u.key(Key::Escape);
    assert_eq!((at(&mut u).0, u.focused().as_deref()), (0, Some("Move to")));
}

#[test]
fn the_keys_across_are_mirrored_from_right_to_left() {
    let mut u = user(|s| s.rtl = true);
    by_key(&mut u);
    for _ in 0..3 {
        u.key(Key::ArrowDown);
    }
    u.key(Key::ArrowRight);
    assert_eq!(at(&mut u).0, 1);
    u.key(Key::ArrowLeft);
    is(&mut u, 2, "Archive", "");
    u.key(Key::ArrowRight);
    is(&mut u, 1, "Move to", "");
}

#[test]
fn enter_that_ends_a_composition_chooses_nothing() {
    let mut u = user(|_| {});
    by_key(&mut u);
    let ime = |text: &str| Event::Ime(ImeEvent::Preedit { text: text.into(), active_range_chars: None });
    u.harness().event(ime("re"));
    u.settle();
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert!(u.state().chosen.is_empty());
    u.harness().event(Event::Ime(ImeEvent::Commit("rem".into())));
    u.settle();
    is(&mut u, 1, "Remove", "rem");
}

#[test]
fn a_press_on_a_disabled_item_leaves_the_field_the_focus() {
    let mut u = user(|s| s.disabled = "Remove");
    by_mouse(&mut u);
    let to = u.get_by_role_and_label(Role::MenuItem, "Remove").rect().center();
    u.click_at(to);
    u.type_text("ren");
    is(&mut u, 1, "Rename", "ren");
    assert!(u.state().chosen.is_empty());
}

#[test]
fn a_checkbox_is_changed_by_enter_and_by_a_click() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    u.type_text("wrap");
    u.key(Key::Enter);
    assert!(u.state().wrapped && at(&mut u).0 == 0);
    by_mouse(&mut u);
    let to = u.get_by_role(Role::MenuItemCheckBox).rect().center();
    u.click_at(to);
    assert!(!u.state().wrapped && at(&mut u).0 == 0);
}

#[test]
fn a_tap_opens_it_without_the_field_and_a_key_goes_to_it() {
    let mut u = user(|_| {});
    let to = u.get_by_role_and_label(Role::Button, "Actions").rect().center();
    u.tap_at(to);
    assert_eq!((at(&mut u).0, at(&mut u).2.as_str()), (1, "no field has the focus"));
    u.type_text("rem");
    is(&mut u, 1, "Remove", "rem");
}

#[test]
fn keys_with_modifiers_are_the_fields() {
    let mut u = user(|_| {});
    by_key(&mut u);
    for (m, key) in [(Modifiers::SHIFT, Key::ArrowDown), (Modifiers::SHIFT, Key::End), (Modifiers::ALT, Key::ArrowRight), (Modifiers::CTRL, Key::Home)] {
        u.chord(m, key);
        is(&mut u, 1, "Rename", "");
    }
    u.type_text("move");
    u.key(Key::ArrowDown);
    is(&mut u, 1, "Move to", "move");
    u.chord(Modifiers::CTRL, Key::ArrowRight);
    is(&mut u, 1, "Move to", "move");
}

#[test]
fn a_space_after_the_query_changes_nothing() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    u.type_text("re");
    u.key(Key::ArrowDown);
    u.type_text(" ");
    is(&mut u, 1, "Remove", "re ");
}

#[test]
fn right_opens_nothing_once_another_item_is_current() {
    let mut u = user(|_| {});
    by_key(&mut u);
    for _ in 0..3 {
        u.key(Key::ArrowDown);
    }
    u.key(Key::ArrowRight);
    u.key(Key::Escape);
    is(&mut u, 1, "Move to", "");
    u.key(Key::ArrowUp);
    u.key(Key::ArrowRight);
    is(&mut u, 1, "Délete", "");
    // Nor from the field itself.
    for _ in 0..3 {
        u.key(Key::ArrowDown);
    }
    is(&mut u, 1, "", "");
    u.key(Key::ArrowRight);
    is(&mut u, 1, "", "");
}

#[test]
fn shift_tab_closes_it_and_goes_to_its_button() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    u.chord(Modifiers::SHIFT, Key::Tab);
    assert_eq!((at(&mut u).0, u.focused().as_deref()), (0, Some("Actions")));
}

#[test]
fn a_submenu_whose_item_no_longer_matches_closes() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    over(&mut u, "Move to");
    u.frames(20);
    assert_eq!(at(&mut u).0, 2);
    u.type_text("ren");
    is(&mut u, 1, "Rename", "ren");
}

#[test]
fn leaving_a_submenu_that_was_typed_into_closes_it_and_forgets_the_query() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    over(&mut u, "Move to");
    u.frames(20);
    over(&mut u, "Archive");
    u.type_text("do");
    is(&mut u, 2, "Documents", "do");
    over(&mut u, "Rename");
    u.frames(30);
    is(&mut u, 1, "Rename", "");
    over(&mut u, "Move to");
    u.frames(20);
    over(&mut u, "Archive");
    is(&mut u, 2, "Archive", "");
}

#[test]
fn a_key_goes_into_a_submenu_the_pointer_opened() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    over(&mut u, "Move to");
    u.frames(20);
    is(&mut u, 2, "Move to", "");
    u.key(Key::ArrowRight);
    is(&mut u, 2, "Archive", "");
}

#[test]
fn an_item_that_comes_leaves_the_current_one() {
    let mut u = user(|s| s.gone = "Rename");
    by_key(&mut u);
    is(&mut u, 1, "Remove", "");
    u.state_mut().gone = "";
    u.settle();
    is(&mut u, 1, "Remove", "");
}

#[test]
fn a_tap_on_an_item_chooses_it_without_the_field() {
    let mut u = user(|_| {});
    let to = u.get_by_role_and_label(Role::Button, "Actions").rect().center();
    u.tap_at(to);
    let to = u.get_by_role_and_label(Role::MenuItem, "Remove").rect().center();
    u.tap_at(to);
    assert_eq!((u.state().chosen.clone(), at(&mut u).0), (vec!["Remove".to_owned()], 0));
}

#[test]
fn dragging_from_the_button_onto_an_item_chooses_it() {
    let mut u = user(|_| {});
    let from = u.get_by_role_and_label(Role::Button, "Actions").rect().center();
    let button = |pos, pressed| Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    u.hover_at(from);
    u.harness().event(button(from, true));
    u.frames(20);
    let to = u.get_by_role_and_label(Role::MenuItem, "Remove").rect().center();
    over(&mut u, "Remove");
    u.harness().event(button(to, false));
    u.settle();
    assert_eq!((u.state().chosen.clone(), at(&mut u).0), (vec!["Remove".to_owned()], 0));
}

#[test]
fn what_opens_it_says_it_is_a_dialog() {
    let mut u = user(|s| s.plain_sub = true);
    by_key(&mut u);
    let popup = |u: &U, role, name| u.get_by_role_and_label(role, name).accesskit_node().data().has_popup();
    assert_eq!(popup(&u, Role::Button, "Actions"), Some(HasPopup::Dialog));
    assert_eq!(popup(&u, Role::MenuItem, "Move to"), Some(HasPopup::Menu));
}

fn rest_on_the_button(u: &mut U) {
    let to = u.get_by_role_and_label(Role::Button, "Actions").rect().center();
    u.hover_at(to);
    u.hover_at(to + vec2(1.0, 0.0));
    u.frames(20);
}

#[test]
fn opened_by_hovering_it_leaves_the_focus_alone_until_a_key() {
    let mut u = user(|s| s.hover = true);
    u.tab_to("Actions");
    rest_on_the_button(&mut u);
    assert_eq!((at(&mut u).0, u.focused().as_deref()), (1, Some("Actions")));
    u.key(Key::Enter);
    is(&mut u, 1, "Rename", "");
    u.key(Key::Escape);
    assert_eq!((at(&mut u).0, u.focused().as_deref()), (0, Some("Actions")));
}

#[test]
fn a_group_and_its_radio_items_are_filtered() {
    let mut u = user(|s| s.hover = true);
    by_key(&mut u);
    let groups = |u: &U| u.query_all_by_role(Role::Group).filter(|n| n.accesskit_node().label().as_deref() == Some("Size")).count();
    assert_eq!((groups(&u), u.query_all_by_role(Role::MenuItemRadio).count()), (1, 2));
    u.type_text("large");
    is(&mut u, 1, "Large", "large");
    assert_eq!((groups(&u), u.query_all_by_role(Role::MenuItemRadio).count()), (1, 1));
    u.key(Key::Enter);
    assert_eq!(u.state().size, 1);
    by_key(&mut u);
    u.type_text("rename");
    assert_eq!(groups(&u), 0);
}

#[test]
fn the_app_can_match_in_its_own_way() {
    let mut u = user(|s| s.starts = true);
    by_mouse(&mut u);
    u.type_text("em");
    assert!(shown(&u).is_empty(), "{:?}", shown(&u));
    u.key(Key::Backspace);
    u.key(Key::Backspace);
    u.type_text("rem");
    is(&mut u, 1, "Remove", "rem");
}

#[test]
fn a_press_on_its_button_closes_it() {
    let mut u = user(|_| {});
    by_mouse(&mut u);
    u.type_text("rem");
    by_mouse(&mut u);
    assert_eq!(at(&mut u).0, 0);
    by_mouse(&mut u);
    is(&mut u, 1, "", "");
}

#[test]
fn it_works_in_a_dialog() {
    let mut u = user(|s| s.dialog = true);
    by_key(&mut u);
    u.type_text("rem");
    is(&mut u, 1, "Remove", "rem");
    u.key(Key::Escape);
    assert_eq!((at(&mut u).0, u.focused().as_deref()), (0, Some("Actions")), "the dialog stays open");
    by_key(&mut u);
    is(&mut u, 1, "Rename", "");
}

/// Keys, typing, the pointer and items that come and go, at random, against a model of what is
/// shown and current. `BISQUE_SEEDS` runs more rounds.
#[test]
fn random_use_matches_the_model() {
    let seeds = std::env::var("BISQUE_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(150);
    const NAMES: [&str; 5] = ["Rename", "Remove", "Délete", "Move to", "Wrap"];
    for seed in 1..=seeds {
        let mut x = seed * 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = |n: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % n
        };
        let mut u = user(|_| {});
        by_mouse(&mut u);
        let (mut query, mut current): (String, Option<&str>) = Default::default();
        let mut log = Vec::new();
        for _ in 0..25 {
            let list = |query: &str, s: &S| -> Vec<&'static str> {
                NAMES.into_iter().filter(|n| *n != s.gone && bisque_ui::core::collection::contains_words(n, query)).collect()
            };
            let usable = |query: &str, s: &S| list(query, s).into_iter().filter(|n| *n != s.disabled).collect::<Vec<_>>();
            match next(8) {
                0..=2 => {
                    let down = next(2) == 0;
                    log.push(if down { "down".into() } else { "up".to_owned() });
                    u.key(if down { Key::ArrowDown } else { Key::ArrowUp });
                    let items = usable(&query, u.state());
                    // The field is a place between the last item and the first.
                    let n = items.len() + 1;
                    let from = current.and_then(|c| items.iter().position(|i| *i == c)).map_or(0, |i| i + 1);
                    current = match (from + if down { 1 } else { n - 1 }) % n {
                        0 => None,
                        i => Some(items[i - 1]),
                    };
                }
                3 | 4 => {
                    let c = ["r", "e", "m", "o", "z"][next(5) as usize];
                    log.push(format!("type {c}"));
                    u.type_text(c);
                    query.push_str(c);
                    current = usable(&query, u.state()).first().copied();
                }
                5 => {
                    log.push("backspace".into());
                    u.key(Key::Backspace);
                    if query.pop().is_some() {
                        current = if query.is_empty() { None } else { usable(&query, u.state()).first().copied() };
                    }
                }
                6 => {
                    let items = list(&query, u.state());
                    // "Wrap" is a checkbox, and "Move to" would open on the way.
                    let items: Vec<_> = items.into_iter().filter(|i| !["Wrap", "Move to"].contains(i) && *i != u.state().disabled).collect();
                    if !items.is_empty() {
                        let name = items[next(items.len() as u64) as usize];
                        log.push(format!("over {name}"));
                        over(&mut u, name);
                        u.hover_at(pos2(590.0, 390.0));
                        current = None;
                    }
                }
                _ => {
                    // Not the current one: which neighbour takes over has its own tests.
                    let name = NAMES[next(3) as usize];
                    if Some(name) != current {
                        log.push(format!("disable {name}"));
                        u.state_mut().disabled = name;
                        u.settle();
                    }
                }
            }
            assert_eq!(at(&mut u), (1, current.unwrap_or_default().to_owned(), query.clone()), "seed {seed}: {log:?}");
            let rows: Vec<_> = list(&query, u.state()).into_iter().filter(|n| *n != "Wrap").collect();
            assert_eq!(shown(&u), rows, "seed {seed}: {log:?}");
        }
    }
}

/// A menubar whose first menu has a search field and a submenu.
fn bar_user() -> User<'static, ()> {
    let h = Harness::builder().with_size(vec2(600.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(
        |ui, _: &mut ()| {
            Menubar::new("Bar").show(ui, |ui, bar| {
                bar.menu(
                    ui,
                    "File",
                    false,
                    |ui, _| row(ui, "File"),
                    |ui, m| {
                        m.search(
                            ui,
                            |ui, e| ui.add(e.desired_width(110.0)),
                            |ui, m| {
                                if m.matches("Rename") {
                                    m.item(ui, "Rename", false, |ui, _| row(ui, "Rename"));
                                }
                                if m.matches("Move to") {
                                    m.submenu(
                                        ui,
                                        "Move to",
                                        false,
                                        |ui, _| row(ui, "Move to"),
                                        |ui, m| {
                                            m.item(ui, "Archive", false, |ui, _| row(ui, "Archive"));
                                        },
                                    );
                                }
                            },
                        )
                    },
                );
                for name in ["Edit", "View"] {
                    bar.menu(
                        ui,
                        name,
                        false,
                        |ui, _| row(ui, name),
                        |ui, m| {
                            m.item(ui, format!("{name} it"), false, |ui, _| row(ui, name));
                        },
                    );
                }
            });
        },
        (),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

#[test]
fn in_a_menubar_the_keys_across_change_menus_only_at_the_ends_of_the_text() {
    let mut u = bar_user();
    u.tab_to("File");
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Search"));
    u.type_text("re");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Search"), "the caret moved");
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Search"), "and back to the end");
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Edit it"));
    // Back, and from the start of the text to the menu before.
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Search"));
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("View it"));
}

#[test]
fn in_a_menubar_right_opens_a_submenu_and_goes_on_from_any_other_item() {
    let mut u = bar_user();
    u.tab_to("File");
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Archive"));
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowUp);
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Edit it"), "Rename has no submenu");
}

/// Screen readers draw a frame around them.
#[test]
fn a_group_and_the_list_say_where_they_are() {
    let h = Harness::builder().with_size(vec2(600.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, S { hover: true, ..S::default() });
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab_to("Actions");
    u.key(Key::Enter);
    u.settle();
    let (small, large, wrap) = (u.rect("Small"), u.rect("Large"), u.rect("Wrap"));
    let group = u.query_all_by_role(Role::Group).find(|n| n.accesskit_node().label().as_deref() == Some("Size")).expect("a group");
    let group = group.rect();
    assert!((group.top() - small.top()).abs() < 1.0 && (group.bottom() - large.bottom()).abs() < 1.0, "{group:?} around {small:?} {large:?}");
    let menus: Vec<_> = u.query_all_by_role(Role::Menu).map(|n| n.rect()).collect();
    assert!(!menus.is_empty() && menus.iter().all(|m| m.expand(1.0).contains_rect(small.union(wrap)) && m.height() < 380.0), "{menus:?}");
}
