//! Dialog and AlertDialog: the reference tests that `tests/dialog.rs` and
//! `tests/battle_overlay.rs` don't cover: what is in a dialog, what opened it, one after the
//! other. Radix (`Dialog`, `DismissableLayer`, `FocusScope`), Base UI (`DialogRoot`), React Aria
//! (`Dialog`, `FocusScope`), React Spectrum and Ariakit (`dialog-*`).

use bisque_test::User;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Button, Combobox, Dialog, Item, MenuButton, RadioGroup, ScrollArea, Tooltip};
use egui::accesskit::Role;
use egui::{pos2, vec2, Event, Id, Key, PointerButton, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

type U = User<'static, S>;

/// On the page, outside every dialog.
const PAGE: Pos2 = pos2(590.0, 590.0);

#[derive(Default)]
struct S {
    /// "Profile".
    open: bool,
    /// "Next", which takes its place.
    next: bool,
    /// Asked before the changes are lost.
    ask: bool,
    dirty: bool,
    modeless: bool,
    alert: bool,
    title: &'static str,
    no_title: bool,
    description: Option<&'static str>,
    /// Focus the name first.
    name_first: bool,
    /// Its own confirm button is disabled.
    confirm_disabled: bool,
    long: bool,
    tip: bool,
    animation: f32,
    name: String,
    note: String,
    size: Option<usize>,
    fruit: Option<usize>,
    details: bool,
    dismissed: Vec<bisque_ui::core::layer::DismissReason>,
    closed: usize,
    pressed: Vec<&'static str>,
    zoom: f32,
    /// Where the focus goes after closing: this field of the page.
    after: Option<&'static str>,
    /// Without its trigger; the page is one frame without the dialog's code.
    no_trigger: bool,
    not_shown: bool,
    search: String,
    filter: String,
}

fn look(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new().inner_margin(4).show(ui, |ui| ui.label(text));
}

fn button(ui: &mut egui::Ui, s: &mut S, text: &'static str) -> egui::Response {
    let out = Button::new(text).show(ui, |ui, _| look(ui, text));
    if out.pressed.is_some() {
        s.pressed.push(text);
    }
    out.response
}

fn field(ui: &mut egui::Ui, name: &'static str, text: &mut String) {
    let id = Id::unique(name);
    ui.add(egui::TextEdit::singleline(text).id(id).desired_width(120.0));
    ui.ctx().accesskit_node_builder(id, |n| n.set_label(name));
}

fn profile(ui: &mut egui::Ui, s: &mut S, parts: &mut bisque_ui::DialogParts) {
    if !s.no_title {
        parts.title(ui, s.title, |ui| ui.label(s.title));
    }
    if let Some(d) = s.description {
        parts.description(ui, d, |ui| ui.label(d));
    }
    if s.alert {
        parts.cancel(ui, "Cancel", |ui, _| look(ui, "Cancel"));
        let go = Button::new("Delete").disabled(s.confirm_disabled).show(ui, |ui, _| look(ui, "Delete"));
        if go.pressed.is_some() {
            s.pressed.push("Delete");
            parts.request_close();
        }
        return;
    }
    if s.long {
        ScrollArea::vertical("Terms").max_height(80.0).show(
            ui,
            |_, _| {},
            |ui| {
                for i in 0..30 {
                    ui.label(format!("Term {i}"));
                }
            },
        );
    }
    let search = Id::unique("Name");
    // A field that uses Escape itself: it empties first (a search field).
    if ui.ctx().memory(|m| m.has_focus(search)) && !s.name.is_empty() && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
        s.name.clear();
    }
    field(ui, "Name", &mut s.name);
    let sizes = [(0, "Small"), (1, "Large")].map(|(i, n)| Item::new(i, n));
    RadioGroup::new("Size", &sizes, &mut s.size).show(ui, |ui, item, _| look(ui, &item.label));
    let items = [(0, "Apple"), (1, "Banana")].map(|(i, n)| Item::new(i, n));
    Combobox::new("Fruit", &items, &mut s.fruit).show(ui, &mut Wireframe);
    let pressed = &mut s.pressed;
    MenuButton::new("More").show(
        ui,
        |ui, _| look(ui, "More"),
        |ui, m| {
            if m.item(ui, "Copy", false, |ui, _| look(ui, "Copy")).chosen.is_some() {
                pressed.push("Copy");
            }
        },
    );
    let details = Button::new("Details").show(ui, |ui, _| look(ui, "Details"));
    s.details ^= details.pressed.is_some();
    let mut open = s.details;
    Dialog::popover("details", &mut open).label("The details").trigger(&details.response).show(&ui.ctx().clone(), |ui, _| {
        ui.label("Only you see it");
        field(ui, "Note", &mut s.note);
    });
    s.details = open;
    let forward = button(ui, s, "Forward");
    Tooltip::new("Go on").disabled(!s.tip).show(ui.ctx(), &forward, |ui, _| {
        ui.label("Go on");
    });
    if s.pressed.last() == Some(&"Forward") {
        s.pressed.push("gone");
        s.next = true;
        parts.request_close();
    }
    parts.close(ui, "Close", |ui, _| look(ui, "Close"));

    let mut ask = s.ask;
    Dialog::alert("ask", &mut ask).show(&ui.ctx().clone(), |ui, q| {
        q.title(ui, "Discard changes?", |ui| ui.label("Discard changes?"));
        q.description(ui, "They are lost.", |ui| ui.label("They are lost."));
        q.cancel(ui, "Keep editing", |ui, _| look(ui, "Keep editing"));
        if Button::new("Discard").show(ui, |ui, _| look(ui, "Discard")).pressed.is_some() {
            q.request_close();
            parts.request_close();
        }
    });
    s.ask = ask;
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    let ctx = ui.ctx().clone();
    // One field is drawn before the dialog, the other after it.
    field(ui, "Search", &mut s.search);
    s.zoom = ui.input(|i| i.zoom_delta());
    ui.horizontal(|ui| {
        button(ui, s, "Before");
        let edit = Button::new("Edit").show(ui, |ui, _| look(ui, "Edit"));
        s.open |= edit.pressed.is_some();
        let hold = ui.add(egui::Label::new("Hold").sense(egui::Sense::click()));
        s.open |= hold.is_pointer_button_down_on() && ctx.input(|i| i.pointer.primary_pressed());
        let open = &mut s.open;
        MenuButton::new("File").show(
            ui,
            |ui, _| look(ui, "File"),
            |ui, m| {
                *open |= m.item(ui, "Properties", false, |ui, _| look(ui, "Properties")).chosen.is_some();
            },
        );
        button(ui, s, "After");
        let mut open = s.open;
        let (dirty, asked) = (s.dirty, std::cell::Cell::new(false));
        let mut d = if s.alert { Dialog::alert("profile", &mut open) } else { Dialog::new("profile", &mut open) };
        if !s.no_trigger {
            d = d.trigger(&edit.response);
        }
        if let Some(f) = s.after {
            d = d.final_focus(Id::unique(f));
        }
        d = d.animation(s.animation).prevent_dismiss(|_| {
            asked.set(asked.get() | dirty);
            dirty
        });
        if s.modeless {
            d = d.modal(false);
        }
        if s.name_first {
            d = d.initial_focus(Id::unique("Name"));
        }
        if s.not_shown {
            return;
        }
        let out = d.show(&ctx, |ui, parts| profile(ui, s, parts));
        s.dismissed.extend(out.dismissed);
        s.closed += usize::from(out.closed);
        s.ask |= asked.get();
        s.open = open;
    });
    field(ui, "Filter", &mut s.filter);
    let mut next = s.next;
    Dialog::new("next", &mut next).label("Next").modal(!s.modeless).show(&ctx, |ui, parts| {
        button(ui, s, "Second");
        parts.close(ui, "Done", |ui, _| look(ui, "Done"));
    });
    s.next = next;
}

fn user(f: impl FnOnce(&mut S)) -> U {
    let mut s = S { title: "Profile", ..S::default() };
    f(&mut s);
    let h = Harness::builder().with_size(vec2(600.0, 600.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn edit(u: &mut U) {
    u.tab_to("Edit");
    u.key(Key::Enter);
    u.settle();
    assert!(u.state().open);
}

fn name_of(u: &U, role: Role) -> (Option<String>, Option<String>) {
    let node = u.get_by_role(role).accesskit_node();
    (node.label(), node.description())
}

#[test]
fn radix_its_name_and_description_follow_what_it_shows() {
    let mut u = user(|s| s.description = Some("Yours alone."));
    edit(&mut u);
    assert_eq!(name_of(&u, Role::Dialog), (Some("Profile".into()), Some("Yours alone.".into())));
    (u.state_mut().title, u.state_mut().description) = ("Account", None);
    u.settle();
    assert_eq!(name_of(&u, Role::Dialog), (Some("Account".into()), None));
    u.state_mut().no_title = true;
    u.state_mut().description = Some("Shared.");
    u.settle();
    assert_eq!(name_of(&u, Role::Dialog), (Some("Edit".into()), Some("Shared.".into())), "its trigger names it");
}

#[test]
fn react_spectrum_a_dialog_that_opens_the_next_one_gives_the_focus_back_to_the_first_trigger() {
    let mut u = user(|_| {});
    edit(&mut u);
    u.click("Forward");
    u.settle();
    assert!(!u.state().open && u.state().next);
    assert_eq!(u.focused().as_deref(), Some("Second"));
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().next);
    assert_eq!(u.focused().as_deref(), Some("Edit"));
}

#[test]
fn base_ui_opened_from_a_menu_it_focuses_a_field_and_returns_to_the_menu_button() {
    for mouse in [false, true] {
        let mut u = user(|s| s.name_first = true);
        if mouse {
            u.click("File");
            u.settle();
            u.click("Properties");
        } else {
            u.tab_to("File");
            u.key(Key::Enter);
            u.settle();
            u.key(Key::Enter);
        }
        u.settle();
        assert!(u.state().open);
        assert_eq!(u.focused().as_deref(), Some("Name"), "mouse: {mouse}");
        u.type_text("Ada");
        assert_eq!(u.state().name, "Ada");
        u.click("Close");
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("File"), "mouse: {mouse}");
    }
}

#[test]
fn ariakit_it_asks_before_changes_are_lost() {
    for outside in [false, true] {
        let mut u = user(|s| (s.dirty, s.name_first) = (true, true));
        edit(&mut u);
        for _ in 0..2 {
            if outside {
                u.click_at(PAGE);
            } else {
                u.key(Key::Escape);
            }
            u.settle();
            assert!(u.state().open && u.state().ask, "outside: {outside}");
            assert_eq!(u.focused().as_deref(), Some("Keep editing"));
            u.key(Key::Escape);
            u.settle();
            assert!(u.state().open && !u.state().ask);
            assert_eq!(u.focused().as_deref(), Some("Name"), "outside: {outside}");
        }
        u.key(Key::Escape);
        u.settle();
        u.click("Discard");
        u.settle();
        assert!(!u.state().open && !u.state().ask);
        assert_eq!(u.focused().as_deref(), Some("Edit"));
    }
}

#[test]
fn base_ui_opened_by_the_press_the_release_does_not_close_it() {
    let mut u = user(|_| {});
    let p = u.rect("Hold").center();
    u.press_at(p, PointerButton::Primary);
    u.settle();
    assert!(u.state().open);
    u.release_at(p, PointerButton::Primary);
    u.settle();
    assert!(u.state().open);
    u.click_at(PAGE);
    assert!(!u.state().open);
}

#[test]
fn react_aria_tab_goes_round_with_one_stop_for_a_radio_group() {
    let mut u = user(|s| (s.name_first, s.size) = (true, Some(1)));
    edit(&mut u);
    let mut seen = vec![];
    for _ in 0..8 {
        seen.push(u.focused().unwrap_or_default());
        u.tab();
        u.settle();
    }
    assert_eq!(seen[..7], ["Name", "Large", "Fruit", "More", "Details", "Forward", "Close"]);
    assert_eq!(seen[7], "Name");
    u.shift_tab();
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Close"));
}

#[test]
fn base_ui_what_scrolls_in_it_does_not_let_the_focus_out() {
    let mut u = user(|s| s.long = true);
    edit(&mut u);
    for _ in 0..24 {
        u.tab();
        u.settle();
        let f = u.focused().unwrap_or_default();
        assert!(!["Before", "Edit", "File", "After"].contains(&f.as_str()), "{f:?}");
    }
}

#[test]
fn ariakit_escape_goes_to_a_field_that_uses_it_first() {
    let mut u = user(|s| s.name_first = true);
    edit(&mut u);
    u.type_text("Ada");
    u.key(Key::Escape);
    u.settle();
    assert!(u.state().open && u.state().name.is_empty());
    assert_eq!(u.focused().as_deref(), Some("Name"));
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().open);
    assert_eq!(u.state().dismissed.len(), 1, "it says so once");
}

#[test]
fn radix_tab_belongs_to_the_input_method_while_it_composes() {
    let mut u = user(|s| s.name_first = true);
    edit(&mut u);
    u.harness().event(Event::Ime(egui::ImeEvent::Preedit { text: "ka".into(), active_range_chars: None }));
    u.settle();
    u.tab();
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Name"));
    u.harness().event(Event::Ime(egui::ImeEvent::Commit("ka".into())));
    u.settle();
    u.tab();
    u.settle();
    assert_ne!(u.focused().as_deref(), Some("Name"));
}

#[test]
fn a_composition_that_never_ended_does_not_hold_the_keys() {
    let mut u = user(|s| s.name_first = true);
    edit(&mut u);
    u.harness().event(Event::Ime(egui::ImeEvent::Preedit { text: "ka".into(), active_range_chars: None }));
    u.settle();
    u.at("Close", egui::accesskit::Action::Focus);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Close"));
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().open);
}

#[test]
fn ariakit_a_menu_in_it_closes_first() {
    let mut u = user(|_| {});
    edit(&mut u);
    let menu = |u: &mut U| {
        u.click("More");
        u.settle();
        assert!(u.exists("Copy"));
    };
    menu(&mut u);
    u.key(Key::Escape);
    u.settle();
    assert!(!u.exists("Copy") && u.state().open);
    assert_eq!(u.focused().as_deref(), Some("More"));
    menu(&mut u);
    let p = u.get_by_role(Role::Dialog).rect().left_top() + vec2(3.0, 3.0);
    u.click_at(p);
    u.settle();
    assert!(!u.exists("Copy") && u.state().open, "a press on the dialog closes the menu only");
    menu(&mut u);
    u.click("Copy");
    u.settle();
    assert!(u.state().open && u.state().pressed == ["Copy"]);
    menu(&mut u);
    u.click_at(PAGE);
    u.settle();
    assert!(!u.exists("Copy"));
}

#[test]
fn react_spectrum_a_field_in_a_popover_in_it_can_be_clicked_and_typed_in() {
    let mut u = user(|_| {});
    edit(&mut u);
    u.click("Details");
    u.settle();
    u.click("Note");
    u.settle();
    u.type_text("hi");
    assert_eq!((u.state().note.as_str(), u.focused().as_deref()), ("hi", Some("Note")));
    let text = u.rect("Only you see it").center();
    u.click_at(text);
    u.settle();
    assert!(u.state().details, "a press on its text keeps it");
    assert_eq!(u.focused().as_deref(), Some("Note"));
    u.key(Key::Escape);
    u.settle();
    assert!(u.state().open && !u.state().details);
    assert_eq!(u.focused().as_deref(), Some("Details"));
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Edit"));
}

#[test]
fn ariakit_a_combobox_in_it_closes_before_its_tooltip_and_the_dialog() {
    let mut u = user(|s| s.tip = true);
    edit(&mut u);
    u.click("Fruit");
    u.type_text("a");
    u.settle();
    assert!(u.exists("Apple"));
    u.key(Key::Escape);
    u.settle();
    assert!(!u.exists("Apple") && u.state().open);
    u.tab_to("Forward");
    assert!(u.query_by_role(Role::Tooltip).is_some());
    u.key(Key::Escape);
    u.settle();
    assert!(u.query_by_role(Role::Tooltip).is_none() && u.state().open);
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().open);
}

#[test]
fn base_ui_a_dialog_that_is_not_modal_leaves_the_page_usable() {
    let mut u = user(|s| s.modeless = true);
    edit(&mut u);
    assert!(!u.get_by_role(Role::Dialog).accesskit_node().data().is_modal());
    // Escape closes it also while the focus is on its trigger.
    u.at("Edit", egui::accesskit::Action::Focus);
    u.settle();
    assert!(u.state().open);
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().open);
    edit(&mut u);
    let p = u.rect("Before").center();
    u.click_at(p);
    u.settle();
    assert!(!u.state().open);
    assert_eq!(u.state().pressed, ["Before"], "the same press works on the page");
}

#[test]
fn ariakit_while_it_fades_out_the_page_takes_clicks() {
    let mut u = user(|s| s.animation = 0.5);
    edit(&mut u);
    u.frames(40);
    u.key(Key::Escape);
    assert!(!u.state().open && u.exists("Before"));
    u.click("Before");
    assert_eq!(u.state().pressed, ["Before"]);
}

#[test]
fn react_spectrum_an_alert_dialog_with_its_action_disabled() {
    let mut u = user(|s| (s.alert, s.confirm_disabled, s.description) = (true, true, Some("It can't be undone.")));
    edit(&mut u);
    assert_eq!(u.focused().as_deref(), Some("Cancel"));
    for _ in 0..2 {
        u.tab();
        u.settle();
        assert_eq!(u.focused().as_deref(), Some("Cancel"), "the only stop");
    }
    u.click("Delete");
    assert!(u.state().open && u.state().pressed.is_empty());
    u.state_mut().confirm_disabled = false;
    u.settle();
    u.tab();
    u.key(Key::Enter);
    u.settle();
    assert!(!u.state().open && u.state().pressed == ["Delete"]);
    assert_eq!((u.state().dismissed.len(), u.state().closed), (0, 1));
}

#[test]
fn base_ui_closing_and_reopening_it_ten_times_works_the_same() {
    let mut u = user(|_| {});
    for i in 0..10 {
        edit(&mut u);
        match i % 3 {
            0 => u.key(Key::Escape),
            1 => u.click_at(PAGE),
            _ => u.click("Close"),
        }
        u.settle();
        assert!(!u.state().open, "round {i}");
        assert_eq!(u.focused().as_deref(), Some("Edit"), "round {i}");
    }
    assert_eq!((u.state().dismissed.len(), u.state().closed), (7, 3));
}

#[test]
fn radix_ctrl_and_the_wheel_still_zoom() {
    let mut u = user(|_| {});
    edit(&mut u);
    u.harness().event(Event::PointerMoved(PAGE));
    u.harness().event(Event::Zoom(1.5));
    u.frames(1);
    assert!(u.state().zoom > 1.0);
}

#[test]
fn base_ui_two_that_are_side_by_side_close_one_per_escape() {
    for modeless in [false, true] {
        for next_first in [false, true] {
            let mut u = user(|s| s.modeless = modeless);
            u.tab_to("Edit");
            for next in [next_first, !next_first] {
                *(if next { &mut u.state_mut().next } else { &mut u.state_mut().open }) = true;
                u.settle();
            }
            let case = format!("modeless: {modeless}, next first: {next_first}");
            assert!(u.state().open && u.state().next, "{case}");
            u.key(Key::Escape);
            u.settle();
            assert_eq!((u.state().open, u.state().next), (!next_first, next_first), "{case}: the newest closes");
            u.key(Key::Escape);
            u.settle();
            assert!(!u.state().open && !u.state().next, "{case}");
            assert_eq!(u.focused().as_deref(), Some("Edit"), "{case}");
        }
    }
}

#[test]
fn react_aria_the_focus_goes_to_the_chosen_place_unless_the_user_went_elsewhere() {
    let mut u = user(|s| (s.modeless, s.after) = (true, Some("Search")));
    edit(&mut u);
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Search"));
    for (after, elsewhere) in [("Search", "Filter"), ("Filter", "Search")] {
        u.state_mut().after = Some(after);
        edit(&mut u);
        u.click(elsewhere);
        u.settle();
        assert!(!u.state().open);
        assert_eq!(u.focused().as_deref(), Some(elsewhere), "not {after}");
    }
    // Its code stops running in the frame in which the focus goes elsewhere.
    u.state_mut().after = Some("Search");
    edit(&mut u);
    u.state_mut().not_shown = true;
    u.harness().ctx.memory_mut(|m| m.request_focus(Id::unique("Filter")));
    u.frames(4);
    assert_eq!(u.focused().as_deref(), Some("Filter"));
}

#[test]
fn react_aria_the_chosen_place_is_used_when_nothing_had_the_focus() {
    let mut u = user(|s| (s.no_trigger, s.after) = (true, Some("Search")));
    u.state_mut().open = true;
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Name"));
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Search"));
}

#[test]
fn ariakit_keys_and_clicks_right_behind_the_key_that_opens_it_miss_the_page() {
    let key = |key, pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
    let mut u = user(|_| {});
    u.tab_to("Edit");
    let p = u.rect("After").center();
    for e in [key(Key::Enter, true), key(Key::Enter, false), key(Key::Tab, true), key(Key::Tab, false)] {
        u.harness().event(e);
    }
    u.settle();
    assert!(u.state().open);
    assert!(["Name", "Small"].contains(&u.focused().unwrap_or_default().as_str()), "{:?}", u.focused());
    u.key(Key::Escape);
    u.settle();
    u.harness().event(key(Key::Enter, true));
    u.harness().event(key(Key::Enter, false));
    u.harness().event(Event::PointerMoved(p));
    for pressed in [true, false] {
        u.harness().event(Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE });
    }
    u.settle();
    assert_eq!(u.state().pressed, Vec::<&str>::new());
}

#[test]
fn it_stays_where_it_is_when_it_turns_modal_or_back() {
    let mut u = user(|s| s.modeless = true);
    edit(&mut u);
    let place = |u: &U| u.get_by_role(Role::Dialog).rect();
    let at = place(&u);
    assert!((at.center() - pos2(300.0, 300.0)).length() < 2.0, "in the middle: {at:?}");
    u.state_mut().modeless = false;
    u.settle();
    assert_eq!(place(&u), at);
}

/// It has settled: nothing keeps asking for frames.
fn idle<T>(u: &mut User<'static, T>) -> bool {
    u.frames(10);
    u.output().viewport_output.get(&egui::ViewportId::ROOT).is_some_and(|v| !v.repaint_delay.is_zero())
}

/// O35, but without a key or a move of the pointer after it: the size of the dialog stays the same, so
/// nothing else asks for the frame that brings the focus back.
#[test]
fn radix_the_focus_of_a_control_that_goes_is_back_without_input() {
    #[derive(Default)]
    struct P {
        gone: Vec<&'static str>,
        off: bool,
    }
    let show = |ui: &mut egui::Ui, p: &mut P| {
        Dialog::new("d", &mut true).label("D").show(ui.ctx(), |ui, _| {
            ui.set_min_size(vec2(200.0, 100.0));
            for name in ["One", "Two", "Three"] {
                if !p.gone.contains(&name) {
                    Button::new(name).disabled(p.off && name == "Two").show(ui, |ui, _| look(ui, name));
                }
            }
        });
    };
    type Change = fn(&mut P);
    let changes: [(&str, Change, &str); 3] =
        [("gone", |p| p.gone = vec!["Two"], "One"), ("disabled", |p| p.off = true, "One"), ("all gone", |p| p.gone = vec!["One", "Two", "Three"], "D")];
    for (case, change, want) in changes {
        let h = Harness::builder().with_size(vec2(400.0, 300.0)).build_ui_state(show, P::default());
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        u.tab_to("Two");
        assert!(idle(&mut u), "{case}");
        change(u.state_mut());
        // Only the frames that are asked for.
        u.settle();
        assert_eq!(u.focused().as_deref(), Some(want), "{case}");
        assert!(idle(&mut u), "{case}: asks for frames for ever");
        assert_eq!(u.focused().as_deref(), Some(want), "{case}");
    }
}

/// An app that keeps asking for the focus of something that isn't there doesn't keep the page busy.
#[test]
fn a_focus_that_goes_nowhere_asks_for_no_frames() {
    let show = |ui: &mut egui::Ui, lost: &mut bool| {
        Dialog::new("d", &mut true).label("D").show(ui.ctx(), |ui, _| drop(Button::new("One").show(ui, |ui, _| look(ui, "One"))));
        if *lost {
            ui.ctx().memory_mut(|m| m.request_focus(Id::unique("nobody")));
        }
    };
    let h = Harness::builder().with_size(vec2(400.0, 300.0)).build_ui_state(show, false);
    bisque_ui::install(&h.ctx);
    let mut u = User::new_unchecked(h);
    *u.state_mut() = true;
    assert!(idle(&mut u));
}
