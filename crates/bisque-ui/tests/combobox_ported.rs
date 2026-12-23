//! Combobox cases of the reference libraries that our own tests did not name, found with the
//! ledger (`spec/ported/combobox.tsv`): scrolling, slow frames, and lists that change while open.

use bisque_test::User;
use bisque_ui::combobox::{InputState, OptionState, TriggerState};
use bisque_ui::{Button, Collection, Combobox, ComboboxLook, Item, Selection};
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, Pos2, Rect, Ui};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

/// What was painted in the last frame.
#[derive(Default)]
struct Look {
    field: Option<Rect>,
    trigger: Option<Rect>,
    popup: Option<Rect>,
    highlighted: Option<String>,
    first: Option<String>,
    options: Vec<(String, Rect)>,
    empty: bool,
    headings: Vec<Rect>,
}

impl ComboboxLook<usize> for Look {
    fn input(&mut self, _: &Ui, rect: Rect, _: &InputState) {
        self.field = Some(rect);
    }
    fn trigger(&mut self, _: &Ui, rect: Rect, _: &TriggerState) {
        self.trigger = Some(rect);
    }
    fn popup(&mut self, _: &Ui, rect: Rect) {
        self.popup = Some(rect);
    }
    fn option(&mut self, ui: &Ui, rect: Rect, item: &Item<usize>, state: &OptionState) {
        if state.highlighted {
            self.highlighted = Some(item.label.clone());
        }
        self.options.push((item.label.clone(), rect));
        if self.first.is_none() && ui.clip_rect().contains(rect.center()) {
            self.first = Some(item.label.clone());
        }
    }
    fn heading(&mut self, _: &Ui, rect: Rect, _: &str) {
        self.headings.push(rect);
    }
    fn empty(&mut self, _: &Ui, _: Rect, _: &str) {
        self.empty = true;
    }
}

struct S {
    items: Collection<usize>,
    one: Option<usize>,
    look: Look,
    /// In a scroll area with much below it.
    page: bool,
    auto: bool,
    /// Several can be chosen, shown as chips.
    several: bool,
    many: Selection<usize>,
    changes: usize,
    /// Where the page is scrolled to.
    page_at: f32,
}

fn items(n: usize) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, format!("Item {i}"))).collect())
}

fn user(items: Collection<usize>, set: impl FnOnce(&mut S)) -> User<'static, S> {
    let mut s = S { items, one: None, look: Look::default(), page: false, auto: false, several: false, many: Selection::new(), changes: 0, page_at: 0.0 };
    set(&mut s);
    let h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).build_ui_state(
        |ui, s: &mut S| {
            s.look = Look::default();
            let mut draw = |ui: &mut Ui| {
                let combo = if s.several {
                    Combobox::multiple("Combo", &s.items, &mut s.many).chips(|ui, item, tag| {
                        ui.label(&item.label);
                        tag.remove(ui, |ui, _| drop(ui.label("x")));
                    })
                } else {
                    Combobox::new("Combo", &s.items, &mut s.one)
                };
                let out = combo.auto_highlight(s.auto).show(ui, &mut s.look);
                s.changes += usize::from(out.changed.is_some() || out.toggled.is_some());
                Button::new("After").show(ui, |ui, _| ui.label("After"));
            };
            if s.page {
                let out = egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    draw(ui);
                    ui.add_space(2000.0);
                });
                s.page_at = out.state.clamped_offset().y;
            } else {
                draw(ui);
            }
        },
        s,
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn is_open(u: &User<'_, S>) -> bool {
    u.query_all_by_role(Role::ListBox).next().is_some()
}

fn press(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

#[test]
fn react_aria_a_press_on_a_heading_keeps_it_open_and_chooses_nothing() {
    let of = |r: std::ops::Range<usize>| r.map(|i| Item::new(i, format!("Item {i}"))).collect::<Vec<_>>();
    let mut u = user(Collection::with_sections([("A".to_owned(), of(0..2)), ("B".to_owned(), of(2..4))]), |_| {});
    u.tab();
    u.key(Key::ArrowDown);
    let at = u.state().look.headings[1].center();
    u.click_at(at);
    assert!(is_open(&u));
    assert_eq!(u.state().one, None);
    assert_eq!(u.focused().as_deref(), Some("Combo"));
}

#[test]
fn react_aria_a_press_on_the_input_keeps_it_open() {
    let mut u = user(items(5), |_| {});
    u.tab();
    u.key(Key::ArrowDown);
    let at = u.state().look.field.unwrap().left_center() + egui::vec2(20.0, 0.0);
    u.click_at(at);
    assert!(is_open(&u));
}

#[test]
fn react_aria_the_button_closes_and_opens_again() {
    let mut u = user(items(5), |_| {});
    let at = u.state().look.trigger.unwrap().center();
    for open in [true, false, true, false] {
        u.click_at(at);
        assert_eq!(is_open(&u), open);
        assert_eq!(u.focused().as_deref(), Some("Combo"));
    }
}

#[test]
fn zag_typing_scrolls_the_list_back_to_the_top() {
    let mut u = user(items(100), |_| {});
    u.tab();
    u.key(Key::ArrowUp);
    assert_eq!(u.state().look.highlighted.as_deref(), Some("Item 99"));
    u.type_text("i");
    assert_eq!(u.state().look.first.as_deref(), Some("Item 0"));
}

/// Rows that move under a pointer that rests don't take the highlight from the keyboard.
#[test]
fn zag_a_resting_pointer_does_not_take_the_highlight() {
    let mut u = user(items(100), |_| {});
    u.tab();
    u.key(Key::ArrowDown);
    let over = u.state().look.popup.unwrap().center();
    u.hover_at(over);
    u.key(Key::ArrowUp);
    for _ in 0..30 {
        u.key(Key::ArrowDown);
    }
    let was = u.state().look.highlighted.clone();
    u.harness().run_steps(10);
    assert_eq!(u.state().look.highlighted, was);
    // A pointer that moves takes it.
    u.hover_at(over + egui::vec2(3.0, 0.0));
    assert_ne!(u.state().look.highlighted, was);
}

#[test]
fn zag_keys_in_the_frame_it_opens_count() {
    for (keys, open, one) in [
        (vec![Key::ArrowDown, Key::Escape], false, None),
        (vec![Key::ArrowDown, Key::Enter], false, Some(0)),
        (vec![Key::ArrowDown, Key::ArrowDown, Key::Enter], false, Some(1)),
        (vec![Key::ArrowDown, Key::ArrowDown, Key::ArrowDown], true, None),
    ] {
        let mut u = user(items(5), |_| {});
        u.tab();
        let events: Vec<Event> = keys.iter().map(|k| press(*k)).collect();
        u.harness().input_mut().events.extend(events);
        u.settle();
        assert_eq!((is_open(&u), u.state().one), (open, one), "{keys:?}");
        if open {
            assert_eq!(u.state().look.highlighted.as_deref(), Some("Item 2"));
        }
    }
}

#[test]
fn react_aria_results_that_arrive_later_open_the_list() {
    let mut u = user(items(0), |_| {});
    u.tab();
    u.type_text("i");
    u.state_mut().items = items(3);
    u.settle();
    assert!(is_open(&u));
    // Empty in between: it comes back.
    u.state_mut().items = items(0);
    u.settle();
    u.state_mut().items = items(2);
    u.settle();
    assert!(is_open(&u));
}

#[test]
fn react_aria_results_after_escape_or_leaving_do_not_open_it() {
    for leave in [Key::Escape, Key::Tab] {
        let mut u = user(items(0), |_| {});
        u.tab();
        u.type_text("i");
        u.key(leave);
        u.state_mut().items = items(3);
        u.settle();
        assert!(!is_open(&u), "{leave:?}");
    }
}

#[test]
fn zag_the_highlight_goes_to_the_first_when_its_option_is_removed() {
    let mut u = user(items(5), |s| s.auto = true);
    u.tab();
    u.type_text("item");
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    assert_eq!(u.state().look.highlighted.as_deref(), Some("Item 2"));
    u.state_mut().items = Collection::new([0, 1, 3].map(|i| Item::new(i, format!("Item {i}"))).to_vec());
    u.settle();
    assert_eq!(u.state().look.highlighted.as_deref(), Some("Item 0"));
}

/// The page scrolls under an open list: it never hangs in the air without its field.
#[test]
fn react_aria_it_does_not_stay_without_its_field() {
    let mut u = user(items(5), |s| s.page = true);
    u.tab();
    u.key(Key::ArrowDown);
    assert!(is_open(&u));
    u.wheel_at(Pos2::new(200.0, 380.0), egui::vec2(0.0, -900.0));
    let field = u.state().look.field.unwrap();
    assert!(field.bottom() < 0.0, "scrolled away: {field:?}");
    assert!(!is_open(&u), "{:?}", u.state().look.popup);
}

#[test]
fn typing_brings_a_field_back_into_view() {
    let mut u = user(items(5), |s| s.page = true);
    u.tab();
    u.wheel_at(Pos2::new(200.0, 380.0), egui::vec2(0.0, -900.0));
    assert!(u.state().look.field.unwrap().bottom() < 0.0);
    u.type_text("i");
    let field = u.state().look.field.unwrap();
    assert!(field.top() >= 0.0 && field.bottom() <= 400.0, "{field:?}");
    assert!(is_open(&u));
}

fn named(names: &[&str]) -> Collection<usize> {
    Collection::new(names.iter().enumerate().map(|(i, n)| Item::new(i, *n)).collect())
}

fn text(u: &User<'_, S>) -> String {
    u.get_by_role_and_label(Role::EditableComboBox, "Combo").value().unwrap_or_default()
}

fn highlighted<'a>(u: &'a User<'_, S>) -> Option<&'a str> {
    u.state().look.highlighted.as_deref()
}

fn on_input(items: Collection<usize>, set: impl FnOnce(&mut S)) -> User<'static, S> {
    let mut u = user(items, set);
    u.tab_to("Combo");
    u
}

/// The option is painted inside the popup.
fn in_view(u: &User<'_, S>, name: &str) -> bool {
    let look = &u.state().look;
    let row = look.options.iter().find(|o| o.0 == name);
    row.is_some_and(|o| look.popup.unwrap().expand(1.0).contains_rect(o.1))
}

#[test]
fn base_ui_the_text_for_no_match_shows_only_without_one() {
    let mut u = on_input(items(3), |_| {});
    u.type_text("it");
    assert!(is_open(&u) && !u.state().look.empty);
    u.type_text("x");
    assert!(u.state().look.empty);
    u.key(Key::Backspace);
    assert!(!u.state().look.empty);
    // The options go while it is open.
    u.state_mut().items = items(0);
    u.settle();
    assert!(u.state().look.empty);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert!(!is_open(&u) && u.state().one.is_none());
}

#[test]
fn base_ui_paste_opens_it_and_filters() {
    let mut u = on_input(items(20), |_| {});
    u.one_frame([Event::Paste("item 13".into())]);
    assert!(is_open(&u));
    assert_eq!(u.state().look.options.len(), 1);
}

#[test]
fn base_ui_the_highlight_stays_on_what_was_toggled_and_goes_on_from_there() {
    let mut u = on_input(items(20), |s| s.several = true);
    for _ in 0..4 {
        u.key(Key::ArrowDown);
    }
    for chosen in [true, false] {
        u.key(Key::Enter);
        assert_eq!(u.state().many.is_selected(&u.state().items, &bisque_ui::core::SelectionConfig::MULTIPLE, &3), chosen);
        assert_eq!(highlighted(&u), Some("Item 3"));
    }
    u.key(Key::ArrowDown);
    assert_eq!(highlighted(&u), Some("Item 4"));
}

#[test]
fn base_ui_keys_and_clicks_choose_the_right_option_of_a_filtered_long_list() {
    let mut u = on_input(items(1000), |_| {});
    u.type_text("77");
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    assert_eq!(highlighted(&u), Some("Item 177"));
    u.key(Key::Enter);
    assert_eq!(u.state().one, Some(177));
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("88");
    let at = u.state().look.options[2].clone();
    assert_eq!(at.0, "Item 288");
    u.click_at(at.1.center());
    assert_eq!(u.state().one, Some(288));
    assert_eq!(u.state().changes, 2, "each reported once");
}

#[test]
fn ariakit_enter_without_a_highlight_closes_and_chooses_nothing() {
    let mut u = on_input(items(5), |_| {});
    u.type_text("item");
    u.key(Key::Enter);
    assert!(!is_open(&u));
    assert_eq!((u.state().one, text(&u).as_str()), (None, ""));
}

#[test]
fn base_ui_space_is_typed_with_and_without_a_highlight() {
    let mut u = on_input(items(5), |_| {});
    u.type_text("item");
    u.key(Key::ArrowDown);
    u.one_frame([press(Key::Space), Event::Text(" ".into())]);
    assert_eq!((text(&u).as_str(), u.state().one), ("item ", None));
    assert!(is_open(&u));
}

#[test]
fn base_ui_an_automatic_highlight_waits_for_typing_and_is_in_view() {
    let mut u = user(items(100), |s| s.auto = true);
    let at = u.state().look.trigger.unwrap().center();
    u.click_at(at);
    assert_eq!(highlighted(&u), None);
    u.key(Key::ArrowUp);
    u.type_text("i");
    assert_eq!(highlighted(&u), Some("Item 0"));
    assert!(in_view(&u, "Item 0"));
}

#[test]
fn base_ui_an_automatic_highlight_after_an_ime_commit() {
    let mut u = on_input(items(5), |s| s.auto = true);
    u.one_frame([Event::Ime(egui::ImeEvent::Preedit { text: "it".into(), active_range_chars: None })]);
    u.one_frame([Event::Ime(egui::ImeEvent::Commit("item 3".into()))]);
    assert_eq!(highlighted(&u), Some("Item 3"));
}

#[test]
fn base_ui_results_that_arrive_leave_a_moved_highlight_and_the_place() {
    let mut u = on_input(items(50), |s| s.auto = true);
    u.type_text("item");
    for _ in 0..30 {
        u.key(Key::ArrowDown);
    }
    let first = u.state().look.first.clone();
    u.state_mut().items = items(80);
    u.settle();
    assert_eq!(highlighted(&u), Some("Item 30"));
    assert_eq!(u.state().look.first, first);
}

#[test]
fn base_ui_the_highlight_follows_its_option_when_the_matches_are_reordered() {
    let mut u = on_input(items(100), |_| {});
    u.key(Key::ArrowDown);
    u.key(Key::ArrowDown);
    u.state_mut().items = Collection::new((0..100).rev().map(|i| Item::new(i, format!("Item {i}"))).collect());
    u.settle();
    u.key(Key::ArrowUp);
    assert_eq!(highlighted(&u), Some("Item 2"));
    assert!(in_view(&u, "Item 2"));
    u.key(Key::Enter);
    assert_eq!(u.state().one, Some(2));
}

#[test]
fn ariakit_hovering_highlights_without_scrolling_and_the_highlight_stays_when_the_pointer_leaves() {
    let mut u = on_input(items(50), |_| {});
    u.key(Key::ArrowDown);
    u.wheel_at(u.state().look.popup.unwrap().center(), egui::vec2(0.0, -37.0));
    let popup = u.state().look.popup.unwrap();
    let before = u.state().look.options.clone();
    // The row that is cut off at the top.
    u.hover_at(popup.center_top() + egui::vec2(0.0, 6.0));
    let was = highlighted(&u).map(str::to_owned);
    assert_eq!(u.state().look.options[..3], before[..3]);
    u.hover_at(Pos2::new(390.0, 390.0));
    assert_eq!(highlighted(&u).map(str::to_owned), was);
    // Then keys: in view.
    u.key(Key::ArrowUp);
    let now = highlighted(&u).unwrap().to_owned();
    assert!(in_view(&u, &now), "{now}");
}

#[test]
fn base_ui_a_multiple_search_is_emptied_on_closing() {
    for by in [Key::Escape, Key::Tab] {
        let mut u = on_input(items(5), |s| s.several = true);
        u.type_text("item 2");
        u.key(by);
        assert!(!is_open(&u));
        assert_eq!(text(&u), "", "{by:?}");
    }
}

#[test]
fn ariakit_deleting_text_opens_it_again() {
    let mut u = on_input(items(5), |s| s.one = Some(2));
    u.key(Key::End);
    assert!(!is_open(&u));
    u.key(Key::Backspace);
    assert!(is_open(&u));
    assert_eq!(u.state().look.options.len(), 5);
}

#[test]
fn react_aria_arrows_go_over_the_sections_of_a_filtered_list() {
    let of = |r: std::ops::Range<usize>| r.map(|i| Item::new(i, format!("Item {i}"))).collect::<Vec<_>>();
    let all = Collection::with_sections([("A".to_owned(), of(0..12)), ("B".to_owned(), of(12..24))]);
    let mut u = on_input(all, |_| {});
    u.type_text("2");
    let mut seen = Vec::new();
    for _ in 0..5 {
        u.key(Key::ArrowDown);
        seen.push(highlighted(&u).unwrap().to_owned());
    }
    assert_eq!(seen, ["Item 2", "Item 12", "Item 20", "Item 21", "Item 22"]);
    for _ in 0..4 {
        u.key(Key::ArrowUp);
    }
    assert_eq!(highlighted(&u), Some("Item 2"));
}

#[test]
fn ariakit_typing_without_accents_finds_accented_options() {
    let mut u = on_input(named(&["Café", "Cafe\u{301} au lait", "Åland", "Tea"]), |_| {});
    u.type_text("cafe");
    assert_eq!(u.state().look.options.len(), 2);
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("CAFÉ");
    assert_eq!(u.state().look.options.len(), 2);
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("aland");
    assert_eq!(u.state().look.options.len(), 1);
}

#[test]
fn base_ui_the_caret_stays_while_typing_in_the_middle() {
    let mut u = on_input(items(5), |_| {});
    u.type_text("im");
    u.key(Key::ArrowLeft);
    u.type_slowly("te");
    assert_eq!(text(&u), "item");
}

#[test]
fn react_stately_a_choice_by_the_app_while_open_shows_and_keeps_it_open() {
    let mut u = on_input(items(5), |_| {});
    u.key(Key::ArrowDown);
    u.state_mut().one = Some(3);
    u.settle();
    assert!(is_open(&u));
    assert_eq!(text(&u), "Item 3");
    assert_eq!(u.state().changes, 0, "the app's own change");
}

#[test]
fn ariakit_focus_moved_by_the_app_closes_it_and_focus_alone_does_not_open_it() {
    let mut u = on_input(items(5), |_| {});
    u.key(Key::ArrowDown);
    u.at("After", egui::accesskit::Action::Focus);
    assert!(!is_open(&u));
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.at("Combo", egui::accesskit::Action::Focus);
    assert_eq!(u.focused().as_deref(), Some("Combo"));
    assert!(!is_open(&u));
}

#[test]
fn base_ui_arrows_during_a_composition_are_the_input_methods() {
    let mut u = on_input(items(5), |_| {});
    u.type_text("i");
    u.one_frame([Event::Ime(egui::ImeEvent::Preedit { text: "t".into(), active_range_chars: None })]);
    u.key(Key::ArrowDown);
    assert_eq!(highlighted(&u), None);
}

#[test]
fn base_ui_arrows_with_modifiers_leave_it_open() {
    for modifiers in [Modifiers::SHIFT, Modifiers::CTRL] {
        for key in [Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp] {
            let mut u = on_input(items(5), |_| {});
            u.type_text("it");
            u.chord(modifiers, key);
            assert!(is_open(&u), "{modifiers:?} {key:?}");
        }
    }
}

#[test]
fn base_ui_removing_a_chip_keeps_the_list_and_the_highlight() {
    let mut u = on_input(items(6), |s| {
        s.several = true;
        s.many = Selection::from_keys([0, 1]);
    });
    u.key(Key::ArrowDown);
    for _ in 0..3 {
        u.key(Key::ArrowDown);
    }
    let was = highlighted(&u).map(str::to_owned);
    // A chip's button, above the field (the list covers what is below).
    let top = u.state().look.field.unwrap().top();
    let x = u.query_all_by_role(Role::Button).map(|n| n.rect()).find(|r| r.bottom() <= top).unwrap();
    u.click_at(x.center());
    assert_eq!(u.state().changes, 1);
    assert!(is_open(&u));
    assert_eq!(highlighted(&u).map(str::to_owned), was);
}

#[test]
fn base_ui_going_to_a_chip_closes_the_list() {
    let mut u = on_input(items(6), |s| {
        s.several = true;
        s.many = Selection::from_keys([0, 1]);
    });
    u.key(Key::ArrowDown);
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Combo, chosen"));
    assert!(!is_open(&u));
}

#[test]
fn ariakit_opening_does_not_scroll_the_page() {
    let mut u = on_input(items(50), |s| {
        s.page = true;
        s.one = Some(40);
    });
    u.wheel_at(Pos2::new(390.0, 390.0), egui::vec2(0.0, -4.0));
    let was = u.state().page_at;
    assert!(was > 0.0);
    u.key(Key::ArrowDown);
    assert_eq!(u.state().page_at, was, "arrow");
    u.key(Key::Escape);
    u.type_text("i");
    assert_eq!(u.state().page_at, was, "typing");
}

#[test]
fn base_ui_the_list_is_as_wide_as_the_field() {
    let mut u = on_input(items(5), |_| {});
    u.key(Key::ArrowDown);
    let look = &u.state().look;
    assert_eq!(look.popup.unwrap().x_range(), look.field.unwrap().x_range());
}

#[test]
fn base_ui_a_press_beside_the_text_focuses_the_input() {
    let mut u = user(items(5), |_| {});
    let field = u.state().look.field.unwrap();
    for at in [field.left_center() + egui::vec2(1.5, 0.0), field.left_top() + egui::vec2(40.0, 1.5)] {
        u.click("After");
        u.click_at(at);
        assert_eq!(u.focused().as_deref(), Some("Combo"), "{at:?}");
    }
}

#[test]
fn react_aria_the_list_says_that_several_can_be_chosen() {
    use egui_kittest::kittest::NodeT;
    for several in [false, true] {
        let mut u = on_input(items(5), |s| s.several = several);
        u.key(Key::ArrowDown);
        assert_eq!(u.get_by_role(Role::ListBox).accesskit_node().is_multiselectable(), several);
    }
}
