//! What an open popup does when its anchor moves, scrolls away or is no longer there (coverage plan
//! P15; Floating UI `autoUpdate` and `hide`, React Aria `useCloseOnScroll`, Base UI, Radix): every
//! kind of popup, in a scroll area that is smaller than the window.

use bisque_test::User;
use bisque_ui::core::layer::DismissReason;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{
    Accordion, Autocomplete, Button, Checkbox, CheckboxGroup, Collection, Column, Combobox, ContextMenu, Dialog, Expanded, Grid, HoverCard, Item, ListBox,
    MenuButton, MenuParts, Menubar, NumberField, RadioGroup, Select, Tabs, TagGroup, ToggleGroup, Toolbar, Tooltip, Tree, TreeData, TreeNode,
};
use egui::accesskit::{Action, Role};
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

fn popups<T>(u: &User<'static, T>) -> Vec<Rect> {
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

struct N {
    kind: &'static str,
    /// In a toolbar, after "First".
    bar: bool,
    items: Vec<&'static str>,
    /// What is open from "B".
    popup: Option<&'static str>,
    one: Option<&'static str>,
    tab: Option<&'static str>,
}

/// Items of one kind, each of which can have a popover, or a dialog that stays without it.
fn list(ui: &mut Ui, n: &mut N) {
    let items: Vec<Item<&'static str>> = n.items.iter().map(|k| Item::new(*k, *k)).collect();
    let mut b: Option<Response> = None;
    let mut keep = |k: &str, r: &Response| {
        if k == "B" {
            b = Some(r.clone());
        }
    };
    let menu = |ui: &mut Ui, m: &mut MenuParts| drop(m.item(ui, "Inside", false, |ui, _| text(ui, "Inside")));
    match n.kind {
        "toolbar" => drop(Toolbar::new("Bar").show(ui, |ui| {
            for k in &n.items {
                keep(k, &Button::new(*k).show(ui, |ui, _| text(ui, k)).response);
            }
        })),
        "toggle group" => {
            let out = ToggleGroup::one("Group", &items, &mut n.one).show(ui, |ui, i, _| text(ui, &i.label));
            items.iter().zip(&out.toggles).for_each(|(i, r)| keep(i.key, r));
        }
        "radio group" => {
            let out = RadioGroup::new("Group", &items, &mut n.one).show(ui, |ui, i, _| text(ui, &i.label));
            items.iter().zip(&out.radios).for_each(|(i, r)| keep(i.key, r));
        }
        "checkbox group" => {
            CheckboxGroup::new("Group").show(ui, |ui| {
                for i in &items {
                    keep(i.key, &Checkbox::new(&mut false, &i.label).show(ui, |ui, _| text(ui, &i.label)).response);
                }
            });
        }
        "tabs" => {
            Tabs::new("Tabs", &mut n.tab).show(ui, |list, ui| {
                for i in &items {
                    keep(i.key, &list.tab(ui, i.key, &i.label, false, |ui, _| ui.label(&i.label)));
                }
            });
        }
        "accordion" => {
            Accordion::new("Accordion", &mut Vec::new()).show(ui, |list, ui| {
                for i in &items {
                    keep(i.key, &list.item(ui, i.key, &i.label, false, |ui, _| text(ui, &i.label)).response);
                }
            });
        }
        "menubar" => drop(Menubar::new("App").show(ui, |ui, bar| {
            for i in &items {
                keep(i.key, &bar.menu(ui, &i.label, false, |ui, _| text(ui, &i.label), menu).response);
            }
        })),
        "tags" => {
            let tags = Collection::new(items.iter().map(|i| Item::new(i.key, format!("Tag {}", i.key))).collect());
            TagGroup::new("Tags", &tags).show(ui, |ui, i, _| {
                text(ui, "Tag");
                MenuButton::new(i.key).show(ui, |ui, _| text(ui, i.key), menu);
            });
        }
        other => panic!("{other}"),
    }
    let mut open = n.popup.is_some();
    let inside = |ui: &mut Ui| drop(Button::new("Inside").show(ui, |ui, _| text(ui, "Inside")));
    if n.popup == Some("dialog") {
        Dialog::new("d", &mut open).label("D").show(ui.ctx(), |ui, _| inside(ui));
    } else if let (Some("popover"), Some(b)) = (n.popup, &b) {
        Dialog::popover("p", &mut open).label("P").trigger(b).show(ui.ctx(), |ui, _| inside(ui));
    }
    n.popup = n.popup.filter(|_| open);
}

/// "B" has the focus.
fn on_b(kind: &'static str, bar: bool) -> User<'static, N> {
    let show = |ui: &mut Ui, n: &mut N| {
        Button::new("Before").show(ui, |ui, _| text(ui, "Before"));
        if n.bar {
            Toolbar::new("Around").show(ui, |ui| {
                Button::new("First").show(ui, |ui, _| text(ui, "First"));
                list(ui, n);
                Button::new("Last").show(ui, |ui, _| text(ui, "Last"));
            });
        } else {
            list(ui, n);
        }
    };
    let n = N { kind, bar, items: vec!["A", "B", "C", "D"], popup: None, one: None, tab: Some("A") };
    let h = Harness::builder().with_size(WINDOW).build_ui_state(show, n);
    bisque_ui::install(&h.ctx);
    let mut u = User::new_unchecked(h);
    if kind != "tags" {
        u.at("B", Action::Focus);
    }
    if kind == "tags" {
        u.tab_to("Tags");
        u.key(Key::ArrowRight);
        u.tab();
    }
    assert_eq!(u.focused().as_deref(), Some("B"), "{kind}, {bar}");
    u
}

const LISTS: [(&str, bool); 10] = [
    ("toolbar", false),
    ("toggle group", false),
    ("toggle group", true),
    ("radio group", false),
    ("radio group", true),
    ("checkbox group", false),
    ("checkbox group", true),
    ("tabs", false),
    ("accordion", false),
    ("menubar", false),
];

/// As one that has the focus itself, one whose popup has it leaves it to the next one, or the one before
/// (Ariakit; React Aria leaves it to what is around).
#[test]
fn an_item_that_goes_leaves_the_focus_to_its_neighbour_also_from_its_popup() {
    let mut problems = vec![];
    for (kind, bar) in LISTS {
        // ("next": its menu, but opened from that of "A".)
        for popup in [None, Some("popover"), Some("dialog"), Some("menu"), Some("next")] {
            if ["menu", "next"].contains(&popup.unwrap_or_default()) && kind != "menubar" {
                continue;
            }
            for (left, want) in [(&["A", "C", "D"][..], "C"), (&["A", "D"], "D"), (&["A"], "A")] {
                // Toggles and checkboxes in a toolbar are its items, as "Last" is.
                let want = if bar && kind != "radio group" && left == ["A"] { "Last" } else { want };
                let case = format!("{kind}, in a toolbar: {bar}, {popup:?}, {left:?} left");
                let mut u = on_b(kind, bar);
                if popup == Some("menu") {
                    u.key(Key::Enter);
                } else if popup == Some("next") {
                    u.key(Key::ArrowLeft);
                    u.key(Key::Enter);
                    u.key(Key::ArrowRight);
                } else {
                    u.state_mut().popup = popup;
                    u.settle();
                }
                if popup.is_some() {
                    assert_eq!(u.focused().as_deref(), Some("Inside"), "{case}");
                }
                u.state_mut().items = left.to_vec();
                u.settle();
                if popup == Some("dialog") {
                    assert_eq!(u.focused().as_deref(), Some("Inside"), "{case}");
                    u.key(Key::Escape);
                }
                let (at, open) = (u.focused(), popups(&u).len());
                if at.as_deref() != Some(want) || open > 0 {
                    problems.push(format!("{case}: the focus is on {at:?}, {open} open"));
                }
                assert!(idle(&mut u), "{case}");
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// In a dialog that asks, say, whether to close it.
#[test]
fn a_selected_tab_that_goes_while_its_popup_is_open_leaves_the_selection_to_its_neighbour_too() {
    // ("asked": a dialog opened from its popover, which closes.)
    for popup in ["popover", "dialog", "asked"] {
        for (left, want) in [(&["A", "C", "D"][..], "C"), (&["A"], "A")] {
            let mut u = on_b("tabs", false);
            u.click("B");
            u.state_mut().popup = Some(if popup == "asked" { "popover" } else { popup });
            u.settle();
            if popup == "asked" {
                u.state_mut().popup = Some("dialog");
                u.settle();
            }
            assert_eq!(u.focused().as_deref(), Some("Inside"), "{popup}");
            u.state_mut().items = left.to_vec();
            u.settle();
            assert_eq!(u.state().tab, Some(want), "{popup}");
            u.key(Key::Escape);
            assert_eq!((u.focused().as_deref(), u.state().tab), (Some(want), Some(want)), "{popup}");
        }
    }
    // A popup that closed long ago changes nothing: the first one is selected, as ever.
    let mut u = on_b("tabs", false);
    u.click("B");
    u.state_mut().popup = Some("popover");
    u.settle();
    u.key(Key::Escape);
    u.at("Before", Action::Focus);
    u.state_mut().items = vec!["A", "C", "D"];
    u.settle();
    assert_eq!((u.focused().as_deref(), u.state().tab), (Some("Before"), Some("A")));
}

/// A button in a tag is not one of the group's items: the group has the focus, as a grid does.
#[test]
fn a_menu_in_a_tag_that_goes_leaves_the_focus_to_the_group() {
    let mut u = on_b("tags", false);
    u.key(Key::Enter);
    assert_eq!(u.focused().as_deref(), Some("Inside"));
    u.state_mut().items = vec!["A", "C"];
    u.settle();
    assert_eq!((u.focused().as_deref(), popups(&u).len()), (Some("Tags"), 0));
    assert!(idle(&mut u));
}

/// The open menu is that title's, wherever in the bar it is.
#[test]
fn titles_that_come_and_go_before_an_open_menu_leave_it_open() {
    let mut u = on_b("menubar", false);
    u.key(Key::Enter);
    let menu = popups(&u);
    for items in [&["B", "C", "D"][..], &["New", "A", "B", "C"], &["A", "B"]] {
        u.state_mut().items = items.to_vec();
        for frame in 0..4 {
            u.frames(1);
            assert_eq!((u.focused().as_deref(), popups(&u).len()), (Some("Inside"), menu.len()), "{items:?}, frame {frame}");
        }
        let (title, menu) = (u.rect("B"), popups(&u)[0]);
        assert!((menu.left() - title.left()).abs() < 1.0, "{items:?}: {menu:?} under {title:?}");
        assert!(idle(&mut u), "{items:?}");
    }
    u.key(Key::Escape);
    assert_eq!((u.focused().as_deref(), popups(&u).len()), (Some("B"), 0));
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("A"));
}

/// The parts of these take no focus: what is open from them is open from the field or the list, and what
/// goes in them leaves the focus where it is.
#[test]
fn a_popup_of_a_list_or_field_gives_the_focus_back_whatever_goes_in_it() {
    struct P {
        kind: &'static str,
        items: Collection<usize>,
        one: Option<usize>,
        text: String,
        number: Option<f64>,
        open: bool,
    }
    let show = |ui: &mut Ui, p: &mut P| {
        Button::new("Before").show(ui, |ui, _| text(ui, "Before"));
        let r = match p.kind {
            "listbox" => ListBox::single("Field", &p.items, &mut p.one).show(ui, |ui, i, _| text(ui, &i.label)).response,
            "select" => Select::single("Field", &p.items, &mut p.one).show(ui, |ui, s| text(ui, &s.text), |ui, i, _| text(ui, &i.label)).response,
            "combobox" => Combobox::new("Field", p.items.items(), &mut p.one).clearable(true).show(ui, &mut Wireframe).response,
            "autocomplete" => Autocomplete::new("Field", p.items.items(), &mut p.text).show(ui, &mut Wireframe).response,
            _ => NumberField::new("Field", &mut p.number).show(ui, |ui, parts| drop(parts.input(ui, 80.0))).response.unwrap(),
        };
        Dialog::popover("p", &mut p.open).label("P").trigger(&r).show(ui.ctx(), |ui, _| drop(Button::new("Inside").show(ui, |ui, _| text(ui, "Inside"))));
    };
    let fruit = |names: &[&str]| Collection::new(names.iter().enumerate().map(|(i, n)| Item::new(i, *n)).collect());
    for kind in ["listbox", "select", "combobox", "autocomplete", "number"] {
        let p = P { kind, items: fruit(&["Apple", "Pear"]), one: Some(0), text: "Apple".into(), number: Some(1.0), open: false };
        let h = Harness::builder().with_size(WINDOW).build_ui_state(show, p);
        bisque_ui::install(&h.ctx);
        let mut u = User::new_unchecked(h);
        u.tab_to("Field");
        let empty = |s: &mut P| (s.items, s.one, s.number, s.text) = (Collection::new(vec![]), None, None, String::new());
        for all in [false, true] {
            u.state_mut().open = true;
            u.settle();
            assert_eq!(u.focused().as_deref(), Some("Inside"), "{kind}");
            u.state_mut().items = fruit(&["Pear"]);
            if all {
                empty(u.state_mut());
            }
            u.settle();
            u.key(Key::Escape);
            assert_eq!(u.focused().as_deref(), Some("Field"), "{kind}, {all}");
        }
        u.state_mut().items = fruit(&["Apple", "Pear"]);
        u.settle();
        empty(u.state_mut());
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("Field"), "{kind}");
        assert!(idle(&mut u), "{kind}");
    }
}
