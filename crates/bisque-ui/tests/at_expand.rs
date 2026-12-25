//! A screen reader's Expand and Collapse on everything that says it is expanded (0026). Windows
//! offers no Invoke on such a control (AccessKit's `is_invocable`), so these are how NVDA and
//! Narrator open a menu, a submenu, a dialog or a combobox's list there.

use bisque_test::User;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Button, Combobox, ContextMenu, Dialog, Item, MenuButton, Menubar};
use egui::accesskit::{Action, ActionRequest, Role};
use egui::{Event, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    disabled: bool,
    dialog: bool,
    presses: usize,
    fruit: Option<u8>,
    chosen: Vec<&'static str>,
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    let ctx = ui.ctx().clone();
    let S { disabled, dialog, presses, fruit, chosen } = s;
    let mut item = |ui: &mut egui::Ui, m: &mut bisque_ui::MenuParts, label: &'static str| {
        if m.item(ui, label, false, |ui, _| ui.label(label)).chosen.is_some() {
            chosen.push(label);
        }
    };
    MenuButton::new("Actions").disabled(*disabled).show(
        ui,
        |ui, _| drop(ui.label("Actions")),
        |ui, m| {
            item(ui, m, "Copy");
            m.submenu(ui, "Share", false, |ui, _| drop(ui.label("Share")), |ui, m| item(ui, m, "Email"));
        },
    );
    Menubar::new("App").show(ui, |ui, bar| {
        bar.menu(ui, "File", *disabled, |ui, _| drop(ui.label("File")), |ui, m| item(ui, m, "Quit"));
        bar.menu(ui, "Help", false, |ui, _| drop(ui.label("Help")), |ui, m| item(ui, m, "About"));
    });
    let settings = Button::new("Settings").disabled(*disabled).show(ui, |ui, _| ui.label("Settings"));
    if settings.pressed.is_some() {
        *presses += 1;
        *dialog = true;
    }
    Dialog::new("settings", dialog).label("Preferences").trigger(&settings.response).show(&ctx, |ui, parts| {
        parts.close(ui, "Close", |ui, _| ui.label("Close"));
    });
    let canvas = Button::new("Canvas").show(ui, |ui, _| ui.label("Canvas"));
    ContextMenu::new("Canvas actions").show(&canvas.response, |ui, m| item(ui, m, "Paste"));
    let items = [Item::new(1, "Apple"), Item::new(2, "Banana")];
    Combobox::new("Fruit", &items, fruit).disabled(*disabled).show(ui, &mut Wireframe);
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(600.0, 500.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    User::new(h)
}

fn expanded(u: &User<'_, S>, name: &str) -> Option<bool> {
    u.find(name).accesskit_node().data().is_expanded()
}

fn named(u: &User<'_, S>, role: Role, name: &str) -> bool {
    u.query_all_by_role(role).any(|n| n.accesskit_node().label().as_deref() == Some(name))
}

#[test]
fn expand_opens_a_menu_on_its_first_item_and_collapse_closes_it() {
    for (name, first) in [("Actions", "Copy"), ("File", "Quit"), ("Help", "About")] {
        let mut u = user(S::default());
        assert!(u.find(name).accesskit_node().data().supports_action(Action::Expand), "{name}: offered");
        u.at(name, Action::Expand);
        u.settle();
        assert!(named(&u, Role::Menu, name), "{name}");
        assert_eq!(u.focused().as_deref(), Some(first), "{name}");
        assert_eq!(expanded(&u, name), Some(true));
        assert!(u.find(name).accesskit_node().data().supports_action(Action::Collapse), "{name}: offered");
        u.at(name, Action::Expand);
        u.settle();
        assert!(named(&u, Role::Menu, name), "{name}: Expand while open changes nothing");
        u.at(name, Action::Collapse);
        u.settle();
        assert!(!named(&u, Role::Menu, name), "{name}");
        assert_eq!(u.focused().as_deref(), Some(name), "{name}: focus is back on it");
        u.at(name, Action::Collapse);
        u.settle();
        assert!(!named(&u, Role::Menu, name), "{name}: Collapse while closed changes nothing");
    }
}

#[test]
fn expand_and_collapse_work_on_a_submenu_item() {
    let mut u = user(S::default());
    u.at("Actions", Action::Expand);
    u.settle();
    u.at("Share", Action::Expand);
    u.settle();
    assert!(named(&u, Role::Menu, "Share"));
    assert_eq!(u.focused().as_deref(), Some("Email"));
    u.at("Share", Action::Collapse);
    u.settle();
    assert!(!named(&u, Role::Menu, "Share") && named(&u, Role::Menu, "Actions"), "only the submenu");
    assert_eq!(u.focused().as_deref(), Some("Share"));
    u.at("Share", Action::Expand);
    u.settle();
    u.at("Email", Action::Click);
    u.settle();
    assert_eq!(u.state().chosen, ["Email"]);
    assert!(u.query_by_role(Role::Menu).is_none());
}

#[test]
fn expand_opens_a_dialog_through_its_trigger() {
    let mut u = user(S::default());
    u.at("Settings", Action::Expand);
    u.settle();
    assert!(u.state().dialog);
    assert_eq!(u.state().presses, 0, "not a press: the dialog opens itself");
    assert_eq!(u.focused().as_deref(), Some("Close"));
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().dialog);
    assert_eq!(u.focused().as_deref(), Some("Settings"), "focus goes to the trigger");
}

#[test]
fn expand_and_collapse_work_on_a_comboboxs_button() {
    let mut u = user(S::default());
    u.at("Show suggestions", Action::Expand);
    u.settle();
    assert_eq!(expanded(&u, "Fruit"), Some(true));
    u.at("Show suggestions", Action::Collapse);
    u.settle();
    assert_eq!(expanded(&u, "Fruit"), Some(false));
}

#[test]
fn disabled_things_do_not_expand() {
    let mut u = user(S { disabled: true, ..S::default() });
    for name in ["Actions", "File", "Settings", "Show suggestions"] {
        assert!(!u.find(name).accesskit_node().data().supports_action(Action::Expand), "{name}: not offered");
        u.at(name, Action::Expand);
        u.settle();
        assert_eq!(expanded(&u, name), Some(false), "{name}");
    }
    assert!(!u.state().dialog && u.query_by_role(Role::Menu).is_none() && u.query_by_role(Role::ListBox).is_none());
}

#[test]
fn nothing_on_the_page_expands_under_a_modal_dialog() {
    let mut u = user(S::default());
    u.at("Settings", Action::Expand);
    u.settle();
    for (name, action) in [
        ("Actions", Action::Expand),
        ("File", Action::Expand),
        ("Fruit", Action::Expand),
        ("Show suggestions", Action::Expand),
        ("Settings", Action::Collapse),
        ("Canvas", Action::ShowContextMenu),
    ] {
        // Frame by frame: a list that opens would close again when the dialog takes the focus back.
        let (target_node, target_tree) = u.find(name).accesskit_node().locate();
        u.harness().event(Event::AccessKitActionRequest(ActionRequest { action, target_node, target_tree, data: None }));
        for frame in 0..6 {
            u.harness().step();
            assert!(u.state().dialog, "{name}, frame {frame}: the dialog stays");
            assert!(u.query_by_role(Role::Menu).is_none() && u.query_by_role(Role::ListBox).is_none(), "{name}, frame {frame}: inert");
            assert_eq!(u.focused().as_deref(), Some("Close"), "{name}, frame {frame}");
        }
        u.settle();
    }
}

#[test]
fn a_hundred_mixed_expand_and_collapse_requests_leave_nothing_open() {
    let mut u = user(S::default());
    let names = ["Actions", "File", "Help"];
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    for step in 0..100 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let name = names[(x % 3) as usize];
        u.at(name, if x & 8 == 0 { Action::Expand } else { Action::Collapse });
        u.settle();
        assert!(u.query_all_by_role(Role::Menu).count() <= 1, "step {step}: one menu at most");
    }
    for name in names {
        u.at(name, Action::Collapse);
    }
    u.settle();
    assert!(u.query_by_role(Role::Menu).is_none());
    assert!(!bisque_ui::overlay::any_open(&u.harness().ctx));
}
