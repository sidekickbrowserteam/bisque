//! Toasts: the reference tests that `tests/toast.rs` doesn't cover: updating one, toasts beside
//! a modal dialog, where the focus goes. Base UI (`createToastManager`, `ToastViewport`), Radix,
//! React Aria (`useToast`). Frames are 100 ms.

use bisque_test::User;
use bisque_ui::{Button, Dialog, Priority, ToastOptions, Toasts};
use egui::accesskit::Role;
use egui::{pos2, vec2, Align2, Event, Id, Key, PointerButton, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

type U = User<'static, S>;
const AWAY: Pos2 = pos2(5.0, 300.0);
const KEEP: ToastOptions = ToastOptions { timeout: None, priority: Priority::Normal };

struct S {
    toasts: Toasts<&'static str>,
    dialog: bool,
    closed: Vec<u64>,
    /// Closing one adds this one.
    then: Option<&'static str>,
    pressed: Vec<&'static str>,
    /// "Work" is disabled.
    off: bool,
    /// A text field at the end, and what is in it.
    field: Option<String>,
}

fn button(ui: &mut egui::Ui, s: &mut S, name: &'static str) {
    if Button::new(name).show(ui, |ui, _| ui.label(name)).pressed.is_some() {
        s.pressed.push(name);
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    let ctx = ui.ctx().clone();
    ui.horizontal(|ui| {
        for name in ["Before", "Work", "After"] {
            if name == "Work" && s.off {
                Button::new(name).disabled(true).show(ui, |ui, _| ui.label(name));
            } else {
                button(ui, s, name);
            }
        }
    });
    if let Some(text) = &mut s.field {
        let name = ui.label("Note").id;
        ui.text_edit_singleline(text).labelled_by(name);
    }
    let mut dialog = s.dialog;
    Dialog::new("d", &mut dialog).label("Question").show(&ctx, |ui, _| {
        button(ui, s, "Yes");
        button(ui, s, "No");
    });
    s.dialog = dialog;
    let mut undone = false;
    let closed = s.toasts.show(&ctx, Align2::RIGHT_BOTTOM, vec2(-10.0, -10.0), |ui, t| {
        egui::Frame::new().inner_margin(8).show(ui, |ui| {
            ui.set_width(200.0);
            ui.label(*t.content);
            undone |= t.action(ui, format!("Undo {}", t.text), |ui, _| ui.label("Undo")).pressed.is_some();
            t.close(ui, |ui, _| ui.label("x"));
        });
    });
    if undone {
        s.pressed.push("Undo");
    }
    if !closed.is_empty() {
        if let Some(text) = s.then.take() {
            s.toasts.add(&ctx, text, text, KEEP);
        }
    }
    s.closed.extend(closed);
}

fn user() -> U {
    let s = S { toasts: Toasts::new("t", 3), dialog: false, closed: vec![], then: None, pressed: vec![], off: false, field: None };
    let h = Harness::builder().with_size(vec2(700.0, 500.0)).with_step_dt(0.1).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn add(u: &mut U, text: &'static str, options: ToastOptions) -> u64 {
    let ctx = u.harness().ctx.clone();
    let key = u.state_mut().toasts.add(&ctx, text, text, options);
    u.frames(2);
    key
}

fn names(u: &U) -> Vec<String> {
    let mut v: Vec<String> = u
        .query_all_by(|n| matches!(n.role(), Role::Dialog | Role::AlertDialog) && n.parent().is_some_and(|p| p.role() == Role::Region))
        .map(|n| n.accesskit_node().label().unwrap_or_default())
        .collect();
    v.dedup();
    v
}

/// The close button of the toast that says `text`.
fn x(u: &U, text: &str) -> Pos2 {
    let undo = u.rect(&format!("Undo {text}"));
    pos2(undo.left() + 3.0, undo.bottom() + 8.0)
}

fn said(u: &U) -> String {
    u.query_all_by(|n| n.role() == Role::Status).filter_map(|n| n.accesskit_node().label()).collect()
}

fn seconds(u: &mut U, s: f64) {
    u.frames((s * 10.0).round() as usize);
}

#[test]
fn base_ui_updating_one_says_it_and_starts_its_time_again() {
    let mut u = user();
    let ctx = u.harness().ctx.clone();
    let key = add(&mut u, "Saving", KEEP);
    seconds(&mut u, 9.0);
    assert_eq!(names(&u), ["Saving"], "stays while it loads");
    assert!(u.state_mut().toasts.update(&ctx, key, "Saved", "Saved", ToastOptions::default()));
    u.frames(2);
    assert_eq!(names(&u), ["Saved"]);
    assert_eq!(said(&u), "Saved");
    seconds(&mut u, 4.0);
    assert!(u.state_mut().toasts.update(&ctx, key, "Saved again", "Saved", ToastOptions::default()));
    seconds(&mut u, 4.0);
    assert_eq!(names(&u), ["Saved again"], "its time started again");
    seconds(&mut u, 1.5);
    assert!(names(&u).is_empty());
    assert_eq!(u.state().closed, [key]);
    assert!(!u.state_mut().toasts.update(&ctx, key, "Late", "Late", KEEP), "closed ones don't come back");
    u.frames(2);
    assert!(names(&u).is_empty());
}

#[test]
fn radix_a_time_given_while_the_pointer_is_on_it_counts_after_it_leaves() {
    let mut u = user();
    let ctx = u.harness().ctx.clone();
    let key = add(&mut u, "Saving", KEEP);
    let p = u.rect("Undo Saving").center();
    u.hover_at(p);
    u.state_mut().toasts.update(&ctx, key, "Saving", "Saving", ToastOptions::default());
    seconds(&mut u, 9.0);
    assert_eq!(names(&u), ["Saving"]);
    u.hover_at(AWAY);
    seconds(&mut u, 3.5);
    assert_eq!(names(&u), ["Saving"]);
    seconds(&mut u, 2.0);
    assert!(names(&u).is_empty());
}

#[test]
fn base_ui_closing_all_gives_the_focus_back() {
    let mut u = user();
    for t in ["One", "Two", "Three", "Four"] {
        add(&mut u, t, KEEP);
    }
    u.tab_to("Work");
    u.key(Key::F6);
    u.tab();
    let ctx = u.harness().ctx.clone();
    u.state_mut().toasts.close_all(&ctx);
    u.settle();
    assert!(names(&u).is_empty() && u.state().toasts.keys().is_empty());
    assert_eq!(u.focused().as_deref(), Some("Work"));
    // Also from the region itself, which is in no toast.
    add(&mut u, "Five", KEEP);
    u.key(Key::F6);
    assert_eq!(u.focused().as_deref(), Some("Notifications"));
    u.state_mut().toasts.close_all(&ctx);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Work"));
}

#[test]
fn react_aria_with_the_focus_on_the_region_escape_closes_the_newest_and_stays_there() {
    let mut u = user();
    for t in ["One", "Two", "Three"] {
        add(&mut u, t, KEEP);
    }
    u.tab_to("Work");
    u.key(Key::F6);
    for left in [vec!["Two", "One"], vec!["One"]] {
        u.key(Key::Escape);
        u.settle();
        assert_eq!(names(&u), left);
        assert_eq!(u.focused().as_deref(), Some("Notifications"));
    }
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Work"));
}

#[test]
fn base_ui_a_press_on_one_gives_the_focus_back_to_a_text_field() {
    let mut u = user();
    u.state_mut().field = Some(String::new());
    add(&mut u, "One", KEEP);
    let field = u.get_by_role(Role::TextInput).rect().center();
    u.click_at(field);
    assert_eq!(u.focused_role(), Some(Role::TextInput));
    // On its text first: that focuses nothing, and the field gives up its focus.
    let p = u.rect("Undo One").center_top() - vec2(0.0, 8.0);
    u.click_at(p);
    u.settle();
    let p = x(&u, "One");
    u.click_at(p);
    u.settle();
    assert!(names(&u).is_empty());
    assert_eq!(u.focused_role(), Some(Role::TextInput));
}

#[test]
fn base_ui_the_limit_can_change_while_they_show() {
    let mut u = user();
    for t in ["One", "Two", "Three", "Four"] {
        add(&mut u, t, KEEP);
    }
    assert_eq!(names(&u), ["Four", "Three", "Two"]);
    let ctx = u.harness().ctx.clone();
    u.state_mut().toasts.set_max_visible(&ctx, 1);
    u.settle();
    assert_eq!(names(&u), ["Four"]);
    u.state_mut().toasts.set_max_visible(&ctx, 9);
    u.settle();
    assert_eq!(names(&u), ["Four", "Three", "Two", "One"]);
}

#[test]
fn base_ui_the_time_of_one_counts_from_when_the_new_limit_shows_it() {
    let mut u = user();
    let ctx = u.harness().ctx.clone();
    u.state_mut().toasts.set_max_visible(&ctx, 1);
    add(&mut u, "One", ToastOptions::default());
    add(&mut u, "Two", ToastOptions::default());
    seconds(&mut u, 2.0);
    u.state_mut().toasts.set_max_visible(&ctx, 2);
    seconds(&mut u, 4.0);
    assert_eq!(names(&u), ["One"], "it had its time still to come");
    seconds(&mut u, 1.5);
    assert!(names(&u).is_empty(), "and it began with the new limit");
}

#[test]
fn radix_they_work_while_a_modal_dialog_is_open() {
    for dialog_first in [false, true] {
        let mut u = user();
        if !dialog_first {
            add(&mut u, "Saved", KEEP);
        }
        u.tab_to("Work");
        u.state_mut().dialog = true;
        u.settle();
        if dialog_first {
            add(&mut u, "Saved", KEEP);
        }
        let case = format!("dialog first: {dialog_first}");
        // A press in the dialog raises it.
        u.click("No");
        u.settle();
        assert_eq!(names(&u), ["Saved"], "{case}");
        u.click("Undo Saved");
        u.settle();
        assert_eq!(u.state().pressed, ["No", "Undo"], "{case}");
        assert!(u.state().dialog && names(&u).is_empty(), "{case}");
        // By keyboard, and back into the dialog.
        add(&mut u, "Sent", KEEP);
        u.at("Yes", egui::accesskit::Action::Focus);
        u.settle();
        u.key(Key::F6);
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("Notifications"), "{case}");
        u.tab();
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("Sent"), "{case}");
        u.key(Key::F6);
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("Yes"), "{case}");
        u.key(Key::F6);
        u.tab();
        u.key(Key::Escape);
        u.settle();
        assert!(names(&u).is_empty() && u.state().dialog, "{case}: Escape closes the toast, not the dialog");
        assert_eq!(u.focused().as_deref(), Some("Yes"), "{case}");
    }
}

#[test]
fn base_ui_closing_one_with_the_mouse_gives_the_focus_back_and_the_others_go_on() {
    let mut u = user();
    u.tab_to("Work");
    add(&mut u, "One", ToastOptions::default());
    add(&mut u, "Two", ToastOptions::default());
    let p = x(&u, "Two");
    u.click_at(p);
    u.settle();
    assert_eq!(names(&u), ["One"]);
    assert_eq!(u.focused().as_deref(), Some("Work"));
    u.hover_at(AWAY);
    seconds(&mut u, 6.0);
    assert!(names(&u).is_empty(), "nobody is in them");
}

#[test]
fn base_ui_shift_tab_goes_back_to_where_f6_came_from_and_tab_goes_on_from_there() {
    let mut u = user();
    add(&mut u, "One", KEEP);
    u.tab_to("Work");
    u.key(Key::F6);
    u.settle();
    u.shift_tab();
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Work"));
    u.key(Key::F6);
    for stop in ["One", "Undo One", "Close"] {
        u.tab();
        u.settle();
        assert_eq!(u.focused().as_deref(), Some(stop));
    }
    u.tab();
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("After"));
    assert!(!u.state().toasts.is_paused());
    // Reached with Tab, not with F6: the usual order.
    u.tab();
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Notifications"));
    u.shift_tab();
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("After"));
}

#[test]
fn base_ui_f6_is_left_alone_without_toasts_and_returns_to_nothing_if_nothing_had_the_focus() {
    let mut u = user();
    u.tab_to("Work");
    u.key(Key::F6);
    assert_eq!(u.focused().as_deref(), Some("Work"));
    u.harness().ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(Id::NULL)));
    u.settle();
    add(&mut u, "One", KEEP);
    u.key(Key::F6);
    assert_eq!(u.focused().as_deref(), Some("Notifications"));
    u.key(Key::F6);
    u.settle();
    assert_eq!(u.focused(), None);
}

#[test]
fn base_ui_closing_one_may_add_another() {
    for (toasts, next) in [(vec!["One"], "New"), (vec!["One", "Two"], "One")] {
        let mut u = user();
        u.state_mut().then = Some("New");
        for t in &toasts {
            add(&mut u, t, KEEP);
        }
        u.tab_to("Work");
        u.key(Key::F6);
        u.tab();
        u.key(Key::Escape);
        u.settle();
        assert_eq!(names(&u).len(), toasts.len());
        let focus = u.focused();
        assert!([Some(next), Some("Work"), Some("New")].contains(&focus.as_deref()), "{focus:?}");
        u.key(Key::F6);
        u.settle();
        assert!(u.focused().is_some());
    }
}

#[test]
fn react_aria_one_at_a_time_the_focus_goes_to_the_next() {
    let mut u = user();
    let ctx = u.harness().ctx.clone();
    u.state_mut().toasts.set_max_visible(&ctx, 1);
    add(&mut u, "One", KEEP);
    add(&mut u, "Two", KEEP);
    u.tab_to("Work");
    u.key(Key::F6);
    u.tab();
    u.key(Key::Escape);
    u.settle();
    assert_eq!((names(&u), u.focused().as_deref()), (vec!["One".into()], Some("One")));
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Work"));
}

#[test]
fn base_ui_one_added_in_the_background_waits_for_the_window() {
    let mut u = user();
    u.blur_window();
    add(&mut u, "One", ToastOptions::default());
    seconds(&mut u, 9.0);
    assert_eq!(names(&u), ["One"]);
    u.focus_window();
    seconds(&mut u, 3.5);
    assert_eq!(names(&u), ["One"]);
    seconds(&mut u, 2.0);
    assert!(names(&u).is_empty());
}

#[test]
fn react_spectrum_the_region_can_have_a_name_of_its_own() {
    let mut u = user();
    let toasts = std::mem::replace(&mut u.state_mut().toasts, Toasts::new("other", 3));
    u.state_mut().toasts = toasts.label("Messages");
    add(&mut u, "One", KEEP);
    assert_eq!(u.get_by_role(Role::Region).accesskit_node().label().as_deref(), Some("Messages"));
}

#[test]
fn a_storm_keeps_the_focus_and_the_limit_in_order() {
    let mut u = user();
    let mut seed = 11_u32;
    let mut next = |n: u32| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (seed >> 16) % n
    };
    let ctx = u.harness().ctx.clone();
    for step in 0..1200 {
        match next(12) {
            0 | 1 => drop(add(&mut u, ["One", "Two", "Three", "Four"][next(4) as usize], if next(2) == 0 { KEEP } else { ToastOptions::default() })),
            2 => u.key(Key::F6),
            3 | 4 => u.tab(),
            5 => u.shift_tab(),
            6 => u.key(Key::Escape),
            7 => {
                let p = pos2(480.0 + next(210) as f32, 250.0 + next(240) as f32);
                u.harness().event(Event::PointerMoved(p));
                u.press_at(p, PointerButton::Primary);
                u.release_at(p, PointerButton::Primary);
            }
            8 => {
                let keys = u.state().toasts.keys();
                if !keys.is_empty() {
                    let key = keys[next(keys.len() as u32) as usize];
                    assert!(u.state_mut().toasts.update(&ctx, key, "Changed", "Changed", ToastOptions::default()));
                }
            }
            9 => u.state_mut().dialog = next(3) == 0,
            10 => u.state_mut().toasts.set_max_visible(&ctx, 1 + next(4) as usize),
            _ => seconds(&mut u, f64::from(next(20)) / 10.0),
        }
        u.settle();
        assert!(names(&u).len() <= 4, "step {step}");
        assert_eq!(u.state().toasts.visible().is_empty(), u.state().toasts.keys().is_empty(), "step {step}");
    }
    u.state_mut().toasts.close_all(&ctx);
    u.state_mut().dialog = false;
    u.settle();
    u.tab_to("Work");
}

#[test]
fn react_aria_tab_goes_round_in_a_modal_dialog_and_passes_them() {
    let mut u = user();
    u.tab_to("Work");
    u.state_mut().dialog = true;
    u.settle();
    add(&mut u, "Saved", KEEP);
    for want in ["No", "Yes", "No", "Yes"] {
        u.tab();
        u.settle();
        assert_eq!(u.focused().as_deref(), Some(want));
    }
    for want in ["No", "Yes"] {
        u.shift_tab();
        u.settle();
        assert_eq!(u.focused().as_deref(), Some(want));
    }
}

#[test]
fn react_aria_closing_the_focused_one_from_code_moves_the_focus_on() {
    let mut u = user();
    let one = add(&mut u, "One", KEEP);
    let two = add(&mut u, "Two", KEEP);
    u.tab_to("Work");
    u.key(Key::F6);
    u.tab();
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Two"));
    let ctx = u.harness().ctx.clone();
    u.state_mut().toasts.close(&ctx, two);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("One"));
    u.state_mut().toasts.close(&ctx, one);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Work"));
}

#[test]
fn base_ui_the_pointer_and_the_focus_each_hold_the_time() {
    let mut u = user();
    add(&mut u, "One", ToastOptions::default());
    u.tab_to("Work");
    let p = u.rect("Undo One").center();
    u.hover_at(p);
    u.key(Key::F6);
    u.hover_at(AWAY);
    assert!(u.state().toasts.is_paused(), "the focus is in it");
    u.hover_at(p);
    u.key(Key::F6);
    assert!(u.state().toasts.is_paused(), "the pointer is on it");
    u.hover_at(AWAY);
    u.frames(1);
    assert!(!u.state().toasts.is_paused());
}

#[test]
fn base_ui_the_focus_stays_in_one_while_another_closes_and_never_goes_to_a_disabled_button() {
    let mut u = user();
    let one = add(&mut u, "One", KEEP);
    let two = add(&mut u, "Two", KEEP);
    u.tab_to("Work");
    u.key(Key::F6);
    u.tab();
    u.settle();
    let ctx = u.harness().ctx.clone();
    u.state_mut().toasts.close(&ctx, one);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Two"));
    u.state_mut().off = true;
    u.settle();
    u.state_mut().toasts.close(&ctx, two);
    u.settle();
    assert_ne!(u.focused().as_deref(), Some("Work"));
    u.tab();
    u.settle();
    assert!(u.focused().is_some(), "the keyboard still works");
}

struct Groups {
    toasts: Vec<Toasts<&'static str>>,
    dialog: bool,
}

/// Groups of toasts in the corners, beside a modal dialog or not.
fn groups(n: usize, dialog: bool) -> User<'static, Groups> {
    let corners = [Align2::RIGHT_BOTTOM, Align2::LEFT_BOTTOM, Align2::RIGHT_TOP];
    let toasts = (0..n).map(|i| Toasts::new(("group", i), 3).label(["First", "Second", "Third"][i])).collect();
    let app = move |ui: &mut egui::Ui, s: &mut Groups| {
        let ctx = ui.ctx().clone();
        for name in ["Before", "Work"] {
            Button::new(name).show(ui, |ui, _| ui.label(name));
        }
        Dialog::new("d", &mut s.dialog).label("Question").show(&ctx, |ui, _| {
            Button::new("Yes").show(ui, |ui, _| ui.label("Yes"));
        });
        for (t, at) in s.toasts.iter_mut().zip(corners) {
            t.show(&ctx, at, vec2(-10.0, -10.0) * at.to_sign(), |ui, t| {
                t.close(ui, |ui, _| ui.label("x"));
            });
        }
    };
    let mut u = User::new(Harness::builder().with_size(vec2(600.0, 400.0)).with_step_dt(0.1).build_ui_state(app, Groups { toasts, dialog }));
    let ctx = u.harness().ctx.clone();
    bisque_ui::install(&ctx);
    for (i, text) in ["One", "Two", "Three"].into_iter().take(n).enumerate() {
        u.state_mut().toasts[i].add(&ctx, text, text, KEEP);
    }
    u.settle();
    u
}

/// React Aria `useLandmark`: F6 goes from one landmark to the next.
#[test]
fn react_aria_f6_goes_through_every_group_of_toasts_and_back() {
    for dialog in [false, true] {
        let mut u = groups(3, dialog);
        let from = if dialog { "Yes" } else { "Work" };
        u.at(from, egui::accesskit::Action::Focus);
        u.settle();
        for round in 0..2 {
            for to in ["First", "Second", "Third", from] {
                u.key(Key::F6);
                u.settle();
                assert_eq!(u.focused().as_deref(), Some(to), "round {round}, dialog: {dialog}");
            }
        }
        // From inside a toast too, and past a group that has none.
        let ctx = u.harness().ctx.clone();
        u.state_mut().toasts[1].close_all(&ctx);
        u.settle();
        u.key(Key::F6);
        u.tab();
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("One"));
        u.key(Key::F6);
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("Third"));
        // The last toast of the last group closes: back to where it was before the first.
        u.tab();
        u.key(Key::Escape);
        u.settle();
        assert_eq!(u.focused().as_deref(), Some(from), "dialog: {dialog}");
        assert_eq!(u.state().dialog, dialog);
    }
}

#[test]
fn f6_to_a_group_that_empties_in_the_same_frame_gives_the_focus_back() {
    let mut u = groups(2, false);
    u.tab_to("Work");
    u.key(Key::F6);
    u.settle();
    let ctx = u.harness().ctx.clone();
    u.state_mut().toasts[1].close_all(&ctx);
    u.key(Key::F6);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Work"));
}

/// React Aria `useLandmark`: Shift+F6 goes to the one before.
#[test]
fn react_aria_shift_f6_goes_through_the_groups_backwards() {
    for dialog in [false, true] {
        let mut u = groups(3, dialog);
        let from = if dialog { "Yes" } else { "Work" };
        u.at(from, egui::accesskit::Action::Focus);
        u.settle();
        for to in ["Third", "Second", "First", from, "Third"] {
            u.chord(egui::Modifiers::SHIFT, Key::F6);
            u.settle();
            assert_eq!(u.focused().as_deref(), Some(to), "dialog: {dialog}");
        }
        // The two undo each other.
        u.chord(egui::Modifiers::SHIFT, Key::F6);
        u.settle();
        u.key(Key::F6);
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("Third"), "dialog: {dialog}");
        u.key(Key::F6);
        u.settle();
        assert_eq!(u.focused().as_deref(), Some(from), "dialog: {dialog}");
    }
    // One group: there and back, as F6 does.
    let mut u = groups(1, false);
    u.tab_to("Work");
    for to in ["First", "Work"] {
        u.chord(egui::Modifiers::SHIFT, Key::F6);
        u.settle();
        assert_eq!(u.focused().as_deref(), Some(to));
    }
}

/// Screen readers draw a frame around it: around the toasts, not around all the room there was for them.
#[test]
fn the_region_is_where_the_toasts_are() {
    let mut u = user();
    for n in 1..=2 {
        add(&mut u, ["One", "Two"][n - 1], KEEP);
        u.settle();
        let place = |role| u.query_all_by_role(role).filter(|n| n.accesskit_node().raw_bounds().is_some()).map(|n| n.rect()).collect::<Vec<_>>();
        let toasts = place(Role::Dialog);
        assert_eq!(toasts.len(), n);
        let all = toasts.iter().copied().reduce(egui::Rect::union).unwrap();
        let region = place(Role::Region)[0];
        assert!((region.min - all.min).length() < 1.0 && (region.max - all.max).length() < 1.0, "{region:?} around {all:?}");
    }
}
