//! Stress tests: what real users do to controls. Fast repeated clicks (also several in one frame,
//! as happens when frames are slow), keys held down with auto-repeat, mashing, random input
//! storms, and time budgets with large lists. Nothing may panic, get stuck pressed, double fire,
//! or break the accessibility tree.
//!
//! Time budgets are generous (5–10× what we measure) so they catch regressions of an order of
//! magnitude, not machine noise. They run in the `fast` profile used by `cargo t`.

use bisque_ui::core::PointerType;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Button, ButtonState, Checkbox, Combobox, Item};
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use std::time::{Duration, Instant};

#[derive(Default)]
struct S {
    items: Vec<Item<usize>>,
    selected: Option<usize>,
    presses: Vec<PointerType>,
    press_count: usize,
    button: ButtonState,
    checked: bool,
    toggles: usize,
    cb_pressed: bool,
}

fn items(n: usize) -> Vec<Item<usize>> {
    (0..n).map(|i| Item::new(i, format!("Item {i:05}")).disabled(i % 97 == 50)).collect()
}

fn harness(n: usize) -> Harness<'static, S> {
    let mut h = Harness::new_ui_state(
        |ui, s: &mut S| {
            let out = Button::new("Save").show(ui, |ui, st| {
                egui::Frame::new().inner_margin(8).show(ui, |ui| ui.label("Save"));
                *st
            });
            s.button = out.inner;
            s.presses.extend(out.pressed);
            s.press_count += out.presses;
            let out = Checkbox::new(&mut s.checked, "Subscribe").show(ui, |ui, st| {
                ui.label("Subscribe");
                st.pressed
            });
            s.cb_pressed = out.inner;
            s.toggles += usize::from(out.toggled.is_some());
            Combobox::new("Item", &s.items, &mut s.selected).show(ui, &mut Wireframe);
        },
        S { items: items(n), ..S::default() },
    );
    h.set_size(egui::vec2(500.0, 500.0));
    h.run();
    h
}

fn lint(h: &Harness<'_, S>) {
    bisque_test::assert_accessible(&h.root().accesskit_node());
}

fn down(h: &Harness<'_, S>, pos: Pos2) {
    h.event(Event::PointerMoved(pos));
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
}

fn up(h: &Harness<'_, S>, pos: Pos2) {
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
}

/// Deliver `events` in one frame: `step` gives each queued event a frame of its own.
fn one_frame(h: &mut Harness<'_, S>, events: impl IntoIterator<Item = Event>) {
    h.input_mut().events.extend(events);
    h.step();
    h.run();
}

fn repeated(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE }
}

fn repeat(h: &Harness<'_, S>, key: Key) {
    h.event(Event::Key { key, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE });
}

fn save(h: &Harness<'_, S>) -> egui::Rect {
    h.get_by_role_and_label(Role::Button, "Save").rect()
}

fn input_focus(h: &mut Harness<'_, S>) {
    h.get_by_role(Role::EditableComboBox).focus();
    h.run();
}

fn active_index(h: &Harness<'_, S>) -> Option<usize> {
    let label = h.get_by_role(Role::EditableComboBox).accesskit_node().active_descendant()?.label()?;
    label.strip_prefix("Item ")?.parse().ok()
}

/// xorshift64*: deterministic, no dependency.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

// --- fast clicking -------------------------------------------------------------------------------

#[test]
fn two_hundred_fast_clicks_are_two_hundred_presses() {
    let mut h = harness(10);
    let at = save(&h).center();
    for _ in 0..200 {
        down(&h, at);
        h.step();
        up(&h, at);
        h.step();
    }
    h.run();
    assert_eq!(h.state().presses.len(), 200);
    assert!(!h.state().button.pressed);
    lint(&h);
}

#[test]
fn ten_clicks_inside_one_slow_frame_all_count() {
    // A slow frame (e.g. a big layout) delivers many events at once.
    let mut h = harness(10);
    let at = save(&h).center();
    down(&h, at);
    up(&h, at);
    h.run();
    let button = |pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    one_frame(&mut h, (0..20).map(|i| button(i % 2 == 0)));
    assert_eq!(h.state().press_count, 11);
}

#[test]
fn two_clicks_on_a_checkbox_in_one_slow_frame_cancel_out() {
    let mut h = harness(10);
    let at = h.get_by_role(Role::CheckBox).rect().center();
    down(&h, at);
    up(&h, at);
    h.run();
    let button = |pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    one_frame(&mut h, [true, false, true, false].map(button));
    assert_eq!((h.state().checked, h.state().toggles), (true, 1), "still checked");
    one_frame(&mut h, [true, false, true, false, true, false].map(button));
    assert_eq!((h.state().checked, h.state().toggles), (false, 2));
}

#[test]
fn clicks_in_one_slow_frame_on_a_switch_and_a_disclosure() {
    use bisque_ui::{Disclosure, Switch};
    let mut h = Harness::new_ui_state(
        |ui, (on, open): &mut (bool, bool)| {
            Switch::new(on, "Wi-Fi").show(ui, |ui, _| ui.label("Wi-Fi"));
            Disclosure::new("More", open).trigger(ui, |ui, _| drop(ui.label("More"))).panel(ui, |ui| drop(ui.label("Text")));
        },
        (false, false),
    );
    bisque_ui::install(&h.ctx);
    h.run();
    for name in ["Wi-Fi", "More"] {
        let at = h.get_all_by_label(name).find(|n| matches!(n.accesskit_node().role(), Role::Switch | Role::Button)).unwrap().rect().center();
        h.event(Event::PointerMoved(at));
        h.run();
        let mut clicks = |n: usize| {
            for i in 0..2 * n {
                h.input_mut().events.push(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: i % 2 == 0, modifiers: Modifiers::NONE });
            }
            h.step();
            h.run();
            if name == "Wi-Fi" {
                h.state().0
            } else {
                h.state().1
            }
        };
        assert_eq!([clicks(1), clicks(2), clicks(3)], [true, true, false], "{name}");
    }
}

#[test]
fn fast_clicks_on_a_checkbox_toggle_every_time() {
    let mut h = harness(10);
    let at = h.get_by_role(Role::CheckBox).rect().center();
    for _ in 0..101 {
        down(&h, at);
        h.step();
        up(&h, at);
        h.step();
    }
    h.run();
    assert_eq!(h.state().toggles, 101);
    assert!(h.state().checked, "odd number of toggles");
    assert!(!h.state().cb_pressed);
}

// --- held keys ------------------------------------------------------------------------------------

#[test]
fn holding_space_for_a_long_time_is_one_press() {
    let mut h = harness(10);
    h.key_press(Key::Tab);
    h.run();
    h.key_down(Key::Space);
    h.step();
    for _ in 0..300 {
        repeat(&h, Key::Space);
        h.step();
    }
    assert!(h.state().presses.is_empty());
    h.key_up(Key::Space);
    h.run();
    assert_eq!(h.state().presses, [PointerType::Keyboard]);
}

#[test]
fn holding_enter_does_not_machine_gun_the_button() {
    let mut h = harness(10);
    h.key_press(Key::Tab);
    h.run();
    h.key_down(Key::Enter);
    for _ in 0..100 {
        repeat(&h, Key::Enter);
    }
    h.step();
    h.key_up(Key::Enter);
    h.run();
    assert_eq!(h.state().presses.len(), 1);
}

#[test]
fn holding_arrow_down_walks_the_list_frame_by_frame() {
    let mut h = harness(1000);
    input_focus(&mut h);
    h.key_down(Key::ArrowDown);
    h.step();
    for _ in 0..250 {
        repeat(&h, Key::ArrowDown);
        h.step();
    }
    h.key_up(Key::ArrowDown);
    h.run();
    lint(&h);
    let at = active_index(&h).expect("a highlight");
    // 1 press + 250 repeats; disabled items are skipped (one every 97, at 50, 147, 244).
    assert_eq!(at, 253, "each repeat moves one step");
    let option = h.get_by_role_and_label(Role::ListBoxOption, &format!("Item {at:05}")).rect();
    let list = h.get_by_role(Role::ListBox).rect();
    assert!(option.min.y >= list.min.y - 0.5 && option.max.y <= list.max.y + 0.5, "kept in view");
}

#[test]
fn many_repeats_in_one_frame_all_count() {
    let mut h = harness(1000);
    input_focus(&mut h);
    h.key_down(Key::ArrowDown);
    one_frame(&mut h, (0..40).map(|_| repeated(Key::ArrowDown)));
    assert_eq!(active_index(&h), Some(40));
    one_frame(&mut h, (0..1000).map(|_| repeated(Key::ArrowDown)));
    assert_eq!(active_index(&h), Some(999), "stops at the end (no wrap), never past it");
    one_frame(&mut h, (0..2000).map(|_| repeated(Key::ArrowUp)));
    assert_eq!(active_index(&h), Some(0));
    lint(&h);
}

#[test]
fn page_down_mashing_stays_in_range() {
    let mut h = harness(1000);
    input_focus(&mut h);
    h.key_press(Key::ArrowDown);
    h.run();
    for _ in 0..200 {
        h.key_press(Key::PageDown);
    }
    h.run();
    assert_eq!(active_index(&h), Some(999));
}

// --- typing and toggling fast ------------------------------------------------------------------------

#[test]
fn fast_typing_and_deleting_keeps_the_list_consistent() {
    let mut h = harness(1000);
    input_focus(&mut h);
    let mut rng = Rng(7);
    for _ in 0..400 {
        if rng.below(3) == 0 {
            h.key_press(Key::Backspace);
        } else {
            let c = b"0123456789 Item"[rng.below(15) as usize] as char;
            h.event(Event::Text(c.to_string()));
        }
        if rng.below(4) == 0 {
            h.step();
        }
    }
    h.run();
    lint(&h);
    let text = h.get_by_role(Role::EditableComboBox).value().unwrap_or_default();
    let shown = h
        .get_by_role(Role::ListBox)
        .accesskit_node()
        .children()
        .find(|n| n.role() == Role::ListBoxOption)
        .and_then(|n| bisque_test::set_position(&n))
        .map_or(0, |p| p.1);
    let expected = items(1000).iter().filter(|i| bisque_ui::core::collection::contains_words(&i.label, &text)).count();
    assert_eq!(shown, expected, "set size for {text:?} (rows are virtualized)");
}

#[test]
fn opening_and_closing_spam_settles_cleanly() {
    let mut h = harness(200);
    input_focus(&mut h);
    let mut rng = Rng(11);
    for _ in 0..600 {
        match rng.below(4) {
            0 => h.key_press_modifiers(Modifiers::ALT, Key::ArrowDown),
            1 => h.key_press_modifiers(Modifiers::ALT, Key::ArrowUp),
            2 => h.key_press(Key::Escape),
            _ => h.key_press(Key::ArrowDown),
        }
        if rng.below(3) == 0 {
            h.step();
        }
    }
    h.run();
    lint(&h);
    h.key_press(Key::Escape);
    h.key_press(Key::Escape);
    h.run();
    let expanded = h.get_by_role(Role::EditableComboBox).accesskit_node().data().is_expanded();
    assert_eq!(expanded, Some(false));
}

// --- random storm ---------------------------------------------------------------------------------

#[test]
fn random_input_storm_never_panics_sticks_or_breaks_the_tree() {
    for seed in [1u64, 2, 3, 4, 5] {
        let mut h = harness(300);
        let mut rng = Rng(seed * 0x9E37_79B9_7F4A_7C15);
        let keys = [Key::Space, Key::Enter, Key::Tab, Key::Escape, Key::ArrowDown, Key::ArrowUp, Key::PageDown, Key::Home, Key::Backspace];
        let mut held: Vec<Key> = Vec::new();
        let mut pointer_down = false;
        for frame in 0..1500 {
            for _ in 0..rng.below(4) {
                let pos = Pos2::new(rng.below(500) as f32, rng.below(500) as f32);
                match rng.below(10) {
                    0 | 1 => h.event(Event::PointerMoved(pos)),
                    2 => {
                        h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: !pointer_down, modifiers: Modifiers::NONE });
                        pointer_down = !pointer_down;
                    }
                    3 | 4 => {
                        let k = keys[rng.below(keys.len() as u64) as usize];
                        if let Some(i) = held.iter().position(|&x| x == k) {
                            held.remove(i);
                            h.key_up(k);
                        } else {
                            held.push(k);
                            h.key_down(k);
                        }
                    }
                    5 => {
                        if let Some(&k) = held.last() {
                            repeat(&h, k);
                        }
                    }
                    6 => h.event(Event::Text(["a", "I", "1", " ", "0"][rng.below(5) as usize].into())),
                    7 => h.event(Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Line,
                        delta: egui::vec2(0.0, rng.below(7) as f32 - 3.0),
                        modifiers: Modifiers::NONE,
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Wheel,
                    }),
                    8 => h.event(Event::WindowFocused(rng.below(2) == 0)),
                    _ => h.event(Event::PointerGone),
                }
            }
            h.step();
            if frame % 100 == 0 {
                lint(&h);
            }
        }
        // Let go of everything: nothing may stay pressed.
        for k in held.drain(..) {
            h.key_up(k);
        }
        if pointer_down {
            up(&h, Pos2::new(499.0, 499.0));
        }
        h.event(Event::PointerGone);
        h.run();
        lint(&h);
        assert!(!h.state().button.pressed, "seed {seed}: button stuck pressed");
        assert!(!h.state().cb_pressed, "seed {seed}: checkbox stuck pressed");
    }
}

// --- time budgets ---------------------------------------------------------------------------------

fn time_frames(h: &mut Harness<'_, S>, frames: usize, mut each: impl FnMut(&mut Harness<'_, S>)) -> Duration {
    let start = Instant::now();
    for _ in 0..frames {
        each(h);
        h.step();
    }
    start.elapsed() / frames as u32
}

#[test]
fn speed_a_frame_with_an_open_ten_thousand_item_list_stays_fast() {
    let mut h = harness(10_000);
    input_focus(&mut h);
    h.key_press(Key::ArrowDown);
    h.run();
    let per_frame = time_frames(&mut h, 30, |h| repeat(h, Key::ArrowDown));
    eprintln!("open 10k list, arrow held: {per_frame:?} per frame");
    // The list is virtualized: ~0.4 ms measured, 50 ms before (every row laid out).
    assert!(per_frame < Duration::from_millis(8), "{per_frame:?} per frame");
}

#[test]
fn speed_typing_into_a_ten_thousand_item_list_stays_fast() {
    let mut h = harness(10_000);
    input_focus(&mut h);
    let per_frame = time_frames(&mut h, 30, |h| h.event(Event::Text("1".into())));
    eprintln!("typing over 10k items: {per_frame:?} per frame");
    assert!(per_frame < Duration::from_millis(40), "{per_frame:?} per frame");
}

/// Ten thousand options in 100 sections, multiple selection, none or all of them chosen.
#[test]
fn speed_a_multiple_combobox_with_ten_thousand_options_in_sections_stays_fast() {
    use bisque_ui::core::{Collection, Selection};
    for all in [false, true] {
        let part = |n: usize| (n * 100..n * 100 + 100).map(|i| Item::new(i, format!("Item {i}"))).collect::<Vec<_>>();
        let items = Collection::with_sections((0..100).map(|n| (format!("Part {n}"), part(n))));
        let chosen = if all { Selection::from_keys(0..10_000) } else { Selection::new() };
        let mut h = Harness::builder()
            .with_size(egui::vec2(400.0, 400.0))
            .build_ui_state(move |ui, chosen: &mut Selection<usize>| drop(Combobox::multiple("Items", &items, chosen).show(ui, &mut Wireframe)), chosen);
        bisque_ui::install(&h.ctx);
        h.run();
        h.get_by_role(Role::EditableComboBox).focus();
        h.run();
        h.key_press(Key::ArrowDown);
        h.run();
        let timed = |h: &mut Harness<'_, Selection<usize>>, input: fn(&Harness<'_, Selection<usize>>)| {
            let start = Instant::now();
            for _ in 0..30 {
                input(h);
                h.step();
            }
            start.elapsed() / 30
        };
        let moving = timed(&mut h, |h| h.key_press(Key::ArrowDown));
        let typing = timed(&mut h, |h| h.event(Event::Text("1".into())));
        eprintln!("10k in sections, all chosen: {all}: {moving:?} per frame moving, {typing:?} typing");
        assert!(moving < Duration::from_millis(8), "all chosen: {all}: {moving:?} per frame");
        assert!(typing < Duration::from_millis(40), "all chosen: {all}: {typing:?} per frame");
    }
}

#[test]
fn speed_an_autocomplete_over_ten_thousand_suggestions_stays_fast() {
    let items = items(10_000);
    let mut h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).build_ui_state(
        move |ui, text: &mut String| drop(bisque_ui::Autocomplete::new("Items", &items, text).inline(true).show(ui, &mut Wireframe)),
        String::new(),
    );
    bisque_ui::install(&h.ctx);
    h.run();
    h.get_by_role(Role::EditableComboBox).focus();
    h.run();
    let mut timed = |event: fn(&Harness<'_, String>)| {
        let start = Instant::now();
        for _ in 0..30 {
            event(&h);
            h.step();
        }
        start.elapsed() / 30
    };
    let moving = timed(|h| h.key_press(Key::ArrowDown));
    let typing = timed(|h| h.event(Event::Text("1".into())));
    eprintln!("autocomplete over 10k: {moving:?} per frame moving, {typing:?} typing");
    assert!(moving < Duration::from_millis(8), "{moving:?} per frame");
    assert!(typing < Duration::from_millis(40), "{typing:?} per frame");
}

#[test]
fn speed_scrolling_ten_thousand_rows_stays_fast() {
    use bisque_ui::ScrollArea;
    let mut h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).build_ui_state(
        |ui, offset: &mut f32| {
            let area = ScrollArea::vertical("Rows").line(20.0);
            let out = area.show_rows(ui, 20.0, 10_000, Wireframe::scroll_bar, |ui, rows| {
                for i in rows {
                    ui.add_sized([200.0, 20.0], egui::Label::new(format!("Row {i}")));
                }
            });
            *offset = out.offset.y;
        },
        0.0,
    );
    bisque_ui::install(&h.ctx);
    h.run();
    h.key_press(Key::Tab);
    h.run();
    let start = Instant::now();
    for _ in 0..60 {
        h.key_press(Key::PageDown);
        h.step();
    }
    let per_frame = start.elapsed() / 60;
    eprintln!("scrolling 10k rows: {per_frame:?} per frame");
    assert!(*h.state() > 10_000.0, "{}", h.state());
    assert!(per_frame < Duration::from_millis(8), "{per_frame:?} per frame");
}

#[test]
fn speed_an_idle_frame_is_cheap() {
    let mut h = harness(100);
    let per_frame = time_frames(&mut h, 200, |h| h.event(Event::PointerMoved(Pos2::new(250.0, 250.0))));
    eprintln!("idle frame: {per_frame:?}");
    assert!(per_frame < Duration::from_millis(5), "{per_frame:?} per frame");
}

/// The filter copies a label with accents, so it is slower than a plain one.
#[test]
fn speed_typing_into_ten_thousand_accented_options_stays_fast() {
    let items: Vec<Item<usize>> = (0..10_000).map(|i| Item::new(i, format!("Crème brûlée à la carte {i}"))).collect();
    let mut h = Harness::new_ui_state(
        |ui, (items, one): &mut (Vec<Item<usize>>, Option<usize>)| drop(Combobox::new("Combo", &*items, one).show(ui, &mut Wireframe)),
        (items, None),
    );
    h.key_press(Key::Tab);
    h.run();
    let start = Instant::now();
    for _ in 0..30 {
        h.event(Event::Text("e".into()));
        h.step();
    }
    let per_frame = start.elapsed() / 30;
    eprintln!("typing over 10k accented items: {per_frame:?} per frame");
    assert!(per_frame < Duration::from_millis(40), "{per_frame:?} per frame");
}
