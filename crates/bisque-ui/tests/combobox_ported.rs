//! Combobox cases of the reference libraries that our own tests did not name, found with the
//! ledger (`spec/ported/combobox.tsv`): scrolling, slow frames, and lists that change while open.

use bisque_test::User;
use bisque_ui::combobox::{InputState, OptionState, TriggerState};
use bisque_ui::{Collection, Combobox, ComboboxLook, Item};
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
        if self.first.is_none() && ui.clip_rect().contains(rect.center()) {
            self.first = Some(item.label.clone());
        }
    }
    fn heading(&mut self, _: &Ui, rect: Rect, _: &str) {
        self.headings.push(rect);
    }
    fn empty(&mut self, _: &Ui, _: Rect, _: &str) {}
}

struct S {
    items: Collection<usize>,
    one: Option<usize>,
    look: Look,
    /// In a scroll area with much below it.
    page: bool,
    auto: bool,
}

fn items(n: usize) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, format!("Item {i}"))).collect())
}

fn user(items: Collection<usize>, set: impl FnOnce(&mut S)) -> User<'static, S> {
    let mut s = S { items, one: None, look: Look::default(), page: false, auto: false };
    set(&mut s);
    let h = Harness::builder().with_size(egui::vec2(400.0, 400.0)).build_ui_state(
        |ui, s: &mut S| {
            s.look = Look::default();
            let mut draw = |ui: &mut Ui| {
                Combobox::new("Combo", &s.items, &mut s.one).auto_highlight(s.auto).show(ui, &mut s.look);
            };
            if s.page {
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    draw(ui);
                    ui.add_space(2000.0);
                });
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
