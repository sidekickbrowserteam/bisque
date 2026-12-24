//! Options and headings wider than their list (records 0094, 0097). The popup of a Combobox or
//! Autocomplete is at least as wide as its field and as wide as its options (Base UI and Radix Select:
//! `min-width: var(--anchor-width)`, `max-width: var(--available-width)`). What is wider than the window
//! scrolls sideways.

use std::cell::Cell;
use std::time::{Duration, Instant};

use bisque_test::User;
use bisque_ui::combobox::{InputState, OptionState, TriggerState};
use bisque_ui::core::Direction;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Autocomplete, Collection, Combobox, ComboboxLook, Item, ListBox, Locale, SearchList, Select, Selection};
use egui::accesskit::Role;
use egui::{pos2, vec2, Event, Key, Rect, Sense, Ui, Vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

const FIELD: f32 = 120.0;
const ROW: f32 = 20.0;
const WINDOW: Vec2 = vec2(400.0, 300.0);
/// What stays free at the window's edges.
const EDGE: f32 = 5.0;

/// Every option is 60 points wide, or as `wide` says.
struct Look {
    /// It says how wide its options are.
    says: bool,
    wide: Vec<(usize, f32)>,
    asked: Cell<usize>,
    field: Rect,
    popup: Option<Rect>,
    /// The options painted this frame: where, and what shows of the list.
    seen: Vec<(usize, Rect, Rect)>,
}

impl ComboboxLook<usize> for Look {
    fn size(&self, _: &Ui) -> Vec2 {
        vec2(FIELD, 26.0)
    }
    fn option_height(&self, _: &Ui) -> f32 {
        ROW
    }
    fn max_popup_height(&self) -> f32 {
        6.0 * ROW
    }
    fn option_width(&self, _: &Ui, item: &Item<usize>) -> Option<f32> {
        self.asked.set(self.asked.get() + 1);
        self.says.then(|| self.wide.iter().find(|(k, _)| *k == item.key).map_or(60.0, |(_, w)| *w))
    }
    fn input(&mut self, _: &Ui, rect: Rect, _: &InputState) {
        self.field = rect;
    }
    fn trigger(&mut self, _: &Ui, _: Rect, _: &TriggerState) {}
    fn popup(&mut self, ui: &Ui, rect: Rect) {
        self.popup = (ui.is_visible() && !ui.is_sizing_pass()).then_some(rect);
    }
    fn option(&mut self, ui: &Ui, rect: Rect, item: &Item<usize>, _: &OptionState) {
        self.seen.push((item.key, rect, ui.clip_rect()));
    }
    fn empty(&mut self, _: &Ui, _: Rect, _: &str) {}
}

struct S {
    kind: &'static str,
    rtl: bool,
    /// Where the field is.
    x: f32,
    items: Collection<usize>,
    given: bool,
    look: Look,
    one: Option<usize>,
    many: Selection<usize>,
    text: String,
}

fn scene(ui: &mut Ui, s: &mut S) {
    bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(if s.rtl { Direction::Rtl } else { Direction::Ltr }));
    let S { kind, x, items, given, look, one, many, text, .. } = s;
    look.seen.clear();
    look.popup = None;
    let at = Rect::from_min_size(pos2(*x, 20.0), vec2(FIELD, 200.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| match *kind {
        "one" => drop(Combobox::new("List", &*items, one).filtered(!*given).show(ui, look)),
        "several" => drop(Combobox::multiple("List", items, many).filtered(!*given).show(ui, look)),
        "chips" => {
            let chips = |ui: &mut Ui, i: &Item<usize>, _: &mut bisque_ui::Tag| drop(ui.label(&i.label));
            drop(Combobox::multiple("List", items, many).chips(chips).show(ui, look));
        }
        "auto" => drop(Autocomplete::new("List", &*items, text).filtered(!*given).show(ui, look)),
        "inline" => drop(Autocomplete::new("List", &*items, text).inline(true).complete_typing(true).show(ui, look)),
        other => panic!("{other}"),
    });
}

fn rows(n: usize) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, format!("Row {i}"))).collect())
}

fn user(kind: &'static str, items: Collection<usize>, set: impl FnOnce(&mut S)) -> User<'static, S> {
    let look = Look { says: true, wide: vec![], asked: Cell::new(0), field: Rect::NOTHING, popup: None, seen: vec![] };
    let mut s = S { kind, rtl: false, x: 20.0, items, given: false, look, one: None, many: Selection::new(), text: String::new() };
    set(&mut s);
    let h = Harness::builder().with_size(WINDOW).with_step_dt(1.0 / 20.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab_to("List");
    u
}

fn open(u: &mut User<'static, S>) -> Rect {
    u.key(Key::ArrowDown);
    u.settle();
    popup(u)
}

fn popup(u: &User<'static, S>) -> Rect {
    u.state().look.popup.expect("a popup")
}

fn drawn(u: &User<'static, S>, key: usize) -> Rect {
    let seen = &u.state().look.seen;
    seen.iter().find(|(k, ..)| *k == key).unwrap_or_else(|| panic!("{key} in {seen:?}")).1
}

/// No frame is laid out again, and none is asked for.
fn rests<T>(u: &mut User<'static, T>) -> bool {
    u.frames(20);
    let out = u.output();
    !out.viewport_output[&egui::ViewportId::ROOT].repaint_delay.is_zero() && out.platform_output.num_completed_passes == 1
}

#[test]
fn base_ui_the_popup_is_as_wide_as_its_widest_option_and_never_narrower_than_the_field() {
    for kind in ["one", "several", "chips", "auto", "inline"] {
        for rtl in [false, true] {
            for (wide, is) in [(60.0, FIELD), (FIELD, FIELD), (250.0, 250.0)] {
                let case = format!("{kind}, rtl {rtl}, {wide}");
                let mut u = user(kind, rows(5), |s| (s.rtl, s.x, s.look.wide) = (rtl, if rtl { 260.0 } else { 20.0 }, vec![(3, wide)]));
                let p = open(&mut u);
                let field = u.state().look.field;
                assert!((p.width() - is).abs() < 0.6, "{case}: {p:?}");
                assert!(if rtl { p.right() - field.right() } else { p.left() - field.left() }.abs() < 0.6, "{case}: {p:?} at {field:?}");
                assert!(p.top() >= field.bottom(), "{case}");
                for i in 0..5 {
                    assert_eq!(drawn(&u, i).x_range(), p.x_range(), "{case}: every row is as wide");
                }
                let node = u.query_all_by_role(Role::ListBox).next().unwrap().rect();
                assert!((node.width() - is).abs() < 0.6, "{case}: {node:?}");
                assert!(rests(&mut u), "{case}");
            }
        }
    }
}

/// At the edges and at any scale it slides into the window, on whole pixels, and is no wider.
#[test]
fn a_wide_popup_stays_in_the_window() {
    for scale in [1.0, 1.25, 1.5] {
        for rtl in [false, true] {
            for x in [0.0, 0.4, 1.0] {
                for wide in [200.3, 389.0, 900.0] {
                    let case = format!("scale {scale}, rtl {rtl}, field at {x}, {wide} wide");
                    let mut u = user("one", rows(5), |s| (s.rtl, s.x, s.look.wide) = (rtl, x * (WINDOW.x / scale - FIELD), vec![(2, wide)]));
                    u.ctx.set_pixels_per_point(scale);
                    u.settle();
                    let p = open(&mut u);
                    let window = u.ctx.content_rect();
                    assert!(window.shrink(EDGE - 1.0).contains_rect(p), "{case}: {p:?} in {window:?}");
                    let room = window.width() - 2.0 * EDGE;
                    let is = wide.ceil().min(room);
                    assert!((p.width() - is).abs() < 1.0, "{case}: {p:?}, not {is}");
                    let left = p.left() * scale;
                    assert!((left - left.round()).abs() < 0.01, "{case}: {left}");
                    assert!(rests(&mut u), "{case}");
                }
            }
        }
    }
}

/// Exactly as with a look that knows nothing of widths.
#[test]
fn a_list_whose_options_fit_is_as_before() {
    for solid in [false, true] {
        for kind in ["one", "several", "auto"] {
            let run = |says: bool| {
                let mut u = user(kind, rows(30), |s| s.look.says = says);
                if solid {
                    u.ctx.all_styles_mut(|s| s.spacing.scroll = egui::style::ScrollStyle::solid());
                }
                let mut seen = vec![];
                for key in [Key::ArrowDown, Key::ArrowDown, Key::PageDown, Key::Num1, Key::Backspace] {
                    if key == Key::Num1 {
                        u.event(Event::Text("1".into()));
                    }
                    u.key_press(key);
                    for _ in 0..4 {
                        u.frames(1);
                        seen.push((u.state().look.popup, u.state().look.seen.clone(), u.output().platform_output.num_completed_passes));
                    }
                }
                seen
            };
            assert_eq!(run(true), run(false), "{kind}, solid bars: {solid}");
        }
    }
}

/// An existing look says nothing: wider options are cut off, as they were, and nothing scrolls.
#[test]
fn a_look_that_says_no_width_keeps_the_fields() {
    let mut u = user("one", rows(5), |s| (s.look.says, s.look.wide) = (false, vec![(1, 900.0)]));
    let p = open(&mut u);
    assert_eq!(p.width(), FIELD);
    for (key, _, shows) in &u.state().look.seen {
        assert!(p.contains_rect(*shows), "option {key} shows in {shows:?}, past {p:?}");
    }
    let was = drawn(&u, 1);
    u.wheel_at(p.center(), vec2(-300.0, 0.0));
    u.frames(20);
    assert_eq!(drawn(&u, 1), was);
}

/// The width is that of all options: it is the same while typing, moving and scrolling.
#[test]
fn the_width_does_not_follow_what_is_in_view() {
    for kind in ["one", "several", "auto", "inline"] {
        let items = |i: usize| Item::new(i, if i == 5000 { format!("Row {i} with a much longer name") } else { format!("Row {i}") });
        let mut u = user(kind, Collection::new((0..10_000).map(items).collect()), |s| s.look.wide = vec![(5000, 250.0)]);
        let first = open(&mut u);
        assert_eq!(first.width(), 250.0, "{kind}: it is far out of view");
        let check = |u: &mut User<'static, S>, what: &str| {
            for _ in 0..4 {
                u.frames(1);
                assert_eq!(u.state().look.popup.map(|p| p.x_range()), Some(first.x_range()), "{kind}, {what}: {:?}", u.state().text);
            }
        };
        // (Inline they change the text, and the list with it.)
        let keys = [Key::ArrowDown, Key::PageDown, Key::ArrowUp, Key::ArrowUp, Key::ArrowUp];
        for key in keys.into_iter().filter(|_| kind != "inline") {
            u.key_press(key);
            check(&mut u, &format!("{key:?}"));
        }
        // What is in the field goes.
        u.chord(egui::Modifiers::COMMAND, Key::A);
        for text in ["R", "o", "w", " ", "5", "0", "0", "0"] {
            u.event(Event::Text(text.into()));
            check(&mut u, text);
        }
        u.key_press(Key::Backspace);
        check(&mut u, "Backspace");
        u.wheel_at(first.center(), vec2(0.0, -900.0));
        check(&mut u, "the wheel");
    }
}

/// WCAG 1.4.10: wider than the window, it scrolls sideways by the wheel. Left and Right are the text's.
#[test]
fn an_option_wider_than_the_window_can_be_reached() {
    for kind in ["one", "several", "auto"] {
        for rtl in [false, true] {
            for solid in [false, true] {
                for n in [4, 30] {
                    let case = format!("{kind}, rtl {rtl}, solid bars {solid}, {n} rows");
                    let mut u = user(kind, rows(n), |s| (s.rtl, s.look.wide) = (rtl, vec![(1, 700.0)]));
                    if solid {
                        u.ctx.all_styles_mut(|s| s.spacing.scroll = egui::style::ScrollStyle::solid());
                    }
                    let bar = if solid { u.ctx.global_style().spacing.scroll.allocated_width() } else { 0.0 };
                    let beside = if n > 6 { bar } else { 0.0 };
                    let p = open(&mut u);
                    assert!((p.width() - (WINDOW.x - 2.0 * EDGE)).abs() < 0.6, "{case}: {p:?}");
                    assert!((p.height() - (n.min(6) as f32 * ROW).min(6.0 * ROW - bar) - bar).abs() < 0.6, "{case}: {p:?}, bar {bar}");
                    let start = |r: Rect| if rtl { r.right() - (p.right() - beside) } else { r.left() - p.left() };
                    let end = |r: Rect| if rtl { r.left() - p.left() } else { r.right() - (p.right() - beside) };
                    assert!(start(drawn(&u, 1)).abs() < 0.6, "{case}: it starts at {:?} in {p:?}", drawn(&u, 1));
                    assert!((drawn(&u, 0).width() - 700.0).abs() < 0.6, "{case}: the others are as wide");
                    assert!(rests(&mut u), "{case}");
                    let to_end = if rtl { 900.0 } else { -900.0 };
                    u.wheel_at(p.center(), vec2(to_end, 0.0));
                    u.frames(20);
                    assert!(end(drawn(&u, 1)).abs() < 0.6, "{case}: scrolled to {:?} in {p:?}", drawn(&u, 1));
                    // The keys leave it there, and bring every row above the bar.
                    for _ in 0..n {
                        u.key(Key::ArrowDown);
                    }
                    u.settle();
                    assert!(end(u.state().look.seen[0].1).abs() < 0.6, "{case}: after the keys {:?}", u.state().look.seen[0]);
                    for (_, _, clip) in &u.state().look.seen {
                        assert!(clip.bottom() <= p.bottom() - bar + 0.6, "{case}: a row over the bar, {clip:?} in {p:?}");
                    }
                    assert!(rests(&mut u), "{case}");
                    // It is an option as far as it is painted, and it opens at the start again.
                    u.wheel_at(p.center(), vec2(0.0, 2000.0));
                    u.frames(20);
                    let at = pos2(p.center().x, drawn(&u, 1).center().y);
                    assert!(u.get_by_label("Row 1").rect().contains(at), "{case}");
                    u.click_at(at);
                    u.settle();
                    let s = u.state();
                    assert!(s.one == Some(1) || !s.many.is_empty() || s.text == "Row 1", "{case}: chosen {:?} {:?}", s.one, s.text);
                    if u.state().look.popup.is_some() {
                        u.key(Key::Escape);
                        u.settle();
                    }
                    let again = open(&mut u);
                    assert_eq!(again.width(), p.width(), "{case}");
                    assert!(start(drawn(&u, 1)).abs() < 0.6, "{case}: opened again at {:?}", drawn(&u, 1));
                }
            }
        }
    }
}

/// Typing starts at the start again: the best match would be out of view.
#[test]
fn typing_goes_back_to_where_the_text_starts() {
    for rtl in [false, true] {
        let mut u = user("one", rows(30), |s| (s.rtl, s.look.wide) = (rtl, vec![(1, 700.0)]));
        let p = open(&mut u);
        u.wheel_at(p.center(), vec2(if rtl { 900.0 } else { -900.0 }, 0.0));
        u.frames(20);
        u.type_text("1");
        u.settle();
        let r = drawn(&u, 1);
        assert!(if rtl { r.right() - p.right() } else { r.left() - p.left() }.abs() < 0.6, "rtl {rtl}: {r:?} in {p:?}");
    }
}

/// Only the longest names are measured. One that is wide all the same scrolls, and the popup stays.
#[test]
fn a_wide_option_with_a_short_name_scrolls_and_the_popup_keeps_its_width() {
    for rtl in [false, true] {
        let mut u = user("one", rows(10_000), |s| (s.rtl, s.x, s.look.wide) = (rtl, 100.0, vec![(8, 300.0)]));
        let p = open(&mut u);
        assert_eq!(p.width(), FIELD, "rtl {rtl}");
        for _ in 0..8 {
            u.key(Key::ArrowDown);
        }
        // The first frame it is in view.
        assert_eq!(drawn(&u, 8).width(), 300.0, "rtl {rtl}");
        u.settle();
        assert_eq!(popup(&u), p, "rtl {rtl}");
        let start = |r: Rect| if rtl { r.right() - p.right() } else { r.left() - p.left() };
        assert!(start(drawn(&u, 8)).abs() < 0.6, "rtl {rtl}: {:?} in {p:?}", drawn(&u, 8));
        assert!(rests(&mut u), "rtl {rtl}");
        u.wheel_at(p.center(), vec2(if rtl { 900.0 } else { -900.0 }, 0.0));
        u.frames(20);
        assert!((start(drawn(&u, 8)).abs() - 180.0).abs() < 0.6, "rtl {rtl}: {:?} in {p:?}", drawn(&u, 8));
        // Out of view again, it stays as it is: nothing comes and goes.
        for _ in 0..20 {
            u.key(Key::ArrowDown);
            assert_eq!((popup(&u), u.state().look.seen[0].1.width()), (p, 300.0), "rtl {rtl}");
        }
        assert!(rests(&mut u), "rtl {rtl}");
    }
}

/// Results that come while it is open: it grows with them and doesn't shrink before it closes. The
/// first frame that shows them is as the others. (Their number is the same: so is the popup's height.)
#[test]
fn it_grows_with_new_results_and_never_shrinks_while_open() {
    for kind in ["one", "several", "auto"] {
        for rtl in [false, true] {
            let mut u = user(kind, rows(5), |s| (s.rtl, s.given, s.x) = (rtl, true, if rtl { 220.0 } else { 60.0 }));
            assert_eq!(open(&mut u).width(), FIELD);
            for (names, wide, is) in [("New", 200.0, 200.0), ("Other", 260.0, 260.0), ("Last", 80.0, 260.0)] {
                u.state_mut().items = Collection::new((0..5).map(|i| Item::new(i, format!("{names} {i}"))).collect());
                u.state_mut().look.wide = vec![(2, wide)];
                for f in 0..5 {
                    u.frames(1);
                    let (p, field) = (popup(&u), u.state().look.field);
                    assert_eq!(p.width(), is, "{kind}, rtl {rtl}, {names}, frame {f}");
                    let edge = if rtl { p.right() - field.right() } else { p.left() - field.left() };
                    assert!(edge.abs() < 0.6, "{kind}, rtl {rtl}, {names}, frame {f}: {p:?}");
                    let list = u.state().look.seen.iter().find(|(k, ..)| *k == 2).unwrap();
                    assert!(list.1.x_range() == p.x_range() && list.2.x_range().contains(p.right() - 1.0), "{names}, frame {f}: {list:?} in {p:?}");
                }
                assert!(rests(&mut u));
            }
            u.key(Key::Escape);
            u.settle();
            assert_eq!(open(&mut u).width(), FIELD, "{kind}: it opens as wide as it has to be");
        }
    }
}

/// 10,000 options are not measured, neither when it opens nor on every frame.
#[test]
fn only_the_longest_names_and_the_rows_in_view_are_measured() {
    let mut u = user("one", rows(10_000), |_| {});
    u.state().look.asked.set(0);
    u.key_press(Key::ArrowDown);
    u.frames(3);
    assert!(u.state().look.asked.replace(0) <= 200 + 3 * 2 * 9, "opening");
    for key in [Key::ArrowDown, Key::PageDown] {
        u.key_press(key);
        u.frames(1);
        let asked = u.state().look.asked.replace(0);
        assert!(asked <= 2 * 9, "{key:?}: {asked}");
    }
}

/// A name with a long description may be the widest: a look may paint both.
#[test]
fn an_option_that_is_wide_by_its_description_counts() {
    let item = |i: usize| Item::new(i, format!("Row {i}")).description(if i == 7000 { "a long description" } else { "" });
    let mut u = user("one", Collection::new((0..10_000).map(item).collect()), |s| s.look.wide = vec![(7000, 222.0)]);
    assert_eq!(open(&mut u).width(), 222.0);
}

const TITLE: &str = "A section with a title that is a good deal longer than any of the options in it";

fn sections(title: &str) -> Collection<usize> {
    let part = |r: std::ops::Range<usize>| r.map(|i| Item::new(i, format!("Row {i}"))).collect::<Vec<_>>();
    Collection::with_sections([("Short".to_owned(), part(0..2)), (title.to_owned(), part(2..4))])
}

/// Where a heading is painted, and what shows of the list there.
fn heading(ctx: &egui::Context, text: &str) -> Option<(Rect, Rect)> {
    let layers: Vec<egui::LayerId> = ctx.memory(|m| m.layer_ids().collect());
    ctx.graphics(|g| {
        let mut all = layers.iter().filter_map(|l| g.get(*l)).flat_map(|l| l.all_entries());
        all.find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == text => {
                assert_eq!(t.galley.rows.len(), 1, "in one line");
                Some((Rect::from_min_size(t.pos + t.galley.rect.min.to_vec2(), t.galley.size()), s.clip_rect))
            }
            _ => None,
        })
    })
}

#[test]
fn a_comboboxs_popup_is_as_wide_as_its_headings() {
    for rtl in [false, true] {
        let painted = std::rc::Rc::new(Cell::new(None));
        let out = painted.clone();
        let show = move |ui: &mut Ui, s: &mut S| {
            scene(ui, s);
            out.set(heading(ui.ctx(), "A title that is a good deal longer than the field is"));
        };
        let look = Look { says: false, wide: vec![], asked: Cell::new(0), field: Rect::NOTHING, popup: None, seen: vec![] };
        let items = sections("A title that is a good deal longer than the field is");
        let s = S { kind: "one", rtl, x: 140.0, items, given: false, look, one: None, many: Selection::new(), text: String::new() };
        let h = Harness::builder().with_size(WINDOW).with_step_dt(1.0 / 20.0).build_ui_state(show, s);
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        u.tab_to("List");
        let p = open(&mut u);
        let (text, clip) = painted.get().unwrap();
        assert!(p.width() > FIELD + 10.0 && p.contains_rect(text) && clip.contains_rect(text), "rtl {rtl}: {text:?} in {p:?}");
        assert!(p.width() < text.width() + 14.0, "rtl {rtl}: no wider than it has to be, {p:?}");
    }
}

/// `ListBox::show_rows` and what is made of it: the list keeps its width and its headings scroll into view.
#[test]
fn a_heading_wider_than_its_list_can_be_scrolled_to() {
    struct H {
        kind: &'static str,
        rtl: bool,
        title: &'static str,
        one: Option<usize>,
        text: String,
        heading: Option<(Rect, Rect)>,
        height: f32,
    }
    for kind in ["listbox", "select", "search list"] {
        for rtl in [false, true] {
            let case = format!("{kind}, rtl {rtl}");
            let show = |ui: &mut Ui, s: &mut H| {
                bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(if s.rtl { Direction::Rtl } else { Direction::Ltr }));
                ui.set_max_width(200.0);
                let items = sections(s.title);
                let row = |ui: &mut Ui, _: &Item<usize>, _: &bisque_ui::ListOptionState| drop(ui.allocate_exact_size(vec2(60.0, 14.0), Sense::hover()));
                let high = 8.0 * ROW;
                match s.kind {
                    "listbox" => drop(ListBox::single("List", &items, &mut s.one).show_rows(ui, ROW, high, row)),
                    "select" => {
                        let select = Select::single("List", &items, &mut s.one).rows(ROW, high).width(200.0);
                        drop(select.show(ui, |ui, _| drop(ui.allocate_exact_size(vec2(80.0, 26.0), Sense::hover())), row));
                    }
                    _ => drop(SearchList::new("List", &items, &mut s.text).rows(ROW, high).show(ui, |ui, edit| ui.add(edit), row)),
                }
                s.height = ui.min_rect().height();
                s.heading = heading(ui.ctx(), s.title);
            };
            let s = H { kind, rtl, title: "Fits", one: None, text: String::new(), heading: None, height: 0.0 };
            let h = Harness::builder().with_size(WINDOW).with_step_dt(1.0 / 20.0).build_ui_state(show, s);
            bisque_ui::install(&h.ctx);
            let mut u = User::new(h);
            u.tab_to("List");
            if kind == "select" {
                u.key(Key::Enter);
            }
            u.settle();
            let rect = |u: &User<'static, H>| u.query_all_by_role(Role::ListBox).next().unwrap().rect();
            let (was, height, fits) = (rect(&u), u.state().height, u.state().heading.unwrap().0);
            // In place from the first frame on.
            u.state_mut().title = TITLE;
            let mut seen = vec![];
            for _ in 0..5 {
                u.frames(1);
                seen.push(u.state().heading.unwrap());
            }
            assert!(seen.iter().all(|s| *s == seen[4]), "{case}: {seen:?}");
            assert_eq!((rect(&u), u.state().height), (was, height), "{case}: the list stays as it is");
            let (text, _) = seen[4];
            assert!(text.width() > 260.0, "{case}: {text:?}");
            let start = |r: Rect| if rtl { r.right() } else { r.left() };
            assert!((start(text) - start(fits)).abs() < 0.6 && (text.bottom() - fits.bottom()).abs() < 0.6, "{case}: {text:?}, not from {fits:?}");
            assert!(rests(&mut u), "{case}");
            u.wheel_at(was.center(), vec2(if rtl { 900.0 } else { -900.0 }, 0.0));
            u.frames(20);
            let (text, clip) = u.state().heading.unwrap();
            let end = if rtl { text.left() - was.left() } else { was.right() - text.right() };
            assert!((-0.6..12.0).contains(&end), "{case}: scrolled to {text:?} in {was:?}");
            assert!(clip.x_range().contains(was.left() + 1.0) && clip.x_range().contains(was.right() - 1.0), "{case}: cut off at {clip:?}");
        }
    }
}

/// The look that comes with it, with real text.
#[test]
fn the_wireframe_says_how_wide_it_paints() {
    let name = "An option with a name that is wider than its field";
    let painted = std::rc::Rc::new(Cell::new(None));
    let out = painted.clone();
    let items = [Item::new(0, "Short"), Item::new(1, name)];
    let show = move |ui: &mut Ui, one: &mut Option<usize>| {
        ui.spacing_mut().text_edit_width = 100.0;
        Combobox::new("List", &items, one).show(ui, &mut Wireframe);
        out.set(heading(ui.ctx(), name));
    };
    let h = Harness::builder().with_size(vec2(600.0, 300.0)).build_ui_state(show, None);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab_to("List");
    u.key(Key::ArrowDown);
    u.settle();
    let list = u.query_all_by_role(Role::ListBox).next().unwrap().rect();
    let (text, clip) = painted.get().unwrap();
    assert!(clip.contains_rect(text) && list.width() > 250.0, "{text:?} in {list:?}");
    // Room for the mark, and no more.
    assert!((15.0..25.0).contains(&(list.right() - text.right())), "{text:?} in {list:?}");
}

/// Whatever happens, it is in the window, as wide as the field at least, no narrower than before while it
/// is open, and it comes to rest.
#[test]
fn a_storm_of_input_keeps_the_width() {
    let mut seed = 7_u64;
    let mut next = |n: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % n
    };
    for round in 0..24 {
        let kind = ["one", "several", "chips", "auto", "inline"][round % 5];
        let mut u = user(kind, rows(40), |s| {
            (s.rtl, s.x, s.given) = (round % 2 == 0, (round * 17 % 270) as f32, round % 3 == 0 && kind != "chips" && kind != "inline")
        });
        let (mut last, mut opened) = (0.0, 0);
        for step in 0..60 {
            let mut other = false;
            match next(9) {
                0 => {
                    let n = [0, 1, 4, 150][next(4) as usize];
                    u.state_mut().items = rows(n);
                    u.state_mut().look.wide = vec![(next(8) as usize, 50.0 + next(600) as f32)];
                    other = true;
                }
                1 => u.type_text(["1", "o", "x"][next(3) as usize]),
                2 => u.key(Key::Escape),
                3 => u.key(Key::Backspace),
                4 => u.key(Key::Enter),
                5 => u.wheel_at(pos2(60.0 + next(200) as f32, 90.0), vec2(next(400) as f32 - 200.0, next(400) as f32 - 200.0)),
                6 => u.key(Key::PageDown),
                _ => u.key(Key::ArrowDown),
            }
            u.frames(1);
            let s = u.state();
            let Some(p) = s.look.popup else {
                last = 0.0;
                continue;
            };
            opened += 1;
            let case = format!("{kind}, round {round}, step {step}");
            assert!(Rect::from_min_size(egui::Pos2::ZERO, WINDOW).shrink(EDGE - 0.6).contains_rect(p) || s.look.field.left() < EDGE, "{case}: {p:?}");
            assert!(p.width() > FIELD - 0.6 && p.width() >= last - 0.1, "{case}: {} after {last}", p.width());
            assert!(other || last == 0.0 || (p.width() - last).abs() < 0.1, "{case}: {} after {last}", p.width());
            for (k, r, _) in &s.look.seen {
                assert!(r.width() >= p.width() - 0.1, "{case}: row {k} is {r:?} in {p:?}");
            }
            last = p.width();
        }
        assert!(opened > 5, "{kind}, round {round}: open in {opened} steps");
        assert!(rests(&mut u), "{kind}, round {round}");
    }
}

/// What it costs to open, and each frame after that, with real text.
#[test]
fn speed_the_width_of_ten_thousand_options_is_not_felt() {
    struct Plain(Wireframe);
    impl ComboboxLook<usize> for Plain {
        fn input(&mut self, ui: &Ui, rect: Rect, s: &InputState) {
            ComboboxLook::<usize>::input(&mut self.0, ui, rect, s);
        }
        fn trigger(&mut self, ui: &Ui, rect: Rect, s: &TriggerState) {
            ComboboxLook::<usize>::trigger(&mut self.0, ui, rect, s);
        }
        fn popup(&mut self, ui: &Ui, rect: Rect) {
            ComboboxLook::<usize>::popup(&mut self.0, ui, rect);
        }
        fn option(&mut self, ui: &Ui, rect: Rect, item: &Item<usize>, s: &OptionState) {
            self.0.option(ui, rect, item, s);
        }
        fn empty(&mut self, ui: &Ui, rect: Rect, text: &str) {
            ComboboxLook::<usize>::empty(&mut self.0, ui, rect, text);
        }
    }
    fn timed(n: usize, mut show: impl FnMut(&mut Ui, &[Item<usize>], &mut Option<usize>) + 'static) -> [Duration; 2] {
        let items: Vec<_> = (0..n).map(|i| Item::new(i, format!("Item number {} of them, {i}", i * 7919 % 10_007))).collect();
        let mut h = Harness::builder().with_size(WINDOW).build_ui_state(move |ui, one: &mut Option<usize>| show(ui, &items, one), None);
        bisque_ui::install(&h.ctx);
        h.run();
        h.get_by_role(Role::EditableComboBox).focus();
        h.run();
        let (mut opening, mut moving) = (Duration::MAX, Duration::MAX);
        for _ in 0..12 {
            h.key_press(Key::ArrowDown);
            let start = Instant::now();
            h.step();
            opening = opening.min(start.elapsed());
            h.run();
            for _ in 0..10 {
                h.key_press(Key::ArrowDown);
                let start = Instant::now();
                h.step();
                moving = moving.min(start.elapsed());
            }
            h.key_press(Key::Escape);
            h.run();
        }
        [opening, moving]
    }
    for n in [20, 200, 10_000] {
        let without = timed(n, |ui, items, one| drop(Combobox::new("Items", items, one).show(ui, &mut Plain(Wireframe))));
        let with = timed(n, |ui, items, one| drop(Combobox::new("Items", items, one).show(ui, &mut Wireframe)));
        eprintln!("{n} options: opening {:?}, was {:?}; moving {:?}, was {:?}", with[0], without[0], with[1], without[1]);
        assert!(with[0] < without[0] + Duration::from_millis(8), "{n}: opening {with:?}, was {without:?}");
        assert!(with[1] < without[1] + Duration::from_millis(2), "{n}: moving {with:?}, was {without:?}");
    }
}
