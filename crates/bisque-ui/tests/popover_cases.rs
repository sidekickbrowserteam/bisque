//! Popover: the reference tests that `tests/dialog.rs` and `tests/battle_overlay.rs` don't cover:
//! what is nested in one (menus, comboboxes, popovers, tooltips), one that is alone on the page,
//! one the app opens. Base UI (`PopoverRoot`, `PopoverTrigger`), Radix, React Aria and Ariakit.

use bisque_test::User;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Button, Combobox, Dialog, MenuButton, ScrollArea, Tooltip};
use egui::accesskit::Role;
use egui::{pos2, vec2, Key, PointerButton, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

type U = User<'static, S>;

#[derive(Default)]
struct S {
    open: bool,
    inner: bool,
    dialog: bool,
    disabled: bool,
    /// Nothing but the popover's trigger is on the page.
    alone: bool,
    /// The popover's trigger isn't there.
    no_trigger: bool,
    modal: bool,
    /// The popover in the popover is modal.
    inner_modal: bool,
    /// Its first button has a tooltip.
    tip: bool,
    /// In a page that scrolls, below its end.
    below: bool,
    fruit: Option<usize>,
    chosen: usize,
    pressed: Vec<&'static str>,
    /// The app moves the focus to "Before".
    to_page: bool,
}

fn look(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new().inner_margin(5).show(ui, |ui| ui.label(text));
}

fn button(ui: &mut egui::Ui, s: &mut S, text: &'static str) -> egui::Response {
    let out = Button::new(text).show(ui, |ui, _| look(ui, text));
    if out.pressed.is_some() {
        s.pressed.push(text);
    }
    out.response
}

fn content(ui: &mut egui::Ui, s: &mut S) {
    let first = button(ui, s, "First");
    Tooltip::new("A tip").disabled(!s.tip).show(ui.ctx(), &first, |ui, _| {
        ui.label("A tip");
    });
    if s.alone {
        return;
    }
    let chosen = &mut s.chosen;
    MenuButton::new("Menu").show(
        ui,
        |ui, _| look(ui, "Menu"),
        |ui, m| {
            for name in ["Cut", "Copy"] {
                *chosen += usize::from(m.item(ui, name, false, |ui, _| look(ui, name)).chosen.is_some());
            }
        },
    );
    let items = [(0, "Apple"), (1, "Banana")].map(|(i, name)| bisque_ui::Item::new(i, name));
    Combobox::new("Fruit", &items, &mut s.fruit).show(ui, &mut Wireframe);
    let more = Button::new("More").show(ui, |ui, _| look(ui, "More"));
    if more.pressed.is_some() {
        s.inner = !s.inner;
    }
    let mut inner = s.inner;
    Dialog::popover("inner", &mut inner).trigger(&more.response).modal(s.inner_modal).label("Details").show(&ui.ctx().clone(), |ui, _| {
        button(ui, s, "Deep");
    });
    s.inner = inner;
}

fn page(ui: &mut egui::Ui, s: &mut S) {
    if s.below {
        ui.add_space(900.0);
    }
    if !s.alone {
        let before = button(ui, s, "Before");
        if std::mem::take(&mut s.to_page) {
            before.request_focus();
        }
    }
    let trigger = (!s.no_trigger).then(|| {
        let out = Button::new("Info").disabled(s.disabled).show(ui, |ui, _| look(ui, "Info"));
        if out.pressed.is_some() {
            s.open = !s.open;
        }
        out.response
    });
    if !s.alone {
        button(ui, s, "After");
    }
    let mut open = s.open;
    let mut p = Dialog::popover("info", &mut open).label("Information").modal(s.modal);
    if let Some(t) = &trigger {
        p = p.trigger(t);
    }
    p.show(&ui.ctx().clone(), |ui, _| content(ui, s));
    s.open = open;
    let mut dialog = s.dialog;
    Dialog::new("dialog", &mut dialog).label("Question").show(&ui.ctx().clone(), |ui, _| {
        button(ui, s, "Yes");
    });
    s.dialog = dialog;
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.below {
        ScrollArea::vertical("Page").show(ui, |_, _| {}, |ui| page(ui, s));
    } else {
        page(ui, s);
    }
}

fn user(f: impl FnOnce(&mut S)) -> U {
    let mut s = S::default();
    f(&mut s);
    let h = Harness::builder().with_size(vec2(600.0, 500.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn open_by_key(u: &mut U) {
    u.tab_to("Info");
    u.key(Key::Enter);
    u.settle();
    assert!(u.state().open);
    assert_eq!(u.focused().as_deref(), Some("First"));
}

fn menus(u: &U) -> usize {
    u.query_all_by_role(Role::Menu).count()
}

const FAR: Pos2 = pos2(590.0, 490.0);

#[test]
fn base_ui_a_menu_in_it_opens_and_closes_by_itself() {
    for by_key in [true, false] {
        let mut u = user(|_| {});
        open_by_key(&mut u);
        if by_key {
            u.tab_to("Menu");
            u.key(Key::Enter);
        } else {
            u.click("Menu");
        }
        u.settle();
        assert_eq!((u.state().open, menus(&u)), (true, 1), "by key: {by_key}");
        u.key(Key::Escape);
        u.settle();
        assert_eq!((u.state().open, menus(&u)), (true, 0), "one Escape, one layer");
        assert_eq!(u.focused().as_deref(), Some("Menu"));
        u.key(Key::Escape);
        u.settle();
        assert!(!u.state().open);
        assert_eq!(u.focused().as_deref(), Some("Info"));
    }
}

#[test]
fn base_ui_choosing_in_a_menu_in_it_keeps_it_open() {
    let mut u = user(|_| {});
    open_by_key(&mut u);
    u.click("Menu");
    u.click("Copy");
    u.settle();
    assert_eq!((u.state().chosen, u.state().open, menus(&u)), (1, true, 0));
    // A press outside closes both.
    u.click("Menu");
    u.click_at(FAR);
    u.settle();
    assert_eq!((u.state().open, menus(&u)), (false, 0));
}

#[test]
fn base_ui_tabbing_on_from_a_combobox_in_it_closes_only_the_list() {
    let mut u = user(|_| {});
    open_by_key(&mut u);
    u.tab_to("Fruit");
    u.key(Key::ArrowDown);
    u.settle();
    assert!(u.query_by_role(Role::ListBox).is_some());
    u.key(Key::Escape);
    u.settle();
    assert!(u.query_by_role(Role::ListBox).is_none() && u.state().open);
    u.key(Key::ArrowDown);
    u.settle();
    u.tab();
    u.settle();
    assert!(u.query_by_role(Role::ListBox).is_none() && u.state().open);
    assert_eq!(u.focused().as_deref(), Some("More"));
    // And with the list open backwards out of the popover: both close.
    u.tab();
    u.settle();
    assert!(!u.state().open, "past its end");
    assert_eq!(u.focused().as_deref(), Some("After"));
}

#[test]
fn base_ui_a_popover_in_it_and_its_parent() {
    let mut u = user(|_| {});
    open_by_key(&mut u);
    u.click("More");
    u.settle();
    assert!(u.state().open && u.state().inner);
    // A press that starts in the child and ends outside closes neither.
    let deep = u.rect("Deep").center();
    u.press_at(deep, PointerButton::Primary);
    u.hover_at(FAR);
    u.release_at(FAR, PointerButton::Primary);
    u.settle();
    assert!(u.state().open && u.state().inner);
    // A press in the parent closes the child.
    u.click("First");
    u.settle();
    assert!(u.state().open && !u.state().inner);
    // Escape goes from the innermost outwards.
    u.click("More");
    u.settle();
    u.key(Key::Escape);
    u.settle();
    assert!(u.state().open && !u.state().inner);
    assert_eq!(u.focused().as_deref(), Some("More"));
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().open);
    assert_eq!(u.focused().as_deref(), Some("Info"));
}

#[test]
fn radix_both_open_in_the_same_frame() {
    let mut u = user(|_| {});
    u.tab_to("Info");
    (u.state_mut().open, u.state_mut().inner) = (true, true);
    u.settle();
    assert!(u.state().open && u.state().inner);
    assert_eq!(u.focused().as_deref(), Some("Deep"), "the innermost has the focus");
    u.key(Key::Escape);
    u.settle();
    assert!(u.state().open && !u.state().inner);
    u.key(Key::Escape);
    u.settle();
    assert_eq!((u.state().open, u.focused().as_deref()), (false, Some("Info")));
}

#[test]
fn base_ui_the_first_escape_closes_a_tooltip_in_it() {
    let mut u = user(|s| s.tip = true);
    open_by_key(&mut u);
    u.settle();
    assert!(u.query_by_role(Role::Tooltip).is_some(), "its first button has one");
    u.key(Key::Escape);
    u.settle();
    assert!(u.query_by_role(Role::Tooltip).is_none() && u.state().open);
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().open);
}

#[test]
fn base_ui_alone_on_the_page_tab_does_not_get_lost() {
    let mut u = user(|s| s.alone = true);
    for back in [false, true] {
        open_by_key(&mut u);
        for _ in 0..3 {
            if back {
                u.shift_tab();
            } else {
                u.tab();
            }
            u.settle();
            let f = u.focused();
            assert!(f.is_none() || f.as_deref() == Some("Info"), "{f:?}");
        }
        assert!(!u.state().open);
    }
}

#[test]
fn react_aria_without_a_trigger_it_opens_closes_and_gives_the_focus_back() {
    let mut u = user(|s| s.no_trigger = true);
    u.tab_to("Before");
    u.state_mut().open = true;
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("First"));
    assert_eq!(u.get_by_role(Role::Dialog).accesskit_node().label().as_deref(), Some("Information"));
    u.key(Key::Escape);
    u.settle();
    assert_eq!((u.state().open, u.focused().as_deref()), (false, Some("Before")));
}

#[test]
fn base_ui_its_trigger_closes_one_the_app_opened() {
    let mut u = user(|_| {});
    u.state_mut().open = true;
    u.settle();
    u.click("Info");
    u.settle();
    assert!(!u.state().open);
    // Opened while nothing had the focus, closed by key: the trigger has it.
    let mut u = user(|_| {});
    u.state_mut().open = true;
    u.settle();
    u.key(Key::Escape);
    u.settle();
    assert_eq!((u.state().open, u.focused().as_deref()), (false, Some("Info")));
}

#[test]
fn base_ui_enter_and_space_open_and_close_it_and_disabled_does_neither() {
    for key in [Key::Enter, Key::Space] {
        let mut u = user(|_| {});
        u.tab_to("Info");
        u.key(key);
        u.settle();
        assert!(u.state().open);
        u.at("Info", egui::accesskit::Action::Click);
        u.settle();
        assert!(!u.state().open);
    }
    let mut u = user(|s| s.disabled = true);
    u.click("Info");
    u.settle();
    assert!(!u.state().open);
}

#[test]
fn ariakit_opening_one_scrolls_nothing() {
    let mut u = user(|s| s.below = true);
    u.tab_to("Info");
    u.settle();
    let at = u.rect("Info");
    u.key(Key::Enter);
    u.settle();
    assert!(u.state().open);
    assert_eq!(u.rect("Info"), at);
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.rect("Info"), at);
}

#[test]
fn base_ui_a_press_in_a_dialog_that_was_open_before_closes_it() {
    let mut u = user(|_| {});
    open_by_key(&mut u);
    u.state_mut().dialog = true;
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Yes"));
    u.click("Yes");
    u.settle();
    assert!(u.state().dialog);
    assert_eq!(u.state().pressed, ["Yes"]);
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().dialog);
}

#[test]
fn ariakit_it_becomes_modal_and_back_while_open() {
    let mut u = user(|_| {});
    open_by_key(&mut u);
    u.state_mut().modal = true;
    u.settle();
    assert!(u.state().open);
    for _ in 0..8 {
        u.tab();
        assert!(!matches!(u.focused().as_deref(), Some("Before" | "Info" | "After")), "{:?}", u.focused());
    }
    // A focus that goes to the page is brought back to where it was, and doesn't close it any more:
    // the screen reader's, and one the app moves.
    u.at("Before", egui::accesskit::Action::Focus);
    u.settle();
    assert!(u.state().open);
    u.tab_to("More");
    u.state_mut().to_page = true;
    u.frames(4);
    assert!(u.state().open);
    assert_eq!(u.focused().as_deref(), Some("More"));
    u.state_mut().modal = false;
    u.settle();
    assert!(u.state().open);
    u.tab_to("More");
    u.tab();
    u.settle();
    assert_eq!((u.state().open, u.focused().as_deref()), (false, Some("After")), "Tab leaves it again");
}

#[test]
fn a_press_outside_one_that_became_modal_leaves_its_parent_open() {
    for becomes in [false, true] {
        let mut u = user(|_| {});
        open_by_key(&mut u);
        u.click("More");
        u.settle();
        u.state_mut().inner_modal = becomes;
        u.settle();
        u.click_at(FAR);
        u.settle();
        assert_eq!((u.exists("Deep"), u.exists("First")), (false, becomes), "modal: {becomes}");
    }
}

#[test]
fn radix_a_modal_one_in_another_keeps_tab_inside() {
    let mut u = user(|s| s.inner_modal = true);
    u.tab_to("Info");
    (u.state_mut().open, u.state_mut().inner) = (true, true);
    u.settle();
    for _ in 0..3 {
        assert_eq!(u.focused().as_deref(), Some("Deep"));
        u.tab();
        u.settle();
    }
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Deep"));
    assert!(u.state().open && u.state().inner);
}

#[test]
fn it_stays_at_its_trigger_when_it_turns_modal() {
    let mut u = user(|_| {});
    open_by_key(&mut u);
    let at = u.get_by_role(Role::Dialog).rect();
    assert!(at.top() < u.rect("Info").bottom() + 10.0, "below its trigger: {at:?}");
    u.state_mut().modal = true;
    u.settle();
    assert_eq!(u.get_by_role(Role::Dialog).rect(), at);
}
