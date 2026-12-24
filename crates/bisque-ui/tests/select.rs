//! Select (Phase 2, group 6, step 2): APG select-only combobox, cases ported from React Aria
//! (`Select.test.js`) and Base UI (`SelectRoot.test.tsx`), plus battle, stress and model tests.

use bisque_test::{assert_snapshot, User};
use bisque_ui::core::layer::DismissReason;
use bisque_ui::core::{Collection, Selection, SelectionConfig};
use bisque_ui::{Dialog, Item, ListOptionState, PointerType, Select, SelectState, Toolbar};
use egui::accesskit::{Action, Role};
use egui::{Event, Key, Modifiers, PointerButton};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use std::collections::HashMap;

const FRUIT: [&str; 6] = ["Apple", "Banana", "Blueberry", "Cherry", "Grape", "Kiwi"];

struct S {
    items: Collection<usize>,
    multiple: bool,
    keep_open: Option<bool>,
    disabled: bool,
    hidden: bool,
    one: Option<usize>,
    many: Selection<usize>,
    log: Vec<String>,
    look: SelectState,
    looks: HashMap<usize, ListOptionState>,
    left: Vec<Key>,
    /// Space above the trigger.
    top: f32,
    /// A press on the trigger's neighbour.
    after: usize,
}

fn fruit() -> Collection<usize> {
    Collection::new(FRUIT.iter().enumerate().map(|(i, f)| Item::new(i, *f).disabled(*f == "Blueberry")).collect())
}

impl Default for S {
    fn default() -> Self {
        S {
            items: fruit(),
            multiple: false,
            keep_open: None,
            disabled: false,
            hidden: false,
            one: None,
            many: Selection::new(),
            log: vec![],
            look: SelectState::default(),
            looks: HashMap::new(),
            left: vec![],
            top: 0.0,
            after: 0,
        }
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    ui.add_space(s.top);
    bisque_ui::Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    s.looks.clear();
    if !s.hidden {
        let S { items, multiple, keep_open, disabled, one, many, log, look, looks, .. } = s;
        let mut select = if *multiple { Select::multiple("Fruit", items, many) } else { Select::single("Fruit", items, one) };
        select = select.placeholder("Pick one").disabled(*disabled).rows(20.0, 200.0);
        if let Some(k) = *keep_open {
            select = select.keep_open(k);
        }
        let out = select.show(
            ui,
            |ui, st| {
                *look = st.clone();
                ui.set_min_size(egui::vec2(140.0, 24.0));
                ui.label(&st.text);
            },
            |ui, item, st| {
                looks.insert(item.key, *st);
                ui.label(&item.label);
            },
        );
        if let Some(how) = out.changed {
            log.push(format!("changed {how:?}"));
        }
        if let Some(why) = out.dismissed {
            log.push(format!("dismissed {why:?}"));
        }
    }
    let keys = ui.input(|i| i.events.iter().filter_map(|e| if let Event::Key { key, pressed: true, .. } = e { Some(*key) } else { None }).collect::<Vec<_>>());
    s.left.extend(keys);
    ui.add_space(300.0);
    if bisque_ui::Button::new("After").show(ui, |ui, _| ui.label("After")).pressed.is_some() {
        s.after += 1;
    }
}

fn harness(s: S) -> Harness<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(500.0, 420.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    h
}

fn user(s: S) -> User<'static, S> {
    User::new(harness(s))
}

fn on_trigger(s: S) -> User<'static, S> {
    let mut u = user(s);
    u.tab_to("Fruit");
    u
}

fn is_open(u: &User<'_, S>) -> bool {
    u.query_by_role(Role::ListBox).is_some()
}

fn active(u: &User<'_, S>) -> Option<String> {
    u.query_by_role(Role::ListBox)?.accesskit_node().active_descendant()?.label()
}

fn many(u: &User<'_, S>) -> Vec<usize> {
    u.state().many.keys_in_order(&u.state().items, &SelectionConfig::MULTIPLE).copied().collect()
}

fn trigger(u: &User<'_, S>) -> egui::Rect {
    u.get_by_role(Role::ComboBox).rect()
}

fn on_the_trigger(u: &User<'_, S>) -> bool {
    u.get_by_role(Role::ComboBox).accesskit_node().is_focused()
}

fn option(u: &User<'_, S>, name: &str) -> egui::Pos2 {
    u.get_by_role_and_label(Role::ListBoxOption, name).rect().center()
}

fn numbered(n: usize) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, format!("Row {i}"))).collect())
}

// --- semantics ------------------------------------------------------------------------------

#[test]
fn apg_the_trigger_is_a_combobox_with_its_value_and_its_list() {
    let mut u = on_trigger(S { one: Some(1), ..S::default() });
    let t = u.get_by_role(Role::ComboBox).accesskit_node();
    assert_eq!((t.label().as_deref(), t.value().as_deref()), (Some("Fruit"), Some("Banana")));
    assert_eq!(t.data().is_expanded(), Some(false));
    assert_eq!(t.data().has_popup(), Some(egui::accesskit::HasPopup::Listbox));
    assert!(t.data().controls().is_empty(), "nothing to control while closed");
    u.key(Key::Enter);
    let t = u.get_by_role(Role::ComboBox).accesskit_node();
    assert_eq!(t.data().is_expanded(), Some(true));
    assert_eq!(t.data().controls().len(), 1);
    assert_eq!(u.get_by_role(Role::ListBox).accesskit_node().label().as_deref(), Some("Fruit"));
    assert_snapshot!("tree_select_open", bisque_test::tree(&u.root().accesskit_node()));
}

#[test]
fn react_aria_the_placeholder_shows_until_something_is_chosen() {
    let mut u = on_trigger(S::default());
    assert!(u.state().look.placeholder && u.state().look.text == "Pick one");
    let t = u.get_by_role(Role::ComboBox).accesskit_node();
    assert_eq!((t.value(), t.data().placeholder()), (None, Some("Pick one")));
    u.state_mut().one = Some(3);
    u.settle();
    assert_eq!((u.state().look.text.as_str(), u.state().look.placeholder), ("Cherry", false));
    u.state_mut().one = Some(99);
    u.settle();
    assert!(u.state().look.placeholder, "a value that isn't an option");
}

#[test]
fn a_disabled_or_empty_select_never_opens() {
    let mut u = user(S { disabled: true, one: Some(1), ..S::default() });
    u.click_at(trigger(&u).center());
    u.at("Fruit", Action::Click);
    u.at("Fruit", Action::Expand);
    assert!(!is_open(&u));
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    let mut u = on_trigger(S { items: Collection::new(vec![]), ..S::default() });
    let expanded = |u: &User<'_, S>| u.get_by_role(Role::ComboBox).accesskit_node().data().is_expanded();
    for key in [Key::Enter, Key::ArrowDown] {
        u.key(key);
        assert_eq!((is_open(&u), expanded(&u)), (false, Some(false)), "{key:?}: no empty popup either");
    }
    u.click_at(trigger(&u).center());
    assert_eq!((is_open(&u), expanded(&u)), (false, Some(false)));
    // Disabled, or emptied, while open: it closes.
    for empty in [false, true] {
        let mut u = on_trigger(S::default());
        u.key(Key::Enter);
        assert!(is_open(&u));
        if empty {
            u.state_mut().items = Collection::new(vec![]);
        } else {
            u.state_mut().disabled = true;
        }
        u.settle();
        assert!(!is_open(&u), "empty {empty}");
    }
}

// --- keyboard -------------------------------------------------------------------------------

#[test]
fn apg_keys_on_the_closed_trigger_open_the_list() {
    for (mods, key, chosen, expected) in [
        (Modifiers::NONE, Key::Enter, None, "Apple"),
        (Modifiers::NONE, Key::Space, None, "Apple"),
        (Modifiers::NONE, Key::ArrowDown, None, "Apple"),
        (Modifiers::ALT, Key::ArrowDown, None, "Apple"),
        (Modifiers::NONE, Key::ArrowUp, None, "Kiwi"),
        (Modifiers::NONE, Key::Home, Some(3), "Apple"),
        (Modifiers::NONE, Key::End, Some(3), "Kiwi"),
        (Modifiers::NONE, Key::Enter, Some(3), "Cherry"),
        (Modifiers::NONE, Key::ArrowDown, Some(3), "Cherry"),
        (Modifiers::NONE, Key::ArrowUp, Some(3), "Cherry"),
    ] {
        let mut u = on_trigger(S { one: chosen, ..S::default() });
        u.chord(mods, key);
        assert_eq!(active(&u).as_deref(), Some(expected), "{mods:?} {key:?} {chosen:?}");
        assert_eq!(u.state().one, chosen, "{key:?}: opening chooses nothing");
        assert_eq!(u.focused_role(), Some(Role::ListBox));
        u.key(Key::Escape);
        assert!(!is_open(&u) && on_the_trigger(&u), "{key:?}: Escape closes and gives focus back");
        assert_eq!(u.state().one, chosen);
        assert_eq!(u.state().log, ["dismissed Escape"]);
    }
}

#[test]
fn apg_enter_space_and_alt_up_choose_and_close() {
    for (mods, key) in [(Modifiers::NONE, Key::Enter), (Modifiers::NONE, Key::Space), (Modifiers::ALT, Key::ArrowUp)] {
        let mut u = on_trigger(S::default());
        u.key(Key::Enter);
        u.key(Key::ArrowDown);
        u.chord(mods, key);
        assert_eq!(u.state().one, Some(1), "{key:?}");
        assert!(!is_open(&u) && on_the_trigger(&u), "{key:?}");
        assert_eq!(u.state().look.text, "Banana");
        assert_eq!(u.state().log, ["changed Keyboard"]);
    }
}

#[test]
fn choosing_the_chosen_option_again_closes_and_keeps_it() {
    let mut u = on_trigger(S { one: Some(1), ..S::default() });
    u.key(Key::Enter);
    u.key(Key::Enter);
    assert!(!is_open(&u));
    assert_eq!((u.state().one, u.state().log.len()), (Some(1), 0));
}

#[test]
fn apg_tab_chooses_the_current_option_and_moves_on() {
    let mut u = on_trigger(S::default());
    u.key(Key::Enter);
    u.key(Key::ArrowDown);
    u.tab();
    assert_eq!((u.state().one, is_open(&u), u.focused().as_deref()), (Some(1), false, Some("After")));
    u.shift_tab();
    u.key(Key::Enter);
    u.key(Key::End);
    u.shift_tab();
    assert_eq!((u.state().one, is_open(&u), u.focused().as_deref()), (Some(5), false, Some("Before")));
}

#[test]
fn react_aria_typing_on_the_closed_trigger_chooses_without_opening() {
    let mut u = on_trigger(S::default());
    u.type_text("b");
    assert_eq!((u.state().one, is_open(&u)), (Some(1), false), "Blueberry is disabled");
    u.frames(70);
    u.type_text("k");
    assert_eq!(u.state().one, Some(5));
    u.type_text("x");
    assert_eq!(u.state().one, Some(5), "no match");
    assert_eq!(u.state().log, ["changed Keyboard", "changed Keyboard"]);
    // A shortcut isn't typing.
    u.frames(70);
    u.harness().event_modifiers(Event::Text("a".into()), Modifiers::CTRL);
    u.settle();
    assert_eq!(u.state().one, Some(5));
}

#[test]
fn space_inside_a_search_does_not_open() {
    let items = Collection::new(["Oman", "New York", "New Zealand"].iter().enumerate().map(|(i, l)| Item::new(i, *l)).collect());
    let mut u = on_trigger(S { items, ..S::default() });
    u.type_text("new");
    u.key(Key::Space);
    u.type_text("z");
    assert_eq!((u.state().one, is_open(&u)), (Some(2), false));
    u.frames(70);
    u.key(Key::Space);
    assert!(is_open(&u), "the search is over");
}

#[test]
fn typing_in_the_open_list_moves_and_chooses_only_with_enter() {
    let mut u = on_trigger(S::default());
    u.key(Key::Enter);
    u.type_text("g");
    assert_eq!((active(&u).as_deref(), u.state().one), (Some("Grape"), None));
    u.key(Key::Enter);
    assert_eq!(u.state().one, Some(4));
}

#[test]
fn keys_in_the_very_frame_that_opens_it_are_not_lost() {
    let mut u = on_trigger(S::default());
    for key in [Key::Enter, Key::ArrowDown, Key::ArrowDown, Key::Enter] {
        u.harness().key_press(key);
    }
    u.settle();
    assert_eq!((u.state().one, is_open(&u)), (Some(3), false));
    // One raw frame with everything in it.
    let mut u = on_trigger(S::default());
    let press = |key| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
    for key in [Key::ArrowDown, Key::ArrowDown, Key::Space] {
        u.harness().input_mut().events.push(press(key));
    }
    u.settle();
    assert_eq!((u.state().one, is_open(&u)), (Some(1), false));
    assert!(on_the_trigger(&u));
    // The release that opens it and the next press in one frame.
    let mut u = on_trigger(S::default());
    u.harness().key_down(Key::Enter);
    u.settle();
    for pressed in [false, true] {
        u.harness().input_mut().events.push(Event::Key { key: Key::Enter, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
    }
    u.settle();
    assert_eq!((u.state().one, is_open(&u)), (Some(0), false));
}

/// A slow frame holds the whole key press: it opens the list, and isn't also its first key.
#[test]
fn a_key_pressed_and_released_in_one_frame_only_opens_it() {
    for key in [Key::Enter, Key::Space] {
        let mut u = on_trigger(S::default());
        for pressed in [true, false] {
            u.harness().input_mut().events.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
        }
        u.settle();
        assert_eq!((u.state().one, is_open(&u)), (None, true), "{key:?}");
    }
}

#[test]
fn keys_after_a_choice_in_the_same_frame_do_not_change_it() {
    let mut u = on_trigger(S::default());
    u.key(Key::Enter);
    // Two different keys: egui takes a second Space without a release for auto-repeat.
    for key in [Key::Space, Key::ArrowDown, Key::Enter] {
        u.harness().input_mut().events.push(Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
    }
    u.settle();
    assert_eq!((u.state().one, is_open(&u)), (Some(0), false), "the first choice closes the list");
}

#[test]
fn holding_a_key_opens_or_chooses_once() {
    let mut u = on_trigger(S::default());
    u.hold(Key::Enter, 30);
    assert!(!is_open(&u), "a button acts on release");
    u.let_go(Key::Enter);
    assert!(is_open(&u) && u.state().one.is_none(), "opens once, and doesn't also choose");
    u.key(Key::ArrowDown);
    u.hold(Key::Enter, 30);
    assert!(!is_open(&u), "held Enter chooses, and doesn't also reopen");
    u.let_go(Key::Enter);
    assert_eq!((u.state().one, is_open(&u)), (Some(1), false));
    u.key(Key::Space);
    u.key(Key::ArrowDown);
    u.hold(Key::Space, 30);
    u.let_go(Key::Space);
    assert_eq!((u.state().one, is_open(&u)), (Some(3), false), "the release on the trigger doesn't reopen");
}

#[test]
fn keys_the_select_does_not_use_reach_the_app() {
    let mut u = on_trigger(S::default());
    for (key, left) in [(Key::Escape, true), (Key::F2, true), (Key::ArrowLeft, false), (Key::ArrowDown, false), (Key::ArrowDown, false), (Key::Escape, false)] {
        u.state_mut().left.clear();
        u.key(key);
        assert_eq!(u.state().left.contains(&key), left, "{key:?}, open {}", is_open(&u));
    }
}

// --- pointer and touch ----------------------------------------------------------------------

#[test]
fn a_click_opens_and_a_click_chooses() {
    let mut u = user(S { one: Some(3), ..S::default() });
    let t = trigger(&u).center();
    u.press_at(t, PointerButton::Primary);
    assert!(is_open(&u), "on the way down");
    u.release_at(t, PointerButton::Primary);
    assert!(is_open(&u), "and stays");
    assert_eq!(active(&u).as_deref(), Some("Cherry"));
    let at = option(&u, "Grape");
    u.click_at(at);
    assert_eq!((u.state().one, is_open(&u)), (Some(4), false));
    assert!(on_the_trigger(&u));
    assert_eq!(u.state().log, ["changed Mouse"]);
    assert!(!u.state().look.focus_visible);
}

#[test]
fn keys_work_right_after_a_click_opened_it() {
    let mut u = user(S::default());
    u.click_at(trigger(&u).center());
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((u.state().one, is_open(&u)), (Some(1), false));
}

#[test]
fn base_ui_press_drag_and_release_on_an_option_chooses_it() {
    let mut u = user(S::default());
    u.press_at(trigger(&u).center(), PointerButton::Primary);
    let at = option(&u, "Grape");
    u.hover_at(at);
    assert_eq!(active(&u).as_deref(), Some("Grape"));
    u.release_at(at, PointerButton::Primary);
    assert_eq!((u.state().one, is_open(&u)), (Some(4), false));
    // On a disabled option: stays open. Outside: closes, choosing nothing.
    u.press_at(trigger(&u).center(), PointerButton::Primary);
    let at = option(&u, "Blueberry");
    u.release_at(at, PointerButton::Primary);
    assert_eq!((u.state().one, is_open(&u)), (Some(4), true));
    u.key(Key::Escape);
    u.press_at(trigger(&u).center(), PointerButton::Primary);
    u.release_at(egui::pos2(450.0, 200.0), PointerButton::Primary);
    assert_eq!((u.state().one, is_open(&u)), (Some(4), false));
}

#[test]
fn a_press_on_the_open_trigger_closes_and_one_outside_too() {
    let mut u = user(S::default());
    let t = trigger(&u).center();
    for _ in 0..3 {
        u.click_at(t);
        assert!(is_open(&u));
        u.click_at(t);
        assert!(!is_open(&u));
    }
    u.click_at(t);
    u.state_mut().log.clear();
    u.click_at(egui::pos2(450.0, 200.0));
    assert!(!is_open(&u));
    assert_eq!(u.state().log, [format!("dismissed {:?}", DismissReason::OutsidePress)]);
    assert_eq!(u.state().one, None);
}

#[test]
fn hovering_moves_the_current_option_but_a_resting_pointer_does_not() {
    let mut u = user(S::default());
    u.click_at(trigger(&u).center());
    let at = option(&u, "Cherry");
    u.hover_at(at);
    assert_eq!(active(&u).as_deref(), Some("Cherry"));
    u.key(Key::ArrowDown);
    u.frames(10);
    assert_eq!(active(&u).as_deref(), Some("Grape"), "the keyboard wins over a pointer that rests");
    let off = option(&u, "Blueberry");
    u.hover_at(off);
    assert_eq!(active(&u).as_deref(), Some("Grape"), "disabled");
    assert_eq!(u.state().one, None);
}

#[test]
fn touch_opens_and_chooses_with_taps() {
    let mut u = user(S::default());
    u.tap_at(trigger(&u).center());
    assert!(is_open(&u));
    let at = option(&u, "Cherry");
    u.tap_at(at);
    assert_eq!((u.state().one, is_open(&u)), (Some(3), false));
    assert_eq!(u.state().log, ["changed Touch"]);
}

// --- multiple -------------------------------------------------------------------------------

#[test]
fn react_aria_multiple_selection_stays_open_and_joins_the_labels() {
    let mut u = on_trigger(S { multiple: true, ..S::default() });
    u.key(Key::Enter);
    u.key(Key::Space);
    u.chord(Modifiers::SHIFT, Key::ArrowDown);
    u.key(Key::End);
    u.key(Key::Enter);
    assert!(is_open(&u));
    assert_eq!(many(&u), [0, 1, 5]);
    let at = option(&u, "Apple");
    u.click_at(at);
    assert_eq!(many(&u), [1, 5], "deselected");
    u.key(Key::Escape);
    assert_eq!((many(&u), is_open(&u)), (vec![1, 5], false), "Escape closes, it doesn't clear");
    assert_eq!((u.state().look.text.as_str(), u.state().look.count), ("Banana, Kiwi", 2));
    u.type_text("g");
    assert_eq!(many(&u), [1, 5], "typing on the closed trigger would replace them");
    u.key(Key::Enter);
    assert_eq!(active(&u).as_deref(), Some("Banana"), "opens on the first chosen");
    u.key(Key::End);
    u.tab();
    assert_eq!((many(&u), u.focused().as_deref()), (vec![1, 5], Some("After")), "Tab only leaves");
}

#[test]
fn react_aria_keep_open_overrides_both_ways() {
    let mut u = on_trigger(S { keep_open: Some(true), ..S::default() });
    u.key(Key::Enter);
    u.key(Key::Enter);
    assert_eq!((u.state().one, is_open(&u)), (Some(0), true));
    let mut u = on_trigger(S { keep_open: Some(false), multiple: true, ..S::default() });
    u.key(Key::Enter);
    u.key(Key::Enter);
    assert_eq!((many(&u), is_open(&u)), (vec![0], false));
}

// --- screen readers -------------------------------------------------------------------------

#[test]
fn a_screen_reader_can_open_choose_and_close() {
    let mut u = user(S::default());
    u.at("Fruit", Action::Expand);
    assert!(is_open(&u));
    assert_eq!(active(&u).as_deref(), Some("Apple"));
    u.at("Cherry", Action::Click);
    assert_eq!((u.state().one, is_open(&u)), (Some(3), false));
    assert!(on_the_trigger(&u));
    let combobox = u.get_by_role(Role::ComboBox).accesskit_node().locate();
    let ask = |u: &mut User<'_, S>, action| {
        u.harness().event(Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action,
            target_node: combobox.0,
            target_tree: combobox.1,
            data: None,
        }));
        u.settle();
    };
    ask(&mut u, Action::Click);
    assert!(is_open(&u));
    ask(&mut u, Action::Collapse);
    assert!(!is_open(&u));
    assert_eq!(u.state().one, Some(3));
}

#[test]
fn apg_select_session() {
    let mut u = on_trigger(S { one: Some(1), ..S::default() });
    u.key(Key::Enter);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.type_text("k");
    u.key(Key::Enter);
    u.key(Key::Escape);
    assert_snapshot!("sr_select", u.sr().log().join("\n"));
}

// --- placement, containers, changes ---------------------------------------------------------

#[test]
fn the_popup_is_as_wide_as_the_trigger_and_fits_the_window() {
    let mut u = on_trigger(S { items: numbered(100), top: 250.0, ..S::default() });
    u.key(Key::Enter);
    let (t, l) = (trigger(&u), u.get_by_role(Role::ListBox).rect());
    assert!((l.width() - t.width()).abs() < 1.0, "{l:?} under {t:?}");
    assert!(l.bottom() <= t.top(), "more room above: {l:?} {t:?}");
    let screen = u.ctx.content_rect();
    assert!(screen.contains_rect(l), "{l:?} in {screen:?}");
    // Just under a full list of room: it gets lower, and isn't put beside the trigger.
    for height in [120.0, 160.0, 200.0] {
        let h = Harness::builder().with_size(egui::vec2(500.0, height)).build_ui_state(scene, S { items: numbered(100), ..S::default() });
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        u.tab_to("Fruit");
        u.key(Key::Enter);
        let (t, l) = (trigger(&u), u.get_by_role(Role::ListBox).rect());
        assert!(l.top() >= t.bottom() && (l.left() - t.left()).abs() < 1.0, "{height}: {l:?} {t:?}");
    }
    // Hardly any room on either side: it shrinks, and still scrolls to the end.
    let h = Harness::builder().with_size(egui::vec2(300.0, 150.0)).build_ui_state(scene, S { items: numbered(100), top: 20.0, ..S::default() });
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab_to("Fruit");
    u.key(Key::End);
    let l = u.get_by_role(Role::ListBox).rect();
    assert!(u.ctx.content_rect().contains_rect(l), "{l:?}");
    assert!(l.expand(0.5).contains_rect(u.get_by_role_and_label(Role::ListBoxOption, "Row 99").rect()));
}

#[test]
fn a_long_list_opens_with_the_chosen_option_in_view() {
    let mut u = on_trigger(S { items: numbered(10_000), one: Some(7_000), ..S::default() });
    for _ in 0..3 {
        u.key(Key::Enter);
        let l = u.get_by_role(Role::ListBox).rect();
        assert!(l.expand(0.5).contains_rect(u.get_by_role_and_label(Role::ListBoxOption, "Row 7000").rect()));
        u.key(Key::Home);
        u.key(Key::Escape);
    }
}

#[test]
fn a_select_that_disappears_while_open_leaves_nothing_behind() {
    let mut u = on_trigger(S::default());
    u.key(Key::Enter);
    u.state_mut().hidden = true;
    u.settle();
    assert!(!is_open(&u));
    u.state_mut().hidden = false;
    u.settle();
    assert!(!is_open(&u), "it doesn't come back open");
    u.click("After");
    assert_eq!(u.state().after, 1, "the page is usable");
}

#[test]
fn options_that_change_while_open_keep_the_list_usable() {
    let mut u = on_trigger(S { one: Some(1), ..S::default() });
    u.key(Key::Enter);
    u.state_mut().items = Collection::new([0usize, 3, 4].map(|i| Item::new(i, FRUIT[i])).to_vec());
    u.settle();
    assert_eq!(active(&u).as_deref(), Some("Cherry"));
    u.key(Key::Enter);
    assert_eq!(u.state().one, Some(3));
}

#[test]
fn base_ui_in_a_dialog_escape_closes_the_list_first() {
    #[derive(Default)]
    struct D(bool, Option<usize>);
    let items = fruit();
    let h = Harness::builder().build_ui_state(
        move |ui, s: &mut D| {
            let ctx = ui.ctx().clone();
            let D(open, one) = s;
            Dialog::new("d", open).label("Pick").show(&ctx, |ui, _| {
                Select::single("Fruit", &items, one).show(ui, |ui, s| drop(ui.label(format!("[{}]", s.text))), |ui, i, _| drop(ui.label(&i.label)));
            });
        },
        D(true, None),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u.key(Key::Enter);
    u.key(Key::ArrowDown);
    u.key(Key::Escape);
    assert!(u.state().0 && u.query_by_role(Role::ListBox).is_none(), "only the list");
    u.key(Key::Enter);
    let at = u.get_by_role_and_label(Role::ListBoxOption, "Cherry").rect().center();
    u.click_at(at);
    assert_eq!((u.state().0, u.state().1), (true, Some(3)), "a press in the list isn't outside the dialog");
    u.key(Key::Escape);
    assert!(!u.state().0);
}

#[test]
fn in_a_toolbar_it_is_one_item() {
    let items = fruit();
    let h = Harness::builder().build_ui_state(
        move |ui, one: &mut Option<usize>| {
            Toolbar::new("Tools").show(ui, |ui| {
                ui.horizontal(|ui| {
                    bisque_ui::Button::new("Cut").show(ui, |ui, _| ui.label("Cut"));
                    Select::single("Fruit", &items, one).placeholder("-").show(ui, |ui, s| drop(ui.label(&s.text)), |ui, i, _| drop(ui.label(&i.label)));
                    bisque_ui::Button::new("Paste").show(ui, |ui, _| ui.label("Paste"));
                });
            });
        },
        None,
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab_to("Cut");
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Fruit"));
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((*u.state(), u.focused().as_deref()), (Some(1), Some("Fruit")));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Paste"));
}

// --- battle ---------------------------------------------------------------------------------

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Against a model a few lines long: open, move, choose, leave.
#[test]
fn random_keys_match_the_model() {
    let on = [0usize, 1, 3, 4, 5];
    for seed in 1..=25u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut u = on_trigger(S::default());
        let (mut open, mut at, mut one) = (false, 0usize, None::<usize>);
        let place = |one: Option<usize>| one.and_then(|k| on.iter().position(|x| *x == k));
        for step in 0..40 {
            let key = [Key::ArrowDown, Key::ArrowUp, Key::Home, Key::End, Key::Enter, Key::Space, Key::Escape][r.next(7)];
            u.key(key);
            match (open, key) {
                (false, Key::Escape) => {}
                (false, _) => {
                    open = true;
                    at = match key {
                        Key::Home => 0,
                        Key::End => 4,
                        Key::ArrowUp => place(one).unwrap_or(4),
                        _ => place(one).unwrap_or(0),
                    };
                }
                (true, Key::ArrowDown) => at = (at + 1).min(4),
                (true, Key::ArrowUp) => at = at.saturating_sub(1),
                (true, Key::Home) => at = 0,
                (true, Key::End) => at = 4,
                (true, Key::Escape) => open = false,
                (true, _) => {
                    one = Some(on[at]);
                    open = false;
                }
            }
            assert_eq!((is_open(&u), u.state().one), (open, one), "seed {seed} step {step} {key:?}");
            assert_eq!(active(&u), open.then(|| FRUIT[on[at]].to_owned()), "seed {seed} step {step} {key:?}");
            assert!(open || on_the_trigger(&u), "seed {seed} step {step}: focus is never lost");
        }
    }
}

#[test]
fn a_storm_of_input_keeps_the_tree_valid_and_leaves_nothing_open() {
    let keys = [Key::ArrowDown, Key::ArrowUp, Key::Home, Key::End, Key::PageDown, Key::Space, Key::Enter, Key::Escape, Key::A, Key::Tab];
    let mods = [Modifiers::NONE, Modifiers::NONE, Modifiers::SHIFT, Modifiers::COMMAND, Modifiers::ALT];
    for seed in 1..=10u64 {
        let mut r = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let mut u = user(S { multiple: seed % 2 == 0, ..S::default() });
        for step in 0..100 {
            let at = egui::pos2(r.next(200) as f32, r.next(200) as f32);
            match r.next(10) {
                0..=3 => u.chord(mods[r.next(mods.len())], keys[r.next(keys.len())]),
                4 => u.click_at(at),
                5 => {
                    u.press_at(at, PointerButton::Primary);
                    let to = egui::pos2(r.next(200) as f32, r.next(200) as f32);
                    u.release_at(to, PointerButton::Primary);
                }
                6 => u.tap_at(at),
                7 => u.type_text(["a", "b", "g", " ", "zz"][r.next(5)]),
                8 => u.wheel_at(at, egui::vec2(0.0, r.next(200) as f32 - 100.0)),
                _ => {
                    let (n, odd) = (r.next(30), r.next(5) + 2);
                    u.state_mut().one = None;
                    u.state_mut().many = Selection::new();
                    u.state_mut().items = Collection::new((0..n).map(|i| Item::new(i, format!("{} {i}", FRUIT[i % 6])).disabled(i % odd == 0)).collect());
                    u.settle();
                }
            }
            let s = u.state();
            assert!(many(&u).iter().chain(&s.one).all(|k| !s.items.item(k).unwrap().disabled), "seed {seed} step {step}");
        }
        u.key(Key::Escape);
        assert!(!is_open(&u), "seed {seed}");
        let before = u.state().after;
        u.click("After");
        assert_eq!(u.state().after, before + 1, "seed {seed}: the page works");
    }
}

#[test]
fn speed_a_ten_thousand_option_select_stays_fast_open_and_closed() {
    let mut h = harness(S { items: numbered(10_000), one: Some(5_000), ..S::default() });
    for _ in 0..2 {
        h.key_press(Key::Tab);
    }
    h.run_steps(3);
    for open in [false, true] {
        if open {
            h.key_press(Key::Enter);
            h.run_steps(3);
        }
        let start = std::time::Instant::now();
        for _ in 0..60 {
            if open {
                h.event(Event::Key { key: Key::ArrowDown, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE });
            }
            h.step();
        }
        let per = start.elapsed() / 60;
        eprintln!("select, 10k options, open {open}: {per:?} per frame");
        assert!(per < std::time::Duration::from_millis(8), "open {open}: {per:?} per frame");
    }
}

#[test]
fn how_it_was_chosen_is_reported() {
    let mut u = user(S::default());
    u.at("Fruit", Action::Click);
    u.at("Apple", Action::Click);
    assert_eq!(u.state().log, [format!("changed {:?}", PointerType::Virtual)]);
}
