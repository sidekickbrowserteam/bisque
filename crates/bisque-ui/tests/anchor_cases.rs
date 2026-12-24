//! What an open popup does when its anchor moves, scrolls away or is no longer there (coverage plan
//! P15; Floating UI `autoUpdate` and `hide`, React Aria `useCloseOnScroll`, Base UI, Radix): every
//! kind of popup, in a scroll area that is smaller than the window.

use bisque_test::User;
use bisque_ui::core::layer::DismissReason;
use bisque_ui::{
    Button, Collection, Column, Combobox, ContextMenu, Dialog, Expanded, Grid, HoverCard, Item, MenuButton, MenuParts, Select, Tooltip, Tree, TreeData,
    TreeNode,
};
use egui::accesskit::Role;
use egui::{pos2, vec2, Key, Modifiers, Rect, Response, Ui, Vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

/// (A context menu is where the pointer was, not at its target.)
const KINDS: [&str; 7] = ["popover", "menu", "submenu", "select", "combobox", "tooltip", "card"];
const WINDOW: Vec2 = vec2(500.0, 500.0);
/// The scroll area, and where the anchor is in it.
const AREA: Rect = Rect { min: pos2(60.0, 120.0), max: pos2(360.0, 320.0) };
const ANCHOR: Rect = Rect { min: pos2(400.0, 400.0), max: pos2(480.0, 424.0) };
const START: Vec2 = vec2(300.0, 330.0);

struct S {
    kind: &'static str,
    items: Collection<usize>,
    chosen: Option<usize>,
    open: bool,
    /// The app scrolls here, once.
    go: Option<Vec2>,
    offset: Vec2,
    /// The anchor isn't shown.
    gone: bool,
    /// Rows that came above it.
    above: f32,
    pressed: usize,
}

fn text(ui: &mut Ui, s: &str) {
    ui.label(s);
}

fn items(ui: &mut Ui, m: &mut MenuParts) {
    m.submenu(ui, "More", false, |ui, _| text(ui, "More"), |ui, m| drop(m.item(ui, "Inside", false, |ui, _| text(ui, "Inside"))));
    m.item(ui, "Other", false, |ui, _| text(ui, "Other"));
}

fn button(ui: &mut Ui) -> bisque_ui::button::ButtonOutput<Response> {
    Button::new("Anchor").show(ui, |ui, _| ui.allocate_exact_size(ANCHOR.size(), egui::Sense::hover()).1)
}

fn anchor(ui: &mut Ui, s: &mut S) {
    let ctx = ui.ctx().clone();
    let inside = |ui: &mut Ui| drop(Button::new("Inside").show(ui, |ui, _| text(ui, "Inside")));
    match s.kind {
        "popover" => {
            let out = button(ui);
            s.open ^= out.pressed.is_some();
            Dialog::popover("p", &mut s.open).label("P").trigger(&out.response).show(&ctx, |ui, _| inside(ui));
        }
        "menu" | "submenu" => {
            let size = |ui: &mut Ui, _: &_| drop(ui.allocate_exact_size(ANCHOR.size(), egui::Sense::hover()));
            MenuButton::new("Anchor").show(ui, size, items);
        }
        "select" => {
            Select::single("Anchor", &s.items, &mut s.chosen).rows(20.0, 100.0).show(
                ui,
                |ui, _| drop(ui.allocate_exact_size(ANCHOR.size(), egui::Sense::hover())),
                |ui, item, _| text(ui, &item.label),
            );
        }
        "combobox" => {
            ui.set_width(ANCHOR.width());
            Combobox::new("Anchor", &s.items, &mut s.chosen).show(ui, &mut bisque_ui::wireframe::Wireframe);
        }
        "tooltip" => {
            let out = button(ui);
            Tooltip::new("Inside").show(&ctx, &out.response, |ui, _| text(ui, "Inside"));
        }
        "card" => {
            let out = button(ui);
            HoverCard::new("P").show(&ctx, &out.response, |ui, _| inside(ui));
        }
        "context" => {
            let out = button(ui);
            ContextMenu::new("Menu").show(&out.response, items);
        }
        other => panic!("{other}"),
    }
}

fn scene(ui: &mut Ui, s: &mut S) {
    for (name, at) in [("Before", pos2(10.0, 10.0)), ("After", pos2(400.0, 450.0))] {
        ui.scope_builder(egui::UiBuilder::new().id_salt(name).max_rect(Rect::from_min_size(at, vec2(60.0, 24.0))), |ui| {
            s.pressed += usize::from(Button::new(name).show(ui, |ui, _| text(ui, name)).pressed.is_some());
        });
        if name == "After" {
            continue;
        }
        ui.scope_builder(egui::UiBuilder::new().id_salt("area").max_rect(AREA), |ui| {
            let mut area = egui::ScrollArea::both().auto_shrink(false).animated(false);
            if let Some(to) = s.go.take() {
                area = area.scroll_offset(to);
            }
            let out = area.show(ui, |ui| {
                let origin = ui.min_rect().min.to_vec2();
                ui.allocate_rect(Rect::from_min_size(origin.to_pos2(), vec2(1200.0, 1200.0)), egui::Sense::hover());
                if !s.gone {
                    let at = ANCHOR.translate(origin + vec2(0.0, s.above));
                    ui.scope_builder(egui::UiBuilder::new().id_salt("row").max_rect(at), |ui| anchor(ui, s));
                }
            });
            s.offset = out.state.clamped_offset();
        });
    }
}

type U = User<'static, S>;

fn user(kind: &'static str) -> U {
    start(kind, scene)
}

fn start(kind: &'static str, show: impl FnMut(&mut Ui, &mut S) + 'static) -> U {
    let items = Collection::new((0..4).map(|i| Item::new(i, format!("Item {i}"))).collect());
    let s = S { kind, items, chosen: None, open: false, go: Some(START), offset: START, gone: false, above: 0.0, pressed: 0 };
    let h = Harness::builder().with_size(WINDOW).with_step_dt(1.0 / 20.0).build_ui_state(show, s);
    bisque_ui::install(&h.ctx);
    User::new(h)
}

/// The keyboard opens it.
fn open(u: &mut U) {
    u.tab_to("Anchor");
    open_focused(u);
}

fn open_focused(u: &mut U) {
    match u.state().kind {
        "popover" | "menu" | "select" => u.key(Key::Enter),
        "submenu" => {
            u.key(Key::Enter);
            u.key(Key::ArrowRight);
        }
        "combobox" => u.key(Key::ArrowDown),
        "context" => u.chord(Modifiers::SHIFT, Key::F10),
        _ => {}
    }
    u.frames(20);
}

fn opened(kind: &'static str) -> U {
    let mut u = user(kind);
    open(&mut u);
    assert_eq!(popups(&u).len(), count(kind), "{kind} opens");
    u
}

fn count(kind: &str) -> usize {
    if kind == "submenu" {
        2
    } else {
        1
    }
}

fn popups(u: &U) -> Vec<Rect> {
    let roles = [Role::Dialog, Role::Menu, Role::ListBox, Role::Tooltip];
    roles.into_iter().flat_map(|r| u.query_all_by_role(r).map(|n| n.rect()).collect::<Vec<_>>()).collect()
}

fn go(u: &mut U, to: Vec2) {
    u.state_mut().go = Some(to);
    u.settle();
}

/// It has settled: nothing keeps asking for frames.
fn idle<T>(u: &mut User<'static, T>) -> bool {
    u.frames(10);
    u.output().viewport_output.get(&egui::ViewportId::ROOT).is_some_and(|v| !v.repaint_delay.is_zero())
}

fn window() -> Rect {
    Rect::from_min_size(egui::Pos2::ZERO, WINDOW)
}

/// Floating UI `autoUpdate`; React Aria and Base UI keep to the anchor too.
#[test]
fn a_popup_follows_its_anchor_while_any_of_it_shows() {
    for kind in KINDS {
        let mut u = opened(kind);
        let (at, first, focus) = (u.rect("Anchor").min, popups(&u), u.focused());
        let steps = [vec2(0.0, 20.0), vec2(40.0, -50.0), vec2(-60.0, 0.0), vec2(0.0, 92.0), vec2(130.0, 0.0)];
        for (by, above) in steps.into_iter().map(|v| (v, 0.0)).chain([(Vec2::ZERO, 40.0)]) {
            u.state_mut().above = above;
            go(&mut u, START + by);
            assert_eq!(u.rect("Anchor").min, at - by + vec2(0.0, above), "{kind}, {by:?}");
            let now = popups(&u);
            assert_eq!(now.len(), first.len(), "{kind}, {by:?}");
            for (a, b) in first.iter().zip(&now) {
                let moved = b.min - a.min - (vec2(0.0, above) - by);
                assert!(moved.abs().max_elem() < 0.1, "{kind}, {by:?}, {above}: {a:?} became {b:?}");
                assert!(window().contains_rect(*b), "{kind}, {by:?}: {b:?}");
            }
            assert_eq!(u.focused(), focus, "{kind}, {by:?}");
        }
        assert!(idle(&mut u), "{kind}");
    }
}

/// It would hang in the air (0041). The area is smaller than the window: the anchor would still be
/// in the window, but nobody sees it.
#[test]
fn a_popup_closes_when_its_anchor_leaves_the_area_on_any_side() {
    for kind in KINDS {
        for by in [vec2(0.0, 150.0), vec2(0.0, -200.0), vec2(200.0, 0.0), vec2(-250.0, 0.0)] {
            let mut u = opened(kind);
            go(&mut u, START + by);
            assert!(popups(&u).is_empty(), "{kind}, {by:?}: {:?}", popups(&u));
            assert_eq!(u.focused().as_deref(), Some("Anchor"), "{kind}, {by:?}");
            assert_eq!(u.state().offset, START + by, "{kind}: the page stays where it was scrolled");
            assert!(idle(&mut u), "{kind}, {by:?}");
            go(&mut u, START);
            u.frames(20);
            assert!(popups(&u).is_empty(), "{kind}, {by:?}: it doesn't come back by itself");
            if !["tooltip", "card"].contains(&kind) {
                open_focused(&mut u);
                assert_eq!(popups(&u).len(), count(kind), "{kind}, {by:?}: opened anew");
            }
        }
    }
}

/// The anchor's row is removed, or a list of rows in view no longer has it.
#[test]
fn a_popup_goes_with_an_anchor_that_is_no_longer_there() {
    for kind in KINDS.into_iter().chain(["context"]) {
        let mut u = opened(kind);
        u.state_mut().gone = true;
        u.frames(1);
        assert!(popups(&u).is_empty(), "{kind}: at once");
        u.settle();
        // (O34: there is nothing to give the focus back to.)
        assert_eq!(u.ctx.memory(|m| m.focused()), None, "{kind}");
        assert!(!bisque_ui::overlay::any_open(&u.ctx) && idle(&mut u), "{kind}");
        u.click("After");
        assert_eq!(u.state().pressed, 1, "{kind}: the page is usable");
        // Whether a popover is open is the app's to say.
        u.state_mut().open = false;
        u.state_mut().gone = false;
        u.settle();
        u.frames(20);
        assert!(popups(&u).is_empty(), "{kind}: closed when it comes back: {:?}", popups(&u));
        assert_eq!(u.focused().as_deref(), Some("After"), "{kind}");
        u.shift_tab();
        assert_eq!(u.focused().as_deref(), Some("Anchor"), "{kind}");
        open_focused(&mut u);
        assert_eq!(popups(&u).len(), count(kind), "{kind}: opened anew");
    }
}

/// WCAG 2.4.3: the focus stays in the dialog around it, which stays open.
#[test]
fn in_a_dialog_only_the_popup_goes_with_its_anchor() {
    for kind in KINDS {
        for gone in [false, true] {
            let show = |ui: &mut Ui, s: &mut S| {
                let ctx = ui.ctx().clone();
                Dialog::new("outer", &mut true).label("Outer").show(&ctx, |ui, _| {
                    ui.set_min_size(vec2(450.0, 450.0));
                    scene(ui, s);
                });
            };
            let mut u = start(kind, show);
            open(&mut u);
            assert_eq!(popups(&u).len(), 1 + count(kind), "{kind} opens");
            u.state_mut().gone = gone;
            go(&mut u, START + vec2(0.0, 200.0));
            assert_eq!(u.query_all_by_role(Role::Dialog).count(), 1, "{kind}");
            assert_eq!(popups(&u).len(), 1, "{kind}, gone: {gone}");
            assert!(idle(&mut u), "{kind}, gone: {gone}");
            // Of one that is gone, the first in the dialog (O35; it can take a frame more).
            assert_eq!(u.focused().as_deref(), Some(if gone { "Before" } else { "Anchor" }), "{kind}");
        }
    }
}

/// A submenu is anchored to an item, which scrolls in its own menu.
#[test]
fn a_submenu_closes_when_its_item_is_scrolled_out_of_the_menu() {
    let h = Harness::builder().with_size(vec2(300.0, 200.0)).build_ui_state(
        |ui, _: &mut ()| {
            let menu = |ui: &mut Ui, m: &mut MenuParts| {
                items(ui, m);
                for name in (0..30).map(|i| format!("Item {i}")) {
                    m.item(ui, &name, false, |ui, _| text(ui, &name));
                }
            };
            MenuButton::new("Anchor").show(ui, |ui, _| text(ui, "Anchor"), menu);
        },
        (),
    );
    bisque_ui::install(&h.ctx);
    // (The menu's own scroll area cuts items off: no lint for their size.)
    let mut u = User::new_unchecked(h);
    let menus = |u: &User<'static, ()>| u.query_all_by_role(Role::Menu).count();
    u.tab_to("Anchor");
    u.key(Key::Enter);
    u.key(Key::ArrowRight);
    assert_eq!((menus(&u), u.focused().as_deref()), (2, Some("Inside")));
    let at = u.rect("Item 3").center();
    u.wheel_at(at, vec2(0.0, -150.0));
    u.frames(10);
    assert!(u.rect("More").bottom() < 0.0);
    assert_eq!((menus(&u), u.focused().as_deref()), (1, Some("More")), "the menu stays, and has the focus");
    assert!(idle(&mut u));
}

#[derive(Default)]
struct P {
    open: bool,
    go: Option<f32>,
    /// Closing for a hidden trigger is vetoed.
    keep: bool,
    modal: bool,
    animation: f32,
    dismissed: Vec<DismissReason>,
    /// The popup.
    rect: Option<Rect>,
}

/// A long page with one popover's trigger in it.
fn long_page(set: impl FnOnce(&mut P)) -> User<'static, P> {
    let mut p = P::default();
    set(&mut p);
    let show = |ui: &mut Ui, p: &mut P| {
        let mut area = egui::ScrollArea::vertical().auto_shrink(false).animated(false);
        if let Some(to) = p.go.take() {
            area = area.vertical_scroll_offset(to);
        }
        area.show(ui, |ui| {
            ui.add_space(1000.0);
            let button = Button::new("Anchor").show(ui, |ui, _| text(ui, "Anchor"));
            p.open |= button.pressed.is_some();
            let keep = p.keep;
            let popover = Dialog::popover("p", &mut p.open).label("P").trigger(&button.response).modal(p.modal).animation(p.animation);
            let out = popover.prevent_dismiss(move |r| keep && r == DismissReason::TriggerHidden).show(ui.ctx(), |ui, _| {
                Button::new("Inside").show(ui, |ui, _| text(ui, "Inside"));
                ui.min_rect()
            });
            p.rect = out.inner;
            p.dismissed.extend(out.dismissed);
            ui.add_space(1000.0);
        });
    };
    let h = Harness::builder().with_size(WINDOW).with_step_dt(0.05).build_ui_state(show, p);
    bisque_ui::install(&h.ctx);
    User::new(h)
}

/// WCAG 2.4.11: one that stays open without its anchor has the focus, so it has to be seen.
#[test]
fn one_that_stays_without_its_anchor_stays_in_the_window() {
    for (case, modal, keep) in [("modal", true, false), ("vetoed", false, true), ("opened out of view", false, false)] {
        for to in [0.0, 1500.0] {
            let out_of_view = !modal && !keep;
            let mut u = long_page(|p| (p.modal, p.keep, p.go) = (modal, keep, Some(if out_of_view { to } else { 800.0 })));
            if out_of_view {
                u.state_mut().open = true;
                u.settle();
            } else {
                u.tab_to("Anchor");
                u.key(Key::Enter);
                assert_eq!(u.focused().as_deref(), Some("Inside"), "{case}");
                u.state_mut().go = Some(to);
                u.settle();
            }
            assert!(!window().intersects(u.rect("Anchor")), "{case}: {:?}", u.rect("Anchor"));
            let rect = u.state().rect.expect(case);
            assert!(window().contains_rect(rect), "{case}, scrolled to {to}: {rect:?}");
            assert_eq!(u.focused().as_deref(), Some("Inside"), "{case}");
            assert!(idle(&mut u), "{case}");
            // Back beside its anchor.
            u.state_mut().go = Some(800.0);
            u.settle();
            let (rect, anchor) = (u.state().rect.expect(case), u.rect("Anchor"));
            assert!(rect.top() > anchor.bottom() && rect.top() < anchor.bottom() + 12.0, "{case}: {rect:?} under {anchor:?}");
            u.key(Key::Escape);
            assert_eq!((u.state().open, u.focused().as_deref()), (false, Some("Anchor")), "{case}");
        }
    }
}

/// One that fades out goes on beside its anchor, and has let go of the focus.
#[test]
fn one_that_fades_out_leaves_with_its_anchor() {
    let mut u = long_page(|p| (p.animation, p.go) = (0.5, Some(800.0)));
    u.tab_to("Anchor");
    u.key(Key::Enter);
    u.frames(20);
    u.state_mut().go = Some(1500.0);
    u.frames(2);
    assert_eq!((u.state().open, u.state().dismissed.as_slice()), (false, &[DismissReason::TriggerHidden][..]));
    let rect = u.state().rect.expect("fading");
    assert!(rect.bottom() < 0.0, "not over the page: {rect:?}");
    assert_eq!(u.focused().as_deref(), Some("Anchor"));
    u.frames(20);
    assert!(u.state().rect.is_none() && idle(&mut u));
}

struct R {
    rows: Vec<usize>,
    /// Remove opens a dialog that asks first.
    ask: bool,
    asking: Option<usize>,
}

/// Rows with a menu each, in a grid or a tree. The menu of row 2 has the focus.
fn rows(what: &'static str, ask: bool) -> User<'static, R> {
    let show = move |ui: &mut Ui, r: &mut R| {
        let mut chosen = None;
        let mut menu = |ui: &mut Ui, key: usize| {
            let name = format!("Menu {key}");
            let item = |ui: &mut Ui, m: &mut MenuParts| m.item(ui, "Remove", false, |ui, _| text(ui, "Remove")).chosen.is_some();
            if MenuButton::new(&name).show(ui, |ui, _| text(ui, &name), item).inner == Some(true) {
                chosen = Some(key);
            }
        };
        Button::new("Before").show(ui, |ui, _| text(ui, "Before"));
        if what == "grid" {
            let columns = [Column::new("Name"), Column::new("Tools")];
            let rows = Collection::new(r.rows.iter().map(|i| Item::new(*i, format!("Row {i}"))).collect());
            Grid::<usize>::action("Rows", &columns, &rows).row_height(24.0).max_height(200.0).show(
                ui,
                |ui, h| text(ui, h.label),
                |ui, c| {
                    if c.column == 0 {
                        c.text(ui, c.row.label.clone());
                    } else {
                        c.name("Tools");
                        menu(ui, c.row.key);
                    }
                },
            );
        } else {
            let data = TreeData::new(r.rows.iter().map(|i| TreeNode::new(*i, format!("Row {i}"))));
            Tree::action("Rows", &data, &mut Expanded::new()).show_rows(ui, 24.0, 200.0, |ui, item, _| {
                ui.horizontal(|ui| {
                    text(ui, &item.label);
                    menu(ui, item.key);
                });
            });
        }
        let ctx = ui.ctx().clone();
        let mut remove = chosen.filter(|_| !r.ask);
        r.asking = r.asking.or(chosen.filter(|_| r.ask));
        let mut open = r.asking.is_some();
        Dialog::alert("sure", &mut open).label("Remove it?").show(&ctx, |ui, d| {
            if Button::new("Yes").show(ui, |ui, _| text(ui, "Yes")).pressed.is_some() {
                remove = r.asking;
                d.request_close();
            }
        });
        r.asking = r.asking.filter(|_| open);
        r.rows.retain(|k| Some(*k) != remove);
    };
    let h = Harness::builder().with_size(WINDOW).build_ui_state(show, R { rows: (0..40).collect(), ask, asking: None });
    bisque_ui::install(&h.ctx);
    let mut u = User::new_unchecked(h);
    u.click("Menu 2");
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Remove"), "{what}");
    u
}

/// React Aria `react-aria-focus-scope-restore`: what had the row takes the focus that was to go back
/// to it.
#[test]
fn react_aria_a_menu_whose_row_is_removed_gives_the_focus_to_the_grid_or_tree() {
    for what in ["grid", "tree"] {
        for how in ["by its item", "after a question", "by the app"] {
            let mut u = rows(what, how == "after a question");
            match how {
                "by its item" => u.key(Key::Enter),
                "after a question" => {
                    u.key(Key::Enter);
                    assert_eq!(u.focused().as_deref(), Some("Yes"), "{what}");
                    u.key(Key::Enter);
                }
                _ => {
                    u.state_mut().rows.remove(2);
                    u.settle();
                }
            }
            assert!(!u.state().rows.contains(&2), "{what}, {how}");
            assert_eq!(u.query_all_by_role(Role::Menu).count(), 0, "{what}, {how}");
            assert_eq!(u.focused().as_deref(), Some("Rows"), "{what}, {how}");
            assert!(idle(&mut u), "{what}, {how}");
        }
    }
}

/// The focus comes back without waiting for the next key, also from a popover in a popover.
#[test]
fn popovers_the_app_stops_showing_give_the_focus_back_at_once() {
    for salt in 0..4 {
        let show = move |ui: &mut Ui, (shown, inner): &mut (bool, bool)| {
            let outer = Button::new("Anchor").show(ui, |ui, _| text(ui, "Anchor"));
            *shown |= outer.pressed.is_some();
            if !*shown {
                return;
            }
            Dialog::popover(("a", salt), &mut true).label("A").trigger(&outer.response).show(ui.ctx(), |ui, _| {
                let next = Button::new("Next").show(ui, |ui, _| text(ui, "Next"));
                *inner |= next.pressed.is_some();
                Dialog::popover(("b", salt), inner).label("B").trigger(&next.response).show(ui.ctx(), |ui, _| {
                    Button::new("Inside").show(ui, |ui, _| text(ui, "Inside"));
                });
            });
        };
        let h = Harness::builder().build_ui_state(show, (false, false));
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        u.tab_to("Anchor");
        u.key(Key::Enter);
        u.key(Key::Enter);
        assert_eq!(u.focused().as_deref(), Some("Inside"));
        u.state_mut().0 = false;
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("Anchor"), "{salt}");
        assert!(idle(&mut u));
    }
}
