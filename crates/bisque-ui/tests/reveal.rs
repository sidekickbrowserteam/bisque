//! Keyboard focus is brought into view by the scroll area around it, as a browser does (WCAG
//! 2.4.11), and nothing else scrolls the page. The bench has the case for every component.

use bisque_test::User;
use bisque_ui::{Button, MenuButton, Overlay};
use egui::{Key, Rect};
use egui_kittest::Harness;

#[derive(Default)]
struct Page {
    offset: f32,
    open: bool,
    /// Gaps between the parts, in points.
    gap: f32,
    items: usize,
    /// With a control of egui's own after the second one.
    plain: bool,
}

fn page(ui: &mut egui::Ui, p: &mut Page) {
    let out = egui::ScrollArea::vertical().animated(false).show(ui, |ui| {
        for name in ["First", "Second", "Third"] {
            Button::new(name).show(ui, |ui, _| ui.label(name));
            ui.add_space(p.gap);
            if name == "Second" && p.plain {
                let _ = ui.button("Plain");
            }
        }
        MenuButton::new("Menu").show(
            ui,
            |ui, _| {
                ui.label("Menu");
            },
            |ui, m| {
                for i in 0..p.items {
                    m.item(ui, format!("Item {i}"), false, |ui, _| ui.label(format!("Item {i}")));
                }
            },
        );
        let trigger = Button::new("More").show(ui, |ui, _| ui.label("More")).response;
        p.open |= trigger.clicked();
        let place = bisque_ui::core::position::Placement::BOTTOM_START;
        Overlay::popover("more", &mut p.open).trigger(&trigger).anchor(trigger.rect, place, 4.0).show(ui.ctx(), |ui, _| {
            // Too high for the window: its last button is out of it.
            for i in 0..12 {
                let name = format!("Button {i}");
                Button::new(&name).show(ui, |ui, _| ui.label(&name));
            }
        });
        ui.add_space(600.0);
    });
    p.offset = out.state.clamped_offset().y;
}

fn user(gap: f32) -> User<'static, Page> {
    let h = Harness::builder().with_size(egui::vec2(300.0, 160.0)).build_ui_state(page, Page { gap, items: 14, ..Page::default() });
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h).unchecked();
    u.settle();
    u
}

fn in_view(r: Rect) -> bool {
    Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 160.0)).contains_rect(r)
}

#[test]
fn coming_back_shows_it_again() {
    let mut u = user(200.0);
    for name in ["First", "Second", "Third", "Second", "First", "Second"] {
        let back = matches!((u.focused().as_deref(), name), (Some("Third"), _) | (Some("Second"), "First"));
        if back {
            u.chord(egui::Modifiers::SHIFT, Key::Tab);
        } else {
            u.tab();
        }
        assert_eq!(u.focused().as_deref(), Some(name));
        assert!(in_view(u.rect(name)), "{name} at {:?}", u.rect(name));
    }
}

#[test]
fn a_click_scrolls_nothing() {
    let mut u = user(118.0);
    // Its lower part is below the window's edge.
    let at = u.rect("Second");
    assert!(at.top() < 158.0 && at.bottom() > 158.0, "{at:?}");
    u.click_at(egui::pos2(at.center().x, at.top() + 3.0));
    assert_eq!(u.focused().as_deref(), Some("Second"));
    assert_eq!(u.state().offset, 0.0);
}

#[test]
fn focus_in_a_popup_leaves_the_page_alone() {
    for (name, key) in [("Menu", Key::End), ("More", Key::Tab)] {
        let mut u = user(0.0);
        u.tab_to(name);
        u.key(Key::Enter);
        let before = u.state().offset;
        // On to what is past the window's edge.
        for _ in 0..13 {
            u.key(key);
            assert_eq!(u.state().offset, before, "{name}: at {:?}", u.focused());
        }
    }
}

#[test]
fn the_wheel_may_scroll_the_focus_away() {
    let mut u = user(200.0);
    u.tab_to("Second");
    let before = u.state().offset;
    u.wheel_at(egui::pos2(20.0, 80.0), egui::vec2(0.0, -300.0));
    assert!(u.state().offset > before + 200.0, "{} after {before}", u.state().offset);
}

/// Also from a control that isn't ours.
#[test]
fn coming_back_from_a_plain_control_shows_it_again() {
    let mut u = user(200.0);
    u.state_mut().plain = true;
    u.tab_to("Second");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Plain"));
    u.wheel_at(egui::pos2(20.0, 80.0), egui::vec2(0.0, -500.0));
    assert!(!in_view(u.rect("Second")));
    u.chord(egui::Modifiers::SHIFT, Key::Tab);
    assert_eq!(u.focused().as_deref(), Some("Second"));
    assert!(in_view(u.rect("Second")), "{:?}", u.rect("Second"));
}

/// A plain egui control in our scroll area is brought into view too.
#[test]
fn a_scroll_area_shows_any_focused_control() {
    let h = Harness::builder().with_size(egui::vec2(300.0, 300.0)).build_ui_state(
        |ui, _: &mut ()| {
            let paint = bisque_ui::wireframe::Wireframe::scroll_bar;
            bisque_ui::ScrollArea::vertical("Page").max_height(100.0).show(ui, paint, |ui| {
                for name in ["One", "Two", "Three"] {
                    let _ = ui.button(name);
                    ui.add_space(150.0);
                }
            });
        },
        (),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h).unchecked();
    u.settle();
    for name in ["One", "Two", "Three"] {
        u.tab_to(name);
        let at = u.rect(name);
        assert!(at.top() >= 0.0 && at.bottom() <= 109.0, "{name}: {at:?}");
    }
}
