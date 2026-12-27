//! What is copied into apps: it can be used and read, keeps its size, and says nothing twice.

use bisque_test::{Lint, User};
use bisque_ui::core::toggle::Checked;
use bisque_ui::plain::contrast;
use bisque_ui::{
    Button, ButtonState, Checkbox, CheckboxState, Collection, ControlState, Item, ListOptionState, Locale, MenuButton, MenuItemState, Menubar, Orientation,
    RadioGroup, RadioState, Select, SelectState, Switch, TabState, Tabs, TextField, ToggleState,
};
use egui::accesskit::Role;
use egui::{vec2, Rect, Theme as Mode, Ui, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use gesso_ui::menu::{check_item, item, radio_item, separator, submenu};
use gesso_ui::{bar_menu, button, checkbox, menu_button, menubar, radio_group, select, switch, tabs, text_field, theme, Size, Theme, Variant};

struct S {
    log: Vec<Variant>,
    on: bool,
    name: String,
    find: String,
    secret: String,
    seen: bool,
    fruits: Collection<u32>,
    fruit: Option<u32>,
}

impl Default for S {
    fn default() -> Self {
        Self {
            log: Vec::new(),
            on: false,
            name: String::new(),
            find: "figs".into(),
            secret: "open".into(),
            seen: false,
            fruits: Collection::new((1..).zip(["Apple", "Fig", "Pear"]).map(|(k, n)| Item::new(k, n)).collect()),
            fruit: None,
        }
    }
}

fn scene(ui: &mut Ui, s: &mut S) {
    ui.spacing_mut().item_spacing.y = 10.0;
    for variant in Variant::ALL {
        if button(ui, Button::new(format!("{variant:?}")), variant).pressed.is_some() {
            s.log.push(variant);
        }
    }
    button(ui, Button::new("Small one"), Variant::Outline.size(Size::Small));
    button(ui, Button::new("Off").disabled(true), Variant::Primary);
    button(ui, Button::new("Working").busy(true), Variant::Primary);
    checkbox(ui, Checkbox::new(&mut s.on, "I agree"));
    text_field(ui, TextField::new("Name", &mut s.name).description("As on your card."));
    text_field(ui, TextField::new("Find", &mut s.find).search());
    text_field(ui, TextField::new("Secret", &mut s.secret).password(&mut s.seen).invalid(true).description("Too short."));
    select(ui, Select::single("Fruit", &s.fruits, &mut s.fruit));
}

fn user() -> User<'static, S> {
    let h = Harness::builder().with_size(vec2(400.0, 900.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, S::default());
    bisque_ui::install(&h.ctx);
    theme::install(&h.ctx, Theme::default());
    let mut u = User::new(h);
    u.settle();
    u
}

#[test]
fn all_can_be_used() {
    let mut u = user();
    u.click("Destructive");
    u.click("Off");
    u.click("I agree");
    u.tab_to("Name");
    u.type_text("Ada");
    u.click("Fruit");
    u.click("Fig");
    let s = u.state();
    assert_eq!((s.log.as_slice(), s.on, s.name.as_str(), s.fruit), ([Variant::Destructive].as_slice(), true, "Ada", Some(2)));
}

#[test]
fn it_is_accessible_and_says_nothing_twice() {
    for mode in [Mode::Dark, Mode::Light] {
        let mut u = user();
        u.harness().ctx.set_theme(mode);
        u.settle();
        Lint::default().target_size(24.0).assert(&u.root().accesskit_node());
        for label in ["Primary", "I agree", "Name", "As on your card.", "Fruit"] {
            assert_eq!(u.query_all_by_role(Role::Label).filter(|n| n.accesskit_node().value().as_deref() == Some(label)).count(), 0, "{label}");
        }
    }
}

#[test]
fn what_is_written_and_what_has_an_edge_can_be_seen() {
    for theme in [Theme::default(), Theme::blue()] {
        for (mode, c) in [("light", theme.light), ("dark", theme.dark)] {
            let texts = [
                ("page", c.background, c.foreground),
                ("popover", c.popover, c.popover_foreground),
                ("primary", c.primary, c.primary_foreground),
                ("secondary", c.secondary, c.secondary_foreground),
                ("muted", c.muted, c.muted_foreground),
                ("muted on the page", c.background, c.muted_foreground),
                ("accent", c.accent, c.accent_foreground),
                ("destructive", c.destructive, c.destructive_foreground),
                ("an error", c.background, c.destructive),
            ];
            for (what, surface, ink) in texts {
                assert!(contrast(surface, ink) >= 4.5, "{mode} {what}: {:.2}", contrast(surface, ink));
            }
            for (what, line) in [("the edge of a field", c.input), ("the ring", c.ring)] {
                assert!(contrast(c.background, line) >= 3.0, "{mode} {what}: {:.2}", contrast(c.background, line));
            }
        }
    }
}

/// Radios, a switch, tabs and menus.
struct More {
    size: Option<u32>,
    on: bool,
    tab: Option<u32>,
    wrap: bool,
    zoom: u32,
    done: Vec<&'static str>,
}

fn items(names: [&str; 3]) -> Vec<Item<u32>> {
    (1..).zip(names).map(|(k, n)| Item::new(k, n)).collect()
}

fn more(ui: &mut Ui, s: &mut More) {
    ui.spacing_mut().item_spacing.y = 10.0;
    let sizes = items(["Small", "Medium", "Large"]);
    radio_group(ui, RadioGroup::new("Shirt", &sizes, &mut s.size).orientation(Orientation::Horizontal).description("It shrinks."));
    switch(ui, Switch::new(&mut s.on, "Wi-Fi"));
    tabs(ui, Tabs::new("Settings", &mut s.tab), &items(["Account", "Alerts", "Billing"])).panel(ui, |ui, k| ui.label(format!("Panel {k}")));
    menubar(ui, Menubar::new("Editor"), |ui, bar| {
        bar_menu(ui, bar, "Page", |ui, menu| {
            if item(ui, menu, "New page", "Ctrl+N") {
                s.done.push("new");
            }
            separator(ui, menu);
            submenu(ui, menu, "Send to", |ui, menu| {
                if item(ui, menu, "Printer", "") {
                    s.done.push("print");
                }
            });
        });
    });
    menu_button(ui, MenuButton::new("Look"), Variant::Outline, |ui, menu| {
        check_item(ui, menu, &mut s.wrap, "Wrap lines");
        radio_item(ui, menu, &mut s.zoom, 150, "Larger");
    });
}

fn more_user(width: f32) -> User<'static, More> {
    let state = More { size: None, on: false, tab: Some(1), wrap: false, zoom: 100, done: Vec::new() };
    let h = Harness::builder().with_size(vec2(width, 700.0)).with_step_dt(1.0 / 60.0).build_ui_state(more, state);
    bisque_ui::install(&h.ctx);
    theme::install(&h.ctx, Theme::default());
    let mut u = User::new(h);
    u.settle();
    u
}

#[test]
fn choices_tabs_and_menus_can_be_used() {
    let mut u = more_user(400.0);
    u.click("Medium");
    u.click("Wi-Fi");
    u.click("Alerts");
    u.click("Page");
    u.click("New page");
    u.click("Look");
    u.click("Wrap lines");
    u.settle();
    if u.query_all_by(|n| n.label().as_deref() == Some("Larger")).next().is_none() {
        u.click("Look");
    }
    u.click("Larger");
    let s = u.state();
    assert_eq!((s.size, s.on, s.tab, s.wrap, s.zoom), (Some(2), true, Some(2), true, 150));
    assert_eq!(s.done, ["new"]);
}

#[test]
fn choices_tabs_and_menus_are_accessible() {
    for mode in [Mode::Dark, Mode::Light] {
        for open in [None, Some("Page"), Some("Look")] {
            let mut u = more_user(400.0);
            u.harness().ctx.set_theme(mode);
            open.iter().for_each(|name| u.click(name));
            u.settle();
            Lint::default().target_size(24.0).assert(&u.root().accesskit_node());
            for label in ["Shirt", "It shrinks.", "Wi-Fi", "Alerts", "New page", "Ctrl+N"] {
                assert_eq!(u.query_all_by_role(Role::Label).filter(|n| n.accesskit_node().value().as_deref() == Some(label)).count(), 0, "{label}");
            }
        }
    }
}

/// The rows of a menu are as wide as each other, with room between a name and its shortcut; radios are in a row if there is
/// room, and one below the other if not; tabs go on in the next line.
#[test]
fn choices_tabs_and_menus_have_room() {
    let rect = |u: &User<'_, More>, name: &str| {
        let found = u.query_all_by(|n| n.label().as_deref() == Some(name)).map(|n| n.rect()).next();
        found.unwrap_or_else(|| panic!("{name}"))
    };
    for tag in ["en-US", "ar-EG"] {
        for width in [170.0, 400.0] {
            let mut u = more_user(width);
            bisque_ui::set_locale(&u.harness().ctx, Locale::new(tag));
            u.settle();
            let (first, last) = (rect(&u, "Small"), rect(&u, "Large"));
            assert_eq!(first.top() == last.top(), width > 200.0, "{tag} {width}: {first:?} {last:?}");
            assert_eq!(rect(&u, "Account").top() == rect(&u, "Billing").top(), width > 200.0, "{tag} {width}");
            for name in ["Small", "Large", "Wi-Fi", "Account", "Billing", "Page", "Look"] {
                let r = rect(&u, name);
                assert!(r.left() >= -0.5 && r.right() <= width + 0.5, "{tag} {width}: {name} {r:?}");
            }
            u.click("Page");
            u.settle();
            let (one, two) = (rect(&u, "New page"), rect(&u, "Send to"));
            assert_eq!((one.width(), one.height()), (two.width(), two.height()), "{tag} {width}");
        }
    }
}

#[test]
fn no_state_of_a_choice_a_tab_or_an_item_changes_the_size() {
    let on = ControlState { hovered: true, pressed: true, focused: true, focus_visible: true, disabled: false };
    let off = ControlState { disabled: true, ..ControlState::default() };
    let controls = [ControlState::default(), on, off];
    let same = |what: &str, sizes: Vec<Vec2>| assert!(sizes.iter().all(|s| *s == sizes[0] && s.y >= 24.0), "{what}: {sizes:?}");
    let each = |paint: &dyn Fn(&mut Ui, ControlState, bool) -> Rect| {
        controls.iter().flat_map(|c| [false, true].map(|chosen| size(|ui| paint(ui, *c, chosen)))).collect::<Vec<_>>()
    };
    same("radio", each(&|ui, control, checked| gesso_ui::radio::paint(ui, &RadioState { checked, control, ..RadioState::default() }, "Fig")));
    same("switch", each(&|ui, control, on| gesso_ui::switch::paint(ui, &ToggleState { on, control, ..ToggleState::default() }, "Fig")));
    same("tab", each(&|ui, control, selected| gesso_ui::tabs::paint(ui, &TabState { selected, control }, "Fig")));
    let item = |ui: &mut Ui, c: ControlState, checked: bool| {
        let state =
            MenuItemState { highlighted: c.hovered, focus_visible: c.focus_visible, disabled: c.disabled, checked: Some(checked), ..Default::default() };
        gesso_ui::menu::paint(ui, &state, "Fig", "")
    };
    same("item", each(&item));
}

fn size(paint: impl Fn(&mut Ui) -> Rect) -> Vec2 {
    let shown = std::cell::Cell::new(Vec2::ZERO);
    let mut h = Harness::builder().with_size(vec2(400.0, 100.0)).build_ui(|ui| shown.set(paint(ui).size()));
    h.run();
    drop(h);
    shown.get()
}

#[test]
fn no_state_changes_the_size() {
    let states = [
        ButtonState::default(),
        ButtonState { hovered: true, ..ButtonState::default() },
        ButtonState { pressed: true, focused: true, focus_visible: true, ..ButtonState::default() },
        ButtonState { disabled: true, ..ButtonState::default() },
        ButtonState { busy: true, ..ButtonState::default() },
    ];
    for variant in Variant::ALL {
        for (step, height) in [(Size::Small, 28.0), (Size::Medium, 32.0), (Size::Large, 36.0)] {
            let all = states.map(|s| size(|ui| gesso_ui::button::paint(ui, &s, "Save", variant.size(step))));
            assert!(all.iter().all(|s| *s == all[0] && s.y == height), "{variant:?} {step:?}: {all:?}");
        }
    }
    let boxes = [Checked::False, Checked::True, Checked::Mixed].map(|checked| {
        let state = CheckboxState { checked, hovered: checked == Checked::True, focus_visible: checked == Checked::Mixed, ..CheckboxState::default() };
        size(|ui| gesso_ui::checkbox::paint(ui, &state, "Cheese"))
    });
    assert!(boxes.iter().all(|s| *s == boxes[0]), "{boxes:?}");
    let rows = [false, true].map(|b| {
        let state = ListOptionState { active: b, selected: b, focus_visible: b, ..ListOptionState::default() };
        size(|ui| gesso_ui::select::option(ui, &state, "Fig"))
    });
    assert_eq!(rows[0], rows[1]);
    let button = |state: SelectState| size(|ui| gesso_ui::select::trigger(ui, &state, 200.0));
    assert_eq!(
        button(SelectState { text: "A".into(), ..SelectState::default() }),
        button(SelectState { text: "A long name ".repeat(9), ..SelectState::default() })
    );
}

#[test]
fn it_stays_in_a_narrow_window_and_right_to_left() {
    for tag in ["en-US", "ar-EG"] {
        for width in [200.0, 400.0] {
            let mut u = user();
            bisque_ui::set_locale(&u.harness().ctx, Locale::new(tag));
            u.harness().set_size(vec2(width, 900.0));
            u.settle();
            u.frames(2);
            for node in u.query_all_by(|n| {
                matches!(n.role(), Role::Button | Role::CheckBox | Role::TextInput | Role::SearchInput | Role::PasswordInput | Role::ComboBox)
            }) {
                let r = node.rect();
                assert!(r.left() >= -0.5 && r.right() <= width + 0.5, "{tag} {width}: {:?} {r:?}", node.accesskit_node().label());
            }
        }
    }
}

/// In a row that wraps, one after the other: no button is squeezed into the rest of a line.
#[test]
fn a_row_of_buttons_goes_on_in_the_next_line() {
    let mut on = false;
    let mut h = Harness::builder().with_size(vec2(230.0, 400.0)).build_ui(|ui| {
        ui.horizontal_wrapped(|ui| {
            for variant in Variant::ALL {
                button(ui, Button::new(format!("{variant:?}")), variant);
            }
            checkbox(ui, Checkbox::new(&mut on, "Tell me about it"));
        });
    });
    h.run();
    let rects: Vec<_> = Variant::ALL.iter().map(|v| h.get_by_label(&format!("{v:?}")).rect()).collect();
    assert!(rects.iter().all(|r| r.height() == 32.0 && r.right() <= 230.0), "{rects:?}");
    assert!(rects[4].top() > rects[0].bottom(), "{rects:?}");
    assert!(h.get_by_label("Tell me about it").rect().height() < 30.0);
}

/// Faded once: by egui or by the look, not by both. A button that works isn't faded at all.
#[test]
fn what_is_off_is_faded_once() {
    let surface = |disabled: bool, busy: bool| {
        let mut h = Harness::builder().with_size(vec2(200.0, 60.0)).build_ui(|ui| {
            button(ui, Button::new("Save").disabled(disabled).busy(busy), Variant::Primary);
        });
        h.run();
        let mut all = h.output().shapes.iter().rev().filter_map(|s| match &s.shape {
            egui::Shape::Rect(r) if r.rect.height() == 32.0 => Some(r.fill),
            _ => None,
        });
        all.next().expect("a surface")
    };
    let full = surface(false, false);
    assert_eq!(surface(false, true), full);
    let faded = surface(true, false);
    assert!((0.4..0.6).contains(&(f32::from(faded.a()) / f32::from(full.a()))), "{faded:?} {full:?}");
}

#[test]
fn nothing_moves_when_nothing_happens() {
    let mut u = user();
    let shapes = |u: &mut User<'_, S>| {
        u.harness().step();
        format!("{:?}", u.harness().output().shapes)
    };
    let first = shapes(&mut u);
    for _ in 0..30 {
        assert!(shapes(&mut u) == first, "also a button that works");
    }
}
