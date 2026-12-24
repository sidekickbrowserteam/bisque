//! RadioGroup: what the reference tests check that `radio.rs` doesn't (coverage plan, step 2).

use bisque_test::User;
use bisque_ui::{Button, Dialog, Item, RadioGroup};
use egui::accesskit::{Role, Toggled};
use egui::{vec2, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    value: Option<u8>,
    other: Option<u8>,
    disabled: [bool; 3],
    /// The app takes every change back.
    refuse: bool,
    open: bool,
    text: &'static str,
    note: String,
    changes: Vec<u8>,
}

type U = User<'static, S>;

const NAMES: [&str; 3] = ["Free", "Pro", "Team"];

fn items(prefix: &str, disabled: [bool; 3]) -> Vec<Item<u8>> {
    (0..3).map(|i| Item::new(i as u8, format!("{prefix}{}", NAMES[i])).disabled(disabled[i])).collect()
}

fn group(ui: &mut egui::Ui, s: &mut S) {
    let price = |k: &u8| if *k == 0 { String::new() } else { format!("{} a month", k * 10) };
    let before = s.value;
    let out = RadioGroup::new("Plan", &items("", s.disabled), &mut s.value).description(s.text).describe(&price).show(ui, |ui, it, _| {
        ui.label(it.label.as_str());
    });
    if let Some((k, _)) = out.changed {
        s.changes.push(k);
        if s.refuse {
            s.value = before;
        }
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    group(ui, s);
    // The same name and the same keys once more.
    RadioGroup::new("Plan", &items("Other ", [false; 3]), &mut s.other).show(ui, |ui, it, _| {
        let name = ui.label(it.label.as_str()).id;
        if it.key == 2 {
            ui.add(egui::TextEdit::singleline(&mut s.note).desired_width(60.0).id_salt("note")).labelled_by(name);
        }
    });
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn user(f: impl FnOnce(&mut S)) -> U {
    start(scene, f)
}

fn start(scene: fn(&mut egui::Ui, &mut S), f: impl FnOnce(&mut S)) -> U {
    let mut s = S::default();
    f(&mut s);
    let h = Harness::builder().with_size(vec2(400.0, 400.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn checked(u: &U) -> Vec<String> {
    let on = u.query_all_by_role(Role::RadioButton).filter(|n| n.accesskit_node().toggled() == Some(Toggled::True));
    on.map(|n| n.accesskit_node().label().unwrap_or_default()).collect()
}

#[test]
fn base_ui_the_group_and_each_radio_are_described() {
    let u = user(|s| s.text = "Change it any time.");
    let groups: Vec<_> = u.query_all_by_role(Role::RadioGroup).map(|n| n.accesskit_node().data().description().map(str::to_owned)).collect();
    assert_eq!(groups, [Some("Change it any time.".to_owned()), None]);
    let about = |n: &str| u.get_by_role_and_label(Role::RadioButton, n).accesskit_node().data().description().map(str::to_owned);
    assert_eq!((about("Free"), about("Pro"), about("Other Pro")), (None, Some("10 a month".to_owned()), None));
}

#[test]
fn radix_a_value_taken_away_unchecks_all_and_another_can_be_chosen() {
    let mut u = user(|s| s.value = Some(1));
    u.state_mut().value = None;
    u.settle();
    assert!(checked(&u).is_empty());
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Free"));
    u.click("Team");
    assert_eq!((u.state().value, checked(&u)), (Some(2), vec!["Team".to_owned()]));
}

#[test]
fn base_ui_the_app_may_refuse_a_change() {
    let mut u = user(|s| (s.value, s.refuse) = (Some(0), true));
    u.click("Pro");
    u.key(Key::ArrowDown);
    assert_eq!((u.state().value, checked(&u)), (Some(0), vec!["Free".to_owned()]));
    assert_eq!((u.state().changes.as_slice(), u.focused().as_deref()), ([1, 2].as_slice(), Some("Team")));
}

#[test]
fn base_ui_the_tab_stop_follows_what_can_be_used() {
    let mut u = user(|s| (s.value, s.disabled) = (Some(0), [true, false, false]));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Pro"));
    u.shift_tab();
    u.state_mut().disabled = [true, true, false];
    u.settle();
    u.tab_to("Team");
    u.state_mut().disabled = [true; 3];
    u.settle();
    assert_eq!(u.focused(), None, "the focused one can't be used any more");
    u.state_mut().disabled = [false; 3];
    u.settle();
    u.tab_to("Free");
}

#[test]
fn base_ui_a_focused_one_that_is_disabled_leaves_the_keys_working() {
    let mut u = user(|s| s.value = Some(1));
    u.tab_to("Pro");
    u.state_mut().disabled = [false, true, false];
    u.settle();
    u.key(Key::ArrowDown);
    assert_eq!(u.state().value, Some(1), "nothing changes behind the user's back");
    u.tab();
    assert!(u.focused().is_some_and(|f| f != "Pro"), "{:?}", u.focused());
}

#[test]
fn ariakit_two_groups_of_the_same_name_are_kept_apart() {
    let mut u = user(|_| {});
    u.click("Pro");
    u.click("Other Free");
    assert_eq!(checked(&u), ["Pro", "Other Free"]);
    u.key(Key::ArrowUp);
    assert_eq!(checked(&u), ["Pro", "Other Team"]);
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Pro"), "one Tab stop each");
}

#[test]
fn ariakit_typing_into_a_field_beside_a_radio_changes_no_choice() {
    let mut u = user(|s| s.other = Some(0));
    let field = u.get_by_role(Role::TextInput).rect().center();
    u.click_at(field);
    assert_eq!(u.state().other, Some(0), "the field was pressed, not the radio");
    u.type_text("a b");
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowUp);
    assert_eq!((u.state().note.as_str(), u.state().other), ("a b", Some(0)));
}

fn in_a_dialog(ui: &mut egui::Ui, s: &mut S) {
    if Button::new("Open").show(ui, |ui, _| ui.label("Open")).pressed.is_some() {
        s.open = true;
    }
    let mut open = s.open;
    Dialog::new("plans", &mut open).label("Plans").show(ui.ctx(), |ui, _| {
        group(ui, s);
        Button::new("Save").show(ui, |ui, _| ui.label("Save"));
    });
    s.open = open;
}

#[test]
fn react_aria_in_a_dialog_the_focus_starts_on_the_chosen_one_and_tab_goes_round() {
    let mut u = start(in_a_dialog, |s| s.value = Some(1));
    u.click("Open");
    u.settle();
    for want in ["Pro", "Save", "Pro"] {
        assert_eq!(u.focused().as_deref(), Some(want));
        u.tab();
    }
    u.key(Key::ArrowDown);
    u.shift_tab();
    assert_eq!(u.state().value, Some(1), "the focus was on Save");
}
