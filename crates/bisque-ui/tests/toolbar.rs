//! Toolbar: APG toolbar, ported cases from React Aria, Radix, Base UI and ariakit
//! (docs/changes/0016), plus nested composites and battle tests.

use bisque_test::User;
use bisque_ui::core::locale::Direction;
use bisque_ui::{Button, Item, Locale, Orientation, RadioGroup, Separator, ToggleButton, Toolbar};
use egui::accesskit::{Action, Role};
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    vertical: bool,
    wrap: bool,
    rtl: bool,
    disabled: [bool; 3],
    bold: bool,
    align: Option<&'static str>,
    text: String,
    presses: Vec<&'static str>,
    with_radio: bool,
    with_text: bool,
    hidden: [bool; 3],
}

impl Default for S {
    fn default() -> Self {
        Self {
            vertical: false,
            wrap: true,
            rtl: false,
            disabled: [false; 3],
            bold: false,
            align: Some("left"),
            text: String::new(),
            presses: Vec::new(),
            with_radio: false,
            with_text: false,
            hidden: [false; 3],
        }
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let orientation = if s.vertical { Orientation::Vertical } else { Orientation::Horizontal };
    Toolbar::new("Format").orientation(orientation).wrap(s.wrap).show(ui, |ui| {
        for (i, name) in ["Cut", "Copy", "Paste"].into_iter().enumerate() {
            if s.hidden[i] {
                continue;
            }
            if Button::new(name).disabled(s.disabled[i]).show(ui, |ui, _| ui.label(name)).pressed.is_some() {
                s.presses.push(name);
            }
        }
        Separator::new().orientation(Orientation::Vertical).show(ui, |ui| {
            ui.add_space(4.0);
        });
        ToggleButton::new(&mut s.bold, "Bold").show(ui, |ui, _| ui.label("Bold"));
        if s.with_radio {
            let items = [Item::new("left", "Left"), Item::new("center", "Center"), Item::new("right", "Right")];
            RadioGroup::new("Align", &items, &mut s.align).show(ui, |ui, it, _| {
                ui.label(it.label.as_str());
            });
        }
        if s.with_text {
            let r = ui.text_edit_singleline(&mut s.text);
            r.widget_info(|| egui::WidgetInfo::labeled(Role::TextInput, true, "Find"));
        }
    });
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

#[test]
fn semantics_toolbar_items_and_separator() {
    // APG "Toolbar element has role=toolbar"; RAC "renders dividers"; vertical separator in a
    // horizontal toolbar (Base UI).
    let u = user(S::default());
    let tb = u.get_by_role(Role::Toolbar).accesskit_node();
    assert_eq!(tb.label().as_deref(), Some("Format"));
    assert_eq!(tb.data().orientation(), Some(egui::accesskit::Orientation::Horizontal));
    let kids: Vec<Role> = tb.children().map(|c| c.role()).collect();
    assert_eq!(kids, [Role::Button, Role::Button, Role::Button, Role::Splitter, Role::Button], "{kids:?}");
    let sep = u.get_by_role(Role::Splitter).accesskit_node();
    assert_eq!(sep.data().orientation(), Some(egui::accesskit::Orientation::Vertical));
}

#[test]
fn one_tab_stop_in_and_out() {
    // APG "TAB: Moves focus into the toolbar ... out of the toolbar".
    let mut u = user(S::default());
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Cut"));
}

#[test]
fn arrows_move_wrap_and_cross_the_separator() {
    // APG "ARROW_LEFT: If the first control has focus, focus moves to the last control";
    // RAC "Arrow keys navigate across dividers".
    let mut u = user(S::default());
    u.tab_to("Cut");
    u.key(Key::ArrowRight);
    u.key(Key::ArrowRight);
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Bold"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Cut"), "wraps");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Bold"));
}

#[test]
fn home_and_end() {
    let mut u = user(S::default());
    u.tab_to("Cut");
    u.key(Key::End);
    assert_eq!(u.focused().as_deref(), Some("Bold"));
    u.key(Key::Home);
    assert_eq!(u.focused().as_deref(), Some("Cut"));
}

#[test]
fn wrapping_can_be_turned_off() {
    let mut u = user(S { wrap: false, ..S::default() });
    u.tab_to("Cut");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Cut"));
}

#[test]
fn the_other_axis_and_shortcuts_do_nothing() {
    // RAC "Down does nothing when horizontal"; ariakit vertical moves with Up/Down only.
    let mut u = user(S::default());
    u.tab_to("Cut");
    u.key(Key::ArrowDown);
    u.chord(Modifiers::CTRL, Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    let mut u = user(S { vertical: true, ..S::default() });
    u.tab_to("Cut");
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Copy"));
}

#[test]
fn rtl_swaps_left_and_right() {
    let mut u = user(S { rtl: true, ..S::default() });
    u.tab_to("Cut");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Copy"));
}

#[test]
fn disabled_items_are_skipped() {
    // Radix, RAC: disabled items leave the roving order.
    let mut u = user(S { disabled: [false, true, false], ..S::default() });
    u.tab_to("Cut");
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Paste"));
}

#[test]
fn a_disabled_first_item_gives_the_tab_stop_to_the_next() {
    // BU "moves the initial tab stop off a disabled, non-focusable first item".
    let mut u = user(S { disabled: [true, false, false], ..S::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Copy"));
}

#[test]
fn re_entry_returns_to_the_last_focused_item() {
    // RAC "Shift+Tab re-enters at last focused"; APG (optional).
    let mut u = user(S::default());
    u.tab_to("Cut");
    u.key(Key::ArrowRight);
    u.key(Key::ArrowRight);
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Paste"));
}

#[test]
fn a_click_moves_the_tab_stop() {
    // APG "CLICK events on toolbar send focus to .item[tabindex=0]".
    let mut u = user(S::default());
    u.click("Paste");
    assert_eq!(u.focused().as_deref(), Some("Paste"));
    assert_eq!(u.state().presses, ["Paste"], "the click activates once");
    u.tab();
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Paste"));
}

#[test]
fn items_keep_their_own_activation_keys() {
    // RAC "Other keys don't affect focus": Enter activates, focus stays.
    let mut u = user(S::default());
    u.tab_to("Cut");
    u.key(Key::ArrowRight);
    u.key(Key::Enter);
    u.key(Key::End);
    u.key(Key::Space);
    assert_eq!(u.state().presses, ["Copy"]);
    assert!(u.state().bold);
    assert_eq!(u.focused().as_deref(), Some("Bold"));
}

#[test]
fn removing_the_focused_item_recovers() {
    // ariakit "recovers when the active toolbar item is removed".
    let mut u = user(S::default());
    u.tab_to("Cut");
    u.key(Key::ArrowRight);
    u.state_mut().hidden[1] = true;
    u.settle();
    u.tab_to("Before");
    u.tab();
    assert!(matches!(u.focused().as_deref(), Some("Cut" | "Paste")), "{:?}", u.focused());
}

#[test]
fn removing_an_item_before_the_focused_one_keeps_focus() {
    let mut u = user(S::default());
    u.tab_to("Cut");
    u.key(Key::End);
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Paste"));
    u.state_mut().hidden[0] = true;
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Paste"));
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Copy"));
}

#[test]
fn a_radio_group_inside_is_one_item_and_uses_up_and_down() {
    // APG toolbar example: the radio group uses Up/Down, the toolbar Left/Right.
    let mut u = user(S { with_radio: true, ..S::default() });
    u.tab_to("Cut");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Left"), "wrapping back from the first item lands in the group");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Bold"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Left"), "into the group on its checked radio");
    u.key(Key::ArrowDown);
    assert_eq!((u.focused().as_deref(), u.state().align), (Some("Center"), Some("center")));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("Cut"), "Right leaves the group (wrapping to the first item)");
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Center"), "back into the group on the checked radio");
    u.key(Key::End);
    assert_eq!(u.focused().as_deref(), Some("Center"), "the group is the last item");
    u.tab_to("After");
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Center"), "one Tab stop for the toolbar, radios included");
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Before"));
}

#[test]
fn a_text_field_inside_keeps_its_arrows() {
    // BU ToolbarInput: arrows in a text field move the caret, not the toolbar. Plain egui widgets
    // stay in the Tab order (documented).
    let mut u = user(S { with_text: true, ..S::default() });
    u.tab_to("Cut");
    u.tab();
    u.type_text("hello");
    assert_eq!(u.state().text, "hello");
    u.key(Key::ArrowLeft);
    u.key(Key::Home);
    assert_ne!(u.focused().as_deref(), Some("Bold"));
    u.type_text("X");
    assert_eq!(u.state().text, "Xhello", "Home moved the caret, the toolbar didn't take it");
}

#[test]
fn screen_reader_can_focus_and_press_any_item() {
    let mut u = user(S::default());
    u.at("Paste", Action::Focus);
    assert_eq!(u.focused().as_deref(), Some("Paste"));
    u.at("Copy", Action::Click);
    assert_eq!(u.state().presses, ["Copy"]);
}

#[test]
fn screen_reader_hears_the_toolbar_then_the_item() {
    let mut u = user(S::default());
    u.tab_to("Before");
    u.spoken();
    u.tab();
    let said = u.spoken().join(" | ");
    assert!(said.contains("Format") && said.contains("Cut, button"), "{said}");
}

#[test]
fn held_arrows_and_fast_presses() {
    let mut u = user(S::default());
    u.tab_to("Cut");
    u.hold(Key::ArrowRight, 7);
    u.let_go(Key::ArrowRight);
    // 8 steps over 4 items: back on Cut.
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    for _ in 0..50 {
        u.harness().key_press(Key::ArrowRight);
    }
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Paste"), "50 % 4 = 2 steps from Cut");
}
