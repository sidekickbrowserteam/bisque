//! The plain look of lists, trees, comboboxes, tags, dialogs, cards and toasts.

use bisque_test::{Lint, User};
use bisque_ui::{
    plain, Autocomplete, Button, Collection, Combobox, Dialog, Expanded, HoverCard, Item, ListBox, Locale, Priority, SearchList, Selection, TagGroup,
    ToastOptions, Toasts, Tree, TreeData, TreeNode,
};
use egui::accesskit::Role;
use egui::{vec2, Key, Rect, Shape, Theme, Ui};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

struct S {
    fruits: Collection<u32>,
    files: TreeData<u32>,
    fruit: Option<u32>,
    several: Selection<u32>,
    typed: String,
    listed: Option<u32>,
    open: Expanded<u32>,
    file: Option<u32>,
    query: String,
    chosen: Option<u32>,
    tags: Vec<Item<u32>>,
    dialog: bool,
    popover: bool,
    said: Vec<&'static str>,
    toasts: Toasts<()>,
}

impl Default for S {
    fn default() -> Self {
        let names = ["Apple", "Banana", "Cherry", "Fig", "Grape", "Kiwi", "Lemon", "Mango", "Orange", "Pear", "Plum", "Quince"];
        let node = |k: u32, n: &str| TreeNode::new(k, n);
        Self {
            fruits: Collection::new((0..).zip(names).map(|(k, n)| Item::new(k, n).disabled(k == 2)).collect()),
            files: TreeData::new([node(1, "Work").children([node(2, "Plan"), node(3, "Notes")]), node(4, "Readme")]),
            fruit: None,
            several: Selection::from_keys([1]),
            typed: String::new(),
            listed: None,
            open: Expanded::new(),
            file: None,
            query: String::new(),
            chosen: None,
            tags: ["Red", "Green"].into_iter().zip(1..).map(|(n, k)| Item::new(k, n)).collect(),
            dialog: false,
            popover: false,
            said: Vec::new(),
            toasts: Toasts::new("toasts", 3),
        }
    }
}

fn scene(ui: &mut Ui, s: &mut S) {
    let ctx = ui.ctx().clone();
    ui.spacing_mut().item_spacing.y = 8.0;
    Combobox::new("Fruit", &s.fruits, &mut s.fruit).ui(ui);
    Combobox::multiple("Several", &s.fruits, &mut s.several).ui(ui);
    Autocomplete::new("Typed", &s.fruits, &mut s.typed).ui(ui);
    ListBox::single("Listed", &s.fruits, &mut s.listed).ui(ui);
    Tree::single("Files", &s.files, &mut s.open, &mut s.file).ui(ui);
    if let Some((k, _)) = SearchList::new("Find one", &s.fruits, &mut s.query).ui(ui).chosen {
        s.chosen = Some(k);
    }
    let tags = Collection::new(s.tags.clone());
    let removed = TagGroup::new("Colours", &tags).removable(true).ui(ui).removed;
    s.tags.retain(|t| !removed.contains(&t.key));
    let button = Button::new("Delete").ui(ui);
    s.dialog |= button.pressed.is_some();
    let sure = Dialog::alert("sure", &mut s.dialog).trigger(&button.response).ui(&ctx, "Delete it?", |ui, d| {
        d.text(ui, "This can't be undone.");
        let no = d.cancel_button(ui, "Keep");
        let yes = d.close_button(ui, "Yes, delete");
        (no, yes)
    });
    match sure.inner {
        Some((true, _)) => s.said.push("no"),
        Some((_, true)) => s.said.push("yes"),
        _ => (),
    }
    let button = Button::new("Info").ui(ui);
    s.popover ^= button.pressed.is_some();
    Dialog::popover("info", &mut s.popover).trigger(&button.response).ui(&ctx, "About it", |ui, d| d.text(ui, "A few words."));
    let who = Button::new("Ada").ui(ui).response;
    HoverCard::new("About Ada").ui(&who, |ui| ui.label("Wrote the first program."));
    s.toasts.ui(&ctx);
}

fn user() -> User<'static, S> {
    let h = Harness::builder().with_size(vec2(520.0, 1300.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, S::default());
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn texts(u: &mut User<'_, S>) -> Vec<(String, Rect)> {
    fn all(shape: &Shape, out: &mut Vec<(String, Rect)>) {
        match shape {
            Shape::Vec(v) => v.iter().for_each(|s| all(s, out)),
            Shape::Text(t) if !t.galley.is_empty() => out.push((t.galley.text().to_owned(), t.visual_bounding_rect())),
            _ => (),
        }
    }
    let mut out = Vec::new();
    u.harness().output().shapes.iter().for_each(|s| all(&s.shape, &mut out));
    out
}

#[test]
fn all_can_be_used() {
    let mut u = user();
    u.tab_to("Fruit");
    u.type_text("kiw");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert_eq!(u.state().fruit, Some(5));
    u.tab_to("Listed");
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    assert!(u.state().listed.is_some());
    u.tab_to("Files");
    u.key(Key::ArrowRight);
    assert!(u.exists("Plan"), "the folder is open");
    u.click("Plan");
    assert_eq!(u.state().file, Some(2));
    u.tab_to("Find one");
    u.type_text("man");
    u.key(Key::Enter);
    assert_eq!(u.state().chosen, Some(7));
}

#[test]
fn a_dialog_says_its_title_and_its_text_and_closes_with_its_buttons() {
    let mut u = user();
    for (button, said) in [("Keep", "no"), ("Yes, delete", "yes")] {
        u.click("Delete");
        assert_eq!(u.focused().as_deref(), Some("Keep"), "the choice that destroys nothing");
        let dialog = u.query_all_by_role(Role::AlertDialog).next().expect("a dialog");
        assert_eq!(dialog.accesskit_node().label().as_deref(), Some("Delete it?"));
        let all = texts(&mut u);
        assert!(all.iter().any(|t| t.0 == "Delete it?") && all.iter().any(|t| t.0 == "This can't be undone."));
        u.click(button);
        assert_eq!((u.state().said.last(), u.state().dialog), (Some(&said), false));
    }
    u.click("Info");
    assert!(texts(&mut u).iter().any(|t| t.0 == "A few words."));
}

#[test]
fn a_tag_can_be_removed() {
    let mut u = user();
    let before = u.state().tags.len();
    let remove = u.query_all_by(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.contains("Red"))).map(|n| n.rect()).next();
    let remove = remove.expect("a button that removes it");
    assert!(remove.size().min_elem() >= 24.0, "{remove:?}");
    u.click_at(remove.center());
    assert_eq!(u.state().tags.len(), before - 1);
}

#[test]
fn a_toast_shows_what_it_says_and_closes() {
    let mut u = user();
    let ctx = u.harness().ctx.clone();
    u.state_mut().toasts.add(&ctx, "Saved", (), ToastOptions::default());
    u.state_mut().toasts.add(&ctx, "No connection", (), ToastOptions { timeout: None, priority: Priority::High });
    u.frames(3);
    let all = texts(&mut u);
    let screen = u.harness().ctx.content_rect();
    for text in ["Saved", "No connection"] {
        let at = all.iter().find(|t| t.0 == text).unwrap_or_else(|| panic!("{text}")).1;
        assert!(screen.contains_rect(at) && at.left() > screen.center().x && at.top() > screen.bottom() - 120.0, "at the bottom right: {text}: {at:?}");
    }
    let close = u.query_all_by(|n| n.role() == Role::Button && n.label().as_deref() == Some("Close")).map(|n| n.rect().center()).next();
    u.click_at(close.expect("a button that closes it"));
    u.frames(3);
    assert_eq!(u.state().toasts.keys().len(), 1);
}

#[test]
fn it_is_accessible_and_says_nothing_twice() {
    for theme in [Theme::Dark, Theme::Light] {
        let mut u = user();
        u.harness().ctx.set_theme(theme);
        u.settle();
        Lint::default().target_size(24.0).assert(&u.root().accesskit_node());
        for label in ["Fruit", "Several", "Typed", "Listed", "Files", "Colours", "Apple", "Work", "Red"] {
            assert_eq!(u.query_all_by_role(Role::Label).filter(|n| n.accesskit_node().value().as_deref() == Some(label)).count(), 0, "{label}");
        }
        u.click("Delete");
        // Without the size of targets: what is half behind the dialog counts as if it were beside it.
        Lint::default().assert(&u.root().accesskit_node());
        for button in ["Keep", "Yes, delete"] {
            assert!(u.rect(button).height() >= 24.0, "{button}");
        }
    }
}

#[test]
fn a_node_is_as_far_in_as_it_is_deep() {
    for (tag, rtl) in [("en-US", false), ("ar-EG", true)] {
        let mut u = user();
        bisque_ui::set_locale(&u.harness().ctx, Locale::new(tag));
        u.state_mut().open = Expanded::from_keys([1]);
        u.settle();
        let all = texts(&mut u);
        let edge = |t: &str| {
            let r = all.iter().find(|x| x.0 == t).unwrap_or_else(|| panic!("{t}")).1;
            if rtl {
                -r.right()
            } else {
                r.left()
            }
        };
        assert!((edge("Plan") - edge("Work") - 16.0).abs() < 2.0, "{tag}: {} {}", edge("Plan"), edge("Work"));
        assert!((edge("Readme") - edge("Work")).abs() < 2.0, "{tag}: without an arrow it is in line");
    }
}

#[test]
fn a_list_is_no_wider_than_its_field_and_scrolls() {
    let u = user();
    let list = u.rect("Listed");
    assert!(list.height() <= 8.0 * 28.0 + 1.0 && list.height() > 7.0 * 28.0, "{list:?}");
    // As wide as every field, less its own edge.
    assert!((268.0..=280.0).contains(&list.width()), "{list:?}");
}

#[test]
fn a_combobox_can_be_painted_by_the_app_in_part() {
    let mut h = Harness::builder().with_size(vec2(300.0, 200.0)).build_ui_state(
        |ui: &mut Ui, value: &mut Option<u32>| {
            let items = [Item::new(1, "One")];
            let shown = Combobox::new("Number", items.as_slice(), value).show(ui, &mut plain::ComboboxPaint::new(140.0));
            let start = ui.max_rect().left();
            assert!(shown.response.rect.left() > start && shown.response.rect.right() < start + 140.0, "{:?}", shown.response.rect);
        },
        None,
    );
    h.run();
}
