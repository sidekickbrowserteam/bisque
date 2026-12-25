//! Popover: the reference tests that `tests/dialog.rs` and `tests/battle_overlay.rs` don't cover:
//! what is nested in one (menus, comboboxes, popovers, tooltips), one that is alone on the page,
//! one the app opens. Base UI (`PopoverRoot`, `PopoverTrigger`), Radix, React Aria and Ariakit.

use bisque_test::User;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Button, Combobox, Dialog, HoverCard, MenuButton, ScrollArea, Tooltip};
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

/// A popover, a dialog that isn't modal or a hover card, with what goes from it.
#[derive(Clone, Default)]
struct Loss {
    kind: &'static str,
    open: bool,
    gone: Vec<&'static str>,
    off: Vec<&'static str>,
    /// "Two" goes when it is pressed.
    press: bool,
    /// The popover closes one frame after "Two" went.
    closes: bool,
    /// The app moves the focus to "After" when "Two" goes.
    moves: bool,
    /// Another popover is open from "Two", or a dialog that stays without it ("closing": the app closes it).
    inner: Option<&'static str>,
    inner_gone: bool,
    /// The app gives "Two" the focus in the frame it goes.
    late: bool,
    two: Option<egui::Id>,
}

fn loss_scene(ui: &mut egui::Ui, s: &mut Loss) {
    let look = |ui: &mut egui::Ui, text: &str| drop(ui.label(text));
    Button::new("Before").show(ui, |ui, _| look(ui, "Before"));
    let trigger = Button::new("Trigger").show(ui, |ui, _| look(ui, "Trigger")).response;
    let after = Button::new("After").show(ui, |ui, _| look(ui, "After")).response;
    ui.label("Plain");
    let ctx = ui.ctx().clone();
    let mut s2 = s.clone();
    let mut inner = s.inner.is_some_and(|i| i != "closing");
    let mut content = |ui: &mut egui::Ui| {
        ui.set_min_size(egui::vec2(160.0, 100.0));
        ui.label("Text");
        let mut two = None;
        for name in ["One", "Two", "Three"] {
            if s2.gone.contains(&name) {
                continue;
            }
            let out = Button::new(name).disabled(s2.off.contains(&name)).show(ui, |ui, _| look(ui, name));
            if name == "Two" {
                if out.pressed.is_some() && s2.press {
                    s2.gone.push("Two");
                }
                s2.two = Some(out.response.id);
                two = Some(out.response);
            }
        }
        let leaf = |ui: &mut egui::Ui| {
            if !s.inner_gone {
                Button::new("Leaf").show(ui, |ui, _| look(ui, "Leaf"));
            }
        };
        match (s.inner, &two) {
            (Some("popover"), Some(two)) => drop(Dialog::popover("q", &mut inner).label("Q").trigger(two).show(&ctx, |ui, _| leaf(ui))),
            (Some("dialog" | "closing"), _) => drop(Dialog::new("q", &mut inner).label("Q").show(&ctx, |ui, _| leaf(ui))),
            _ => {}
        }
    };
    let mut open = s.open;
    match s.kind {
        "card" => drop(HoverCard::new("P").show(&ctx, &trigger, |ui, _| content(ui))),
        "modeless" => drop(Dialog::new("p", &mut open).modal(false).label("P").trigger(&trigger).show(&ctx, |ui, _| content(ui))),
        _ => drop(Dialog::popover("p", &mut open).label("P").trigger(&trigger).show(&ctx, |ui, _| content(ui))),
    }
    if let Some(two) = s.two.filter(|_| s.late && s.gone.contains(&"Two")) {
        s2.late = false;
        ctx.memory_mut(|m| m.request_focus(two));
    }
    if s.moves && s.gone.contains(&"Two") {
        s2.moves = false;
        after.request_focus();
    }
    s2.open = open;
    s2.inner = s.inner.filter(|_| inner);
    if s.gone.contains(&"Two") {
        s2.open &= !std::mem::take(&mut s2.closes);
    }
    *s = s2;
}

/// Open, with the focus on "Two".
fn loss(kind: &'static str) -> User<'static, Loss> {
    let h = Harness::builder().with_size(egui::vec2(600.0, 400.0)).with_step_dt(0.05).build_ui_state(loss_scene, Loss { kind, ..Loss::default() });
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab_to("Trigger");
    u.state_mut().open = true;
    u.frames(20);
    u.settle();
    u.tab_to("Two");
    assert!(loss_open(&u), "{kind}");
    u
}

fn loss_open(u: &User<'static, Loss>) -> bool {
    u.query_all_by_label("Text").next().is_some()
}

fn quiet<T>(u: &mut User<'static, T>) -> bool {
    u.frames(10);
    !u.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay.is_zero()
}

const LOSSES: [&str; 3] = ["popover", "modeless", "card"];

#[test]
fn a_control_that_goes_as_it_gets_the_focus_leaves_it_to_the_popover() {
    for kind in LOSSES {
        let mut u = loss(kind);
        u.shift_tab();
        assert_eq!(u.focused().as_deref(), Some("One"), "{kind}");
        u.state_mut().late = true;
        u.state_mut().gone = vec!["Two"];
        u.settle();
        assert_eq!((u.focused().as_deref(), loss_open(&u)), (Some("P"), true), "{kind}");
    }
}

/// Base UI `restoreFocus="popup"`; Escape and Tab go on from there.
#[test]
fn base_ui_the_focused_control_goes_and_the_popover_has_the_focus_without_input() {
    type Change = fn(&mut Loss);
    let changes: [(&str, Change); 3] =
        [("gone", |s| s.gone = vec!["Two"]), ("disabled", |s| s.off = vec!["Two"]), ("all gone", |s| s.gone = vec!["One", "Two", "Three"])];
    for kind in LOSSES {
        for (case, change) in changes {
            let lose = || {
                let mut u = loss(kind);
                change(u.state_mut());
                // Only the frames that are asked for.
                u.settle();
                assert_eq!((u.focused().as_deref(), loss_open(&u)), (Some("P"), true), "{kind}, {case}");
                u
            };
            let mut u = lose();
            assert!(quiet(&mut u), "{kind}, {case}: asks for frames for ever");
            for key in [Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::Enter, Key::Space] {
                u.key(key);
            }
            assert_eq!((u.focused().as_deref(), loss_open(&u)), (Some("P"), true), "{kind}, {case}");
            u.key(Key::Escape);
            assert_eq!((u.focused().as_deref(), loss_open(&u)), (Some("Trigger"), false), "{kind}, {case}");

            // Not trapped: through it, and out of it.
            let mut u = lose();
            for name in ["One", "Three"].into_iter().filter(|_| case != "all gone") {
                u.tab();
                assert_eq!(u.focused().as_deref(), Some(name), "{kind}, {case}");
            }
            u.tab();
            assert_eq!(u.focused().as_deref(), Some("After"), "{kind}, {case}");

            // It is no Tab stop once the focus has left it.
            if case != "all gone" {
                let mut u = lose();
                u.tab();
                u.shift_tab();
                let before = if kind == "card" { "Trigger" } else { "Before" };
                assert_eq!(u.focused().as_deref(), Some(before), "{kind}, {case}");
            }
        }
    }
}

/// The Tab that comes with the loss goes on from the popover too, not from the top of the page.
#[test]
fn a_tab_right_after_the_focused_control_went_goes_on_from_the_popover() {
    for kind in LOSSES {
        let mut u = loss(kind);
        u.state_mut().gone = vec!["Two"];
        u.harness().step();
        u.tab();
        assert_eq!(u.focused().as_deref(), Some("One"), "{kind}");
        // Nothing is left in it.
        let mut u = loss(kind);
        u.state_mut().gone = vec!["One", "Two", "Three"];
        u.harness().step();
        u.tab();
        assert_eq!(u.focused().as_deref(), Some("After"), "{kind}");
    }
}

/// Base UI "moves focus to the popup when a focused child is removed on pointerdown".
#[test]
fn base_ui_a_control_that_goes_when_it_is_pressed_leaves_the_popover_open_with_the_focus() {
    for kind in LOSSES {
        for by_key in [true, false] {
            let mut u = loss(kind);
            u.state_mut().press = true;
            if by_key {
                u.key(Key::Enter);
            } else {
                u.click("Two");
            }
            u.settle();
            assert!(u.state().gone.contains(&"Two"));
            assert_eq!((u.focused().as_deref(), loss_open(&u)), (Some("P"), true), "{kind}, by key {by_key}");
        }
    }
}

#[test]
fn focus_that_was_moved_or_given_up_is_not_taken_back() {
    for kind in LOSSES {
        let mut u = loss(kind);
        (u.state_mut().gone, u.state_mut().moves) = (vec!["Two"], true);
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("After"), "{kind}: the app moved it");
        // Between two frames.
        let mut u = loss(kind);
        u.state_mut().gone = vec!["Two"];
        u.harness().step();
        u.at("After", egui::accesskit::Action::Focus);
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("After"), "{kind}: a screen reader moved it");
        let after = u.harness().ctx.memory(|m| m.focused()).unwrap();
        let mut u = loss(kind);
        u.state_mut().gone = vec!["Two"];
        u.harness().step();
        u.harness().ctx.memory_mut(|m| m.request_focus(after));
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("After"), "{kind}: the app moved it a little later");
        // The control isn't the focused one.
        let mut u = loss(kind);
        u.state_mut().gone = vec!["One"];
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("Two"), "{kind}");
        // Nothing went: a press on text leaves the focus nowhere, as ever.
        let p = u.query_all_by_label("Text").next().unwrap().rect().center();
        u.click_at(p);
        u.settle();
        assert_eq!((u.focused(), loss_open(&u)), (None, true), "{kind}");
    }
    // The focus is on the page: a card open under the pointer takes nothing.
    let mut u = loss("card");
    let trigger = u.rect("Trigger").center();
    u.harness().event(egui::Event::PointerMoved(trigger));
    u.frames(20);
    u.at("After", egui::accesskit::Action::Focus);
    u.frames(5);
    assert!(loss_open(&u));
    u.state_mut().gone = vec!["Two"];
    u.settle();
    assert_eq!((u.focused().as_deref(), loss_open(&u)), (Some("After"), true));
}

#[test]
fn a_popover_that_closes_as_its_control_goes_gives_the_focus_to_its_trigger() {
    for kind in ["popover", "modeless"] {
        for frame in 0..2 {
            let mut u = loss(kind);
            u.state_mut().gone = vec!["Two"];
            if frame == 0 {
                u.state_mut().open = false;
            } else {
                u.state_mut().closes = true;
            }
            u.settle();
            assert_eq!((u.focused().as_deref(), loss_open(&u)), (Some("Trigger"), false), "{kind}, {frame}");
            assert!(quiet(&mut u), "{kind}");
        }
    }
}

/// The innermost one takes it; when that closes and its trigger is gone, the one around it does.
#[test]
fn of_popovers_in_popovers_the_one_that_lost_the_control_has_the_focus() {
    for kind in ["popover", "modeless"] {
        let open = |inner| {
            let mut u = loss(kind);
            u.state_mut().inner = Some(inner);
            u.settle();
            assert_eq!(u.focused().as_deref(), Some("Leaf"), "{kind}, {inner}");
            u
        };
        let mut u = open("popover");
        u.state_mut().inner_gone = true;
        u.settle();
        assert_eq!((u.focused().as_deref(), loss_open(&u)), (Some("Q"), true), "{kind}");
        u.key(Key::Escape);
        assert_eq!((u.focused().as_deref(), loss_open(&u)), (Some("Two"), true), "{kind}");

        // The inner one goes with its trigger.
        let mut u = open("popover");
        u.state_mut().gone = vec!["Two"];
        u.settle();
        assert_eq!((u.focused().as_deref(), loss_open(&u)), (Some("P"), true), "{kind}");
        assert!(quiet(&mut u), "{kind}");

        // It stays, and closes later, or in the frame that the control goes. Also when the popover was
        // open before.
        for (late, again, shown) in [(true, false, true), (false, false, true), (false, false, false), (true, true, true)] {
            let case = format!("{kind}, late {late}, again {again}, shown {shown}");
            let mut u = open("dialog");
            if again {
                u.key(Key::Escape);
                u.key(Key::Escape);
                assert!(!loss_open(&u), "{case}");
                u.state_mut().open = true;
                u.settle();
                u.tab_to("Two");
                u.state_mut().inner = Some("dialog");
                u.settle();
            }
            u.state_mut().gone = vec!["Two"];
            if late {
                u.settle();
                assert_eq!(u.focused().as_deref(), Some("Leaf"), "{case}");
            }
            u.state_mut().inner = shown.then_some("closing");
            u.settle();
            assert_eq!((u.focused().as_deref(), loss_open(&u)), (Some("P"), true), "{case}");
            assert!(quiet(&mut u), "{case}");
            u.key(Key::Escape);
            assert_eq!((u.focused().as_deref(), loss_open(&u)), (Some("Trigger"), false), "{case}");
        }
    }
}
