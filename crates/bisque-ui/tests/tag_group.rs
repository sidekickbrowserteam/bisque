//! TagGroup (Phase 2, group 7, step 4): cases ported from React Aria (`TagGroup.test.js`), plus
//! battle, stress and model tests.

use bisque_test::{assert_snapshot, User};
use bisque_ui::core::locale::Direction;
use bisque_ui::core::{SelectionConfig, SelectionMode};
use bisque_ui::{Collection, Item, Locale, Selection, Tag, TagGroup, Toolbar};
use egui::accesskit::{Action, Role};
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    tags: Collection<usize>,
    mode: SelectionMode,
    follow: bool,
    actions: bool,
    removable: bool,
    /// The app takes removed tags out.
    applies: bool,
    disabled: bool,
    rtl: bool,
    width: f32,
    description: &'static str,
    one: Option<usize>,
    many: Selection<usize>,
    log: Vec<String>,
    left: Vec<String>,
    /// Tags that looked hovered, pressed or current, and focus rings.
    hovered: Vec<usize>,
    pressed: Vec<usize>,
    rings: usize,
}

fn animals(off: &[usize]) -> Collection<usize> {
    Collection::new(["Cat", "Dog", "Kangaroo"].iter().enumerate().map(|(i, l)| Item::new(i, *l).disabled(off.contains(&i))).collect())
}

fn numbered(n: usize) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, format!("Tag {i}"))).collect())
}

impl Default for S {
    fn default() -> Self {
        S {
            tags: animals(&[]),
            mode: SelectionMode::None,
            follow: false,
            actions: false,
            removable: true,
            applies: true,
            disabled: false,
            rtl: false,
            width: 400.0,
            description: "",
            one: None,
            many: Selection::new(),
            log: Vec::new(),
            left: Vec::new(),
            hovered: Vec::new(),
            pressed: Vec::new(),
            rings: 0,
        }
    }
}

fn face(ui: &mut egui::Ui, item: &Item<usize>, tag: &mut Tag) {
    egui::Frame::new().inner_margin(4).show(ui, |ui| {
        ui.label(&item.label);
        tag.remove(ui, |ui, _| drop(ui.label("x")));
    });
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    bisque_ui::Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let S { tags, mode, follow, actions, removable, applies, disabled, width, description, one, many, log, hovered, pressed, rings, .. } = s;
    hovered.clear();
    pressed.clear();
    *rings = 0;
    ui.scope(|ui| {
        ui.set_max_width(*width);
        let group = match mode {
            SelectionMode::None => TagGroup::new("Animals", tags),
            SelectionMode::Single => TagGroup::single("Animals", tags, one),
            SelectionMode::Multiple => TagGroup::multiple("Animals", tags, many),
        };
        let group = group.follow_focus(*follow).actions(*actions).removable(*removable).disabled(*disabled).description(*description);
        let out = group.show(ui, |ui, item, tag| {
            if tag.hovered {
                hovered.push(item.key);
            }
            if tag.pressed {
                pressed.push(item.key);
            }
            *rings += usize::from(tag.focus_visible);
            if item.label == "Dog" {
                tag.describe("Barks.");
            }
            face(ui, item, tag);
        });
        if out.changed.is_some() {
            log.push("changed".to_owned());
        }
        if let Some((k, how)) = out.action {
            log.push(format!("action {k} {how:?}"));
        }
        if !out.removed.is_empty() {
            log.push(format!("removed {:?}", out.removed));
            if *applies {
                *tags = Collection::new(tags.items().iter().filter(|t| !out.removed.contains(&t.key)).cloned().collect());
            }
        }
    });
    let left = ui.input(|i| {
        let of = |e: &Event| match e {
            Event::Key { key, pressed: true, .. } => Some(format!("{key:?}")),
            _ => None,
        };
        i.events.iter().filter_map(of).collect::<Vec<_>>()
    });
    s.left.extend(left);
    bisque_ui::Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn harness(s: S) -> Harness<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(420.0, 300.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    h
}

fn user(s: S) -> User<'static, S> {
    User::new(harness(s))
}

fn on_tags(s: S) -> User<'static, S> {
    let mut u = user(s);
    u.tab_to("Animals");
    u
}

fn at(u: &User<'_, S>) -> Option<String> {
    let focused = u.query_by_role(Role::Grid)?.accesskit_node();
    focused.active_descendant().and_then(|n| n.label())
}

fn shown(u: &User<'_, S>) -> Vec<String> {
    u.query_all_by_role(Role::GridCell).filter_map(|n| n.accesskit_node().label()).collect()
}

fn many(u: &User<'_, S>) -> Vec<usize> {
    let s = u.state();
    s.many.keys_in_order(&s.tags, &SelectionConfig::MULTIPLE).copied().collect()
}

fn log(u: &mut User<'_, S>) -> Vec<String> {
    std::mem::take(&mut u.state_mut().log)
}

fn press(key: Key) -> [Event; 2] {
    [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE })
}

// --- what it says ---------------------------------------------------------------------------

#[test]
fn react_aria_the_group_and_its_tags_say_what_they_are() {
    let u = on_tags(S { mode: SelectionMode::Multiple, many: Selection::from_keys([1]), tags: animals(&[2]), description: "Your pets.", ..S::default() });
    assert_snapshot!("tree_tags", bisque_test::tree(&u.root().accesskit_node()));
    let group = u.get_by_role(Role::Grid).accesskit_node();
    assert!(group.is_multiselectable());
    assert_eq!((group.data().row_count(), group.data().column_count()), (Some(3), Some(1)));
}

#[test]
fn react_aria_a_description_is_joined_with_the_hint_to_remove() {
    let mut u = user(S::default());
    let about = |u: &User<'_, S>, name: &str| u.get_by_role_and_label(Role::GridCell, name).accesskit_node().description();
    assert_eq!(about(&u, "Dog").as_deref(), Some("Barks. Press Delete to remove tag."));
    assert_eq!(about(&u, "Cat").as_deref(), Some("Press Delete to remove tag."));
    u.state_mut().removable = false;
    u.settle();
    assert_eq!((about(&u, "Dog").as_deref(), about(&u, "Cat")), (Some("Barks."), None));
    assert!(!u.exists("Remove Cat"));
}

#[test]
fn react_aria_tag_group_session() {
    let mut u = user(S { mode: SelectionMode::Multiple, ..S::default() });
    u.tab_to("Animals");
    u.key(Key::Space);
    u.key(Key::ArrowRight);
    u.key(Key::Delete);
    u.settle();
    u.tab();
    u.key(Key::Enter);
    u.settle();
    u.key(Key::Backspace);
    u.settle();
    assert_snapshot!("sr_tags", u.sr().log().join("\n"));
}

// --- keyboard -------------------------------------------------------------------------------

#[test]
fn react_aria_one_tab_stop_then_the_current_tags_button() {
    let mut u = user(S { applies: false, ..S::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!((u.focused().as_deref(), at(&u).as_deref()), (Some("Animals"), Some("Cat")));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Remove Cat"));
    u.key(Key::Space);
    assert_eq!(log(&mut u), ["removed [0]"]);
    assert_eq!(u.focused().as_deref(), Some("Remove Cat"), "the app kept it");
    u.key(Key::Delete);
    assert_eq!(log(&mut u), ["removed [0]"], "works from the button too");
    u.tab_to("After");
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Animals"));
    u.key(Key::ArrowRight);
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Remove Dog"));
    u.shift_tab();
    assert_eq!((u.focused().as_deref(), at(&u).as_deref()), (Some("Animals"), Some("Dog")));
    u.key(Key::Delete);
    assert_eq!(log(&mut u), ["removed [1]"]);
}

#[test]
fn react_aria_arrows_go_round_and_up_and_down_work_too() {
    let mut u = on_tags(S { tags: animals(&[1]), ..S::default() });
    for (key, expected) in [
        (Key::ArrowRight, "Kangaroo"),
        (Key::ArrowRight, "Cat"),
        (Key::ArrowLeft, "Kangaroo"),
        (Key::Home, "Cat"),
        (Key::ArrowDown, "Kangaroo"),
        (Key::ArrowUp, "Cat"),
        (Key::End, "Kangaroo"),
        (Key::C, "Kangaroo"),
    ] {
        u.key(key);
        assert_eq!(at(&u).as_deref(), Some(expected), "{key:?}");
    }
    u.type_text("c");
    assert_eq!(at(&u).as_deref(), Some("Cat"));
    let mut u = on_tags(S { rtl: true, ..S::default() });
    u.key(Key::ArrowLeft);
    assert_eq!(at(&u).as_deref(), Some("Dog"));
    let x = |name: &str| u.get_by_role_and_label(Role::GridCell, name).rect().left();
    assert!(x("Cat") > x("Dog") && x("Dog") > x("Kangaroo"), "the first tag is on the right");
}

#[test]
fn react_aria_removing_moves_on_and_the_last_one_leaves_focus_on_the_group() {
    let mut u = on_tags(S::default());
    u.key(Key::ArrowRight);
    u.key(Key::Backspace);
    u.settle();
    assert_eq!((shown(&u).join(" ").as_str(), at(&u).as_deref()), ("Cat Kangaroo", Some("Kangaroo")));
    u.key(Key::Delete);
    u.settle();
    assert_eq!(at(&u).as_deref(), Some("Cat"));
    u.key(Key::Delete);
    u.settle();
    assert_eq!((u.focused().as_deref(), at(&u)), (Some("Animals"), None));
    assert_eq!(u.get_by_label("Animals").accesskit_node().role(), Role::Group, "without rows it is no grid");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Before"), "an empty group is no Tab stop");
}

#[test]
fn react_aria_holding_the_key_goes_on_removing() {
    let mut u = on_tags(S::default());
    u.hold(Key::Backspace, 3);
    u.let_go(Key::Backspace);
    assert_eq!(log(&mut u), ["removed [0]", "removed [1]", "removed [2]"]);
}

#[test]
fn holding_enter_or_space_acts_once() {
    let mut u = on_tags(S { actions: true, ..S::default() });
    u.hold(Key::Enter, 3);
    u.let_go(Key::Enter);
    assert_eq!(log(&mut u), ["action 0 Keyboard"]);
    let mut u = on_tags(S { mode: SelectionMode::Multiple, ..S::default() });
    u.hold(Key::Space, 4);
    u.let_go(Key::Space);
    assert_eq!(many(&u), [0]);
}

#[test]
fn a_disabled_tag_looks_neither_hovered_nor_pressed_and_does_nothing() {
    let mut u = user(S { mode: SelectionMode::Multiple, tags: animals(&[1]), ..S::default() });
    let pos = u.get_by_role_and_label(Role::GridCell, "Dog").rect().left_center() + egui::vec2(2.0, 0.0);
    u.hover_at(pos);
    u.touch_down(pos);
    assert!(u.state().hovered.is_empty() && u.state().pressed.is_empty());
    u.touch_up(pos);
    u.click_at(pos);
    u.at("Dog", Action::Click);
    assert!(many(&u).is_empty() && log(&mut u).is_empty());
}

#[test]
fn a_press_on_a_button_the_app_ignores_changes_nothing_else() {
    for from in ["Animals", "After"] {
        let mut u = on_tags(S { applies: false, ..S::default() });
        u.tab_to(from);
        let button = u.rect("Remove Dog").center();
        u.touch_down(button);
        assert_ne!(u.focused().as_deref(), Some("Animals"), "from {from}: the press is the button's");
        u.touch_up(button);
        u.settle();
        assert_eq!((log(&mut u), u.focused().as_deref()), (vec!["removed [1]".to_owned()], Some("Remove Dog")), "from {from}");
    }
}

#[test]
fn react_aria_when_the_rest_is_disabled_the_group_keeps_focus() {
    let mut u = on_tags(S { tags: animals(&[0, 1]), ..S::default() });
    assert_eq!(at(&u).as_deref(), Some("Kangaroo"));
    u.key(Key::Backspace);
    u.settle();
    assert_eq!((u.focused().as_deref(), at(&u), shown(&u).len()), (Some("Animals"), None, 2));
}

#[test]
fn react_aria_disabled_tags_cannot_be_removed() {
    let mut u = user(S { tags: animals(&[1]), ..S::default() });
    u.click("Remove Dog");
    u.at("Remove Dog", Action::Click);
    assert!(u.get_by_label("Remove Dog").accesskit_node().is_disabled());
    let mut all = on_tags(S { tags: animals(&[0, 1, 2]), ..S::default() });
    all.key(Key::Backspace);
    assert_eq!((log(&mut u).len(), log(&mut all).len()), (0, 0));
    let mut off = user(S { disabled: true, ..S::default() });
    off.tab_to("Before");
    off.tab();
    assert_eq!(off.focused().as_deref(), Some("After"));
    off.click("Remove Cat");
    off.click("Cat");
    assert_eq!(log(&mut off).len(), 0);
}

#[test]
fn a_selected_tag_takes_the_others_along_but_its_button_does_not() {
    let mut u = on_tags(S { mode: SelectionMode::Multiple, many: Selection::from_keys([0, 2]), ..S::default() });
    u.click("Remove Kangaroo");
    u.settle();
    assert_eq!((log(&mut u), shown(&u).len()), (vec!["removed [2]".to_owned()], 2));
    let mut u = on_tags(S { mode: SelectionMode::Multiple, many: Selection::from_keys([0, 2]), ..S::default() });
    u.key(Key::Delete);
    u.settle();
    assert_eq!((log(&mut u), at(&u).as_deref()), (vec!["removed [0, 2]".to_owned()], Some("Dog")));
}

#[test]
fn react_aria_tags_can_be_selected() {
    let mut u = on_tags(S { mode: SelectionMode::Multiple, ..S::default() });
    u.key(Key::Space);
    u.click("Kangaroo");
    assert_eq!(many(&u), [0, 2]);
    u.key(Key::Enter);
    assert_eq!(many(&u), [0]);
    u.chord(Modifiers::COMMAND, Key::A);
    assert_eq!(many(&u), [0, 1, 2]);
    u.key(Key::Escape);
    assert!(many(&u).is_empty());
    let mut u = on_tags(S { mode: SelectionMode::Single, follow: true, ..S::default() });
    u.key(Key::ArrowRight);
    assert_eq!(u.state().one, Some(1));
}

#[test]
fn react_aria_actions_run_on_a_press_or_on_enter_and_a_double_click() {
    let mut u = on_tags(S { actions: true, ..S::default() });
    u.key(Key::Enter);
    u.click("Dog");
    assert_eq!(log(&mut u), ["action 0 Keyboard", "action 1 Mouse"]);
    let mut u = on_tags(S { actions: true, mode: SelectionMode::Multiple, follow: true, ..S::default() });
    u.click("Dog");
    assert_eq!(log(&mut u), ["changed"]);
    u.click("Dog");
    u.key(Key::Enter);
    assert_eq!(log(&mut u), ["action 1 Mouse", "action 1 Keyboard"]);
}

#[test]
fn keys_the_group_does_not_use_reach_the_app() {
    let mut u = on_tags(S { removable: false, ..S::default() });
    u.state_mut().left.clear();
    for key in [Key::Escape, Key::Space, Key::Enter, Key::Delete, Key::Backspace, Key::PageDown] {
        u.key(key);
    }
    u.chord(Modifiers::ALT, Key::ArrowRight);
    assert_eq!(u.state().left, ["Escape", "Space", "Enter", "Delete", "Backspace", "PageDown", "ArrowRight"]);
    u.state_mut().removable = true;
    u.state_mut().left.clear();
    u.chord(Modifiers::COMMAND, Key::Backspace);
    assert_eq!((u.state().left.len(), log(&mut u).len()), (1, 0), "with Ctrl it is another key");
    u.key(Key::ArrowRight);
    u.key(Key::Delete);
    assert_eq!(u.state().left.len(), 1);
}

#[test]
fn an_arrow_on_the_button_goes_back_to_the_tags() {
    let mut u = on_tags(S::default());
    u.tab();
    u.key(Key::ArrowRight);
    assert_eq!((u.focused().as_deref(), at(&u).as_deref()), (Some("Animals"), Some("Dog")));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Remove Dog"));
    u.key(Key::Enter);
    u.settle();
    assert_eq!((u.focused().as_deref(), at(&u).as_deref()), (Some("Animals"), Some("Kangaroo")), "its button went away with it");
}

// --- pointer --------------------------------------------------------------------------------

#[test]
fn react_aria_only_tags_that_do_something_look_hovered_and_pressed() {
    for (mode, expected) in [(SelectionMode::None, vec![]), (SelectionMode::Single, vec![1])] {
        let mut u = user(S { mode, ..S::default() });
        let pos = u.get_by_role_and_label(Role::GridCell, "Dog").rect().left_center() + egui::vec2(2.0, 0.0);
        u.hover_at(pos);
        assert_eq!(u.state().hovered, expected);
        u.touch_down(pos);
        assert_eq!(u.state().pressed, expected);
        u.touch_up(pos);
        assert_eq!((u.focused().as_deref(), at(&u).as_deref(), u.state().rings), (Some("Animals"), Some("Dog"), 0), "it becomes current");
        u.key(Key::ArrowRight);
        assert_eq!(u.state().rings, 1);
    }
}

#[test]
fn react_aria_the_button_removes_and_the_next_tag_becomes_current() {
    let mut u = user(S { mode: SelectionMode::Multiple, ..S::default() });
    u.click("Remove Dog");
    u.settle();
    assert_eq!((log(&mut u), shown(&u).join(" ")), (vec!["removed [1]".to_owned()], "Cat Kangaroo".to_owned()), "and nothing was selected");
    assert_eq!((u.focused().as_deref(), at(&u).as_deref()), (Some("Animals"), Some("Kangaroo")));
    u.tap("Remove Kangaroo");
    u.settle();
    assert_eq!(shown(&u), ["Cat"]);
}

#[test]
fn a_finger_that_moves_away_and_back_presses_nothing() {
    let mut u = user(S { mode: SelectionMode::Multiple, ..S::default() });
    let from = u.get_by_role_and_label(Role::GridCell, "Dog").rect().left_center() + egui::vec2(2.0, 0.0);
    u.touch_down(from);
    for y in [10.0, 20.0, 10.0, 0.0] {
        u.harness().event(Event::PointerMoved(from + egui::vec2(0.0, y)));
        u.harness().step();
    }
    u.touch_up(from);
    assert!(many(&u).is_empty(), "it scrolled");
    u.tap_at(from);
    assert_eq!(many(&u), [1]);
}

#[test]
fn a_screen_readers_click_takes_the_focus_along() {
    let mut u = user(S { mode: SelectionMode::Multiple, ..S::default() });
    u.tab_to("Before");
    u.at("Dog", Action::Click);
    u.settle();
    assert_eq!((many(&u), u.focused().as_deref(), at(&u).as_deref()), (vec![1], Some("Animals"), Some("Dog")));
}

#[test]
fn a_screen_reader_can_focus_choose_and_remove() {
    let mut u = user(S { mode: SelectionMode::Multiple, ..S::default() });
    u.at("Dog", Action::Focus);
    u.settle();
    assert_eq!((u.focused().as_deref(), at(&u).as_deref()), (Some("Animals"), Some("Dog")));
    u.at("Cat", Action::Click);
    assert_eq!(many(&u), [0]);
    u.at("Remove Cat", Action::Click);
    u.settle();
    assert_eq!((shown(&u).join(" ").as_str(), at(&u).as_deref()), ("Dog Kangaroo", Some("Dog")));
    let plain = user(S::default());
    let cat = plain.get_by_role_and_label(Role::GridCell, "Cat").accesskit_node();
    assert!(!cat.data().supports_action(Action::Click), "nothing to press");
}

// --- layout ---------------------------------------------------------------------------------

#[test]
fn tags_wrap_and_are_never_shown_in_the_wrong_place() {
    for rtl in [false, true] {
        let mut u = user(S { tags: numbered(30), width: 200.0, rtl, ..S::default() });
        let check = |u: &User<'_, S>, n: usize| {
            let rects: Vec<egui::Rect> = u.query_all_by_role(Role::GridCell).map(|n| n.rect()).collect();
            assert_eq!(rects.len(), n);
            let bounds = u.get_by_label("Animals").rect();
            assert!(bounds.width() <= 200.5, "{bounds:?}");
            for (i, a) in rects.iter().enumerate() {
                assert!(bounds.expand(0.5).contains_rect(*a), "rtl {rtl}: tag {i} {a:?} in {bounds:?}");
                assert!(rects[i + 1..].iter().all(|b| !a.shrink(0.5).intersects(*b)), "rtl {rtl}: tag {i} overlaps");
            }
            assert!(rects.first().zip(rects.last()).is_none_or(|(a, b)| n < 10 || b.top() > a.bottom()), "several lines");
        };
        check(&u, 30);
        // Each of these frames has tags whose size isn't known yet, or lines that break elsewhere.
        for n in [31, 5, 40, 0, 12] {
            u.state_mut().tags = numbered(n);
            u.harness().step();
            check(&u, n);
        }
        u.state_mut().tags = Collection::new((0..12).map(|i| Item::new(i, format!("A longer tag {i}"))).collect());
        u.harness().step();
        check(&u, 12);
    }
}

#[test]
fn a_group_in_a_toolbar_is_one_of_its_items_and_two_with_one_name_stay_apart() {
    let tags = animals(&[]);
    let h = Harness::builder().with_size(egui::vec2(420.0, 300.0)).build_ui_state(
        move |ui, out: &mut Vec<(char, usize)>| {
            let removed = TagGroup::new("Animals", &tags).removable(true).show(ui, face).removed;
            out.extend(removed.into_iter().map(|k| ('a', k)));
            Toolbar::new("Tools").show(ui, |ui| {
                bisque_ui::Button::new("Cut").show(ui, |ui, _| ui.label("Cut"));
                let removed = TagGroup::new("Animals", &tags).removable(true).show(ui, face).removed;
                out.extend(removed.into_iter().map(|k| ('b', k)));
            });
        },
        Vec::new(),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab();
    u.key(Key::ArrowRight);
    u.key(Key::Delete);
    u.tab();
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Animals"));
    u.key(Key::ArrowLeft);
    u.key(Key::Delete);
    assert_eq!(*u.state(), [('a', 1), ('b', 2)]);
}

// --- battle ---------------------------------------------------------------------------------

#[test]
fn several_presses_in_one_slow_frame_remove_one_after_the_other() {
    let mut u = on_tags(S { tags: numbered(5), ..S::default() });
    u.one_frame([press(Key::Delete), press(Key::Delete), press(Key::ArrowRight), press(Key::Delete)].concat());
    u.settle();
    assert_eq!(log(&mut u), ["removed [0, 1, 3]"]);
    assert_eq!((shown(&u).join(" ").as_str(), at(&u).as_deref()), ("Tag 2 Tag 4", Some("Tag 4")));
}

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// The widget against a model a few lines long: a list and a place in it.
#[test]
fn keys_on_random_tags_match_the_model() {
    for seed in 1..=30u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let n = 1 + r.next(12);
        let mut u = on_tags(S { tags: numbered(n), width: [80.0, 400.0][r.next(2)], ..S::default() });
        let (mut left, mut at_) = ((0..n).collect::<Vec<_>>(), 0);
        for step in 0..30 {
            if left.is_empty() {
                break;
            }
            match r.next(6) {
                0 | 1 => {
                    u.key(Key::ArrowRight);
                    at_ = (at_ + 1) % left.len();
                }
                2 => {
                    u.key(Key::ArrowLeft);
                    at_ = (at_ + left.len() - 1) % left.len();
                }
                3 => {
                    u.key(Key::Delete);
                    left.remove(at_);
                    at_ = at_.min(left.len().saturating_sub(1));
                }
                4 => {
                    at_ = r.next(left.len());
                    u.click(&format!("Remove Tag {}", left[at_]));
                    left.remove(at_);
                    at_ = at_.min(left.len().saturating_sub(1));
                }
                _ => {
                    u.tab();
                    u.key(Key::Space);
                    left.remove(at_);
                    at_ = at_.min(left.len().saturating_sub(1));
                }
            }
            u.settle();
            let expected: Vec<String> = left.iter().map(|i| format!("Tag {i}")).collect();
            assert_eq!((shown(&u), at(&u)), (expected.clone(), expected.get(at_).cloned()), "seed {seed} step {step}");
            assert_eq!(u.focused().as_deref(), Some("Animals"), "seed {seed} step {step}");
        }
    }
}

/// Keys, clicks, taps, screen-reader actions and changing tags: every frame is linted by the
/// driver, nothing disabled is removed, and focus never gets stuck.
#[test]
fn a_storm_of_input_keeps_the_tree_valid() {
    let all = [
        Key::ArrowDown,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::Home,
        Key::End,
        Key::Space,
        Key::Enter,
        Key::Delete,
        Key::Backspace,
        Key::Escape,
        Key::A,
        Key::Tab,
    ];
    let mods = [Modifiers::NONE, Modifiers::NONE, Modifiers::NONE, Modifiers::SHIFT, Modifiers::COMMAND];
    for seed in 1..=10u64 {
        let mut r = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let mode = [SelectionMode::None, SelectionMode::Single, SelectionMode::Multiple][r.next(3)];
        let mut u = user(S { mode, follow: seed % 2 == 0, actions: seed % 3 == 0, applies: seed % 4 != 0, rtl: seed % 5 == 0, width: 150.0, ..S::default() });
        for step in 0..100 {
            let pos = egui::pos2(r.next(300) as f32, r.next(150) as f32);
            match r.next(8) {
                0..=3 => u.chord(mods[r.next(mods.len())], all[r.next(all.len())]),
                4 | 5 => u.click_at(pos),
                6 => u.tap_at(pos),
                _ => {
                    let (n, odd) = (r.next(20), r.next(5) + 2);
                    u.state_mut().many = Selection::new();
                    u.state_mut().tags = Collection::new((0..n).map(|i| Item::new(i, format!("Tag {i}")).disabled(i % odd == 0)).collect());
                    u.settle();
                }
            }
            let before = u.state().tags.items().iter().filter(|t| t.disabled).count();
            u.settle();
            assert_eq!(u.state().tags.items().iter().filter(|t| t.disabled).count(), before, "seed {seed} step {step}");
        }
        u.tab_to("Before");
        u.tab_to("After");
        assert_eq!(u.state().rings, 0, "seed {seed}: nothing stuck");
    }
}

#[test]
fn speed_three_hundred_tags_stay_fast() {
    let mut h = harness(S { tags: numbered(300), ..S::default() });
    h.key_press(Key::Tab);
    h.key_press(Key::Tab);
    h.run_steps(3);
    // The typical frame: one that the system interrupted says nothing about the tags.
    let mut frames: Vec<_> = (0..31)
        .map(|_| {
            let start = std::time::Instant::now();
            h.event(Event::Key { key: Key::ArrowRight, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE });
            h.step();
            start.elapsed()
        })
        .collect();
    frames.sort();
    let per = frames[15];
    eprintln!("300 tags, arrow held: {per:?} per frame");
    assert!(per < std::time::Duration::from_millis(16), "{per:?} per frame");
}
