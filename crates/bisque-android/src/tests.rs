//! The half without a phone. Android's own part is `crates/bisque-android-lab`'s to check.

use bisque_ui::{Button, Dialog};
use egui::accesskit::{Role, TreeUpdate};
use egui::{Context, Event, Id, Key, Modifiers, PlatformOutput, Ui};

use crate::sight::Sight;
use crate::typing::{change, chars, units, Buffer, Typing};

/// An app, and a keyboard that takes a new copy `late` frames after it was given.
struct Phone {
    ctx: Context,
    typing: Typing,
    copy: Buffer,
    given: Option<(Buffer, u8)>,
    late: u8,
    time: f64,
}

impl Phone {
    fn new(late: u8) -> Self {
        let ctx = Context::default();
        bisque_ui::install(&ctx);
        Self { ctx, typing: Typing::default(), copy: Buffer::default(), given: None, late, time: 0.0 }
    }

    fn frame(&mut self, mut events: Vec<Event>, ui: &mut impl FnMut(&mut Ui)) -> PlatformOutput {
        crate::keys::back_is_escape(&mut events);
        self.typing.before(&self.ctx, self.copy.clone(), &mut events);
        self.time += 0.03;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 600.0));
        let input = egui::RawInput { time: Some(self.time), focused: true, screen_rect: Some(screen), events, ..Default::default() };
        let mut out = self.ctx.run_ui(input, ui);
        let platform = std::mem::take(&mut out.platform_output);
        out.drop_without_applying_deltas();
        if let Some(new) = self.typing.after(&self.ctx, &platform, &self.copy) {
            self.given = Some((new, self.late));
        }
        match self.given.take() {
            Some((new, 0)) => self.copy = new,
            Some((new, n)) => self.given = Some((new, n - 1)),
            None => {}
        }
        platform
    }

    fn frames(&mut self, n: usize, ui: &mut impl FnMut(&mut Ui)) {
        for _ in 0..n {
            self.frame(Vec::new(), ui);
        }
    }

    /// The keyboard changes its copy.
    fn says(&mut self, text: &str, at: usize) {
        self.copy = Buffer { text: text.into(), selection: (at, at) };
    }
}

fn field(text: &mut String) -> impl FnMut(&mut Ui) + '_ {
    move |ui| {
        let id = Id::unique("field");
        ui.add(egui::TextEdit::singleline(text).id(id));
        if ui.memory(|m| m.focused().is_none()) {
            ui.memory_mut(|m| m.request_focus(id));
        }
    }
}

#[test]
fn what_changed_is_found() {
    for (old, new, is) in [
        ("", "B", (0, 0, "B")),
        ("Buy", "Buy ", (3, 3, " ")),
        ("teh cat", "the cat", (1, 3, "he")),
        ("aa", "aaa", (2, 2, "a")),
        ("aaa", "aa", (2, 3, "")),
        ("I am", "am", (0, 2, "")),
        ("a😀b", "ab", (1, 2, "")),
        ("one two", "one 2 two", (4, 4, "2 ")),
        ("x", "", (0, 1, "")),
    ] {
        assert_eq!(change(old, new), (is.0, is.1, is.2.to_owned()), "{old:?} to {new:?}");
    }
}

#[test]
fn places_are_counted_as_java_does() {
    let t = "a😀é漢";
    for (c, u) in [(0, 0), (1, 1), (2, 3), (3, 4), (4, 5)] {
        assert_eq!((units(t, c), chars(t, u)), (u, c));
    }
    // In the middle of a character: before it. After the end: the end.
    assert_eq!((chars(t, 2), chars(t, 99), units(t, 99)), (1, 4, 5));
}

#[test]
fn what_the_keyboard_writes_is_in_the_field() {
    for late in [0, 2, 5] {
        let mut text = String::from("Buy mlk");
        let mut phone = Phone::new(late);
        phone.frames(12, &mut field(&mut text));
        // It knows what is there, and where the cursor is.
        assert_eq!(phone.copy, Buffer { text: "Buy mlk".into(), selection: (7, 7) }, "{late}");
        // A word is corrected, then a letter, a character of two units, and one is deleted.
        for (says, at) in [("Buy milk", 8), ("Buy milk!", 9), ("Buy milk!😀", 11), ("Buy milk!", 9), ("Buy oat milk!", 8)] {
            phone.says(says, at);
            phone.frames(1, &mut field(&mut text));
            assert_eq!(text, says, "{late}");
            phone.frames(8, &mut field(&mut text));
            assert_eq!((text.as_str(), phone.copy.selection), (says, (at, at)), "{late}: it stays");
        }
    }
}

#[test]
fn typing_doesn_t_interrupt_the_keyboard() {
    let mut text = String::new();
    let mut phone = Phone::new(1);
    phone.frames(5, &mut field(&mut text));
    for (n, _) in "hello".char_indices() {
        phone.says(&"hello"[..=n], n + 1);
        phone.frame(Vec::new(), &mut field(&mut text));
        // A copy that is given anew ends the word the keyboard is at.
        assert!(phone.given.is_none() && phone.copy.selection == (n + 1, n + 1), "given anew after {n}");
    }
    assert_eq!(text, "hello");
}

#[test]
fn the_app_changes_the_text_and_the_keyboard_follows() {
    for late in [0, 3] {
        let mut text = String::from("Buy milk");
        let mut phone = Phone::new(late);
        phone.frames(12, &mut field(&mut text));
        // Added to the list, and the field is empty.
        text.clear();
        phone.frames(12, &mut field(&mut text));
        assert_eq!((text.as_str(), &phone.copy), ("", &Buffer::default()), "{late}");
        phone.says("E", 1);
        phone.frames(3, &mut field(&mut text));
        assert_eq!(text, "E");
    }
}

#[test]
fn a_copy_that_got_lost_is_given_again() {
    let mut text = String::from("Buy milk");
    let mut phone = Phone::new(0);
    phone.frames(1, &mut field(&mut text));
    let mut times = 0;
    for _ in 0..70 {
        phone.frame(Vec::new(), &mut field(&mut text));
        // Android loses it.
        times += u32::from(phone.copy != Buffer::default());
        phone.copy = Buffer::default();
    }
    assert!((2..=4).contains(&times), "{times} times");
    assert_eq!(text, "Buy milk");
}

#[test]
fn enter_is_the_key() {
    let mut text = String::from("Buy milk");
    let mut phone = Phone::new(0);
    phone.frames(5, &mut field(&mut text));
    phone.says("Buy milk\n", 9);
    let mut entered = false;
    let mut ui = |ui: &mut Ui| {
        entered |= ui.input(|i| i.key_pressed(Key::Enter));
        field(&mut text)(ui);
    };
    phone.frame(Vec::new(), &mut ui);
    assert!(entered);
    assert_eq!(text, "Buy milk");
}

#[test]
fn the_keyboard_moves_the_cursor() {
    let mut text = String::from("Buy milk");
    let mut phone = Phone::new(0);
    phone.frames(5, &mut field(&mut text));
    phone.says("Buy milk", 3);
    phone.frames(3, &mut field(&mut text));
    assert_eq!(phone.copy.selection, (3, 3));
    phone.frame(vec![Event::Text("!".into())], &mut field(&mut text));
    assert_eq!(text, "Buy! milk");
}

#[test]
fn one_without_a_text_gets_the_keys() {
    let got = std::cell::RefCell::new(Vec::new());
    let mut ui = |ui: &mut Ui| {
        let r = ui.interact(ui.max_rect(), Id::unique("part"), egui::Sense::click());
        r.request_focus();
        ui.output_mut(|o| {
            o.ime = Some(egui::output::IMEOutput { purpose: egui::IMEPurpose::Normal, rect: r.rect, cursor_rect: r.rect, should_interrupt_composition: false });
        });
        ui.input(|i| got.borrow_mut().extend(i.events.iter().cloned()));
    };
    let mut phone = Phone::new(1);
    phone.frames(6, &mut ui);
    assert_eq!(phone.copy.text, " ");
    phone.says(" 5", 2);
    phone.frames(6, &mut ui);
    phone.says("", 0);
    phone.frames(6, &mut ui);
    let key = |pressed| Event::Key { key: Key::Backspace, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
    assert_eq!(*got.borrow(), [Event::Text("5".into()), key(true), key(false)]);
    assert_eq!(phone.copy.text, " ");
}

fn back() -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key { key: Key::BrowserBack, physical_key: Some(Key::BrowserBack), pressed, repeat: false, modifiers: Modifiers::NONE })
        .to_vec()
}

/// A page with a list, and a dialog over it.
fn page(open: &mut bool) -> impl FnMut(&mut Ui) + '_ {
    move |ui| {
        ui.label("Behind it");
        Button::new("Also behind").show(ui, |ui, _| ui.label("Also behind"));
        Dialog::new("d", open).label("Edit").show(&ui.ctx().clone(), |ui, _| Button::new("Save").show(ui, |ui, _| ui.label("Save")));
        ui.label("After it");
    }
}

#[test]
fn back_closes_what_is_open_and_then_leaves() {
    let mut open = true;
    let mut phone = Phone::new(0);
    phone.frames(6, &mut page(&mut open));
    phone.frame(back(), &mut page(&mut open));
    assert!(!crate::keys::nobody_took_back(&phone.ctx), "the dialog took it");
    assert!(!open);
    phone.frames(6, &mut page(&mut open));
    assert!(!crate::keys::nobody_took_back(&phone.ctx), "not pressed");
    phone.frame(back(), &mut page(&mut open));
    assert!(crate::keys::nobody_took_back(&phone.ctx));
}

/// The names that a screen reader finds, without what is hidden.
fn read(update: &TreeUpdate) -> Vec<String> {
    let node = |id| update.nodes.iter().find(|(n, _)| *n == id).map(|(_, n)| n);
    let (mut open, mut names) = (vec![update.tree.as_ref().unwrap().root], Vec::new());
    while let Some(id) = open.pop() {
        let Some(n) = node(id).filter(|n| !n.is_hidden()) else { continue };
        if n.role() == Role::Label || n.role() == Role::Button {
            names.extend(n.label().or(n.value()).map(str::to_owned));
        }
        open.extend(n.children().iter().rev());
    }
    names
}

#[test]
fn nothing_behind_a_modal_dialog_is_told() {
    let mut open = true;
    let mut phone = Phone::new(0);
    phone.ctx.enable_accesskit();
    phone.frames(6, &mut page(&mut open));
    let mut update = phone.frame(Vec::new(), &mut page(&mut open)).accesskit_update.unwrap();
    assert!(read(&update).iter().any(|n| n == "Behind it"));
    crate::tree::hide_what_is_behind(&phone.ctx, &mut update);
    let names = read(&update);
    assert!(names.iter().any(|n| n == "Save"), "{names:?}");
    assert!(!names.iter().any(|n| n.contains("ehind") || n == "After it"), "{names:?}");

    open = false;
    phone.frames(6, &mut page(&mut open));
    let mut update = phone.frame(Vec::new(), &mut page(&mut open)).accesskit_update.unwrap();
    crate::tree::hide_what_is_behind(&phone.ctx, &mut update);
    assert_eq!(read(&update), ["Behind it", "Also behind", "Also behind", "After it"]);
}

#[test]
fn the_field_stays_in_sight_over_the_keyboard() {
    let ctx = Context::default();
    bisque_ui::install(&ctx);
    let (id, mut sight, mut next, mut text, mut asked) = (Id::unique("low"), Sight::default(), None, String::new(), 0);
    let mut frame = |keyboard: f32, wheel: f32| {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 600.0));
        let mut input = egui::RawInput { focused: true, screen_rect: Some(screen), ..Default::default() };
        input.safe_area_insets = Some(egui::SafeAreaInsets(egui::epaint::MarginF32 { bottom: keyboard, ..Default::default() }));
        input.events.extend(next.take());
        if wheel != 0.0 {
            input.events.push(Event::PointerMoved(egui::pos2(100.0, 100.0)));
            let delta = egui::vec2(0.0, wheel);
            input.events.push(Event::MouseWheel {
                source: egui::MouseWheelSource::Wheel,
                unit: egui::MouseWheelUnit::Point,
                delta,
                phase: egui::TouchPhase::Move,
                modifiers: Modifiers::NONE,
            });
        }
        let out = ctx.run_ui(input, |ui| {
            let room = ui.ctx().content_rect();
            ui.scope_builder(egui::UiBuilder::new().max_rect(room), |ui| {
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    ui.add_space(500.0);
                    ui.add(egui::TextEdit::singleline(&mut text).id(id)).request_focus();
                    ui.add_space(500.0);
                });
            });
        });
        out.drop_without_applying_deltas();
        next = sight.after(&ctx);
        asked += usize::from(next.is_some());
        (ctx.read_response(id).unwrap().rect, asked)
    };
    for _ in 0..5 {
        assert_eq!(frame(0.0, 0.0).1, 0, "it is in sight");
    }
    let mut last = (egui::Rect::NOTHING, 0);
    for _ in 0..10 {
        last = frame(300.0, 0.0);
    }
    assert!(last.0.bottom() <= 300.0 && last.0.top() >= 0.0, "{last:?}");
    assert_eq!(last.1, 1, "once");
    // Scrolled away by hand: it isn't brought back.
    for _ in 0..30 {
        last = frame(300.0, -30.0);
    }
    assert!(last.0.bottom() < 0.0, "{last:?}");
    assert_eq!(last.1, 1);
}

#[test]
fn the_first_swipe_after_the_start_scrolls() {
    let ctx = Context::default();
    let frame = |events: Vec<Event>| {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 300.0));
        let input = egui::RawInput { focused: true, screen_rect: Some(screen), events, ..Default::default() };
        let mut offset = 0.0;
        let out = ctx.run_ui(input, |ui| {
            offset = egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| ui.add_space(2000.0)).state.clamped_offset().y;
        });
        out.drop_without_applying_deltas();
        offset
    };
    frame(vec![crate::keys::there_is_a_touch_screen()]);
    assert!(!ctx.input(|i| i.any_touches()), "no finger is there yet");
    frame(vec![]);
    frame(vec![]);
    // As `egui-winit` has it: the finger and the button that it stands for in one frame.
    let touch = |phase, pos| Event::Touch { device_id: egui::TouchDeviceId(7), id: egui::TouchId(0), phase, pos, force: None };
    let at = |y| egui::pos2(100.0, y);
    let down = Event::PointerButton { pos: at(200.0), button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE };
    frame(vec![touch(egui::TouchPhase::Start, at(200.0)), Event::PointerMoved(at(200.0)), down]);
    let mut offset = 0.0;
    for y in [180.0, 160.0, 140.0, 120.0] {
        offset = frame(vec![touch(egui::TouchPhase::Move, at(y)), Event::PointerMoved(at(y))]);
    }
    assert!(offset > 50.0, "{offset}");
}
