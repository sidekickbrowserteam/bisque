//! The chips of a multiple Combobox (Phase 2, group 7, step 4): cases ported from Base UI
//! (`ComboboxChip`, `ComboboxChips`, `ComboboxChipRemove` and `ComboboxInput` tests).

use bisque_test::{assert_snapshot, User};
use bisque_ui::core::combobox::SelectReason;
use bisque_ui::core::locale::Direction;
use bisque_ui::core::SelectionConfig;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Collection, Combobox, Item, Locale, Selection};
use egui::accesskit::{Action, Role};
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    items: Collection<usize>,
    many: Selection<usize>,
    other: Selection<usize>,
    disabled: bool,
    rtl: bool,
    toggled: Vec<(usize, SelectReason)>,
}

fn fruit() -> Collection<usize> {
    Collection::new(["Apple", "Banana", "Cherry", "Damson"].iter().enumerate().map(|(i, l)| Item::new(i, *l)).collect())
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    bisque_ui::Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let out = Combobox::multiple("Fruit", &s.items, &mut s.many)
        .disabled(s.disabled)
        .chips(|ui, item, tag| {
            ui.label(&item.label);
            tag.remove(ui, |ui, _| drop(ui.label("x")));
        })
        .show(ui, &mut Wireframe);
    s.toggled.extend(out.toggled.map(|c| (c.value, c.reason)));
    ui.add_space(200.0);
    Combobox::multiple("Other", &s.items, &mut s.other).show(ui, &mut Wireframe);
}

fn user(chosen: &[usize]) -> User<'static, S> {
    with(S { items: fruit(), many: Selection::from_keys(chosen.iter().copied()), other: Selection::new(), disabled: false, rtl: false, toggled: vec![] })
}

fn with(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(400.0, 420.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    User::new(h)
}

fn on_input(chosen: &[usize]) -> User<'static, S> {
    let mut u = user(chosen);
    u.tab_to("Fruit");
    u
}

fn many(u: &User<'_, S>) -> Vec<usize> {
    let s = u.state();
    s.many.keys_in_order(&s.items, &SelectionConfig::MULTIPLE).copied().collect()
}

/// The chip that has focus.
fn chip(u: &User<'_, S>) -> Option<String> {
    let grid = u.query_by_role(Role::Grid)?.accesskit_node();
    (u.focused().as_deref() == Some("Fruit, chosen")).then(|| grid.active_descendant().and_then(|n| n.label())).flatten()
}

fn text(u: &User<'_, S>) -> String {
    u.get_by_role_and_label(Role::EditableComboBox, "Fruit").value().unwrap_or_default()
}

fn is_open(u: &User<'_, S>) -> bool {
    u.query_by_role(Role::ListBox).is_some()
}

#[test]
fn base_ui_arrows_go_to_the_chips_through_them_and_back() {
    let mut u = on_input(&[0, 1, 2]);
    for (key, expected) in [
        (Key::ArrowLeft, Some("Cherry")),
        (Key::ArrowLeft, Some("Banana")),
        (Key::ArrowLeft, Some("Apple")),
        (Key::ArrowLeft, Some("Apple")),
        (Key::ArrowRight, Some("Banana")),
        (Key::ArrowRight, Some("Cherry")),
        (Key::ArrowRight, None),
    ] {
        u.key(key);
        assert_eq!(chip(&u).as_deref(), expected, "{key:?}");
    }
    assert_eq!(u.focused().as_deref(), Some("Fruit"));
    u.key(Key::ArrowLeft);
    assert_eq!(chip(&u).as_deref(), Some("Cherry"), "always the last one");
}

#[test]
fn base_ui_the_arrows_are_mirrored_in_rtl() {
    let mut u = user(&[0, 1]);
    u.state_mut().rtl = true;
    u.tab_to("Fruit");
    u.key(Key::ArrowRight);
    assert_eq!(chip(&u).as_deref(), Some("Banana"));
    u.key(Key::ArrowRight);
    assert_eq!(chip(&u).as_deref(), Some("Apple"));
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Fruit"));
}

#[test]
fn base_ui_only_from_the_start_of_the_text() {
    let mut u = on_input(&[0]);
    u.type_text("ch");
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Fruit"), "the caret moved");
    u.key(Key::ArrowLeft);
    assert_eq!((chip(&u).as_deref(), is_open(&u)), (Some("Apple"), false), "the list closes");
}

#[test]
fn base_ui_backspace_in_the_empty_input_removes_the_last_chip() {
    let mut u = on_input(&[0, 2]);
    u.type_text("b");
    u.key(Key::Backspace);
    assert_eq!((many(&u), text(&u).as_str()), (vec![0, 2], ""), "that was the text's");
    u.key(Key::Backspace);
    assert_eq!((many(&u), u.focused().as_deref()), (vec![0], Some("Fruit")));
    u.key(Key::Backspace);
    u.key(Key::Backspace);
    assert_eq!((many(&u).len(), u.state().toggled.as_slice()), (0, &[(2, SelectReason::Removed), (0, SelectReason::Removed)][..]));
}

#[test]
fn base_ui_delete_and_backspace_remove_a_chip_and_go_to_the_next() {
    let mut u = on_input(&[0, 1, 2]);
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowLeft);
    u.key(Key::Delete);
    u.settle();
    assert_eq!((many(&u), chip(&u).as_deref()), (vec![0, 2], Some("Cherry")));
    u.key(Key::Backspace);
    u.settle();
    assert_eq!((many(&u), chip(&u).as_deref()), (vec![0], Some("Apple")), "the last one: the one before");
    u.key(Key::Backspace);
    u.settle();
    assert_eq!((many(&u).len(), u.focused().as_deref()), (0, Some("Fruit")), "none left: the input");
    assert_eq!(u.state().toggled, [1, 2, 0].map(|k| (k, SelectReason::Removed)));
}

#[test]
fn base_ui_enter_space_arrows_and_typing_go_back_to_the_input() {
    for key in [Key::Enter, Key::Space] {
        let mut u = on_input(&[0]);
        u.key(Key::ArrowLeft);
        u.key(key);
        assert_eq!((u.focused().as_deref(), is_open(&u), text(&u).as_str()), (Some("Fruit"), false, ""), "{key:?}");
    }
    for key in [Key::ArrowDown, Key::ArrowUp] {
        let mut u = on_input(&[0]);
        u.key(Key::ArrowLeft);
        u.key(key);
        u.settle();
        assert_eq!((u.focused().as_deref(), is_open(&u)), (Some("Fruit"), true), "{key:?}");
    }
    let mut u = on_input(&[0]);
    u.key(Key::ArrowLeft);
    u.type_text("ch");
    assert_eq!((u.focused().as_deref(), text(&u).as_str()), (Some("Fruit"), "ch"), "no letter is lost");
    u.key(Key::Home);
    u.key(Key::ArrowLeft);
    u.chord(Modifiers::COMMAND, Key::B);
    assert_eq!(chip(&u).as_deref(), Some("Apple"), "a shortcut leaves it");
}

#[test]
fn base_ui_a_chip_keeps_the_focus_through_shortcuts() {
    let mut u = on_input(&[0, 1]);
    u.key(Key::ArrowLeft);
    for m in [Modifiers::COMMAND, Modifiers::ALT] {
        u.chord(m, Key::C);
        assert_eq!(chip(&u).as_deref(), Some("Banana"), "{m:?}");
    }
    assert_eq!((many(&u), text(&u).as_str()), (vec![0, 1], ""));
}

#[test]
fn base_ui_backspace_removes_the_last_chip_after_coming_back_from_the_chips() {
    let mut u = on_input(&[0, 1, 2]);
    let at = u.get_by_role_and_label(Role::EditableComboBox, "Fruit").rect().center();
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowLeft);
    u.click_at(at);
    u.key(Key::Backspace);
    assert_eq!(many(&u), [0, 1]);
    u.key(Key::ArrowLeft);
    u.tab();
    u.tab_to("Fruit");
    u.key(Key::Backspace);
    assert_eq!(many(&u), [0]);
}

#[test]
fn base_ui_without_chips_left_stays_in_the_input_and_backspace_does_not_drop_a_hidden_choice() {
    let mut u = on_input(&[]);
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Fruit"));
    // Choices that aren't shown as chips can't be seen going (Base UI drops the last one).
    let mut s = S { items: fruit(), many: Selection::new(), other: Selection::from_keys([1, 2]), disabled: false, rtl: false, toggled: vec![] };
    s.items = fruit();
    let mut u = with(s);
    u.tab_to("Other");
    u.key(Key::ArrowLeft);
    u.key(Key::Backspace);
    assert_eq!(u.focused().as_deref(), Some("Other"));
    assert!(!u.state().other.is_empty() && u.state().other == Selection::from_keys([1, 2]));
}

#[test]
fn ariakit_removing_a_chip_keeps_what_is_being_typed() {
    let mut u = on_input(&[0, 1]);
    u.type_text("che");
    let at = u.rect("Remove Apple").center();
    u.click_at(at);
    assert_eq!((many(&u), text(&u).as_str()), (vec![1], "che"));
    assert_eq!(u.focused().as_deref(), Some("Fruit"));
}

#[test]
fn the_chips_are_no_tab_stop() {
    let mut u = user(&[0, 1]);
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Fruit"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Before"));
    u.tab();
    u.key(Key::ArrowLeft);
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Fruit"));
    u.key(Key::ArrowLeft);
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Before"));
}

#[test]
fn base_ui_a_press_on_the_chips_focuses_the_input_and_keeps_the_list() {
    let mut u = user(&[0, 1, 2]);
    u.click("Apple");
    assert_eq!((u.focused().as_deref(), many(&u).len(), is_open(&u)), (Some("Fruit"), 3, false));
    u.click("Remove Banana");
    assert_eq!((u.focused().as_deref(), many(&u), is_open(&u)), (Some("Fruit"), vec![0, 2], false));
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    let active = |u: &User<'_, S>| u.get_by_role_and_label(Role::EditableComboBox, "Fruit").accesskit_node().active_descendant().and_then(|n| n.label());
    let highlighted = active(&u);
    assert!(is_open(&u) && highlighted.is_some());
    u.click("Remove Apple");
    assert_eq!((many(&u), is_open(&u), u.focused().as_deref()), (vec![2], true, Some("Fruit")));
    assert_eq!(active(&u), highlighted, "the highlight stays");
    u.tap("Remove Cherry");
    assert_eq!((many(&u).len(), u.focused().as_deref()), (0, Some("Fruit")));
}

#[test]
fn base_ui_a_filtered_out_chip_can_be_removed() {
    let mut u = on_input(&[0, 1]);
    u.type_text("cherry");
    u.click("Remove Apple");
    assert_eq!((many(&u), text(&u).as_str(), is_open(&u)), (vec![1], "cherry", true));
}

#[test]
fn base_ui_a_disabled_combobox_has_disabled_chips() {
    let mut u = with(S { items: fruit(), many: Selection::from_keys([0]), other: Selection::new(), disabled: true, rtl: false, toggled: vec![] });
    u.click("Apple");
    u.click("Remove Apple");
    u.at("Remove Apple", Action::Click);
    assert_eq!((many(&u), u.focused()), (vec![0], None));
    assert!(u.get_by_label("Remove Apple").accesskit_node().is_disabled());
}

#[test]
fn a_screen_reader_can_remove_a_chip_and_hears_them() {
    let mut u = on_input(&[0, 1]);
    assert_snapshot!("tree_chips", bisque_test::tree(&u.root().accesskit_node()));
    u.at("Remove Apple", Action::Click);
    u.settle();
    assert_eq!((many(&u), u.focused().as_deref()), (vec![1], Some("Fruit")));
    u.spoken();
    u.key(Key::ArrowLeft);
    assert_eq!(u.spoken(), ["Fruit, chosen, table", "Banana, Press Delete to remove tag."]);
}

#[test]
fn a_screen_reader_that_removes_a_chip_from_elsewhere_lands_in_the_input() {
    let mut u = user(&[0, 1]);
    u.tab_to("Before");
    u.at("Remove Apple", Action::Click);
    u.settle();
    assert_eq!((many(&u), u.focused().as_deref()), (vec![1], Some("Fruit")));
}

#[test]
fn chips_that_come_and_go_change_no_other_state() {
    let mut u = user(&[]);
    u.tab_to("Other");
    u.type_text("ch");
    u.state_mut().many = Selection::from_keys([0, 1]);
    u.settle();
    let other = |u: &User<'_, S>| u.get_by_role_and_label(Role::EditableComboBox, "Other").value();
    assert_eq!((u.focused().as_deref(), other(&u).as_deref()), (Some("Other"), Some("ch")));
    u.state_mut().many = Selection::new();
    u.settle();
    assert_eq!((u.focused().as_deref(), other(&u).as_deref()), (Some("Other"), Some("ch")));
}

#[test]
fn a_press_on_a_popup_over_the_chips_is_not_theirs() {
    let items = fruit();
    let scene = move |ui: &mut egui::Ui, (above, many): &mut (Option<usize>, Selection<usize>)| {
        Combobox::new("Above", items.items(), above).show(ui, &mut Wireframe);
        Combobox::multiple("Fruit", &items, many).chips(|ui, item, _| drop(ui.label(&item.label))).show(ui, &mut Wireframe);
    };
    let h = Harness::builder().with_size(egui::vec2(400.0, 420.0)).build_ui_state(scene, (None, Selection::from_keys([0, 1, 2])));
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab_to("Above");
    u.key(Key::ArrowDown);
    let option = u.get_by_role_and_label(Role::ListBoxOption, "Apple").rect();
    let chips = u.get_by_role(Role::Grid).rect();
    let both = option.intersect(chips);
    assert!(both.is_positive(), "the popup covers the chips: {option:?} {chips:?}");
    u.click_at(both.center());
    assert_eq!((u.state().0, u.focused().as_deref()), (Some(0), Some("Above")));
}

#[test]
fn several_keys_in_one_slow_frame_all_count() {
    let press = |key| [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
    let mut u = on_input(&[0, 1, 2, 3]);
    u.one_frame([press(Key::Backspace), press(Key::Backspace)].concat());
    assert_eq!(many(&u), [0, 1]);
    u.key(Key::ArrowLeft);
    u.one_frame([press(Key::Delete), press(Key::Delete)].concat());
    u.settle();
    assert_eq!((many(&u).len(), u.focused().as_deref()), (0, Some("Fruit")));
}

/// Chips are placed by their sizes, which are known only once they were drawn: what is around them must
/// not be seen where it was without them, nor as if each were on a line of its own.
#[test]
fn what_is_around_the_chips_is_in_its_place_on_the_first_frame() {
    struct P {
        items: Collection<usize>,
        many: Selection<usize>,
        shown: bool,
        /// Where the text below is, each time it is laid out.
        below: Vec<f32>,
    }
    fn page(ui: &mut egui::Ui, p: &mut P) {
        if p.shown {
            Combobox::multiple("Fruit", &p.items, &mut p.many).chips(|ui, item, _| drop(ui.label(&item.label))).show(ui, &mut Wireframe);
        }
        p.below.push(ui.label("below").rect.top());
    }
    fn dialog(ui: &mut egui::Ui, p: &mut P) {
        let mut open = p.shown;
        bisque_ui::Dialog::new("d", &mut open).label("D").show(&ui.ctx().clone(), |ui, _| page(ui, p));
    }
    type Show = fn(&mut egui::Ui, &mut P);
    for (place, show) in [("page", page as Show), ("dialog", dialog)] {
        let p = P { items: fruit(), many: Selection::from_keys([0, 1, 2]), shown: false, below: vec![] };
        let mut h = Harness::builder().with_size(egui::vec2(400.0, 420.0)).build_ui_state(show, p);
        bisque_ui::install(&h.ctx);
        h.run_steps(4);
        for change in ["shown", "one more", "two fewer"] {
            match change {
                "shown" => h.state_mut().shown = true,
                "one more" => h.state_mut().many = Selection::from_keys([0, 1, 2, 3]),
                _ => h.state_mut().many = Selection::from_keys([1, 3]),
            }
            h.step();
            let first = *h.state().below.last().unwrap();
            h.run_steps(6);
            let stays = *h.state().below.last().unwrap();
            assert!((first - stays).abs() < 0.6, "{place}, {change}: {first}, then {stays}");
            let out = h.output();
            assert_eq!(out.platform_output.num_completed_passes, 1, "{place}, {change}: laid out twice for ever");
            assert!(!out.viewport_output[&egui::ViewportId::ROOT].repaint_delay.is_zero(), "{place}, {change}: asks for frames for ever");
        }
    }
}
