//! Tabs: APG tabs (automatic and manual), ported cases from React Aria (RAC, S1), Radix, Base
//! UI and ariakit (docs/changes/0016), and our own battle and model tests.

use bisque_test::User;
use bisque_ui::core::locale::Direction;
use bisque_ui::{Button, Locale, Orientation, Tabs};
use egui::accesskit::{Action, Role};
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    tabs: Vec<(&'static str, &'static str, bool)>,
    value: Option<&'static str>,
    vertical: bool,
    wrap: bool,
    manual: bool,
    rtl: bool,
    panel_focusable: bool,
    changes: Vec<&'static str>,
    panel_button: bool,
}

impl Default for S {
    fn default() -> Self {
        Self {
            tabs: vec![("general", "General", false), ("privacy", "Privacy", false), ("about", "About", false)],
            value: None,
            vertical: false,
            wrap: true,
            manual: false,
            rtl: false,
            panel_focusable: true,
            changes: Vec::new(),
            panel_button: false,
        }
    }
}

fn button(ui: &mut egui::Ui, label: &str) {
    Button::new(label).show(ui, |ui, _| ui.label(label));
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    button(ui, "Before");
    let tabs = s.tabs.clone();
    let out = Tabs::new("Settings", &mut s.value)
        .orientation(if s.vertical { Orientation::Vertical } else { Orientation::Horizontal })
        .wrap(s.wrap)
        .manual(s.manual)
        .panel_focusable(s.panel_focusable)
        .show(ui, |list, ui| {
            ui.horizontal(|ui| {
                for (k, label, disabled) in tabs {
                    list.tab(ui, k, label, disabled, |ui, st| {
                        ui.label(if st.selected { format!("[{label}]") } else { label.to_owned() });
                    });
                }
            });
        });
    if let Some((k, _)) = out.changed {
        s.changes.push(k);
    }
    let pb = s.panel_button;
    out.panel(ui, |ui, k| {
        ui.label(format!("Panel {k}"));
        if pb {
            button(ui, "Inside");
        }
    });
    button(ui, "After");
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(400.0, 300.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn selected(u: &User<'_, S>) -> Option<&'static str> {
    u.state().value
}

// --- Semantics (APG roles and attributes; Base UI aria-controls/labelledby) ---------------------

#[test]
fn semantics_tablist_tabs_and_panel() {
    let u = user(S { value: Some("privacy"), ..S::default() });
    let list = u.get_by_role(Role::TabList);
    assert_eq!(list.accesskit_node().label().as_deref(), Some("Settings"));
    assert_eq!(list.accesskit_node().data().orientation(), None, "horizontal isn't announced (Base UI, RAC)");
    let tabs: Vec<_> = u.query_all_by_role(Role::Tab).collect();
    assert_eq!(tabs.len(), 3);
    let p = u.get_by_role_and_label(Role::Tab, "Privacy").accesskit_node();
    assert_eq!(p.data().is_selected(), Some(true));
    assert_eq!((p.data().position_in_set(), p.data().size_of_set()), (Some(2), Some(3)));
    assert_eq!(u.find("General").accesskit_node().data().is_selected(), Some(false));
    let panel = u.get_by_role(Role::TabPanel).accesskit_node();
    assert_eq!(panel.data().labelled_by(), [p.locate().0], "the panel is labelled by its tab");
    assert_eq!(p.data().controls(), [panel.locate().0], "the selected tab controls the panel");
    assert!(u.find("General").accesskit_node().data().controls().is_empty(), "unselected tabs control nothing (no panel exists)");
}

#[test]
fn vertical_tabs_announce_their_orientation() {
    let u = user(S { vertical: true, ..S::default() });
    assert_eq!(u.get_by_role(Role::TabList).accesskit_node().data().orientation(), Some(egui::accesskit::Orientation::Vertical));
}

#[test]
fn nothing_selected_selects_the_first_enabled_tab() {
    // Base UI "should select the second tab when the first one is disabled".
    let mut s = S::default();
    s.tabs[0].2 = true;
    let u = user(s);
    assert_eq!(selected(&u), Some("privacy"));
}

#[test]
fn an_explicit_disabled_selection_is_honoured_but_is_not_the_tab_stop() {
    // Base UI "should still honor explicit defaultValue even if it points to a disabled tab";
    // "does not set tabIndex=0 on disabled tabs when they are programmatically selected".
    let mut s = S { value: Some("privacy"), ..S::default() };
    s.tabs[1].2 = true;
    let mut u = user(s);
    assert_eq!(selected(&u), Some("privacy"));
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("General"));
}

#[test]
fn removing_the_selected_tab_selects_the_first_enabled() {
    // S1 "finds the first non-disabled tab if the currently selected one is removed".
    let mut u = user(S { value: Some("about"), ..S::default() });
    u.state_mut().tabs.pop();
    u.settle();
    assert_eq!(selected(&u), Some("general"));
}

// --- Tab order (APG "TAB key moves focus to open tab and ... tabpanel"; S1) ----------------------

#[test]
fn tab_enters_on_the_selected_tab_then_goes_to_the_panel() {
    let mut u = user(S { value: Some("privacy"), ..S::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Privacy"));
    u.tab();
    assert_eq!(u.focused_role(), Some(Role::TabPanel));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.shift_tab();
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Privacy"), "Shift+Tab back into the list lands on the selected tab");
}

#[test]
fn a_panel_that_starts_with_a_control_can_leave_the_tab_order() {
    // S1 "tabpanel should have tabIndex=0 only when there are no focusable elements".
    let mut u = user(S { panel_focusable: false, panel_button: true, ..S::default() });
    u.tab_to("General");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Inside"));
}

#[test]
fn when_every_tab_is_disabled_tab_goes_to_the_panel() {
    // RAC/S1: with all tabs disabled Tab reaches the panel.
    let mut s = S { value: Some("general"), ..S::default() };
    for t in &mut s.tabs {
        t.2 = true;
    }
    let mut u = user(s);
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused_role(), Some(Role::TabPanel));
}

// --- Arrows (APG automatic; RAC/BU orientation and RTL tables) ---------------------------------

#[test]
fn automatic_arrows_move_select_and_wrap() {
    let mut u = user(S::default());
    u.tab_to("General");
    u.key(Key::ArrowRight);
    assert_eq!((u.focused().as_deref(), selected(&u)), (Some("Privacy"), Some("privacy")));
    u.key(Key::ArrowRight);
    u.key(Key::ArrowRight);
    assert_eq!((u.focused().as_deref(), selected(&u)), (Some("General"), Some("general")), "wraps");
    u.key(Key::ArrowLeft);
    assert_eq!(selected(&u), Some("about"), "wraps back");
    assert_eq!(u.state().changes, ["privacy", "about", "general", "about"]);
}

#[test]
fn home_and_end_jump() {
    // APG "HOME/END key moves focus and selects tab"; S1.
    let mut u = user(S::default());
    u.tab_to("General");
    u.key(Key::End);
    assert_eq!((u.focused().as_deref(), selected(&u)), (Some("About"), Some("about")));
    u.key(Key::Home);
    assert_eq!((u.focused().as_deref(), selected(&u)), (Some("General"), Some("general")));
}

#[test]
fn wrapping_can_be_turned_off() {
    // RAC "does not wrap focus when shouldFocusWrap is false"; BU loopFocus=false.
    let mut u = user(S { wrap: false, ..S::default() });
    u.tab_to("General");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("General"));
    u.key(Key::End);
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("About"));
}

#[test]
fn horizontal_tabs_ignore_up_and_down() {
    // Radix horizontal ignores Up/Down.
    let mut u = user(S::default());
    u.tab_to("General");
    u.key(Key::ArrowDown);
    u.key(Key::ArrowUp);
    assert_eq!((u.focused().as_deref(), selected(&u)), (Some("General"), Some("general")));
}

#[test]
fn vertical_tabs_use_up_and_down_only() {
    // BU vertical Up/Down only (RAC also accepts Left/Right; we follow BU and Radix).
    let mut u = user(S { vertical: true, ..S::default() });
    u.tab_to("General");
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Privacy"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Privacy"));
    u.key(Key::ArrowUp);
    assert_eq!(u.focused().as_deref(), Some("General"));
}

#[test]
fn rtl_swaps_left_and_right() {
    let mut u = user(S { rtl: true, ..S::default() });
    u.tab_to("General");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Privacy"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("General"));
}

#[test]
fn disabled_tabs_are_skipped_also_when_wrapping() {
    // RAC "skips disabled tabs when wrapping focus"; S1 "disabled tabs cannot be keyboard navigated to".
    let mut s = S::default();
    s.tabs[1].2 = true;
    let mut u = user(s);
    u.tab_to("General");
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("About"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("General"));
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("About"));
}

#[test]
fn arrows_with_ctrl_alt_or_cmd_do_nothing_and_page_keys_do_nothing() {
    // BU "does not move focus when modifier key is pressed"; RAC "does not move focus with PageUp or PageDown".
    let mut u = user(S::default());
    u.tab_to("General");
    for m in [Modifiers::CTRL, Modifiers::ALT, Modifiers::COMMAND] {
        u.chord(m, Key::ArrowRight);
    }
    u.key(Key::PageDown);
    u.key(Key::PageUp);
    assert_eq!((u.focused().as_deref(), selected(&u)), (Some("General"), Some("general")));
}

#[test]
fn holding_an_arrow_keeps_moving() {
    let mut u = user(S::default());
    u.tab_to("General");
    u.hold(Key::ArrowRight, 3);
    u.let_go(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Privacy"), "4 steps over 3 tabs");
}

// --- Manual activation (APG manual; RAC keyboardActivation=manual; BU) ----------------------

#[test]
fn manual_arrows_move_focus_and_enter_or_space_select() {
    let mut u = user(S { manual: true, ..S::default() });
    u.tab_to("General");
    u.key(Key::ArrowRight);
    assert_eq!((u.focused().as_deref(), selected(&u)), (Some("Privacy"), Some("general")));
    u.key(Key::Enter);
    assert_eq!(selected(&u), Some("privacy"));
    u.key(Key::ArrowRight);
    u.key(Key::Space);
    assert_eq!(selected(&u), Some("about"));
}

#[test]
fn in_manual_mode_tab_returns_to_the_selected_tab_not_the_focused_one() {
    let mut u = user(S { manual: true, ..S::default() });
    u.tab_to("General");
    u.key(Key::ArrowRight);
    u.tab();
    u.tab();
    u.shift_tab();
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("General"));
}

// --- Pointer and screen reader -----------------------------------------------------------------

#[test]
fn a_press_selects_on_pointer_down_and_focuses() {
    // Radix selects on mousedown; ariakit "select with mouse" moves focus.
    let mut u = user(S::default());
    let at = u.rect("About").center();
    u.press_at(at, egui::PointerButton::Primary);
    assert_eq!(selected(&u), Some("about"), "on press, before release");
    u.release_at(at, egui::PointerButton::Primary);
    assert_eq!(u.focused().as_deref(), Some("About"));
    assert_eq!(u.state().changes, ["about"], "once");
}

#[test]
fn a_secondary_click_or_ctrl_click_does_not_select() {
    // BU "should not call onValueChange on non-main button clicks".
    let mut u = user(S::default());
    u.right_click("About");
    u.harness().key_down(Key::Num0);
    let at = u.rect("Privacy").center();
    u.harness().event(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::CTRL });
    u.settle();
    assert_eq!(selected(&u), Some("general"));
}

#[test]
fn clicking_the_selected_tab_reports_nothing() {
    // BU "should not call onValueChange when already active".
    let mut u = user(S::default());
    u.click("General");
    assert!(u.state().changes.is_empty());
}

#[test]
fn a_disabled_tab_ignores_clicks_and_screen_reader_actions() {
    // BU "does not select the clicked disabled tab"; S1 "disabled tabs cannot be pressed".
    let mut s = S::default();
    s.tabs[2].2 = true;
    let mut u = user(s);
    u.click("About");
    u.at("About", Action::Click);
    u.at("About", Action::Focus);
    assert_eq!(selected(&u), Some("general"));
    assert_ne!(u.focused().as_deref(), Some("About"));
}

#[test]
fn screen_reader_focus_never_selects_but_click_does() {
    // ariakit "do not select with focus (e.g., screen reader focus)".
    let mut u = user(S::default());
    u.at("About", Action::Focus);
    assert_eq!((u.focused().as_deref(), selected(&u)), (Some("About"), Some("general")));
    u.at("About", Action::Click);
    assert_eq!(selected(&u), Some("about"));
}

#[test]
fn screen_reader_hears_the_list_and_the_tab() {
    let mut u = user(S::default());
    u.tab_to("Before");
    u.spoken();
    u.tab();
    let said = u.spoken().join(" | ");
    assert!(said.contains("Settings") && said.contains("General, tab, selected, 1 of 3"), "{said}");
}

// --- From outside ------------------------------------------------------------------------------

#[test]
fn a_selection_changed_from_outside_moves_the_tab_stop_when_focus_is_outside() {
    // S1 "updates the tab index of the selected tab if programmatically changed"; BU highlight follows.
    let mut u = user(S::default());
    u.state_mut().value = Some("about");
    u.settle();
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("About"));
}

#[test]
fn a_selection_changed_from_outside_leaves_focus_and_arrows_continue_from_it() {
    // BU "when focus is inside the tablist, highlight stays put on external change".
    let mut u = user(S::default());
    u.tab_to("General");
    u.state_mut().value = Some("about");
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("General"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Privacy"));
}

#[test]
fn inserting_a_tab_before_the_focused_one_keeps_focus_on_it() {
    // The roving scope picks the stop by position; a shift must not drop focus (rove::end_item).
    let mut u = user(S::default());
    u.tab_to("General");
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Privacy"));
    u.state_mut().tabs.insert(0, ("new", "New", false));
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Privacy"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("About"));
}

#[test]
fn disabling_the_focused_tab_drops_focus_and_tab_finds_the_selection() {
    let mut u = user(S::default());
    u.tab_to("General");
    u.key(Key::ArrowRight);
    u.state_mut().tabs[1].2 = true;
    u.settle();
    u.tab_to("Before");
    u.tab();
    // Privacy is selected but now disabled: the first enabled tab is the stop.
    assert_eq!(selected(&u), Some("privacy"));
    assert_eq!(u.focused().as_deref(), Some("General"));
}

// --- Stress and model --------------------------------------------------------------------------

#[test]
fn a_hundred_tabs_and_a_hundred_presses() {
    let names: Vec<&'static str> = (0..100).map(|i| &*Box::leak(format!("T{i}").into_boxed_str())).collect();
    let mut u = user(S { tabs: names.iter().map(|n| (*n, *n, false)).collect(), ..S::default() });
    u.tab_to("Before");
    u.tab();
    for _ in 0..100 {
        u.harness().key_press(Key::ArrowRight);
    }
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("T0"), "100 steps over 100 tabs wrap home");
    assert_eq!(selected(&u), Some("T0"));
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) % n
    }
}

#[test]
fn random_use_matches_a_model() {
    // Model: 4 tabs, automatic, wrapping; arrows, Home/End, clicks, toggling disabled.
    let names = ["A", "B", "C", "D"];
    for seed in 1..=10u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut u = user(S { tabs: names.iter().map(|n| (*n, *n, false)).collect(), ..S::default() });
        u.tab_to("A");
        let mut disabled = [false; 4];
        let mut focus: Option<usize> = Some(0);
        let mut value = 0usize;
        let step = |from: usize, fwd: bool, d: &[bool; 4]| {
            let mut i = from;
            for _ in 0..4 {
                i = if fwd { (i + 1) % 4 } else { (i + 3) % 4 };
                if !d[i] {
                    return i;
                }
            }
            from
        };
        for n in 0..40 {
            let what: String;
            match rng.below(5) {
                0 | 1 => {
                    let fwd = rng.below(2) == 0;
                    what = (if fwd { "Right" } else { "Left" }).into();
                    u.key(if fwd { Key::ArrowRight } else { Key::ArrowLeft });
                    if let Some(f) = focus {
                        let t = step(f, fwd, &disabled);
                        focus = Some(t);
                        value = t;
                    }
                }
                2 => {
                    let end = rng.below(2) == 0;
                    what = (if end { "End" } else { "Home" }).into();
                    u.key(if end { Key::End } else { Key::Home });
                    if focus.is_some() {
                        let t = if end { (0..4).rev().find(|&i| !disabled[i]) } else { (0..4).find(|&i| !disabled[i]) }.unwrap();
                        focus = Some(t);
                        value = t;
                    }
                }
                3 => {
                    let i = rng.below(4) as usize;
                    what = format!("click {i}");
                    u.click(names[i]);
                    if !disabled[i] {
                        focus = Some(i);
                        value = i;
                    }
                }
                _ => {
                    let i = rng.below(4) as usize;
                    what = format!("toggle disabled {i}");
                    if !disabled[i] && disabled.iter().filter(|d| !**d).count() == 1 {
                        continue;
                    }
                    disabled[i] = !disabled[i];
                    u.state_mut().tabs[i].2 = disabled[i];
                    u.settle();
                    if disabled[i] && focus == Some(i) {
                        focus = None;
                    }
                }
            }
            let ctx = format!("seed {seed} step {n} {what}, disabled {disabled:?}, value {value}");
            assert_eq!(selected(&u), Some(names[value]), "{ctx}");
            assert_eq!(u.focused().and_then(|f| names.iter().position(|x| *x == f)), focus, "{ctx}");
            if focus.is_none() {
                u.tab_to("Before");
                u.tab();
                let want = if disabled[value] { (0..4).find(|&i| !disabled[i]).unwrap() } else { value };
                assert_eq!(u.focused().as_deref(), Some(names[want]), "{ctx}: Tab back in");
                focus = Some(want);
            }
        }
    }
}
