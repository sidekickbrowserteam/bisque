//! RadioGroup: APG radio group, ported cases from React Aria (RAC/RSP), Radix and Base UI
//! (see docs/changes/0015), and our own battle, stress and property tests.

use bisque_test::User;
use bisque_ui::core::locale::Direction;
use bisque_ui::{Button, Item, Locale, Orientation, RadioGroup};
use egui::accesskit::{Action, Role, Toggled};
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    items: Vec<Item<&'static str>>,
    value: Option<&'static str>,
    disabled: bool,
    read_only: bool,
    required: bool,
    invalid: bool,
    rtl: bool,
    changes: Vec<&'static str>,
    hidden: bool,
}

impl Default for S {
    fn default() -> Self {
        Self {
            items: vec![Item::new("s", "Small"), Item::new("m", "Medium"), Item::new("l", "Large")],
            value: None,
            disabled: false,
            read_only: false,
            required: false,
            invalid: false,
            rtl: false,
            changes: Vec::new(),
            hidden: false,
        }
    }
}

fn button(ui: &mut egui::Ui, label: &str) {
    Button::new(label).show(ui, |ui, _| {
        egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(label));
    });
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    button(ui, "Before");
    if !s.hidden {
        let items = std::mem::take(&mut s.items);
        let out = RadioGroup::new("Size", &items, &mut s.value)
            .disabled(s.disabled)
            .read_only(s.read_only)
            .required(s.required)
            .invalid(s.invalid)
            .orientation(Orientation::Vertical)
            .show(ui, |ui, item, state| {
                ui.label(format!("{} {}", if state.checked { "(x)" } else { "( )" }, item.label));
            });
        if let Some((k, _)) = out.changed {
            s.changes.push(k);
        }
        s.items = items;
    }
    button(ui, "After");
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(300.0, 300.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn checked(u: &User<'_, S>, name: &str) -> bool {
    u.find(name).accesskit_node().toggled() == Some(Toggled::True)
}

// --- Tab entry (APG "Moves focus to first or checked item"; RSP roving tabIndex) ----------------

#[test]
fn tab_enters_on_the_first_radio_when_none_is_checked() {
    let mut u = user(S::default());
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Small"));
    assert_eq!(u.focused_role(), Some(Role::RadioButton));
}

#[test]
fn tab_enters_on_the_checked_radio() {
    let mut u = user(S { value: Some("l"), ..S::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Large"));
}

#[test]
fn tab_does_not_walk_through_the_radios() {
    // RSP "does not tab through individual radios"; RAC "should not navigate within the group using Tab".
    let mut u = user(S { value: Some("m"), ..S::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Medium"));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Medium"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Before"));
}

#[test]
fn shift_tab_with_nothing_checked_lands_on_the_first_radio() {
    // APG, Radix and Base UI (React Aria differs: the last radio).
    let mut u = user(S::default());
    u.tab_to("After");
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Small"));
}

#[test]
fn a_disabled_checked_radio_sends_tab_to_the_first_enabled_one() {
    // Base UI "tabs to the first enabled radio when the checked native button is disabled".
    let mut s = S { value: Some("m"), ..S::default() };
    s.items[1] = Item::new("m", "Medium").disabled(true);
    let mut u = user(s);
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Small"));
    assert!(checked(&u, "Medium"), "it stays checked");
}

#[test]
fn a_disabled_first_radio_sends_tab_to_the_next_enabled_one() {
    let mut s = S::default();
    s.items[0] = Item::new("s", "Small").disabled(true);
    let mut u = user(s);
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Medium"));
}

#[test]
fn a_disabled_group_is_skipped_by_tab() {
    // Base UI "is not a tab stop when the whole group is disabled".
    let mut u = user(S { disabled: true, value: Some("s"), ..S::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
}

#[test]
fn a_value_changed_from_outside_moves_the_tab_stop() {
    // RSP "roving tabIndex for controlled radios"; Base UI "moves the tab stop to the checked radio
    // when the value changes from outside the group".
    let mut u = user(S { value: Some("s"), ..S::default() });
    u.state_mut().value = Some("l");
    u.settle();
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Large"));
}

#[test]
fn a_value_changed_from_outside_keeps_focus_where_it_is() {
    // Base UI "keeps the tab stop on the focused radio when the value changes".
    let mut u = user(S { value: Some("s"), ..S::default() });
    u.tab_to("Small");
    u.state_mut().value = Some("l");
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Small"));
    u.tab();
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Large"), "after leaving, the checked one is the stop again");
}

#[test]
fn removing_the_focused_radio_lets_tab_find_the_checked_one() {
    // Base UI "moves the tab stop to the checked radio when the highlighted radio is removed".
    let mut u = user(S { value: Some("l"), ..S::default() });
    u.tab_to("Large");
    u.key(Key::ArrowUp); // focus and check Medium
    u.state_mut().value = Some("l");
    u.state_mut().items.remove(1);
    u.settle();
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Large"));
}

// --- Arrows (APG "RIGHT/DOWN/LEFT/UP ARROW changes focus and checks radio") ------------------

#[test]
fn arrows_move_check_and_wrap() {
    let mut u = user(S::default());
    u.tab_to("Small");
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Medium"));
    assert_eq!(u.state().value, Some("m"));
    u.key(Key::ArrowRight);
    assert_eq!((u.focused().as_deref(), u.state().value), (Some("Large"), Some("l")));
    u.key(Key::ArrowDown);
    assert_eq!((u.focused().as_deref(), u.state().value), (Some("Small"), Some("s")), "wraps");
    u.key(Key::ArrowUp);
    assert_eq!((u.focused().as_deref(), u.state().value), (Some("Large"), Some("l")), "wraps back");
    u.key(Key::ArrowLeft);
    assert_eq!((u.focused().as_deref(), u.state().value), (Some("Medium"), Some("m")));
    assert_eq!(u.state().changes, ["m", "l", "s", "l", "m"]);
}

#[test]
fn both_axes_work_whatever_the_orientation() {
    // Radix "...left and right arrows in a vertical group".
    let mut u = user(S::default());
    u.tab_to("Small");
    u.key(Key::ArrowRight);
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Large"));
}

#[test]
fn disabled_radios_are_skipped() {
    // RSP "skips disabled radios", "skips multiple disabled radios".
    let mut s = S::default();
    s.items.push(Item::new("xl", "Huge"));
    s.items[1] = Item::new("m", "Medium").disabled(true);
    s.items[2] = Item::new("l", "Large").disabled(true);
    let mut u = user(s);
    u.tab_to("Small");
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Huge"));
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Small"));
    u.key(Key::ArrowUp);
    assert_eq!(u.focused().as_deref(), Some("Huge"));
}

#[test]
fn rtl_swaps_left_and_right() {
    let mut u = user(S { rtl: true, ..S::default() });
    u.tab_to("Small");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Medium"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Small"));
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Medium"), "up and down never swap");
}

#[test]
fn arrows_with_ctrl_alt_or_cmd_do_nothing_but_shift_still_moves() {
    // Base UI "does not select on refocus after an ignored arrow"; "when Shift is pressed arrow keys move focus normally".
    let mut u = user(S { value: Some("s"), ..S::default() });
    u.tab_to("Small");
    for m in [Modifiers::CTRL, Modifiers::ALT, Modifiers::COMMAND] {
        u.chord(m, Key::ArrowDown);
        assert_eq!((u.focused().as_deref(), u.state().value), (Some("Small"), Some("s")), "{m:?}");
    }
    u.chord(Modifiers::SHIFT, Key::ArrowDown);
    assert_eq!((u.focused().as_deref(), u.state().value), (Some("Medium"), Some("m")));
}

#[test]
fn holding_an_arrow_keeps_moving() {
    // RAC "should support repeat keydown events when holding an arrow key".
    let mut u = user(S::default());
    u.tab_to("Small");
    u.hold(Key::ArrowDown, 4);
    u.let_go(Key::ArrowDown);
    // Down, then 4 repeats: 5 steps from Small over 3 radios lands on Large.
    assert_eq!(u.focused().as_deref(), Some("Large"));
    assert_eq!(u.state().value, Some("l"));
}

#[test]
fn an_arrow_on_a_lone_enabled_radio_checks_it() {
    let mut s = S::default();
    s.items[0] = Item::new("s", "Small").disabled(true);
    s.items[2] = Item::new("l", "Large").disabled(true);
    let mut u = user(s);
    u.tab_to("Medium");
    u.key(Key::ArrowDown);
    assert_eq!((u.focused().as_deref(), u.state().value), (Some("Medium"), Some("m")));
}

// --- Space, Enter, pointer -------------------------------------------------------------------

#[test]
fn space_checks_the_focused_radio_on_release() {
    // APG "Selects radio item"; Base UI "should select an item with Space on keyup".
    let mut u = user(S::default());
    u.tab_to("Small");
    u.harness().key_down(Key::Space);
    u.settle();
    assert_eq!(u.state().value, None, "not on key down");
    u.let_go(Key::Space);
    assert_eq!(u.state().value, Some("s"));
    u.key(Key::Space);
    assert_eq!(u.state().changes, ["s"], "Space on the checked radio changes nothing");
}

#[test]
fn enter_does_not_check() {
    // Base UI "should not select an item with Enter"; Radix "should not check an item on Enter key".
    let mut u = user(S::default());
    u.tab_to("Small");
    u.key(Key::Enter);
    assert_eq!(u.state().value, None);
}

#[test]
fn a_click_checks_and_focuses_and_a_second_click_keeps_it_checked() {
    // RSP "default roving tabIndex" (after a click the clicked radio is the stop); Radix
    // "should not uncheck an item when clicked again".
    let mut u = user(S::default());
    u.click("Large");
    assert_eq!(u.state().value, Some("l"));
    assert_eq!(u.focused().as_deref(), Some("Large"));
    u.click("Large");
    assert_eq!(u.state().value, Some("l"));
    assert_eq!(u.state().changes, ["l"]);
    u.tab();
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Large"));
}

#[test]
fn a_click_on_a_disabled_radio_does_nothing() {
    let mut s = S::default();
    s.items[1] = Item::new("m", "Medium").disabled(true);
    let mut u = user(s);
    u.click("Medium");
    assert_eq!(u.state().value, None);
    assert_ne!(u.focused().as_deref(), Some("Medium"));
}

#[test]
fn a_tap_checks() {
    let mut u = user(S::default());
    u.tap("Medium");
    assert_eq!(u.state().value, Some("m"));
}

// --- Screen reader -----------------------------------------------------------------------------

#[test]
fn screen_reader_click_checks_and_focus_moves_focus_without_checking() {
    // Radix "should not check an item that receives focus without arrow navigation".
    let mut u = user(S::default());
    u.at("Large", Action::Focus);
    assert_eq!(u.focused().as_deref(), Some("Large"));
    assert_eq!(u.state().value, None);
    u.at("Medium", Action::Click);
    assert_eq!((u.focused().as_deref(), u.state().value), (Some("Medium"), Some("m")));
}

#[test]
fn screen_reader_actions_on_a_disabled_radio_do_nothing() {
    let mut s = S::default();
    s.items[1] = Item::new("m", "Medium").disabled(true);
    let mut u = user(s);
    u.at("Medium", Action::Focus);
    u.at("Medium", Action::Click);
    assert_eq!(u.state().value, None);
    assert_ne!(u.focused().as_deref(), Some("Medium"));
}

#[test]
fn semantics_group_and_radios() {
    // APG "radiogroup-role", "radio-role", "radio-aria-checked"; RSP aria-orientation, aria-required,
    // aria-invalid, aria-disabled; RAC read only.
    let u = user(S { value: Some("m"), required: true, invalid: true, read_only: true, ..S::default() });
    let group = u.get_by_role(Role::RadioGroup);
    let g = group.accesskit_node();
    assert_eq!(g.label().as_deref(), Some("Size"));
    assert!(g.data().is_required() && g.is_read_only());
    assert!(g.data().invalid().is_some());
    assert_eq!(g.data().orientation(), Some(egui::accesskit::Orientation::Vertical));
    let radios: Vec<_> = g.children().filter(|c| c.role() == Role::RadioButton).collect();
    assert_eq!(radios.len(), 3, "the radios are the group's children");
    for (i, r) in radios.iter().enumerate() {
        assert_eq!(bisque_test::set_position(r), Some((i + 1, 3)));
        assert_eq!(r.toggled(), Some(if i == 1 { Toggled::True } else { Toggled::False }));
    }
    let u = user(S { disabled: true, ..S::default() });
    assert!(u.get_by_role(Role::RadioGroup).accesskit_node().is_disabled());
    assert!(u.find("Small").accesskit_node().is_disabled());
}

#[test]
fn screen_reader_hears_the_group_then_the_radio() {
    let mut u = user(S { value: Some("m"), ..S::default() });
    u.tab_to("Before");
    u.spoken();
    u.tab();
    let said = u.spoken().join(" | ");
    assert!(said.contains("Size") && said.contains("Medium") && said.contains("2 of 3"), "{said}");
}

// --- Read-only ---------------------------------------------------------------------------------

#[test]
fn read_only_moves_focus_but_never_changes_the_value() {
    // RAC "should not change the selection with arrow keys when read only"; Base UI "should not
    // change its state when clicked".
    let mut u = user(S { read_only: true, value: Some("s"), ..S::default() });
    u.tab_to("Small");
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Medium"));
    u.key(Key::Space);
    u.click("Large");
    u.at("Large", Action::Click);
    assert_eq!(u.state().value, Some("s"));
    assert!(u.state().changes.is_empty());
}

// --- Battle and stress -------------------------------------------------------------------------

#[test]
fn hiding_the_group_while_a_radio_has_focus_drops_focus_cleanly() {
    let mut u = user(S::default());
    u.tab_to("Small");
    u.state_mut().hidden = true;
    u.settle();
    u.state_mut().hidden = false;
    u.settle();
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Small"));
}

#[test]
fn an_empty_group_is_valid_and_skipped() {
    let mut u = user(S { items: Vec::new(), ..S::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
}

#[test]
fn a_value_that_is_not_an_item_checks_nothing() {
    let mut u = user(S { value: Some("zz"), ..S::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Small"));
    assert!(!checked(&u, "Small"));
}

#[test]
fn a_hundred_arrow_presses_in_one_frame_land_exactly() {
    let mut u = user(S::default());
    u.tab_to("Small");
    let key = |pressed| egui::Event::Key { key: Key::ArrowDown, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
    u.one_frame((0..200).map(|i| key(i % 2 == 0)));
    // 100 steps over 3: 100 % 3 = 1. No press is lost or doubled.
    assert_eq!((u.focused().as_deref(), u.state().value), (Some("Medium"), Some("m")));
    assert_eq!(u.state().changes.last(), Some(&"m"));
}

#[test]
fn speed_a_thousand_radios_stay_cheap() {
    let items: Vec<_> = (0..1000).map(|i| Item::new(Box::leak(format!("k{i}").into_boxed_str()) as &str, format!("Option {i}"))).collect();
    let mut u = user(S { items, ..S::default() });
    u.tab_to("Before");
    u.tab();
    let t = std::time::Instant::now();
    for _ in 0..20 {
        u.key(Key::ArrowDown);
    }
    assert_eq!(u.focused().as_deref(), Some("Option 20"));
    assert!(t.elapsed().as_secs_f32() < 20.0, "{:?}", t.elapsed());
}

// --- Random use against a model ---------------------------------------------------------------

/// xorshift64*: deterministic, no dependency.
struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) % n
    }
}

/// A plain model of the group, written without the core's helpers: the oracle.
struct Model {
    disabled: [bool; 4],
    focus: Option<usize>,
    value: Option<usize>,
}

impl Model {
    fn step(&self, from: usize, forward: bool) -> usize {
        let mut i = from;
        for _ in 0..4 {
            i = if forward { (i + 1) % 4 } else { (i + 3) % 4 };
            if !self.disabled[i] {
                return i;
            }
        }
        from
    }
}

#[test]
fn random_use_matches_a_model() {
    let names = ["A", "B", "C", "D"];
    let keys = ["a", "b", "c", "d"];
    for seed in 1..=12u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let s = S { items: keys.iter().zip(names).map(|(k, n)| Item::new(*k, n)).collect(), ..S::default() };
        let mut u = user(s);
        u.tab_to("A");
        let mut m = Model { disabled: [false; 4], focus: Some(0), value: None };
        for step in 0..40 {
            let what;
            match rng.below(5) {
                0 | 1 => {
                    let (key, forward) =
                        [(Key::ArrowDown, true), (Key::ArrowRight, true), (Key::ArrowUp, false), (Key::ArrowLeft, false)][rng.below(4) as usize];
                    what = format!("{key:?}");
                    u.key(key);
                    if let Some(f) = m.focus {
                        let t = m.step(f, forward);
                        m.focus = Some(t);
                        m.value = Some(t);
                    }
                }
                2 => {
                    what = "Space".into();
                    u.key(Key::Space);
                    if let Some(f) = m.focus {
                        m.value = Some(f);
                    }
                }
                3 => {
                    let i = rng.below(4) as usize;
                    what = format!("click {}", names[i]);
                    u.click(names[i]);
                    if !m.disabled[i] {
                        m.focus = Some(i);
                        m.value = Some(i);
                    }
                }
                _ => {
                    let i = rng.below(4) as usize;
                    what = format!("toggle disabled {}", names[i]);
                    let d = !m.disabled[i];
                    if d && m.disabled.iter().filter(|x| !**x).count() == 1 {
                        continue; // keep one radio usable
                    }
                    m.disabled[i] = d;
                    u.state_mut().items[i].disabled = d;
                    u.settle();
                    if d && m.focus == Some(i) {
                        // egui drops focus from a widget that is disabled under it.
                        m.focus = None;
                    }
                }
            }
            let ctx = format!("seed {seed}, step {step}: {what}");
            let value = u.state().value.map(|v| keys.iter().position(|k| *k == v).unwrap());
            assert_eq!(value, m.value, "{ctx}");
            let focus = u.focused().and_then(|f| names.iter().position(|n| *n == f));
            assert_eq!(focus, m.focus, "{ctx}");
            for (i, n) in names.iter().enumerate() {
                assert_eq!(checked(&u, n), m.value == Some(i), "{ctx}: {n}");
            }
            if m.focus.is_none() {
                // Refocus through Tab: lands on the checked radio if usable, else the first usable.
                u.tab_to("Before");
                u.tab();
                let want = m.value.filter(|&v| !m.disabled[v]).unwrap_or_else(|| (0..4).find(|&i| !m.disabled[i]).unwrap());
                assert_eq!(u.focused().as_deref(), Some(names[want]), "{ctx}: Tab back in");
                m.focus = Some(want);
            }
        }
    }
}
