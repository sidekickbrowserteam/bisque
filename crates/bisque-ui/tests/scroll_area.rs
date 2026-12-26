//! ScrollArea (Phase 2, group 7, step 1): cases ported from Base UI (`scroll-area/**/*.test.tsx`)
//! and Radix (`scroll-area.tsx`), browser keyboard scrolling, WCAG 2.1.1 and 2.4.11, egui hazards.

use bisque_test::{assert_snapshot, User};
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Button, Hidden, ScrollArea, ScrollBar, ShowBars};
use egui::accesskit::{Action, ActionData, Point, Role, ScrollUnit};
use egui::{pos2, vec2, Event, Key, Modifiers, PointerButton, Rect, Vec2, Vec2b};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Clone)]
struct S {
    axes: Vec2b,
    show: ShowBars,
    /// The content's size, besides the buttons in it.
    content: Vec2,
    buttons: bool,
    focusable: bool,
    enabled: bool,
    rtl: bool,
    scroll_to: Option<Vec2>,
    /// Put it in an outer scroll area.
    nested: bool,
    // What came out of the last frame:
    offset: Vec2,
    max: Vec2,
    hidden: Hidden,
    scrolling: bool,
    ring: bool,
    viewport: Rect,
    bars: Vec<ScrollBar>,
    outer: f32,
    space: usize,
}

impl Default for S {
    fn default() -> Self {
        S {
            axes: Vec2b::new(false, true),
            show: ShowBars::Auto,
            content: vec2(100.0, 1000.0),
            buttons: false,
            focusable: true,
            enabled: true,
            rtl: false,
            scroll_to: None,
            nested: false,
            offset: Vec2::ZERO,
            max: Vec2::ZERO,
            hidden: Hidden::default(),
            scrolling: false,
            ring: false,
            viewport: Rect::NOTHING,
            bars: vec![],
            outer: 0.0,
            space: 0,
        }
    }
}

fn area(ui: &mut egui::Ui, s: &mut S) {
    let make = match (s.axes.x, s.axes.y) {
        (true, true) => ScrollArea::both("Log"),
        (true, false) => ScrollArea::horizontal("Log"),
        _ => ScrollArea::vertical("Log"),
    };
    let mut a = make.bars(s.show).focusable(s.focusable).max_width(210.0).max_height(200.0);
    if let Some(to) = s.scroll_to.take() {
        a = a.scroll_to(to);
    }
    s.bars.clear();
    let bars = &mut s.bars;
    let paint = |ui: &egui::Ui, bar: &ScrollBar| {
        Wireframe::scroll_bar(ui, bar);
        bars.push(*bar);
    };
    let (size, buttons, enabled) = (s.content, s.buttons, s.enabled);
    let out = ui
        .add_enabled_ui(enabled, |ui| {
            a.show(ui, paint, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                if buttons {
                    for i in 0..20 {
                        ui.allocate_ui(vec2(100.0, 50.0), |ui| {
                            ui.set_min_size(vec2(100.0, 50.0));
                            Button::new(format!("Item {i}")).show(ui, |ui, _| ui.label(format!("Item {i}")));
                        });
                    }
                } else {
                    ui.allocate_exact_size(size, egui::Sense::hover());
                }
            })
        })
        .inner;
    s.offset = out.offset;
    s.max = out.max_offset;
    s.hidden = out.hidden;
    s.scrolling = out.scrolling;
    s.ring = out.focus_visible;
    s.viewport = out.response.rect;
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    let locale = if s.rtl { bisque_ui::Locale::new("ar") } else { bisque_ui::Locale::new("en") };
    bisque_ui::set_locale(ui.ctx(), locale);
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    if s.nested {
        let out = egui::ScrollArea::vertical().id_salt("outer").max_height(250.0).show(ui, |ui| {
            area(ui, s);
            ui.allocate_exact_size(vec2(100.0, 800.0), egui::Sense::hover());
        });
        s.outer = out.state.clamped_offset().y;
    } else {
        area(ui, s);
    }
    Button::new("After").show(ui, |ui, _| ui.label("After"));
    s.space += usize::from(ui.input(|i| i.key_pressed(Key::PageDown)));
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(vec2(400.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn y(u: &User<'_, S>) -> f32 {
    u.state().offset.y
}

fn bar(u: &User<'_, S>, vertical: bool) -> Option<ScrollBar> {
    u.state().bars.iter().find(|b| b.vertical == vertical).copied()
}

fn thumb(u: &User<'_, S>) -> Rect {
    bar(u, true).unwrap().thumb.unwrap()
}

/// Let `seconds` pass.
fn wait(u: &mut User<'_, S>, seconds: f32) {
    u.frames((seconds * 60.0).round() as usize);
}

#[test]
fn base_ui_the_thumb_shows_how_much_there_is_and_where() {
    let mut u = user(S::default());
    let track = bar(&u, true).unwrap().rect;
    assert_eq!((track.size(), u.state().viewport.size()), (vec2(10.0, 200.0), vec2(200.0, 200.0)), "beside the content");
    assert_eq!(track.min.x, u.state().viewport.max.x);
    assert_eq!((thumb(&u).min.y, thumb(&u).height()), (track.min.y, 40.0));
    u.state_mut().scroll_to = Some(vec2(0.0, 800.0));
    u.settle();
    assert_eq!((y(&u), thumb(&u).max.y), (800.0, track.max.y));
    u.state_mut().content.y = 400.0;
    u.settle();
    assert_eq!((thumb(&u).height(), y(&u)), (100.0, 200.0), "less content: a longer thumb, the offset within it");
}

#[test]
fn radix_no_bar_without_overflow_unless_always() {
    for (show, bars) in [(ShowBars::Auto, 0), (ShowBars::Hover, 0), (ShowBars::Scroll, 0), (ShowBars::Always, 1)] {
        let mut u = user(S { show, content: vec2(100.0, 100.0), ..S::default() });
        u.hover_at(u.state().viewport.center());
        assert_eq!(u.state().bars.len(), bars, "{show:?}");
        assert!(u.state().bars.iter().all(|b| b.thumb.is_none()));
        u.tab_to("Before");
        u.tab();
        assert_eq!(u.focused().as_deref(), Some("After"), "nothing to scroll: no Tab stop");
    }
}

#[test]
fn the_content_does_not_jump_when_it_starts_to_overflow() {
    for (show, width) in [(ShowBars::Auto, 200.0), (ShowBars::Always, 200.0), (ShowBars::Hover, 210.0), (ShowBars::Scroll, 210.0)] {
        let mut u = user(S { show, content: vec2(100.0, 100.0), ..S::default() });
        assert_eq!(u.state().viewport.width(), width, "{show:?}");
        u.state_mut().content.y = 900.0;
        u.settle();
        assert_eq!(u.state().viewport.width(), width, "{show:?}");
    }
}

#[test]
fn base_ui_dragging_the_thumb_scrolls_and_stops_at_the_ends() {
    let mut u = user(S::default());
    let from = thumb(&u).min + vec2(5.0, 10.0);
    u.press_at(from, PointerButton::Primary);
    assert_eq!(y(&u), 0.0, "a press on the thumb moves nothing");
    assert!(bar(&u, true).unwrap().dragged);
    u.hover_at(from + vec2(0.0, 40.0));
    assert_eq!(y(&u), 200.0);
    u.hover_at(from + vec2(150.0, 80.0));
    assert_eq!(y(&u), 400.0, "beside the track it goes on");
    u.hover_at(from + vec2(0.0, 900.0));
    assert_eq!(y(&u), 800.0);
    u.hover_at(from + vec2(0.0, 40.0));
    assert_eq!(y(&u), 200.0, "back to where the hold says");
    u.release_at(from + vec2(0.0, 40.0), PointerButton::Primary);
    u.hover_at(from + vec2(0.0, 100.0));
    assert_eq!((y(&u), bar(&u, true).unwrap().dragged), (200.0, false));
}

#[test]
fn base_ui_a_press_on_the_track_jumps_there_and_can_be_dragged_on() {
    let mut u = user(S::default());
    let track = bar(&u, true).unwrap().rect;
    let at = pos2(track.center().x, track.min.y + 100.0);
    u.press_at(at, PointerButton::Primary);
    assert_eq!((y(&u), thumb(&u).center().y), (400.0, at.y));
    u.hover_at(at + vec2(0.0, 20.0));
    assert_eq!(y(&u), 500.0);
    u.release_at(at + vec2(0.0, 20.0), PointerButton::Primary);
    // A quick click, both halves in one frame.
    let at = pos2(at.x, track.min.y + 60.0);
    let click = [true, false].map(|pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    u.one_frame(click);
    assert_eq!((y(&u), bar(&u, true).unwrap().dragged), (200.0, false));
}

#[test]
fn base_ui_other_buttons_do_nothing_on_a_bar() {
    let mut u = user(S::default());
    let track = bar(&u, true).unwrap().rect;
    for button in [PointerButton::Secondary, PointerButton::Middle] {
        u.press_at(track.center(), button);
        u.hover_at(track.center_bottom());
        u.release_at(track.center_bottom(), button);
        assert_eq!(y(&u), 0.0, "{button:?}");
    }
}

#[test]
fn base_ui_pressing_a_bar_leaves_focus_where_it_is() {
    let mut u = user(S::default());
    for name in ["Before", "Log", "After"] {
        u.tab_to(name);
        let track = bar(&u, true).unwrap().rect;
        u.press_at(track.center(), PointerButton::Primary);
        u.hover_at(track.center_bottom());
        assert_eq!(u.focused().as_deref(), Some(name), "held");
        u.release_at(track.center_bottom(), PointerButton::Primary);
        assert_eq!(u.focused().as_deref(), Some(name));
        u.click_at(track.center());
        assert_eq!(u.focused().as_deref(), Some(name), "clicked");
        u.press_at(track.center(), PointerButton::Secondary);
        u.release_at(track.center(), PointerButton::Secondary);
        assert_eq!(u.focused().as_deref(), Some(name), "right-clicked");
    }
    u.tab_to("Before");
    u.click_at(pos2(390.0, 390.0));
    assert_eq!(u.focused(), None, "only for the bars");
}

#[test]
fn dragging_a_bar_leaves_a_text_field_editing() {
    let h = Harness::builder().with_size(vec2(400.0, 400.0)).build_ui_state(
        |ui, (text, bar): &mut (String, Rect)| {
            let label = ui.label("Name");
            ui.text_edit_singleline(text).labelled_by(label.id);
            let paint = |_: &egui::Ui, b: &ScrollBar| *bar = b.rect;
            ScrollArea::vertical("Log").max_height(200.0).show(ui, paint, |ui| ui.allocate_exact_size(vec2(50.0, 900.0), egui::Sense::hover()));
        },
        (String::new(), Rect::NOTHING),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u.tab();
    u.type_text("ab");
    let bar = u.state().1;
    u.press_at(bar.center(), PointerButton::Primary);
    u.type_text("c");
    u.hover_at(bar.center_bottom());
    u.release_at(bar.center_bottom(), PointerButton::Primary);
    u.type_text("d");
    assert_eq!(u.state().0, "abcd");
}

#[test]
fn a_modal_dialog_keeps_requests_and_keys_from_it() {
    let h = Harness::builder().with_size(vec2(400.0, 400.0)).build_ui_state(
        |ui, (open, offset): &mut (bool, f32)| {
            let out = ScrollArea::vertical("Log").max_height(200.0).show(ui, Wireframe::scroll_bar, |ui| {
                ui.allocate_exact_size(vec2(50.0, 900.0), egui::Sense::hover());
            });
            *offset = out.offset.y;
            bisque_ui::Dialog::new("d", open).show(ui.ctx(), |ui, parts| {
                parts.title(ui, "Sure?", |ui| ui.label("Sure?"));
                parts.close(ui, "Close", |ui, _| ui.label("Close"));
            });
        },
        (false, 0.0),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab_to("Log");
    let id = u.find("Log").accesskit_node().locate().0;
    u.state_mut().0 = true;
    u.settle();
    u.harness().event(Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: Action::ScrollDown,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: id,
        data: None,
    }));
    u.key(Key::PageDown);
    assert_eq!(u.state().1, 0.0);
}

#[test]
fn the_wheel_scrolls_over_the_content_and_over_the_bar() {
    for over_bar in [false, true] {
        let mut u = user(S::default());
        let at = if over_bar { bar(&u, true).unwrap().rect.center() } else { u.state().viewport.center() };
        u.wheel_at(at, vec2(0.0, -100.0));
        wait(&mut u, 0.5);
        assert!((y(&u) - 100.0).abs() < 1.0, "over the bar: {over_bar}: {}", y(&u));
        u.wheel_at(at, vec2(0.0, 5000.0));
        wait(&mut u, 1.0);
        assert_eq!(y(&u), 0.0);
    }
}

#[test]
fn base_ui_the_wheel_goes_on_to_the_area_around_it_at_an_end() {
    for over_bar in [false, true] {
        let mut u = user(S { nested: true, ..S::default() });
        let at = |u: &User<'_, S>| if over_bar { bar(u, true).unwrap().rect.center() } else { u.state().viewport.center() };
        let pos = at(&u);
        u.wheel_at(pos, vec2(0.0, -100.0));
        wait(&mut u, 0.5);
        assert!(y(&u) > 90.0 && u.state().outer == 0.0, "over the bar: {over_bar}");
        u.state_mut().scroll_to = Some(vec2(0.0, 800.0));
        u.settle();
        u.wheel_at(pos, vec2(0.0, -60.0));
        wait(&mut u, 0.5);
        assert!(u.state().outer > 50.0, "over the bar: {over_bar}: {}", u.state().outer);
    }
}

#[test]
fn wcag_2_1_1_every_scrolling_key() {
    let mut u = user(S::default());
    u.tab_to("Log");
    assert!(u.state().ring);
    let at = |u: &mut User<'_, S>, key, want: f32| {
        u.key(key);
        assert_eq!((y(u), u.focused().as_deref()), (want, Some("Log")), "{key:?}");
    };
    at(&mut u, Key::ArrowDown, 40.0);
    at(&mut u, Key::ArrowDown, 80.0);
    at(&mut u, Key::ArrowUp, 40.0);
    at(&mut u, Key::PageDown, 215.0);
    at(&mut u, Key::Space, 390.0);
    at(&mut u, Key::PageUp, 215.0);
    at(&mut u, Key::End, 800.0);
    at(&mut u, Key::ArrowDown, 800.0);
    at(&mut u, Key::ArrowRight, 800.0);
    at(&mut u, Key::Home, 0.0);
    u.key(Key::End);
    u.chord(Modifiers::SHIFT, Key::Space);
    assert_eq!(y(&u), 625.0);
    u.chord(Modifiers::COMMAND, Key::Home);
    assert_eq!(y(&u), 0.0);
    u.hold(Key::ArrowDown, 5);
    assert_eq!(y(&u), 240.0, "held");
}

#[test]
fn several_keys_in_one_frame_all_count() {
    let mut u = user(S::default());
    u.tab_to("Log");
    let key = |key, pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
    u.one_frame([Key::PageDown, Key::ArrowDown, Key::ArrowDown].into_iter().flat_map(|k| [key(k, true), key(k, false)]));
    assert_eq!(y(&u), 255.0);
}

#[test]
fn a_key_that_moves_nothing_is_left_for_the_app() {
    let mut u = user(S::default());
    u.tab_to("Log");
    u.key(Key::PageDown);
    assert_eq!(u.state().space, 0);
    u.key(Key::End);
    u.key(Key::PageDown);
    assert_eq!(u.state().space, 1);
}

/// Its content got shorter: the focus stays until the user goes on.
#[test]
fn with_nothing_left_to_scroll_it_keeps_the_focus_until_tab() {
    let mut u = user(S::default());
    u.tab_to("Log");
    u.key(Key::End);
    u.state_mut().content.y = 100.0;
    u.settle();
    for key in [Key::ArrowDown, Key::ArrowUp, Key::PageDown] {
        u.key(key);
        assert_eq!((u.focused().as_deref(), y(&u)), (Some("Log"), 0.0), "{key:?}");
    }
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Before"), "not a Tab stop any more");
}

#[test]
fn keys_scroll_sideways() {
    let mut u = user(S { axes: Vec2b::new(true, false), content: vec2(1000.0, 50.0), ..S::default() });
    u.tab_to("Log");
    let x = |u: &User<'_, S>| u.state().offset.x;
    u.key(Key::ArrowRight);
    assert_eq!(x(&u), 40.0);
    u.key(Key::ArrowDown);
    assert_eq!(x(&u), 40.0);
    u.key(Key::End);
    assert_eq!((x(&u), u.state().max), (790.0, vec2(790.0, 0.0)));
    u.key(Key::PageUp);
    u.key(Key::ArrowLeft);
    assert_eq!(x(&u), 790.0 - 210.0 * 0.875 - 40.0);
}

#[test]
fn a_key_stops_what_is_left_of_a_wheel_turn() {
    let mut u = user(S::default());
    u.tab_to("Log");
    let at = u.state().viewport.center();
    let h = u.harness();
    h.event(Event::PointerMoved(at));
    h.event(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -300.0),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    h.step();
    h.step();
    u.key(Key::Home);
    wait(&mut u, 0.5);
    assert_eq!(y(&u), 0.0);
}

#[test]
fn wcag_2_4_11_a_control_that_gets_focus_scrolls_into_view() {
    let mut u = user(S { buttons: true, ..S::default() });
    u.tab_to("Log");
    let visible = |u: &User<'_, S>, name: &str| u.state().viewport.expand(0.5).contains_rect(u.rect(name));
    for i in 0..20 {
        let was = y(&u);
        u.tab();
        let name = format!("Item {i}");
        assert_eq!(u.focused(), Some(name.clone()));
        let below = u.state().viewport.bottom() - u.rect(&name).bottom();
        assert!(y(&u) == was || below < 12.0, "no further than it has to: {name} is {below} above the edge");
        assert!(visible(&u, &name), "{name} at {:?}, offset {}", u.rect(&name), y(&u));
    }
    let before = y(&u);
    u.tab();
    assert_eq!((u.focused().as_deref(), y(&u)), (Some("After"), before), "leaving doesn't scroll");
    for i in (0..20).rev() {
        u.shift_tab();
        assert!(visible(&u, &format!("Item {i}")), "backwards: Item {i}");
    }
    // It is brought in once: the user may scroll it away.
    let at = u.state().viewport.center();
    u.wheel_at(at, vec2(0.0, -400.0));
    wait(&mut u, 1.0);
    assert!(y(&u) > 300.0, "{}", y(&u));
}

#[test]
fn a_click_on_the_content_focuses_it_for_the_keyboard() {
    let mut u = user(S::default());
    let at = u.state().viewport.center();
    u.click_at(at);
    assert_eq!((u.focused().as_deref(), u.state().ring), (Some("Log"), false), "no ring for the mouse");
    u.key(Key::PageDown);
    assert_eq!((y(&u), u.state().ring), (175.0, true));
}

#[test]
fn not_focusable_if_the_app_says_so() {
    let mut u = user(S { focusable: false, buttons: true, ..S::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Item 0"));
}

#[test]
fn disabled_nothing_scrolls_it() {
    let mut u = user(S { enabled: false, ..S::default() });
    let track = bar(&u, true).unwrap().rect;
    u.click_at(track.center());
    u.wheel_at(track.center(), vec2(0.0, -100.0));
    u.wheel_at(u.state().viewport.center(), vec2(0.0, -100.0));
    u.at("Log", Action::ScrollDown);
    wait(&mut u, 0.3);
    assert_eq!(y(&u), 0.0);
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
}

#[test]
fn radix_hover_bars_come_with_the_pointer_and_go_after_a_while() {
    let mut u = user(S { show: ShowBars::Hover, ..S::default() });
    assert!(bar(&u, true).is_none());
    u.hover_at(u.state().viewport.center());
    let track = bar(&u, true).expect("shown").rect;
    assert_eq!(track.max.x, u.state().viewport.max.x, "over the content");
    u.hover_at(pos2(390.0, 390.0));
    wait(&mut u, 0.4);
    assert!(bar(&u, true).is_some(), "not at once");
    wait(&mut u, 0.4);
    assert!(bar(&u, true).is_none());
}

#[test]
fn radix_scroll_bars_come_with_scrolling_and_stay_while_used() {
    let mut u = user(S { show: ShowBars::Scroll, ..S::default() });
    u.hover_at(u.state().viewport.right_center() - vec2(5.0, 0.0));
    assert!(bar(&u, true).is_none(), "a hidden bar isn't there");
    u.tab_to("Log");
    u.key(Key::ArrowDown);
    let at = thumb(&u).center();
    u.press_at(at, PointerButton::Primary);
    wait(&mut u, 1.5);
    assert!(bar(&u, true).is_some(), "held");
    u.release_at(at, PointerButton::Primary);
    wait(&mut u, 1.5);
    assert!(bar(&u, true).is_some(), "pointed at");
    u.hover_at(pos2(390.0, 390.0));
    wait(&mut u, 0.8);
    assert!(bar(&u, true).is_none());
}

#[test]
fn a_hidden_bar_does_not_eat_presses_on_the_content() {
    let mut u = user(S { show: ShowBars::Scroll, ..S::default() });
    let edge = u.state().viewport.right_center() - vec2(5.0, 0.0);
    u.click_at(edge);
    assert_eq!((y(&u), u.focused().as_deref()), (0.0, Some("Log")));
}

#[test]
fn base_ui_scrolling_is_only_the_users_and_ends() {
    let mut u = user(S::default());
    u.state_mut().scroll_to = Some(vec2(0.0, 300.0));
    u.settle();
    assert_eq!((y(&u), u.state().scrolling), (300.0, false), "the app scrolled it");
    u.state_mut().content.y = 300.0;
    u.settle();
    assert_eq!((y(&u), u.state().scrolling), (100.0, false), "the content shrank");
    u.tab_to("Log");
    u.key(Key::ArrowUp);
    assert!(u.state().scrolling);
    wait(&mut u, 0.6);
    assert!(!u.state().scrolling);
    u.wheel_at(u.state().viewport.center(), vec2(0.0, -30.0));
    assert!(u.state().scrolling);
}

#[test]
fn base_ui_what_is_hidden_beyond_each_edge() {
    let mut u = user(S { axes: Vec2b::TRUE, content: vec2(500.0, 1000.0), ..S::default() });
    assert_eq!(u.state().hidden, Hidden { left: 0.0, right: 300.0, top: 0.0, bottom: 810.0 });
    u.state_mut().scroll_to = Some(vec2(100.0, 810.0));
    u.settle();
    assert_eq!(u.state().hidden, Hidden { left: 100.0, right: 200.0, top: 810.0, bottom: 0.0 });
}

#[test]
fn base_ui_two_bars_leave_the_corner_free() {
    for show in [ShowBars::Always, ShowBars::Hover] {
        for rtl in [false, true] {
            let mut u = user(S { show, rtl, axes: Vec2b::TRUE, content: vec2(500.0, 1000.0), ..S::default() });
            u.hover_at(u.state().viewport.center());
            let (h, v) = (bar(&u, false).unwrap().rect, bar(&u, true).unwrap().rect);
            assert!(!h.intersects(v.shrink(0.01)), "{show:?}: {h} {v}");
            let corner = if rtl { pos2(v.min.x, h.max.y) } else { pos2(v.max.x, h.max.y) };
            assert!(!h.shrink(0.01).contains(corner) && !v.shrink(0.01).contains(corner));
            assert_eq!(v.min.x < h.min.x, rtl);
        }
    }
}

#[test]
fn base_ui_right_to_left() {
    let mut u = user(S { rtl: true, axes: Vec2b::TRUE, content: vec2(500.0, 1000.0), ..S::default() });
    let x = |u: &User<'_, S>| u.state().offset.x;
    assert_eq!(x(&u), 300.0, "it starts at the right");
    let (v, h) = (bar(&u, true).unwrap(), bar(&u, false).unwrap());
    assert_eq!(v.rect.max.x, u.state().viewport.min.x, "the bar is on the left");
    assert_eq!(h.thumb.unwrap().max.x, h.rect.max.x);
    u.tab_to("Log");
    u.key(Key::ArrowLeft);
    assert_eq!(x(&u), 260.0);
    u.state_mut().scroll_to = Some(vec2(0.0, 0.0));
    u.settle();
    wait(&mut u, 0.2);
    assert_eq!(x(&u), 0.0, "and is put there only once");
    // Sideways only: a page on is to the left.
    let mut u = user(S { rtl: true, axes: Vec2b::new(true, false), content: vec2(1000.0, 50.0), ..S::default() });
    u.tab_to("Log");
    u.key(Key::PageDown);
    assert!(x(&u) < 700.0);
    u.key(Key::Home);
    assert_eq!(x(&u), 790.0);
    u.key(Key::End);
    assert_eq!(x(&u), 0.0);
}

#[test]
fn it_is_a_named_scroll_view_with_its_position() {
    let mut u = user(S::default());
    {
        let n = u.find("Log").accesskit_node();
        let d = n.data();
        assert_eq!((n.role(), d.scroll_y(), d.scroll_y_min(), d.scroll_y_max(), d.scroll_x()), (Role::ScrollView, Some(0.0), Some(0.0), Some(800.0), None));
        assert!(d.supports_action(Action::ScrollDown) && !d.supports_action(Action::ScrollUp) && !d.supports_action(Action::ScrollRight));
        assert!(d.supports_action(Action::Focus) && !d.supports_action(Action::Click));
        assert_eq!(u.query_all_by_role(Role::ScrollBar).count(), 0, "bars are for the eye and the mouse (Base UI)");
    }
    u.tab_to("Log");
    u.key(Key::End);
    let n = u.find("Log").accesskit_node();
    assert_eq!(n.data().scroll_y(), Some(800.0));
    assert!(n.data().supports_action(Action::ScrollUp) && !n.data().supports_action(Action::ScrollDown));
}

#[test]
fn a_screen_reader_scrolls_it() {
    let mut u = user(S { nested: true, ..S::default() });
    u.at("Log", Action::ScrollDown);
    assert_eq!(y(&u), 175.0, "a page");
    u.at_with("Log", Action::ScrollDown, Some(ActionData::ScrollUnit(ScrollUnit::Item)));
    assert_eq!(y(&u), 215.0, "a line");
    u.at("Log", Action::ScrollUp);
    assert_eq!(y(&u), 40.0);
    u.at_with("Log", Action::SetScrollOffset, Some(ActionData::SetScrollOffset(Point { x: 50.0, y: 9e9 })));
    assert_eq!(u.state().offset, vec2(0.0, 800.0));
    u.at_with("Log", Action::SetScrollOffset, Some(ActionData::SetScrollOffset(Point { x: 0.0, y: f64::NAN })));
    assert_eq!((y(&u), u.state().outer), (800.0, 0.0), "and only this one");
    u.at("Log", Action::Focus);
    assert_eq!(u.focused().as_deref(), Some("Log"));
}

#[test]
fn a_screen_reader_brings_an_item_into_view() {
    let mut u = user(S { buttons: true, ..S::default() });
    let offers = u.find("Log").accesskit_node().data().child_supports_action(Action::ScrollIntoView);
    assert!(offers);
    u.at("Item 4", Action::ScrollIntoView);
    assert!(u.state().viewport.contains_rect(u.rect("Item 4")), "{}", y(&u));
}

#[test]
fn rows_out_of_view_are_not_laid_out() {
    #[derive(Default)]
    struct L(Vec<usize>, f32);
    let h = Harness::builder().with_size(vec2(300.0, 300.0)).build_ui_state(
        |ui, l: &mut L| {
            l.0.clear();
            ui.spacing_mut().item_spacing.y = 0.0;
            let out = ScrollArea::vertical("Rows").max_height(200.0).line(20.0).show_rows(ui, 20.0, 10_000, Wireframe::scroll_bar, |ui, range| {
                for i in range {
                    l.0.push(i);
                    let (rect, _) = ui.allocate_exact_size(vec2(100.0, 20.0), egui::Sense::hover());
                    ui.painter().text(rect.min, egui::Align2::LEFT_TOP, format!("Row {i}"), egui::FontId::default(), egui::Color32::WHITE);
                }
            });
            l.1 = out.offset.y;
        },
        L::default(),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab_to("Rows");
    u.key(Key::ArrowDown);
    assert_eq!(u.state().1, 20.0);
    u.key(Key::End);
    let rows = &u.state().0;
    assert!(rows.contains(&9999) && rows.len() < 14, "{rows:?}");
}

#[test]
fn below_the_fold_of_another_area_it_keeps_its_height() {
    let h = Harness::builder().with_size(vec2(400.0, 300.0)).build_ui_state(
        |ui, heights: &mut Vec<f32>| {
            heights.clear();
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.allocate_exact_size(vec2(50.0, 600.0), egui::Sense::hover());
                for (name, max) in [("A", Some(200.0)), ("B", None)] {
                    let mut area = ScrollArea::vertical(name);
                    if let Some(max) = max {
                        area = area.max_height(max);
                    }
                    let out = area.show(ui, Wireframe::scroll_bar, |ui| drop(ui.allocate_exact_size(vec2(50.0, 900.0), egui::Sense::hover())));
                    heights.push(out.response.rect.height());
                }
            });
        },
        vec![],
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    assert_eq!(*u.state(), [200.0, 64.0]);
}

#[test]
fn a_touch_drag_scrolls_the_content() {
    let mut u = user(S::default());
    let at = u.state().viewport.center();
    u.tap_at(at);
    assert_eq!(u.focused(), None, "nor does a tap");
    u.touch_down(at);
    assert_eq!(u.focused(), None, "touch doesn't focus it");
    for i in 1..=6 {
        u.harness().event(Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(1),
            phase: egui::TouchPhase::Move,
            pos: at - vec2(0.0, 10.0 * i as f32),
            force: None,
        });
        u.hover_at(at - vec2(0.0, 10.0 * i as f32));
    }
    assert!(y(&u) > 30.0, "{}", y(&u));
    assert!(u.state().scrolling);
    u.touch_up(at - vec2(0.0, 60.0));
    assert_eq!(u.focused(), None, "touch doesn't focus it");
}

#[test]
fn screen_reader_hears_a_scroll_area() {
    let mut u = user(S { buttons: true, ..S::default() });
    u.tab_to("Log");
    u.key(Key::PageDown);
    u.tab();
    u.tab();
    assert_snapshot!("sr_scroll_area", u.spoken().join("\n"));
}

/// Anything at all: the offset stays in range, the thumb on its track, the tree valid.
#[test]
fn a_storm_of_input_never_leaves_the_range() {
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    for show in [ShowBars::Auto, ShowBars::Hover, ShowBars::Scroll] {
        let mut u = user(S { show, axes: Vec2b::TRUE, content: vec2(700.0, 1500.0), ..S::default() });
        for step in 0..200 {
            let pos = pos2(next(260) as f32, next(260) as f32);
            match next(11) {
                0 => u.press_at(pos, PointerButton::Primary),
                1 | 2 => u.hover_at(pos),
                3 => u.release_at(pos, PointerButton::Primary),
                4 => u.wheel_at(pos, vec2(next(400) as f32 - 200.0, next(400) as f32 - 200.0)),
                5 => u.key([Key::PageDown, Key::End, Key::Home, Key::ArrowRight][next(4) as usize]),
                6 => u.tab(),
                7 => u.state_mut().content = vec2(next(900) as f32, next(3000) as f32),
                8 => u.state_mut().scroll_to = Some(vec2(next(2000) as f32 - 500.0, f32::MAX)),
                9 => u.pointer_gone(),
                _ => wait(&mut u, 0.3),
            }
            u.settle();
            let s = u.state();
            for d in 0..2 {
                assert!((-0.01..=s.max[d] + 0.01).contains(&s.offset[d]), "step {step}: {} of {}", s.offset, s.max);
            }
            for b in &s.bars {
                if let Some(t) = b.thumb {
                    assert!(b.rect.expand(0.1).contains_rect(t) && t.is_positive(), "step {step}: {t} on {}", b.rect);
                }
            }
        }
    }
}
