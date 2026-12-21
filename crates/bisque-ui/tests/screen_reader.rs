//! What a screen reader says, session by session, through the user-event driver: the
//! components heard the way NVDA users hear them (ARIA-AT's assertions: role, name, state,
//! position, and announcements). Every session's full speech log is a reviewed snapshot in
//! `tests/snapshots/`; the key phrases are also asserted here, so accepting a snapshot can't
//! hide a regression in them.

use bisque_test::{assert_snapshot, User};
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{Button, Checkbox, Combobox, Item, Overlay};
use egui::{Key, Modifiers};
use egui_kittest::kittest::NodeT;
use egui_kittest::Harness;

#[derive(Default)]
struct App {
    dialog: bool,
    alert: bool,
    popover: bool,
    wifi: bool,
    fruit: Option<&'static str>,
    deleted: bool,
}

fn button(ui: &mut egui::Ui, label: &str) -> (egui::Response, bool) {
    let out = Button::new(label).show(ui, |ui, _| {
        egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(label));
    });
    (out.response, out.pressed.is_some())
}

fn app(ui: &mut egui::Ui, s: &mut App) {
    let ctx = ui.ctx().clone();
    let items = vec![
        Item::new("apple", "Apple"),
        Item::new("banana", "Banana"),
        Item::new("blueberry", "Blueberry").disabled(true),
        Item::new("cherry", "Cherry"),
    ];
    let options = ui
        .horizontal(|ui| {
            if button(ui, "Settings").1 {
                s.dialog = true;
            }
            if button(ui, "Delete file").1 {
                s.alert = true;
            }
            let (r, pressed) = button(ui, "More");
            if pressed {
                s.popover = !s.popover;
            }
            r
        })
        .inner;
    Checkbox::new(&mut s.wifi, "Wi-Fi").show(ui, |ui, _| ui.label("Wi-Fi"));
    Combobox::new("Fruit", &items, &mut s.fruit).show(ui, &mut Wireframe);
    ui.add_space(120.0);

    let mut open = s.dialog;
    Overlay::dialog("settings", &mut open).label("Settings").description("Changes apply at once.").show(&ctx, |ui, _| {
        button(ui, "Dark mode");
        if button(ui, "Close").1 {
            s.dialog = false;
        }
    });
    s.dialog &= open;

    let mut open = s.alert;
    Overlay::alert_dialog("delete", &mut open).label("Delete file?").description("This can't be undone.").show(&ctx, |ui, _| {
        if button(ui, "Cancel").1 {
            s.alert = false;
        }
        if button(ui, "Delete").1 {
            s.alert = false;
            s.deleted = true;
        }
    });
    s.alert &= open;

    let mut open = s.popover;
    Overlay::popover("more", &mut open).label("More actions").trigger(&options).show(&ctx, |ui, _| {
        button(ui, "Copy link");
        button(ui, "Rename");
    });
    s.popover = open;
}

fn user() -> User<'static, App> {
    let h = Harness::builder().with_size(egui::vec2(500.0, 420.0)).build_ui_state(app, App::default());
    bisque_ui::install(&h.ctx);
    User::new(h)
}

fn log(u: &User<'_, App>) -> String {
    u.sr().log().join("\n")
}

#[test]
fn apg_dialog_session() {
    let mut u = user();
    u.tab_to("Settings");
    u.spoken();
    u.key(Key::Enter);
    assert_eq!(u.spoken(), ["Settings, dialog, Changes apply at once.", "Dark mode, button"], "dialog name, role and description, then the focused control");
    u.tab();
    assert_eq!(u.spoken(), ["Close, button"]);
    u.tab();
    assert_eq!(u.spoken(), ["Dark mode, button"], "wraps inside, the dialog isn't re-announced");
    u.key(Key::Escape);
    assert_eq!(u.spoken(), ["Settings, button"], "back on the trigger");
    assert_snapshot!("sr_dialog", log(&u));
}

#[test]
fn apg_alert_dialog_session() {
    let mut u = user();
    u.tab_to("Delete file");
    u.spoken();
    u.key(Key::Enter);
    assert_eq!(u.spoken(), ["Delete file?, alert dialog, This can't be undone.", "Cancel, button"]);
    u.tab();
    u.key(Key::Enter);
    assert!(u.state().deleted);
    assert_eq!(u.spoken(), ["Delete, button", "Delete file, button"]);
    assert_snapshot!("sr_alert_dialog", log(&u));
}

#[test]
fn popover_session() {
    let mut u = user();
    u.tab_to("More");
    u.spoken();
    u.key(Key::Enter);
    assert_eq!(u.spoken(), ["More actions, dialog", "Copy link, button"], "a popover's panel is a non-modal dialog (Base UI, React Aria)");
    u.key(Key::Escape);
    assert_eq!(u.spoken(), ["More, button"]);
    assert_snapshot!("sr_popover", log(&u));
}

#[test]
fn checkbox_session() {
    let mut u = user();
    u.tab_to("Wi-Fi");
    assert_eq!(u.sr().last(), Some("Wi-Fi, check box, not checked"));
    u.spoken();
    u.key(Key::Space);
    assert_eq!(u.spoken(), ["checked"]);
    u.key(Key::Space);
    assert_eq!(u.spoken(), ["not checked"]);
    u.at("Wi-Fi", egui::accesskit::Action::Click);
    assert_eq!(u.spoken(), ["checked"], "a screen-reader activation toggles it too");
    assert_snapshot!("sr_checkbox", log(&u));
}

#[test]
fn apg_combobox_session() {
    let mut u = user();
    u.tab_to("Fruit");
    assert_eq!(u.sr().last(), Some("Fruit, combo box, collapsed, blank"));
    u.spoken();
    u.type_text("b");
    let said = u.spoken();
    assert!(said.contains(&"expanded".to_owned()), "{said:?}");
    assert!(said.contains(&"2 options available.".to_owned()), "the count is announced: {said:?}");
    u.key(Key::ArrowDown);
    assert_eq!(u.spoken(), ["Banana, option, 1 of 2"]);
    u.key(Key::ArrowDown);
    assert_eq!(u.spoken(), Vec::<String>::new(), "the disabled Blueberry is skipped (React Aria): nothing new");
    u.key(Key::Enter);
    assert_eq!(u.spoken(), ["collapsed"]);
    // Text-field value changes aren't spoken by the virtual reader (it doesn't model typing
    // echo); reading the field again gives the chosen value.
    let input = u.find("Fruit");
    assert_eq!(bisque_test::sr::phrase(&input.accesskit_node()), "Fruit, combo box, collapsed, Banana");
    assert_eq!(u.state().fruit, Some("banana"));
    assert_snapshot!("sr_combobox", log(&u));
}

#[test]
fn the_page_reads_in_order() {
    let u = user();
    let all = bisque_test::sr::read_all(&u.root().accesskit_node());
    assert_snapshot!("sr_read_all", all.join("\n"));
    let pos = |p: &str| all.iter().position(|x| x == p).unwrap_or_else(|| panic!("{p:?} not read: {all:?}"));
    assert!(pos("Settings, button") < pos("Delete file, button"));
    assert!(pos("Wi-Fi, check box, not checked") < pos("Fruit, combo box, collapsed, blank"));
}

#[test]
fn shift_tab_and_mouse_reach_the_same_words() {
    let mut u = user();
    u.click("Settings");
    // The press focuses the trigger first (as browsers do), then the dialog takes focus.
    assert_eq!(u.spoken(), ["Settings, button", "Settings, dialog, Changes apply at once.", "Dark mode, button"]);
    u.chord(Modifiers::SHIFT, Key::Tab);
    assert_eq!(u.spoken(), ["Close, button"]);
    u.click("Close");
    assert_eq!(u.spoken(), ["Settings, button"]);
}

/// The app's own Arabic count (Bisque ships English; apps supply translations).
struct Arabic;
impl bisque_ui::core::locale::Strings for Arabic {
    fn language(&self) -> std::borrow::Cow<'_, str> {
        "ar".into()
    }
    fn options_available(&self, count: usize) -> std::borrow::Cow<'_, str> {
        match count {
            2 => "خياران متاحان.".into(),
            _ => format!("{count} خيارات متاحة.").into(),
        }
    }
}

#[test]
fn arabic_announcements_are_spoken_in_arabic() {
    let mut u = user();
    bisque_ui::set_locale(&u.ctx, bisque_ui::Locale::new("ar").strings(Arabic));
    u.settle();
    u.tab_to("Fruit");
    u.spoken();
    u.type_text("b");
    let said = u.spoken();
    assert!(said.contains(&"خياران متاحان.".to_owned()), "the dual form: {said:?}");
}

#[test]
fn tree_of_an_open_dialog() {
    let mut u = user();
    u.click("Settings");
    assert_snapshot!("tree_dialog_open", bisque_test::tree(&u.root().accesskit_node()));
}
