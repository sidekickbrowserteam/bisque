//! Menus against a model: random menus (random lengths, random disabled items, wrap on or off)
//! driven by random keys, typeahead and pointer moves; after every step the real focus, the
//! open state and the choices must match a few lines of model. The tree is linted every frame.

use bisque_test::User;
use bisque_ui::{MenuButton, PointerType};
use egui::accesskit::Role;
use egui::{Key, Pos2};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

const NAMES: [&str; 10] = ["Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel", "India", "Juliet"];

struct S {
    len: usize,
    disabled: Vec<bool>,
    wrap: bool,
    chosen: Vec<(usize, PointerType)>,
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    ui.horizontal(|ui| {
        MenuButton::new("Menu").wrap(s.wrap).show(
            ui,
            |ui, _| {
                egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label("Menu"));
            },
            |ui, m| {
                for (i, name) in NAMES.iter().enumerate().take(s.len) {
                    let o = m.item(ui, *name, s.disabled[i], |ui, _| {
                        egui::Frame::new().inner_margin(3).show(ui, |ui| {
                            ui.set_width(120.0);
                            ui.label(*name)
                        });
                    });
                    if let Some(how) = o.chosen {
                        s.chosen.push((i, how));
                    }
                }
            },
        );
    });
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// The model: open, and which item has focus (`None`: the trigger).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Model {
    open: bool,
    at: Option<usize>,
}

fn enabled(s: &S) -> Vec<usize> {
    (0..s.len).filter(|&i| !s.disabled[i]).collect()
}

fn step(s: &S, m: Model, key: Key) -> (Model, Option<usize>) {
    let en = enabled(s);
    let first = en.first().copied();
    let last = en.last().copied();
    if !m.open {
        return match key {
            Key::Enter | Key::Space | Key::ArrowDown => (Model { open: true, at: first }, None),
            Key::ArrowUp => (Model { open: true, at: last }, None),
            _ => (m, None),
        };
    }
    let Some(at) = m.at else {
        // Open with focus on the trigger (no enabled item): nothing moves; Escape closes;
        // Enter/Space on the trigger close it.
        return match key {
            Key::Escape | Key::Enter | Key::Space => (Model { open: false, at: None }, None),
            _ => (m, None),
        };
    };
    let pos = en.iter().position(|&i| i == at).unwrap();
    let next = match key {
        Key::ArrowDown => Some(if pos + 1 < en.len() {
            en[pos + 1]
        } else if s.wrap {
            en[0]
        } else {
            at
        }),
        Key::ArrowUp => Some(if pos > 0 {
            en[pos - 1]
        } else if s.wrap {
            *en.last().unwrap()
        } else {
            at
        }),
        Key::Home => first,
        Key::End => last,
        Key::Enter | Key::Space => return (Model { open: false, at: None }, Some(at)),
        Key::Escape => return (Model { open: false, at: None }, None),
        _ => Some(at),
    };
    (Model { open: true, at: next }, None)
}

fn focused_index(u: &User<'_, S>) -> Option<usize> {
    let f = u.focused()?;
    NAMES.iter().position(|n| *n == f)
}

#[test]
fn keys_on_random_menus_match_the_model() {
    let keys = [Key::ArrowDown, Key::ArrowDown, Key::ArrowUp, Key::Home, Key::End, Key::Enter, Key::Space, Key::Escape];
    for seed in 1..=40u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let len = 1 + rng.below(NAMES.len());
        let disabled: Vec<bool> = (0..len).map(|_| rng.below(4) == 0).collect();
        let wrap = rng.below(2) == 0;
        let s = S { len, disabled, wrap, chosen: Vec::new() };
        let h = Harness::builder().with_size(egui::vec2(500.0, 420.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        u.settle();
        u.tab_to("Menu");
        let mut m = Model { open: false, at: None };
        let mut expected_chosen = Vec::new();
        for n in 0..40 {
            let key = keys[rng.below(keys.len())];
            let (next, chose) = step(u.state(), m, key);
            u.key(key);
            u.settle();
            if let Some(i) = chose {
                expected_chosen.push(i);
            }
            m = next;
            let open = u.query_by_role(Role::Menu).is_some();
            let ctx = format!("seed {seed} step {n} {key:?} len {len} disabled {:?} wrap {wrap}", u.state().disabled);
            assert_eq!(open, m.open, "{ctx}: open");
            if m.open {
                assert_eq!(focused_index(&u), m.at, "{ctx}: focus");
            } else {
                assert_eq!(u.focused().as_deref(), Some("Menu"), "{ctx}: focus back on the trigger");
            }
            let got: Vec<usize> = u.state().chosen.iter().map(|(i, _)| *i).collect();
            assert_eq!(got, expected_chosen, "{ctx}: choices");
        }
    }
}

#[test]
fn typeahead_on_random_menus_lands_on_an_enabled_item_starting_with_the_letter() {
    for seed in 1..=30u64 {
        let mut rng = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let len = 2 + rng.below(NAMES.len() - 1);
        let disabled: Vec<bool> = (0..len).map(|_| rng.below(3) == 0).collect();
        let s = S { len, disabled: disabled.clone(), wrap: true, chosen: Vec::new() };
        let h = Harness::builder().with_size(egui::vec2(500.0, 420.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        u.settle();
        u.tab_to("Menu");
        u.key(Key::Enter);
        u.settle();
        if !(0..len).any(|i| !disabled[i]) {
            continue;
        }
        for _ in 0..10 {
            let target = rng.below(len);
            let letter = NAMES[target].chars().next().unwrap().to_ascii_lowercase();
            let before = focused_index(&u);
            u.frames(70); // a fresh search each time
            u.type_text(&letter.to_string());
            let after = focused_index(&u);
            if disabled[target] {
                // Each name has its own first letter: a disabled match moves nothing.
                assert_eq!(after, before, "seed {seed}: {letter} is disabled");
            } else {
                assert_eq!(after, Some(target), "seed {seed}: {letter}");
            }
        }
        assert!(u.state().chosen.is_empty(), "typing chooses nothing");
    }
}

#[test]
fn pointer_sweeps_over_random_menus_focus_only_enabled_items() {
    for seed in 1..=20u64 {
        let mut rng = Rng(seed.wrapping_mul(0xA076_1D64_78BD_642F) | 1);
        let len = 1 + rng.below(NAMES.len());
        let disabled: Vec<bool> = (0..len).map(|_| rng.below(3) == 0).collect();
        let s = S { len, disabled: disabled.clone(), wrap: true, chosen: Vec::new() };
        let h = Harness::builder().with_size(egui::vec2(500.0, 420.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        u.settle();
        u.click("Menu");
        let mut last = None;
        for _ in 0..25 {
            let i = rng.below(len);
            u.hover(NAMES[i]);
            if !disabled[i] {
                last = Some(i);
            }
            let f = focused_index(&u);
            assert_eq!(f, last, "seed {seed}: over {}", NAMES[i]);
        }
        // Off the menu and back: focus stays where it was.
        u.hover_at(Pos2::new(480.0, 400.0));
        assert_eq!(focused_index(&u), last);
        assert!(u.state().chosen.is_empty(), "hovering chooses nothing");
    }
}
