//! The first key after a component got the focus is the component's, as every later one is (0103).
//! egui reads the keys before anything is drawn, and knows only from the second frame on which ones
//! a widget wants: an arrow moved the focus to a neighbour, Escape dropped it.
//!
//! Every component of the bench stands between plain egui buttons. Whatever way it gets the focus,
//! and however soon the key comes, all must end as if the key had come much later.
//! `Harness::key_press` and `User` would run frames in between, so the tests put the events in themselves.

mod bench_scene;

use std::sync::Arc;
use std::time::{Duration, Instant};

use bench_scene::*;
use bisque_ui::{Button, Checkbox, Combobox, Dialog, ListBox, MenuButton, MenuParts, Select, Slider, Toolbar};
use egui::accesskit::{Action, ActionRequest, TreeId};
use egui::{Context, Event, Id, Key, LayerId, Modifiers, PointerButton, RawInput, Vec2};
use egui_kittest::kittest::NodeT;
use egui_kittest::Harness;

const KEYS: [Key; 5] = [Key::ArrowDown, Key::ArrowUp, Key::ArrowRight, Key::ArrowLeft, Key::Escape];

/// How a component gets the focus.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    ScreenReader,
    Tab,
    ShiftTab,
    Click,
    /// The app asks for it while it draws.
    App,
    /// The app asks for it between two frames.
    Between,
    /// It appears with the focus.
    New,
}

fn key(key: Key, modifiers: Modifiers, pressed: bool) -> Event {
    Event::Key { key, physical_key: None, pressed, repeat: false, modifiers }
}

fn down(k: Key) -> Event {
    key(k, Modifiers::NONE, true)
}

fn at_focus(id: Id) -> Event {
    Event::AccessKitActionRequest(ActionRequest { action: Action::Focus, target_node: id.accesskit_id(), target_tree: TreeId::ROOT, data: None })
}

fn click(at: egui::Pos2) -> [Event; 2] {
    [true, false].map(|pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE })
}

/// One frame with these events.
fn send<S>(h: &mut Harness<'_, S>, events: &[Event]) {
    h.input_mut().events.extend_from_slice(events);
    h.step();
}

/// The key goes down in one frame and up in the next.
fn press<S>(h: &mut Harness<'_, S>, k: Key) {
    send(h, &[down(k)]);
    send(h, &[key(k, Modifiers::NONE, false)]);
}

fn focused(ctx: &Context) -> Option<Id> {
    ctx.memory(|m| m.focused())
}

fn focus(ctx: &Context, id: Id) {
    ctx.memory_mut(|m| m.request_focus(id));
}

/// What Tab stops at on the page, in order.
fn stops(ctx: &Context) -> Vec<Id> {
    let on_page = |w: &&egui::WidgetRect| w.enabled && w.visible && w.sense.is_focusable();
    ctx.viewport(|v| v.prev_pass.widgets.get_layer(LayerId::background()).filter(on_page).map(|w| w.id).collect())
}

/// A component among plain buttons: "above", "left", its own stops, "right", "below".
struct Page {
    h: Harness<'static, V>,
    stops: Vec<Id>,
}

impl Page {
    fn new(what: &'static str, room: Room, twice: bool) -> Self {
        let mut h = harness(what, room);
        if twice {
            h.ctx.on_begin_pass("twice", Arc::new(|ui: &mut egui::Ui| ui.ctx().request_discard("every frame is laid out twice")));
        }
        h.run_steps(3);
        let stops = stops(&h.ctx);
        Self { h, stops }
    }

    /// Its own stops, by their place in `stops`.
    fn own(&self) -> std::ops::Range<usize> {
        2..self.stops.len() - 2
    }

    fn is_plain(&self, i: usize) -> bool {
        !self.own().contains(&i) || is_tab_panel(self.h.state().what, i, self.stops.len())
    }

    /// Give stop `i` the focus, and send `with` right behind it, in the same frame.
    fn give(&mut self, way: Way, i: usize, with: &[Event]) {
        let id = self.stops[i];
        let from = match way {
            Way::Tab => i - 1,
            Way::ShiftTab => i + 1,
            _ => 0,
        };
        let h = &mut self.h;
        if way == Way::New {
            h.state_mut().shown = false;
        }
        focus(&h.ctx, self.stops[from]);
        h.run_steps(3);
        let mut events = vec![];
        match way {
            Way::ScreenReader => events.push(at_focus(id)),
            Way::Tab => events.push(down(Key::Tab)),
            Way::ShiftTab => events.push(key(Key::Tab, Modifiers::SHIFT, true)),
            Way::Click => {
                let at = h.ctx.viewport(|v| v.prev_pass.widgets.get(id).unwrap().rect.center());
                send(h, &[Event::PointerMoved(at)]);
                events.extend(click(at));
            }
            Way::App => h.state_mut().focus = Some(id),
            Way::New => (h.state_mut().focus, h.state_mut().shown) = (Some(id), true),
            Way::Between => {
                focus(&h.ctx, id);
                if with.is_empty() {
                    return;
                }
            }
        }
        events.extend_from_slice(with);
        send(h, &events);
    }

    /// Where the focus is.
    fn place(&self) -> String {
        let Some(id) = focused(&self.h.ctx) else { return "nothing".into() };
        match self.stops.iter().position(|s| *s == id) {
            Some(i) if self.own().contains(&i) => format!("its stop {}", i - 1),
            Some(0) => "above".into(),
            Some(1) => "left".into(),
            Some(i) if i + 1 == self.stops.len() => "below".into(),
            Some(_) => "right".into(),
            None => format!("{id:?}"),
        }
    }

    /// All there is to tell: the focus, and the tree a screen reader gets.
    fn all(&self) -> (String, String) {
        let mut tree = bisque_test::tree(&self.h.root().accesskit_node());
        if self.h.state().what == "grid" {
            // Who comes into a grid hears the row and the column, who moves in it only what is new. With the
            // first key both happen at once, and nothing was heard before.
            tree = tree.lines().map(|l| l.split(" description=").next().unwrap_or(l)).collect::<Vec<_>>().join("\n");
        }
        (self.place(), tree)
    }
}

/// The panel of [`bisque_ui::Tabs`] wants no keys: arrows and Escape are egui's there.
fn is_tab_panel(what: &str, i: usize, stops: usize) -> bool {
    what == "tabs" && i + 3 == stops
}

fn table(name: &str, room: Room, twice: bool, ways: &[Way], keys: &[Key]) {
    let mut problems = vec![];
    let mut without = vec![];
    let mut checked = 0;
    for what in ALL {
        let own = Page::new(what, room, twice).own();
        if own.is_empty() {
            without.push(what);
        }
        for (i, way) in own.flat_map(|i| ways.iter().map(move |w| (i, *w))) {
            let given = |with: &[Event]| {
                let mut p = Page::new(what, room, twice);
                p.give(way, i, with);
                p
            };
            if way == Way::Click
                && [("tabs", 3), ("scroll", 2), ("select", 2), ("select search", 2), ("date picker", 5), ("date range picker", 8)].contains(&(what, i))
            {
                // A tab's panel takes no click. A scroll area takes the focus while the button is down: not here,
                // where it goes up in the same frame. A Select or a date picker opens, and what is in it has the focus.
                continue;
            }
            let mut alone = given(&[]);
            alone.h.run_steps(5);
            let alone = alone.place();
            if alone != format!("its stop {}", i - 1) {
                problems.push(format!("{what}, stop {}, {way:?}: the focus went to {alone}", i - 1));
                continue;
            }
            for &k in keys {
                let case = format!("{what}, stop {}, {way:?}, {k:?}", i - 1);
                let after = |gap: usize| {
                    let mut p = given(&[]);
                    p.h.run_steps(gap);
                    press(&mut p.h, k);
                    p.h.run_steps(4);
                    p
                };
                let later = after(5);
                let want = later.all();
                let plain = later.is_plain(i);
                if !plain && ["above", "left", "right", "below"].contains(&want.0.as_str()) {
                    problems.push(format!("{case}: even much later the focus goes to {}", want.0));
                }
                for gap in [0, 1] {
                    let got = after(gap).all();
                    checked += 1;
                    if got.0 != want.0 {
                        problems.push(format!("{case}, after {gap} frames: the focus is on {}, not {}", got.0, want.0));
                    } else if got.1 != want.1 {
                        problems.push(format!("{case}, after {gap} frames:\n{}not\n{}", got.1, want.1));
                    }
                }
                // In the very same frame. From a plain widget the last of two keys counts in egui: a Tab before
                // it is lost, and that isn't changed.
                let from_plain = (way == Way::Tab && later.is_plain(i - 1)) || (way == Way::ShiftTab && later.is_plain(i + 1));
                if plain || from_plain {
                    continue;
                }
                let mut same = given(&[down(k)]);
                send(&mut same.h, &[key(k, Modifiers::NONE, false)]);
                same.h.run_steps(4);
                let got = same.place();
                checked += 1;
                // (Some hear the key in that frame already, some don't.)
                if got != want.0 && got != alone {
                    problems.push(format!("{case}, in the same frame: the focus is on {got}, not {} or {alone}", want.0));
                }
            }
        }
    }
    assert_eq!(without, ["separator", "meter", "progress", "color swatch", "drop target"], "no stop of their own");
    eprintln!("{name}: {checked} cases");
    assert!(checked > 60 * ways.len() * keys.len(), "{checked}");
    report(name, &problems);
}

#[test]
fn the_first_key_after_a_screen_reader_gave_the_focus() {
    table("screen reader", Room::Among, false, &[Way::ScreenReader], &KEYS);
}

#[test]
fn the_first_key_after_tab() {
    table("tab", Room::Among, false, &[Way::Tab], &KEYS);
}

#[test]
fn the_first_key_after_shift_tab() {
    table("shift+tab", Room::Among, false, &[Way::ShiftTab], &KEYS);
}

#[test]
fn the_first_key_after_a_click() {
    table("click", Room::Among, false, &[Way::Click], &KEYS);
}

#[test]
fn the_first_key_after_the_app_asked() {
    table("app", Room::Among, false, &[Way::App], &KEYS);
}

#[test]
fn the_first_key_after_the_app_asked_between_frames() {
    table("between", Room::Among, false, &[Way::Between], &KEYS);
}

#[test]
fn the_first_key_of_one_that_appears_with_the_focus() {
    table("new", Room::Among, false, &[Way::New], &KEYS);
}

#[test]
fn the_first_key_right_to_left() {
    table("right to left", Room::AmongRtl, false, &[Way::ScreenReader, Way::Tab], &[Key::ArrowRight, Key::ArrowLeft]);
}

#[test]
fn the_first_key_when_every_frame_is_laid_out_twice() {
    table("twice", Room::Among, true, &[Way::ScreenReader, Way::ShiftTab, Way::New], &[Key::ArrowDown, Key::Escape]);
}

/// Popups move the focus themselves, some frames after the key that opens them.
#[test]
fn a_key_at_any_moment_while_a_popup_opens_or_closes() {
    let mut problems = vec![];
    for what in ["menu", "menubar", "select", "select search", "combobox", "combobox clearable", "autocomplete"] {
        for open_by in [Some(Key::Enter), Some(Key::ArrowDown), None] {
            for (closing, k, gap) in [false, true].into_iter().flat_map(|c| KEYS.into_iter().flat_map(move |k| (0..6).map(move |g| (c, k, g)))) {
                let mut p = Page::new(what, Room::Among, false);
                let trigger = p.own().start;
                match open_by {
                    Some(open) => {
                        focus(&p.h.ctx, p.stops[trigger]);
                        p.h.run_steps(3);
                        press(&mut p.h, open);
                    }
                    None => p.give(Way::Click, trigger, &[]),
                }
                if closing {
                    p.h.run_steps(6);
                    send(&mut p.h, &[down(Key::Escape)]);
                }
                p.h.run_steps(gap);
                press(&mut p.h, k);
                p.h.run_steps(6);
                let at = p.place();
                if ["above", "left", "right", "below", "nothing"].contains(&at.as_str()) {
                    let when = if closing { "closing" } else { "opening" };
                    problems.push(format!("{what}, opened by {open_by:?}, {k:?} {gap} frames into {when}: the focus is on {at}"));
                }
            }
        }
    }
    report("popups", &problems);
}

/// A dialog takes the focus when it opens and gives it back when it closes, with plain widgets all around.
#[test]
fn a_key_at_any_moment_while_a_dialog_opens_or_closes() {
    struct S {
        open: bool,
        modal: bool,
        ids: [Option<Id>; 2],
    }
    let scene = |ui: &mut egui::Ui, s: &mut S| {
        _ = ui.button("above");
        let trigger = Button::new("Open").show(ui, |ui, _| ui.label("Open"));
        s.ids[0] = Some(trigger.response.id);
        _ = ui.button("below");
        s.open |= trigger.pressed.is_some();
        let dialog = if s.modal { Dialog::new("d", &mut s.open) } else { Dialog::popover("p", &mut s.open).trigger(&trigger.response) };
        let ids = &mut s.ids;
        dialog.label("Dialog").animation(0.0).show(&ui.ctx().clone(), |ui, _| {
            ids[1] = Some(Button::new("In").show(ui, |ui, _| ui.label("In")).response.id);
            _ = ui.button("next");
        });
    };
    let mut problems = vec![];
    for (modal, closing) in [(true, false), (true, true), (false, false), (false, true)] {
        for (k, gap) in KEYS[..4].iter().flat_map(|k| (0..6).map(move |g| (*k, g))) {
            let mut h = Harness::builder().with_size(egui::vec2(300.0, 300.0)).build_ui_state(scene, S { open: false, modal, ids: [None; 2] });
            bisque_ui::install(&h.ctx);
            h.run_steps(2);
            focus(&h.ctx, h.state().ids[0].unwrap());
            h.run_steps(3);
            press(&mut h, Key::Enter);
            if closing {
                h.run_steps(6);
                assert_eq!(focused(&h.ctx), h.state().ids[1], "modal: {modal}");
                send(&mut h, &[down(Key::Escape)]);
            }
            h.run_steps(gap);
            press(&mut h, k);
            h.run_steps(6);
            assert_eq!(h.state().open, !closing);
            let want = h.state().ids[usize::from(!closing)];
            if focused(&h.ctx) != want {
                problems.push(format!("modal: {modal}, closing: {closing}, {k:?} after {gap} frames"));
            }
        }
    }
    report("dialogs", &problems);
}

/// A menu or Select that opens in its search field, above items that an arrow of egui's would go to.
#[test]
fn the_first_key_in_a_search_field_that_just_opened() {
    let scene = |ui: &mut egui::Ui, one: &mut Option<usize>| {
        let items = items(5);
        _ = ui.button("above");
        MenuButton::new("Menu").show(
            ui,
            |ui, _| {
                ui.label("Menu");
            },
            |ui, m| {
                let rows = |ui: &mut egui::Ui, m: &mut MenuParts| {
                    for i in items.items() {
                        m.item(ui, &i.label, false, |ui, _| ui.label(&i.label));
                    }
                };
                m.search(ui, |ui, edit| ui.add(edit.desired_width(110.0)), rows);
            },
        );
        let select = Select::single("Select", &items, one).search(|ui, edit| ui.add(edit));
        select.show(
            ui,
            |ui, _| {
                ui.label("Select");
            },
            |ui, i, _| {
                ui.label(&i.label);
            },
        );
        _ = ui.button("below");
    };
    let mut problems = vec![];
    for (what, i) in [("menu", 1), ("select", 2)] {
        for k in KEYS {
            let mut h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).build_ui_state(scene, None);
            bisque_ui::install(&h.ctx);
            h.run_steps(3);
            let page = stops(&h.ctx);
            assert_eq!(page.len(), 4);
            focus(&h.ctx, page[i]);
            h.run_steps(3);
            press(&mut h, Key::Enter);
            let mut frames = 0;
            while focused(&h.ctx).is_none_or(|f| page.contains(&f)) {
                h.step();
                frames += 1;
                assert!(frames < 10, "{what} doesn't open");
            }
            let field = focused(&h.ctx);
            press(&mut h, k);
            h.run_steps(6);
            let want = if k == Key::Escape { Some(page[i]) } else { field };
            if focused(&h.ctx) != want {
                problems.push(format!("{what}, {k:?}: {:?}, not {want:?}", focused(&h.ctx)));
            }
        }
    }
    report("search fields", &problems);
}

/// It appears with the focus, which the app gave it before it was ever drawn, and Escape comes with that.
#[test]
fn escape_in_the_first_frame_of_a_new_one() {
    for on in [false, true] {
        let mut p = Page::new("button", Room::Among, false);
        let (above, button) = (p.stops[0], p.stops[2]);
        p.h.state_mut().shown = false;
        focus(&p.h.ctx, above);
        p.h.run_steps(3);
        focus(&p.h.ctx, button);
        p.h.state_mut().shown = true;
        // The app may have moved the focus on while it draws: that counts.
        p.h.state_mut().focus = on.then_some(above);
        send(&mut p.h, &[down(Key::Escape)]);
        p.h.run_steps(4);
        assert_eq!(p.place(), if on { "above" } else { "its stop 1" });
    }
}

#[test]
fn several_keys_in_one_frame_count_as_in_egui() {
    let (tab, back) = (down(Key::Tab), key(Key::Tab, Modifiers::SHIFT, true));
    let at = |what: &'static str, events: &[Event]| {
        let mut p = Page::new(what, Room::Among, false);
        let stop = p.stops[2];
        focus(&p.h.ctx, stop);
        p.h.run_steps(3);
        send(&mut p.h, events);
        p.h.run_steps(4);
        p.place()
    };
    // The last one counts.
    assert_eq!(at("button", &[tab.clone(), back.clone()]), "left");
    assert_eq!(at("button", &[back, tab.clone()]), "right");
    // Escape with Shift is none, also where a component lets Escape go.
    let escape = key(Key::Escape, Modifiers::SHIFT, true);
    assert_eq!(at("number", &[tab.clone(), escape]), at("number", &[tab]));
}

#[test]
fn a_screen_readers_focus_wins_over_a_tab() {
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        let mut p = Page::new("button", Room::Among, false);
        p.give(Way::ScreenReader, 2, &[key(Key::Tab, modifiers, true)]);
        p.h.run_steps(4);
        assert_eq!(p.place(), "its stop 1", "{modifiers:?}");
    }
}

/// xorshift64*
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % n
    }
}

/// Plain egui widgets behave to the frame as without Bisque, whatever comes, also many keys at once.
#[test]
fn plain_widgets_move_the_focus_as_egui_does() {
    #[derive(Default)]
    struct S {
        bisque: bool,
        on: bool,
        text: String,
        value: f32,
    }
    let scene = |ui: &mut egui::Ui, s: &mut S| {
        for row in 0..3 {
            ui.horizontal(|ui| {
                for column in 0..3 {
                    _ = ui.button(format!("{row} {column}"));
                }
            });
        }
        ui.checkbox(&mut s.on, "On");
        ui.text_edit_singleline(&mut s.text);
        ui.add(egui::Slider::new(&mut s.value, 0.0..=9.0));
        _ = ui.button("last");
        if s.bisque {
            // Something that asks for keys, and can't have the focus.
            Button::new("Off").disabled(true).show(ui, |ui, _| ui.label("Off"));
        }
    };
    let mut moved = 0;
    for seed in 1..=8 {
        let mut hs = [false, true].map(|bisque| {
            let h = Harness::builder().with_size(egui::vec2(400.0, 300.0)).with_accessibility_check(false).build_ui_state(scene, S { bisque, ..S::default() });
            if bisque {
                bisque_ui::install(&h.ctx);
            }
            h
        });
        let ids = stops(&hs[0].ctx);
        assert_eq!(ids, stops(&hs[1].ctx));
        assert_eq!(ids.len(), 14);
        let mut rng = Rng(seed * 7919);
        let mut last = None;
        for step in 0..600 {
            let mut events = vec![];
            for _ in 0..[0, 1, 1, 1, 2, 3][rng.below(6)] {
                match rng.below(14) {
                    n @ 0..=4 => events.push(down(KEYS[n])),
                    n @ 5..=7 => events.push(down(KEYS[n - 4])),
                    8 => events.push(key(KEYS[rng.below(5)], Modifiers::SHIFT, true)),
                    9 | 10 => events.push(down(Key::Tab)),
                    11 => events.push(key(Key::Tab, Modifiers::SHIFT, true)),
                    12 => events.push(at_focus(ids[rng.below(ids.len())])),
                    _ => {
                        let at = hs[0].ctx.viewport(|v| v.prev_pass.widgets.get(ids[rng.below(ids.len())]).unwrap().rect.center());
                        events.push(Event::PointerMoved(at));
                        events.extend(click(at));
                    }
                }
            }
            hs.iter_mut().for_each(|h| send(h, &events));
            let [without, with] = hs.each_ref().map(|h| focused(&h.ctx));
            assert_eq!(without, with, "seed {seed}, step {step}: {events:?}");
            moved += usize::from(with != last);
            last = with;
        }
    }
    assert!(moved > 1500, "the focus moved {moved} times");
}

/// Everything at random on one page: no arrow and no Escape takes the focus out of a component.
#[test]
fn no_arrow_ever_leaves_a_component() {
    #[derive(Default)]
    struct S {
        on: bool,
        numbers: Vec<f64>,
        one: Option<usize>,
        fruit: Option<usize>,
    }
    let scene = |ui: &mut egui::Ui, s: &mut S| {
        let items = items(5);
        _ = ui.button("plain 1");
        Button::new("B").show(ui, |ui, _| ui.label("B"));
        Checkbox::new(&mut s.on, "C").show(ui, |ui, _| ui.label("C"));
        _ = ui.button("plain 2");
        Slider::new("S", &mut s.numbers).show(ui, Vec2::new(100.0, 20.0), |_, _| {});
        ListBox::single("List", &items, &mut s.one).show(ui, |ui, i, _| {
            ui.label(&i.label);
        });
        _ = ui.button("plain 3");
        Toolbar::new("Bar").show(ui, |ui| {
            for name in ["T1", "T2"] {
                Button::new(name).show(ui, |ui, _| ui.label(name));
            }
        });
        Combobox::new("Combo", items.items(), &mut s.fruit).show(ui, &mut bisque_ui::wireframe::Wireframe);
        _ = ui.button("plain 4");
    };
    let mut held = 0;
    for seed in 1..=12 {
        let mut h = Harness::builder().with_size(egui::vec2(400.0, 500.0)).build_ui_state(scene, S { numbers: vec![5.0], ..S::default() });
        bisque_ui::install(&h.ctx);
        h.run_steps(3);
        let ids = stops(&h.ctx);
        assert_eq!(ids.len(), 10);
        let plain = [ids[0], ids[3], ids[6], ids[9]];
        let mut rng = Rng(seed * 104_729);
        let mut back = false;
        for step in 0..500 {
            let before = focused(&h.ctx);
            let mut events = vec![];
            let moving = rng.below(3) == 0;
            if moving {
                match rng.below(4) {
                    0 => events.push(down(Key::Tab)),
                    1 => events.push(key(Key::Tab, Modifiers::SHIFT, true)),
                    2 => events.push(at_focus(ids[rng.below(ids.len())])),
                    _ => focus(&h.ctx, ids[rng.below(ids.len())]),
                }
            } else {
                events.extend((0..rng.below(3)).map(|_| down(KEYS[rng.below(5)])));
            }
            send(&mut h, &events);
            // (Shift+Tab arrives a frame later.)
            if let Some(id) = before.filter(|id| !moving && !back && !plain.contains(id)) {
                let now = focused(&h.ctx);
                assert!(now.is_some_and(|n| !plain.contains(&n)), "seed {seed}, step {step}: from {id:?} to {now:?} with {events:?}");
                held += usize::from(!events.is_empty());
            }
            back = moving && events.iter().any(|e| matches!(e, Event::Key { modifiers: Modifiers::SHIFT, .. }));
        }
    }
    assert!(held > 700, "only {held} keys");
}

/// The app sees the key as before: its events, and which keys are down.
#[test]
fn the_app_still_sees_the_first_key() {
    type Seen = Vec<(bool, bool, usize)>;
    for k in KEYS {
        for modifiers in [Modifiers::NONE, Modifiers::CTRL] {
            let mut h = Harness::new_ui_state(
                move |ui, seen: &mut Seen| {
                    _ = ui.button("above");
                    Button::new("B").show(ui, |ui, _| ui.label("B"));
                    seen.push(ui.input(|i| (i.key_down(k), i.events.iter().any(|e| *e == key(k, modifiers, true)), i.raw.events.len())));
                },
                Seen::new(),
            );
            bisque_ui::install(&h.ctx);
            h.run_steps(3);
            let button = stops(&h.ctx)[1];
            send(&mut h, &[at_focus(button)]);
            send(&mut h, &[key(k, modifiers, true)]);
            assert_eq!(h.state().last(), Some(&(true, true, 1)), "{k:?} {modifiers:?}");
            assert_eq!(focused(&h.ctx), Some(button), "{k:?} {modifiers:?}");
        }
    }
}

/// The first key costs no frame more than a later one, and then all is still.
#[test]
fn the_first_key_asks_for_no_more_frames() {
    let mut problems = vec![];
    for what in ALL {
        let i = 2;
        if Page::new(what, Room::Among, false).own().is_empty() {
            continue;
        }
        for k in [Key::ArrowDown, Key::Escape] {
            let frames = |gap: usize| {
                let mut p = Page::new(what, Room::Among, false);
                p.give(Way::ScreenReader, i, &[]);
                p.h.run_steps(gap);
                send(&mut p.h, &[down(k)]);
                p.h.run_ok()
            };
            let (first, later) = (frames(0), frames(8));
            if first.is_none() || first > later.map(|n| n + 1) {
                problems.push(format!("{what}, {k:?}: {first:?} frames, later {later:?}"));
            }
        }
    }
    report("frames", &problems);
}

/// Without `install` the plugin comes with the first component, in the middle of the first frame.
#[test]
fn the_first_key_of_all_without_install() {
    for k in KEYS {
        let ctx = Context::default();
        let mut id = None;
        let mut frame = |events: Vec<Event>, ask: bool| {
            let out = ctx.run_ui(RawInput { events, ..RawInput::default() }, |ui| {
                _ = ui.button("above");
                let r = Button::new("B").show(ui, |ui, _| ui.label("B")).response;
                if ask {
                    r.request_focus();
                }
                id = Some(r.id);
                _ = ui.button("below");
            });
            out.drop_without_applying_deltas();
        };
        frame(vec![], true);
        frame(vec![down(k)], false);
        frame(vec![], false);
        assert_eq!(focused(&ctx), id, "{k:?}");
    }
}

#[test]
fn speed_two_thousand_controls_with_a_key_in_every_frame() {
    let mut h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).build_ui_state(
        |ui, _: &mut ()| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for i in 0..2000 {
                    ui.push_id(i, |ui| Button::new("B").show(ui, |ui, _| ui.allocate_space(Vec2::new(40.0, 10.0))));
                }
            });
        },
        (),
    );
    bisque_ui::install(&h.ctx);
    h.run_steps(3);
    let first = stops(&h.ctx)[0];
    focus(&h.ctx, first);
    h.run_steps(3);
    let mut time = |events: &[Event]| {
        let start = Instant::now();
        for _ in 0..30 {
            send(&mut h, events);
        }
        start.elapsed() / 30
    };
    let (idle, keys) = (time(&[]), time(&[down(Key::ArrowDown)]));
    eprintln!("2000 controls: {idle:?} per frame, {keys:?} with an arrow key");
    assert_eq!(focused(&h.ctx), Some(first));
    assert!(keys < Duration::from_millis(150), "{keys:?} per frame");
    assert!(keys < idle * 2 + Duration::from_millis(2), "{keys:?} with a key, {idle:?} without");
}
