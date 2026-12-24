//! Toolbar, Link and Separator: what the reference tests check that `toolbar.rs` and
//! `toggle_link.rs` don't: APG toolbar (its menu, its radios), Base UI (everything that can be in
//! a toolbar), Ariakit (links opened in the background).

use bisque_test::User;
use bisque_ui::*;
use egui::accesskit::{Action, AriaCurrent, Role};
use egui::{vec2, Key, Modifiers, PointerButton};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    wifi: bool,
    font: Option<usize>,
    size: Option<f64>,
    dialog: bool,
    chosen: Vec<&'static str>,
    followed: Vec<(PointerType, bool)>,
    off: bool,
    gone: bool,
    /// These are no longer in the toolbar.
    without: Vec<&'static str>,
    link_off: bool,
}

type U = User<'static, S>;

fn start(scene: fn(&mut egui::Ui, &mut S)) -> U {
    let h = Harness::builder().with_size(vec2(700.0, 400.0)).build_ui_state(scene, S { size: Some(12.0), ..S::default() });
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn link(ui: &mut egui::Ui, s: &mut S) {
    let out = Link::new("Help").disabled(s.link_off).current(true).description("Opens the browser.").show(ui, |ui, _| ui.label("Help"));
    s.followed.extend(out.followed.map(|how| (how, out.background)));
}

fn bar(ui: &mut egui::Ui, s: &mut S) {
    let fonts = Collection::new(["Arial", "Courier", "Times"].into_iter().enumerate().map(|(i, n)| Item::new(i, n)).collect());
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    ui.add_enabled_ui(!s.off, |ui| {
        ui.horizontal(|ui| {
            Toolbar::new("Format").show(ui, |ui| {
                Switch::new(&mut s.wifi, "Wi-Fi").show(ui, |ui, _| ui.label("Wi-Fi"));
                if !s.without.contains(&"Edit") {
                    MenuButton::new("Edit").show(
                        ui,
                        |ui, _| drop(ui.label("Edit")),
                        |ui, m| {
                            for name in ["Cut", "Copy"] {
                                if m.item(ui, name, false, |ui, _| ui.label(name)).chosen.is_some() {
                                    s.chosen.push(name);
                                }
                            }
                        },
                    );
                }
                if !s.without.contains(&"Font") {
                    Select::single("Font", &fonts, &mut s.font).rows(20.0, 90.0).show(
                        ui,
                        |ui, _| drop(ui.label("Font")),
                        |ui, i, _| {
                            ui.label(i.label.as_str());
                        },
                    );
                }
                if !s.gone && Button::new("Print").show(ui, |ui, _| ui.label("Print")).pressed.is_some() {
                    s.dialog = true;
                }
                link(ui, s);
                // No item of the toolbar: it needs the arrows itself.
                NumberField::new("Size", &mut s.size).show(ui, |ui, p| {
                    p.input(ui, 40.0);
                });
            });
        });
    });
    Button::new("After").show(ui, |ui, _| ui.label("After"));
    Dialog::new("d", &mut s.dialog).label("Print it").show(ui.ctx(), |ui, _| {
        Button::new("Yes").show(ui, |ui, _| ui.label("Yes"));
        Button::new("No").show(ui, |ui, _| ui.label("No"));
    });
}

const ITEMS: [&str; 5] = ["Wi-Fi", "Edit", "Font", "Print", "Help"];

fn at(u: &U) -> String {
    u.focused().unwrap_or_default()
}

#[test]
fn base_ui_the_arrows_cross_every_kind_of_control() {
    let mut u = start(bar);
    u.tab_to("Wi-Fi");
    for want in ITEMS.into_iter().chain(["Wi-Fi"]) {
        assert_eq!(at(&u), want);
        u.key(Key::ArrowRight);
    }
    for want in ["Edit", "Wi-Fi", "Help", "Print", "Font"] {
        assert_eq!(at(&u), want);
        u.key(Key::ArrowLeft);
    }
    assert_eq!((u.state().font, u.state().wifi, u.state().chosen.len()), (None, false, 0), "moving changes nothing");
    assert!(u.query_by_role(Role::Menu).is_none() && u.query_by_role(Role::ListBox).is_none());
    u.tab();
    assert_eq!(at(&u), "Size", "the field is a Tab stop of its own");
    u.key(Key::ArrowUp);
    assert_eq!(u.state().size, Some(13.0));
    u.tab();
    assert_eq!(at(&u), "After");
}

#[test]
fn apg_the_menu_in_it_has_its_own_arrows_and_gives_the_focus_back() {
    let mut u = start(bar);
    u.tab_to("Wi-Fi");
    u.key(Key::ArrowRight);
    u.key(Key::Enter);
    u.settle();
    assert_eq!(at(&u), "Cut");
    u.key(Key::ArrowDown);
    assert_eq!(at(&u), "Copy");
    u.key(Key::ArrowRight);
    u.key(Key::Home);
    assert_eq!(at(&u), "Cut", "the toolbar doesn't move");
    u.key(Key::Escape);
    u.settle();
    assert_eq!(at(&u), "Edit");
    u.key(Key::ArrowDown);
    u.settle();
    u.key(Key::Enter);
    u.settle();
    assert_eq!((u.state().chosen.as_slice(), at(&u).as_str()), (["Cut"].as_slice(), "Edit"));
    u.key(Key::ArrowLeft);
    assert_eq!(at(&u), "Wi-Fi");
    u.key(Key::Space);
    assert!(u.state().wifi);
}

#[test]
fn base_ui_the_select_in_it_opens_chooses_and_gives_the_focus_back() {
    let mut u = start(bar);
    u.tab_to("Wi-Fi");
    u.key(Key::ArrowRight);
    u.key(Key::ArrowRight);
    u.key(Key::Enter);
    u.settle();
    assert!(u.query_by_role(Role::ListBox).is_some());
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.settle();
    assert_eq!((u.state().font, at(&u).as_str()), (Some(1), "Font"));
    u.key(Key::ArrowRight);
    assert_eq!((u.state().font, at(&u).as_str()), (Some(1), "Print"), "the arrows are the toolbar's");
}

#[test]
fn base_ui_the_arrows_of_a_dialog_it_opened_stay_in_there() {
    let mut u = start(bar);
    u.tab_to("Wi-Fi");
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowLeft);
    u.key(Key::Enter);
    u.settle();
    assert_eq!(at(&u), "Yes");
    u.key(Key::ArrowRight);
    assert_eq!(at(&u), "Yes");
    u.key(Key::Escape);
    u.settle();
    assert_eq!(at(&u), "Print");
    u.key(Key::ArrowRight);
    assert_eq!(at(&u), "Help");
}

#[test]
fn base_ui_all_of_it_can_be_disabled_and_comes_back() {
    let mut u = start(bar);
    u.tab_to("Wi-Fi");
    u.key(Key::ArrowRight);
    u.shift_tab();
    u.state_mut().off = true;
    u.settle();
    u.tab();
    assert_eq!(at(&u), "After");
    for role in [Role::Switch, Role::Button, Role::ComboBox, Role::Link, Role::SpinButton] {
        let said = u.query_all_by_role(role).map(|n| n.accesskit_node()).filter(|n| !["Before", "After"].contains(&n.label().unwrap_or_default().as_str()));
        assert!(said.map(|n| n.is_disabled()).eq(std::iter::repeat_n(true, if role == Role::Button { 2 } else { 1 })), "{role:?}");
    }
    u.click("Wi-Fi");
    u.at("Help", Action::Click);
    assert_eq!((u.state().wifi, u.state().followed.len()), (false, 0));
    u.state_mut().off = false;
    u.settle();
    u.tab_to("Before");
    u.tab();
    assert_eq!(at(&u), "Edit", "where the focus was");
}

#[test]
fn ariakit_the_focused_one_goes_and_the_arrows_still_work() {
    let mut u = start(bar);
    u.tab_to("Wi-Fi");
    u.key(Key::End);
    u.key(Key::ArrowLeft);
    assert_eq!(at(&u), "Print");
    u.state_mut().gone = true;
    u.settle();
    assert_eq!(at(&u), "Help", "the next one takes the focus");
    u.key(Key::ArrowLeft);
    assert_eq!(at(&u), "Font");
}

/// It has settled: nothing keeps asking for frames.
fn idle(u: &mut U) -> bool {
    u.frames(10);
    u.output().viewport_output.get(&egui::ViewportId::ROOT).is_some_and(|v| !v.repaint_delay.is_zero())
}

fn open(u: &mut U, name: &str) {
    u.tab_to("Wi-Fi");
    while at(u) != name {
        u.key(Key::ArrowRight);
    }
    u.key(Key::Enter);
    u.settle();
    assert!(u.query_by_role(Role::Menu).is_some() || u.query_by_role(Role::ListBox).is_some(), "{name} opens");
}

/// As when the control itself had the focus. (Base UI goes to what had the focus before it, React Aria
/// leaves it to what is around.)
#[test]
fn a_control_that_goes_while_its_popup_is_open_leaves_the_focus_to_the_next_one() {
    for (name, without, want) in [("Edit", &["Edit"][..], "Font"), ("Font", &["Font"], "Print"), ("Edit", &["Edit", "Font"], "Print")] {
        let mut u = start(bar);
        open(&mut u, name);
        u.state_mut().without = without.to_vec();
        u.settle();
        assert!(u.query_by_role(Role::Menu).is_none() && u.query_by_role(Role::ListBox).is_none(), "{name}");
        assert_eq!(at(&u), want, "{name} without {without:?}");
        assert!(idle(&mut u), "{name}");
        u.key(Key::ArrowLeft);
        assert_eq!(at(&u), if without == ["Font"] { "Edit" } else { "Wi-Fi" }, "the arrows go on from there");
    }
}

/// A dialog stays open without the button that opened it: its neighbours may go too before it closes.
#[test]
fn a_dialog_gives_the_focus_to_the_neighbour_of_the_button_that_is_gone() {
    let mut u = start(bar);
    u.tab_to("Wi-Fi");
    u.key(Key::Enter);
    open(&mut u, "Edit");
    // From the menu, whose button then goes, and the one after it.
    u.state_mut().dialog = true;
    u.settle();
    assert_eq!(at(&u), "Yes");
    for gone in ["Edit", "Font"] {
        u.state_mut().without.push(gone);
        u.settle();
        assert_eq!(at(&u), "Yes");
    }
    u.key(Key::Escape);
    u.settle();
    assert_eq!(at(&u), "Print");
    assert!(idle(&mut u));
}

/// The last one goes: the one before it. Nothing is left that could take the focus: nowhere, and nothing
/// goes on for ever.
#[test]
fn the_last_control_leaves_the_focus_to_the_one_before_and_the_only_one_to_nobody() {
    fn only(ui: &mut egui::Ui, s: &mut S) {
        Toolbar::new("Bar").show(ui, |ui| {
            if s.wifi {
                Button::new("First").show(ui, |ui, _| ui.label("First"));
            }
            if !s.gone {
                MenuButton::new("Edit").show(ui, |ui, _| drop(ui.label("Edit")), |ui, m| drop(m.item(ui, "Cut", false, |ui, _| ui.label("Cut"))));
            }
        });
        Button::new("After").show(ui, |ui, _| ui.label("After"));
    }
    for first in [true, false] {
        let mut u = start(only);
        u.state_mut().wifi = first;
        u.settle();
        u.click("Edit");
        u.key(Key::ArrowDown);
        assert_eq!(at(&u), "Cut");
        u.state_mut().gone = true;
        u.settle();
        assert_eq!(u.focused().as_deref(), first.then_some("First"));
        assert!(idle(&mut u));
        u.tab();
        assert_eq!(at(&u), "After");
    }
}

// --- Link --------------------------------------------------------------------------------------

fn lonely(ui: &mut egui::Ui, s: &mut S) {
    ui.add_space(30.0);
    link(ui, s);
}

#[test]
fn react_aria_a_link_says_where_it_goes_and_whether_you_are_there() {
    let u = start(lonely);
    let n = u.get_by_role_and_label(Role::Link, "Help").accesskit_node();
    assert_eq!((n.data().description(), n.data().aria_current()), (Some("Opens the browser."), Some(AriaCurrent::Page)));
}

#[test]
fn ariakit_a_middle_click_or_ctrl_asks_for_the_background() {
    let mut u = start(lonely);
    let p = u.rect("Help").center();
    u.press_at(p, PointerButton::Middle);
    u.release_at(p, PointerButton::Middle);
    u.click("Help");
    assert_eq!(at(&u), "Help");
    u.key(Key::Enter);
    u.chord(Modifiers::CTRL, Key::Enter);
    u.chord(Modifiers::CTRL, Key::Space);
    u.at("Help", Action::Click);
    use PointerType::{Keyboard, Mouse, Virtual};
    assert_eq!(u.state().followed, [(Mouse, true), (Mouse, false), (Keyboard, false), (Keyboard, true), (Virtual, false)]);
}

#[test]
fn ariakit_ctrl_held_with_a_click_asks_for_the_background() {
    let mut u = start(lonely);
    let pos = u.rect("Help").center();
    for ctrl in [true, false] {
        let modifiers = if ctrl { Modifiers::CTRL } else { Modifiers::NONE };
        for pressed in [true, false] {
            u.one_frame([egui::Event::PointerMoved(pos), egui::Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers }]);
        }
    }
    assert_eq!(u.state().followed, [(PointerType::Mouse, true), (PointerType::Mouse, false)]);
}

#[test]
fn ariakit_a_disabled_link_ignores_all_of_it() {
    let mut u = start(lonely);
    u.state_mut().link_off = true;
    u.settle();
    let p = u.rect("Help").center();
    u.press_at(p, PointerButton::Middle);
    u.release_at(p, PointerButton::Middle);
    u.click("Help");
    u.chord(Modifiers::CTRL, Key::Enter);
    assert!(u.state().followed.is_empty());
    // Disabled in the very frame the key comes, while it has the focus.
    u.state_mut().link_off = false;
    u.settle();
    u.tab_to("Help");
    u.state_mut().link_off = true;
    u.one_frame([egui::Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::CTRL }]);
    assert!(u.state().followed.is_empty());
    // Disabled while the button is held: that press is over, whatever comes later.
    u.state_mut().link_off = false;
    u.settle();
    u.press_at(p, PointerButton::Middle);
    u.state_mut().link_off = true;
    u.settle();
    u.release_at(p, PointerButton::Middle);
    u.state_mut().link_off = false;
    u.settle();
    u.release_at(p, PointerButton::Middle);
    assert!(u.state().followed.is_empty(), "a press from before it was disabled");
}

#[test]
fn ariakit_a_middle_button_let_go_elsewhere_follows_nothing() {
    let mut u = start(lonely);
    let p = u.rect("Help").center();
    u.press_at(p, PointerButton::Middle);
    u.release_at(p + vec2(0.0, 80.0), PointerButton::Middle);
    assert!(u.state().followed.is_empty());
    // Nor one pressed elsewhere and let go on it.
    u.press_at(p + vec2(0.0, 80.0), PointerButton::Middle);
    u.release_at(p, PointerButton::Middle);
    assert!(u.state().followed.is_empty());
}

// --- Separator ---------------------------------------------------------------------------------

#[test]
fn react_spectrum_a_separator_can_have_a_name_and_decoration_is_silent() {
    let h = Harness::builder().build_ui(|ui| {
        Separator::new().label("Older").show(ui, |ui| drop(ui.label("---")));
        Separator::new().orientation(Orientation::Vertical).show(ui, |ui| drop(ui.label("|")));
        Separator::new().decorative(true).label("Nothing").show(ui, |ui| drop(ui.label("...")));
    });
    let all: Vec<_> = h.query_all_by_role(Role::Splitter).map(|n| (n.accesskit_node().label(), n.accesskit_node().data().orientation())).collect();
    assert_eq!(all, [(Some("Older".to_owned()), None), (None, Some(egui::accesskit::Orientation::Vertical))]);
}
