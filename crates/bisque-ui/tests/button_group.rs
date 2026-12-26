//! ButtonGroup: ported cases of React Spectrum `ButtonGroup` and React Aria `Group` (docs/changes/0114),
//! plus battle tests.

use bisque_test::User;
use bisque_ui::{Button, ButtonGroup, Orientation};
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::NodeT;
use egui_kittest::Harness;

struct S {
    names: Vec<&'static str>,
    room: f32,
    vertical: bool,
    stacks: bool,
    disabled: bool,
    pressed: Vec<&'static str>,
    /// What the group said about itself, each time it was laid out.
    said: Vec<bool>,
}

impl Default for S {
    fn default() -> Self {
        Self { names: vec!["One", "Two", "Three"], room: 300.0, vertical: false, stacks: true, disabled: false, pressed: vec![], said: vec![] }
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    ui.set_max_width(s.room);
    let group = ButtonGroup::new("Actions").orientation(if s.vertical { Orientation::Vertical } else { Orientation::Horizontal });
    let (names, pressed) = (&s.names, &mut s.pressed);
    let out = group.stacks(s.stacks).disabled(s.disabled).show(ui, |ui, _| {
        for name in names {
            if Button::new(*name).show(ui, |ui, _| ui.allocate_space(egui::vec2(60.0, 20.0))).pressed.is_some() {
                pressed.push(name);
            }
        }
    });
    s.said.push(out.vertical);
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

type U = User<'static, S>;

fn user(s: S) -> U {
    let h = Harness::builder().with_size(egui::vec2(400.0, 300.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn in_a_row(u: &U) -> bool {
    u.rect("One").top() == u.rect("Two").top() && u.rect("One").right() < u.rect("Two").left()
}

fn stacked(u: &U) -> bool {
    u.rect("One").left() == u.rect("Two").left() && u.rect("One").bottom() < u.rect("Two").top()
}

/// "renders multiple buttons"; `Group`: "should render a group with default class", "should support aria-label".
#[test]
fn react_spectrum_a_named_group_with_its_buttons() {
    let mut u = user(S::default());
    let group = u.find("Actions");
    assert_eq!(group.accesskit_node().role(), Role::Group);
    assert!(in_a_row(&u));
    assert!(u.rect("Actions").contains_rect(u.rect("Three")) && !u.rect("Actions").contains_rect(u.rect("After")));
    for name in ["One", "Two", "Three", "After"] {
        u.tab();
        assert_eq!(u.focused().as_deref(), Some(name), "each is a Tab stop");
    }
    u.click("Two");
    u.tab_to("Three");
    u.key(Key::Enter);
    assert_eq!(u.state().pressed, ["Two", "Three"]);
}

/// "supports disabling all buttons within via isDisabled"; `Group`: "should support disabled state".
#[test]
fn react_spectrum_all_of_them_are_disabled() {
    let mut u = user(S { disabled: true, ..S::default() });
    assert!(u.find("Actions").accesskit_node().is_disabled());
    for name in ["One", "Two", "Three"] {
        assert!(u.find(name).accesskit_node().is_disabled());
        u.click(name);
    }
    assert!(u.state().pressed.is_empty());
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
}

/// "supports vertical orientation".
#[test]
fn react_spectrum_below_each_other_when_asked() {
    let u = user(S { vertical: true, ..S::default() });
    assert!(stacked(&u));
    assert!(u.state().said.iter().all(|v| *v));
}

/// "goes vertical if there is not enough room after buttongroup gets a new size"; and back, and with other buttons.
#[test]
fn react_spectrum_below_each_other_for_want_of_room() {
    let mut u = user(S::default());
    assert!(in_a_row(&u));
    u.state_mut().room = 150.0;
    u.settle();
    assert!(stacked(&u));
    u.state_mut().room = 300.0;
    u.settle();
    assert!(in_a_row(&u));
    u.state_mut().room = 150.0;
    u.settle();
    u.state_mut().names.pop();
    u.settle();
    assert!(in_a_row(&u), "two have room");
    u.state_mut().names.push("Three");
    u.settle();
    assert!(stacked(&u));
}

/// The first frame anybody sees is right already, and it stays so.
#[test]
fn it_never_goes_back_and_forth() {
    for room in 100..260 {
        let mut u = user(S { room: room as f32, ..S::default() });
        let is = *u.state().said.last().unwrap();
        assert_eq!(is, stacked(&u), "{room}");
        u.state_mut().said.clear();
        u.frames(6);
        assert!(u.state().said.iter().all(|v| *v == is), "{room}: {:?}", u.state().said);
    }
}

#[test]
fn a_row_stays_one_when_asked() {
    let u = user(S { room: 100.0, stacks: false, ..S::default() });
    assert!(in_a_row(&u));
}

/// The focus stays on its button when the row becomes a column.
#[test]
fn the_focus_stays_when_they_go_below_each_other() {
    let mut u = user(S::default());
    u.tab_to("Two");
    u.state_mut().room = 150.0;
    u.settle();
    assert!(stacked(&u));
    assert_eq!(u.focused().as_deref(), Some("Two"));
}
