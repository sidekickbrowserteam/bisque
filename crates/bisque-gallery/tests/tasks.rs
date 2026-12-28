//! The example app of Gesso, used as a person would.

use bisque_gallery::tasks::Tasks;
use bisque_test::{Lint, User};
use bisque_ui::core::Date;
use egui::{vec2, Key, Theme as Mode, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

fn today() -> Date {
    Date::new(2026, 12, 11).expect("a day")
}

fn user(width: f32) -> User<'static, Tasks> {
    let h = Harness::builder().with_size(vec2(width, 900.0)).with_step_dt(1.0 / 60.0);
    let h = h.build_ui_state(|ui, app: &mut Tasks| app.show(ui, Vec2::splat(-16.0)), Tasks::new(today()));
    bisque_ui::install(&h.ctx);
    gesso_ui::theme::install(&h.ctx, gesso_ui::Theme::default());
    let mut u = User::new(h);
    u.settle();
    u
}

fn names(u: &User<'_, Tasks>) -> Vec<String> {
    u.state().tasks.iter().map(|t| t.name.clone()).collect()
}

#[test]
fn a_task_is_added_done_and_found_again() {
    let mut u = user(460.0);
    u.tab_to("A new task");
    u.type_text("Call the bank");
    u.key(Key::Enter);
    u.settle();
    assert_eq!(names(&u).last().map(String::as_str), Some("Call the bank"));
    // Only spaces are no name.
    u.type_text("   ");
    u.key(Key::Enter);
    u.settle();
    assert_eq!(names(&u).len(), 5);
    u.click("Call the bank");
    u.settle();
    assert!(u.state().tasks[4].done);
    u.click("Done");
    u.settle();
    assert!(u.exists("Call the bank") && u.exists("Book the train") && !u.exists("Write the report"));
    u.click("Open");
    u.settle();
    assert!(!u.exists("Call the bank") && u.exists("Write the report"));
}

#[test]
fn a_task_is_edited_or_left_as_it_was() {
    let mut u = user(460.0);
    for (button, name) in [("Cancel", "Write the report"), ("Save", "Write the report!")] {
        u.click("Edit Write the report");
        u.settle();
        assert!(u.exists("Edit the task"));
        u.tab_to("Name");
        u.key(Key::End);
        u.type_text("!");
        u.click(button);
        u.settle();
        assert!(!u.exists("Edit the task"), "{button} closes it");
        assert_eq!(names(&u)[3], name, "{button}");
    }
    // Escape changes nothing.
    u.click("Edit Water the plants");
    u.settle();
    u.tab_to("Name");
    u.type_text("?");
    u.key(Key::Escape);
    u.settle();
    assert!(!u.exists("Edit the task"));
    assert_eq!(names(&u)[2], "Water the plants");
}

#[test]
fn what_is_deleted_comes_back() {
    let mut u = user(460.0);
    let before = u.state().tasks.clone();
    u.click("Edit Send the invoice");
    u.settle();
    u.click("Delete the task");
    u.settle();
    assert_eq!(names(&u), ["Book the train", "Water the plants", "Write the report"]);
    u.click("Undo");
    u.settle();
    assert_eq!(u.state().tasks, before, "in its place, with all that it had");
    assert!(!u.exists("Undo"));
    // All that is done: after a question.
    for (answer, left) in [("Keep them", 4), ("Delete them", 3)] {
        u.click("Tasks");
        u.settle();
        u.click("Delete what is done…");
        u.settle();
        u.click(answer);
        u.settle();
        assert_eq!(names(&u).len(), left, "{answer}");
    }
    u.click("Undo");
    u.settle();
    assert_eq!(u.state().tasks, before);
}

#[test]
fn the_app_is_accessible_and_has_room() {
    for mode in [Mode::Dark, Mode::Light] {
        for width in [240.0, 460.0] {
            for open in [None, Some("Edit Write the report"), Some("Tasks")] {
                let mut u = user(width);
                u.harness().ctx.set_theme(mode);
                open.iter().for_each(|name| u.click(name));
                u.settle();
                Lint::default().target_size(24.0).assert(&u.root().accesskit_node());
                for n in u.query_all_by(|n| n.label().is_some() && n.raw_bounds().is_some()) {
                    let r = n.rect();
                    assert!(r.left() >= -0.5 && r.right() <= width + 0.5, "{width} {open:?}: {:?} {r:?}", n.accesskit_node().label());
                }
            }
        }
    }
}

/// On a phone on its side, where the page is longer than the screen.
#[test]
fn the_page_scrolls_by_finger_from_any_control() {
    for name in ["Tasks", "A new task", "Add", "All", "Done", "Done so far", "Book the train"] {
        let h = Harness::builder().with_size(vec2(860.0, 420.0)).with_step_dt(1.0 / 60.0);
        let page = |ui: &mut egui::Ui, app: &mut Tasks| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| app.show(ui, Vec2::splat(-16.0)));
        };
        let h = h.build_ui_state(page, Tasks::new(today()));
        bisque_ui::install(&h.ctx);
        gesso_ui::theme::install(&h.ctx, gesso_ui::Theme { height: 48.0, ..gesso_ui::Theme::default() });
        let mut u = User::new(h);
        u.settle();
        let before = u.state().tasks.clone();
        let from = u.rect(name).center();
        u.touch_down(from);
        for step in 1..=10 {
            u.touch_move(from - vec2(0.0, 6.0 * step as f32));
        }
        let to = u.rect(name).center();
        assert!(from.y - to.y > 40.0, "{name}: from {from} to {to}");
        u.touch_up(from - vec2(0.0, 60.0));
        u.settle();
        assert_eq!(u.state().tasks, before, "{name}");
        assert!(u.exists("Send the invoice") && !u.exists("All are done"), "{name}: nothing was chosen or opened");
    }
}
