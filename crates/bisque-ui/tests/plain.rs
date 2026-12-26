//! The plain look (`bisque_ui::plain`): it stands out, keeps its size, can be pressed, and says nothing twice.

use bisque_test::{Lint, User};
use bisque_ui::core::toggle::Checked;
use bisque_ui::{
    plain, Button, ButtonGroup, ButtonState, CheckAll, Checkbox, CheckboxGroup, CheckboxState, Collection, Combobox, Item, ListBox, ListOptionState,
    MenuButton, NumberField, RadioGroup, RadioState, ScrollArea, Select, SelectState, ShowBars, Switch, TextField, ToggleState, Tree, TreeData, TreeNode,
};
use egui::accesskit::Role;
use egui::{vec2, Color32, Key, Rect, Theme, Ui, Visuals};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

const LONG: &str = "A sentence with enough words to need more than one line in a narrow place";

#[derive(Default)]
struct S {
    saved: usize,
    busy: bool,
    agree: bool,
    all: [bool; 2],
    name: String,
    find: String,
    secret: String,
    shown: bool,
    note: String,
    wifi: bool,
    size: Option<u32>,
    disabled: bool,
    invalid: bool,
    rects: Vec<(&'static str, Rect)>,
}

fn sizes() -> Collection<u32> {
    Collection::new(vec![Item::new(1, "Small"), Item::new(2, "Medium"), Item::new(3, "Large").disabled(true)])
}

fn scene(ui: &mut Ui, s: &mut S) {
    let wrong = if s.invalid { "Something is wrong" } else { "" };
    let save = Button::new("Save").disabled(s.disabled).busy(s.busy).ui(ui);
    s.saved += save.presses;
    let agree = Checkbox::new(&mut s.agree, "I agree").disabled(s.disabled).invalid(s.invalid).ui(ui);
    CheckAll::new(&mut s.all, "Everything").ui(ui);
    Switch::new(&mut s.wifi, "Wi-Fi").disabled(s.disabled).ui(ui);
    TextField::new("Name", &mut s.name).disabled(s.disabled).invalid(s.invalid).description(wrong).ui(ui);
    TextField::new("Find", &mut s.find).search().ui(ui);
    TextField::new("Password", &mut s.secret).password(&mut s.shown).ui(ui);
    TextField::new("Note", &mut s.note).lines(2).ui(ui);
    let size = Select::single("Size", &sizes(), &mut s.size).placeholder("None").disabled(s.disabled).invalid(s.invalid).search(plain::search).ui(ui);
    s.rects = vec![("save", save.response.rect), ("agree", agree.response.rect), ("size", size.response.rect)];
}

fn user_of(s: S, width: f32) -> User<'static, S> {
    let h = Harness::builder().with_size(vec2(width, 560.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

#[test]
fn edges_and_text_stand_out_in_both_themes() {
    for v in [Visuals::dark(), Visuals::light()] {
        let (page, field) = (v.panel_fill, v.extreme_bg_color);
        for (what, a, b, least) in [
            ("edge on the page", plain::edge(&v, false), page, 3.0),
            ("edge in a field", plain::edge(&v, false), field, 3.0),
            ("edge under the pointer", plain::edge(&v, true), page, 4.5),
            ("ring", v.selection.stroke.color, page, 3.0),
            ("tick", plain::on_text(&v), plain::on(&v), 4.5),
            ("a ticked box", plain::on(&v), page, 4.5),
            ("button", v.widgets.inactive.text_color(), v.widgets.inactive.weak_bg_fill, 4.5),
            ("button under the pointer", v.widgets.hovered.text_color(), v.widgets.hovered.weak_bg_fill, 4.5),
            ("button held", v.widgets.active.text_color(), v.widgets.active.weak_bg_fill, 4.5),
            ("placeholder", plain::placeholder(&v), field, 4.5),
            ("what is wrong", plain::wrong(&v), page, 4.5),
        ] {
            assert!(plain::contrast(a, b) >= least, "{what}, dark {}: {}", v.dark_mode, plain::contrast(a, b));
        }
    }
}

#[test]
fn what_is_chosen_can_be_read_whatever_the_theme() {
    assert!((plain::contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
    let mut v = Visuals::dark();
    for r in (0..=255).step_by(51) {
        for g in (0..=255).step_by(51) {
            for b in (0..=255).step_by(51) {
                v.override_text_color = Some(Color32::from_rgb(r, g, b));
                assert!(plain::contrast(plain::on_text(&v), plain::on(&v)) >= 4.5, "{:?}", plain::on(&v));
            }
        }
    }
}

/// Every state there is of these yes-or-no parts.
fn every(n: u32) -> impl Iterator<Item = Vec<bool>> {
    (0..1u32 << n).map(move |bits| (0..n).map(|i| bits & (1 << i) != 0).collect())
}

#[test]
fn no_state_changes_the_size() {
    let mut h = Harness::builder().with_size(vec2(400.0, 300.0)).build_ui_state(
        |ui: &mut Ui, seen: &mut Vec<(&'static str, egui::Vec2)>| {
            // All in one place: only their size counts.
            let mut at = |what, ui: &mut Ui, add: &mut dyn FnMut(&mut Ui) -> Rect| {
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(egui::pos2(10.0, 10.0), vec2(300.0, 40.0))));
                seen.push((what, add(&mut child).size()));
            };
            for b in every(6) {
                let st = ButtonState { hovered: b[0], pressed: b[1], focused: b[2], focus_visible: b[3], disabled: b[4], busy: b[5] };
                at("button", ui, &mut |ui| plain::button(ui, &st, "Save"));
            }
            for b in every(7) {
                for checked in [Checked::True, Checked::False, Checked::Mixed] {
                    let (hovered, pressed, focused, focus_visible) = (b[0], b[1], b[2], b[3]);
                    let st = CheckboxState { checked, hovered, pressed, focused, focus_visible, disabled: b[4], read_only: b[5], invalid: b[6] };
                    at("checkbox", ui, &mut |ui| plain::checkbox(ui, &st, "I agree"));
                }
            }
            for b in every(7) {
                let control = bisque_ui::ControlState { hovered: b[1], pressed: b[2], focused: b[3], focus_visible: b[4], disabled: b[5] };
                let st = ToggleState { on: b[0], control, read_only: b[6] };
                at("switch", ui, &mut |ui| plain::switch(ui, &st, "Wi-Fi"));
            }
            for b in every(8) {
                let control = bisque_ui::ControlState { hovered: b[1], pressed: b[2], focused: b[3], focus_visible: b[4], disabled: b[5] };
                let st = RadioState { checked: b[0], control, read_only: b[6], invalid: b[7] };
                at("radio", ui, &mut |ui| plain::radio(ui, &st, "All"));
            }
            for b in every(6) {
                let st = ListOptionState { active: b[0], focus_visible: b[1], selected: b[2], hovered: b[3], pressed: b[4], disabled: b[5] };
                at("option", ui, &mut |ui| plain::option(ui, &st, "Small", 24.0));
            }
            for b in every(6) {
                let text = if b[0] { LONG } else { "None" }.to_owned();
                let st = SelectState { text, placeholder: b[0], open: b[1], hovered: b[2], focus_visible: b[3], disabled: b[4], invalid: b[5], ..blank() };
                at("select", ui, &mut |ui| plain::select(ui, &st, 160.0));
            }
        },
        Vec::new(),
    );
    h.step();
    for what in ["button", "checkbox", "radio", "switch", "option", "select"] {
        let of: Vec<_> = h.state().iter().filter(|s| s.0 == what).map(|s| s.1).collect();
        assert!(of.len() >= 64, "{what}");
        assert!(of.iter().all(|s| *s == of[0]), "{what}: {of:?}");
        assert!(of[0].min_elem() >= 24.0, "{what}: {:?}", of[0]);
    }
}

fn blank() -> SelectState {
    SelectState {
        text: String::new(),
        placeholder: false,
        count: 0,
        open: false,
        hovered: false,
        pressed: false,
        focused: false,
        focus_visible: false,
        disabled: false,
        read_only: false,
        invalid: false,
        side: None,
    }
}

#[test]
fn focus_and_use_move_nothing() {
    let mut u = user_of(S::default(), 400.0);
    let was = u.state().rects.clone();
    for _ in 0..10 {
        u.tab();
        assert_eq!(u.state().rects, was, "{:?}", u.focused());
    }
    u.state_mut().busy = true;
    u.frames(3);
    assert_eq!(u.state().rects, was, "busy");
}

#[test]
fn all_can_be_used() {
    let mut u = user_of(S::default(), 400.0);
    u.click("Save");
    u.click("I agree");
    u.click("Everything");
    u.click("Wi-Fi");
    assert!(u.state().wifi);
    u.click("Name");
    u.type_text("Ada");
    assert_eq!((u.state().saved, u.state().agree, u.state().all, u.state().name.as_str()), (1, true, [true; 2], "Ada"));
    u.click("Find");
    u.type_text("abc");
    assert_eq!(u.state().find, "abc");
    u.click("Clear");
    assert_eq!(u.state().find, "");
    u.click("Show password");
    assert!(u.state().shown);
    u.click("Size");
    u.click("Medium");
    assert_eq!(u.state().size, Some(2));
}

#[test]
fn a_press_on_the_box_of_a_field_goes_to_its_text() {
    let mut u = user_of(S { name: "Ada".into(), ..S::default() }, 400.0);
    let beside = u.get_by_role_and_label(Role::TextInput, "Name").rect().left_center() - vec2(8.0, 0.0);
    u.click_at(beside);
    assert_eq!(u.focused().as_deref(), Some("Name"));
    // Again: it stays there, also while the button is held.
    u.press_at(beside, egui::PointerButton::Primary);
    u.frames(3);
    assert_eq!(u.focused().as_deref(), Some("Name"));
    // Moved a bit it is no click.
    u.hover_at(beside + vec2(0.0, 30.0));
    u.release_at(beside + vec2(0.0, 30.0), egui::PointerButton::Primary);
    u.frames(2);
    assert_eq!(u.focused().as_deref(), Some("Name"));
    u.type_text("!");
    assert_eq!(u.state().name, "Ada!");
    u.state_mut().disabled = true;
    u.settle();
    u.click_at(beside);
    assert_eq!(u.focused(), None, "not in a disabled one");
    // A finger that scrolls doesn't open the keyboard; one that taps does.
    let mut u = user_of(S::default(), 400.0);
    u.touch_down(beside);
    u.touch_move(beside + vec2(0.0, 60.0));
    u.touch_up(beside + vec2(0.0, 60.0));
    assert_eq!(u.focused(), None);
    u.touch_down(beside);
    u.frames(8);
    u.touch_up(beside);
    assert_eq!(u.focused().as_deref(), Some("Name"), "however long it is down");
    // The button in the box is not the box.
    u.click("Show password");
    assert_ne!(u.focused().as_deref(), Some("Password"));
}

/// How far the letters of `text` are from the middle of the box around or beside them, in pixels, both as egui rounds
/// them. `size`: of the box of a checkbox, a radio or a switch, if not all of `rect` is the box.
fn off_middle(h: &Harness<'_, Vec<(String, Rect, f32)>>, (text, rect, size): &(String, Rect, f32)) -> f32 {
    let ppp = h.ctx.pixels_per_point();
    let shapes = || h.output().shapes.iter().map(|s| &s.shape);
    let letters = shapes().find_map(|s| match s {
        egui::Shape::Text(t) if t.galley.text() == text => Some((t.pos.y * ppp).round() + t.galley.mesh_bounds.center().y * ppp),
        _ => None,
    });
    let painted = shapes().find_map(|s| match s {
        egui::Shape::Rect(r) if (r.rect.width() - size).abs() < 0.1 && rect.contains_rect(r.rect) => Some(r.rect),
        egui::Shape::Circle(c) if (c.radius * 2.0 + 1.0 - size).abs() < 0.1 && rect.contains(c.center) => Some(c.visual_bounding_rect()),
        _ => None,
    });
    let place = if *size > 0.0 { painted.unwrap_or_else(|| panic!("no box of {text}")) } else { *rect };
    letters.unwrap_or_else(|| panic!("no {text}")) - ((place.top() * ppp).round() + (place.bottom() * ppp).round()) / 2.0
}

#[test]
fn letters_are_in_the_middle_at_every_scale_and_size_of_text() {
    let mut wrong = vec![];
    for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 3.0] {
        for size in [11.0, 12.5, 14.0, 17.0, 20.0] {
            for height in [18.0, 32.0, 41.0] {
                let mut h = Harness::builder().with_size(vec2(400.0, 700.0)).with_pixels_per_point(scale).build_ui_state(
                    move |ui: &mut Ui, s: &mut Vec<(String, Rect, f32)>| {
                        s.clear();
                        ui.spacing_mut().interact_size.y = height;
                        for style in [egui::TextStyle::Body, egui::TextStyle::Button] {
                            ui.style_mut().text_styles.insert(style, egui::FontId::proportional(size));
                        }
                        let items = Collection::new(vec![Item::new(1, "HHHHH")]);
                        s.push(("H".into(), Button::new("H").ui(ui).response.rect, 0.0));
                        s.push(("HH".into(), Checkbox::new(&mut true, "HH").ui(ui).response.rect, 18.0));
                        s.push(("HHH".into(), Switch::new(&mut true, "HHH").ui(ui).response.rect, 36.0));
                        s.push(("HHHH".into(), RadioGroup::new("Radio", &[Item::new(1, "HHHH")], &mut None).ui(ui).radios[0].rect, 18.0));
                        s.push(("HHHHH".into(), Select::single("Select", &items, &mut Some(1)).ui(ui).response.rect, 0.0));
                        let field = TextField::new("Field", &mut "HHHHHH".to_owned()).show(ui, |ui, field| {
                            s.push(("HHHHHH".into(), plain::text_field(ui, field, 200.0), 0.0));
                        });
                        assert!(!field.changed);
                    },
                    Vec::new(),
                );
                bisque_ui::install(&h.ctx);
                h.run();
                for one in h.state() {
                    let (text, off) = (&one.0, off_middle(&h, one));
                    // Half a pixel is what an odd number of them leaves. In a field also half a point, as its margins
                    // are whole ones.
                    let most = match text.len() {
                        6 => 1.0 + scale / 2.0,
                        // egui doesn't round a circle.
                        4 => 1.0,
                        _ => 0.5,
                    };
                    if off.abs() > most + 0.01 {
                        wrong.push(format!("{text}, {scale} x, text {size}, height {height}: {off:.2} pixels"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} not in the middle:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn what_is_wrong_is_red_in_a_theme_with_one_colour_for_text() {
    let mut u = user_of(S { invalid: true, ..S::default() }, 400.0);
    u.harness().ctx.all_styles_mut(|s| s.visuals.override_text_color = Some(Color32::GOLD));
    u.settle();
    let red = plain::wrong(&u.harness().ctx.global_style().visuals);
    let said = u.harness().output().shapes.iter().any(|s| match &s.shape {
        egui::Shape::Text(t) => t.galley.text() == "Something is wrong" && t.override_text_color == Some(red),
        _ => false,
    });
    assert!(said);
}

#[test]
fn in_a_row_that_wraps_what_does_not_fit_goes_to_the_next_line() {
    let mut h = Harness::builder().with_size(vec2(150.0, 300.0)).build_ui_state(
        |ui: &mut Ui, s: &mut Vec<Rect>| {
            s.clear();
            ui.horizontal_wrapped(|ui| s.extend(["Save", "Print", "Send", "Close"].map(|b| Button::new(b).ui(ui).response.rect)));
        },
        Vec::new(),
    );
    h.run();
    let rects = h.state();
    assert!(rects.iter().all(|r| r.height() == rects[0].height() && r.right() <= 150.0), "{rects:?}");
    assert!(rects[3].top() > rects[0].top(), "{rects:?}");
}

#[test]
fn it_is_accessible_and_says_nothing_twice() {
    for theme in [Theme::Dark, Theme::Light] {
        for invalid in [false, true] {
            let mut u = user_of(S { invalid, ..S::default() }, 400.0);
            u.harness().ctx.set_theme(theme);
            u.settle();
            Lint::default().target_size(24.0).assert(&u.root().accesskit_node());
            // What is painted beside a control is its name or its description: no text of its own.
            for label in ["Save", "I agree", "Everything", "Name", "Find", "Password", "Note", "Size", "Something is wrong"] {
                assert_eq!(u.query_all_by_role(Role::Label).filter(|n| n.accesskit_node().value().as_deref() == Some(label)).count(), 0, "{label}");
            }
            u.click("Size");
            Lint::default().target_size(24.0).assert(&u.root().accesskit_node());
        }
    }
}

#[test]
fn it_stays_in_a_narrow_place_and_wraps() {
    let of = |width: f32| {
        let h = Harness::builder().with_size(vec2(width, 400.0)).build_ui_state(
            |ui: &mut Ui, s: &mut Vec<Rect>| {
                s.clear();
                s.push(ui.max_rect());
                s.push(Button::new(LONG).ui(ui).response.rect);
                s.push(Checkbox::new(&mut true, LONG).ui(ui).response.rect);
                s.push(TextField::new(LONG, &mut String::new()).ui(ui).response.unwrap().rect);
                s.push(Select::single(LONG, &sizes(), &mut None).placeholder(LONG).ui(ui).response.rect);
            },
            Vec::new(),
        );
        h.state().clone()
    };
    let (narrow, wide) = (of(150.0), of(900.0));
    for (i, r) in narrow.iter().enumerate().skip(1) {
        assert!(r.width() <= narrow[0].width() + 0.5, "{i}: {r:?} in {:?}", narrow[0]);
    }
    assert!(narrow[1].height() > wide[1].height() && narrow[2].height() > wide[2].height(), "the button and the checkbox have several lines");
    assert_eq!(narrow[4].height(), wide[4].height(), "a select has one, cut short");
}

#[test]
fn right_to_left_the_box_is_on_the_right() {
    for (tag, right) in [("en-US", false), ("ar-EG", true)] {
        let mut h = Harness::builder().with_size(vec2(300.0, 100.0)).build_ui_state(
            |ui: &mut Ui, rect: &mut Rect| {
                *rect = Checkbox::new(&mut true, "I agree").ui(ui).response.rect;
            },
            Rect::NOTHING,
        );
        bisque_ui::install(&h.ctx);
        bisque_ui::set_locale(&h.ctx, bisque_ui::Locale::new(tag));
        h.run();
        let whole = *h.state();
        let boxes = h.output().shapes.iter().filter_map(|s| match &s.shape {
            egui::Shape::Rect(r) if (r.rect.width() - 18.0).abs() < 0.1 => Some(r.rect),
            _ => None,
        });
        let boxes: Vec<_> = boxes.collect();
        assert_eq!(boxes.len(), 1, "{tag}: {boxes:?}");
        assert_eq!(boxes[0].center().x > whole.center().x, right, "{tag}: {boxes:?} in {whole:?}");
    }
}

#[test]
fn what_is_disabled_is_faded_once() {
    let mut h = Harness::builder().with_size(vec2(400.0, 300.0)).build_ui(|ui| {
        Button::new("one").disabled(true).ui(ui);
        CheckboxGroup::new("Group").disabled(true).show(ui, |ui| Checkbox::new(&mut true, "two").disabled(true).ui(ui));
        ButtonGroup::new("Buttons").disabled(true).show(ui, |ui, _| Button::new("three").ui(ui));
        ui.add_enabled_ui(false, |ui| Switch::new(&mut true, "four").disabled(true).ui(ui));
    });
    bisque_ui::install(&h.ctx);
    h.run();
    let mut faded = 0;
    for s in &h.output().shapes {
        if let egui::Shape::Text(t) = &s.shape {
            assert!((120..=136).contains(&t.fallback_color.a()), "{}: {:?}", t.galley.text(), t.fallback_color);
            faded += 1;
        }
    }
    assert_eq!(faded, 4);
}

/// A frame with a shadow is several shapes in one.
fn blurred(shape: &egui::Shape) -> bool {
    match shape {
        egui::Shape::Rect(r) => r.blur_width > 0.0,
        egui::Shape::Vec(all) => all.iter().any(blurred),
        _ => false,
    }
}

#[test]
fn nothing_moves_and_nothing_has_a_shadow() {
    let mut u = user_of(S { busy: true, ..S::default() }, 400.0);
    u.click("Wi-Fi");
    let shapes = |u: &mut User<'_, S>| {
        u.harness().step();
        format!("{:?}", u.harness().output().shapes)
    };
    // Half a second later all is as it was, and nobody has asked for another frame.
    let first = shapes(&mut u);
    for _ in 0..8 {
        assert!(shapes(&mut u) == first);
    }
    let wait = u.harness().output().viewport_output[&egui::ViewportId::ROOT].repaint_delay;
    assert!(wait.as_secs() > 60, "{wait:?}");
    u.click("Size");
    let open = u.harness().output().shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == "Small"));
    assert!(open, "the list is open");
    assert!(!u.harness().output().shapes.iter().any(|s| blurred(&s.shape)), "also around the open list");
}

/// Where the thumbs of the scroll bars are: narrow and high, at the right edge.
fn thumbs(h: &Harness<'_, f32>) -> Vec<Rect> {
    let bar = |r: Rect| r.width() < 20.0 && r.height() >= 24.0 && r.left() > 150.0;
    let shapes = h.output().shapes.iter();
    let filled = shapes.filter_map(|s| match &s.shape {
        egui::Shape::Rect(r) if r.fill.a() > 0 && bar(r.rect) => Some(r.rect),
        _ => None,
    });
    filled.collect()
}

#[test]
fn a_scroll_bar_is_beside_the_content_and_stays_as_wide() {
    for own in [false, true] {
        let mut h = Harness::builder().with_size(vec2(220.0, 200.0)).build_ui_state(
            move |ui: &mut Ui, right: &mut f32| {
                ui.set_max_size(vec2(200.0, 160.0));
                let lines = |ui: &mut Ui| {
                    *right = ui.max_rect().right();
                    for i in 0..40 {
                        ui.label(format!("Line {i}"));
                    }
                };
                if own {
                    ScrollArea::vertical("Lines").max_height(160.0).ui(ui, lines);
                } else {
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, lines);
                }
            },
            0.0,
        );
        bisque_ui::install(&h.ctx);
        h.ctx.all_styles_mut(|s| s.spacing.scroll = plain::scroll_style(ShowBars::Auto));
        h.run();
        let before = thumbs(&h);
        assert_eq!(before.len(), 1, "{before:?}");
        assert_eq!(before[0].width(), 6.0);
        assert!(before[0].left() >= *h.state() + 1.0, "{before:?} over what ends at {}", h.state());
        // On it, and held.
        h.hover_at(before[0].center());
        h.run();
        assert_eq!(thumbs(&h), before, "pointed at");
        h.event(egui::Event::PointerButton { pos: before[0].center(), button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE });
        h.run();
        assert_eq!(thumbs(&h), before, "held");
    }
}

/// A bar that takes room takes it from the rows: they are not cut off at its strip, from the first frame on.
#[test]
fn rows_end_where_the_strip_of_the_bar_begins() {
    #[derive(Default)]
    struct Long {
        shown: bool,
        one: Option<u32>,
        open: bisque_ui::Expanded<u32>,
        /// A menu item, and what is seen of it.
        item: Option<(Rect, Rect)>,
    }
    let styles = [plain::scroll_style(ShowBars::Auto), plain::scroll_style(ShowBars::Hover), egui::style::ScrollStyle::solid()];
    for (style, kind) in styles.iter().flat_map(|s| ["combobox", "select", "list", "tree", "menu"].map(|k| (*s, k))) {
        let items = Collection::new((0..60).map(|i| Item::new(i, format!("Row {i}"))).collect());
        let data = TreeData::new((0..60).map(|i| TreeNode::new(i, format!("Row {i}"))));
        let show = move |ui: &mut Ui, s: &mut Long| {
            ui.set_max_width(200.0);
            if !s.shown {
                return;
            }
            match kind {
                "combobox" => drop(Combobox::new("List", &items, &mut s.one).show(ui, &mut bisque_ui::wireframe::Wireframe)),
                "select" => drop(Select::single("List", &items, &mut s.one).ui(ui)),
                "list" => drop(ListBox::single("List", &items, &mut s.one).show_rows(ui, 28.0, 140.0, |ui, i, _| drop(ui.label(&i.label)))),
                "tree" => drop(Tree::single("List", &data, &mut s.open, &mut s.one).show_rows(ui, 28.0, 140.0, |ui, i, _| drop(ui.label(&i.label)))),
                _ => drop(MenuButton::new("List").show(
                    ui,
                    |ui, _| drop(ui.label("List")),
                    |ui, m| {
                        for i in 0..60 {
                            let name = format!("Row {i}");
                            let out = m.item(ui, name, false, |ui, _| ui.allocate_exact_size(vec2(150.0, 28.0), egui::Sense::hover()).0);
                            if i == 1 {
                                s.item = Some((out.inner, ui.clip_rect()));
                            }
                        }
                    },
                )),
            }
        };
        let h = Harness::builder().with_size(vec2(400.0, 300.0)).build_ui_state(show, Long::default());
        bisque_ui::install(&h.ctx);
        h.ctx.all_styles_mut(|s| s.spacing.scroll = style);
        let mut u = User::new(h);
        let room = style.allocated_width();
        assert!(room > 5.0);
        // It comes only now, so that its first frame is seen.
        u.state_mut().shown = true;
        u.frames(1);
        if !["list", "tree"].contains(&kind) {
            u.tab_to("List");
            u.key(Key::ArrowDown);
        }
        for frame in 0..3 {
            if kind == "menu" {
                let (item, seen) = u.state().item.expect("an open menu");
                assert!(item.right() <= seen.right() + 0.5, "{kind}, frame {frame}: {item:?} in {seen:?}");
            } else {
                let (list, row) = if kind == "tree" { (Role::Tree, Role::TreeItem) } else { (Role::ListBox, Role::ListBoxOption) };
                let list = u.query_all_by_role(list).next().expect(kind).rect();
                let rows: Vec<Rect> = u.query_all_by_role(row).map(|n| n.rect()).collect();
                assert!(rows.len() > 2, "{kind}");
                for row in rows {
                    assert!(row.right() <= list.right() - room + 0.5, "{kind}, frame {frame}: {row:?} under the bar of {list:?}");
                    assert!(row.right() >= list.right() - room - 6.0, "{kind}, frame {frame}: {row:?} is too narrow for {list:?}");
                }
            }
            u.frames(1);
        }
    }
}

#[test]
fn a_number_field_is_one_box_with_its_buttons_in_it() {
    for (rtl, width) in [(false, 160.0), (true, 160.0), (false, 90.0)] {
        let show = move |ui: &mut Ui, s: &mut (Option<f64>, Rect)| {
            let dir = if rtl { bisque_ui::core::Direction::Rtl } else { bisque_ui::core::Direction::Ltr };
            bisque_ui::set_locale(ui.ctx(), bisque_ui::Locale::new("en").direction(dir));
            NumberField::new("Guests", &mut s.0).show(ui, |ui, p| s.1 = plain::number_field(ui, p, width));
        };
        let h = Harness::builder().with_size(vec2(300.0, 100.0)).with_step_dt(1.0 / 60.0).build_ui_state(show, (Some(2.0), Rect::NOTHING));
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        let (less, more, field) = (u.rect("Decrease Guests"), u.rect("Increase Guests"), u.state().1);
        assert!((field.width() - width).abs() < 0.6 && (field.height() - 32.0).abs() < 0.6, "{field:?}");
        for button in [less, more] {
            assert!(field.contains_rect(button) && button.width() >= 24.0 && button.height() >= 24.0, "{button:?} in {field:?}");
            assert!((button.center().y - field.center().y).abs() < 0.6, "{button:?} in {field:?}");
        }
        assert!((less.right() - more.left()).abs() < 0.6, "beside each other: {less:?} {more:?}");
        assert!((field.right() - more.right() - 4.0).abs() < 0.6 || rtl, "at the end: {more:?} in {field:?}");
        u.click("Increase Guests");
        u.click("Increase Guests");
        u.click("Decrease Guests");
        assert_eq!(u.state().0, Some(3.0));
        assert_eq!(u.state().1, field, "nothing moves");
    }
}

#[test]
fn the_app_says_when_scroll_bars_show() {
    for bars in [ShowBars::Auto, ShowBars::Hover] {
        let mut h = Harness::builder().with_size(vec2(220.0, 200.0)).build_ui_state(
            |ui: &mut Ui, _: &mut f32| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| ui.allocate_space(vec2(10.0, 900.0)));
            },
            0.0,
        );
        h.ctx.all_styles_mut(|s| s.spacing.scroll = plain::scroll_style(bars));
        h.run();
        assert_eq!(thumbs(&h).len(), usize::from(bars == ShowBars::Auto), "{bars:?}");
        h.hover_at(egui::pos2(60.0, 60.0));
        h.run();
        assert_eq!(thumbs(&h).len(), 1, "{bars:?}, pointed at");
    }
}

#[test]
fn a_part_can_be_painted_by_the_app() {
    let mut h = Harness::builder().with_size(vec2(300.0, 100.0)).build_ui_state(
        |ui: &mut Ui, on: &mut bool| {
            // Its own layout, with the box of the plain look on the right.
            Checkbox::new(on, "Mine").show(ui, |ui, state| {
                let (rect, _) = ui.allocate_exact_size(vec2(120.0, 24.0), egui::Sense::hover());
                plain::check_box(ui, Rect::from_center_size(rect.right_center() - vec2(12.0, 0.0), egui::Vec2::splat(16.0)), state);
            });
        },
        false,
    );
    bisque_ui::install(&h.ctx);
    h.run();
    h.get_by_role_and_label(Role::CheckBox, "Mine").click();
    h.run();
    assert!(*h.state());
}

#[test]
fn the_keyboard_works_as_ever() {
    let mut u = user_of(S::default(), 400.0);
    u.tab_to("Save");
    u.key(Key::Enter);
    u.tab_to("I agree");
    u.key(Key::Space);
    u.tab_to("Size");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!((u.state().saved, u.state().agree, u.state().size), (1, true, Some(1)));
}
