//! ListBox: what the reference tests check that `listbox.rs` doesn't: React Aria, React Spectrum, APG.

use bisque_test::User;
use bisque_ui::core::{Collection, Selection};
use bisque_ui::{Button, Dialog, Item, ListBox, NumberField};
use egui::accesskit::{Action, Role};
use egui::{vec2, Event, Key, Modifiers, PointerButton};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    items: Collection<usize>,
    many: Selection<usize>,
    one: Option<usize>,
    size: Option<f64>,
    single: bool,
    follow: bool,
    keep: bool,
    actions: bool,
    banner: bool,
    /// What it chose moves the focus here.
    jump: bool,
    done: usize,
    acted: Vec<usize>,
    dialog: bool,
    left: usize,
}

const NAMES: [&str; 4] = ["Cat", "Dog", "Emu", "Fox"];

fn animals() -> Vec<Item<usize>> {
    NAMES.iter().enumerate().map(|(i, n)| Item::new(i, *n)).collect()
}

type U = User<'static, S>;

fn list(ui: &mut egui::Ui, s: &mut S) {
    let list = if s.single { ListBox::single("Animals", &s.items, &mut s.one) } else { ListBox::multiple("Animals", &s.items, &mut s.many) };
    let out = list.follow_focus(s.follow).keep_on_escape(s.keep).actions(s.actions).show(ui, |ui, item, _| drop(ui.label(&item.label)));
    if out.changed.is_some() && s.jump {
        ui.memory_mut(|m| m.request_focus(egui::Id::unique("done")));
    }
    s.acted.extend(out.action.map(|a| a.0));
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.banner {
        Button::new("Banner").show(ui, |ui, _| ui.label("Banner"));
    }
    NumberField::new("Size", &mut s.size).show(ui, |ui, p| {
        p.input(ui, 60.0);
    });
    let done = Button::new("Done").show(ui, |ui, _| ui.label("Done"));
    s.done += usize::from(done.pressed.is_some());
    if s.jump && ui.memory(|m| m.has_focus(egui::Id::unique("done"))) {
        done.response.request_focus();
    }
    if s.dialog {
        let mut open = s.dialog;
        Dialog::new("Choose", &mut open).show(ui.ctx(), |ui, d| {
            d.title(ui, "Choose", |ui| ui.label("Choose"));
            list(ui, s);
        });
        s.dialog = open;
    } else {
        list(ui, s);
    }
    s.left += ui.input(|i| i.events.iter().filter(|e| matches!(e, Event::Key { pressed: true, .. })).count());
}

fn start(f: impl FnOnce(&mut S)) -> U {
    let mut s = S {
        items: Collection::new(animals()),
        many: Selection::new(),
        one: None,
        size: Some(5.0),
        single: false,
        follow: false,
        keep: false,
        actions: false,
        banner: false,
        jump: false,
        done: 0,
        acted: vec![],
        dialog: false,
        left: 0,
    };
    f(&mut s);
    let h = Harness::builder().with_size(vec2(400.0, 400.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn chosen(u: &U) -> Vec<String> {
    let of = |n: egui_kittest::Node<'_>| (n.accesskit_node().data().is_selected() == Some(true)).then(|| n.accesskit_node().label().unwrap_or_default());
    u.query_all_by_role(Role::ListBoxOption).filter_map(of).collect()
}

fn active(u: &U) -> Option<String> {
    u.get_by_role(Role::ListBox).accesskit_node().active_descendant().and_then(|n| n.label())
}

#[test]
fn spectrum_an_option_is_described() {
    let mut items = animals();
    items[1] = Item::new(1, "Dog").description("Good with children");
    let mut u = start(|s| s.items = Collection::new(items));
    let of = |u: &U, name| u.get_by_role_and_label(Role::ListBoxOption, name).accesskit_node().data().description().map(str::to_owned);
    assert_eq!((of(&u, "Cat"), of(&u, "Dog").as_deref()), (None, Some("Good with children")));
    u.tab_to("Animals");
    u.spoken();
    u.key(Key::ArrowDown);
    let said = u.spoken().join(" | ");
    assert!(said.contains("Dog") && said.contains("Good with children"), "{said}");
}

#[test]
fn react_aria_escape_can_be_kept_from_clearing() {
    for keep in [false, true] {
        let mut u = start(|s| (s.keep, s.dialog) = (keep, true));
        u.tab_to("Animals");
        u.key(Key::Space);
        assert_eq!(chosen(&u), ["Cat"]);
        u.key(Key::Escape);
        assert_eq!((u.state().dialog, u.state().many.is_empty()), (!keep, !keep), "kept: {keep}");
    }
}

#[test]
fn react_aria_an_option_changes_sections_and_keeps_everything() {
    let of = |first: &[usize], second: &[usize]| {
        let part = |keys: &[usize]| keys.iter().map(|&k| Item::new(k, NAMES[k])).collect::<Vec<_>>();
        Collection::with_sections([("House".to_owned(), part(first)), ("Wild".to_owned(), part(second))])
    };
    let mut u = start(|s| s.items = of(&[0, 1, 3], &[2]));
    u.click("Fox");
    assert_eq!((active(&u).as_deref(), chosen(&u)), (Some("Fox"), vec!["Fox".to_owned()]));
    u.state_mut().items = of(&[0, 1], &[3, 2]);
    u.settle();
    assert_eq!((active(&u).as_deref(), chosen(&u)), (Some("Fox"), vec!["Fox".to_owned()]));
    let group = u.get_by_role_and_label(Role::ListBoxOption, "Fox").accesskit_node().parent().and_then(|p| p.label());
    assert_eq!(group.as_deref(), Some("Wild"));
    u.key(Key::ArrowDown);
    assert_eq!(active(&u).as_deref(), Some("Emu"));
}

#[test]
fn react_aria_the_key_that_chose_presses_nothing_else() {
    // The app moves the focus to a button as soon as something is chosen.
    for key in [Key::Enter, Key::Space] {
        let mut u = start(|s| (s.single, s.jump) = (true, true));
        u.tab_to("Animals");
        u.key(key);
        u.frames(3);
        assert_eq!((u.state().one, u.state().done), (Some(0), 0), "{key:?}");
    }
}

#[test]
fn react_aria_shift_with_an_arrow_there_and_back() {
    let mut u = start(|s| s.follow = true);
    u.click("Dog");
    u.chord(Modifiers::SHIFT, Key::ArrowUp);
    assert_eq!(chosen(&u), ["Cat", "Dog"]);
    u.chord(Modifiers::SHIFT, Key::ArrowDown);
    assert_eq!(chosen(&u), ["Dog"]);
    u.chord(Modifiers::SHIFT, Key::ArrowDown);
    assert_eq!(chosen(&u), ["Dog", "Emu"], "round the one it began with");
    u.click("Cat");
    assert_eq!(chosen(&u), ["Cat"]);
    u.chord(Modifiers::SHIFT, Key::End);
    assert_eq!(active(&u).as_deref(), Some("Fox"));
    assert_eq!(chosen(&u), ["Fox"], "Shift with End alone takes no range");
    // Where moving doesn't select, it changes nothing (APG).
    let mut u = start(|_| {});
    u.click("Cat");
    u.chord(Modifiers::SHIFT, Key::End);
    assert_eq!((active(&u).as_deref(), chosen(&u)), (Some("Fox"), vec!["Cat".to_owned()]));
}

#[test]
fn what_is_typed_elsewhere_counts_before_a_press_on_an_option() {
    for slow in [false, true] {
        let mut u = start(|_| {});
        u.tab_to("Size");
        u.type_text("42");
        let pos = u.rect("Dog").center();
        if slow {
            let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            u.one_frame([Event::PointerMoved(pos), button(true), button(false)]);
            u.settle();
        } else {
            u.click("Dog");
        }
        assert_eq!((u.state().size, chosen(&u)), (Some(42.0), vec!["Dog".to_owned()]), "slow: {slow}");
        assert_eq!(u.focused().as_deref(), Some("Animals"));
    }
}

#[test]
fn what_appears_above_takes_no_focus_and_moves_nothing() {
    let mut u = start(|_| {});
    u.click("Emu");
    u.state_mut().banner = true;
    u.settle();
    assert_eq!((u.focused().as_deref(), active(&u).as_deref(), chosen(&u)), (Some("Animals"), Some("Emu"), vec!["Emu".to_owned()]));
}

#[test]
fn react_aria_with_actions_every_way_to_choose_and_to_act() {
    let mut u = start(|s| s.actions = true);
    u.click("Cat");
    assert_eq!((chosen(&u), u.state().acted.len()), (vec!["Cat".to_owned()], 0));
    u.frames(60);
    u.tab_to("Animals");
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    u.key(Key::Enter);
    assert_eq!((chosen(&u).len(), u.state().acted.as_slice()), (2, [1].as_slice()));
    u.at("Fox", Action::Click);
    assert_eq!((chosen(&u).len(), u.state().acted.len()), (3, 1), "a screen reader's press chooses");
}
