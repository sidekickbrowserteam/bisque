//! ScrollArea: what Base UI's tests check that `scroll_area.rs` doesn't.

use bisque_test::User;
use bisque_ui::{Hidden, Locale, ScrollArea, ScrollBar, ShowBars};
use egui::{pos2, vec2, Event, Modifiers, MouseWheelUnit, PointerButton, TouchPhase, Vec2, Vec2b};
use egui_kittest::Harness;

struct S {
    axes: Vec2b,
    show: ShowBars,
    content: Vec2,
    size: Vec2,
    rtl: bool,
    scroll_to: Option<Vec2>,
    offset: Vec2,
    max: Vec2,
    hidden: Hidden,
    scrolling: bool,
    bars: Vec<ScrollBar>,
}

type U = User<'static, S>;

fn scene(ui: &mut egui::Ui, s: &mut S) {
    bisque_ui::set_locale(ui.ctx(), Locale::new(if s.rtl { "ar" } else { "en" }));
    let mut a = if s.axes.x { ScrollArea::both("Log") } else { ScrollArea::vertical("Log") }.bars(s.show).max_width(s.size.x).max_height(s.size.y);
    if let Some(to) = s.scroll_to.take() {
        a = a.scroll_to(to);
    }
    let (bars, content) = (&mut s.bars, s.content);
    bars.clear();
    let out = a.show(ui, |_, bar| bars.push(*bar), |ui| drop(ui.allocate_exact_size(content, egui::Sense::hover())));
    (s.offset, s.max, s.hidden, s.scrolling) = (out.offset, out.max_offset, out.hidden, out.scrolling);
}

fn start(f: impl FnOnce(&mut S)) -> U {
    let mut s = S {
        axes: Vec2b::TRUE,
        show: ShowBars::Auto,
        content: vec2(500.0, 1000.0),
        size: vec2(210.0, 210.0),
        rtl: false,
        scroll_to: None,
        offset: Vec2::ZERO,
        max: Vec2::ZERO,
        hidden: Hidden::default(),
        scrolling: false,
        bars: vec![],
    };
    f(&mut s);
    let h = Harness::builder().with_size(vec2(400.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn bar(u: &U, vertical: bool) -> ScrollBar {
    *u.state().bars.iter().find(|b| b.vertical == vertical).expect("a bar")
}

/// How far it is from where its lines start.
fn from_start(u: &U) -> f32 {
    let h = u.state().hidden;
    if u.state().rtl {
        h.right
    } else {
        h.left
    }
}

#[test]
fn base_ui_the_direction_changes_and_the_start_stays_the_start() {
    let mut u = start(|_| {});
    for (at, rtl) in [(0.0, true), (0.0, false), (70.0, true), (70.0, false)] {
        let max = u.state().max.x;
        if at > 0.0 && from_start(&u) == 0.0 {
            let x = if u.state().rtl { max - at } else { at };
            u.state_mut().scroll_to = Some(vec2(x, 0.0));
            u.settle();
        }
        u.state_mut().rtl = rtl;
        u.settle();
        assert_eq!(from_start(&u), at, "right-to-left: {rtl}");
    }
}

#[test]
fn base_ui_right_to_left_content_grows_away_from_its_start() {
    for at in [0.0, 60.0] {
        let mut u = start(|s| s.rtl = true);
        let x = u.state().max.x - at;
        u.state_mut().scroll_to = Some(vec2(x, 0.0));
        u.settle();
        for (content, size) in [(900.0, 210.0), (600.0, 210.0), (600.0, 150.0), (600.0, 300.0)] {
            u.state_mut().content.x = content;
            u.state_mut().size.x = size;
            u.settle();
            assert_eq!(from_start(&u), at, "{content} in {size}");
            assert!(!u.state().scrolling, "nobody scrolled it");
        }
        // Everything fits, and then no more.
        u.state_mut().content.x = 100.0;
        u.settle();
        u.state_mut().content.x = 600.0;
        u.settle();
        assert_eq!(from_start(&u), 0.0);
    }
}

#[test]
fn base_ui_the_track_below_right_to_left() {
    let mut u = start(|s| s.rtl = true);
    let track = bar(&u, false).rect;
    u.press_at(track.left_center() + vec2(1.0, 0.0), PointerButton::Primary);
    assert_eq!(u.state().hidden.left, 0.0, "a press at the far end");
    assert!(u.state().scrolling, "that is scrolling");
    u.hover_at(track.right_center());
    assert_eq!(from_start(&u), 0.0);
    u.release_at(track.right_center(), PointerButton::Primary);
}

#[test]
fn base_ui_a_thumb_as_long_as_its_track_jumps_nowhere() {
    // The least thumb is 24.
    for height in [12.0, 20.0, 30.0] {
        let mut u = start(|s| (s.axes, s.size.y, s.content.y) = (Vec2b::new(false, true), height, 60.0));
        let b = bar(&u, true);
        let from = b.thumb.unwrap_or(b.rect).center();
        u.press_at(from, PointerButton::Primary);
        u.hover_at(from);
        assert_eq!(u.state().offset.y, 0.0, "{height}: a press on it");
        u.hover_at(from + vec2(0.0, 300.0));
        let y = u.state().offset.y;
        assert!(y == 0.0 || y == u.state().max.y, "{height}: {y}");
        u.release_at(from, PointerButton::Primary);
    }
}

#[test]
fn base_ui_the_content_may_change_while_the_thumb_is_held() {
    let mut u = start(|s| s.axes = Vec2b::new(false, true));
    let from = bar(&u, true).thumb.expect("a thumb").center();
    u.press_at(from, PointerButton::Primary);
    u.hover_at(from + vec2(0.0, 50.0));
    // It grows (a log): the thumb stays under the pointer.
    u.state_mut().content.y = 2000.0;
    u.settle();
    u.hover_at(from + vec2(0.0, 51.0));
    let thumb = bar(&u, true).thumb.expect("a thumb");
    assert!(thumb.expand(0.6).contains(from + vec2(0.0, 51.0)), "{thumb} at {from}");
    // All of it fits: no bar, and no drag when there is one again.
    u.state_mut().content.y = 50.0;
    u.settle();
    u.hover_at(from + vec2(0.0, 90.0));
    assert!(u.state().bars.iter().all(|b| b.thumb.is_none()));
    u.state_mut().content.y = 1000.0;
    u.settle();
    u.release_at(from + vec2(0.0, 90.0), PointerButton::Primary);
    let y = u.state().offset.y;
    u.hover_at(from);
    assert_eq!(u.state().offset.y, y, "let go");
}

#[test]
fn base_ui_a_release_that_never_came_ends_with_the_window() {
    let mut u = start(|s| s.axes = Vec2b::new(false, true));
    let from = bar(&u, true).thumb.expect("a thumb").center();
    u.press_at(from, PointerButton::Primary);
    u.hover_at(from + vec2(0.0, 20.0));
    let y = u.state().offset.y;
    assert!(y > 0.0);
    u.one_frame([Event::WindowFocused(false)]);
    u.one_frame([Event::WindowFocused(true)]);
    u.hover_at(from + vec2(0.0, 60.0));
    assert_eq!((u.state().offset.y, bar(&u, true).dragged), (y, false));
}

#[test]
fn base_ui_zooming_with_the_wheel_scrolls_nothing() {
    let mut u = start(|_| {});
    for pos in [pos2(60.0, 60.0), bar(&u, true).rect.center(), bar(&u, false).rect.center()] {
        u.hover_at(pos);
        let zoom = Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, -80.0),
            phase: TouchPhase::Move,
            modifiers: Modifiers::COMMAND,
            source: egui::MouseWheelSource::Wheel,
        };
        u.one_frame([zoom]);
        u.frames(20);
        assert_eq!((u.state().offset, u.state().scrolling), (Vec2::ZERO, false), "{pos}");
    }
}

#[test]
fn base_ui_the_wheel_over_the_bar_below_scrolls_sideways() {
    for rtl in [false, true] {
        let mut u = start(|s| s.rtl = rtl);
        let at = bar(&u, false).rect.center();
        let away = if rtl { 50.0 } else { -50.0 };
        u.wheel_at(at, vec2(away, 0.0));
        u.frames(40);
        assert!((from_start(&u) - 50.0).abs() < 1.0, "right-to-left: {rtl}: {}", from_start(&u));
        u.wheel_at(at, vec2(-away * 100.0, 0.0));
        u.frames(60);
        assert_eq!(from_start(&u), 0.0);
    }
}

#[test]
fn base_ui_the_pointer_is_already_there_when_it_appears() {
    let mut u = start(|s| (s.show, s.content) = (ShowBars::Hover, vec2(50.0, 50.0)));
    u.hover_at(pos2(60.0, 60.0));
    assert!(u.state().bars.is_empty());
    u.state_mut().content = vec2(500.0, 1000.0);
    u.settle();
    u.frames(5);
    assert_eq!(u.state().bars.len(), 2);
}
