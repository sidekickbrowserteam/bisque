//! ColorArea, ColorSlider, ColorField and ColorSwatch: ported cases of React Aria, React Spectrum and Zag
//! (docs/changes/0116), plus battle tests. The colour itself is tested in `bisque-core`.

use bisque_test::User;
use bisque_ui::core::locale::Direction;
use bisque_ui::{
    Button, Channel, Color, ColorArea, ColorAreaState, ColorField, ColorSlider, ColorSpace, ColorSwatch, ColorWheel, ColorWheelState, Locale, PointerType,
};
use egui::accesskit::{Action, ActionData, Role};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    color: Color,
    channels: [Channel; 2],
    slider: Option<Channel>,
    alpha: bool,
    rtl: bool,
    disabled: bool,
    read_only: bool,
    area: Option<ColorAreaState>,
    track: Rect,
    track_ends: [String; 2],
    changes: Vec<PointerType>,
    commits: usize,
}

fn of(color: &str) -> S {
    S {
        color: Color::parse(color).unwrap(),
        channels: [Channel::Saturation, Channel::Brightness],
        slider: Some(Channel::Hue),
        alpha: false,
        rtl: false,
        disabled: false,
        read_only: false,
        area: None,
        track: Rect::NOTHING,
        track_ends: Default::default(),
        changes: vec![],
        commits: 0,
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(if s.rtl { Direction::Rtl } else { Direction::Ltr }));
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let mut seen = None;
    let area = ColorArea::new("Color", &mut s.color).channels(s.channels[0], s.channels[1]).disabled(s.disabled);
    let out = area.show(ui, Vec2::new(200.0, 100.0), |ui, st| {
        seen = Some(*st);
        ui.painter().add(bisque_ui::color_gradient(st.rect, 8, 8, |at| st.color_at(at)));
    });
    s.area = seen;
    s.changes.extend(out.changed);
    s.commits += usize::from(out.committed);
    if let Some(channel) = s.slider {
        let (mut track, mut ends) = (Rect::NOTHING, [String::new(), String::new()]);
        let out = ColorSlider::new(channel, &mut s.color).disabled(s.disabled).show(ui, Vec2::new(200.0, 20.0), |_, st| {
            track = st.slider.track;
            ends = [track.left_center(), track.right_center()].map(|at| st.color_at(at).hexa());
        });
        (s.track, s.track_ends) = (track, ends);
        s.changes.extend(out.changed);
        s.commits += usize::from(out.committed);
    }
    let field = ColorField::new("Hex", &mut s.color).alpha(s.alpha).disabled(s.disabled).read_only(s.read_only);
    let out = field.show(ui, |ui, p| {
        p.input(ui, 90.0);
    });
    if out.changed {
        s.changes.push(PointerType::Keyboard);
        s.commits += 1;
    }
    ColorSwatch::new(&s.color).show(ui, Vec2::splat(20.0), |ui, rect, color| {
        ui.painter().rect_filled(rect, 0.0, color);
    });
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

type U = User<'static, S>;

fn user(s: S) -> U {
    let h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn color(u: &U) -> String {
    u.state().color.to_string()
}

fn heard(u: &U, name: &str) -> String {
    u.find(name).accesskit_node().data().value().unwrap_or_default().to_owned()
}

/// What the swatch is called.
fn swatch(u: &U) -> String {
    u.get_by_role(Role::Image).accesskit_node().label().unwrap_or_default()
}

fn area(u: &U) -> ColorAreaState {
    u.state().area.unwrap()
}

/// The place in the area at these percentages from the left and from below.
fn place(u: &U, x: f32, y: f32) -> Pos2 {
    let r = area(u).rect;
    Pos2::new(r.left() + r.width() * x / 100.0, r.bottom() - r.height() * y / 100.0)
}

// --- Together -----------------------------------------------------------------------------------

/// React Aria ColorPicker "renders".
#[test]
fn react_aria_a_picker_of_all_of_them() {
    let mut u = user(of("#f00"));
    assert_eq!(swatch(&u), "vibrant red");
    let number = |u: &U, name: &str| u.find(name).accesskit_node().data().numeric_value();
    assert_eq!((number(&u, "Saturation"), number(&u, "Hue"), heard(&u, "Hex").as_str()), (Some(100.0), Some(0.0), "#FF0000"));
    u.tab_to("Hex");
    u.type_text("00f");
    assert_eq!(swatch(&u), "vibrant red", "not before it is taken over");
    u.tab();
    assert_eq!(swatch(&u), "dark vibrant blue");
    assert_eq!((number(&u, "Saturation"), number(&u, "Hue"), heard(&u, "Hex").as_str()), (Some(100.0), Some(240.0), "#0000FF"));
}

/// Going to grey or black, by any of them, doesn't set the hue back.
#[test]
fn the_hue_survives_grey_and_black() {
    let mut u = user(of("hsb(240, 80%, 60%)"));
    let at = place(&u, 0.0, 60.0);
    u.click_at(at);
    assert_eq!((color(&u).as_str(), heard(&u, "Hue").as_str()), ("hsb(240, 0%, 60%)", "240°, blue"));
    let at = place(&u, 50.0, 0.0);
    u.click_at(at);
    assert_eq!(color(&u), "hsb(240, 50%, 0%)");
    u.tab_to("Hex");
    u.type_text("#808080");
    u.key(Key::Enter);
    assert_eq!((u.state().color.get(Channel::Hue), heard(&u, "Hex").as_str()), (240.0, "#808080"));
    // The hue slider also moves on a grey.
    u.tab_to("Hue");
    u.key(Key::ArrowRight);
    assert_eq!((u.state().color.get(Channel::Hue), u.state().color.hex().as_str()), (241.0, "#808080"));
    // One of red, green and blue leaves the colour where its hue is.
    let mut u = user(S { slider: Some(Channel::Red), ..of("hsb(240, 0%, 0%)") });
    u.tab_to("Red");
    u.key(Key::ArrowRight);
    u.key(Key::ArrowLeft);
    assert_eq!((u.state().color.space(), u.state().color.hex().as_str()), (ColorSpace::Hsb, "#000000"));
}

/// Shown alone, nothing changes the colour: not its rounding either.
#[test]
fn what_is_only_shown_changes_nothing() {
    let mut u = user(of("#143c28"));
    for name in ["Saturation", "Hue", "Hex", "After"] {
        u.tab_to(name);
    }
    let thumb = area(&u).thumb.center();
    u.click_at(thumb);
    assert_eq!((color(&u).as_str(), u.state().changes.len(), u.state().commits), ("rgb(20, 60, 40)", 0, 0));
}

// --- Area ---------------------------------------------------------------------------------------

#[test]
fn react_aria_the_area_says_what_it_is() {
    let u = user(of("hsb(240, 50%, 70%)"));
    let group = u.find("Color").accesskit_node();
    assert_eq!((group.role(), group.data().role_description()), (Role::Group, Some("2D slider")));
    for (name, value, says) in [("Saturation", 50.0, "50%, Brightness 70%, "), ("Brightness", 70.0, "70%, Saturation 50%, ")] {
        let node = u.find(name).accesskit_node();
        assert_eq!((node.role(), node.parent_id()), (Role::Slider, Some(group.id())));
        let d = node.data();
        assert_eq!((d.numeric_value(), d.min_numeric_value(), d.max_numeric_value()), (Some(value), Some(0.0), Some(100.0)));
        assert_eq!((d.numeric_value_step(), d.numeric_value_jump()), (Some(1.0), Some(10.0)));
        assert!(d.value().unwrap().starts_with(says), "{:?}", d.value());
    }
}

/// React Spectrum "keyboard events": arrows, Shift, Page Up and Down, Home and End, both directions.
#[test]
fn react_spectrum_the_keys_of_the_area() {
    for rtl in [false, true] {
        let mut u = user(S { rtl, ..of("hsb(200, 50%, 50%)") });
        u.tab_to("Saturation");
        let side = if rtl { -1.0 } else { 1.0 };
        let shift = Modifiers::SHIFT;
        let none = Modifiers::NONE;
        for (modifiers, key, across, up) in [
            (none, Key::ArrowRight, side, 0.0),
            (none, Key::ArrowLeft, -side, 0.0),
            (none, Key::ArrowUp, 0.0, 1.0),
            (none, Key::ArrowDown, 0.0, -1.0),
            (shift, Key::ArrowRight, side * 10.0, 0.0),
            (shift, Key::ArrowLeft, -side * 10.0, 0.0),
            (shift, Key::ArrowUp, 0.0, 10.0),
            (shift, Key::ArrowDown, 0.0, -10.0),
            (none, Key::PageUp, 0.0, 10.0),
            (none, Key::PageDown, 0.0, -10.0),
            (none, Key::End, side * 10.0, 0.0),
            (none, Key::Home, -side * 10.0, 0.0),
        ] {
            u.state_mut().color = Color::parse("hsb(200, 50%, 50%)").unwrap();
            let commits = u.state().commits;
            u.chord(modifiers, key);
            let is = u.state().color;
            assert_eq!((is.get(Channel::Saturation), is.get(Channel::Brightness)), (50.0 + across, 50.0 + up), "{key:?} {modifiers:?} {rtl}");
            assert_eq!((u.state().commits, u.state().changes.last()), (commits + 1, Some(&PointerType::Keyboard)));
            assert_eq!(u.focused().as_deref(), Some(if up == 0.0 { "Saturation" } else { "Brightness" }), "{key:?}");
        }
    }
}

/// React Spectrum: at the ends it stops and reports nothing; the keys of a shortcut are not its own.
#[test]
fn react_spectrum_the_area_stops_at_its_ends() {
    let mut u = user(of("hsb(200, 100%, 100%)"));
    u.tab_to("Saturation");
    for key in [Key::ArrowRight, Key::ArrowUp, Key::PageUp, Key::End] {
        u.key(key);
    }
    u.chord(Modifiers::COMMAND, Key::ArrowLeft);
    u.chord(Modifiers::ALT, Key::ArrowDown);
    assert_eq!((color(&u).as_str(), u.state().changes.len(), u.state().commits), ("hsb(200, 100%, 100%)", 0, 0));
    u.hold(Key::PageDown, 3);
    assert_eq!(color(&u), "hsb(200, 100%, 60%)", "a held key goes on");
}

/// One Tab stop, the slider that had the focus last; after a key only what it changed is said.
#[test]
fn react_aria_the_area_is_one_tab_stop() {
    let mut u = user(of("hsb(200, 50%, 50%)"));
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Saturation"));
    assert!(area(&u).focus_visible);
    assert!(heard(&u, "Saturation").starts_with("50%, Brightness 50%, "));
    u.key(Key::ArrowUp);
    assert_eq!(u.focused().as_deref(), Some("Brightness"));
    assert_eq!(heard(&u, "Brightness"), format!("51%, {}", swatch(&u)));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Hue"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Brightness"));
    assert!(heard(&u, "Brightness").starts_with("51%, Saturation 50%, "));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Before"));
}

/// React Spectrum "mouse events": pressing moves it there, dragging on, also outside, and it is committed once.
#[test]
fn react_spectrum_pressing_and_dragging_the_area() {
    for rtl in [false, true] {
        let mut u = user(S { rtl, ..of("hsb(200, 50%, 50%)") });
        let x = |right: f32| if rtl { 100.0 - right } else { right };
        let at = place(&u, x(20.0), 80.0);
        u.press_at(at, PointerButton::Primary);
        assert_eq!((color(&u).as_str(), u.state().commits), ("hsb(200, 20%, 80%)", 0));
        assert!(area(&u).dragging && area(&u).focused && !area(&u).focus_visible);
        assert_eq!(u.focused().as_deref(), Some("Saturation"));
        let at = place(&u, x(40.0), 70.0);
        u.hover_at(at);
        assert_eq!(color(&u), "hsb(200, 40%, 70%)");
        let at = place(&u, x(150.0), -50.0);
        u.hover_at(at);
        assert_eq!((color(&u).as_str(), u.state().commits), ("hsb(200, 100%, 0%)", 0));
        u.release_at(at, PointerButton::Primary);
        assert_eq!((u.state().commits, area(&u).dragging), (1, false));
        let at = place(&u, x(40.0), 70.0);
        u.hover_at(at);
        assert_eq!(color(&u), "hsb(200, 100%, 0%)", "let go");
    }
}

/// The thumb is taken where it is grabbed, and pressing it changes nothing.
#[test]
fn react_spectrum_the_thumb_is_held_where_it_was_grabbed() {
    let mut u = user(of("hsb(200, 50%, 50%)"));
    let grab = area(&u).thumb.center() + Vec2::new(6.0, -4.0);
    u.press_at(grab, PointerButton::Primary);
    assert!(area(&u).dragging);
    assert_eq!((color(&u).as_str(), u.state().changes.len()), ("hsb(200, 50%, 50%)", 0));
    u.hover_at(grab + Vec2::new(20.0, -10.0));
    assert_eq!(color(&u), "hsb(200, 60%, 60%)");
    u.release_at(grab, PointerButton::Primary);
    // There and back is no change.
    let commits = u.state().commits;
    let from = area(&u).thumb.center();
    u.press_at(from, PointerButton::Primary);
    u.hover_at(from + Vec2::new(30.0, 0.0));
    u.hover_at(from);
    u.release_at(from, PointerButton::Primary);
    assert_eq!(u.state().commits, commits);
    // Other buttons and a press with Ctrl are not for it.
    let was = color(&u);
    let at = place(&u, 10.0, 10.0);
    u.press_at(at, PointerButton::Secondary);
    u.release_at(at, PointerButton::Secondary);
    assert_eq!(color(&u), was);
}

#[test]
fn a_finger_moves_the_area() {
    let mut u = user(of("hsb(200, 50%, 50%)"));
    let (from, to) = (place(&u, 20.0, 20.0), place(&u, 80.0, 90.0));
    u.touch_down(from);
    u.touch_move(to);
    u.touch_up(to);
    assert_eq!((color(&u).as_str(), u.state().commits), ("hsb(200, 80%, 90%)", 1));
    assert!(u.state().changes.contains(&PointerType::Touch));
}

/// A screen reader has two sliders: each can get the focus, be moved and be set.
#[test]
fn a_screen_reader_uses_both_sliders_of_the_area() {
    let mut u = user(of("hsb(200, 50%, 50%)"));
    u.at("Brightness", Action::Focus);
    assert_eq!(u.focused().as_deref(), Some("Brightness"));
    u.at("Brightness", Action::Increment);
    u.at("Saturation", Action::Decrement);
    assert_eq!((color(&u).as_str(), u.state().commits), ("hsb(200, 49%, 51%)", 2));
    u.at_with("Saturation", Action::SetValue, Some(ActionData::NumericValue(250.0)));
    u.at_with("Brightness", Action::SetValue, Some(ActionData::Value("12.4".into())));
    assert_eq!(color(&u), "hsb(200, 100%, 12%)");
    assert_eq!(u.state().changes, [PointerType::Virtual; 4]);
    u.at_with("Brightness", Action::SetValue, Some(ActionData::Value("a lot".into())));
    u.at_with("Brightness", Action::SetValue, Some(ActionData::NumericValue(f64::NAN)));
    assert!(u.state().color.get(Channel::Brightness) <= 12.0);
}

/// React Spectrum "different color spaces": the channels say which.
#[test]
fn react_spectrum_other_channels() {
    let mut u = user(S { channels: [Channel::Red, Channel::Green], ..of("#102030") });
    let at = place(&u, 100.0, 0.0);
    u.click_at(at);
    assert_eq!((color(&u).as_str(), area(&u).color.space()), ("rgb(255, 0, 48)", ColorSpace::Rgb));
    u.key(Key::PageUp);
    assert_eq!(color(&u), "rgb(255, 17, 48)");
    let mut u = user(S { channels: [Channel::Hue, Channel::Lightness], slider: None, ..of("hsl(100, 60%, 50%)") });
    u.tab_to("Hue");
    u.key(Key::End);
    u.key(Key::ArrowDown);
    assert_eq!(color(&u), "hsl(115, 60%, 49%)");
    // An area of brightness for a colour with a lightness.
    let mut u = user(of("hsl(120, 100%, 50%)"));
    assert_eq!(area(&u).color.to_string(), "hsb(120, 100%, 100%)");
    u.tab_to("Saturation");
    u.key(Key::ArrowDown);
    assert_eq!(color(&u), "hsb(120, 100%, 99%)");
}

/// The ground is in full colour, whatever the alpha is, and the thumb where its colour is.
#[test]
fn the_ground_shows_what_is_picked() {
    for rtl in [false, true] {
        let u = user(S { rtl, ..of("hsba(120, 50%, 50%, 0.3)") });
        let a = area(&u);
        let (start, end) = if rtl { (a.rect.right(), a.rect.left()) } else { (a.rect.left(), a.rect.right()) };
        for (x, y, hex) in
            [(start, a.rect.top(), "#FFFFFF"), (end, a.rect.top(), "#00FF00"), (start, a.rect.bottom(), "#000000"), (end, a.rect.bottom(), "#000000")]
        {
            assert_eq!(a.color_at(Pos2::new(x, y)).hexa(), format!("{hex}FF"));
        }
        assert!(a.color_at(a.thumb.center()).looks_like(&a.color.with(Channel::Alpha, 1.0)));
    }
}

/// Disabled: no Tab stop, no pointer, no screen reader.
#[test]
fn react_aria_disabled() {
    let mut u = user(S { disabled: true, ..of("hsb(200, 50%, 50%)") });
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    for name in ["Color", "Saturation", "Brightness", "Hue", "Hex"] {
        assert!(u.find(name).accesskit_node().is_disabled(), "{name}");
    }
    let (from, to) = (area(&u).thumb.center(), place(&u, 10.0, 10.0));
    u.drag(from, to, 3);
    u.at("Saturation", Action::Increment);
    u.at("Brightness", Action::Focus);
    let (from, to) = (u.state().track.left_center(), u.state().track.center());
    u.drag(from, to, 3);
    assert_eq!((color(&u).as_str(), u.state().changes.len()), ("hsb(200, 50%, 50%)", 0));
    assert!(!area(&u).focused && !area(&u).dragging && !area(&u).hovered);
}

/// It becomes disabled while it is dragged: the drag is over.
#[test]
fn a_drag_ends_when_the_area_is_disabled() {
    let mut u = user(of("hsb(200, 50%, 50%)"));
    let (from, to) = (place(&u, 20.0, 20.0), place(&u, 80.0, 80.0));
    u.press_at(from, PointerButton::Primary);
    u.state_mut().disabled = true;
    u.settle();
    u.state_mut().disabled = false;
    u.hover_at(to);
    assert_eq!(color(&u), "hsb(200, 20%, 20%)");
}

// --- Slider -------------------------------------------------------------------------------------

/// React Spectrum ColorSlider: its name, its value in words, its steps and pages.
#[test]
fn react_spectrum_a_slider_for_each_channel() {
    for (channel, color, name, value, says, page) in [
        (Channel::Hue, "hsb(200, 50%, 50%)", "Hue", 200.0, "200°, cyan blue", 215.0),
        (Channel::Lightness, "hsl(0, 100%, 50%)", "Lightness", 50.0, "50%, vibrant red", 60.0),
        (Channel::Red, "#ff0000", "Red", 255.0, "255, vibrant red", 255.0),
        (Channel::Blue, "#ffffff", "Blue", 255.0, "255, white", 255.0),
        (Channel::Alpha, "hsba(0, 100%, 100%, 0.5)", "Alpha", 0.5, "50%", 0.6),
    ] {
        let mut u = user(S { slider: Some(channel), ..of(color) });
        let node = u.find(name).accesskit_node();
        assert_eq!((node.role(), node.data().numeric_value(), node.data().max_numeric_value()), (Role::Slider, Some(value), Some(channel.max())));
        assert_eq!(heard(&u, name), says);
        u.tab_to(name);
        u.key(Key::PageUp);
        assert_eq!(u.state().color.get(channel), page, "{channel:?}");
        u.key(Key::Home);
        assert_eq!(u.state().color.get(channel), 0.0);
        u.key(Key::End);
        assert_eq!(u.state().color.get(channel), channel.max());
    }
}

/// Its ground: a hue slider has all hues in full, one for alpha goes from nothing to all.
#[test]
fn react_spectrum_the_ground_of_a_slider() {
    let ends = |channel, color: &str| user(S { slider: Some(channel), ..of(color) }).state().track_ends.clone();
    assert_eq!(ends(Channel::Hue, "hsb(200, 0%, 0%)"), ["#FF0000FF", "#FF0000FF"]);
    assert_eq!(ends(Channel::Alpha, "#0000ff80"), ["#0000FF00", "#0000FFFF"]);
    assert_eq!(ends(Channel::Red, "#80808080"), ["#008080FF", "#FF8080FF"]);
}

#[test]
fn a_slider_is_dragged() {
    let mut u = user(of("hsb(0, 100%, 100%)"));
    let track = u.state().track;
    u.drag(track.left_center(), track.center(), 4);
    assert_eq!((color(&u).as_str(), u.state().commits), ("hsb(180, 100%, 100%)", 1));
}

// --- Field --------------------------------------------------------------------------------------

/// React Aria "should commit the typed value on Enter", "should restore the previous value on Enter if the
/// typed value cannot be parsed".
#[test]
fn react_aria_the_field_takes_over_what_was_typed() {
    let mut u = user(of("#ff0000"));
    u.tab_to("Hex");
    u.type_text("#0000ff");
    assert_eq!((heard(&u, "Hex").as_str(), u.state().changes.len()), ("#0000ff", 0));
    u.key(Key::Enter);
    assert_eq!((heard(&u, "Hex").as_str(), u.state().changes.len(), u.focused().as_deref()), ("#0000FF", 1, Some("Hex")));
    for wrong in ["ab", "#", "abcd", "12345", ""] {
        u.chord(Modifiers::COMMAND, Key::A);
        u.key(Key::Delete);
        u.type_text(wrong);
        u.key(Key::Enter);
        assert_eq!((heard(&u, "Hex").as_str(), u.state().changes.len()), ("#0000FF", 1), "{wrong}");
    }
    // The same colour again is none.
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("00f");
    u.tab();
    assert_eq!((heard(&u, "Hex").as_str(), u.state().changes.len()), ("#0000FF", 1));
}

/// React Spectrum: only hex digits go in, no more than there can be.
#[test]
fn react_spectrum_the_field_takes_hex_digits_only() {
    let mut u = user(of("#ff0000"));
    u.tab_to("Hex");
    u.type_text("xyz 1g2é3#4567890");
    assert_eq!(heard(&u, "Hex"), "123456");
    u.chord(Modifiers::COMMAND, Key::A);
    u.one_frame([Event::Paste("  #0C0;".into())]);
    u.settle();
    assert_eq!(heard(&u, "Hex"), "#0C0");
    // Typed in the middle, the caret stays behind what went in.
    u.key(Key::Home);
    u.key(Key::ArrowRight);
    u.type_text("g");
    u.type_text("1");
    assert_eq!(heard(&u, "Hex"), "#10C0");
    u.key(Key::Backspace);
    u.key(Key::Enter);
    assert_eq!(color(&u), "rgb(0, 204, 0)");
}

/// The alpha stays, or is typed with the rest.
#[test]
fn the_field_with_and_without_alpha() {
    let mut u = user(of("rgba(255, 0, 0, 0.5)"));
    u.tab_to("Hex");
    u.type_text("00f");
    u.key(Key::Enter);
    assert_eq!(color(&u), "rgba(0, 0, 255, 0.5)");
    let mut u = user(S { alpha: true, ..of("#ff000080") });
    assert_eq!(heard(&u, "Hex"), "#FF000080");
    u.tab_to("Hex");
    u.type_text("0000ff33");
    u.key(Key::Enter);
    assert_eq!((color(&u).as_str(), swatch(&u).as_str()), ("rgba(0, 0, 255, 0.2)", "dark vibrant blue, 80% transparent"));
}

/// Another colour from elsewhere replaces what is typed.
#[test]
fn react_stately_a_new_color_replaces_what_is_typed() {
    let mut u = user(of("#ff0000"));
    u.tab_to("Hex");
    u.type_text("12");
    u.state_mut().color = Color::from_rgb([1, 2, 3]);
    u.settle();
    assert_eq!(heard(&u, "Hex"), "#010203");
    u.tab();
    assert_eq!((heard(&u, "Hex").as_str(), u.state().changes.len()), ("#010203", 0));
}

#[test]
fn react_aria_a_field_that_can_only_be_read() {
    let mut u = user(S { read_only: true, ..of("#ff0000") });
    assert!(u.find("Hex").accesskit_node().data().is_read_only());
    u.tab_to("Hex");
    u.type_text("00f");
    u.key(Key::Enter);
    assert_eq!((heard(&u, "Hex").as_str(), u.state().changes.len()), ("#FF0000", 0));
}

// --- Swatch -------------------------------------------------------------------------------------

/// React Aria ColorSwatch: an image with the name of its colour, or a given one, and what it is for.
#[test]
fn react_aria_a_swatch_has_the_name_of_its_color() {
    let h = Harness::builder().build_ui(|ui| {
        let show = |ui: &mut egui::Ui, s: ColorSwatch<'_>| drop(s.show(ui, Vec2::splat(20.0), |_, _, _| ()));
        let (red, clear) = (Color::from_rgb([255, 0, 0]), Color::from_rgba([255, 0, 0, 0]));
        show(ui, ColorSwatch::new(&red));
        show(ui, ColorSwatch::new(&red).label("Background"));
        show(ui, ColorSwatch::new(&red).name("Fire truck"));
        show(ui, ColorSwatch::new(&clear));
    });
    bisque_ui::install(&h.ctx);
    let u = User::new(h);
    for name in ["vibrant red", "vibrant red, Background", "Fire truck", "transparent"] {
        let node = u.find(name).accesskit_node();
        assert_eq!((node.role(), node.data().role_description()), (Role::Image, Some("color swatch")), "{name}");
    }
}

// --- Wheel --------------------------------------------------------------------------------------

struct W {
    color: Color,
    disabled: bool,
    commits: usize,
    changes: usize,
    state: Option<ColorWheelState>,
}

fn wheel(color: &str) -> User<'static, W> {
    let scene = |ui: &mut egui::Ui, w: &mut W| {
        Button::new("Before").show(ui, |ui, _| ui.label("Before"));
        let out = ColorWheel::new(&mut w.color).disabled(w.disabled).show(ui, 200.0, |ui, st| _ = ui.painter().add(st.gradient(60, 1.0)));
        w.commits += usize::from(out.committed);
        w.changes += usize::from(out.changed.is_some());
        w.state = Some(out.state);
        Button::new("After").show(ui, |ui, _| ui.label("After"));
    };
    let w = W { color: Color::parse(color).unwrap(), disabled: false, commits: 0, changes: 0, state: None };
    let h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).build_ui_state(scene, w);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

/// The place at `degrees` on the ring, `out` of its radius from the middle.
fn on_ring(u: &User<'_, W>, degrees: f32, out: f32) -> Pos2 {
    let s = u.state().state.unwrap();
    s.center + Vec2::angled(degrees.to_radians()) * s.outer * out
}

/// React Aria useColorWheel: "sets input props", "left/right works", "up/down works", "wraps around", "steps with page up/down".
#[test]
fn react_aria_the_keys_of_the_wheel_go_round() {
    let mut u = wheel("hsl(0, 100%, 50%)");
    let node = u.find("Hue").accesskit_node();
    let d = node.data();
    assert_eq!((node.role(), d.numeric_value(), d.min_numeric_value(), d.max_numeric_value()), (Role::Slider, Some(0.0), Some(0.0), Some(360.0)));
    assert_eq!((d.value(), d.numeric_value_jump()), (Some("0°, red"), Some(15.0)));
    u.tab_to("Hue");
    assert!(u.state().state.unwrap().focus_visible);
    let shift = |key| (Modifiers::SHIFT, key);
    let plain = |key| (Modifiers::NONE, key);
    for ((modifiers, key), hue) in [
        (plain(Key::ArrowLeft), 359.0),
        (plain(Key::ArrowRight), 0.0),
        (plain(Key::ArrowUp), 1.0),
        (plain(Key::ArrowDown), 0.0),
        (plain(Key::PageUp), 15.0),
        (plain(Key::PageDown), 0.0),
        (shift(Key::ArrowLeft), 345.0),
        (shift(Key::ArrowRight), 0.0),
        (plain(Key::End), 359.0),
        (plain(Key::PageUp), 14.0),
        (plain(Key::Home), 0.0),
    ] {
        u.chord(modifiers, key);
        assert_eq!(u.state().color.get(Channel::Hue), hue, "{modifiers:?} {key:?}");
    }
    assert_eq!((u.state().commits, u.state().changes, u.state().color.space()), (11, 11, ColorSpace::Hsl));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
}

/// "dragging the thumb works", "clicking and dragging on the track works"; not in the hole nor in the corners.
#[test]
fn react_aria_the_wheel_is_dragged() {
    let mut u = wheel("hsb(0, 50%, 50%)");
    for (degrees, out) in [(45.0, 0.2), (45.0, 1.3)] {
        let at = on_ring(&u, degrees, out);
        u.click_at(at);
    }
    assert_eq!((u.state().changes, u.focused()), (0, None));
    let at = on_ring(&u, 90.0, 0.9);
    u.press_at(at, PointerButton::Primary);
    assert_eq!((u.state().color.to_string().as_str(), u.state().commits, u.focused().as_deref()), ("hsb(90, 50%, 50%)", 0, Some("Hue")));
    let at = on_ring(&u, -60.0, 0.1);
    u.hover_at(at);
    assert_eq!(u.state().color.get(Channel::Hue), 300.0, "also from the hole");
    let middle = u.state().state.unwrap().center;
    u.hover_at(middle);
    assert_eq!(u.state().color.get(Channel::Hue), 300.0, "the middle is in no direction");
    u.release_at(middle, PointerButton::Primary);
    assert_eq!((u.state().commits, u.state().state.unwrap().dragging), (1, false));
    // The thumb is held where it was grabbed.
    let grab = u.state().state.unwrap().thumb.center() + Vec2::new(5.0, 5.0);
    u.press_at(grab, PointerButton::Primary);
    assert_eq!(u.state().color.get(Channel::Hue), 300.0);
    let to = u.state().state.unwrap().center - Vec2::new(80.0, 0.0) + Vec2::new(5.0, 5.0);
    u.hover_at(to);
    assert_eq!(u.state().color.get(Channel::Hue), 180.0);
}

/// "disabled", "doesn't work when disabled"; and by a screen reader when it isn't.
#[test]
fn react_aria_a_disabled_wheel_and_a_screen_reader() {
    let mut u = wheel("hsb(200, 0%, 50%)");
    assert_eq!(u.find("Hue").accesskit_node().data().value(), Some("200°, cyan blue"));
    u.at("Hue", Action::Decrement);
    u.at_with("Hue", Action::SetValue, Some(ActionData::NumericValue(20.0)));
    assert_eq!((u.state().color.get(Channel::Hue), u.state().commits), (20.0, 2));
    u.at_with("Hue", Action::SetValue, Some(ActionData::NumericValue(f64::NAN)));
    assert_eq!(u.state().color.get(Channel::Hue), 20.0);
    u.state_mut().disabled = true;
    u.settle();
    assert!(u.find("Hue").accesskit_node().is_disabled());
    let (from, to) = (on_ring(&u, 20.0, 0.88), on_ring(&u, 100.0, 0.88));
    u.drag(from, to, 3);
    u.at("Hue", Action::Increment);
    u.tab_to("Before");
    u.tab();
    assert_eq!((u.state().color.get(Channel::Hue), u.focused().as_deref()), (20.0, Some("After")));
}

// --- Battle -------------------------------------------------------------------------------------

#[test]
fn a_storm_of_input_keeps_its_promises() {
    let mut rng = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = move |n: usize| {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng % n as u64) as usize
    };
    let channels = [Channel::Hue, Channel::Saturation, Channel::Lightness, Channel::Red, Channel::Alpha];
    for (space, slider) in [("hsb(200, 50%, 50%)", 0), ("hsl(0, 0%, 100%)", 1), ("#000", 2), ("#123456", 3), ("#fff8", 4)] {
        let mut u = user(S { slider: Some(channels[slider]), alpha: slider == 4, ..of(space) });
        for step in 0..250 {
            let keys = [
                Key::Tab,
                Key::Enter,
                Key::Escape,
                Key::Backspace,
                Key::ArrowLeft,
                Key::ArrowRight,
                Key::ArrowUp,
                Key::ArrowDown,
                Key::Home,
                Key::End,
                Key::PageUp,
                Key::PageDown,
            ];
            let hue = u.state().color.get(Channel::Hue);
            let mut hue_can_change = true;
            match next(10) {
                0..=2 => {
                    let (from, to) = (place(&u, next(110) as f32, next(110) as f32), place(&u, next(130) as f32 - 15.0, next(130) as f32 - 15.0));
                    u.drag(from, to, 1 + next(3));
                    hue_can_change = !area(&u).rect.expand(1.0).contains(from) || u.state().color.space() == ColorSpace::Rgb;
                }
                3 => u.type_text(["00f", "#808080", "xyz", "0"][next(4)]),
                4 if next(3) == 0 => u.state_mut().rtl ^= true,
                5 if next(3) == 0 => u.state_mut().disabled ^= true,
                6 if next(4) == 0 => u.state_mut().color = Color::from_rgba([next(256) as u8, 0, next(256) as u8, 255]),
                7 if !u.state().disabled => u.at(["Brightness", "Hex"][next(2)], Action::Focus),
                _ => u.key(keys[next(keys.len())]),
            }
            u.settle();
            let s = u.state();
            let a = s.area.unwrap();
            assert!(a.rect.expand(0.1).contains(a.thumb.center()), "{space}, step {step}: the thumb is outside");
            assert!(hue_can_change || s.color.get(Channel::Hue) == hue, "{space}, step {step}: the hue jumped");
            assert!(a.color.looks_like(&s.color), "{space}, step {step}: another colour is shown");
            assert!(!a.focused || matches!(u.focused().as_deref(), Some("Saturation" | "Brightness")), "{space}, step {step}");
        }
    }
}

/// How much of the page the triangles of a gradient cover, and where.
fn covered(shape: &egui::Shape) -> (f32, egui::Rect) {
    let egui::Shape::Mesh(mesh) = shape else { panic!("no mesh") };
    let mut area = 0.0;
    for [a, b, c] in mesh.triangles() {
        let [a, b, c] = [a, b, c].map(|i| mesh.vertices[i as usize].pos);
        let (u, v) = (b - a, c - a);
        area += (u.x * v.y - u.y * v.x).abs() / 2.0;
    }
    (area, mesh.calc_bounds())
}

#[test]
fn a_gradient_can_have_round_corners() {
    let color = |_: egui::Pos2| Color::from_rgb([1, 2, 3]);
    // An area, a slider, one as round as it can be.
    for (size, rows) in [((220.0, 130.0), 16), ((220.0, 24.0), 1), ((24.0, 24.0), 3)] {
        let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), size.into());
        let sharp = covered(&bisque_ui::color_gradient(rect, 16, rows, color));
        assert!((sharp.0 - rect.area()).abs() < 0.5 && sharp.1 == rect, "{size:?}: {sharp:?}");
        for radius in [6.0, 100.0] {
            let shape = bisque_ui::color_gradient_rounded(rect, radius, 0.0, 16, rows, color);
            let r = radius.min(rect.height() / 2.0);
            let (area, bounds) = covered(&shape);
            let cut = rect.area() - area;
            let round = (4.0 - std::f32::consts::PI) * r * r;
            assert!((cut - round).abs() < round * 0.1, "{size:?}, {radius}: {cut} cut off, not {round}");
            assert!((bounds.min - rect.min).length() < 0.01 && (bounds.max - rect.max).length() < 0.01, "{bounds:?}");
            // A smooth edge fades over a pixel, half of it outside, where there is no colour.
            let shape = bisque_ui::color_gradient_rounded(rect, radius, 1.0, 16, rows, color);
            let (_, bounds) = covered(&shape);
            let more = [rect.min - bounds.min, bounds.max - rect.max];
            assert!(more.iter().all(|m| (m.x - 0.5).abs() < 0.05 && (m.y - 0.5).abs() < 0.05), "{size:?}, {radius}: {more:?}");
            let egui::Shape::Mesh(mesh) = &shape else { panic!("no mesh") };
            assert!(mesh.is_valid());
            let middle = rect.shrink(r);
            for v in &mesh.vertices {
                let outside = (v.pos - middle.clamp(v.pos)).length() > r;
                assert_eq!(v.color == egui::Color32::TRANSPARENT, outside, "{size:?}, {radius}: {:?}", v.pos);
            }
        }
    }
}
