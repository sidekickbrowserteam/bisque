//! Where overlays are and how large (coverage plan, section 3): the bench has what is in the page,
//! these float over it. Each is tried at every corner, with every length of text, in windows that
//! are too small, and while its content changes.

use bisque_ui::core::tooltip::TooltipConfig;
use bisque_ui::{Button, Dialog, HoverCard, Priority, ToastOptions, Toasts, Tooltip};
use egui::accesskit::Role;
use egui::{pos2, vec2, Align2, Key, Rect, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

const TEXTS: [(&str, &str); 4] = [
    ("a letter", "i"),
    ("a sentence", "A long sentence that says a lot more than there is room for on a single line of this small window"),
    ("a word", "Donaudampfschifffahrtselektrizitaetenhauptbetriebswerkbauunterbeamtengesellschaft"),
    ("lines", "One\nTwo\nThree\nFour"),
];

const WINDOWS: [Vec2; 4] = [vec2(500.0, 400.0), vec2(200.0, 400.0), vec2(500.0, 120.0), vec2(160.0, 120.0)];

const CORNERS: [Align2; 9] = [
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

struct S {
    what: &'static str,
    at: Align2,
    text: String,
    lines: usize,
    open: bool,
    toasts: Toasts<String>,
    trigger: Rect,
    /// The overlay, or the toasts, on the last frame.
    seen: Vec<Rect>,
    /// Page Down presses the overlay left for the app.
    left: usize,
    clicks: usize,
}

/// Where an overlay is: all of it, or if it scrolls the part that shows. (Whatever hangs out of the
/// window is cut off too, so a part smaller than it may be is no scrolling.)
fn shown(ui: &egui::Ui, most: f32) -> Rect {
    let (all, part) = (ui.min_rect(), ui.min_rect().intersect(ui.clip_rect()));
    if all.height() > most + 0.5 && part.height() > most - 1.0 {
        part
    } else {
        all
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    s.seen.clear();
    let window = ui.ctx().content_rect();
    let at = s.at.align_size_within_rect(vec2(50.0, 20.0), window);
    let trigger = ui
        .scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
            Button::new("Go").show(ui, |ui, _| ui.allocate_exact_size(vec2(50.0, 20.0), egui::Sense::hover()))
        })
        .inner;
    s.clicks += trigger.presses;
    let trigger = trigger.response;
    s.trigger = trigger.rect;
    let S { what, text, lines, open, toasts, seen, .. } = s;
    let body = |ui: &mut egui::Ui| {
        for _ in 0..*lines {
            ui.label(text.as_str());
        }
        for name in ["Yes", "No"] {
            Button::new(name).show(ui, |ui, _| ui.label(name));
        }
    };
    let ctx = ui.ctx().clone();
    match *what {
        "dialog" => {
            let out = Dialog::new("d", open).label("Question").show(&ctx, |ui, d| {
                body(ui);
                shown(ui, d.state.max_size.y)
            });
            seen.extend(out.inner);
        }
        "popover" => {
            let out = Dialog::popover("p", open).label("Question").trigger(&trigger).show(&ctx, |ui, d| {
                body(ui);
                shown(ui, d.state.max_size.y)
            });
            seen.extend(out.inner);
        }
        "tooltip" => {
            let config = TooltipConfig { delay: 0.0, ..TooltipConfig::default() };
            let out = Tooltip::new(text.as_str()).config(config).show(&ctx, &trigger, |ui, _| drop(ui.label(text.as_str())));
            seen.extend(out.rect);
        }
        _ => {
            toasts.show(&ctx, Align2::RIGHT_BOTTOM, vec2(-10.0, -10.0), |ui, t| {
                let r = ui.scope(|ui| {
                    ui.label(t.content.as_str());
                    t.close(ui, |ui, _| ui.label("x"));
                });
                // Scrolled ones are cut off on purpose; a stack that fits must not be.
                let part = r.response.rect.intersect(ui.clip_rect());
                seen.push(if part.is_positive() { part } else { r.response.rect });
            });
        }
    }
    s.left += usize::from(ctx.input(|i| i.key_pressed(Key::PageDown)));
}

fn harness(what: &'static str, size: Vec2, at: Align2, text: &str, lines: usize) -> Harness<'static, S> {
    let s = S { what, at, text: text.to_owned(), lines, open: true, toasts: Toasts::new("t", 3), trigger: Rect::NOTHING, seen: vec![], left: 0, clicks: 0 };
    let mut h = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    if what == "tooltip" {
        h.key_press(Key::Tab);
    }
    h.run_steps(20);
    h
}

fn report(problems: &[String]) {
    assert!(problems.is_empty(), "{} problems\n{}", problems.len(), problems.join("\n"));
}

#[test]
fn overlays_stay_in_the_window_with_every_text_at_every_corner() {
    let mut problems = vec![];
    for what in ["dialog", "popover", "tooltip"] {
        for size in WINDOWS {
            for at in CORNERS {
                for (kind, text) in TEXTS {
                    let h = harness(what, size, at, text, 1);
                    let case = format!("{what} with {kind} at {at:?} in {size:?}");
                    let window = Rect::from_min_size(egui::Pos2::ZERO, size);
                    let Some(&r) = h.state().seen.first() else {
                        problems.push(format!("{case}: not shown"));
                        continue;
                    };
                    // Where it fits beside its trigger, it doesn't cover it.
                    let t = h.state().trigger;
                    if !window.expand(0.6).contains_rect(r) {
                        problems.push(format!("{case}: out of the window: {r:?}"));
                    }
                    let room = [t.top(), size.y - t.bottom()].into_iter().any(|v| v >= r.height() + 12.0);
                    if what != "dialog" && room && r.shrink(1.0).intersects(t) {
                        problems.push(format!("{case}: over its trigger: {r:?} on {t:?}"));
                    }
                }
            }
        }
    }
    report(&problems);
}

/// WCAG 2.4.11, 1.4.10: whatever is in it can be reached and seen.
#[test]
fn what_is_in_a_tall_overlay_can_be_reached_and_seen() {
    let mut problems = vec![];
    for what in ["dialog", "popover"] {
        for size in [vec2(500.0, 200.0), vec2(200.0, 300.0)] {
            let mut h = harness(what, size, Align2::LEFT_TOP, "A line of text", 60);
            let window = Rect::from_min_size(egui::Pos2::ZERO, size);
            for _ in 0..4 {
                h.key_press(Key::Tab);
                h.run_steps(30);
                let Some(n) = h.query_all_by(|n| n.is_focused()).next() else { continue };
                let (name, at) = (n.accesskit_node().label(), n.rect());
                if ["Yes", "No"].map(Some).contains(&name.as_deref()) && !window.expand(0.6).contains_rect(at) {
                    problems.push(format!("{what} in {size:?}: {name:?} has the focus out of view: {at:?}"));
                }
            }
        }
    }
    report(&problems);
}

#[test]
fn an_overlay_that_grows_shrinks_or_whose_window_changes_stays_in_it() {
    let mut problems = vec![];
    for what in ["dialog", "popover"] {
        let mut h = harness(what, vec2(500.0, 400.0), Align2::CENTER_BOTTOM, "Text", 1);
        let first = h.state().seen[0];
        let mut size = vec2(500.0, 400.0);
        let steps: [(&str, usize, Vec2); 6] = [
            ("grows", 12, size),
            ("low window", 12, vec2(500.0, 250.0)),
            ("shrinks", 2, vec2(500.0, 250.0)),
            ("narrow window", 2, vec2(120.0, 250.0)),
            ("wide again", 2, vec2(500.0, 400.0)),
            ("as at first", 1, vec2(500.0, 400.0)),
        ];
        for (name, lines, to) in steps {
            h.state_mut().lines = lines;
            size = to;
            h.set_size(to);
            h.run_steps(10);
            let r = h.state().seen[0];
            if !Rect::from_min_size(egui::Pos2::ZERO, size).expand(0.6).contains_rect(r) {
                problems.push(format!("{what}, {name}: out of the window: {r:?}"));
            }
            // There is room enough above the trigger, if it scrolls there.
            let t = h.state().trigger;
            if what == "popover" && r.shrink(1.0).intersects(t) {
                problems.push(format!("{what}, {name}: over its trigger: {r:?} on {t:?}"));
            }
        }
        let last = h.state().seen[0];
        if (first.min - last.min).length() > 1.0 || (first.size() - last.size()).length() > 1.0 {
            problems.push(format!("{what}: {first:?} at first, {last:?} in the end"));
        }
    }
    report(&problems);
}

#[test]
fn toasts_stay_in_the_window_and_apart() {
    let mut problems = vec![];
    for size in WINDOWS {
        for (kind, text) in TEXTS {
            let mut h = harness("toast", size, Align2::LEFT_TOP, text, 1);
            for _ in 0..3 {
                let ctx = h.ctx.clone();
                h.state_mut().toasts.add(&ctx, text, text.to_owned(), ToastOptions { timeout: None, priority: Priority::Normal });
                h.run_steps(10);
            }
            let window = Rect::from_min_size(egui::Pos2::ZERO, size);
            let case = format!("toasts with {kind} in {size:?}");
            let seen = h.state().seen.clone();
            for (i, r) in seen.iter().enumerate() {
                // Three may be higher than a low window; then the newest is what shows.
                let must = size.y > 300.0 || i == 0;
                if (r.left() < -0.6 || r.right() > size.x + 0.6) || (must && !window.expand(0.6).contains_rect(*r)) {
                    problems.push(format!("{case}: {i} is out of the window: {r:?}"));
                }
                if seen[..i].iter().any(|o| o.shrink(1.0).intersects(*r)) {
                    problems.push(format!("{case}: {i} is over another"));
                }
            }
        }
    }
    report(&problems);
}

#[test]
fn a_hover_card_at_the_edge_stays_in_the_window() {
    for at in CORNERS {
        let size = vec2(300.0, 200.0);
        let scene = move |ui: &mut egui::Ui, seen: &mut Option<Rect>| {
            let at = at.align_size_within_rect(vec2(50.0, 20.0), ui.ctx().content_rect());
            let link = ui.scope_builder(egui::UiBuilder::new().max_rect(at), |ui| {
                bisque_ui::Link::new("Go").show(ui, |ui, _| ui.allocate_exact_size(vec2(50.0, 20.0), egui::Sense::hover())).response
            });
            let ctx = ui.ctx().clone();
            let out = HoverCard::new("card").show(&ctx, &link.inner, |ui, _| {
                ui.label(TEXTS[1].1);
                Button::new("Follow").show(ui, |ui, _| ui.label("Follow"));
            });
            *seen = out.rect;
        };
        let mut h = Harness::builder().with_size(size).with_step_dt(1.0 / 20.0).build_ui_state(scene, None);
        bisque_ui::install(&h.ctx);
        h.run_steps(2);
        let to = h.get_by_role(Role::Link).rect().center();
        h.hover_at(to - vec2(3.0, 0.0));
        h.run_steps(2);
        h.hover_at(to);
        h.run_steps(30);
        let r = h.state().expect("open");
        assert!(Rect::from_min_size(pos2(0.0, 0.0), size).expand(0.6).contains_rect(r), "{at:?}: {r:?}");
    }
}

/// WCAG 2.1.1: text without a control in it can be read to its end by keyboard.
#[test]
fn page_keys_scroll_a_tall_dialog_and_are_left_alone_in_a_short_one() {
    let mut h = harness("dialog", vec2(500.0, 200.0), Align2::LEFT_TOP, "A line of text", 60);
    let yes = h.get_by_label("Yes").rect().top();
    h.key_press(Key::PageUp);
    h.run_steps(30);
    let top = h.get_by_label("Yes").rect().top();
    assert!(top > yes + 100.0, "up from the focused button: {yes} to {top}");
    h.key_press(Key::PageDown);
    h.run_steps(30);
    assert_eq!(h.state().left, 0, "it was the dialog's");
    assert!(h.get_by_label("Yes").rect().top() < top - 100.0);
    let mut h = harness("dialog", vec2(500.0, 200.0), Align2::LEFT_TOP, "A line of text", 1);
    h.key_press(Key::PageDown);
    h.run_steps(5);
    assert_eq!(h.state().left, 1, "nothing to scroll");
}

/// As wide as the window and higher than any side has room for: it scrolls on the side with more.
#[test]
fn a_large_popover_scrolls_beside_its_trigger() {
    let size = vec2(300.0, 400.0);
    for (at, below) in [(Align2::CENTER_TOP, true), (Align2::CENTER_BOTTOM, false), (Align2::CENTER_CENTER, true)] {
        let h = harness("popover", size, at, TEXTS[1].1, 20);
        let (r, t) = (h.state().seen[0], h.state().trigger);
        assert!(Rect::from_min_size(egui::Pos2::ZERO, size).expand(0.6).contains_rect(r), "{at:?}: {r:?}");
        assert!(!r.shrink(1.0).intersects(t), "{at:?}: {r:?} over {t:?}");
        assert!(r.height() > 150.0, "{at:?}: {r:?} uses the room");
        if at != Align2::CENTER_CENTER {
            assert_eq!(r.top() > t.top(), below, "{at:?}");
        }
    }
}

/// With no room on any side a tooltip lies over its button, which still works.
#[test]
fn a_tooltip_over_its_button_lets_the_pointer_through() {
    let size = vec2(160.0, 120.0);
    let mut h = harness("tooltip", size, Align2::CENTER_CENTER, TEXTS[1].1, 1);
    let (r, t) = (h.state().seen[0], h.state().trigger);
    assert!(Rect::from_min_size(egui::Pos2::ZERO, size).expand(0.6).contains_rect(r) && r.intersects(t), "{r:?} on {t:?}");
    let at = r.intersect(t).center();
    for by in [vec2(-2.0, 0.0), Vec2::ZERO] {
        h.hover_at(at + by);
        h.run_steps(10);
    }
    assert_eq!(h.state().seen.len(), 1, "it stays while the pointer is there");
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE });
        h.run_steps(2);
    }
    assert_eq!(h.state().clicks, 1);
}

/// Another screen (as large in points) or a zoom (fewer points) while one is open: it stays open, in
/// the window and as large as its text needs, keeps the focus, and comes back to where it was.
#[test]
fn the_screen_scale_changes_while_one_is_open() {
    let mut problems = vec![];
    let start = vec2(480.0, 360.0);
    for what in ["dialog", "popover", "tooltip", "toast"] {
        for at in [Align2::LEFT_TOP, Align2::CENTER_CENTER, Align2::RIGHT_BOTTOM] {
            for zoom in [false, true] {
                let mut h = harness(what, start, at, TEXTS[1].1, 1);
                if what == "toast" {
                    let ctx = h.ctx.clone();
                    h.state_mut().toasts.add(&ctx, "Saved", "Saved".to_owned(), ToastOptions { timeout: None, priority: Priority::Normal });
                    h.run_steps(10);
                }
                let focus = h.ctx.memory(|m| m.focused());
                let first = h.state().seen[0];
                for scale in [1.25, 1.5, 2.0, 1.75, 1.0] {
                    if zoom {
                        h.set_pixels_per_point(scale);
                    } else {
                        h.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(scale);
                    }
                    h.run_steps(10);
                    assert_eq!(h.ctx.pixels_per_point(), scale);
                    let size = h.ctx.content_rect().size();
                    assert_eq!(size == start, !zoom || scale == 1.0, "{size:?}");
                    let case = format!("{what} at {at:?}, scale {scale}, zoom: {zoom}");
                    let Some(&r) = h.state().seen.first() else {
                        problems.push(format!("{case}: closed"));
                        break;
                    };
                    if !Rect::from_min_size(egui::Pos2::ZERO, size).expand(0.6).contains_rect(r) {
                        problems.push(format!("{case}: out of the window: {r:?}"));
                    }
                    if h.ctx.memory(|m| m.focused()) != focus {
                        problems.push(format!("{case}: the focus moved"));
                    }
                    // Whole pixels are finer or coarser, and so are the letters: a little is right.
                    let moved = (r.min - first.min).abs().max((r.max - first.max).abs()).max_elem();
                    if (!zoom || scale == 1.0) && moved > if scale == 1.0 { 0.1 } else { 16.0 } {
                        problems.push(format!("{case}: {first:?} became {r:?}"));
                    }
                }
            }
        }
    }
    report(&problems);
}

/// What fills the width (a line) doesn't make it wider when it is measured again.
#[test]
fn a_dialog_with_a_line_across_keeps_its_width_when_the_window_changes() {
    let scene = |ui: &mut egui::Ui, seen: &mut Rect| {
        let ctx = ui.ctx().clone();
        Dialog::new("d", &mut true).label("Question").show(&ctx, |ui, _| {
            ui.label("Save the changes?");
            ui.separator();
            Button::new("Yes").show(ui, |ui, _| ui.label("Yes"));
            *seen = ui.min_rect();
        });
    };
    let mut h = Harness::builder().with_size(vec2(500.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, Rect::NOTHING);
    bisque_ui::install(&h.ctx);
    h.run_steps(5);
    let first = *h.state();
    assert!(first.width() < 200.0, "{first:?}");
    for size in [vec2(700.0, 400.0), vec2(60.0, 400.0), vec2(500.0, 400.0)] {
        h.set_size(size);
        h.run_steps(5);
        if size.x > 100.0 {
            assert_eq!(h.state().size(), first.size(), "in {size:?}");
        }
    }
}

/// "Saving" becomes a sentence, and back: it is as large, and in the same place, as one opened with
/// that text, and then nothing changes any more.
#[test]
fn an_overlay_is_as_large_as_its_text_is_now() {
    let mut problems = vec![];
    let size = vec2(500.0, 400.0);
    for what in ["dialog", "popover", "tooltip", "toast"] {
        for (old, new) in [(0, 1), (1, 0), (0, 2), (2, 1), (0, 3), (3, 0)] {
            let start = |text: &str| {
                let mut h = harness(what, size, Align2::CENTER_CENTER, text, 1);
                if what == "toast" {
                    let ctx = h.ctx.clone();
                    let options = ToastOptions { timeout: None, priority: Priority::Normal };
                    let key = h.state_mut().toasts.add(&ctx, "old", text.to_owned(), options);
                    h.run_steps(10);
                    return (h, key);
                }
                (h, 0)
            };
            let (old, new) = (TEXTS[old], TEXTS[new]);
            let want = start(new.1).0.state().seen[0];
            let (mut h, key) = start(old.1);
            let focus = h.ctx.memory(|m| m.focused());
            h.state_mut().text = new.1.to_owned();
            let ctx = h.ctx.clone();
            h.state_mut().toasts.update(&ctx, key, "new", new.1.to_owned(), ToastOptions { timeout: None, priority: Priority::Normal });
            h.run_steps(4);
            let is = h.state().seen[0];
            h.run_steps(4);
            let case = format!("{what}, {} to {}", old.0, new.0);
            if (is.min - want.min).length() > 1.0 || (is.max - want.max).length() > 1.0 {
                problems.push(format!("{case}: {is:?}, not {want:?}"));
            }
            if h.state().seen[0] != is {
                problems.push(format!("{case}: it goes on changing: {is:?}, then {:?}", h.state().seen[0]));
            }
            if h.ctx.memory(|m| m.focused()) != focus {
                problems.push(format!("{case}: the focus moved"));
            }
        }
    }
    report(&problems);
}

/// It is laid out twice in a frame when its content changes: what is typed and pressed counts once,
/// and nobody sees a frame of another size.
#[test]
fn typing_and_pressing_in_a_dialog_that_grows_counts_once() {
    struct S {
        text: String,
        rows: usize,
        widths: Vec<f32>,
    }
    let scene = |ui: &mut egui::Ui, s: &mut S| {
        let ctx = ui.ctx().clone();
        let S { text, rows, widths } = s;
        let mut width = 0.0;
        Dialog::new("d", &mut true).label("Question").show(&ctx, |ui, _| {
            // It fills the width, but not while that is measured.
            width = ui.separator().rect.width();
            let name = ui.label("Notes").id;
            ui.add(egui::TextEdit::multiline(text).desired_rows(1).desired_width(150.0)).labelled_by(name);
            *rows += Button::new("More").show(ui, |ui, _| ui.label("More")).presses;
            for _ in 0..*rows {
                ui.label("A row");
            }
        });
        if !ctx.will_discard() {
            widths.push(width);
        }
    };
    let s = S { text: String::new(), rows: 0, widths: vec![] };
    let mut h = Harness::builder().with_size(vec2(500.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    h.run_steps(5);
    h.get_by_role(Role::MultilineTextInput).focus();
    h.run_steps(3);
    h.state_mut().widths.clear();
    let mut want = String::new();
    for i in 0..8 {
        let word = format!("w{i}");
        h.event(egui::Event::Text(word.clone()));
        h.key_press(Key::Enter);
        h.step();
        want += &format!("{word}\n");
    }
    h.run_steps(5);
    assert_eq!(h.state().text, want);
    for n in 1..=5 {
        let at = h.get_by_label("More").rect().center();
        h.hover_at(at);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE });
            h.step();
        }
        h.run_steps(5);
        assert_eq!(h.state().rows, n);
    }
    let widths = &h.state().widths;
    assert!(widths.iter().all(|w| (w - widths[0]).abs() < 0.5), "{widths:?}");
}

/// Content that is higher while it is measured than when it is shown: it is measured once for a
/// change, not for ever.
#[test]
fn an_overlay_is_measured_once_for_a_change() {
    let scene = |ui: &mut egui::Ui, s: &mut (f32, usize)| {
        let ctx = ui.ctx().clone();
        Dialog::new("d", &mut true).label("Question").show(&ctx, |ui, _| {
            s.1 += usize::from(ui.is_sizing_pass());
            ui.add_space(if ui.is_sizing_pass() { s.0 + 20.0 } else { s.0 });
            Button::new("Yes").show(ui, |ui, _| ui.label("Yes"));
        });
    };
    let mut h = Harness::builder().with_size(vec2(500.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, (10.0, 0));
    bisque_ui::install(&h.ctx);
    h.run_steps(10);
    for high in [40.0, 10.0] {
        *h.state_mut() = (high, 0);
        h.run_steps(20);
        assert_eq!(h.state().1, 1, "{high} points");
    }
}

/// Closed while its content changed, it is measured again in the frame it opens in: its first control
/// gets the focus all the same.
#[test]
fn a_dialog_that_changed_while_closing_gets_the_focus_when_it_opens_again() {
    struct S {
        open: bool,
        rows: usize,
    }
    let scene = |ui: &mut egui::Ui, s: &mut S| {
        let ctx = ui.ctx().clone();
        Button::new("Edit").show(ui, |ui, _| ui.label("Edit"));
        let S { open, rows } = s;
        Dialog::new("d", open).label("Question").show(&ctx, |ui, _| {
            for _ in 0..*rows {
                ui.label("A row");
            }
            Button::new("Yes").show(ui, |ui, _| ui.label("Yes"));
        });
    };
    let mut h = Harness::builder().with_size(vec2(500.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, S { open: false, rows: 1 });
    bisque_ui::install(&h.ctx);
    for rows in [1, 3, 2, 5] {
        h.state_mut().open = true;
        h.run_steps(5);
        let named = |h: &Harness<'_, S>| h.query_all_by(|n| n.is_focused()).next().and_then(|n| n.accesskit_node().label());
        assert_eq!(named(&h).as_deref(), Some("Yes"), "{rows} rows");
        // One frame with other content, and closed.
        h.state_mut().rows = rows;
        h.step();
        h.state_mut().open = false;
        h.run_steps(3);
    }
}
