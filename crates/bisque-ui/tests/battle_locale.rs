//! Battle tests for the locale through egui: translated strings reach the accessibility tree
//! (announcements, button names, the empty state), live regions carry the language and
//! direction, "start" placements mirror in RTL, arrow keys flip along rows, and the locale can
//! change at any frame. See `spec/test-matrix.md` (L rows).

use std::borrow::Cow;

use bisque_ui::combobox::{InputState, OptionState, TriggerState};
use bisque_ui::core::locale::{plural, Direction, Plural, Step, Strings};
use bisque_ui::core::position::Placement;
use bisque_ui::core::Axis;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{locale, set_locale, Button, Combobox, ComboboxLook, Item, Locale, Overlay};
use egui::accesskit::{Role, TextDirection};
use egui::{Key, Rect, Ui};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

/// German, with plurals from the CLDR rule.
struct German;
impl Strings for German {
    fn language(&self) -> Cow<'_, str> {
        "de".into()
    }
    fn no_results(&self) -> Cow<'_, str> {
        "Keine Ergebnisse.".into()
    }
    fn options_available(&self, count: usize) -> Cow<'_, str> {
        match plural("de", count as u64) {
            Plural::One => "1 Option verfügbar.".into(),
            _ => format!("{count} Optionen verfügbar.").into(),
        }
    }
    fn show_suggestions(&self) -> Cow<'_, str> {
        "Vorschläge anzeigen".into()
    }
}

/// Arabic: the six plural forms.
struct Arabic;
impl Strings for Arabic {
    fn language(&self) -> Cow<'_, str> {
        "ar".into()
    }
    fn options_available(&self, count: usize) -> Cow<'_, str> {
        let form = match plural("ar", count as u64) {
            Plural::Zero => "zero",
            Plural::One => "one",
            Plural::Two => "two",
            Plural::Few => "few",
            Plural::Many => "many",
            Plural::Other => "other",
        };
        format!("ar:{form}:{count}").into()
    }
}

/// Wireframe, plus a record of the empty-state text it was asked to paint.
#[derive(Default)]
struct Recording {
    empty: Option<String>,
}
impl ComboboxLook<usize> for Recording {
    fn input(&mut self, ui: &Ui, rect: Rect, state: &InputState) {
        ComboboxLook::<usize>::input(&mut Wireframe, ui, rect, state)
    }
    fn trigger(&mut self, ui: &Ui, rect: Rect, state: &TriggerState) {
        ComboboxLook::<usize>::trigger(&mut Wireframe, ui, rect, state)
    }
    fn popup(&mut self, ui: &Ui, rect: Rect) {
        ComboboxLook::<usize>::popup(&mut Wireframe, ui, rect)
    }
    fn option(&mut self, ui: &Ui, rect: Rect, item: &Item<usize>, state: &OptionState) {
        Wireframe.option(ui, rect, item, state)
    }
    fn empty(&mut self, ui: &Ui, rect: Rect, text: &str) {
        self.empty = Some(text.to_owned());
        ComboboxLook::<usize>::empty(&mut Wireframe, ui, rect, text)
    }
}

#[derive(Default)]
struct S {
    /// Set before the frame (None: leave as is).
    set: Option<Locale>,
    items: Vec<Item<usize>>,
    selected: Option<usize>,
    empty: Option<String>,
    popover: bool,
    trigger: Option<Rect>,
    popover_rect: Option<Rect>,
    /// Roving focus in a toolbar driven by `Locale::arrow_step`.
    tool: usize,
    steps: Vec<Option<Step>>,
}

fn scene(ui: &mut Ui, s: &mut S) {
    if let Some(l) = s.set.take() {
        set_locale(ui.ctx(), l);
    }
    let ctx = ui.ctx().clone();
    let mut look = Recording::default();
    let items = std::mem::take(&mut s.items);
    Combobox::new("Fruit", &items, &mut s.selected).show(ui, &mut look);
    s.items = items;
    s.empty = look.empty.or(s.empty.take());
    ui.add_space(160.0);

    // A narrow trigger in the middle and a wider popover anchored to its start.
    ui.horizontal(|ui| {
        ui.add_space(200.0);
        let t = Button::new("Go").show(ui, |ui, _| ui.label("Go")).response;
        s.trigger = Some(t.rect);
        if t.clicked() {
            s.popover = true;
        }
        let mut open = s.popover;
        let out = Overlay::popover("pop", &mut open).label("Wide").anchor(t.rect, Placement::BOTTOM_START, 4.0).show(&ctx, |ui, _| {
            ui.set_min_width(160.0);
            Button::new("Inside").show(ui, |ui, _| ui.label("Inside"));
        });
        s.popover = open;
        s.popover_rect = out.rect;
    });

    // A toolbar: arrows along the row, flipped in RTL.
    let step = ui.input(|i| [Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown].into_iter().find(|k| i.key_pressed(*k)));
    if let Some(k) = step {
        let st = locale(ui.ctx()).arrow_step(k, Axis::X);
        s.steps.push(st);
        match st {
            Some(Step::Forward) => s.tool = (s.tool + 1).min(2),
            Some(Step::Backward) => s.tool = s.tool.saturating_sub(1),
            None => {}
        }
    }
}

fn harness(l: Option<Locale>) -> Harness<'static, S> {
    let items = ["Apple", "Banana", "Blueberry", "Cherry"].iter().enumerate().map(|(i, t)| Item::new(i, *t)).collect();
    let mut h = Harness::builder().with_size(egui::vec2(600.0, 500.0)).build_ui_state(scene, S { set: l, items, ..S::default() });
    bisque_ui::install(&h.ctx);
    run(&mut h);
    h
}

fn run(h: &mut Harness<'_, S>) {
    h.run();
    bisque_test::assert_accessible(&h.root().accesskit_node());
}

fn type_in(h: &mut Harness<'_, S>, text: &str) {
    h.get_by_role(Role::EditableComboBox).focus();
    run(h);
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    run(h);
    h.event(egui::Event::Text(text.into()));
    run(h);
}

/// The polite region's text, without the no-break space that marks every second announcement
/// (so a repeat is spoken again).
fn status(h: &Harness<'_, S>) -> String {
    let s = h.get_by_role(Role::Status).accesskit_node().label().unwrap_or_default();
    s.trim_end_matches('\u{a0}').to_owned()
}

#[test]
fn the_default_is_english_left_to_right() {
    let mut h = harness(None);
    assert!(!locale(&h.ctx).is_rtl());
    type_in(&mut h, "b");
    assert_eq!(status(&h), "2 options available.");
    assert_eq!(h.get_by_role(Role::Status).accesskit_node().data().text_direction(), Some(TextDirection::LeftToRight));
}

#[test]
fn react_aria_translated_announcements_names_and_empty_state() {
    let mut h = harness(Some(Locale::new("de-DE").strings(German)));
    assert!(h.query_by_role_and_label(Role::Button, "Vorschläge anzeigen").is_some(), "the trigger's name");
    type_in(&mut h, "b");
    assert_eq!(status(&h), "2 Optionen verfügbar.");
    type_in(&mut h, "che");
    assert_eq!(status(&h), "1 Option verfügbar.");
    type_in(&mut h, "zz");
    assert_eq!(status(&h), "Keine Ergebnisse.");
    assert_eq!(h.state().empty.as_deref(), Some("Keine Ergebnisse."), "what the empty state paints");
}

#[test]
fn live_regions_carry_the_strings_language_and_direction() {
    let h = harness(Some(Locale::new("ar-EG").strings(Arabic)));
    for role in [Role::Status, Role::Alert] {
        let node = h.get_by_role(role).accesskit_node();
        assert_eq!(node.data().language(), Some("ar"), "{role:?}");
        assert_eq!(node.data().text_direction(), Some(TextDirection::RightToLeft), "{role:?}");
    }
}

#[test]
fn cldr_arabic_plural_forms_reach_the_announcement() {
    let mut h = harness(Some(Locale::new("ar").strings(Arabic)));
    type_in(&mut h, "b");
    assert_eq!(status(&h), "ar:two:2");
    // Whatever the filter keeps for "a", the form must be the CLDR one for that count.
    type_in(&mut h, "a");
    let s = status(&h);
    assert!(s.starts_with("ar:"), "{s}");
    let n: usize = s.rsplit(':').next().unwrap().parse().unwrap();
    let want = match plural("ar", n as u64) {
        Plural::Two => "two",
        Plural::One => "one",
        Plural::Few => "few",
        _ => "?",
    };
    assert!(s.contains(want), "{s}");
}

fn open_popover(h: &mut Harness<'_, S>) -> (Rect, Rect) {
    h.state_mut().popover = true;
    h.run_steps(3);
    run(h);
    (h.state().trigger.unwrap(), h.state().popover_rect.expect("shown"))
}

#[test]
fn floating_ui_start_aligns_to_the_left_edge_in_ltr() {
    let mut h = harness(None);
    let (t, p) = open_popover(&mut h);
    assert!(p.width() > t.width() + 50.0, "the popover is wider than its trigger");
    assert!((p.left() - t.left()).abs() < 0.5, "{p:?} vs {t:?}");
}

#[test]
fn floating_ui_start_aligns_to_the_right_edge_in_rtl() {
    let mut h = harness(Some(Locale::new("he-IL")));
    let (t, p) = open_popover(&mut h);
    assert!((p.right() - t.right()).abs() < 0.5, "{p:?} vs {t:?}");
}

#[test]
fn apg_arrows_flip_along_a_row_in_rtl_but_not_up_and_down() {
    for (tag, right_goes) in [("en", Step::Forward), ("fa-IR", Step::Backward)] {
        let mut h = harness(Some(Locale::new(tag)));
        h.state_mut().tool = 1;
        for k in [Key::ArrowRight, Key::ArrowUp, Key::ArrowLeft] {
            h.key_press(k);
            run(&mut h);
        }
        assert_eq!(h.state().steps, [Some(right_goes), None, Some(if right_goes == Step::Forward { Step::Backward } else { Step::Forward })], "{tag}");
        assert_eq!(h.state().tool, 1, "{tag}: right then left comes back");
    }
}

#[test]
fn an_explicit_direction_overrides_the_tag() {
    let h = harness(Some(Locale::new("en").direction(Direction::Rtl)));
    assert!(locale(&h.ctx).is_rtl());
    assert_eq!(h.get_by_role(Role::Status).accesskit_node().data().text_direction(), Some(TextDirection::RightToLeft));
}

#[test]
fn switching_the_locale_takes_effect_on_the_next_announcement() {
    let mut h = harness(None);
    type_in(&mut h, "b");
    assert_eq!(status(&h), "2 options available.");
    h.state_mut().set = Some(Locale::new("de").strings(German));
    run(&mut h);
    assert!(h.query_by_role_and_label(Role::Button, "Vorschläge anzeigen").is_some());
    assert_eq!(h.get_by_role(Role::Status).accesskit_node().data().language(), Some("de"));
    type_in(&mut h, "bl");
    assert_eq!(status(&h), "1 Option verfügbar.");
}

#[test]
fn switching_locales_every_frame_while_typing_never_mixes_or_breaks() {
    let mut h = harness(None);
    h.get_by_role(Role::EditableComboBox).focus();
    run(&mut h);
    let texts = ["b", "bl", "x", "", "c", "a", "zz", "ch"];
    for i in 0..120 {
        let l = match i % 3 {
            0 => Locale::new("en"),
            1 => Locale::new("de").strings(German),
            _ => Locale::new("ar").strings(Arabic),
        };
        let lang = l.text().language().into_owned();
        h.state_mut().set = Some(l);
        h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
        h.event(egui::Event::Text(texts[i % texts.len()].into()));
        run(&mut h);
        let node = h.get_by_role(Role::Status).accesskit_node();
        assert_eq!(node.data().language(), Some(lang.as_str()), "frame {i}");
        let s = node.label().unwrap_or_default();
        let s = s.trim_end_matches('\u{a0}');
        let ok = s.is_empty()
            || s.ends_with("available.")
            || s == "No results."
            || s.ends_with("verfügbar.")
            || s == "Keine Ergebnisse."
            || s.starts_with("ar:");
        assert!(ok, "frame {i}: {s:?}");
    }
}

#[test]
fn results_arriving_while_open_are_announced_in_the_locale() {
    // Async search: the app's item list changes while the list is open, with no input.
    let mut h = harness(Some(Locale::new("de").strings(German)));
    type_in(&mut h, "b");
    assert_eq!(status(&h), "2 Optionen verfügbar.");
    h.state_mut().items.push(Item::new(4, "Bilberry"));
    run(&mut h);
    assert_eq!(status(&h), "3 Optionen verfügbar.");
}

#[test]
fn react_spectrum_home_end_and_page_keys_never_flip_in_rtl() {
    // Slider tables "(home/end, rtl)" and "(page up/down, rtl)": only Left/Right flip.
    for tag in ["en", "ar"] {
        let l = Locale::new(tag);
        for k in [Key::Home, Key::End, Key::PageUp, Key::PageDown] {
            for axis in [Axis::X, Axis::Y] {
                assert_eq!(l.arrow_step(k, axis), None, "{tag} {k:?}: not an arrow, logical already");
            }
        }
        assert_eq!(l.arrow_step(Key::ArrowDown, Axis::Y), Some(Step::Forward), "{tag}");
    }
}
