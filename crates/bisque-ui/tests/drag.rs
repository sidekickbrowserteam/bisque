//! Draggable, DropTarget and Sortable: ported cases of React Aria (docs/changes/0117), plus battle tests. Where to go
//! next is tested in `bisque-core`.

use bisque_test::User;
use bisque_ui::{Button, Dialog, Draggable, DropTarget, Sortable};
use egui::accesskit::{Action, Role};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Vec2};
use egui_kittest::kittest::NodeT;
use egui_kittest::Harness;

/// What is dragged.
#[derive(Debug, PartialEq)]
struct File(&'static str);

struct S {
    log: Vec<String>,
    clicks: usize,
    /// What the page itself got: its button, and a key.
    page: (usize, usize),
    /// The places something is over.
    over: Vec<&'static str>,
    possible: usize,
    preview: Option<&'static str>,
    source_off: bool,
    source_gone: bool,
    inbox_off: bool,
    inbox_gone: bool,
    /// All of it is in a dialog.
    dialog: bool,
    open: bool,
}

impl Default for S {
    fn default() -> Self {
        let no = false;
        Self {
            log: vec![],
            clicks: 0,
            page: (0, 0),
            over: vec![],
            possible: 0,
            preview: None,
            source_off: no,
            source_gone: no,
            inbox_off: no,
            inbox_gone: no,
            dialog: no,
            open: true,
        }
    }
}

fn space(ui: &mut egui::Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(160.0, 30.0), egui::Sense::hover());
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(12.0), ui.visuals().text_color());
}

fn target<R>(ui: &mut egui::Ui, s: &mut S, name: &'static str, off: bool, content: impl FnOnce(&mut egui::Ui, &mut S) -> R) {
    let out = DropTarget::<File>::new(name).accepts(|f| f.0 != "Secret").disabled(off).show(ui, |ui, st| {
        if st.over {
            s.over.push(name);
        }
        s.possible += usize::from(st.possible);
        content(ui, s);
    });
    if let Some(file) = out.dropped {
        s.log.push(format!("{} in {name}", file.0));
    }
    if out.held {
        s.log.push(format!("held over {name}"));
    }
}

fn source(ui: &mut egui::Ui, s: &mut S, name: &'static str, off: bool) {
    let out = Draggable::new(name, File(name)).disabled(off).show(ui, |ui, _| space(ui, name));
    s.clicks += usize::from(out.clicked);
    if out.started {
        s.log.push(format!("{name} up"));
    }
    if let Some(dropped) = out.ended {
        s.log.push(format!("{name} {}", if dropped { "gone" } else { "back" }));
    }
}

fn parts(ui: &mut egui::Ui, s: &mut S) {
    (s.over, s.possible) = (vec![], 0);
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    // A place before what is dragged, and one in another.
    target(ui, s, "Project", false, |ui, s| {
        space(ui, "project");
        target(ui, s, "Folder", false, |ui, _| space(ui, "folder"));
    });
    if !s.source_gone {
        source(ui, s, "Report", s.source_off);
    }
    source(ui, s, "Secret", false);
    Draggable::new("Number", 7_u32).show(ui, |ui, _| space(ui, "7"));
    if !s.inbox_gone {
        target(ui, s, "Inbox", s.inbox_off, |ui, _| space(ui, "inbox"));
    }
    if let Some(n) = DropTarget::<u32>::new("Sum").show(ui, |ui, _| space(ui, "sum")).dropped {
        s.log.push(format!("{n} in Sum"));
    }
    s.page.0 += Button::new("After").show(ui, |ui, _| ui.label("After")).presses;
    s.page.1 += usize::from(ui.input(|i| i.key_pressed(Key::ArrowLeft)));
    s.preview = bisque_ui::drag_preview(ui.ctx(), |ui, f: &File| {
        ui.label("carried");
        f.0
    });
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.dialog {
        let mut open = s.open;
        Dialog::new("around", &mut open).label("Around").show(ui.ctx(), |ui, _| parts(ui, s));
        s.open = open;
    } else {
        parts(ui, s);
    }
}

type U = User<'static, S>;

fn user(s: S) -> U {
    let h = Harness::builder().with_size(egui::vec2(400.0, 500.0)).with_step_dt(0.02).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn log(u: &mut U) -> Vec<String> {
    std::mem::take(&mut u.state_mut().log)
}

fn at(u: &U, name: &str) -> Pos2 {
    u.rect(name).center()
}

/// In the project, not in its folder.
fn project(u: &U) -> Pos2 {
    u.rect("Project").center_top() + Vec2::new(0.0, 8.0)
}

fn dragging(u: &mut U) -> bool {
    bisque_ui::is_dragging(&u.harness().ctx)
}

fn focused(u: &U) -> String {
    u.focused().unwrap_or_default()
}

fn pressed(key: Key, pressed: bool) -> Event {
    Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }
}

// --- Mouse --------------------------------------------------------------------------------------

/// React Aria: "should perform basic drag and drop", "fires onDropExit on drop", "should support rendering a custom drag preview".
#[test]
fn react_aria_a_mouse_drags_and_drops() {
    let mut u = user(S::default());
    let (from, to) = (at(&u, "Report"), at(&u, "Inbox"));
    u.press_at(from, PointerButton::Primary);
    u.hover_at(from + Vec2::new(4.0, 0.0));
    assert!(!dragging(&mut u) && log(&mut u).is_empty(), "a hand that trembles");
    u.hover_at(from + Vec2::new(8.0, 0.0));
    assert!(dragging(&mut u));
    assert_eq!((log(&mut u), u.state().preview, u.state().possible, u.state().over.len()), (vec!["Report up".to_owned()], Some("Report"), 3, 0));
    u.hover_at(to);
    assert_eq!((log(&mut u).len(), u.state().over.as_slice()), (0, &["Inbox"][..]));
    u.release_at(to, PointerButton::Primary);
    assert_eq!(log(&mut u), ["Report in Inbox", "Report gone"]);
    assert_eq!((u.state().over.len(), u.state().possible, u.state().preview, u.state().clicks), (0, 0, None, 0));
    // Of another type, to a place that takes it.
    let (from, to) = (at(&u, "Number"), at(&u, "Sum"));
    u.drag(from, to, 3);
    assert_eq!(log(&mut u), ["7 in Sum"]);
}

/// "fires onDropExit when moving off a drop target"; Escape, another window, and a release on nothing.
#[test]
fn a_drag_by_mouse_is_called_off() {
    let mut u = user(S::default());
    let (from, to, nothing) = (at(&u, "Report"), at(&u, "Inbox"), Pos2::new(390.0, 490.0));
    u.drag(from, nothing, 3);
    assert_eq!(log(&mut u), ["Report up", "Report back"]);
    for how in 0..3 {
        u.press_at(from, PointerButton::Primary);
        u.hover_at(to);
        assert_eq!(u.state().over, ["Inbox"]);
        match how {
            0 => u.key(Key::Escape),
            1 => u.blur_window(),
            _ => {
                // At once, not a frame later.
                u.harness().input_mut().events.push(Event::PointerGone);
                u.harness().step();
                assert!(u.state().over.is_empty());
                u.settle();
                assert!(u.state().over.is_empty() && dragging(&mut u), "it may come back");
                u.hover_at(nothing);
            }
        }
        u.release_at(if how == 2 { nothing } else { to }, PointerButton::Primary);
        assert_eq!((log(&mut u), dragging(&mut u)), (vec!["Report up".to_owned(), "Report back".to_owned()], false), "{how}");
        u.focus_window();
    }
    assert_eq!(u.state().clicks, 0);
}

#[test]
fn a_click_is_not_a_drag() {
    let mut u = user(S::default());
    u.click("Report");
    assert_eq!((u.state().clicks, log(&mut u).len()), (1, 0));
    let on = at(&u, "Report");
    u.right_click("Report");
    assert_eq!((u.state().clicks, log(&mut u).len()), (1, 0));
    // Dragged, and back on itself: no click either.
    u.press_at(on, PointerButton::Primary);
    u.hover_at(on + Vec2::new(40.0, 0.0));
    u.release_at(on, PointerButton::Primary);
    assert_eq!((u.state().clicks, log(&mut u)), (1, vec!["Report up".to_owned(), "Report back".to_owned()]));
}

/// "nested drop targets": all of them.
#[test]
fn react_aria_the_innermost_place_gets_it() {
    let mut u = user(S::default());
    let (from, folder, project) = (at(&u, "Report"), at(&u, "Folder"), project(&u));
    u.press_at(from, PointerButton::Primary);
    u.hover_at(folder);
    assert_eq!(u.state().over, ["Folder"]);
    u.hover_at(project);
    assert_eq!(u.state().over, ["Project"]);
    u.hover_at(folder);
    u.release_at(folder, PointerButton::Primary);
    assert_eq!(log(&mut u), ["Report up", "Report in Folder", "Report gone"]);
    u.drag(from, project, 2);
    assert_eq!(log(&mut u), ["Report up", "Report in Project", "Report gone"]);
}

/// "nested drag targets: does not trigger parent drag when dragging child".
#[test]
fn react_aria_a_thing_in_a_thing() {
    let scene = |ui: &mut egui::Ui, s: &mut S| {
        let out = Draggable::new("Outer", File("Outer")).show(ui, |ui, _| {
            space(ui, "outer");
            source(ui, s, "Inner", false);
        });
        if out.started {
            s.log.push("Outer up".to_owned());
        }
    };
    let h = Harness::builder().with_size(egui::vec2(400.0, 200.0)).build_ui_state(scene, S::default());
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    for (from, says) in [(at(&u, "Inner"), "Inner up"), (u.rect("Outer").center_top() + Vec2::new(0.0, 10.0), "Outer up")] {
        u.press_at(from, PointerButton::Primary);
        u.hover_at(from + Vec2::new(30.0, 0.0));
        assert_eq!(log(&mut u), [says]);
        u.key(Key::Escape);
        u.release_at(from, PointerButton::Primary);
        u.state_mut().log.clear();
    }
}

/// "should support canceling drops with getDropOperation", "useDrag / useDrop should support isDisabled".
#[test]
fn react_aria_what_a_place_does_not_take() {
    let mut u = user(S::default());
    let to = at(&u, "Inbox");
    let secret = at(&u, "Secret");
    u.press_at(secret, PointerButton::Primary);
    u.hover_at(to);
    assert_eq!((u.state().over.len(), u.state().possible), (0, 0));
    u.release_at(to, PointerButton::Primary);
    assert_eq!(log(&mut u), ["Secret up", "Secret back"]);
    let number = at(&u, "Number");
    u.drag(number, to, 2);
    assert!(log(&mut u).is_empty(), "another type");
    u.state_mut().inbox_off = true;
    u.settle();
    let from = at(&u, "Report");
    u.drag(from, to, 2);
    assert_eq!(log(&mut u), ["Report up", "Report back"]);
    u.state_mut().source_off = true;
    u.settle();
    u.drag(from, to, 2);
    u.click("Report");
    u.at("Report", Action::Click);
    u.tab_to("Secret");
    u.shift_tab();
    assert_eq!((log(&mut u).len(), u.state().clicks, focused(&u).as_str()), (0, 0, "Before"));
}

/// "fires onDropActivate when a drag is held over the target", "does not fire onDropActivate if the drag leaves the target before the timer fires".
#[test]
fn react_aria_held_over_a_place() {
    let mut u = user(S::default());
    let (from, to, folder) = (at(&u, "Report"), at(&u, "Inbox"), at(&u, "Folder"));
    u.press_at(from, PointerButton::Primary);
    u.hover_at(to);
    u.frames(30);
    u.hover_at(folder);
    u.hover_at(to);
    u.frames(30);
    assert_eq!(log(&mut u), ["Report up"]);
    u.frames(20);
    assert_eq!(log(&mut u), ["held over Inbox"]);
    u.frames(60);
    assert_eq!(log(&mut u).len(), 0, "once");
}

/// A slow app hears of it all at once.
#[test]
fn a_drag_in_one_slow_frame() {
    let mut u = user(S::default());
    let from = at(&u, "Report");
    for (to, name) in [(at(&u, "Inbox"), "Inbox"), (at(&u, "Folder"), "Folder")] {
        u.press_at(from, PointerButton::Primary);
        u.one_frame([Event::PointerMoved(to)]);
        u.release_at(to, PointerButton::Primary);
        assert_eq!(log(&mut u), ["Report up".to_owned(), format!("Report in {name}"), "Report gone".to_owned()]);
        // Released in the very frame after it began, when not all places have been heard of.
        u.press_at(from, PointerButton::Primary);
        u.harness().input_mut().events.push(Event::PointerMoved(to));
        u.harness().step();
        u.harness().input_mut().events.push(Event::PointerButton { pos: to, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
        u.harness().step();
        u.settle();
        assert_eq!(log(&mut u), ["Report up".to_owned(), format!("Report in {name}"), "Report gone".to_owned()]);
    }
}

#[test]
fn a_finger_waits_before_it_drags() {
    let mut u = user(S::default());
    let (from, to) = (at(&u, "Report"), at(&u, "Inbox"));
    u.touch_down(from);
    u.touch_move(from + Vec2::new(0.0, 20.0));
    u.frames(40);
    u.touch_move(to);
    u.touch_up(to);
    assert_eq!((log(&mut u).len(), u.state().clicks), (0, 0), "that scrolls");
    u.touch_down(from);
    u.frames(30);
    assert_eq!(log(&mut u), ["Report up"]);
    u.touch_move(to);
    assert_eq!(u.state().over, ["Inbox"]);
    u.touch_up(to);
    assert_eq!(log(&mut u), ["Report in Inbox", "Report gone"]);
    // Held, and let go where it is.
    u.touch_down(from);
    u.frames(30);
    u.touch_up(from);
    assert_eq!((log(&mut u), u.state().clicks), (vec!["Report up".to_owned(), "Report back".to_owned()], 0));
    u.tap("Report");
    assert_eq!(u.state().clicks, 1);
}

// --- Keyboard -----------------------------------------------------------------------------------

/// "should perform basic drag and drop", "should Tab forward / backward and skip non drop target elements", "should support nested drop targets".
#[test]
fn react_aria_the_keyboard_drags_and_drops() {
    let mut u = user(S::default());
    u.tab_to("Report");
    u.spoken();
    u.key(Key::Enter);
    assert_eq!((focused(&u).as_str(), u.state().over.as_slice()), ("Folder", &["Folder"][..]), "the nearest");
    assert_eq!(u.focused_role(), Some(Role::Button));
    let said = u.spoken().join("\n");
    assert!(said.contains("Started dragging.") && said.contains("Press Enter to drop."), "{said}");
    for name in ["Inbox", "Report", "Project", "Folder"] {
        u.tab();
        assert_eq!(focused(&u), name);
    }
    for name in ["Project", "Report", "Inbox"] {
        u.shift_tab();
        assert_eq!(focused(&u), name);
    }
    for (key, name) in [(Key::Home, "Project"), (Key::End, "Inbox"), (Key::ArrowUp, "Folder"), (Key::ArrowDown, "Inbox")] {
        u.key(key);
        assert_eq!(focused(&u), name);
    }
    assert_eq!(log(&mut u), ["Report up"]);
    u.key(Key::Enter);
    assert_eq!((log(&mut u), focused(&u).as_str()), (vec!["Report in Inbox".to_owned(), "Report gone".to_owned()], "Inbox"));
    assert!(u.spoken().join("\n").contains("Drop complete."));
    u.key(Key::Enter);
    u.tab();
    assert_eq!((log(&mut u).len(), focused(&u).as_str()), (0, "After"), "it is a place again, no button");
    u.shift_tab();
    assert_eq!(focused(&u), "Number", "and no Tab stop");
}

/// "should cancel the drag when pressing the escape key", "… when pressing Enter on the original drag target".
#[test]
fn react_aria_a_drag_by_keyboard_is_called_off() {
    let mut u = user(S { dialog: true, ..S::default() });
    for space in [false, true] {
        let key = if space { Key::Space } else { Key::Enter };
        u.tab_to("Report");
        u.key(key);
        u.key(Key::Escape);
        assert_eq!((log(&mut u), focused(&u).as_str()), (vec!["Report up".to_owned(), "Report back".to_owned()], "Report"));
        assert!(u.state().open, "the Escape was for the drag");
        assert!(u.spoken().join("\n").contains("Drop canceled."));
        u.key(key);
        u.key(Key::ArrowDown);
        u.tab();
        assert_eq!(focused(&u), "Report");
        u.hold(key, 3);
        u.let_go(key);
        assert_eq!((log(&mut u), dragging(&mut u)), (vec!["Report up".to_owned(), "Report back".to_owned()], false), "once, and not picked up again");
    }
    // Held, it is not for the dialog either; the next one is.
    u.key(Key::Enter);
    u.hold(Key::Escape, 3);
    u.let_go(Key::Escape);
    assert!(u.state().open);
    u.key(Key::Escape);
    assert!(!u.state().open);
}

/// Enter picks it up when it comes up. One that was down before that doesn't drop it.
#[test]
fn a_held_key_does_not_drop_it() {
    let mut u = user(S::default());
    u.tab_to("Report");
    u.hold(Key::Enter, 5);
    assert!(log(&mut u).is_empty());
    u.at("Report", Action::Click);
    u.let_go(Key::Enter);
    assert_eq!((log(&mut u), focused(&u).as_str()), (vec!["Report up".to_owned()], "Folder"));
    u.hold(Key::Enter, 3);
    assert!(log(&mut u).is_empty());
    u.let_go(Key::Enter);
    assert_eq!(log(&mut u), ["Report in Folder", "Report gone"]);
}

/// The mouse is down on one while the keyboard picks up another: one at a time.
#[test]
fn two_are_never_dragged_at_once() {
    let mut u = user(S::default());
    let from = at(&u, "Number");
    u.press_at(from, PointerButton::Primary);
    u.tab_to("Report");
    u.key(Key::Enter);
    assert_eq!(log(&mut u), ["Report up"]);
    u.hover_at(from + Vec2::new(30.0, 0.0));
    u.hover_at(at(&u, "Sum"));
    assert!(dragging(&mut u));
    u.key(Key::Escape);
    assert_eq!((log(&mut u), dragging(&mut u)), (vec!["Report back".to_owned()], false));
    // Nor does that press begin one now.
    u.hover_at(from + Vec2::new(30.0, 0.0));
    u.release_at(at(&u, "Sum"), PointerButton::Primary);
    assert!(log(&mut u).is_empty() && !dragging(&mut u));
}

/// The keys typed ahead in a slow app count, and those of the page do nothing.
#[test]
fn keys_typed_ahead_and_other_keys() {
    let mut u = user(S::default());
    u.tab_to("Report");
    let keys = [Key::Enter, Key::Tab, Key::Enter];
    for key in keys {
        u.harness().input_mut().events.extend([pressed(key, true), pressed(key, false)]);
        u.harness().step();
    }
    u.settle();
    assert_eq!(log(&mut u), ["Report up", "Report in Inbox", "Report gone"]);
    u.tab_to("Report");
    u.key(Key::Enter);
    u.type_text("x");
    u.key(Key::ArrowLeft);
    u.chord(Modifiers::CTRL, Key::Tab);
    u.chord(Modifiers::ALT, Key::Enter);
    assert_eq!((focused(&u).as_str(), log(&mut u).len(), dragging(&mut u), u.state().page), ("Folder", 1, true, (0, 0)));
    // The mouse goes its own way.
    u.click("After");
    assert_eq!((log(&mut u), dragging(&mut u), focused(&u).as_str()), (vec!["Report back".to_owned()], false, "After"));
}

/// "should handle when a drop target is removed", "… is hidden", "should prefer an ancestor drop target over the nearest drop target".
#[test]
fn react_aria_places_and_things_that_go() {
    let mut u = user(S::default());
    u.tab_to("Report");
    u.key(Key::Enter);
    u.tab();
    assert_eq!(focused(&u), "Inbox");
    u.state_mut().inbox_gone = true;
    u.settle();
    assert_eq!((focused(&u).as_str(), u.state().over.as_slice()), ("Folder", &["Folder"][..]));
    // What is dragged goes from where it was: it can be dropped all the same.
    u.state_mut().source_gone = true;
    u.settle();
    u.tab();
    assert_eq!(focused(&u), "Project", "not to what is gone");
    u.key(Key::Enter);
    assert_eq!((log(&mut u), dragging(&mut u)), (vec!["Report up".to_owned(), "Report in Project".to_owned()], false));
    (u.state_mut().source_gone, u.state_mut().source_off) = (false, false);
    u.settle();
    u.tab_to("Report");
    u.key(Key::Enter);
    u.state_mut().source_off = true;
    u.settle();
    assert_eq!((log(&mut u), dragging(&mut u)), (vec!["Report up".to_owned(), "Report back".to_owned()], false), "it can't be dragged any more");
}

/// A dialog opens over it, and later the page itself goes.
#[test]
fn a_dialog_that_opens_ends_the_drag() {
    let scene = |ui: &mut egui::Ui, s: &mut S| {
        if !s.source_gone {
            parts(ui, s);
        }
        let mut open = s.dialog;
        Dialog::new("over", &mut open).label("Over").show(ui.ctx(), |ui, _| {
            Button::new("Fine").show(ui, |ui, _| ui.label("Fine"));
        });
        s.dialog = open;
    };
    let h = Harness::builder().with_size(egui::vec2(400.0, 500.0)).build_ui_state(scene, S::default());
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    for by_mouse in [false, true] {
        let from = at(&u, "Report");
        if by_mouse {
            u.press_at(from, PointerButton::Primary);
            u.hover_at(from + Vec2::new(20.0, 0.0));
        } else {
            u.tab_to("Report");
            u.key(Key::Enter);
        }
        u.state_mut().dialog = true;
        u.settle();
        assert_eq!((log(&mut u), dragging(&mut u)), (vec!["Report up".to_owned(), "Report back".to_owned()], false));
        assert_eq!(focused(&u), "Fine");
        u.release_at(from, PointerButton::Primary);
        u.key(Key::Escape);
        assert!(!u.state().dialog);
    }
    u.tab_to("Report");
    u.key(Key::Enter);
    u.state_mut().source_gone = true;
    u.settle();
    assert!(!dragging(&mut u), "no keys are kept for nothing");
}

// --- Screen reader ------------------------------------------------------------------------------

/// "should allow navigating with only focus events", "should support clicking the original drag target to cancel drag",
/// "should support double tapping the drop target to complete drag", "should ignore clicks …".
#[test]
fn react_aria_a_screen_reader_drags_and_drops() {
    let mut u = user(S::default());
    let description = |u: &U, name: &str| u.find(name).accesskit_node().data().description().unwrap_or_default().to_owned();
    assert_eq!((description(&u, "Report").as_str(), u.find("Inbox").accesskit_node().role()), ("Press Enter to start dragging.", Role::Group));
    u.at("Report", Action::Click);
    assert_eq!(description(&u, "Report"), "Dragging. Press Enter to cancel drag.");
    assert_eq!(description(&u, "Inbox"), "Press Enter to drop. Press Escape to cancel drag.");
    u.at("Inbox", Action::Focus);
    assert_eq!((focused(&u).as_str(), u.state().over.as_slice()), ("Inbox", &["Inbox"][..]));
    u.at("Report", Action::Focus);
    assert_eq!((focused(&u).as_str(), u.state().over.len()), ("Report", 0));
    u.at("Secret", Action::Click);
    u.at("After", Action::Focus);
    u.at("After", Action::Click);
    assert_eq!(u.state().page.0, 0);
    assert_eq!((log(&mut u), focused(&u).as_str()), (vec!["Report up".to_owned()], "Report"), "the rest of the page waits");
    u.at("Folder", Action::Click);
    assert_eq!(log(&mut u), ["Report in Folder", "Report gone"]);
    u.at("Report", Action::Click);
    u.at("Report", Action::Click);
    assert_eq!((log(&mut u), dragging(&mut u)), (vec!["Report up".to_owned(), "Report back".to_owned()], false));
}

// --- Sortable -----------------------------------------------------------------------------------

struct L {
    rows: Vec<String>,
    disabled: bool,
    moves: Vec<(usize, usize)>,
    clicked: Vec<usize>,
    line: Option<egui::Rect>,
    scrolls: bool,
    offset: f32,
}

fn list(n: usize) -> User<'static, L> {
    let scene = |ui: &mut egui::Ui, l: &mut L| {
        Button::new("Before").show(ui, |ui, _| ui.label("Before"));
        let L { rows, disabled, moves, clicked, line, .. } = l;
        let mut show = |ui: &mut egui::Ui| {
            let out = Sortable::new("Tasks").disabled(*disabled).show(ui, rows, String::clone, |ui, row, _| space(ui, row));
            moves.extend(out.moved);
            clicked.extend(out.clicked);
            *line = out.line;
            bisque_ui::scroll_while_dragging(ui);
        };
        if l.scrolls {
            l.offset = egui::ScrollArea::vertical().max_height(150.0).animated(false).show(ui, show).state.clamped_offset().y;
        } else {
            show(ui);
        }
        Button::new("After").show(ui, |ui, _| ui.label("After"));
    };
    let rows = (0..n).map(|i| format!("Task {i}")).collect();
    let l = L { rows, disabled: false, moves: vec![], clicked: vec![], line: None, scrolls: n > 9, offset: 0.0 };
    let h = Harness::builder().with_size(egui::vec2(400.0, 500.0)).with_step_dt(0.02).build_ui_state(scene, l);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn order(u: &User<'_, L>) -> String {
    u.state().rows.iter().map(|r| r.trim_start_matches("Task ")).collect()
}

/// React Aria: "should drag a single item", dropping between items.
#[test]
fn react_aria_rows_are_sorted_with_the_mouse() {
    let mut u = list(4);
    let row = |u: &User<'_, L>, i: usize| u.rect(&format!("Task {i}"));
    let (first, last) = (row(&u, 0), row(&u, 3));
    u.press_at(first.center(), PointerButton::Primary);
    u.hover_at(last.center() + Vec2::new(0.0, 5.0));
    let line = u.state().line.unwrap();
    assert!((line.top() - last.bottom()).abs() < 0.01 && line.height() == 0.0, "{line:?}");
    u.hover_at(first.center() + Vec2::new(0.0, 20.0));
    assert_eq!(u.state().line, None, "there it is already");
    u.hover_at(last.center() - Vec2::new(0.0, 5.0));
    u.release_at(last.center() - Vec2::new(0.0, 5.0), PointerButton::Primary);
    assert_eq!((order(&u).as_str(), u.state().moves.as_slice(), u.state().line), ("1203", &[(0, 2)][..], None));
    let (from, to) = (row(&u, 3).center(), row(&u, 1).center() - Vec2::new(0.0, 5.0));
    u.drag(from, to, 3);
    assert_eq!((order(&u).as_str(), u.state().moves.last()), ("3120", Some(&(3, 0))));
    u.click("Task 1");
    assert_eq!((u.state().clicked.as_slice(), u.state().moves.len()), (&[1][..], 2));
    u.state_mut().disabled = true;
    u.settle();
    u.drag(from, to, 3);
    assert_eq!(u.state().moves.len(), 2);
}

/// "should support arrow key navigation", "supports Home and End", "should show insertion indicators".
#[test]
fn react_aria_rows_are_sorted_with_the_keyboard() {
    let mut u = list(4);
    u.tab_to("Task 0");
    u.key(Key::ArrowDown);
    assert_eq!(focused_row(&u), "Task 1");
    assert_eq!(bisque_test::set_position(&u.find("Task 1").accesskit_node()), Some((2, 4)));
    u.key(Key::Enter);
    u.key(Key::Home);
    assert_eq!(focused_row(&u), "Insert before Task 0");
    for name in ["Insert between Task 2 and Task 3", "Insert after Task 3", "Task 1", "Insert before Task 0"] {
        u.key(Key::ArrowDown);
        assert_eq!(focused_row(&u), name);
    }
    u.key(Key::End);
    assert!(u.state().line.is_some());
    u.key(Key::Enter);
    assert_eq!((order(&u).as_str(), focused_row(&u).as_str()), ("0231", "Task 1"));
    u.key(Key::ArrowUp);
    assert_eq!(focused_row(&u), "Task 3");
    u.tab();
    assert_eq!(focused_row(&u), "After");
    u.shift_tab();
    assert_eq!(focused_row(&u), "Task 3", "one Tab stop");
    u.key(Key::Space);
    u.key(Key::Escape);
    assert_eq!((order(&u).as_str(), focused_row(&u).as_str(), u.state().moves.len()), ("0231", "Task 3", 1));
}

fn focused_row(u: &User<'_, L>) -> String {
    u.focused().unwrap_or_default()
}

/// "should auto scroll when near the bottom"; the keyboard brings the places into view.
#[test]
fn react_aria_a_long_list_scrolls_along() {
    let mut u = list(30);
    let (from, bottom) = (u.rect("Task 0").center(), u.rect("Before").bottom() + 140.0);
    u.press_at(from, PointerButton::Primary);
    u.hover_at(Pos2::new(from.x, bottom));
    u.frames(20);
    let down = u.state().offset;
    assert!(down > 50.0, "{down}");
    u.hover_at(Pos2::new(from.x, bottom - 65.0));
    let still = u.state().offset;
    u.frames(10);
    assert_eq!(u.state().offset, still, "in the middle");
    u.hover_at(from);
    u.frames(80);
    assert_eq!(u.state().offset, 0.0);
    u.key(Key::Escape);
    u.release_at(from, PointerButton::Primary);
    u.tab_to("Task 0");
    u.key(Key::Enter);
    u.key(Key::End);
    u.frames(5);
    assert!(u.state().offset > 500.0);
    u.key(Key::Enter);
    u.frames(5);
    assert_eq!((order(&u).ends_with("290"), focused_row(&u).as_str()), (true, "Task 0"));
}

// --- Battle -------------------------------------------------------------------------------------

fn random() -> impl FnMut(usize) -> usize {
    let mut rng = 0x9e37_79b9_7f4a_7c15_u64;
    move |n| {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng % n as u64) as usize
    }
}

#[test]
fn a_storm_of_drags_loses_nothing() {
    let mut next = random();
    let mut u = user(S::default());
    let keys = [Key::Tab, Key::Tab, Key::Enter, Key::Space, Key::Escape, Key::ArrowDown, Key::Home, Key::End];
    let names = ["Report", "Secret", "Number", "Inbox", "Folder", "Sum", "Before", "After"];
    let mut up = 0_i32;
    for step in 0..700 {
        let to = Pos2::new(next(200) as f32, next(420) as f32);
        match next(12) {
            0 => u.press_at(to, PointerButton::Primary),
            1 | 2 => u.hover_at(to),
            3 => u.release_at(to, PointerButton::Primary),
            4 => {
                let name = names[next(names.len())];
                if u.exists(name) {
                    u.at(name, if next(2) == 0 { Action::Click } else { Action::Focus });
                }
            }
            5 if next(4) == 0 => u.state_mut().inbox_gone ^= true,
            6 if next(4) == 0 => u.state_mut().inbox_off ^= true,
            7 if next(4) == 0 => u.state_mut().source_off ^= true,
            8 if next(6) == 0 => u.blur_window(),
            _ => u.key(keys[next(keys.len())]),
        }
        u.settle();
        for line in log(&mut u) {
            up += match line.split_once(' ').unwrap().1 {
                "up" => 1,
                "gone" | "back" => -1,
                _ => 0,
            };
            assert!((0..=1).contains(&up), "step {step}: {line}");
        }
        assert!(u.state().over.len() <= 1, "step {step}: {:?}", u.state().over);
        assert!(up == 0 || dragging(&mut u), "step {step}: it never ended");
        assert!(dragging(&mut u) || u.state().possible == 0, "step {step}");
    }
}

#[test]
fn a_storm_in_a_list_loses_no_row() {
    let mut next = random();
    let mut u = list(6);
    let keys = [Key::Tab, Key::Enter, Key::Space, Key::Escape, Key::ArrowDown, Key::ArrowUp, Key::Home, Key::End];
    for step in 0..500 {
        let to = Pos2::new(next(200) as f32, next(300) as f32);
        match next(8) {
            0 => u.press_at(to, PointerButton::Primary),
            1 => u.hover_at(to),
            2 => u.release_at(to, PointerButton::Primary),
            3 if next(6) == 0 => {
                // The app takes a row away, or gives one back, also during a drag.
                let l = u.state_mut();
                if l.rows.len() == 6 {
                    l.rows.remove(next(6));
                } else {
                    let new = (0..6).map(|i| format!("Task {i}")).find(|r| !l.rows.contains(r)).unwrap();
                    l.rows.push(new);
                }
            }
            _ => u.key(keys[next(keys.len())]),
        }
        u.settle();
        let mut rows = u.state().rows.clone();
        rows.sort();
        rows.dedup();
        assert!(rows.len() == u.state().rows.len() && rows.len() >= 5, "step {step}: {:?}", u.state().rows);
        assert!(u.state().moves.iter().all(|(from, to)| from != to), "step {step}");
    }
    assert!(u.state().moves.len() > 3, "{}", u.state().moves.len());
}
