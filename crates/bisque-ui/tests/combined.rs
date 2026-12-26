//! Components used together, where each is right by itself: what one opens, closes, removes or moves while another is open,
//! held or has the focus (docs/changes/0104). First small cases, then a whole app under random input: keys, pointer, wheel,
//! touch, an input method, a screen reader's requests, a window that changes, and an app that removes, disables and moves
//! what is in use. After every frame the tree is valid and nothing under a modal dialog reacts; at rest the focus is on
//! something that can be used, what is open has an owner, and nothing paints; and when all is closed and put back, the page
//! is as a new one.
//!
//! The run in the gate takes seconds. For more, by hand: the workflow `storms.yml`, or
//! `STORM_SEEDS=5000 STORM_STEPS=80 cargo t -p bisque-ui --test combined storm -- --nocapture`. A fault is printed with the
//! shortest steps that show it, as code for a case here.

mod storm_app;

use egui::accesskit::Action;
use egui::{Key, Modifiers};
use storm_app::runner::Step::*;
use storm_app::runner::*;
use storm_app::{PAGE, PARTS, SETTINGS};

fn run(page: &[&str], dialog: &[&str]) -> Run {
    Run::new(&Setup::new(page, dialog)).unwrap_or_else(|f| panic!("{}: {}", f.rule, f.what))
}

fn go(r: &mut Run, steps: &[Step]) {
    for s in steps {
        r.step(s, false).unwrap_or_else(|f| panic!("{s:?}: {}: {}", f.rule, f.what));
    }
}

fn key(k: Key) -> Step {
    Press(k, Modifiers::NONE)
}

fn focused(r: &Run) -> String {
    r.focused().unwrap_or_else(|| "nothing".to_owned())
}

fn there(r: &Run, role: &'static str, name: &'static str) -> bool {
    r.find(&at(role, name, 0)).is_some()
}

fn part(name: &str) -> usize {
    PARTS.iter().position(|p| *p == name).expect("a part")
}

#[test]
fn a_toast_that_closes_the_dialog_gives_the_focus_to_what_opened_it() {
    let mut r = run(&["ask", "more"], &["checkbox"]);
    // F6 goes from the dialog to the toast, whose button closes both.
    go(&mut r, &[Tell, Ask(at("Button", "Ask", 0), Action::Focus), key(Key::Enter), key(Key::F6), key(Key::Tab), key(Key::Tab)]);
    assert_eq!(focused(&r), "Button \"Close everything\"");
    go(&mut r, &[key(Key::Enter)]);
    assert!(!there(&r, "AlertDialog", "Start again?"));
    assert_eq!(focused(&r), "Button \"Ask\"");
}

#[test]
fn a_toast_left_after_its_dialog_closed_gives_the_focus_to_what_opened_that() {
    let mut r = run(&["ask", "more"], &["checkbox"]);
    go(&mut r, &[Tell, Ask(at("Button", "Ask", 0), Action::Focus), key(Key::Enter), key(Key::F6), Alert(PAGE, false), Wait(5)]);
    go(&mut r, &[key(Key::Escape)]);
    assert_eq!(focused(&r), "Button \"Ask\"");
}

#[test]
fn a_slider_that_is_held_stops_when_a_dialog_opens_over_it() {
    let mut r = run(&["slider"], &["checkbox"]);
    go(&mut r, &[Down(at("Slider", "Volume", 0)), Move(60, 50), Settings(true)]);
    let was = r.h.state().forms[PAGE].volume;
    go(&mut r, &[Move(20, 50), Move(140, 60)]);
    assert_eq!(r.h.state().forms[PAGE].volume, was);
    go(&mut r, &[Release, Settings(false), Move(20, 50)]);
    assert_eq!((r.h.state().forms[PAGE].volume, r.h.state().held), (was, 0));
}

#[test]
fn a_press_held_in_eguis_text_field_ends_when_a_dialog_opens() {
    let mut r = run(&["ask"], &["checkbox"]);
    go(&mut r, &[Palette(true), Down(at("SearchInput", "Command", 0)), Settings(true)]);
    assert_eq!(focused(&r), "CheckBox \"Agree\"");
    go(&mut r, &[Move(300, 200), Release]);
    assert_eq!(focused(&r), "CheckBox \"Agree\"");
}

#[test]
fn a_dialog_opened_by_key_from_a_popover_gives_the_focus_back_into_it() {
    let mut r = run(&["popover"], &[]);
    go(&mut r, &[Ask(at("Button", "Share", 0), Action::Focus), key(Key::Enter), Ask(at("Button", "Commands", 0), Action::Focus), key(Key::Enter)]);
    assert_eq!(focused(&r), "SearchInput \"Command\"");
    go(&mut r, &[key(Key::Escape)]);
    assert!(there(&r, "Dialog", "Share it") && !there(&r, "Dialog", "Commands"));
    assert_eq!(focused(&r), "Button \"Commands\"");
    // Then an alert from the same popover, and out of everything one by one.
    go(&mut r, &[Ask(at("Button", "Ask first", 0), Action::Focus), key(Key::Enter), key(Key::Escape)]);
    go(&mut r, &[key(Key::Escape)]);
    assert_eq!(focused(&r), "Button \"Share\"");
}

#[test]
fn a_node_deleted_from_its_menu_leaves_the_focus_in_the_tree() {
    let mut r = run(&["tree"], &[]);
    let menu = Press(Key::F10, Modifiers::SHIFT);
    go(&mut r, &[key(Key::Tab), key(Key::Tab)]);
    let tree = focused(&r);
    go(&mut r, &[key(Key::ArrowDown), menu, key(Key::Enter)]);
    assert_eq!(r.h.state().forms[PAGE].files.len(), 3);
    assert_eq!(focused(&r), tree);
}

#[test]
fn a_menu_a_screen_reader_opened_gives_the_focus_to_the_tree() {
    let menu = Ask(at("Tree", "Files", 0), Action::ShowContextMenu);
    let mut r = run(&["tree"], &[]);
    go(&mut r, &[menu.clone(), key(Key::Escape)]);
    assert_eq!(focused(&r), "Tree \"Files\"");
    // Also when a right click on another item closes it, or moves it there.
    let mut r = run(&["tree"], &[]);
    go(&mut r, &[menu, RightClick(at("TreeItem", "Work", 0)), key(Key::Escape)]);
    assert!(!there(&r, "Menu", "Context"));
    assert_eq!(focused(&r), "Tree \"Files\"");
}

/// Also with the mouse, when something else had the focus: it goes on from the tree, also after what the menu opened.
#[test]
fn a_right_click_brings_the_focus_to_the_tree() {
    for last in [key(Key::Escape), Click(at("MenuItem", "Rename", 0))] {
        let mut r = run(&["list", "tree"], &[]);
        go(&mut r, &[Tap(at("ListBoxOption", "Banana", 0)), RightClick(at("TreeItem", "File 1", 0)), last, key(Key::Escape)]);
        assert!(!r.h.state().palette && !there(&r, "Menu", "Context"));
        assert_eq!(focused(&r), "Tree \"Files\"");
    }
}

/// egui's text field takes the focus again with every move of a pointer that holds it.
#[test]
fn a_field_disabled_while_it_is_held_leaves_the_focus() {
    for (what, role, name) in [("number", "SpinButton", "Count"), ("find", "SearchInput", "Find"), ("combobox", "EditableComboBox", "Fruit")] {
        let mut r = run(&[what], &[]);
        // (At rest nothing that is disabled has the focus.)
        go(&mut r, &[Down(at(role, name, 0)), Push(30), Off(part(what)), Push(60), Push(0)]);
        assert_eq!(focused(&r), "nothing", "{what}");
        go(&mut r, &[Release, Off(part(what)), Click(at(role, name, 0))]);
        assert_eq!(focused(&r), format!("{role} {name:?}"));
    }
}

/// Tab that goes round in a dialog, or back to a button, is taken by the library: it is the keyboard all the same.
/// (Every step looks whether the focus is in view.)
#[test]
fn tab_that_goes_round_brings_the_focus_into_view() {
    let back = Press(Key::Tab, Modifiers::SHIFT);
    let mut r = run(&["toolbar"], &["chips", "toolbar", "tabs", "radio"]);
    go(&mut r, &[Scale(1.5), Settings(true), Off(4), Click(at("Button", "Style", 1)), back.clone()]);
    assert_eq!(focused(&r), "Button \"Done\"");
    assert!(bisque_ui::modality::focus_visible(&r.h.ctx), "with a ring");
    let mut r = run(&["grid", "toolbar", "combobox", "tabs"], &[]);
    let steps = [Ask(at("GridCell", "Tools", 7), Action::Focus), Hold(Key::ArrowDown), Tap(at("Button", "Drop 3", 0)), Reverse];
    go(&mut r, &steps);
    go(&mut r, &[Click(at("Button", "Drop 2", 0)), Move(416, 410), Click(at("ComboBox", "Kind of 1", 0)), Twice, back]);
}

/// Its popup was one height above the button and another below it, by turns. (At rest nothing is drawn twice.)
#[test]
fn a_search_with_hardly_any_room_stays_where_it_is() {
    let mut r = run(&[], &["search", "note"]);
    let steps = [Size(320, 260), Click(at("MenuItem", "File", 0)), Click(at("MenuItem", "Settings", 0)), key(Key::Space), Scale(2.0)];
    go(&mut r, &steps);
    assert_eq!(focused(&r), "SearchInput \"Search\"");
    // With a search that finds nothing it is lower, and had room above. With its old height it did not.
    let mut r = run(&["list", "search", "ask", "checkbox", "slider", "note"], &[]);
    let steps = [Push(30), Scale(2.0), Ask(at("Slider", "Volume", 0), Action::Focus), Click(at("ComboBox", "Toppings", 0)), Text("xyz")];
    go(&mut r, &steps);
    let mut r = run(&["search"], &[]);
    go(&mut r, &[Part(7), Part(11), Push(200), Click(at("ComboBox", "Toppings", 0)), Text("1"), Scale(2.0)]);
}

/// From a popover, or from a list opened in it, Tab goes into the toasts. Back from there they are closed, and the focus
/// goes to what opened them.
#[test]
fn back_from_the_toasts_when_what_had_the_focus_is_closed() {
    let mut r = run(&["tags"], &[]);
    go(&mut r, &[Tell, Click(at("GridCell", "Tag 1", 0)), Hold(Key::Tab)]);
    assert_eq!(focused(&r), "Button \"Close everything\"");
    go(&mut r, &[key(Key::Enter)]);
    assert_eq!(focused(&r), "Grid \"Tags\"");
    let mut r = run(&["tags"], &[]);
    go(&mut r, &[Tell, Down(at("Grid", "Tags", 0)), Hold(Key::Enter), Down(at("ComboBox", "Kind", 0)), key(Key::Tab)]);
    assert_eq!(focused(&r), "Region \"Notifications\"");
    go(&mut r, &[key(Key::F6)]);
    assert_eq!(focused(&r), "ComboBox \"Kind\"");
}

#[test]
fn a_command_from_a_menu_that_goes_opens_the_next_dialog() {
    let mut r = run(&["menu", "ask"], &["select"]);
    // The menu item opens Settings, its menu goes, and Settings opens a list.
    go(&mut r, &[Ask(at("Button", "Actions", 0), Action::Focus), key(Key::Enter), key(Key::ArrowDown), key(Key::Enter)]);
    assert!(there(&r, "Dialog", "Settings"));
    go(&mut r, &[Part(part("menu"))]);
    assert_eq!(focused(&r), "ComboBox \"Size\"");
    go(&mut r, &[key(Key::Enter), key(Key::ArrowDown), key(Key::Enter), key(Key::Escape)]);
    assert_eq!(r.h.state().forms[SETTINGS].size, Some(1));
    // Nothing is left that it could give the focus to: the next Tab starts from the top.
    assert_eq!((r.h.state().settings, focused(&r).as_str()), (false, "nothing"));
    go(&mut r, &[key(Key::Tab)]);
    assert_eq!(focused(&r), "MenuItem \"File\"");
}

#[test]
fn what_is_open_stays_open_when_the_window_the_scale_or_the_direction_changes() {
    for (name, role, dialog) in [("Size", "ComboBox", true), ("Actions", "Button", true), ("Size", "ComboBox", false), ("Actions", "Button", false)] {
        for change in [Size(420, 420), Scale(2.0), Rtl, Push(30)] {
            let mut r = run(&["select", "menu"], &["select", "menu"]);
            if dialog {
                go(&mut r, &[Settings(true)]);
            }
            let nth = usize::from(dialog);
            go(&mut r, &[Ask(at(role, name, nth), Action::Focus), Ask(at(role, name, nth), Action::Expand)]);
            let was = focused(&r);
            go(&mut r, std::slice::from_ref(&change));
            let open = r.find(&at(role, name, nth)).and_then(|s| s.expanded);
            assert_eq!((open, focused(&r)), (Some(true), was), "{name} in a dialog: {dialog}, {change:?}");
            go(&mut r, &[key(Key::Escape)]);
            assert_eq!(focused(&r), format!("{role} {name:?}"), "{name} in a dialog: {dialog}, {change:?}");
        }
    }
}

#[test]
fn each_dialog_over_another_takes_one_escape_and_gives_the_focus_back() {
    let mut r = run(&["menu"], &["ask", "popover", "combobox"]);
    go(&mut r, &[Ask(at("Button", "Actions", 0), Action::Focus), key(Key::Enter), key(Key::ArrowDown), key(Key::Enter)]);
    go(&mut r, &[Ask(at("Button", "Share", 0), Action::Focus), key(Key::Enter), Ask(at("Button", "Ask first", 0), Action::Focus), key(Key::Enter)]);
    assert!(there(&r, "AlertDialog", "Start again?"));
    let mut seen = Vec::new();
    for _ in 0..3 {
        go(&mut r, &[key(Key::Escape)]);
        seen.push(focused(&r));
    }
    assert_eq!(seen, ["Button \"Ask first\"", "Button \"Share\"", "Button \"Actions\""]);
}

#[test]
fn of_two_dialogs_the_app_opens_the_last_one_has_the_focus() {
    for (steps, has) in [([Palette(true), Settings(true)], "Button \"Done\""), ([Settings(true), Palette(true)], "SearchInput \"Command\"")] {
        let mut r = run(&["ask"], &[]);
        // At rest: they don't take it from each other forever.
        go(&mut r, &[Ask(at("Button", "Ask", 0), Action::Focus)]);
        go(&mut r, &steps);
        assert_eq!(focused(&r), has);
        go(&mut r, &[key(Key::Escape), key(Key::Escape)]);
        assert!(!r.h.state().settings && !r.h.state().palette);
        assert_eq!(focused(&r), "Button \"Ask\"");
    }
}

#[test]
fn a_dialog_that_closed_lets_the_app_rest() {
    let mut r = run(&["number"], &[]);
    // The press outside closes it. It isn't one on the field below, so the focus ends nowhere.
    go(&mut r, &[Palette(true), Click(at("SpinButton", "Count", 0))]);
    assert_eq!((r.h.state().palette, focused(&r).as_str()), (false, "nothing"));
    // One that the app closes after a frame, when the focus still was on the page. Then a click on nothing takes that.
    let mut r = run(&["number"], &[]);
    go(&mut r, &[Click(at("SpinButton", "Count", 0))]);
    let fine = |c: Result<(), Fault>| c.unwrap_or_else(|f| panic!("{}: {}", f.rule, f.what));
    fine(r.step(&Palette(true), true));
    go(&mut r, &[Palette(false), Move(400, 400)]);
    assert_eq!(focused(&r), "SpinButton \"Count\"");
    for pressed in [true, false] {
        let button = egui::PointerButton::Primary;
        fine(r.frame(vec![egui::Event::PointerButton { pos: egui::pos2(400.0, 400.0), button, pressed, modifiers: Modifiers::NONE }]));
    }
    fine(r.settle());
    assert_eq!(focused(&r), "nothing");
}

#[test]
fn an_open_list_closes_when_its_field_is_disabled_left_or_under_a_dialog() {
    let list = |r: &Run| there(r, "ListBox", "Fruit");
    for how in [Off(part("combobox")), Ask(at("Button", "Ask", 0), Action::Focus), Settings(true)] {
        let mut r = run(&["ask", "combobox"], &[]);
        go(&mut r, &[Click(at("Button", "Show suggestions", 0)), Over(at("ListBoxOption", "Date", 0))]);
        assert!(list(&r));
        // The pointer still is over the list.
        go(&mut r, std::slice::from_ref(&how));
        assert!(!list(&r), "{how:?}");
    }
}

#[test]
fn the_right_button_on_an_option_leaves_the_focus_in_the_field() {
    let mut r = run(&["combobox"], &[]);
    go(&mut r, &[Click(at("Button", "Show suggestions", 0)), RightClick(at("ListBoxOption", "Date", 0))]);
    assert_eq!(focused(&r), "EditableComboBox \"Fruit\"");
    go(&mut r, &[key(Key::Escape)]);
    assert!(!there(&r, "ListBox", "Fruit"));
}

#[test]
fn a_list_a_screen_reader_opens_has_the_keys() {
    let mut r = run(&["number", "combobox"], &[]);
    go(&mut r, &[Click(at("SpinButton", "Count", 0)), Ask(at("EditableComboBox", "Fruit", 0), Action::Expand)]);
    assert_eq!(focused(&r), "EditableComboBox \"Fruit\"");
    go(&mut r, &[key(Key::Escape)]);
    assert!(!there(&r, "ListBox", "Fruit"));
}

#[test]
fn of_two_tooltips_under_the_pointer_one_stays() {
    // The tooltip of a button lies over the next one's.
    for (from, to) in [("Drop 0", "Drop 1"), ("Drop 1", "Drop 0")] {
        let mut r = run(&["grid"], &[]);
        go(&mut r, &[Over(at("Button", from, 0)), Wait(60), Over(at("Button", to, 0))]);
        assert!(there(&r, "Tooltip", "For good"), "{to}");
        assert!(r.find(&at("Tooltip", "For good", 1)).is_none(), "{to}");
    }
}

#[test]
fn a_number_fields_buttons_are_where_they_moved_to() {
    let mut r = run(&["ask", "number"], &[]);
    let top = |r: &Run, role, name| r.find(&at(role, name, 0)).expect(name).rect.top();
    let apart = |r: &Run| top(r, "Button", "Increase Count") - top(r, "SpinButton", "Count");
    let was = apart(&r);
    go(&mut r, &[Part(part("ask"))]);
    assert_eq!(apart(&r), was);
}

#[test]
fn a_toast_reached_with_tab_gives_the_focus_back() {
    let mut r = run(&["ask"], &[]);
    go(&mut r, &[Tell, Ask(at("Button", "Ask", 0), Action::Focus), key(Key::Tab)]);
    assert_eq!(focused(&r), "Region \"Notifications\"");
    go(&mut r, &[key(Key::Escape)]);
    assert_eq!(focused(&r), "Button \"Ask\"");
}

#[test]
fn a_list_under_a_dialog_leaves_the_keys_to_it() {
    let mut r = run(&["select"], &["checkbox"]);
    go(&mut r, &[Click(at("ComboBox", "Size", 0)), Settings(true), key(Key::Tab), key(Key::Tab)]);
    assert_eq!((r.h.state().forms[PAGE].size, focused(&r).as_str()), (None, "CheckBox \"Agree\""));
    // Nor does it stay open there, to be back later.
    go(&mut r, &[Settings(false)]);
    assert!(!there(&r, "ListBox", "Size"));
}

#[test]
fn a_dialog_is_above_the_popover_whose_press_opened_it() {
    use bisque_ui::{Button, Dialog};
    let scene = |ui: &mut egui::Ui, s: &mut (bool, bool)| {
        let ctx = ui.ctx().clone();
        let more = Button::new("More").show(ui, |ui, _| ui.label("More"));
        s.0 |= more.pressed.is_some();
        Dialog::popover("more", &mut s.0).label("More things").trigger(&more.response).show(&ctx, |ui, _| {
            s.1 |= Button::new("Delete").show(ui, |ui, _| ui.label("Delete")).pressed.is_some();
        });
        Dialog::new("sure", &mut s.1).label("Sure?").show(&ctx, |ui, d| d.close(ui, "No", |ui, _| ui.label("No")));
    };
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(300.0, 200.0)).build_ui_state(scene, (false, true));
    bisque_ui::install(&h.ctx);
    h.run();
    // Both were open before: first the dialog, then the popover.
    *h.state_mut() = (false, false);
    h.run();
    h.state_mut().0 = true;
    h.run();
    let pos = egui_kittest::kittest::Queryable::get_by_label(&h, "Delete").rect().center();
    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    // A click within one slow frame.
    h.input_mut().events.extend([egui::Event::PointerMoved(pos), button(true), button(false)]);
    h.run();
    assert_eq!(*h.state(), (true, true));
    let order: Vec<_> = h.ctx.memory(|m| m.layer_ids().filter(|l| m.areas().is_visible(l) && l.order == egui::Order::Foreground).collect());
    assert_eq!(order.last().copied(), h.ctx.memory(|m| m.top_modal_layer()));
}

#[test]
fn eguis_own_widgets_are_inert_under_a_modal_dialog_too() {
    let mut r = run(&["ask", "plain"], &[]);
    let was = format!("{:?}", r.h.state().forms[PAGE]);
    let below = [at("Button", "Plain", 0), at("CheckBox", "Plainly", 0), at("SpinButton", "Amount", 0), at("TextInput", "Words", 0)];
    go(&mut r, &[Ask(at("Button", "Ask", 0), Action::Focus), key(Key::Enter)]);
    for at in &below {
        assert!(r.find(at).is_some(), "{at:?}");
        go(&mut r, &[Click(at.clone()), Down(at.clone()), Move(300, 300), Release, Ask(at.clone(), Action::Click), Ask(at.clone(), Action::Focus)]);
        assert_eq!((format!("{:?}", r.h.state().forms[PAGE]), focused(&r).as_str()), (was.clone(), "Button \"Cancel\""), "{at:?}");
    }
    // The press that closes one is not one on the page either.
    for at in &below {
        go(&mut r, &[Alert(PAGE, false), Ask(storm_app::runner::at("Button", "Ask", 0), Action::Focus), Palette(true), Click(at.clone())]);
        assert!(!r.h.state().palette);
        assert_eq!((format!("{:?}", r.h.state().forms[PAGE]), focused(&r).as_str()), (was.clone(), "Button \"Ask\""), "{at:?}");
    }
    go(&mut r, &[Click(at("Button", "Plain", 0))]);
    assert_eq!(r.h.state().forms[PAGE].ran, 1);
}

/// The button of a menu is the first control of the page: Shift+Tab goes round to the last one, not to the menu that closes.
#[test]
fn shift_tab_out_of_the_first_menu_goes_round() {
    for (page, last) in [(&[][..], "MenuItem \"File\""), (&["checkbox", "ask"][..], "Button \"Ask\"")] {
        let mut r = run(page, &[]);
        go(&mut r, &[key(Key::Tab), key(Key::Space)]);
        assert_eq!(focused(&r), "MenuItem \"Settings\"");
        go(&mut r, &[Press(Key::Tab, Modifiers::SHIFT)]);
        assert_eq!(focused(&r), last);
        assert!(!there(&r, "MenuItem", "Settings"));
    }
}

/// Tab out of an open list goes by its button: the page shows where the focus ends up, not the button.
/// (Every step looks whether the focus is in view.)
#[test]
fn tab_out_of_a_list_brings_the_next_control_into_view() {
    let mut r = run(&["find", "tree", "toolbar", "password"], &[]);
    go(&mut r, &[Scale(2.0), Ask(at("ComboBox", "Font", 0), Action::Expand)]);
    assert_eq!(focused(&r), "ListBox \"Font\"");
    go(&mut r, &[key(Key::Tab)]);
    assert_eq!(focused(&r), "PasswordInput \"Password\"");
}

/// A control in a grid gets the focus back: its cell is shown, and the page doesn't go for the control as well.
/// (Every step looks whether the focus is in view.)
#[test]
fn a_control_in_a_cell_is_scrolled_to_once() {
    let mut r = run(&["list", "tags", "plain", "grid", "select"], &["more", "files"]);
    go(&mut r, &[Quick(at("ComboBox", "Kind of 1", 0)), Twice, Scale(2.0), Settings(true), Hold(Key::Tab)]);
    assert_eq!(focused(&r), "Button \"Done\"");
    go(&mut r, &[key(Key::Enter)]);
    assert_eq!(focused(&r), "ComboBox \"Kind of 1\"");
}

/// A dialog opens while the focus is in the toasts, twice: they still know where it was before.
#[test]
fn a_dialog_over_the_toasts_does_not_make_them_forget() {
    for close in [key(Key::Escape), Click(at("RadioButton", "Slow", 0))] {
        let mut r = run(&["radio"], &[]);
        go(&mut r, &[Tell, Click(at("RadioButton", "Slow", 0)), key(Key::F6), key(Key::Tab), key(Key::Tab), key(Key::Tab)]);
        assert_eq!(focused(&r), "Button \"Close\"");
        for _ in 0..2 {
            go(&mut r, &[Settings(true)]);
            assert_eq!(focused(&r), "Button \"Done\"");
            go(&mut r, std::slice::from_ref(&close));
            assert_eq!(focused(&r), "Button \"Close\"");
        }
        go(&mut r, &[key(Key::Enter)]);
        assert_eq!(focused(&r), "RadioButton \"Slow\"", "{close:?}");
    }
}

/// A dialog asks something while another one is over it: the question is over both. (It never came to rest.)
#[test]
fn a_question_of_a_dialog_under_another_is_on_top() {
    let mut r = run(&[], &["ask"]);
    go(&mut r, &[Settings(true), Palette(true), Alert(SETTINGS, true)]);
    assert_eq!(focused(&r), "Button \"Cancel\"");
    go(&mut r, &[Click(at("Button", "Cancel", 0))]);
    assert!(!there(&r, "AlertDialog", "Start again?"));
    assert!(there(&r, "Dialog", "Commands") && there(&r, "Dialog", "Settings"));
}

/// A press on a field just as a dialog opens gives the field the focus: the dialog has it all the same, also while the field is held.
#[test]
fn a_press_while_a_dialog_opens_does_not_keep_the_focus() {
    for (what, role, name) in [("note", "EditableComboBox", "Note"), ("number", "SpinButton", "Count"), ("password", "PasswordInput", "Password")] {
        let mut r = run(&["ask", what], &[]);
        go(&mut r, &[Down(at("Button", "Ask", 0)), Down(at(role, name, 0))]);
        assert_eq!(focused(&r), "Button \"Cancel\"", "{what}, held");
        go(&mut r, &[Release]);
        assert_eq!(focused(&r), "Button \"Cancel\"", "{what}, let go");
    }
}

/// Fields of egui's own don't know of dialogs: one that is held when a dialog opens is let go as well.
/// (The dialog comes before the field in a pass, so the field would have the last word.)
#[test]
fn an_egui_field_that_is_held_leaves_the_focus_to_a_dialog() {
    let mut r = run(&["ask", "plain"], &[]);
    go(&mut r, &[Down(at("TextInput", "Words", 0))]);
    assert_eq!(focused(&r), "TextInput \"Words\"");
    go(&mut r, &[Alert(PAGE, true)]);
    assert_eq!(focused(&r), "Button \"Cancel\"", "held");
    go(&mut r, &[Release]);
    assert_eq!(focused(&r), "Button \"Cancel\"", "let go");
}

// --- The whole app, at random ----------------------------------------------------------------

fn number(name: &str, otherwise: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(otherwise)
}

#[test]
fn a_storm_of_input_on_a_whole_app_keeps_its_promises() {
    let (from, seeds, steps) = (number("STORM_FROM", 0), number("STORM_SEEDS", 100), number("STORM_STEPS", 50) as usize);
    let next = std::sync::atomic::AtomicU64::new(from);
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    let (mut frames, mut faults) = (0, Vec::new());
    std::thread::scope(|scope| {
        let work = || {
            let (mut frames, mut faults) = (0, Vec::new());
            loop {
                let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if seed >= from + seeds {
                    return (frames, faults);
                }
                match storm(seed, steps) {
                    Ok(n) => frames += n,
                    Err(f) => faults.push((seed, f)),
                }
            }
        };
        for t in (0..threads).map(|_| scope.spawn(work)).collect::<Vec<_>>() {
            let (n, found) = t.join().expect("faults are returned");
            frames += n;
            faults.extend(found);
        }
    });
    faults.sort_by_key(|f| f.0);
    println!("{seeds} storms, {frames} frames, {} with a fault", faults.len());
    // Two of each kind, as short as they get.
    let mut kinds: std::collections::BTreeMap<&str, Vec<_>> = std::collections::BTreeMap::new();
    for f in &faults {
        kinds.entry(f.1 .2.rule).or_default().push(f);
    }
    for (rule, all) in &kinds {
        println!("\n===== {rule}: {} storms, seeds {:?}", all.len(), all.iter().take(20).map(|f| f.0).collect::<Vec<_>>());
        for (seed, (setup, steps, fault)) in all.iter().take(number("STORM_SHOW", 4) as usize) {
            let (setup, steps, fault) = shrink(setup, steps, fault);
            let what: Vec<&str> = fault.what.lines().take(60).collect();
            println!("--- seed {seed}: {}\n{}", what.join("\n"), code(&setup, &steps));
        }
    }
    assert!(faults.is_empty(), "{} of {seeds} storms found a fault", faults.len());
}
