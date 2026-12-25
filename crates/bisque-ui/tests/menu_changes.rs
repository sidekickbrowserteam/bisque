//! Menus whose items come, go or change while they are open, menus longer than the window, and
//! dialogs opened from an item. Ported from Ariakit (`menu-items-change`, `menu-dialog`), Base UI
//! (`MenuRoot`, `MenuItem`) and Zag (`menu.e2e.ts`).

use bisque_test::User;
use bisque_ui::{Button, ContextMenu, Dialog, MenuButton, MenuParts};
use egui::accesskit::Role;
use egui::{Key, PointerButton};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    /// Names, and whether they are disabled.
    items: Vec<(String, bool)>,
    submenu: Vec<(String, bool)>,
    context: bool,
    dialog: bool,
    /// Space above the button, and a page wider than the window.
    top: f32,
    wide: bool,
    page: egui::Vec2,
    /// The button is in a modal dialog; or gone while the dialog of an item is open.
    in_dialog: Option<bool>,
    hides: bool,
    /// "Rename" keeps the menu open and shows its dialog from inside it; the dialog is an alert.
    nested: bool,
    alert: bool,
    chosen: Vec<String>,
    open: bool,
}

fn items(names: &[&str]) -> Vec<(String, bool)> {
    names.iter().map(|n| (n.trim_start_matches('-').to_owned(), n.starts_with('-'))).collect()
}

fn numbered(n: usize) -> Vec<(String, bool)> {
    (0..n).map(|i| (format!("Item {i}"), false)).collect()
}

fn row(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new().inner_margin(4).show(ui, |ui| {
        ui.set_width(150.0);
        ui.label(text)
    });
}

fn fill(ui: &mut egui::Ui, m: &mut MenuParts, items: &[(String, bool)], submenu: &[(String, bool)], chosen: &mut Vec<String>) {
    for (name, disabled) in items {
        if name == "More" {
            m.submenu(ui, "More", *disabled, |ui, _| row(ui, "More"), |ui, m| fill(ui, m, submenu, &[], chosen));
        } else if m.item(ui, name.as_str(), *disabled, |ui, _| row(ui, name)).chosen.is_some() {
            chosen.push(name.clone());
        }
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.wide {
        let out = egui::ScrollArea::both().show(ui, |ui| {
            ui.set_min_size(egui::vec2(2000.0, 2000.0));
            controls(ui, s);
        });
        s.page = out.state.clamped_offset();
    } else if let Some(mut open) = s.in_dialog {
        Dialog::new("Settings", &mut open).label("Settings").show(ui.ctx(), |ui, _| controls(ui, s));
        s.in_dialog = Some(open);
    } else {
        controls(ui, s);
    }
}

fn rename(ctx: &egui::Context, open: &mut bool, alert: bool) {
    let d = if alert { Dialog::alert("Rename file", open) } else { Dialog::new("Rename file", open) };
    d.show(ctx, |ui, d| {
        d.title(ui, "Rename file", |ui| row(ui, "Rename file"));
        d.description(ui, "Type a name.", |ui| row(ui, "Type a name."));
        for name in ["Save", "Cancel"] {
            Button::new(name).show(ui, |ui, _| row(ui, name));
        }
    });
}

fn controls(ui: &mut egui::Ui, s: &mut S) {
    ui.add_space(s.top);
    let S { items, submenu, context, dialog, chosen, open, nested, alert, hides, .. } = s;
    let before = chosen.len();
    let gone = *hides && *dialog;
    let target = Button::new("Before").show(ui, |ui, _| row(ui, "Before")).response;
    let menu = |ui: &mut egui::Ui, m: &mut MenuParts| {
        fill(ui, m, items, submenu, chosen);
        if chosen[before..].iter().any(|c| c == "Rename") {
            *dialog = true;
        }
        if *nested {
            rename(ui.ctx(), dialog, *alert);
        }
    };
    if *context {
        *open = ContextMenu::new("Edit").show(&target, menu).open;
    } else if gone {
        *open = false;
    } else {
        *open = MenuButton::new("Edit").keep_open(*nested).show(ui, |ui, _| row(ui, "Edit"), menu).open;
    }
    Button::new("After").show(ui, |ui, _| row(ui, "After"));
    if !*nested {
        rename(ui.ctx(), dialog, *alert);
    }
}

type U = User<'static, S>;

fn user(s: S) -> U {
    let h = Harness::builder().with_size(egui::vec2(500.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

/// Open by key, with the focus on the first item.
fn opened(names: &[&str]) -> U {
    let mut u = user(S { items: items(names), submenu: items(&["One", "Two"]), ..S::default() });
    u.tab_to("Edit");
    u.key(Key::Enter);
    assert!(u.state().open);
    u
}

fn set(u: &mut U, names: &[&str]) {
    u.state_mut().items = items(names);
    u.settle();
}

fn focused(u: &U) -> String {
    u.focused().unwrap_or_default()
}

// --- Items that change ------------------------------------------------------------------------

#[test]
fn ariakit_focus_stays_on_its_item_when_others_come_go_and_change() {
    for (now, name) in [
        (&["New", "Cut", "Copy", "Paste"][..], "one more at the top"),
        (&["Copy", "Paste"][..], "the first is gone"),
        (&["-Cut", "Copy", "Paste"][..], "the first is disabled"),
        (&["Paste", "Copy", "Cut"][..], "turned round"),
    ] {
        let mut u = opened(&["Cut", "Copy", "Paste"]);
        u.key(Key::ArrowDown);
        set(&mut u, now);
        assert_eq!(focused(&u), "Copy", "{name}");
        u.key(Key::Enter);
        assert_eq!(u.state().chosen, ["Copy"], "{name}");
    }
    // The first one is enabled again.
    let mut u = opened(&["-Cut", "Copy", "Paste"]);
    assert_eq!(focused(&u), "Copy");
    set(&mut u, &["Cut", "Copy", "Paste"]);
    assert_eq!(focused(&u), "Copy");
    u.key(Key::ArrowUp);
    assert_eq!(focused(&u), "Cut");
}

#[test]
fn ariakit_when_the_focused_item_goes_or_is_disabled_another_takes_the_focus() {
    for (from, now, to) in [
        (1, &["Cut", "Paste"][..], "Paste"),
        (1, &["Cut", "-Copy", "Paste"][..], "Paste"),
        (2, &["Cut", "Copy"][..], "Copy"),
        (0, &["-Cut", "Copy", "Paste"][..], "Copy"),
        (1, &["Bold", "Italic"][..], "Italic"),
    ] {
        let mut u = opened(&["Cut", "Copy", "Paste"]);
        for _ in 0..from {
            u.key(Key::ArrowDown);
        }
        set(&mut u, now);
        assert!(u.state().open, "{now:?}");
        assert_eq!(focused(&u), to, "{now:?}");
        u.key(Key::Enter);
        assert_eq!(u.state().chosen, [to], "the keys go on working");
    }
}

#[test]
fn an_item_that_just_got_the_focus_can_go_or_be_disabled_at_once() {
    for now in [&["-Cut", "Copy"][..], &["Copy"][..], &["-New", "-Cut", "Copy"][..]] {
        let mut u = opened(&["-Loading"]);
        set(&mut u, &["Cut", "Copy"]);
        set(&mut u, now);
        assert_eq!(focused(&u), "Copy", "{now:?}");
        // On the very next frame.
        let mut u = opened(&["-Loading"]);
        u.state_mut().items = items(&["Cut", "Copy"]);
        while focused(&u) != "Cut" {
            u.harness().step();
        }
        set(&mut u, now);
        assert_eq!(focused(&u), "Copy", "{now:?}, a frame later");
    }
}

#[test]
fn the_keys_work_at_once_after_the_current_item_moved_or_was_replaced() {
    for now in [&["Copy"][..], &["Paste"][..]] {
        let mut u = opened(&["Cut", "Copy"]);
        u.key(Key::ArrowDown);
        set(&mut u, now);
        u.key(Key::ArrowUp);
        assert_eq!(focused(&u), now[0], "around, not out of the menu");
    }
    // What was waited for is there: the menu keeps its size, nothing else asks for a frame.
    let mut u = opened(&["-Loading"]);
    set(&mut u, &["Loading"]);
    assert_eq!(focused(&u), "Loading");
    u.key(Key::ArrowUp);
    assert_eq!(focused(&u), "Loading");
}

/// The same when the menu keeps its size: one whose size changes is laid out again before it is seen,
/// which would hide it. The arrow comes around to the same item, so egui's own arrows would win.
#[test]
fn the_keys_work_at_once_after_the_only_item_changed_places() {
    let mut u = opened(&["-One", "Two"]);
    assert_eq!(focused(&u), "Two");
    set(&mut u, &["Two", "-One"]);
    u.key(Key::ArrowUp);
    assert_eq!(focused(&u), "Two", "around, not out of the menu");
}

/// Whatever gives an item the focus, it is drawn with it before all is still.
#[test]
fn the_item_that_gets_the_focus_is_drawn_with_it() {
    type Drawn = (Vec<(String, bool)>, Vec<String>);
    let cases: [(&[&str], &[&str]); 3] = [(&["-Loading"], &["Loading"]), (&["-One", "Two"], &["Two", "-One"]), (&["Cut", "Copy"], &["Copy", "Cut"])];
    for (first, then) in cases {
        let scene = |ui: &mut egui::Ui, (items, lit): &mut Drawn| {
            lit.clear();
            let list = |ui: &mut egui::Ui, m: &mut MenuParts| {
                for (name, disabled) in items.iter() {
                    m.item(ui, name.as_str(), *disabled, |ui, st| {
                        row(ui, name);
                        if st.highlighted {
                            lit.push(name.clone());
                        }
                    });
                }
            };
            MenuButton::new("Edit").show(ui, |ui, _| row(ui, "Edit"), list);
        };
        let h = Harness::builder().with_size(egui::vec2(500.0, 400.0)).build_ui_state(scene, (items(first), vec![]));
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        u.settle();
        u.tab_to("Edit");
        u.key(Key::Enter);
        u.key(Key::End);
        u.state_mut().0 = items(then);
        u.settle();
        let focused = u.focused().unwrap_or_default();
        assert!(then.contains(&focused.as_str()), "{focused}");
        assert_eq!(u.state().1, [focused], "{first:?} to {then:?}");
    }
}

#[test]
fn typing_passes_a_disabled_item_to_the_next_that_fits() {
    let mut u = opened(&["Cut", "-Paste", "Print"]);
    u.type_text("p");
    assert_eq!(focused(&u), "Print");
}

#[test]
fn focus_that_went_elsewhere_is_not_pulled_back() {
    let mut u = opened(&["Cut", "Copy"]);
    u.tab();
    assert_eq!((focused(&u).as_str(), u.state().open), ("After", false));
    set(&mut u, &["Copy"]);
    assert_eq!(focused(&u), "After");
}

#[test]
fn ariakit_the_first_item_that_arrives_gets_the_focus() {
    for start in [&[][..], &["-Loading"][..]] {
        let mut u = opened(start);
        set(&mut u, &["Cut", "Copy"]);
        assert_eq!(focused(&u), "Cut", "opened with {start:?}");
        u.key(Key::ArrowDown);
        assert_eq!(focused(&u), "Copy");
    }
    // All gone, and back.
    let mut u = opened(&["Cut", "Copy"]);
    set(&mut u, &[]);
    assert!(u.state().open);
    set(&mut u, &["Bold", "Italic"]);
    assert_eq!(focused(&u), "Bold");
}

#[test]
fn an_empty_menu_can_be_left() {
    for (key, to) in [(Key::Escape, "Edit"), (Key::Tab, "After")] {
        for emptied in [false, true] {
            let mut u = opened(if emptied { &["Cut"] } else { &[] });
            set(&mut u, &[]);
            u.key(key);
            assert_eq!((u.state().open, focused(&u).as_str()), (false, to), "{key:?} {emptied}");
        }
    }
}

#[test]
fn ariakit_a_submenu_keeps_the_focus_when_its_parent_changes() {
    let mut u = opened(&["Cut", "More"]);
    u.key(Key::End);
    u.key(Key::ArrowRight);
    u.key(Key::ArrowDown);
    assert_eq!(focused(&u), "Two");
    set(&mut u, &["New", "Cut", "More"]);
    assert_eq!(focused(&u), "Two");
    u.state_mut().submenu = items(&["One"]);
    u.settle();
    assert_eq!(focused(&u), "One");
    // Its own item goes: the submenu with it, the parent takes over.
    set(&mut u, &["New", "Cut"]);
    assert_eq!(focused(&u), "Cut");
    u.key(Key::ArrowUp);
    assert_eq!(focused(&u), "New");
}

#[test]
fn a_context_menu_whose_items_change_keeps_a_focus_too() {
    let mut u = user(S { items: items(&["Cut", "Copy"]), context: true, ..S::default() });
    u.tab_to("Before");
    u.chord(egui::Modifiers::SHIFT, Key::F10);
    assert_eq!(focused(&u), "Cut");
    set(&mut u, &["Copy", "Paste"]);
    assert_eq!(focused(&u), "Copy");
    u.key(Key::Escape);
    assert_eq!(focused(&u), "Before");
}

// --- Longer than the window -------------------------------------------------------------------

#[test]
fn zag_every_item_of_a_long_menu_can_be_reached_and_seen() {
    let mut u = user(S { items: numbered(60), ..S::default() });
    u.tab_to("Edit");
    u.key(Key::ArrowUp);
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(500.0, 400.0));
    let seen = |u: &U| {
        let name = focused(u);
        let r = u.rect(&name);
        assert!(window.expand(0.5).contains_rect(r), "{name} at {r}");
        name
    };
    assert_eq!(seen(&u), "Item 59");
    assert!(window.expand(0.5).contains_rect(u.get_by_role(Role::Menu).rect()), "the menu fits");
    u.key(Key::Home);
    assert_eq!(seen(&u), "Item 0");
    for i in 1..60 {
        u.key(Key::ArrowDown);
        assert_eq!(seen(&u), format!("Item {i}"));
    }
    u.type_slowly("item");
    u.key(Key::Space);
    u.type_slowly("30");
    assert_eq!(seen(&u), "Item 30");
    u.key(Key::Enter);
    assert_eq!(u.state().chosen, ["Item 30"]);
}

#[test]
fn zag_scrolling_by_key_under_a_resting_pointer_keeps_the_keys_item() {
    let mut u = user(S { items: numbered(60), ..S::default() });
    let edit = u.rect("Edit").center();
    u.click_at(edit);
    let at = u.rect("Item 3").center();
    u.hover_at(at);
    u.hover_at(at + egui::vec2(1.0, 0.0));
    assert_eq!(focused(&u), "Item 3");
    u.key(Key::End);
    assert_eq!(focused(&u), "Item 59");
    u.hover_at(at);
    assert_ne!(focused(&u), "Item 59", "the pointer moved again");
}

#[test]
fn a_long_menu_scrolls_with_the_wheel() {
    let mut u = user(S { items: numbered(60), ..S::default() });
    let edit = u.rect("Edit").center();
    u.click_at(edit);
    let at = u.get_by_role(Role::Menu).rect().center();
    for _ in 0..40 {
        u.wheel_at(at, egui::vec2(0.0, -200.0));
    }
    let r = u.rect("Item 59");
    assert!(r.bottom() <= 400.5, "{r}");
    u.click_at(r.center());
    assert_eq!(u.state().chosen, ["Item 59"]);
}

#[test]
fn zag_a_long_menu_is_as_high_as_the_room_beside_its_button() {
    // More room below, then above. It never covers the button: the press that opens it would end
    // on an item.
    for (top, below) in [(60.0, true), (250.0, false)] {
        let mut u = user(S { items: numbered(60), top, ..S::default() });
        let edit = u.rect("Edit");
        u.press_at(edit.center(), PointerButton::Primary);
        let menu = u.get_by_role(Role::Menu).rect();
        assert!(!menu.intersects(edit) && menu.top() >= 4.5 && menu.bottom() <= 395.5, "{menu} by {edit}");
        assert!(menu.height() > 200.0, "it uses the room: {menu}");
        let beside = menu.left() >= edit.right();
        assert!(beside || (menu.top() > edit.bottom()) == below, "{menu} by {edit}");
        u.release_at(edit.center(), PointerButton::Primary);
        assert!(u.state().open && u.state().chosen.is_empty());
        // A smaller window: it still fits.
        u.harness().set_size(egui::vec2(500.0, 330.0));
        u.settle();
        let menu = u.get_by_role(Role::Menu).rect();
        assert!(menu.top() >= 4.5 && menu.bottom() <= 325.5, "{menu}");
    }
}

#[test]
fn a_long_menu_without_room_beside_its_button_does_not_cover_it() {
    for (top, below) in [(60.0, true), (250.0, false)] {
        let mut u = user(S { items: numbered(60), top, ..S::default() });
        u.harness().set_size(egui::vec2(190.0, 400.0));
        u.settle();
        u.tab_to("Edit");
        u.key(Key::Enter);
        let (edit, menu) = (u.rect("Edit"), u.get_by_role(Role::Menu).rect());
        assert!(!menu.intersects(edit) && menu.top() >= 4.5 && menu.bottom() <= 395.5, "{menu} by {edit}");
        assert_eq!(menu.top() > edit.bottom(), below, "where there is more room");
    }
}

#[test]
fn a_long_context_menu_fits_the_window() {
    let mut u = user(S { items: numbered(60), context: true, top: 180.0, ..S::default() });
    let at = u.rect("Before").center();
    u.press_at(at, PointerButton::Secondary);
    u.release_at(at, PointerButton::Secondary);
    let menu = u.get_by_role(Role::Menu).rect();
    assert!(menu.top() >= 4.5 && menu.bottom() <= 395.5, "{menu}");
    u.key(Key::ArrowUp);
    let r = u.rect("Item 59");
    assert!((focused(&u).as_str(), menu.expand(0.5).contains_rect(r)) == ("Item 59", true), "{r} in {menu}");
}

#[test]
fn a_menu_that_grows_past_the_room_starts_to_scroll_with_its_item_in_view() {
    let mut u = user(S { items: numbered(3), ..S::default() });
    u.tab_to("Edit");
    u.key(Key::ArrowUp);
    u.state_mut().items = numbered(60);
    u.settle();
    assert_eq!(focused(&u), "Item 2");
    assert!(u.get_by_role(Role::Menu).rect().bottom() <= 395.5);
    u.state_mut().items = numbered(2);
    u.settle();
    assert_eq!(focused(&u), "Item 1");
    assert!(u.get_by_role(Role::Menu).rect().height() < 80.0, "and short again");
}

#[test]
fn the_page_below_stays_where_it_is_while_a_menu_scrolls() {
    let mut u = user(S { items: numbered(60), wide: true, ..S::default() });
    u.tab_to("Edit");
    u.key(Key::Enter);
    for key in [Key::End, Key::Home, Key::ArrowUp, Key::ArrowDown] {
        u.key(key);
        u.frames(20);
        assert_eq!(u.state().page, egui::Vec2::ZERO, "{key:?}");
    }
    let at = u.get_by_role(Role::Menu).rect().center();
    for _ in 0..40 {
        u.wheel_at(at, egui::vec2(0.0, -200.0));
    }
    assert_eq!(u.state().page, egui::Vec2::ZERO, "not when it reaches its end either");
}

#[test]
fn a_submenu_far_down_a_long_menu_opens_beside_its_item() {
    let mut u = user(S { items: numbered(60), submenu: items(&["One", "Two"]), ..S::default() });
    u.state_mut().items.push(("More".into(), false));
    u.tab_to("Edit");
    u.key(Key::ArrowUp);
    u.frames(30);
    u.key(Key::ArrowRight);
    assert_eq!(focused(&u), "One");
    let (one, more) = (u.rect("One"), u.rect("More"));
    assert!(one.left() >= more.right() - 1.0 && one.bottom() <= 400.0, "{one} by {more}");
    u.key(Key::ArrowLeft);
    assert_eq!((focused(&u).as_str(), u.state().open), ("More", true));
}

#[test]
fn a_short_menu_does_not_scroll() {
    let mut u = opened(&["Cut", "Copy"]);
    let r = u.rect("Cut");
    u.wheel_at(r.center(), egui::vec2(0.0, -200.0));
    assert_eq!(u.rect("Cut"), r);
}

// --- A dialog from an item --------------------------------------------------------------------

#[test]
fn ariakit_a_dialog_opened_by_an_item_takes_the_focus_and_gives_it_back() {
    for how in ["key", "click", "drag"] {
        let mut u = user(S { items: items(&["Cut", "Rename"]), ..S::default() });
        match how {
            "key" => {
                u.tab_to("Edit");
                u.key(Key::ArrowUp);
                u.key(Key::Enter);
            }
            "click" => {
                let edit = u.rect("Edit").center();
                u.click_at(edit);
                let at = u.rect("Rename").center();
                u.click_at(at);
            }
            _ => {
                let edit = u.rect("Edit").center();
                u.press_at(edit, PointerButton::Primary);
                let at = u.rect("Rename").center();
                u.hover_at(at);
                u.release_at(at, PointerButton::Primary);
            }
        }
        assert!(u.state().dialog && !u.state().open, "{how}");
        assert_eq!(focused(&u), "Save", "{how}");
        u.key(Key::Escape);
        assert!(!u.state().dialog, "{how}");
        assert_eq!(focused(&u), "Edit", "{how}");
        // Again and again.
        u.key(Key::ArrowUp);
        u.key(Key::Enter);
        assert_eq!((u.state().dialog, focused(&u).as_str()), (true, "Save"), "{how}: twice");
    }
}

#[test]
fn base_ui_an_alert_dialog_opened_by_a_screen_reader_gives_the_focus_back() {
    let mut u = user(S { items: items(&["Cut", "Rename"]), alert: true, ..S::default() });
    u.at("Edit", egui::accesskit::Action::Click);
    u.at("Rename", egui::accesskit::Action::Click);
    assert!(u.state().dialog && !u.state().open);
    assert_eq!(focused(&u), "Save");
    u.key(Key::Escape);
    assert_eq!((u.state().dialog, focused(&u).as_str()), (false, "Edit"));
}

#[test]
fn base_ui_a_dialog_keeps_the_focus_when_the_menus_button_goes() {
    let mut u = user(S { items: items(&["Cut", "Rename"]), hides: true, ..S::default() });
    u.tab_to("Edit");
    u.key(Key::ArrowUp);
    u.key(Key::Enter);
    assert_eq!(focused(&u), "Save");
    u.tab();
    assert_eq!(focused(&u), "Cancel");
    u.key(Key::Escape);
    assert!(!u.state().dialog && !u.state().open);
    // The button is back, and works.
    u.tab_to("Edit");
    u.key(Key::Enter);
    assert_eq!(focused(&u), "Cut");
}

#[test]
fn base_ui_a_dialog_inside_an_open_menu_holds_the_focus_and_gives_it_back_to_its_item() {
    for alert in [false, true] {
        let mut u = user(S { items: items(&["Cut", "Rename"]), nested: true, alert, ..S::default() });
        u.tab_to("Edit");
        u.key(Key::ArrowUp);
        u.key(Key::Enter);
        assert_eq!((u.state().dialog, u.state().open, focused(&u).as_str()), (true, true, "Save"));
        u.shift_tab();
        assert_eq!((u.state().dialog, u.state().open, focused(&u).as_str()), (true, true, "Cancel"), "Shift+Tab goes round in it");
        // The pointer wandering over the menu below changes nothing.
        let cut = u.rect("Cut").center();
        u.hover_at(cut);
        u.hover_at(cut + egui::vec2(2.0, 0.0));
        assert_eq!((u.state().dialog, focused(&u).as_str()), (true, "Cancel"));
        // An item that goes meanwhile takes nothing away either.
        set(&mut u, &["Rename"]);
        assert_eq!(focused(&u), "Cancel");
        u.key(Key::Escape);
        assert_eq!((u.state().dialog, u.state().open, focused(&u).as_str()), (false, true, "Rename"), "one at a time");
        u.key(Key::Escape);
        assert_eq!((u.state().open, focused(&u).as_str()), (false, "Edit"));
    }
}

#[test]
fn a_press_outside_a_dialog_inside_a_menu_closes_the_dialog_only() {
    let mut u = user(S { items: items(&["Cut", "Rename"]), nested: true, ..S::default() });
    u.tab_to("Edit");
    u.key(Key::ArrowUp);
    u.key(Key::Enter);
    u.click_at(egui::pos2(490.0, 390.0));
    assert_eq!((u.state().dialog, u.state().open, focused(&u).as_str()), (false, true, "Rename"));
}

#[test]
fn a_popups_controls_are_not_items_of_the_toolbar_it_is_shown_from() {
    let h = Harness::builder().with_size(egui::vec2(500.0, 400.0)).build_ui_state(
        |ui, open: &mut bool| {
            bisque_ui::Toolbar::new("Tools").show(ui, |ui| {
                if Button::new("Color").show(ui, |ui, _| row(ui, "Color")).pressed.is_some() {
                    *open = true;
                }
                rename(ui.ctx(), open, false);
                Button::new("Bold").show(ui, |ui, _| row(ui, "Bold"));
            });
        },
        false,
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u.tab_to("Color");
    u.key(Key::Enter);
    assert_eq!(u.focused().as_deref(), Some("Save"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Save"), "the toolbar's arrows are not for it");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Cancel"));
    u.key(Key::Escape);
    assert_eq!(u.focused().as_deref(), Some("Color"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Bold"));
}

// --- In a dialog ------------------------------------------------------------------------------

#[test]
fn ariakit_a_menu_in_a_dialog_closes_before_the_dialog() {
    let mut u = user(S { items: items(&["Cut", "Copy"]), in_dialog: Some(true), ..S::default() });
    u.tab_to("Edit");
    for close in ["escape", "press", "tap", "choose"] {
        u.tab_to("Edit");
        u.key(Key::Enter);
        assert_eq!((u.state().open, focused(&u).as_str()), (true, "Cut"), "{close}");
        let beside = u.rect("Before").center();
        match close {
            "escape" => u.key(Key::Escape),
            "press" => u.click_at(beside),
            "tap" => u.tap_at(beside),
            _ => u.key(Key::Enter),
        }
        assert_eq!((u.state().open, u.state().in_dialog), (false, Some(true)), "{close}");
    }
    u.tab_to("Edit");
    u.key(Key::Enter);
    u.click_at(egui::pos2(490.0, 390.0));
    assert!(!u.state().open, "outside of both");
    u.key(Key::Escape);
    assert_eq!(u.state().in_dialog, Some(false));
}

// --- Partly in view ---------------------------------------------------------------------------

#[test]
fn ariakit_hovering_a_partly_visible_item_does_not_scroll_the_menu() {
    let mut u = user(S { items: numbered(60), ..S::default() });
    let edit = u.rect("Edit").center();
    u.click_at(edit);
    let menu = u.get_by_role(Role::Menu).rect();
    u.wheel_at(menu.center(), egui::vec2(0.0, -10.0));
    u.frames(20);
    let cut = (0..60).map(|i| format!("Item {i}")).find(|n| u.rect(n).bottom() > menu.bottom() + 1.0).unwrap();
    assert!(u.rect(&cut).top() < menu.bottom() - 4.0, "partly in view");
    let was = u.rect(&cut);
    let at = egui::pos2(was.center().x, (was.top() + menu.bottom().min(395.0)) / 2.0);
    u.hover_at(at);
    u.hover_at(at + egui::vec2(2.0, 0.0));
    u.frames(20);
    assert_eq!((focused(&u), u.rect(&cut)), (cut.clone(), was));
}

#[test]
fn ariakit_choosing_or_leaving_with_the_pointer_does_not_scroll_the_page() {
    for choose in [true, false] {
        let mut u = user(S { items: items(&["Cut", "Copy"]), wide: true, top: 60.0, ..S::default() });
        // The button is half out of view.
        let y = u.rect("Edit").center().y;
        u.wheel_at(egui::pos2(400.0, 300.0), egui::vec2(0.0, -y));
        u.frames(20);
        let page = u.state().page;
        assert!(page.y > 0.0);
        let edit = u.rect("Edit");
        u.click_at(egui::pos2(edit.center().x, edit.bottom() - 3.0));
        assert!(u.state().open);
        let at = if choose { u.rect("Cut").center() } else { egui::pos2(450.0, 350.0) };
        u.click_at(at);
        u.frames(20);
        assert_eq!((u.state().open, u.state().page), (false, page));
        assert_eq!(u.state().chosen.len(), usize::from(choose));
    }
}

// --- Everything at once -----------------------------------------------------------------------

#[test]
fn random_changes_never_lose_the_focus() {
    for seed in 0..200u32 {
        let mut x = seed.wrapping_mul(2_654_435_761) | 1;
        let mut next = |n: u32| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x % n
        };
        let mut u = user(S { items: numbered(5), ..S::default() });
        u.tab_to("Edit");
        u.key(Key::Enter);
        for step in 0..25 {
            let was = focused(&u);
            let had = u.state().items.clone();
            if next(2) == 0 {
                let len = next(30);
                let list: Vec<_> = (0..len).map(|_| (format!("Item {}", next(40)), next(4) == 0)).collect();
                let mut seen = std::collections::HashSet::new();
                u.state_mut().items = list.into_iter().filter(|(n, _)| seen.insert(n.clone())).collect();
                u.settle();
                if u.state().items.contains(&(was.clone(), false)) {
                    assert_eq!(focused(&u), was, "seed {seed} step {step}: it is still there");
                }
            } else {
                u.key([Key::ArrowDown, Key::ArrowUp, Key::Home, Key::End][next(4) as usize]);
            }
            let now = focused(&u);
            let usable = u.state().items.iter().any(|i| !i.1);
            assert!(u.state().open, "seed {seed} step {step}");
            assert!(
                if usable { u.state().items.contains(&(now.clone(), false)) } else { now == "Edit" },
                "seed {seed} step {step}: from {was:?} of {had:?} on {now:?} of {:?}",
                u.state().items
            );
        }
        u.key(Key::Escape);
        assert_eq!((u.state().open, focused(&u).as_str()), (false, "Edit"), "seed {seed}");
    }
}
