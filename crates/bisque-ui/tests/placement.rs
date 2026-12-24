//! Where popups go (coverage plan P14; Floating UI `computePosition`, `flip`, `shift`, `size`): every
//! kind of popup, on every side and alignment it can be asked for, with room, with too little, and
//! with none. What is expected is worked out here from the trigger, not by the code under test.
//!
//! `overlay_layout.rs` has every text at every corner on the default side, and `anchor_cases.rs` what
//! happens when the trigger moves.

use bisque_test::User;
use bisque_ui::combobox::{InputState, OptionState, TriggerState};
use bisque_ui::core::hover::HoverConfig;
use bisque_ui::core::position::{Align, Placement};
use bisque_ui::core::Direction;
use bisque_ui::core::Side;
use bisque_ui::{
    Autocomplete, Button, Collection, Combobox, ComboboxLook, ContextMenu, Dialog, HoverCard, Item, Locale, MenuButton, MenuParts, Menubar, Select, Tooltip,
};
use egui::accesskit::Role;
use egui::{pos2, vec2, Align2, Event, Key, Modifiers, Rect, Sense, Ui, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

/// Those whose side and alignment the app chooses.
const CHOOSE: [&str; 5] = ["popover", "menu", "select", "tooltip", "card"];
/// Those that have their own.
const FIXED: [&str; 6] = ["submenu", "menubar", "vertical menubar", "context", "combobox", "autocomplete"];

/// Those with a field that searches them.
const SEARCH: [&str; 2] = ["menu with search", "select with search"];

const SIDES: [Side; 4] = [Side::Bottom, Side::Top, Side::Right, Side::Left];
const ALIGNS: [Align; 3] = [Align::Start, Align::Center, Align::End];
const SPOTS: [Align2; 9] = [
    Align2::LEFT_TOP,
    Align2::CENTER_TOP,
    Align2::RIGHT_TOP,
    Align2::LEFT_CENTER,
    Align2::CENTER_CENTER,
    Align2::RIGHT_CENTER,
    Align2::LEFT_BOTTOM,
    Align2::CENTER_BOTTOM,
    Align2::RIGHT_BOTTOM,
];

const ROOMY: Vec2 = vec2(640.0, 520.0);
/// WCAG 1.4.10: what is left of a window of 1280 by 1024 at 400%.
const SMALL: Vec2 = vec2(320.0, 256.0);
/// Too low for a popover beside its trigger.
const TINY: Vec2 = vec2(200.0, 120.0);
/// Too low for one row above or below a trigger in the middle.
const LOW: Vec2 = vec2(200.0, 80.0);
const TRIGGER: Vec2 = vec2(80.0, 26.0);
/// A menu around a submenu's item: three rows, the item in the middle.
const PARENT: Vec2 = vec2(90.0, 78.0);
const ROW: f32 = 26.0;
/// What stays free at the window's edges.
const EDGE: f32 = 5.0;
/// Lists and menus that stay on the side they open on, or the opposite one, and scroll there.
const DROPDOWNS: [&str; 8] = ["menu", "select", "menubar", "vertical menubar", "combobox", "autocomplete", "menu with search", "select with search"];
/// Beside a trigger with less than this a popover goes over it, instead of being that low.
const LEAST: f32 = 120.0;

struct S {
    kind: &'static str,
    rtl: bool,
    at: Align2,
    /// The app's choice; none: the component's own.
    place: Option<(Placement, f32)>,
    /// The popup's content, in rows.
    size: Vec2,
    /// Two controls to a row.
    pairs: bool,
    /// The trigger is in a popover of its own.
    nested: bool,
    open: bool,
    outer: bool,
    items: Collection<usize>,
    chosen: Option<usize>,
    text: String,
    /// What the popup is anchored to.
    trigger: Rect,
}

impl S {
    fn rows(&self) -> usize {
        (self.size.y / ROW).round() as usize
    }
}

/// Nothing but sizes.
struct Look {
    width: f32,
    most: f32,
    input: Rect,
}

impl<K> ComboboxLook<K> for Look {
    fn size(&self, _: &Ui) -> Vec2 {
        vec2(self.width, TRIGGER.y)
    }
    fn option_height(&self, _: &Ui) -> f32 {
        ROW
    }
    fn max_popup_height(&self) -> f32 {
        self.most
    }
    fn input(&mut self, _: &Ui, rect: Rect, _: &InputState) {
        self.input = rect;
    }
    fn trigger(&mut self, _: &Ui, _: Rect, _: &TriggerState) {}
    fn popup(&mut self, _: &Ui, _: Rect) {}
    fn option(&mut self, _: &Ui, _: Rect, _: &Item<K>, _: &OptionState) {}
    fn empty(&mut self, _: &Ui, _: Rect, _: &str) {}
}

fn space(ui: &mut Ui, size: Vec2) {
    ui.allocate_exact_size(size, Sense::hover());
}

fn row_name(i: usize) -> String {
    format!("Row {i}")
}

fn buttons(ui: &mut Ui, rows: usize, width: f32, pairs: bool) {
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    for i in (0..rows).filter(|_| pairs) {
        ui.horizontal(|ui| {
            for name in [row_name(2 * i), row_name(2 * i + 1)] {
                Button::new(name).show(ui, |ui, _| space(ui, vec2(width / 2.0, ROW)));
            }
        });
    }
    for i in (0..rows).filter(|_| !pairs) {
        Button::new(row_name(i)).show(ui, |ui, _| space(ui, vec2(width, ROW)));
    }
}

fn items(ui: &mut Ui, m: &mut MenuParts, rows: usize, width: f32) {
    for i in (0..rows).filter(|i| m.matches(&row_name(*i))).collect::<Vec<_>>() {
        m.item(ui, row_name(i), false, |ui, _| space(ui, vec2(width, ROW)));
    }
}

fn anchor(ui: &mut Ui, s: &mut S) {
    let ctx = ui.ctx().clone();
    let (rows, width, pairs) = (s.rows(), s.size.x, s.pairs);
    let button = |ui: &mut Ui| Button::new("Anchor").show(ui, |ui, _| space(ui, TRIGGER));
    match s.kind {
        "popover" => {
            let out = button(ui);
            s.open ^= out.pressed.is_some();
            s.trigger = out.response.rect;
            let mut popover = Dialog::popover("p", &mut s.open).label("P").trigger(&out.response);
            if let Some((place, gap)) = s.place {
                popover = popover.placement(place, gap);
            }
            popover.show(&ctx, |ui, _| buttons(ui, rows, width, pairs));
        }
        "menu" | "menu with search" => {
            let searches = s.kind != "menu";
            let mut menu = MenuButton::new("Anchor");
            if let Some((place, gap)) = s.place {
                menu = menu.placement(place, gap);
            }
            let content = |ui: &mut Ui, m: &mut MenuParts| {
                if searches {
                    m.search(ui, |ui, edit| ui.add_sized(vec2(width, ROW), edit), |ui, m| items(ui, m, rows, width));
                } else {
                    items(ui, m, rows, width);
                }
            };
            s.trigger = menu.show(ui, |ui, _| space(ui, TRIGGER), content).response.rect;
        }
        "submenu" => {
            let half = vec2(PARENT.x, ROW);
            let out = MenuButton::new("Anchor").show(
                ui,
                |ui, _| space(ui, TRIGGER),
                |ui, m| {
                    m.item(ui, "Above", false, |ui, _| space(ui, half));
                    let more = m.submenu(ui, "More", false, |ui, _| space(ui, half), |ui, m| items(ui, m, rows, width));
                    m.item(ui, "Below", false, |ui, _| space(ui, half));
                    more.response.rect
                },
            );
            s.trigger = out.inner.unwrap_or(s.trigger);
        }
        "menubar" | "vertical menubar" => {
            let bar = Menubar::new("Bar");
            let bar = if s.kind == "menubar" { bar } else { bar.vertical() };
            bar.show(ui, |ui, bar| {
                let out = bar.menu(ui, "Anchor", false, |ui, _| space(ui, TRIGGER), |ui, m| items(ui, m, rows, width));
                s.trigger = out.response.rect;
            });
        }
        "context" => {
            let out = button(ui);
            s.trigger = out.response.rect;
            ContextMenu::new("Menu").show(&out.response, |ui, m| items(ui, m, rows, width));
        }
        "select" | "select with search" => {
            let mut select = Select::single("Anchor", &s.items, &mut s.chosen).rows(ROW, s.size.y).width(width);
            if let Some((place, gap)) = s.place {
                select = select.placement(place, gap);
            }
            if s.kind != "select" {
                select = select.search(|ui, edit| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add_sized(vec2(ui.available_width(), ROW), edit)
                });
            }
            s.trigger = select.show(ui, |ui, _| space(ui, TRIGGER), |_, _, _| {}).response.rect;
        }
        "combobox" | "autocomplete" => {
            let mut look = Look { width: TRIGGER.x, most: s.size.y, input: Rect::NOTHING };
            if s.kind == "combobox" {
                Combobox::new("Anchor", &s.items, &mut s.chosen).show(ui, &mut look);
            } else {
                Autocomplete::new("Anchor", &s.items, &mut s.text).show(ui, &mut look);
            }
            s.trigger = look.input;
        }
        "tooltip" => {
            let out = button(ui);
            s.trigger = out.response.rect;
            let mut tip = Tooltip::new("Tip");
            if let Some((place, gap)) = s.place {
                tip = tip.placement(place, gap);
            }
            tip.show(&ctx, &out.response, |ui, _| space(ui, s.size));
        }
        "card" => {
            let out = button(ui);
            s.trigger = out.response.rect;
            let mut card = HoverCard::new("P").config(HoverConfig { open_delay: 0.0, ..HoverConfig::HOVER_CARD });
            if let Some((place, gap)) = s.place {
                card = card.placement(place, gap);
            }
            card.show(&ctx, &out.response, |ui, _| buttons(ui, rows, width, pairs));
        }
        other => panic!("{other}"),
    }
}

fn scene(ui: &mut Ui, s: &mut S) {
    bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(if s.rtl { Direction::Rtl } else { Direction::Ltr }));
    let at = s.at.align_size_within_rect(TRIGGER, ui.ctx().content_rect());
    ui.scope_builder(egui::UiBuilder::new().id_salt("spot").max_rect(at), |ui| {
        if !s.nested {
            anchor(ui, s);
            return;
        }
        let out = Button::new("Outer").show(ui, |ui, _| space(ui, TRIGGER));
        let mut open = s.outer;
        open |= out.pressed.is_some();
        Dialog::popover("outer", &mut open).label("O").trigger(&out.response).show(&ui.ctx().clone(), |ui, _| anchor(ui, s));
        s.outer = open;
    });
}

type U = User<'static, S>;

fn user(kind: &'static str, window: Vec2, rtl: bool) -> U {
    let s = S {
        kind,
        rtl,
        at: Align2::CENTER_CENTER,
        place: None,
        size: vec2(100.0, 2.0 * ROW),
        pairs: false,
        nested: false,
        open: false,
        outer: false,
        items: Collection::new(vec![]),
        chosen: None,
        text: String::new(),
        trigger: Rect::NOTHING,
    };
    let h = Harness::builder().with_size(window).with_step_dt(1.0 / 20.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    // (Rows cut off by a list that scrolls are smaller than the lint allows.)
    User::new_unchecked(h)
}

fn popup(u: &U) -> Option<Rect> {
    let (role, name) = match u.state().kind {
        "popover" | "card" => (Role::Dialog, "P"),
        "menu" | "menubar" | "vertical menubar" => (Role::Menu, "Anchor"),
        "submenu" => (Role::Menu, "More"),
        "context" => (Role::Menu, "Menu"),
        "menu with search" | "select with search" => (Role::Dialog, "Anchor"),
        "select" | "combobox" | "autocomplete" => (Role::ListBox, "Anchor"),
        _ => (Role::Tooltip, "Tip"),
    };
    let found = u.query_all_by_role(role).find(|n| n.accesskit_node().label().as_deref() == Some(name)).map(|n| n.rect());
    found
}

/// Presses `key` and runs some frames. Whatever is seen of the popup is noted, on every frame.
fn press(u: &mut U, modifiers: Modifiers, key: Key, seen: &mut Vec<Rect>) {
    for frame in 0..5 {
        if frame < 2 {
            u.input_mut().events.push(Event::Key { key, physical_key: None, pressed: frame == 0, repeat: false, modifiers });
        }
        u.frames(1);
        seen.extend(popup(u));
    }
}

/// Opens it with the keyboard, with the state `set` gives it. Where it is, and what is wrong with how
/// it got there.
fn open(u: &mut U, set: impl FnOnce(&mut S)) -> (Option<Rect>, Vec<String>) {
    for _ in 0..4 {
        u.key(Key::Escape);
    }
    u.ctx.memory_mut(|m| {
        if let Some(f) = m.focused() {
            m.surrender_focus(f)
        }
    });
    let s = u.state_mut();
    (s.open, s.outer, s.chosen, s.place, s.nested, s.pairs) = (false, false, None, None, false, false);
    s.text.clear();
    set(s);
    s.items = Collection::new((0..s.rows()).map(|i| Item::new(i, row_name(i))).collect());
    u.settle();
    let mut wrong = vec![];
    if popup(u).is_some() {
        wrong.push("it didn't close".to_owned());
    }
    let mut seen = vec![];
    let (none, shift) = (Modifiers::NONE, Modifiers::SHIFT);
    press(u, none, Key::Tab, &mut seen);
    if u.state().nested {
        press(u, none, Key::Enter, &mut seen);
    }
    match u.state().kind {
        "popover" | "menu" | "menubar" | "select" | "menu with search" | "select with search" => press(u, none, Key::Enter, &mut seen),
        "submenu" => {
            press(u, none, Key::Enter, &mut seen);
            press(u, none, Key::ArrowDown, &mut seen);
            press(u, none, Key::Enter, &mut seen);
        }
        "vertical menubar" => press(u, none, if u.state().rtl { Key::ArrowLeft } else { Key::ArrowRight }, &mut seen),
        "context" => press(u, shift, Key::F10, &mut seen),
        "combobox" | "autocomplete" => press(u, none, Key::ArrowDown, &mut seen),
        _ => {}
    }
    u.frames(5);
    let Some(&last) = seen.last() else { return (None, vec!["it didn't open".to_owned()]) };
    if let Some(r) = seen.iter().find(|r| off(**r, last) > 0.1) {
        wrong.push(format!("first seen at {r:?}, then at {last:?}"));
    }
    if u.output().viewport_output.get(&egui::ViewportId::ROOT).is_some_and(|v| v.repaint_delay.is_zero()) {
        wrong.push("it goes on asking for frames".to_owned());
    }
    (popup(u), wrong)
}

fn off(a: Rect, b: Rect) -> f32 {
    (a.min - b.min).abs().max((a.max - b.max).abs()).max_elem()
}

/// Where a popup of `size` goes with room on every side: `gap` points off that side, and along it with
/// the edges where the text starts lined up, or the middles, or the edges where it ends.
fn promised(t: Rect, size: Vec2, place: Placement, gap: f32, rtl: bool) -> Rect {
    let above_or_below = matches!(place.side, Side::Top | Side::Bottom);
    let along = |lo: f32, hi: f32, len: f32| match place.align {
        Align::Center => (lo + hi - len) / 2.0,
        Align::Start if above_or_below && rtl => hi - len,
        Align::End if !(above_or_below && rtl) => hi - len,
        _ => lo,
    };
    let min = match place.side {
        Side::Bottom => pos2(along(t.left(), t.right(), size.x), t.bottom() + gap),
        Side::Top => pos2(along(t.left(), t.right(), size.x), t.top() - gap - size.y),
        Side::Right => pos2(t.right() + gap, along(t.top(), t.bottom(), size.y)),
        Side::Left => pos2(t.left() - gap - size.x, along(t.top(), t.bottom(), size.y)),
    };
    Rect::from_min_size(min, size)
}

/// Where each goes when the app says nothing, as documented.
fn own(kind: &str, rtl: bool) -> (Placement, f32) {
    match kind {
        "popover" | "menu" | "select" | "menu with search" | "select with search" => (Placement::BOTTOM_START, 4.0),
        "tooltip" => (Placement::TOP, 6.0),
        "card" => (Placement::BOTTOM, 6.0),
        "submenu" | "vertical menubar" => (if rtl { Placement::LEFT_START } else { Placement::RIGHT_START }, 2.0),
        _ => (Placement::BOTTOM_START, 2.0),
    }
}

/// What is between the trigger and the window's edge on that side, without the free edge and the gap.
fn room(t: Rect, window: Vec2, side: Side, gap: f32) -> f32 {
    let all = match side {
        Side::Bottom => window.y - t.bottom(),
        Side::Top => t.top(),
        Side::Right => window.x - t.right(),
        Side::Left => t.left(),
    };
    all - gap - EDGE
}

/// The first side that has room for all of it, of those it may take: the one asked for, the opposite,
/// and then below before above, or first where the text ends. A dropdown goes from above or below to
/// no other side.
fn side_for(kind: &str, t: Rect, size: Vec2, window: Vec2, asked: Side, gap: f32, rtl: bool) -> Option<Side> {
    let (end, start) = if rtl { (Side::Left, Side::Right) } else { (Side::Right, Side::Left) };
    let order = match asked {
        Side::Bottom => [Side::Bottom, Side::Top, end, start],
        Side::Top => [Side::Top, Side::Bottom, end, start],
        Side::Right => [Side::Right, Side::Left, Side::Bottom, Side::Top],
        Side::Left => [Side::Left, Side::Right, Side::Bottom, Side::Top],
    };
    let upright = matches!(asked, Side::Top | Side::Bottom);
    order.into_iter().take(if upright && DROPDOWNS.contains(&kind) { 2 } else { 4 }).find(|side| {
        let need = if matches!(side, Side::Top | Side::Bottom) { size.y } else { size.x };
        room(t, window, *side, gap) >= need - 0.01
    })
}

/// How large a dropdown is that wants `size`, and its side: whole where that fits, or as high as the
/// larger of the rooms above and below. None: there isn't even room for a row.
fn dropped(kind: &str, t: Rect, size: Vec2, window: Vec2, asked: Side, gap: f32, rtl: bool) -> Option<(Side, Vec2)> {
    let size = vec2(size.x.min(window.x - 2.0 * EDGE), size.y.min(window.y - 2.0 * EDGE));
    if let Some(side) = side_for(kind, t, size, window, asked, gap, rtl) {
        return Some((side, size));
    }
    let (above, below) = (room(t, window, Side::Top, gap), room(t, window, Side::Bottom, gap));
    let side = if above > below || (above == below && asked == Side::Top) { Side::Top } else { Side::Bottom };
    let least = if kind.ends_with("search") { 2.0 * ROW } else { ROW };
    (above.max(below) >= least).then_some((side, vec2(size.x, above.max(below))))
}

/// Moved along its trigger into the window, but not so far that it leaves the trigger.
fn slid(r: Rect, t: Rect, window: Vec2, side: Side) -> Rect {
    let min = r.min.to_vec2().min(window - Vec2::splat(EDGE) - r.size()).max(Vec2::splat(EDGE)).to_pos2();
    let min = min.max(t.min - r.size()).min(t.max);
    let min = if matches!(side, Side::Top | Side::Bottom) { pos2(min.x, r.top()) } else { pos2(r.left(), min.y) };
    Rect::from_min_size(min, r.size())
}

/// What is wrong with where a popup is that fits on one side of its trigger at least.
fn misplaced(kind: &str, r: Rect, t: Rect, window: Vec2, (place, gap): (Placement, f32), rtl: bool) -> Option<String> {
    let Some(side) = side_for(kind, t, r.size(), window, place.side, gap, rtl) else { return Some(format!("{r:?} at {t:?}, where it doesn't fit")) };
    misaligned(r, t, window, Placement::new(side, place.align), gap, rtl)
}

/// What is wrong with where a popup is that is to be on this side.
fn misaligned(r: Rect, t: Rect, window: Vec2, place: Placement, gap: f32, rtl: bool) -> Option<String> {
    let side = place.side;
    let at = |align| promised(t, r.size(), Placement::new(side, align), gap, rtl);
    let asked = at(place.align);
    // Along the trigger it lines up as asked. Where the window ends before that, it lines up with the
    // other edge, or slides just as far as it must.
    let mut right = vec![slid(asked, t, window, side)];
    if off(asked, slid(asked, t, window, side)) > 0.01 && place.align != Align::Center {
        right.push(slid(at(if place.align == Align::Start { Align::End } else { Align::Start }), t, window, side));
    }
    // (A middle can be between two pixels.)
    right.iter().all(|w| off(r, *w) > 0.6).then(|| format!("{r:?} at {t:?}, not {side:?} at {right:?}"))
}

fn report(problems: &[String]) {
    assert!(problems.is_empty(), "{} problems\n{}", problems.len(), problems.join("\n"));
}

fn placements() -> impl Iterator<Item = Placement> {
    SIDES.into_iter().flat_map(|side| ALIGNS.map(|align| Placement::new(side, align)))
}

#[test]
fn with_room_it_is_on_the_side_and_edge_the_app_chose() {
    let mut problems = vec![];
    for kind in CHOOSE {
        for rtl in [false, true] {
            let mut u = user(kind, ROOMY, rtl);
            for place in placements() {
                let (r, wrong) = open(&mut u, |s| s.place = Some((place, 9.0)));
                let case = format!("{kind}, {place:?}, rtl: {rtl}");
                problems.extend(wrong.into_iter().map(|w| format!("{case}: {w}")));
                let (Some(r), t) = (r, u.state().trigger) else { continue };
                let want = promised(t, u.state().size, place, 9.0, rtl);
                if off(r, want) > 0.6 {
                    problems.push(format!("{case}: {r:?} at {t:?}, not {want:?}"));
                }
            }
        }
    }
    report(&problems);
}

#[test]
fn with_room_each_kind_has_the_place_it_is_documented_with() {
    let mut problems = vec![];
    for kind in CHOOSE.into_iter().chain(FIXED) {
        for rtl in [false, true] {
            let mut u = user(kind, ROOMY, rtl);
            let (r, wrong) = open(&mut u, |_| {});
            let case = format!("{kind}, rtl: {rtl}");
            problems.extend(wrong.into_iter().map(|w| format!("{case}: {w}")));
            let (Some(r), t) = (r, u.state().trigger) else { continue };
            let (place, gap) = own(kind, rtl);
            // (The lists of the text fields are as wide as the field.)
            let size = if ["combobox", "autocomplete"].contains(&kind) { vec2(TRIGGER.x, u.state().size.y) } else { u.state().size };
            let want = promised(t, size, place, gap, rtl);
            if off(r, want) > 0.6 {
                problems.push(format!("{case}: {r:?} at {t:?}, not {want:?}"));
            }
        }
    }
    report(&problems);
}

/// Floating UI `flip` and `shift`. (A side it needn't leave, it stays on.)
#[test]
fn without_room_there_it_takes_the_next_side_that_has_it() {
    let mut problems = vec![];
    for kind in CHOOSE.into_iter().chain(FIXED) {
        let choices: Vec<_> = if CHOOSE.contains(&kind) { placements().map(|p| Some((p, 9.0))).collect() } else { vec![None] };
        for rtl in [false, true] {
            let mut u = user(kind, SMALL, rtl);
            for at in SPOTS {
                for &place in &choices {
                    let (r, wrong) = open(&mut u, |s| (s.at, s.place) = (at, place));
                    let case = format!("{kind} at {at:?}, {place:?}, rtl: {rtl}");
                    problems.extend(wrong.into_iter().map(|w| format!("{case}: {w}")));
                    let (Some(r), t) = (r, u.state().trigger) else { continue };
                    if !["combobox", "autocomplete"].contains(&kind) && (r.size() - u.state().size).abs().max_elem() > 0.6 {
                        problems.push(format!("{case}: {:?} large, not {:?}", r.size(), u.state().size));
                    }
                    problems.extend(misplaced(kind, r, t, SMALL, place.unwrap_or(own(kind, rtl)), rtl).map(|w| format!("{case}: {w}")));
                }
            }
        }
    }
    report(&problems);
}

/// Its trigger is in a popover, which is at the edge itself.
#[test]
fn a_popup_in_a_popover_finds_its_place_too() {
    let mut problems = vec![];
    for kind in CHOOSE.into_iter().chain(FIXED) {
        for rtl in [false, true] {
            let mut u = user(kind, SMALL, rtl);
            for at in SPOTS {
                let (r, wrong) = open(&mut u, |s| (s.at, s.nested) = (at, true));
                let case = format!("{kind} in a popover at {at:?}, rtl: {rtl}");
                problems.extend(wrong.into_iter().map(|w| format!("{case}: {w}")));
                let (Some(r), t) = (r, u.state().trigger) else { continue };
                if !u.state().outer {
                    problems.push(format!("{case}: the popover around it closed"));
                }
                problems.extend(misplaced(kind, r, t, SMALL, own(kind, rtl), rtl).map(|w| format!("{case}: {w}")));
            }
        }
    }
    report(&problems);
}

/// On a right-click the pointer is what it is anchored to.
#[test]
fn a_context_menu_opens_at_the_pointer_wherever_that_is() {
    let mut problems = vec![];
    for rtl in [false, true] {
        for at in SPOTS {
            let mut u = user("context", SMALL, rtl);
            u.state_mut().at = at;
            u.settle();
            let spot = u.state().trigger;
            for pointer in SPOTS.map(|p| p.pos_in_rect(&spot.shrink(1.0))) {
                u.press_at(pointer, egui::PointerButton::Secondary);
                u.release_at(pointer, egui::PointerButton::Secondary);
                let case = format!("at {pointer:?}, rtl: {rtl}");
                let Some(r) = popup(&u) else {
                    problems.push(format!("{case}: it didn't open"));
                    continue;
                };
                let point = Rect::from_min_size(pointer, Vec2::ZERO);
                problems.extend(misplaced("context", r, point, SMALL, own("context", rtl), rtl).map(|w| format!("{case}: {w}")));
                u.key(Key::Escape);
            }
        }
    }
    report(&problems);
}

/// The control the keys are on: the focus, or the option a field or list says is current.
fn current(u: &U) -> Option<(String, Rect)> {
    let id = u.ctx.memory(|m| m.focused())?.accesskit_id();
    let node = u.query_by(|n| n.locate().0 == id)?;
    let of = node.accesskit_node().active_descendant().map(|n| n.locate().0);
    let node = of.and_then(|id| u.query_by(move |n| n.locate().0 == id)).unwrap_or(node);
    Some((node.accesskit_node().label()?, node.rect()))
}

/// Goes through its rows with the keys. Which come into view, and which don't.
fn walk(u: &mut U, r: Rect, rows: usize) -> Vec<String> {
    let mut problems = vec![];
    let mut reached = std::collections::BTreeSet::new();
    for _ in 0..rows + 1 {
        if let Some((row, r2)) = current(u).filter(|(n, _)| n.starts_with("Row")) {
            if !r.expand(0.6).contains_rect(r2) {
                problems.push(format!("{row} is current but out of view: {r2:?} in {r:?}"));
            }
            reached.insert(row);
        }
        if reached.len() == rows {
            break;
        }
        u.key(if ["popover", "card"].contains(&u.state().kind) { Key::Tab } else { Key::ArrowDown });
        u.frames(3);
    }
    if reached.len() < rows {
        problems.push(format!("only {} of {rows} rows reached", reached.len()));
    }
    problems
}

/// WCAG 1.4.10, 2.1.1, 2.4.11: it is in the window, as large as there is room for, and the keys reach
/// every row and bring it into view.
#[test]
fn with_no_room_on_any_side_all_of_it_can_still_be_reached() {
    let mut problems = vec![];
    let cases = [
        ("tall", SMALL, vec2(100.0, 12.0 * ROW), false),
        ("wide and low", SMALL, vec2(240.0, 5.0 * ROW), false),
        ("wide and low, right-to-left", SMALL, vec2(240.0, 5.0 * ROW), true),
        ("in a tiny window, large", TINY, vec2(150.0, 6.0 * ROW), false),
        ("in a low window, small", LOW, vec2(150.0, 3.0 * ROW), false),
    ];
    for kind in CHOOSE.into_iter().chain(FIXED).chain(SEARCH) {
        let choices: Vec<_> = if CHOOSE.contains(&kind) { SIDES.map(|s| Some((Placement::new(s, Align::Start), 9.0))).to_vec() } else { vec![None] };
        for (name, size, content, rtl) in cases {
            if kind == "tooltip" && content.y > size.y {
                // (Its text wraps, and it has no controls to reach: `overlay_layout.rs`.)
                continue;
            }
            let mut u = user(kind, size, rtl);
            let mut tried = vec![];
            for at in SPOTS {
                for &place in &choices {
                    let (r, wrong) = open(&mut u, |s| (s.at, s.place, s.size) = (at, place, content));
                    let case = format!("{name} {kind} at {at:?}, {place:?}");
                    problems.extend(wrong.into_iter().map(|w| format!("{case}: {w}")));
                    let (Some(r), t) = (r, u.state().trigger) else { continue };
                    let window = Rect::from_min_size(egui::Pos2::ZERO, size);
                    // (A tooltip goes to the very edge before it is cut off.)
                    if !window.shrink(if kind == "tooltip" { 0.0 } else { EDGE - 0.6 }).contains_rect(r) {
                        problems.push(format!("{case}: out of the window: {r:?} at {t:?}"));
                    }
                    let (place, gap) = place.unwrap_or(own(kind, rtl));
                    if DROPDOWNS.contains(&kind) {
                        let mut whole = content;
                        if ["combobox", "autocomplete"].contains(&kind) {
                            whole.x = TRIGGER.x;
                        } else if kind.ends_with("search") {
                            whole.y += ROW;
                        }
                        if let Some((side, want)) = dropped(kind, t, whole, size, place.side, gap, rtl) {
                            if (r.size() - want).abs().max_elem() > 0.6 {
                                problems.push(format!("{case}: {:?} large at {t:?}, not {want:?}", r.size()));
                            }
                            problems.extend(misaligned(r, t, size, Placement::new(side, place.align), gap, rtl).map(|w| format!("{case}: {w}")));
                        } else {
                            // Over its trigger: as high as the window, but a field keeps what it can.
                            let high = if whole.x == TRIGGER.x { ROW } else { whole.y.min(size.y - 2.0 * EDGE) };
                            if (r.height() - high).abs() > 0.6 {
                                problems.push(format!("{case}: over {t:?} it is {} high, not {high}", r.height()));
                            }
                        }
                    }
                    // One that doesn't scroll needs room for all of it.
                    let least = match kind {
                        "tooltip" => content.y,
                        "popover" | "card" => LEAST,
                        _ if kind.ends_with("search") => 2.0 * ROW,
                        _ => ROW,
                    };
                    let beside = [Side::Top, Side::Bottom].iter().any(|s| room(t, size, *s, gap) >= least);
                    if beside && r.shrink(0.6).intersects(t) {
                        problems.push(format!("{case}: over its trigger: {r:?} on {t:?}"));
                    }
                    // Many choices end in the same place: its rows are tried once.
                    if kind == "tooltip" || tried.contains(&(r, t)) {
                        continue;
                    }
                    tried.push((r, t));
                    let rows = u.state().rows();
                    problems.extend(walk(&mut u, r, rows).into_iter().map(|w| format!("{case}: {w}")));
                }
            }
        }
    }
    report(&problems);
}

/// The field of a search is part of the popup: the whole finds its place, also after typing.
#[test]
fn a_popup_with_a_search_field_finds_its_place() {
    let mut problems = vec![];
    for kind in SEARCH {
        for rtl in [false, true] {
            let mut u = user(kind, SMALL, rtl);
            for at in SPOTS {
                let (r, wrong) = open(&mut u, |s| s.at = at);
                let case = format!("{kind} at {at:?}, rtl: {rtl}");
                problems.extend(wrong.into_iter().map(|w| format!("{case}: {w}")));
                let (Some(r), t) = (r, u.state().trigger) else { continue };
                if (r.size() - vec2(100.0, 3.0 * ROW)).abs().max_elem() > 0.6 {
                    problems.push(format!("{case}: {:?} large", r.size()));
                }
                problems.extend(misplaced(kind, r, t, SMALL, own(kind, rtl), rtl).map(|w| format!("{case}: {w}")));
                u.type_text("1");
                u.frames(3);
                let Some(r) = popup(&u) else { continue };
                if current(&u).is_none_or(|(name, at)| name != "Row 1" || !r.expand(0.6).contains_rect(at)) {
                    problems.push(format!("{case}: the match is not in view"));
                }
                problems.extend(misplaced(kind, r, t, SMALL, own(kind, rtl), rtl).map(|w| format!("{case}, typing: {w}")));
            }
        }
    }
    report(&problems);
}

/// Floating UI `decimal-size`, `scale`: on whole pixels, which are not whole points here.
#[test]
fn at_another_scale_it_is_as_near_as_the_pixels_allow() {
    let mut problems = vec![];
    for kind in CHOOSE.into_iter().chain(FIXED).chain(SEARCH) {
        for scale in [1.25, 1.5] {
            let mut u = user(kind, SMALL, false);
            u.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(scale);
            u.frames(2);
            assert_eq!((u.ctx.pixels_per_point(), u.ctx.content_rect().size()), (scale, SMALL));
            for at in [Align2::LEFT_TOP, Align2::CENTER_CENTER, Align2::RIGHT_BOTTOM] {
                let (r, wrong) = open(&mut u, |s| s.at = at);
                let case = format!("{kind} at {at:?}, scale {scale}");
                problems.extend(wrong.into_iter().map(|w| format!("{case}: {w}")));
                let (Some(r), t) = (r, u.state().trigger) else { continue };
                let pixels = r.min.to_vec2() * scale;
                if (pixels - pixels.round()).abs().max_elem() > 0.1 {
                    problems.push(format!("{case}: between two pixels: {r:?}"));
                }
                problems.extend(misplaced(kind, r, t, SMALL, own(kind, false), false).map(|w| format!("{case}: {w}")));
                let rows = u.state().rows();
                if kind != "tooltip" {
                    problems.extend(walk(&mut u, r.expand(0.4), rows).into_iter().map(|w| format!("{case}: {w}")));
                }
            }
        }
    }
    report(&problems);
}

/// WCAG 1.4.10: content with a width of its own, wider than the window. It is in the window, and what
/// is cut off comes into view: with Tab, or by the wheel.
#[test]
fn what_is_wider_than_the_window_can_be_reached() {
    let mut problems = vec![];
    for kind in ["popover", "card", "menu", "menubar", "vertical menubar", "submenu", "context", "select", "menu with search", "select with search"] {
        for rtl in [false, true] {
            let mut u = user(kind, SMALL, rtl);
            for (rows, at) in [(2.0, Align2::CENTER_TOP), (2.0, Align2::RIGHT_CENTER), (12.0, Align2::LEFT_BOTTOM)] {
                let pairs = ["popover", "card"].contains(&kind);
                let (r, wrong) = open(&mut u, |s| (s.at, s.size, s.pairs) = (at, vec2(500.0, rows * ROW), pairs));
                let case = format!("{kind} at {at:?}, {rows} rows, rtl: {rtl}");
                problems.extend(wrong.into_iter().map(|w| format!("{case}: {w}")));
                let (Some(r), t) = (r, u.state().trigger) else { continue };
                if !Rect::from_min_size(egui::Pos2::ZERO, SMALL).shrink(EDGE - 0.6).contains_rect(r) || r.width() < SMALL.x - 2.0 * EDGE - 0.6 {
                    problems.push(format!("{case}: it doesn't have the width of the window: {r:?}"));
                }
                if r.shrink(0.6).intersects(t) {
                    problems.push(format!("{case}: over its trigger: {r:?} on {t:?}"));
                }
                if pairs {
                    problems.extend(walk(&mut u, r, 2 * rows as usize).into_iter().map(|w| format!("{case}: {w}")));
                } else if kind.starts_with("select") {
                    problems.extend(walk(&mut u, r, rows as usize).into_iter().map(|w| format!("{case}: {w}")));
                } else {
                    // To one end and to the other.
                    for by in [-600.0, 600.0] {
                        u.wheel_at(r.center(), vec2(by, 0.0));
                        u.frames(20);
                        let row = u.rect("Row 0");
                        let end = if by < 0.0 { row.right() - r.right() } else { row.left() - r.left() };
                        if end.abs() > 0.6 {
                            problems.push(format!("{case}: the wheel by {by} leaves the row at {row:?} in {r:?}"));
                        }
                    }
                }
            }
        }
    }
    report(&problems);
}

/// A bar that takes room of its own is part of how high the popup is: it isn't over the trigger.
#[test]
fn a_solid_bar_at_the_bottom_leaves_the_trigger_free() {
    for (kind, gap) in [("popover", 4.0), ("card", 6.0)] {
        let mut u = user(kind, SMALL, false);
        u.ctx.all_styles_mut(|s| s.spacing.scroll = egui::style::ScrollStyle::solid());
        let bar = u.ctx.global_style().spacing.scroll.allocated_width();
        assert!(bar > 5.0);
        for _ in 0..2 {
            let (r, wrong) = open(&mut u, |s| (s.at, s.size, s.pairs) = (Align2::CENTER_BOTTOM, vec2(500.0, 2.0 * ROW), true));
            assert_eq!(wrong, Vec::<String>::new(), "{kind}");
            let (r, t) = (r.expect(kind), u.state().trigger);
            assert!((r.bottom() - (t.top() - gap - bar)).abs() < 0.6, "{kind}: {r:?} above {t:?}, bar {bar}");
        }
    }
}

/// Text beside such content wraps in the window, it starts where the text does, and with nothing in
/// it to go to, the arrow keys scroll it.
#[test]
fn a_dialog_with_a_wide_picture_scrolls_sideways_by_key() {
    struct D {
        rtl: bool,
        wide: f32,
        text: Rect,
        picture: Rect,
        clip: Rect,
    }
    for rtl in [false, true] {
        let show = |ui: &mut Ui, d: &mut D| {
            bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(if d.rtl { Direction::Rtl } else { Direction::Ltr }));
            Dialog::new("d", &mut true).label("D").show(&ui.ctx().clone(), |ui, _| {
                d.text = ui.label("A long sentence that has more to say than fits on one line of a window as small as this one").rect;
                d.picture = ui.allocate_exact_size(vec2(d.wide, 40.0), Sense::hover()).0;
                d.clip = ui.clip_rect();
            });
        };
        let d = D { rtl, wide: 700.0, text: Rect::NOTHING, picture: Rect::NOTHING, clip: Rect::NOTHING };
        let h = Harness::builder().with_size(SMALL).with_step_dt(1.0 / 20.0).build_ui_state(show, d);
        bisque_ui::install(&h.ctx);
        let mut u = User::new_unchecked(h);
        u.frames(10);
        let (left, right) = (EDGE, SMALL.x - EDGE);
        let d = u.state();
        assert!(d.text.width() <= SMALL.x - 2.0 * EDGE + 0.6 && d.text.height() > 20.0, "it wraps: {:?}", d.text);
        let start = if rtl { d.picture.right() - right } else { d.picture.left() - left };
        assert!(start.abs() < 0.6, "rtl {rtl}: it starts at {:?}", d.picture);
        let (there, back) = if rtl { (Key::ArrowLeft, Key::ArrowRight) } else { (Key::ArrowRight, Key::ArrowLeft) };
        for (key, at_right) in [(there, !rtl), (back, rtl)] {
            for _ in 0..8 {
                u.key(key);
                u.frames(8);
            }
            let p = u.state().picture;
            let end = if at_right { p.right() - right } else { p.left() - left };
            assert!(end.abs() < 0.6, "rtl {rtl}, {key:?}: {p:?}");
        }
        // One that fits is not cut off at its edges (its shadow would be), and has its own width.
        u.state_mut().wide = 200.0;
        u.frames(10);
        let d = u.state();
        assert!(d.clip.contains_rect(Rect::from_min_size(egui::Pos2::ZERO, SMALL)), "{:?}", d.clip);
        assert_eq!(d.picture.width(), 200.0);
    }
}
