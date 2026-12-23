//! Menus: the app opening and closing them, opening by hovering, vertical and disabled menubars,
//! tooltips on their buttons, one menu inside another's area, and small cases. Ported from Base UI
//! (`MenuRoot`, `MenuTrigger`, `Menubar`, `ContextMenu*`), Radix, React Aria, Ariakit and Zag.

use bisque_test::User;
use bisque_ui::core::hover::HoverConfig;
use bisque_ui::core::locale::Direction;
use bisque_ui::core::position::Placement;
use bisque_ui::{Button, ContextMenu, Locale, MenuButton, MenuParts, Menubar, Toolbar, Tooltip};
use egui::accesskit::{Action, Orientation, Role};
use egui::{pos2, vec2, Key, Modifiers, PointerButton, Pos2, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

type U<S> = User<'static, S>;

fn build<S: 'static>(scene: impl FnMut(&mut egui::Ui, &mut S) + 'static, s: S) -> U<S> {
    let h = Harness::builder().with_size(vec2(600.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn look(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new().inner_margin(5).show(ui, |ui| ui.label(text));
}

fn wide(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new().inner_margin(4).show(ui, |ui| {
        ui.set_width(110.0);
        ui.label(text)
    });
}

fn item(ui: &mut egui::Ui, m: &mut MenuParts, name: &str, chosen: &mut Vec<String>) {
    if m.item(ui, name, false, |ui, _| wide(ui, name)).chosen.is_some() {
        chosen.push(name.into());
    }
}

fn focused<S>(u: &U<S>) -> String {
    u.focused().unwrap_or_default()
}

fn menus<S>(u: &U<S>) -> usize {
    u.query_all_by_role(Role::Menu).count()
}

const FAR: Pos2 = pos2(590.0, 390.0);

// --- One button ------------------------------------------------------------------------------

#[derive(Default)]
struct S {
    open: bool,
    /// The app binds `open`.
    bound: bool,
    hover: Option<HoverConfig>,
    disabled: bool,
    more_disabled: bool,
    wrap: bool,
    tip: bool,
    in_toolbar: bool,
    focus_more: bool,
    keep_open: bool,
    chosen: Vec<String>,
}

fn button(ui: &mut egui::Ui, s: &mut S) {
    let S { open, bound, hover, disabled, more_disabled, wrap, tip, focus_more, keep_open, chosen, .. } = s;
    let mut state = *open;
    let mut b = MenuButton::new("File").disabled(*disabled).wrap(*wrap).keep_open(*keep_open);
    if *bound {
        b = b.open(&mut state);
    }
    if let Some(h) = *hover {
        b = b.open_on_hover(h);
    }
    let out = b.show(
        ui,
        |ui, _| look(ui, "File"),
        |ui, m| {
            for name in ["New", "Open"] {
                item(ui, m, name, chosen);
            }
            let more = m.submenu(
                ui,
                "More",
                *more_disabled,
                |ui, _| wide(ui, "More"),
                |ui, m| {
                    item(ui, m, "One", chosen);
                    item(ui, m, "Two", chosen);
                },
            );
            if std::mem::take(focus_more) {
                more.response.request_focus();
            }
            item(ui, m, "Élan", chosen);
            item(ui, m, "Save", chosen);
        },
    );
    if *tip {
        Tooltip::new("Things to do with files").show(ui.ctx(), &out.response, |ui, _| {
            ui.label("Things to do with files");
        });
    }
    *open = out.open;
    if *bound {
        assert_eq!(state, *open);
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.in_toolbar {
        Toolbar::new("Tools").show(ui, |ui| {
            Button::new("Before").show(ui, |ui, _| look(ui, "Before"));
            button(ui, s);
            Button::new("After").show(ui, |ui, _| look(ui, "After"));
        });
    } else {
        ui.horizontal(|ui| {
            Button::new("Before").show(ui, |ui, _| look(ui, "Before"));
            button(ui, s);
            Button::new("After").show(ui, |ui, _| look(ui, "After"));
        });
    }
}

fn user(f: impl FnOnce(&mut S)) -> U<S> {
    let mut s = S { wrap: true, ..S::default() };
    f(&mut s);
    build(scene, s)
}

fn file(u: &U<S>) -> Pos2 {
    u.get_by_role_and_label(Role::Button, "File").rect().center()
}

// Typing ...

#[test]
fn base_ui_a_search_ends_with_the_menu_and_after_a_pause() {
    let mut u = user(|_| {});
    u.tab_to("File");
    u.key(Key::Enter);
    u.type_text("o");
    assert_eq!(focused(&u), "Open");
    u.key(Key::Escape);
    u.key(Key::Enter);
    assert_eq!(focused(&u), "New");
    u.key(Key::Space);
    assert_eq!(u.state().chosen, ["New"], "Space chooses: no search is going on");
    // "n" then, after a pause, "s": Save, not nothing.
    u.key(Key::Enter);
    u.type_text("n");
    u.frames(70);
    u.type_text("s");
    assert_eq!(focused(&u), "Save");
}

#[test]
fn base_ui_letters_with_accents_are_found_with_and_without_them() {
    for typed in ["e", "é", "el", "ÉL"] {
        let mut u = user(|_| {});
        u.tab_to("File");
        u.key(Key::Enter);
        u.type_text(typed);
        assert_eq!(focused(&u), "Élan", "{typed}");
    }
}

#[test]
fn base_ui_up_in_a_menu_opened_by_the_mouse_starts_at_the_last_item() {
    for wrap in [true, false] {
        let mut u = user(|s| s.wrap = wrap);
        let at = file(&u);
        u.click_at(at);
        assert_eq!(focused(&u), "File");
        u.key(Key::ArrowUp);
        assert_eq!(focused(&u), "Save");
    }
}

// Submenus ...

fn hovered(u: &mut U<S>, name: &str) {
    let at = u.rect(name).center();
    u.hover_at(at);
    u.hover_at(at + vec2(1.0, 0.0));
}

#[test]
fn base_ui_escape_closes_a_submenu_opened_by_hovering_first() {
    let mut u = user(|_| {});
    let at = file(&u);
    u.click_at(at);
    hovered(&mut u, "More");
    u.frames(10);
    assert_eq!((menus(&u), focused(&u).as_str()), (2, "More"));
    u.key(Key::Escape);
    assert_eq!((menus(&u), focused(&u).as_str()), (1, "More"));
    u.key(Key::Escape);
    assert_eq!((menus(&u), focused(&u).as_str()), (0, "File"));
}

#[test]
fn base_ui_a_submenu_waits_the_same_time_while_the_pointer_moves_over_its_item() {
    let mut u = user(|_| {});
    let at = file(&u);
    u.click_at(at);
    let more = u.rect("More");
    let mut frames = 0;
    while menus(&u) == 1 {
        let x = more.left() + 20.0 + 5.0 * (frames % 10) as f32;
        let events = [egui::Event::PointerMoved(pos2(x, more.center().y))];
        u.harness().input_mut().events.extend(events);
        u.harness().step();
        frames += 1;
        assert!(frames < 20, "moving about must not put it off");
    }
    assert!(frames >= 6, "100 ms: {frames} frames");
    // Leaving before that: it does not open.
    let mut u = user(|_| {});
    let at = file(&u);
    u.click_at(at);
    let (more, open) = (u.rect("More").center(), u.rect("Open").center());
    for p in [more, more + vec2(1.0, 0.0), open] {
        u.harness().input_mut().events.push(egui::Event::PointerMoved(p));
        u.harness().step();
    }
    u.frames(20);
    assert_eq!((menus(&u), focused(&u).as_str()), (1, "Open"));
}

#[test]
fn radix_a_disabled_submenu_opens_by_no_way() {
    let mut u = user(|s| s.more_disabled = true);
    let at = file(&u);
    u.click_at(at);
    hovered(&mut u, "More");
    u.frames(20);
    assert_eq!(menus(&u), 1, "hovering");
    let at = u.rect("More").center();
    u.click_at(at);
    u.tap_at(at);
    assert_eq!(menus(&u), 1, "a click, a tap");
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    assert_eq!(focused(&u), "Élan", "the keys pass it");
    u.type_text("m");
    assert_eq!(focused(&u), "Élan");
}

#[test]
fn base_ui_focus_on_the_item_of_an_open_submenu_keeps_it_open() {
    let mut u = user(|_| {});
    u.tab_to("File");
    u.key(Key::Enter);
    u.type_text("m");
    u.key(Key::ArrowRight);
    assert_eq!(focused(&u), "One");
    u.state_mut().focus_more = true;
    u.settle();
    assert_eq!((menus(&u), focused(&u).as_str()), (2, "More"));
    u.key(Key::ArrowRight);
    assert_eq!(focused(&u), "One");
}

#[test]
fn a_press_on_a_disabled_item_leaves_the_keys_working() {
    for keys_first in [false, true] {
        let mut u = user(|s| s.more_disabled = true);
        let at = file(&u);
        u.click_at(at);
        if keys_first {
            u.key(Key::ArrowDown);
        }
        let at = u.rect("More").center();
        u.click_at(at);
        assert_eq!((menus(&u), focused(&u).as_str()), (1, if keys_first { "New" } else { "File" }));
        u.key(Key::ArrowDown);
        assert_eq!(focused(&u), if keys_first { "Open" } else { "New" });
    }
}

// Around it ...

#[test]
fn base_ui_a_menus_arrow_keys_leave_the_toolbar_around_it_alone() {
    let mut u = user(|s| s.in_toolbar = true);
    u.tab_to("Before");
    u.key(Key::ArrowRight);
    assert_eq!(focused(&u), "File");
    u.key(Key::Enter);
    for key in [Key::ArrowRight, Key::ArrowLeft, Key::ArrowDown, Key::End, Key::Home] {
        u.key(key);
        assert!(u.state().open, "{key:?}");
        assert!(["New", "Open", "Save"].contains(&focused(&u).as_str()), "{key:?}: {}", focused(&u));
    }
    u.key(Key::Escape);
    assert_eq!(focused(&u), "File");
    u.key(Key::ArrowRight);
    assert_eq!(focused(&u), "After", "and the toolbar's work again");
}

#[test]
fn radix_menus_close_when_the_window_loses_focus() {
    let mut u = user(|_| {});
    u.tab_to("File");
    u.key(Key::Enter);
    u.type_text("m");
    u.key(Key::ArrowRight);
    assert_eq!(menus(&u), 2);
    u.blur_window();
    assert_eq!((menus(&u), u.state().open), (0, false));
    u.focus_window();
    assert_eq!((menus(&u), focused(&u).as_str()), (0, "File"));
    u.key(Key::Enter);
    assert_eq!(focused(&u), "New");
}

#[test]
fn ariakit_a_tooltip_on_a_menu_button_leaves_when_the_menu_opens() {
    let tips = |u: &U<S>| u.query_all_by_role(Role::Tooltip).count();
    let mut u = user(|s| s.tip = true);
    let at = file(&u);
    u.hover_at(at);
    u.frames(60);
    assert_eq!(tips(&u), 1);
    u.click_at(at);
    assert_eq!((tips(&u), menus(&u)), (0, 1));
    u.hover_at(at + vec2(3.0, 0.0));
    u.frames(60);
    assert_eq!(tips(&u), 0, "moving on it doesn't bring it back");
    u.hover_at(FAR);
    u.hover_at(at);
    u.frames(60);
    assert_eq!((tips(&u), menus(&u)), (1, 1), "coming back does");
    u.click_at(at);
    u.click_at(at);
    assert_eq!((tips(&u), menus(&u)), (0, 1));
    // Clicked before it shows.
    let mut u = user(|s| s.tip = true);
    u.hover_at(at);
    u.click_at(at);
    u.frames(60);
    assert_eq!((tips(&u), menus(&u)), (0, 1));
    // The keyboard: on focus, not while it is open.
    let mut u = user(|s| s.tip = true);
    u.tab_to("File");
    u.frames(60);
    assert_eq!(tips(&u), 1);
    u.key(Key::Enter);
    assert_eq!((tips(&u), menus(&u)), (0, 1));
    u.key(Key::Escape);
    assert_eq!((menus(&u), focused(&u).as_str()), (0, "File"), "one Escape is enough");
}

// The app opens and closes it ...

#[test]
fn radix_the_app_can_open_and_close_it() {
    let mut u = user(|s| s.bound = true);
    u.tab_to("After");
    u.state_mut().open = true;
    u.settle();
    assert_eq!((menus(&u), focused(&u).as_str()), (1, "New"));
    u.state_mut().open = false;
    u.settle();
    assert_eq!((menus(&u), focused(&u).as_str()), (0, "After"), "back to what had the focus");
    // The user's own ways are told.
    let at = file(&u);
    u.click_at(at);
    assert!(u.state().open);
    u.key(Key::Escape);
    assert!(!u.state().open);
    u.tab_to("File");
    u.key(Key::Enter);
    u.key(Key::Enter);
    assert_eq!((u.state().open, u.state().chosen.as_slice()), (false, &["New".to_owned()][..]));
    // With a submenu open.
    u.key(Key::Enter);
    u.type_text("m");
    u.key(Key::ArrowRight);
    u.state_mut().open = false;
    u.settle();
    assert_eq!((menus(&u), focused(&u).as_str()), (0, "File"));
}

#[test]
fn react_spectrum_it_can_be_open_from_the_start_and_never_while_disabled() {
    let mut u = user(|s| (s.bound, s.open) = (true, true));
    assert_eq!((menus(&u), focused(&u).as_str()), (1, "New"));
    u.click_at(FAR);
    assert!(!u.state().open);
    let mut u = user(|s| (s.bound, s.open, s.disabled) = (true, true, true));
    assert_eq!((menus(&u), u.state().open), (0, false));
    u.state_mut().open = true;
    u.settle();
    assert_eq!((menus(&u), u.state().open), (0, false));
}

// Hovering ...

fn hover_user() -> U<S> {
    user(|s| s.hover = Some(HoverConfig::SUBMENU))
}

#[test]
fn base_ui_hovering_opens_it_and_leaving_closes_it() {
    let mut u = hover_user();
    let at = file(&u);
    u.hover_at(at);
    u.frames(3);
    assert_eq!(menus(&u), 0, "after a moment");
    u.frames(10);
    assert_eq!((menus(&u), focused(&u).as_str()), (1, ""), "and no focus moves");
    // Through the gap into the menu, on to its submenu.
    let rows = [u.rect("New"), u.rect("Open"), u.rect("More")];
    for k in 0..=4 {
        u.hover_at(at + (rows[0].center() - at) * (k as f32 / 4.0));
    }
    assert_eq!((menus(&u), focused(&u).as_str()), (1, "New"));
    hovered(&mut u, "More");
    u.frames(12);
    assert_eq!(menus(&u), 2);
    hovered(&mut u, "One");
    u.frames(12);
    assert_eq!((menus(&u), focused(&u).as_str()), (2, "One"));
    u.hover_at(FAR);
    u.frames(12);
    assert_eq!((menus(&u), focused(&u).as_str()), (0, ""), "the button does not take the focus");
}

#[test]
fn base_ui_leaving_gives_the_focus_back_to_what_had_it() {
    let mut u = hover_user();
    u.tab_to("After");
    let at = file(&u);
    u.hover_at(at);
    u.frames(12);
    assert_eq!((menus(&u), focused(&u).as_str()), (1, "After"));
    hovered(&mut u, "Open");
    assert_eq!(focused(&u), "Open");
    u.hover_at(FAR);
    u.frames(12);
    assert_eq!((menus(&u), focused(&u).as_str()), (0, "After"));
}

#[test]
fn base_ui_an_impatient_click_keeps_it_open_and_a_patient_one_closes_it() {
    // Soon after it opened by hovering, or before it could: the click was meant to open it.
    for wait in [2, 12, 30] {
        let mut u = hover_user();
        let at = file(&u);
        u.hover_at(at);
        u.frames(wait);
        u.click_at(at);
        assert_eq!(menus(&u), 1, "clicked after {wait} frames");
        u.hover_at(FAR);
        u.frames(20);
        assert_eq!(menus(&u), 1, "and leaving does not close it");
        u.click_at(at);
        assert_eq!(menus(&u), 0);
    }
    let mut u = hover_user();
    let at = file(&u);
    u.hover_at(at);
    u.frames(60);
    assert_eq!(menus(&u), 1);
    u.click_at(at);
    u.frames(30);
    assert_eq!(menus(&u), 0, "it stays closed under the pointer");
    u.hover_at(FAR);
    u.hover_at(at);
    u.frames(12);
    assert_eq!(menus(&u), 1, "coming back opens it again");
}

#[test]
fn a_menu_opened_by_click_or_key_stays_when_the_pointer_was_in_it_and_left() {
    for by_key in [false, true] {
        let mut u = hover_user();
        let at = file(&u);
        if by_key {
            u.tab_to("File");
            u.key(Key::Enter);
            u.hover_at(at);
        } else {
            u.click_at(at);
        }
        u.frames(40);
        hovered(&mut u, "Open");
        assert_eq!((menus(&u), focused(&u).as_str()), (1, "Open"));
        u.hover_at(FAR);
        u.frames(40);
        assert_eq!(menus(&u), 1, "by key: {by_key}");
    }
}

#[test]
fn base_ui_what_hovering_did_not_open_it_does_not_close() {
    let mut u = user(|s| (s.hover, s.bound) = (Some(HoverConfig::SUBMENU), true));
    let at = file(&u);
    // By key, with the pointer crossing it.
    u.tab_to("File");
    u.key(Key::Enter);
    u.hover_at(at);
    u.frames(12);
    u.hover_at(FAR);
    u.frames(12);
    assert_eq!((menus(&u), focused(&u).as_str()), (1, "New"));
    u.key(Key::Escape);
    // By the app.
    u.state_mut().open = true;
    u.settle();
    u.hover_at(at);
    u.hover_at(FAR);
    u.frames(12);
    assert_eq!(menus(&u), 1);
    u.key(Key::Escape);
    // By hovering, but the keys are in use in it.
    u.hover_at(at);
    u.frames(12);
    u.key(Key::ArrowDown);
    assert_eq!(focused(&u), "New");
    u.hover_at(FAR);
    u.frames(12);
    assert_eq!((menus(&u), focused(&u).as_str()), (1, "New"));
}

#[test]
fn base_ui_choosing_closes_a_hovered_menu_and_hovering_opens_it_again() {
    let mut u = hover_user();
    let at = file(&u);
    u.hover_at(at);
    u.frames(12);
    let new = u.rect("New").center();
    u.hover_at(new);
    u.click_at(new);
    assert_eq!((menus(&u), u.state().chosen.as_slice()), (0, &["New".to_owned()][..]));
    u.hover_at(FAR);
    u.hover_at(at);
    u.frames(12);
    assert_eq!(menus(&u), 1);
}

#[test]
fn ariakit_a_disabled_button_and_a_finger_open_nothing_by_hovering() {
    let mut u = user(|s| (s.hover, s.disabled) = (Some(HoverConfig::SUBMENU), true));
    let at = file(&u);
    u.hover_at(at);
    u.frames(20);
    assert_eq!(menus(&u), 0);
    let mut u = hover_user();
    u.touch_down(at);
    u.frames(12);
    assert_eq!(menus(&u), 0, "a finger that rests");
    u.touch_up(at);
    assert_eq!(menus(&u), 1, "a tap opens it");
    u.tap_at(at);
    assert_eq!(menus(&u), 0, "and closes it");
}

#[test]
fn base_ui_it_can_wait_before_it_closes() {
    let mut u = user(|s| s.hover = Some(HoverConfig { close_delay: 0.5, ..HoverConfig::SUBMENU }));
    let at = file(&u);
    u.hover_at(at);
    u.frames(12);
    u.hover_at(FAR);
    u.frames(12);
    assert_eq!(menus(&u), 1);
    u.frames(30);
    assert_eq!(menus(&u), 0);
}

// --- Context menus ----------------------------------------------------------------------------

#[derive(Default)]
struct C {
    open: bool,
    bound: bool,
    forbid: bool,
    inner_disabled: bool,
    outer: bool,
    button: bool,
    chosen: Vec<String>,
    rtl: bool,
}

fn areas(ui: &mut egui::Ui, s: &mut C) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    let C { open, bound, forbid, inner_disabled, outer, button, chosen, .. } = s;
    Button::new("Before").show(ui, |ui, _| look(ui, "Before"));
    let area = ui.scope_builder(egui::UiBuilder::new().sense(egui::Sense::hover()), |ui| {
        ui.set_min_size(vec2(300.0, 150.0));
        let target = Button::new("Row").show(ui, |ui, _| look(ui, "Row")).response;
        let mut state = *open;
        let mut c = ContextMenu::new("Row menu").disabled(*inner_disabled);
        if *bound {
            c = c.open(&mut state);
        }
        *open = c
            .show(&target, |ui, m| {
                item(ui, m, "Cut", chosen);
                item(ui, m, "Copy", chosen);
            })
            .open;
        if *forbid {
            *open = false;
        }
        if *button {
            MenuButton::new("Sort").show(ui, |ui, _| look(ui, "Sort"), |ui, m| item(ui, m, "By name", chosen));
        }
    });
    if *outer {
        ContextMenu::new("Page menu").show(&area.response, |ui, m| item(ui, m, "Reload", chosen));
    }
    Button::new("After").show(ui, |ui, _| look(ui, "After"));
}

fn right_click(u: &mut U<C>, at: Pos2) {
    u.press_at(at, PointerButton::Secondary);
    u.release_at(at, PointerButton::Secondary);
}

fn open_menus(u: &U<C>) -> Vec<String> {
    u.query_all_by_role(Role::Menu).filter_map(|n| n.accesskit_node().label()).collect()
}

#[test]
fn radix_only_the_inner_of_two_context_menus_opens() {
    let mut u = build(areas, C { outer: true, ..C::default() });
    let row = u.rect("Row").center();
    right_click(&mut u, row);
    assert_eq!(open_menus(&u), ["Row menu"]);
    u.key(Key::Escape);
    right_click(&mut u, row + vec2(150.0, 60.0));
    assert_eq!(open_menus(&u), ["Page menu"]);
    u.key(Key::Escape);
    u.touch_down(row);
    u.frames(60);
    assert_eq!(open_menus(&u), ["Row menu"], "a long press");
    u.touch_up(row);
    assert_eq!((open_menus(&u), u.state().chosen.len()), (vec!["Row menu".to_owned()], 0));
}

#[test]
fn radix_the_outer_context_menu_opens_where_the_inner_is_disabled() {
    let mut u = build(areas, C { outer: true, inner_disabled: true, ..C::default() });
    let row = u.rect("Row").center();
    right_click(&mut u, row);
    assert_eq!(open_menus(&u), ["Page menu"]);
    u.key(Key::Escape);
    u.touch_down(row);
    u.frames(60);
    assert_eq!(open_menus(&u), ["Page menu"], "a long press");
    u.touch_up(row);
    assert_eq!(open_menus(&u), ["Page menu"]);
}

#[test]
fn base_ui_a_menu_button_in_a_context_menus_area_is_its_own() {
    let mut u = build(areas, C { outer: true, button: true, ..C::default() });
    u.tab_to("Sort");
    u.key(Key::ArrowDown);
    assert_eq!((open_menus(&u), u.focused().as_deref()), (vec!["Sort".to_owned()], Some("By name")));
    u.key(Key::Escape);
    let at = u.rect("Sort").center();
    u.click_at(at);
    assert_eq!(open_menus(&u), ["Sort"]);
    u.key(Key::Escape);
    right_click(&mut u, at);
    assert_eq!(open_menus(&u), ["Page menu"]);
}

#[test]
fn base_ui_a_second_finger_ends_a_long_press() {
    let mut u = build(areas, C::default());
    let row = u.rect("Row").center();
    u.touch_down(row);
    u.frames(5);
    for phase in [egui::TouchPhase::Start, egui::TouchPhase::End] {
        let (device_id, id) = (egui::TouchDeviceId(1), egui::TouchId(2));
        u.harness().input_mut().events.push(egui::Event::Touch { device_id, id, phase, pos: row + vec2(20.0, 0.0), force: None });
        u.frames(3);
    }
    u.frames(60);
    assert_eq!(open_menus(&u), Vec::<String>::new());
    u.touch_up(row);
    u.touch_down(row);
    u.frames(60);
    assert_eq!(open_menus(&u), ["Row menu"], "the next one counts");
}

#[test]
fn base_ui_the_keys_in_a_context_menu() {
    for rtl in [false, true] {
        let mut u = build(areas, C { rtl, ..C::default() });
        let row = u.rect("Row").center();
        right_click(&mut u, row);
        u.key(Key::ArrowDown);
        for key in [Key::ArrowLeft, Key::ArrowRight] {
            u.key(key);
            assert_eq!((open_menus(&u).len(), u.focused().as_deref()), (1, Some("Cut")), "{key:?} rtl {rtl}");
        }
    }
    // Tab closes it and moves on from its target.
    for (shift, to) in [(false, "After"), (true, "Before")] {
        let mut u = build(areas, C::default());
        u.tab_to("Row");
        u.chord(Modifiers::SHIFT, Key::F10);
        assert_eq!(u.focused().as_deref(), Some("Cut"));
        if shift {
            u.shift_tab();
        } else {
            u.tab();
        }
        assert_eq!((open_menus(&u).len(), u.focused().as_deref()), (0, Some(to)));
    }
}

#[test]
fn react_aria_a_right_click_outside_closes_a_context_menu_and_inside_does_not() {
    let mut u = build(areas, C::default());
    let row = u.rect("Row").center();
    right_click(&mut u, row);
    let cut = u.rect("Cut").center();
    right_click(&mut u, cut);
    assert_eq!((open_menus(&u).len(), u.state().chosen.len()), (1, 0));
    right_click(&mut u, FAR);
    assert_eq!(open_menus(&u).len(), 0);
}

#[test]
fn radix_the_app_can_open_close_and_forbid_a_context_menu() {
    let mut u = build(areas, C { bound: true, ..C::default() });
    let row = u.rect("Row");
    right_click(&mut u, row.center());
    assert!(u.state().open);
    u.state_mut().open = false;
    u.settle();
    assert_eq!(open_menus(&u).len(), 0);
    u.tab_to("After");
    u.state_mut().open = true;
    u.settle();
    assert_eq!((open_menus(&u).len(), u.focused().as_deref()), (1, Some("Cut")));
    assert!(u.get_by_role(Role::Menu).rect().top() >= row.bottom(), "at its target");
    u.key(Key::Escape);
    assert_eq!((u.state().open, u.focused().as_deref()), (false, Some("After")));
    // One the app does not want: it is gone the next frame (`disabled` never opens it).
    u.state_mut().forbid = true;
    right_click(&mut u, row.center());
    assert_eq!(open_menus(&u).len(), 0);
}

// --- Menubars ---------------------------------------------------------------------------------

#[derive(Default)]
struct B {
    vertical: bool,
    disabled: bool,
    edit_disabled: bool,
    rtl: bool,
    open: Option<usize>,
    chosen: Vec<String>,
}

fn bar(ui: &mut egui::Ui, s: &mut B) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    Button::new("Before").show(ui, |ui, _| look(ui, "Before"));
    let B { vertical, disabled, edit_disabled, open, chosen, .. } = s;
    let mut m = Menubar::new("App").disabled(*disabled);
    if *vertical {
        m = m.vertical();
    }
    let show = |ui: &mut egui::Ui| {
        m.show(ui, |ui, b| {
            b.menu(
                ui,
                "File",
                false,
                |ui, _| look(ui, "File"),
                |ui, m| {
                    item(ui, m, "New", chosen);
                    m.submenu(ui, "Share", false, |ui, _| wide(ui, "Share"), |ui, m| item(ui, m, "Email", chosen));
                },
            );
            b.menu(
                ui,
                "Edit",
                *edit_disabled,
                |ui, _| look(ui, "Edit"),
                |ui, m| {
                    item(ui, m, "Undo", chosen);
                    item(ui, m, "Redo", chosen);
                },
            );
            b.menu(ui, "View", false, |ui, _| look(ui, "View"), |ui, m| item(ui, m, "Zoom", chosen));
        })
        .open
    };
    // In the middle, with room on both sides.
    let at = Rect::from_min_size(pos2(250.0, 60.0), vec2(200.0, 200.0));
    *open = ui.scope_builder(egui::UiBuilder::new().max_rect(at), show).inner;
    Button::new("After").show(ui, |ui, _| look(ui, "After"));
}

fn at_bar(u: &U<B>) -> (Option<usize>, String) {
    (u.state().open, focused(u))
}

fn on(open: impl Into<Option<usize>>, focus: &str) -> (Option<usize>, String) {
    (open.into(), focus.into())
}

#[test]
fn ariakit_the_arrow_keys_of_a_vertical_menubar() {
    for rtl in [false, true] {
        let (into, out) = if rtl { (Key::ArrowLeft, Key::ArrowRight) } else { (Key::ArrowRight, Key::ArrowLeft) };
        let mut u = build(bar, B { vertical: true, rtl, ..B::default() });
        assert_eq!(u.get_by_role(Role::MenuBar).accesskit_node().data().orientation(), Some(Orientation::Vertical));
        u.tab_to("File");
        u.key(out);
        assert_eq!(at_bar(&u), on(None, "File"));
        u.key(into);
        assert_eq!(at_bar(&u), on(0, "New"));
        u.key(Key::ArrowDown);
        assert_eq!(at_bar(&u), on(0, "Share"), "Up and Down are the menu's");
        u.key(into);
        assert_eq!(at_bar(&u), on(0, "Email"));
        u.key(into);
        assert_eq!(at_bar(&u), on(0, "Email"), "nothing further in");
        u.key(out);
        assert_eq!(at_bar(&u), on(0, "Share"), "one level at a time");
        u.key(out);
        assert_eq!(at_bar(&u), on(None, "File"));
        u.key(Key::ArrowDown);
        assert_eq!(at_bar(&u), on(None, "Edit"));
        u.key(Key::ArrowUp);
        u.key(Key::ArrowUp);
        assert_eq!(at_bar(&u), on(None, "View"), "round");
        u.key(Key::Home);
        assert_eq!(at_bar(&u), on(None, "File"));
        u.key(Key::End);
        u.key(Key::Enter);
        assert_eq!(at_bar(&u), on(2, "Zoom"));
        u.key(Key::Enter);
        assert_eq!((at_bar(&u), u.state().chosen.as_slice()), (on(None, "View"), &["Zoom".to_owned()][..]));
    }
}

#[test]
fn ariakit_the_menus_of_a_vertical_menubar_open_beside_it() {
    for rtl in [false, true] {
        let mut u = build(bar, B { vertical: true, rtl, ..B::default() });
        let (file, edit) = (u.rect("File"), u.rect("Edit"));
        assert!(edit.top() >= file.bottom() - 0.5, "{edit} under {file}");
        u.click_at(file.center());
        let menu = u.get_by_role(Role::Menu).rect();
        assert!(if rtl { menu.right() <= file.left() } else { menu.left() >= file.right() }, "{menu} beside {file}");
        assert!((menu.top() - file.top()).abs() < 1.0);
        // With one open, the pointer and the keys switch.
        u.hover_at(edit.center());
        u.hover_at(edit.center() + vec2(1.0, 0.0));
        assert_eq!(at_bar(&u), on(1, "Edit"));
        u.key(Key::ArrowDown);
        assert_eq!(at_bar(&u), on(2, "View"));
        u.click_at(FAR);
        assert_eq!(u.state().open, None);
    }
}

#[test]
fn base_ui_a_disabled_menubar_opens_nothing() {
    let mut u = build(bar, B { disabled: true, ..B::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!(focused(&u), "After");
    for name in ["File", "Edit", "View"] {
        let node = u.get_by_role_and_label(Role::MenuItem, name);
        assert!(node.accesskit_node().is_disabled(), "{name}");
        let at = u.rect(name).center();
        u.click_at(at);
        u.tap_at(at);
        assert_eq!(u.state().open, None, "{name}");
    }
    // Disabled while a menu is open: it closes.
    u.state_mut().disabled = false;
    u.settle();
    u.tab_to("File");
    u.key(Key::Enter);
    assert_eq!(u.state().open, Some(0));
    u.state_mut().disabled = true;
    u.settle();
    assert_eq!((u.state().open, menus(&u)), (None, 0));
}

#[test]
fn base_ui_fingers_on_a_menubar() {
    let mut u = build(bar, B::default());
    for _ in 0..2 {
        u.tap("File");
        assert_eq!(u.state().open, Some(0));
        u.tap("Share");
        assert_eq!(menus(&u), 2);
        u.tap_at(FAR);
        assert_eq!((u.state().open, menus(&u)), (None, 0), "one tap outside closes all");
    }
    u.tap("File");
    u.tap("Edit");
    assert_eq!((u.state().open, menus(&u)), (Some(1), 1), "a tap on another switches");
    u.tap("Undo");
    assert_eq!((u.state().open, u.state().chosen.as_slice()), (None, &["Undo".to_owned()][..]));
    u.tap("Edit");
    u.tap("Edit");
    assert_eq!(u.state().open, None, "a second tap closes it");
}

#[test]
fn base_ui_a_press_on_another_control_closes_the_menubars_menu_and_has_the_focus() {
    let mut u = build(bar, B::default());
    u.tab_to("File");
    u.key(Key::Enter);
    let after = u.rect("Before").center();
    u.click_at(after);
    assert_eq!(at_bar(&u), on(None, "Before"));
    u.at("File", Action::Expand);
    assert_eq!(u.state().open, Some(0));
}

#[test]
fn a_menu_button_can_be_placed_beside_and_still_opened_by_down() {
    let mut u = build(
        |ui, _: &mut ()| {
            MenuButton::new("File").placement(Placement::RIGHT_START, 4.0).show(
                ui,
                |ui, _| look(ui, "File"),
                |ui, m| {
                    m.item(ui, "New", false, |ui, _| wide(ui, "New"));
                },
            );
        },
        (),
    );
    u.tab_to("File");
    u.key(Key::ArrowDown);
    assert_eq!(focused(&u), "New");
    assert!(u.rect("New").left() >= u.rect("File").right());
}
