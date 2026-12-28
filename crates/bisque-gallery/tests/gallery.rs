//! The gallery as an integration test: every component together on real pages, the
//! accessibility tree linted after every frame (the `User` driver does that), driven by
//! keyboard, pointer and random input.

use bisque_gallery::{Gallery, Page};
use bisque_test::User;
use egui::accesskit::Role;
use egui::{Key, Modifiers, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

fn user() -> User<'static, Gallery> {
    user_sized(1180.0)
}

fn user_sized(width: f32) -> User<'static, Gallery> {
    let h = Harness::builder().with_size(egui::vec2(width, 760.0)).with_step_dt(0.05).build_ui_state(|ui, g: &mut Gallery| g.ui(ui), Gallery::default());
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn go(u: &mut User<'_, Gallery>, page: Page) {
    u.state_mut().page = Some(page);
    u.settle();
}

#[test]
fn every_page_renders_with_a_valid_tree() {
    let mut u = user();
    for page in Page::ALL {
        go(&mut u, page);
        assert!(u.exists(page.title()), "{page:?}: its tab");
        let demos = match page {
            Page::Tabs => 3,
            Page::PlainMore => 2,
            Page::GessoMore => 1,
            _ => 0,
        };
        assert_eq!(u.query_all_by_role(Role::TabPanel).count(), 1 + demos, "{page:?}: one page panel (plus those of the demos)");
    }
}

#[test]
fn the_sidebar_is_a_tab_list_driven_by_arrows() {
    let mut u = user();
    u.tab_to("Buttons and links");
    for page in &Page::ALL[1..] {
        u.key(Key::ArrowDown);
        assert_eq!(u.state().page, Some(*page));
        assert_eq!(u.focused().as_deref(), Some(page.title()));
    }
    u.key(Key::Home);
    assert_eq!(u.state().page, Some(Page::Buttons));
}

#[test]
fn tabbing_through_every_page_never_traps_or_breaks() {
    let mut u = user();
    for page in Page::ALL {
        go(&mut u, page);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..60 {
            u.tab();
            seen.insert(u.focused().unwrap_or_default());
        }
        assert!(seen.len() >= 3, "{page:?}: Tab reached only {seen:?}");
        for _ in 0..10 {
            u.shift_tab();
        }
    }
}

#[test]
fn dialogs_open_trap_and_close() {
    let mut u = user();
    go(&mut u, Page::Dialogs);
    u.click("Edit profile");
    u.settle();
    assert!(u.query_by_role(Role::Dialog).is_some());
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Edit profile"));
    u.click("Delete project");
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Cancel"));
    u.key(Key::Enter);
    u.settle();
    assert!(u.query_by_role(Role::AlertDialog).is_none());
    for name in ["Below", "Above", "Right", "Left"] {
        u.click(name);
        u.settle();
        assert!(u.query_by_role(Role::Dialog).is_some(), "{name}");
        u.click(name);
        u.settle();
        assert!(u.query_by_role(Role::Dialog).is_none(), "{name} toggles closed");
    }
}

#[test]
fn toasts_stay_across_pages_and_drain() {
    let mut u = user();
    go(&mut u, Page::Toasts);
    u.click("Five at once");
    u.settle();
    assert_eq!(u.state().page, Some(Page::Toasts));
    assert_eq!(u.query_all_by(|n| n.role() == Role::Dialog).count(), 3);
    go(&mut u, Page::Slider);
    assert_eq!(u.query_all_by(|n| n.role() == Role::Dialog).count(), 3, "toasts outlive the page");
    u.hover_at(Pos2::new(600.0, 120.0));
    u.frames(500);
    assert_eq!(u.query_all_by(|n| n.role() == Role::Dialog).count(), 0, "all closed in time");
}

#[test]
fn a_tooltip_shows_in_the_gallery() {
    let mut u = user();
    go(&mut u, Page::Tooltips);
    u.tab_to("Bold");
    u.frames(2);
    assert!(u.query_by_role(Role::Tooltip).is_some());
}

#[test]
fn theme_and_locale_switch_without_breaking_anything() {
    let mut u = user();
    for page in [Page::Slider, Page::NumberField, Page::Radio] {
        go(&mut u, page);
        u.click("English, right-to-left");
        u.settle();
        u.click("Deutsch");
        u.settle();
        u.click("Dark theme");
        u.settle();
    }
    assert!(!u.state().page.is_none());
}

#[test]
fn random_input_on_every_page_keeps_the_tree_valid() {
    let keys = [
        Key::Tab,
        Key::Enter,
        Key::Space,
        Key::Escape,
        Key::ArrowDown,
        Key::ArrowUp,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::Home,
        Key::End,
        Key::PageUp,
        Key::PageDown,
        Key::F6,
    ];
    for (i, page) in Page::ALL.into_iter().enumerate() {
        let mut x = (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let mut u = user();
        go(&mut u, page);
        for _ in 0..80 {
            match next() % 4 {
                0 | 1 => u.key(keys[(next() % keys.len() as u64) as usize]),
                2 => {
                    let p = Pos2::new(220.0 + (next() % 700) as f32, 60.0 + (next() % 680) as f32);
                    u.click_at(p);
                }
                _ => u.frames(1),
            }
        }
        // Whatever happened, Escape a few times and the page still renders.
        for _ in 0..4 {
            u.key(Key::Escape);
        }
        u.settle();
    }
}

#[test]
fn no_control_hides_under_the_side_panels_at_any_width() {
    // Found by the popover test: wrapped cards overflowed under the Events panel, so a click
    // meant for "Above" landed on the log.
    let roles = [Role::Button, Role::CheckBox, Role::Switch, Role::RadioButton, Role::Slider, Role::SpinButton, Role::ComboBox, Role::Link];
    for width in [1180.0, 900.0, 760.0] {
        let mut u = user_sized(width);
        for page in Page::ALL {
            go(&mut u, page);
            let events = u.rect("Events");
            let nav = u.rect(Page::Buttons.title());
            for role in roles {
                for n in u.query_all_by_role(role) {
                    let mut r = n.rect();
                    // A header's handle that is scrolled out of its grid is cut off there.
                    let grid = std::iter::successors(n.accesskit_node().parent(), |p| p.parent()).find(|p| p.role() == Role::Grid);
                    if let Some(g) = grid.and_then(|p| p.bounding_box()) {
                        r = r.intersect(egui::Rect::from_x_y_ranges(g.x0 as f32..=g.x1 as f32, g.y0 as f32..=g.y1 as f32));
                        if !r.is_positive() {
                            continue;
                        }
                    }
                    if r.top() < nav.top() - 4.0 {
                        continue; // the top bar
                    }
                    assert!(
                        r.right() <= events.left() && r.left() >= nav.right() && r.right() <= width,
                        "{width}: {page:?}: {role:?} {:?} at {r:?}",
                        n.accesskit_node().label()
                    );
                }
            }
        }
    }
}

#[test]
fn the_scroll_area_page_scrolls_by_keyboard() {
    let mut u = user();
    go(&mut u, Page::ScrollAreas);
    assert!(u.exists("More below"));
    u.tab_to("Terms");
    u.key(Key::End);
    assert!(u.exists("You reached the end"));
    u.tab_to("Action 15");
    let (list, last) = (u.rect("Actions list"), u.rect("Action 15"));
    assert!(list.expand(0.5).contains_rect(last), "{last} in {list}");
    u.key(Key::Enter);
    assert!(u.query_all_by_label("Action 15").count() > 1, "logged");
}

#[test]
fn the_list_box_page_selects_opens_and_scrolls() {
    let mut u = user();
    go(&mut u, Page::ListBox);
    u.tab_to("Fruit");
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    assert!(u.exists("Fruit: Cherry"), "logged");
    u.tab_to("Files");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert!(u.exists("Opened holiday.jpg"));
    u.tab_to("Rows");
    u.key(Key::End);
    u.key(Key::Enter);
    assert!(u.exists("Rows: Row 10000"));
}

#[test]
fn the_tree_page_opens_selects_and_runs() {
    let mut u = user();
    go(&mut u, Page::Trees);
    u.tab_to("Documents");
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    assert!(u.exists("Document: Reports"), "entered on Archive, around the chosen 2024.zip");
    u.key(Key::ArrowRight);
    assert!(u.exists("Opened Reports"));
    u.tab_to("Folders");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert!(u.exists("Ran project-1.docx"));
    u.tab_to("Contents");
    u.key(Key::End);
    u.key(Key::Enter);
    assert!(u.exists("Went to notes.txt"));
    u.tab_to("Big tree");
    u.key(Key::End);
    u.key(Key::Enter);
    assert!(u.exists("Big tree: File 100.99"));
}

#[test]
fn the_grid_page_sorts_selects_edits_and_prints() {
    let mut u = user();
    go(&mut u, Page::Grids);
    u.tab_to("Files");
    u.key(Key::End);
    u.chord(Modifiers::COMMAND, Key::Home);
    u.key(Key::End);
    u.key(Key::ArrowUp);
    u.key(Key::Enter);
    assert!(u.exists("Sorted by size"));
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    assert!(u.exists("File: notes.txt"), "the smallest that isn't disabled");
    u.tab_to("Folder");
    u.key(Key::ArrowDown);
    assert!(u.exists("Folder: 1 selected"));
    u.key(Key::Enter);
    assert!(u.exists("Opened letter.docx"));
    u.tab_to("Print");
    u.key(Key::ArrowRight);
    u.key(Key::F2);
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("7");
    u.key(Key::F2);
    assert!(u.exists("7 copies of notes.txt"));
    u.key(Key::ArrowRight);
    u.key(Key::Enter);
    u.key(Key::Enter);
    assert!(u.exists("Printed notes.txt"));
    u.tab_to("Big grid");
    u.chord(Modifiers::COMMAND, Key::End);
    u.key(Key::Enter);
    assert!(u.exists("Big grid: Row 10000"));
}

#[test]
fn the_date_field_page_takes_dates() {
    let mut u = user();
    go(&mut u, Page::DateFields);
    u.tab_to("month, Birth date");
    u.type_text("451990");
    u.tab();
    u.tab();
    assert_eq!(u.state().log.front().map(String::as_str), Some("Birth date: 1990-04-05"));
    // Tomorrow's year is allowed, the year 1990 isn't: that is said below the field, and nothing moves.
    let below = |u: &User<'_, Gallery>| u.rect("year, Due").min - u.rect("year, Pick-up").min;
    let before = below(&u);
    u.tab_to("month, Pick-up");
    u.type_text("451990");
    u.tab();
    assert!(u.query_all_by_label_contains("or later.").next().is_some());
    assert_eq!(below(&u), before);
    u.tab_to("year, Due");
    u.type_text("20260203");
    u.tab();
    assert_eq!(u.state().log.front().map(String::as_str), Some("Due: 2026-02-03"));
}

#[test]
fn the_date_pickers_open_and_choose() {
    let mut u = user();
    go(&mut u, Page::DateFields);
    for name in ["Trip", "Visit"] {
        u.click(&format!("Calendar, {name}"));
        u.settle();
        assert_eq!(u.focused_role(), Some(Role::Grid), "{name}");
        // Seven days in a row: one of them is no Sunday, and choosing closes it.
        for _ in 0..7 {
            if u.focused_role() == Some(Role::Grid) {
                u.key(Key::ArrowRight);
                u.key(Key::Enter);
            }
        }
        let start = format!("{name}: ");
        assert!(u.state().log.front().is_some_and(|l| l.starts_with(&start)), "{name}: {:?}", u.state().log);
        assert_eq!(u.focused(), Some(format!("Calendar, {name}")));
    }
}

/// Two popups, one in the other: choosing a year closes only the list.
#[test]
fn a_year_can_be_picked_in_a_date_picker() {
    let mut u = user();
    go(&mut u, Page::DateFields);
    u.click("Calendar, Trip");
    u.settle();
    u.click("year");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("year"), "still open");
    assert!(u.query_by_role(Role::Grid).is_some());
    u.key(Key::Escape);
    assert_eq!(u.focused().as_deref(), Some("Calendar, Trip"));
}

#[test]
fn the_range_picker_takes_two_days() {
    let mut u = user();
    go(&mut u, Page::DateFields);
    u.click("Calendar, Tour");
    u.settle();
    u.key(Key::Enter);
    u.key(Key::ArrowRight);
    u.key(Key::Enter);
    u.settle();
    assert!(u.state().log.front().is_some_and(|l| l.starts_with("Tour: ") && l.contains('/')), "{:?}", u.state().log);
    assert_eq!(u.focused().as_deref(), Some("Calendar, Tour"));
}

#[test]
fn the_text_field_page_takes_text() {
    let mut u = user();
    go(&mut u, Page::TextFields);
    u.tab_to("Mail");
    u.type_text("ada");
    let below = u.rect("Find");
    u.key(Key::Enter);
    assert!(u.query_all_by_label_contains("An address has an @.").next().is_some());
    assert_eq!(u.rect("Find"), below, "nothing moves for it");
    u.tab_to("Code");
    u.type_text("123456");
    assert_eq!(u.state().log.front().map(String::as_str), Some("Code: 123456"));
    u.tab_to("Password");
    u.type_text("secret");
    u.click("Show password");
    assert_eq!(u.find("Password").accesskit_node().data().value(), Some("secret"));
    u.key(Key::Enter);
    assert_eq!(u.state().log.front().map(String::as_str), Some("Password: 6 characters"));
    assert_ne!(u.find("Password").accesskit_node().data().value(), Some("secret"));
}

#[test]
fn the_colour_page_picks_colours() {
    let mut u = user();
    go(&mut u, Page::Colors);
    let hex = |u: &User<'_, Gallery>| u.find("Hex").accesskit_node().data().value().map(str::to_owned);
    u.tab_to("Hex");
    u.type_text("ff0000");
    u.key(Key::Enter);
    assert_eq!((hex(&u).as_deref(), u.exists("vibrant red")), (Some("#FF0000"), true));
    let area = u.rect("Picked colour");
    // The field ends where the area ends: 10 is from its edge to the text.
    let field = u.rect("Hex");
    assert!((field.right() + 10.0 - area.right()).abs() <= 1.0, "{field:?} is not in line with {area:?}");
    u.click_at(area.center());
    assert_eq!(hex(&u).as_deref(), Some("#804040"));
    u.click("Note colour");
    assert_eq!(u.focused().as_deref(), Some("Saturation"));
    u.key(Key::Escape);
    assert_eq!(u.focused().as_deref(), Some("Note colour"));
}

#[test]
fn the_drag_page_sorts_and_files() {
    let mut u = user();
    go(&mut u, Page::Drag);
    u.tab_to("Wash the car");
    u.key(Key::Enter);
    u.key(Key::End);
    u.key(Key::Enter);
    assert_eq!(u.focused().as_deref(), Some("Wash the car"));
    assert!(u.rect("Wash the car").top() > u.rect("Read a book").top());
    let (from, to) = (u.rect("Invoice").center(), u.rect("Photo").center());
    u.drag(from, to, 3);
    assert!(u.rect("Invoice").top() < u.rect("Work").top(), "in the other folder");
}

#[test]
fn the_calendar_page_chooses_dates() {
    let mut u = user();
    go(&mut u, Page::Calendars);
    // The row above the days is as wide as they are.
    let grids: Vec<_> = u.query_all_by_role(Role::Grid).take(2).map(|n| n.rect()).collect();
    let of = |name: &str| u.query_all_by_label(name).take(2).map(|n| n.rect()).collect::<Vec<_>>();
    for ((first, last), grid) in of("Previous month").into_iter().zip(of("Next month")).zip(grids) {
        assert!((first.left() - grid.left()).abs() <= 1.0 && (last.right() - grid.right()).abs() <= 1.0, "{first:?} to {last:?} above {grid:?}");
    }
    for name in ["Meeting", "Delivery", "Departure", "Stay"] {
        // Out of the last one, and on to the next.
        while u.focused_role() == Some(Role::Grid) {
            u.tab();
        }
        while u.focused_role() != Some(Role::Grid) {
            u.tab();
        }
        // Seven days in a row: one of them is no weekend.
        for _ in 0..7 {
            u.key(Key::Enter);
            u.key(Key::ArrowRight);
        }
        let start = format!("{name}: ");
        assert!(u.state().log.iter().any(|l| l.starts_with(&start)), "{name}: {:?}", u.state().log);
    }
}

/// The words cut short with an ellipsis; of those in `list` also the ones cut by the edge of what they are in.
fn cut_words(u: &mut User<'_, Gallery>, list: Option<egui::Rect>) -> Vec<String> {
    fn look(shape: &egui::Shape, clip: egui::Rect, list: Option<egui::Rect>, cut: &mut Vec<String>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| look(s, clip, list, cut)),
            egui::Shape::Text(t) => {
                let at = t.visual_bounding_rect();
                let over = list.is_some_and(|l| l.contains(at.center())) && (at.left() < clip.left() - 1.0 || at.right() > clip.right() + 1.0);
                if t.galley.elided || over {
                    cut.push(t.galley.text().to_owned());
                }
            }
            _ => {}
        }
    }
    let mut cut = Vec::new();
    for s in &u.harness().output().shapes {
        look(&s.shape, s.clip_rect, list, &mut cut);
    }
    cut
}

/// The lists of months and years are as wide as their names, not as their narrow buttons.
#[test]
fn the_months_and_years_to_choose_from_are_whole() {
    let mut u = user();
    go(&mut u, Page::Calendars);
    for (button, first, last) in [("month", "January", "December"), ("year", "", "")] {
        let at = u.query_all_by_label(button).next().expect("its button").rect().center();
        u.click_at(at);
        u.settle();
        let list = u.query_by_role(Role::ListBox).expect("its list").rect();
        for end in [Key::Home, Key::End] {
            u.key(end);
            u.settle();
            assert_eq!(cut_words(&mut u, Some(list)), Vec::<String>::new(), "{button}, {end:?}");
        }
        for name in [first, last].into_iter().filter(|n| !n.is_empty()) {
            u.key(if name == first { Key::Home } else { Key::End });
            u.settle();
            assert!(list.contains_rect(u.rect(name)), "{name} in {list:?}");
        }
        u.key(Key::Escape);
        u.settle();
    }
}

/// No page cuts words short, at rest or with one of its lists open.
#[test]
fn no_words_are_cut_short() {
    let h = Harness::builder().with_size(egui::vec2(1180.0, 1600.0)).with_step_dt(0.05).build_ui_state(|ui, g: &mut Gallery| g.ui(ui), Gallery::default());
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    let mut wrong = Vec::new();
    for page in Page::ALL {
        go(&mut u, page);
        wrong.extend(cut_words(&mut u, None).into_iter().map(|t| format!("{page:?}: {t}")));
        let lists: Vec<_> = u.query_all_by_role(Role::ComboBox).filter(|n| !n.accesskit_node().is_disabled()).map(|n| n.rect().center()).collect();
        for at in lists {
            u.click_at(at);
            u.settle();
            wrong.extend(cut_words(&mut u, None).into_iter().map(|t| format!("{page:?}, the list at {at:?}: {t}")));
            u.key(Key::Escape);
            u.settle();
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The parts of a row are on one line: the arrows of a calendar, the button beside a date.
#[test]
fn what_is_in_a_row_is_on_one_line() {
    let mut u = user();
    go(&mut u, Page::Calendars);
    let of = |u: &User<'_, Gallery>, name: &str| u.query_all_by_label(name).next().expect("it").rect().center().y;
    let y = of(&u, "Previous month");
    for name in ["month", "year", "Next month"] {
        assert!((of(&u, name) - y).abs() <= 0.5, "{name}");
    }
    go(&mut u, Page::Radio);
    let y = of(&u, "Left");
    for name in ["Center", "Right"] {
        assert!((of(&u, name) - y).abs() <= 0.5, "{name}: a horizontal group is in a line");
    }
}

#[test]
fn the_tags_page_removes_chooses_and_acts() {
    let mut u = user();
    go(&mut u, Page::Tags);
    u.tab_to("Pets");
    u.key(Key::Delete);
    assert!(u.exists("Removed Cat"));
    u.tab();
    u.key(Key::Enter);
    assert!(u.exists("Removed Dog"));
    u.hold(Key::Backspace, 6);
    u.let_go(Key::Backspace);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Pets"));
    u.click("Put them back");
    u.tab_to("Filters");
    u.key(Key::Space);
    assert!(u.exists("Filters: 1 chosen"), "it starts on the first chosen one");
    u.key(Key::Delete);
    assert!(u.exists("Filters: 1 removed"));
    u.tab_to("Size");
    u.key(Key::ArrowRight);
    assert!(u.exists("Size: Large"));
    u.tab_to("Topics");
    u.key(Key::Enter);
    assert!(u.exists("Topic: Small"));
    go(&mut u, Page::Combobox);
    u.tab_to("Recipe");
    u.key(Key::Backspace);
    assert!(u.exists("Recipe: 0 chosen"));
}

#[test]
fn the_select_page_opens_chooses_and_types() {
    let mut u = user();
    go(&mut u, Page::Select);
    u.tab_to("Smoothie");
    u.key(Key::Enter);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert!(u.exists("Smoothie: Banana"), "logged");
    u.type_text("p");
    assert!(u.exists("Smoothie: Pear"));
    u.tab_to("Searched line");
    u.key(Key::Enter);
    u.type_text("4321");
    u.key(Key::Enter);
    assert!(u.exists("Searched line: Row 4321"));
    u.tab_to("Line");
    u.key(Key::End);
    u.key(Key::Enter);
    assert!(u.exists("Line: Row 10000"));
    assert!(u.query_by_role(Role::ListBox).is_none());
}

#[test]
fn the_combobox_page_chooses_in_sections_and_several() {
    let mut u = user();
    go(&mut u, Page::Combobox);
    u.tab_to("Recipe");
    u.key(Key::ArrowDown);
    assert!(u.query_all_by_role(Role::Group).count() > 1, "sections");
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert!(u.exists("Recipe: 2 chosen"), "logged");
    assert!(u.query_by_role(Role::ListBox).is_some(), "still open");
    u.key(Key::Escape);
    assert!(u.query_by_role(Role::ListBox).is_none());
}

#[test]
fn the_autocompletes_suggest_complete_and_search() {
    let mut u = user();
    go(&mut u, Page::Combobox);
    u.tab_to("Find food");
    u.type_text("pasta");
    u.key(Key::Enter);
    assert!(u.exists("Searched: pasta"), "logged");
    u.tab_to("Note");
    u.type_text("a");
    u.key(Key::ArrowDown);
    u.key(Key::Escape);
    assert!(u.exists("Note: a"));
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    assert!(u.query_by_role(Role::ListBox).is_none());
}

#[test]
fn the_app_finds_the_options_and_reads_custom_text() {
    let mut u = user();
    go(&mut u, Page::Combobox);
    u.tab_to("Place or fruit");
    u.type_text("ok");
    u.frames(60);
    u.key(Key::ArrowDown);
    u.key(Key::Enter);
    let value = |u: &User<'static, Gallery>, name: &str| u.find(name).accesskit_node().value();
    assert_eq!(value(&u, "Place or fruit").as_deref(), Some("Tokyo"));
    u.tab_to("Any city");
    u.type_text("Atlantis");
    u.key(Key::Enter);
    assert!(u.exists("Atlantis: your own"));
    u.tab_to("Quick food");
    u.type_text("ba");
    assert_eq!(value(&u, "Quick food").as_deref(), Some("bagel"));
}

#[test]
fn the_command_palette_runs_pins_and_closes() {
    let mut u = user();
    go(&mut u, Page::SearchList);
    u.click("Open the palette");
    assert_eq!(u.focused_role(), Some(Role::SearchInput));
    let rows = |u: &User<'static, Gallery>| u.query_all_by_role(Role::Dialog).next().unwrap().query_all_by_role(Role::ListBoxOption).count();
    let field = |u: &User<'static, Gallery>| u.query_all_by_role(Role::Dialog).next().unwrap().get_by_role(Role::SearchInput).rect();
    let (all, at) = (rows(&u), field(&u));
    u.type_text("zoom");
    assert_eq!((rows(&u), field(&u)), (2, at), "nothing moves");
    u.key(Key::ArrowDown);
    u.chord(Modifiers::COMMAND, Key::Enter);
    assert!(u.exists("Pinned Zoom out") && u.query_by_role(Role::Dialog).is_some());
    u.key(Key::Escape);
    assert_eq!((rows(&u), field(&u)), (all, at));
    u.type_text("undo");
    u.key(Key::Enter);
    assert!(u.exists("Ran Undo") && u.query_by_role(Role::Dialog).is_none());
    assert_eq!(u.focused().as_deref(), Some("Open the palette"));
    u.key(Key::Enter);
    assert_eq!(rows(&u), all, "it opens with an empty text again");
    u.key(Key::Escape);
    assert!(u.query_by_role(Role::Dialog).is_none());
    u.tab_to("Find a row");
    u.type_text("4321");
    u.key(Key::Enter);
    assert!(u.exists("Went to Row 4321"));
    u.tab_to("Find a command");
    u.type_text("full");
    u.key(Key::Enter);
    assert!(!u.exists("Found Full screen"));
    u.frames(20);
    assert!(u.exists("Found Full screen"));
}

#[test]
fn a_select_is_cleared_and_shows_what_the_app_finds() {
    let mut u = user();
    go(&mut u, Page::Select);
    let value = |u: &User<'static, Gallery>, name: &str| u.find(name).accesskit_node().value();
    u.tab_to("Smoothie");
    u.key(Key::ArrowRight);
    assert_eq!(value(&u, "Smoothie").as_deref(), Some("Apple"));
    u.click("Clear");
    assert_eq!(value(&u, "Smoothie"), None);
    u.tab_to("Any row");
    u.frames(60);
    u.key(Key::Enter);
    u.type_text("999");
    u.frames(60);
    u.key(Key::Enter);
    assert_eq!(value(&u, "Any row").as_deref(), Some("Row 999"));
}

#[test]
fn a_menu_opens_by_hovering_and_a_vertical_bar_by_its_keys() {
    let mut u = user();
    go(&mut u, Page::Menus);
    let at = u.rect("Quick").center();
    u.hover_at(at);
    u.frames(12);
    assert!(u.query_by_role(Role::Menu).is_some());
    u.hover_at(egui::pos2(2.0, 2.0));
    u.frames(12);
    assert!(u.query_by_role(Role::Menu).is_none());
    u.tab_to("Library");
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("New playlist"));
    u.key(Key::ArrowLeft);
    assert_eq!(u.focused().as_deref(), Some("Playlists"));
}

#[test]
fn a_menu_with_a_search_field_finds_and_goes_into_a_submenu() {
    let mut u = user();
    go(&mut u, Page::Menus);
    u.tab_to("Find an action");
    u.key(Key::Enter);
    u.type_text("move");
    u.key(Key::ArrowRight);
    u.type_text("pro");
    assert!(u.exists("Projects") && !u.exists("Pictures"));
    u.key(Key::Enter);
    assert_eq!(u.focused().as_deref(), Some("Find an action"));
}

#[test]
fn a_menu_longer_than_the_window_reaches_its_last_item() {
    let mut u = user();
    go(&mut u, Page::Menus);
    u.tab_to("Time zone");
    u.key(Key::ArrowUp);
    u.frames(30);
    assert_eq!(u.focused().as_deref(), Some("UTC+14:30"));
    let (item, menu) = (u.rect("UTC+14:30"), u.get_by_role(Role::Menu).rect());
    assert!(menu.expand(1.0).contains_rect(item), "{item} in {menu}");
    u.key(Key::Home);
    assert_eq!(u.focused().as_deref(), Some("UTC-12:00"));
    u.key(Key::Escape);
    assert_eq!(u.focused().as_deref(), Some("Time zone"));
}

#[test]
fn the_menus_page_opens_and_chooses() {
    let mut u = user();
    go(&mut u, Page::Menus);
    u.tab_to("Edit");
    u.key(Key::Enter);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Undo"));
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Cut"), "Redo is disabled");
    u.key(Key::Enter);
    u.settle();
    assert!(u.query_by_role(Role::Menu).is_none());
    assert_eq!(u.focused().as_deref(), Some("Edit"));
    // Space on a checkbox item keeps the View menu open.
    u.tab_to("View");
    u.key(Key::Enter);
    u.settle();
    u.key(Key::Space);
    u.settle();
    assert!(u.query_by_role(Role::Menu).is_some());
    u.key(Key::Escape);
    u.settle();
    assert!(u.query_by_role(Role::Menu).is_none());
}

#[test]
fn the_theme_installs_inter_headings_and_both_palettes() {
    let mut u = user();
    let ctx = u.harness().ctx.clone();
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        let style = ctx.style_of(theme);
        let heading = &style.text_styles[&egui::TextStyle::Heading];
        assert_eq!(heading.family, egui::FontFamily::Name("Inter SemiBold".into()), "{theme:?}");
        // Text on what is chosen can be read: in a list, and on the accent of a tick or a day.
        let chosen = style.visuals.selection;
        let accent = egui::Color32::from_rgb(37, 99, 235);
        for (text, on) in [(chosen.stroke.color, chosen.bg_fill), (style.visuals.text_color(), chosen.bg_fill), (egui::Color32::WHITE, accent)] {
            assert!(bisque_ui::plain::contrast(text, on) >= 4.5, "{theme:?}: {text:?} on {on:?}");
        }
    }
    assert!(ctx.fonts(|f| f.definitions().families[&egui::FontFamily::Proportional][0] == "Inter"), "Inter first");
}

#[test]
fn submenus_and_the_context_menu_work_in_the_gallery() {
    let mut u = user();
    go(&mut u, Page::Menus);
    u.tab_to("Insert");
    u.key(Key::Enter);
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Rectangle"));
    u.key(Key::End);
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Straight"));
    u.key(Key::Enter);
    u.settle();
    assert!(u.query_by_role(Role::Menu).is_none(), "every menu closed");
    assert_eq!(u.focused().as_deref(), Some("Insert"));
    assert!(u.state().log.iter().any(|l| l == "Insert > Shape > Arrow > Straight"), "{:?}", u.state().log);
    u.tab_to("Canvas");
    u.chord(egui::Modifiers::SHIFT, Key::F10);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Canvas"));
}

#[test]
fn the_gallery_menubar_moves_opens_and_chooses() {
    let mut u = user();
    go(&mut u, Page::Menus);
    u.tab_to("File");
    assert_eq!(u.get_by_role_and_label(Role::MenuBar, "Application").accesskit_node().label().as_deref(), Some("Application"));
    u.key(Key::ArrowDown);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("New"));
    u.key(Key::ArrowRight);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Undo"), "Right: the Edit menu");
    u.key(Key::Enter);
    u.settle();
    assert!(u.query_by_role(Role::Menu).is_none());
    assert_eq!(u.focused().as_deref(), Some("Edit"));
    assert!(u.state().log.iter().any(|l| l == "Edit > Undo"), "{:?}", u.state().log);
}

#[test]
fn text_is_crisp_no_subpixel_binning_and_whole_pixel_sizes_at_any_scale() {
    // GA14: at 100 %, 125 % and 150 % every text style is a whole number of physical pixels, and
    // neither theme bins glyphs at fractional offsets (both made text look soft).
    for ppp in [1.0f32, 1.25, 1.5, 1.75] {
        let mut h = Harness::builder()
            .with_size(egui::vec2(1180.0, 760.0))
            .with_pixels_per_point(ppp)
            .build_ui_state(|ui, g: &mut Gallery| g.ui(ui), Gallery::default());
        bisque_ui::install(&h.ctx);
        h.run_steps(3);
        let ctx = h.ctx.clone();
        assert_eq!(ctx.pixels_per_point(), ppp);
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            let style = ctx.style_of(theme);
            assert!(!style.visuals.text_options.subpixel_binning, "{ppp} {theme:?}: binning");
            assert!(style.visuals.text_options.font_hinting, "{ppp} {theme:?}: hinting");
            for (ts, font) in &style.text_styles {
                let physical = font.size * ppp;
                assert!((physical - physical.round()).abs() < 1e-3, "{ppp} {theme:?}: {ts:?} is {physical} px");
            }
        }
    }
}

/// A list low in the window, or in a card on a new line, keeps its height: it doesn't shrink to
/// what is left of the window there.
#[test]
fn lists_keep_their_height_wherever_they_are() {
    for (width, height) in [(1180.0, 760.0), (700.0, 760.0), (1180.0, 400.0)] {
        for (page, role) in [(Page::Grids, Role::Grid), (Page::ListBox, Role::ListBox), (Page::SearchList, Role::ListBox), (Page::Trees, Role::Tree)] {
            let h =
                Harness::builder().with_size(egui::vec2(width, height)).with_step_dt(0.05).build_ui_state(|ui, g: &mut Gallery| g.ui(ui), Gallery::default());
            let mut u = User::new(h);
            u.state_mut().page = Some(page);
            u.settle();
            for n in u.query_all_by_role(role) {
                let (name, rect) = (n.accesskit_node().label().unwrap_or_default(), n.rect());
                let expected = match name.as_str() {
                    "Files" | "Folder" | "Print" if page == Page::Grids => 28.0 * 7.0,
                    "Big grid" => 28.0 + 196.0,
                    "Rows" | "Big tree" | "Find a row" => 196.0,
                    // At least three rows.
                    _ => 84.0,
                };
                assert!(rect.height() >= expected - 0.5, "{width}x{height} {page:?} {name}: {} high, not {expected}", rect.height());
            }
        }
    }
}

/// Hovering and focusing a control changes how it looks, never where anything is.
#[test]
fn nothing_moves_when_a_control_is_hovered_or_focused() {
    let mut moved = Vec::new();
    for page in Page::ALL {
        // High enough that nothing scrolls into view.
        let h = Harness::builder().with_size(egui::vec2(1180.0, 2400.0)).with_step_dt(0.05).build_ui_state(|ui, g: &mut Gallery| g.ui(ui), Gallery::default());
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        u.settle();
        go(&mut u, page);
        let places = |u: &User<'_, Gallery>| {
            let nodes = u.query_all_by(|n| n.label().is_some() && n.role() != Role::Label);
            let place = |b: egui::accesskit::Rect| egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32));
            nodes
                .filter_map(|n| {
                    n.accesskit_node().bounding_box().map(|b| ((n.accesskit_node().id(), n.accesskit_node().label().unwrap_or_default()), place(b)))
                })
                .collect::<std::collections::HashMap<_, _>>()
        };
        let before = places(&u);
        // There Tab scrolls to the control, so only sizes have to stay.
        let scrolls = page == Page::ScrollAreas;
        let mut compare = |u: &User<'_, Gallery>, what: String| {
            for (key, now) in places(u) {
                if let Some(was) = before.get(&key).filter(|was| (!scrolls && (was.min - now.min).length() > 0.1) || (was.size() - now.size()).length() > 0.1) {
                    moved.push(format!("{page:?}, {what}: {:?} {was:?} -> {now:?}", key.1));
                }
            }
        };
        for _ in 0..before.len().min(60) {
            u.tab();
            let focused = u.focused();
            compare(&u, format!("focus on {focused:?}"));
        }
        let mut u2 = u;
        for ((_, name), rect) in before.iter().filter(|(_, r)| r.height() < 60.0) {
            u2.hover_at(rect.center());
            compare(&u2, format!("hover on {name:?}"));
        }
    }
    assert!(moved.is_empty(), "{} moves:\n{}", moved.len(), moved.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}

/// Tab, forwards and back: what has the focus is on the screen, on every page and in a low window.
#[test]
fn tab_brings_what_it_focuses_into_view() {
    let mut hidden = Vec::new();
    for (width, height) in [(1180.0, 760.0), (1180.0, 420.0), (700.0, 420.0)] {
        let h = Harness::builder().with_size(egui::vec2(width, height)).with_step_dt(0.05).build_ui_state(|ui, g: &mut Gallery| g.ui(ui), Gallery::default());
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        for page in Page::ALL {
            go(&mut u, page);
            for n in 0..80 {
                if n < 50 {
                    u.tab();
                } else {
                    u.shift_tab();
                }
                let Some(node) = u.query_by(|n| n.is_focused()) else { continue };
                // A list says where its current option is.
                let node = node.accesskit_node();
                let at = node.active_descendant().unwrap_or(node);
                let Some(b) = at.bounding_box() else { continue };
                let shown = (b.y1.min(f64::from(height)) - b.y0.max(0.0)).max(0.0);
                if shown < (b.y1 - b.y0).min(f64::from(height) * 0.5) - 0.5 {
                    hidden.push(format!("{width}x{height} {page:?} #{n} {:?} {:?}: {:.0}..{:.0}", at.role(), at.label(), b.y0, b.y1));
                }
            }
        }
    }
    assert!(hidden.is_empty(), "{} hidden:\n{}", hidden.len(), hidden.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

/// A section's heading is nearer to its own options than to those before it, also by default.
#[test]
fn a_heading_is_nearer_to_its_own_options() {
    fn heading_ink(ctx: &egui::Context, text: &str) -> Option<egui::Rect> {
        fn find(shape: &egui::Shape, text: &str) -> Option<egui::Rect> {
            match shape {
                egui::Shape::Text(t) if t.galley.text() == text => Some(t.visual_bounding_rect()),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, text)),
                _ => None,
            }
        }
        let layers: Vec<egui::LayerId> = ctx.memory(|m| m.layer_ids().collect());
        ctx.graphics(|g| layers.iter().filter_map(|l| g.get(*l)).flat_map(|l| l.all_entries()).find_map(|s| find(&s.shape, text)))
    }
    for page in [Page::ListBox, Page::Select, Page::Combobox] {
        let seen = std::rc::Rc::new(std::cell::Cell::new(None));
        let out = seen.clone();
        let scene = move |ui: &mut egui::Ui, g: &mut Gallery| {
            g.ui(ui);
            out.set(heading_ink(ui.ctx(), "Vegetables"));
        };
        let h = Harness::builder().with_size(egui::vec2(1180.0, 1400.0)).with_step_dt(0.05).build_ui_state(scene, Gallery::default());
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        go(&mut u, page);
        let name = match page {
            Page::Select => "Lunch",
            Page::Combobox => "Snack",
            _ => "Shopping",
        };
        u.tab_to(name);
        if page != Page::ListBox {
            u.key(Key::ArrowDown);
        }
        u.settle();
        let ink = seen.get().unwrap_or_else(|| panic!("{page:?}: no heading"));
        let across = f64::from(ink.center().x);
        let options = u.query_all_by_role(Role::ListBoxOption).filter_map(|n| n.accesskit_node().bounding_box());
        let options: Vec<_> = options.filter(|b| b.x0 < across && across < b.x1).collect();
        let above = options.iter().filter(|b| b.y1 <= f64::from(ink.center().y)).map(|b| f64::from(ink.top()) - b.y1).fold(f64::MAX, f64::min);
        let below = options.iter().filter(|b| b.y0 >= f64::from(ink.center().y)).map(|b| b.y0 - f64::from(ink.bottom())).fold(f64::MAX, f64::min);
        eprintln!("{page:?}: {above:.1} above, {below:.1} below");
        assert!(above > below + 2.0 && below < 12.0, "{page:?}: {above} above, {below} below");
    }
}

/// Something that takes a press, enabled and on the screen.
struct Target {
    layer: egui::LayerId,
    role: Option<Role>,
    name: String,
    /// All of it that can be pressed, also where something else lies on top.
    rect: egui::Rect,
    /// What lies on top of it and takes the press there.
    on_top: Vec<egui::Rect>,
}

impl Target {
    /// Does a square of 24 points fit where a press reaches it?
    fn is_large(&self) -> bool {
        let square = |x: f32, y: f32| egui::Rect::from_min_size(egui::pos2(x, y), egui::Vec2::splat(24.0));
        // One that fits can be pushed left and up against an edge.
        let xs = || self.on_top.iter().map(|r| r.right()).chain([self.rect.left()]);
        let ys = || self.on_top.iter().map(|r| r.bottom()).chain([self.rect.top()]);
        xs().flat_map(|x| ys().map(move |y| square(x, y))).any(|s| {
            // Sizes are sums of fractions of a point.
            self.rect.expand(0.01).contains_rect(s) && !self.on_top.iter().any(|r| r.shrink(0.01).intersects(s))
        })
    }

    /// The spacing exception: the 24-point circle on the centre of its box meets no other target,
    /// and no circle of another target that is too small. A tag counts for the cross in it.
    fn has_room(&self, all: &[Target]) -> bool {
        let at = self.rect.center();
        !all.iter().any(|o| !std::ptr::eq(o, self) && (o.rect.distance_to_pos(at) < 12.0 || (!o.is_large() && o.rect.center().distance(at) < 24.0)))
    }
}

/// Every pointer target, from the rectangles egui tests a press against: the accessibility tree
/// has what is drawn, leaves out parts such as a scroll bar, and doesn't say what is on top.
fn targets(u: &mut User<'_, Gallery>) -> Vec<Target> {
    let ctx = u.harness().ctx.clone();
    let mut nodes = std::collections::HashMap::new();
    for n in u.query_all_by(|_| true) {
        let n = n.accesskit_node();
        let scrolls = [Role::ScrollView, Role::ListBox, Role::Tree, Role::Grid, Role::Menu];
        let scrolled = std::iter::successors(n.parent(), |p| p.parent()).any(|p| scrolls.contains(&p.role()));
        nodes.insert(n.locate().0, (n.role(), n.label().unwrap_or_default(), scrolled));
    }
    let widgets = ctx.viewport(|v| v.prev_pass.widgets.clone());
    let mut all = Vec::new();
    for (layer, widgets) in widgets.layers() {
        let node = |w: &egui::WidgetRect| nodes.get(&w.id.accesskit_id());
        let role = |w: &egui::WidgetRect| node(w).map(|n| n.0);
        let pressable = |w: &&egui::WidgetRect| w.enabled && (w.sense.senses_click() || w.sense.senses_drag()) && w.interact_rect.is_positive();
        // The surface of a popup takes presses for what is under it, and does nothing itself.
        let surface = layer.id.with("move");
        let widgets: Vec<_> = widgets.iter().filter(pressable).filter(|w| w.id != surface).collect();
        for (i, w) in widgets.iter().enumerate() {
            // Not targets of their own:
            match role(w) {
                // text that can be selected;
                Some(Role::Label) => continue,
                // a scrolling region: a press only gives it the focus;
                Some(Role::ScrollView) => continue,
                // a slider's thumb: WCAG counts a slider as one target (note 1), here its track;
                Some(Role::Slider) => continue,
                // the bars egui draws (WCAG: "user agent control"), unlike those of a `ScrollArea`.
                Some(Role::ScrollBar) => continue,
                Some(Role::Splitter) if node(w).is_some_and(|n| n.1 == "Resize panel") => continue,
                _ => {}
            }
            let above = widgets[i + 1..].iter().filter(|o| o.interact_rect.intersects(w.interact_rect));
            // A cell being edited: the field in it is the target. A press beside the field leaves it,
            // as one anywhere else does.
            if role(w) == Some(Role::GridCell) && above.clone().any(|o| role(o) == Some(Role::SpinButton)) {
                continue;
            }
            let (name, scrolled) = match node(w) {
                Some((_, name, scrolled)) => (name.clone(), *scrolled),
                None => (above.clone().find_map(|o| node(o).map(|n| format!("around {:?}", n.1))).unwrap_or_default(), false),
            };
            all.push(Target {
                layer: *layer,
                role: role(w),
                name,
                // A row at the edge of a list is cut off only until it is scrolled into view.
                rect: if scrolled { w.rect } else { w.interact_rect },
                on_top: above.filter(|o| role(o) != Some(Role::Slider)).map(|o| o.interact_rect).collect(),
            });
        }
    }
    all
}

#[test]
fn the_target_check_measures_as_wcag_words_it() {
    let layer = egui::LayerId::background();
    let target = |x: f32, y: f32, w: f32, h: f32, on_top: &[egui::Rect]| {
        let rect = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, h));
        Target { layer, role: Some(Role::Button), name: String::new(), rect, on_top: on_top.to_vec() }
    };
    assert!(target(0.0, 0.0, 24.0, 24.0, &[]).is_large());
    assert!(!target(0.0, 0.0, 23.0, 40.0, &[]).is_large());
    // What lies on top takes its part: 24 are left beside the first, 20 beside the second.
    let on_top = |w: f32| [egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, 24.0))];
    assert!(target(0.0, 0.0, 44.0, 24.0, &on_top(20.0)).is_large());
    assert!(!target(0.0, 0.0, 44.0, 24.0, &on_top(24.0)).is_large());
    // Two of 16: their circles touch at 24 from centre to centre, and meet below that.
    let room = |others: &[Target]| others[0].has_room(others);
    assert!(room(&[target(0.0, 0.0, 16.0, 16.0, &[]), target(24.0, 0.0, 16.0, 16.0, &[])]));
    assert!(!room(&[target(0.0, 0.0, 16.0, 16.0, &[]), target(23.0, 0.0, 16.0, 16.0, &[])]));
    // Beside a large one: 12 from the centre to its edge.
    assert!(room(&[target(0.0, 0.0, 16.0, 16.0, &[]), target(20.0, 0.0, 30.0, 30.0, &[])]));
    assert!(!room(&[target(0.0, 0.0, 16.0, 16.0, &[]), target(19.0, 0.0, 30.0, 30.0, &[])]));
}

/// A press beside the mark counts too, and one on the middle of a stepper's sign.
#[test]
fn a_press_near_a_small_mark_is_a_press_on_it() {
    let mut u = user();
    go(&mut u, Page::Tags);
    let cross = u.rect("Remove Cat").center();
    u.click_at(cross + egui::vec2(-11.0, 11.0));
    assert!(u.exists("Removed Cat"));
    let mut u = user_sized(700.0);
    go(&mut u, Page::NumberField);
    let plus = u.rect("Increase Quantity").center();
    u.click_at(plus);
    assert!(u.exists("Quantity: 2"));
}

/// WCAG 2.2, 2.5.8: a target is at least 24 by 24 points, or has room around it. On every page,
/// with what opens from it.
#[test]
fn every_target_is_large_enough_to_press() {
    #[derive(Default)]
    struct Report {
        checked: std::collections::BTreeSet<String>,
        problems: std::collections::BTreeSet<String>,
    }
    impl Report {
        /// The page itself, or only what is open over it.
        fn check(&mut self, u: &mut User<'_, Gallery>, page: Page, over: bool) {
            let all = targets(u);
            for t in all.iter().filter(|t| (t.layer.order != egui::Order::Background) == over) {
                let what = format!("{page:?}: {:?} {:?}", t.role, t.name);
                if !t.is_large() && !t.has_room(&all) {
                    self.problems.insert(format!("{what}: {:.1} by {:.1} at {:.0?}", t.rect.width(), t.rect.height(), t.rect.min));
                }
                self.checked.insert(what);
            }
        }
    }
    type Seen = std::collections::HashSet<egui::accesskit::NodeId>;
    /// What opens a popup and wasn't seen before.
    fn openers(u: &User<'_, Gallery>, seen: &mut Seen) -> Vec<(egui::accesskit::NodeId, Pos2)> {
        let closed = u.query_all_by(|n| n.has_popup().is_some() && n.data().is_expanded() == Some(false) && !n.is_disabled());
        let fresh = closed.filter(|n| seen.insert(n.accesskit_node().locate().0));
        fresh.map(|n| (n.accesskit_node().locate().0, n.rect().center())).collect()
    }
    /// How many layers with targets are over the page.
    fn layers(u: &mut User<'_, Gallery>) -> usize {
        let over = |t: Target| (t.layer.order != egui::Order::Background).then_some(t.layer);
        targets(u).into_iter().filter_map(over).collect::<std::collections::HashSet<_>>().len()
    }
    fn expanded(u: &User<'_, Gallery>) -> Vec<Option<String>> {
        u.query_all_by(|n| n.data().is_expanded() == Some(true)).map(|n| n.accesskit_node().label()).collect()
    }
    /// Opens every popup not seen yet, and what opens from it.
    fn open(u: &mut User<'_, Gallery>, page: Page, report: &mut Report, seen: &mut Seen) {
        let on_page = layers(u) == 0;
        for (id, at) in openers(u, seen) {
            u.click_at(at);
            let closed = |u: &User<'_, Gallery>| u.query_by(|n| n.locate().0 == id && n.data().is_expanded() != Some(true)).map(|n| n.accesskit_node().label());
            if closed(u).is_some() {
                // A combobox's field.
                u.key(Key::ArrowDown);
            }
            u.frames(4);
            if let Some(name) = closed(u) {
                let now = u.query_by(|n| n.locate().0 == id).map(|n| n.rect());
                panic!("{page:?}: {name:?} at {now:?} didn't open. Clicked at {at:?}, focus on {:?}, open: {:?}", u.focused(), expanded(u));
            }
            report.check(u, page, true);
            open(u, page, report, seen);
            if on_page {
                close(u);
            }
        }
    }
    fn close(u: &mut User<'_, Gallery>) {
        for _ in 0..4 {
            u.key(Key::Escape);
        }
        u.hover_at(egui::pos2(2.0, 2.0));
        u.frames(4);
    }
    /// What doesn't open with a click.
    fn open_others(u: &mut User<'_, Gallery>, page: Page, report: &mut Report, seen: &mut Seen) {
        match page {
            Page::ScrollAreas => {
                // Bars that show while pointed at, and while scrolling.
                u.hover("Map");
                report.check(u, page, false);
                let at = u.rect("Actions list").center();
                u.wheel_at(at, egui::vec2(0.0, -40.0));
                return report.check(u, page, false);
            }
            Page::Grids => {
                u.tab_to("Print");
                u.key(Key::ArrowRight);
                u.key(Key::F2);
                assert_eq!(u.focused().as_deref(), Some("Copies of budget.xlsx"));
                return report.check(u, page, false);
            }
            Page::Select => {
                // With a choice it has a button that clears it.
                u.tab_to("Smoothie");
                u.key(Key::ArrowRight);
                assert!(u.exists("Clear"));
                return report.check(u, page, false);
            }
            Page::Tooltips => u.tab_to("Ada Lovelace"),
            Page::Toasts => ["Five at once", "With Undo (stays)"].into_iter().for_each(|name| u.click(name)),
            Page::Menus => u.right_click("Canvas"),
            _ => return,
        }
        // A hover card waits before it opens.
        u.frames(12);
        assert!(layers(u) > 0, "{page:?}: nothing opened");
        report.check(u, page, true);
        open(u, page, report, seen);
    }
    let mut report = Report::default();
    // High enough that nothing on a page is cut off.
    for (width, locale) in [(1180.0, "English"), (700.0, "English"), (1180.0, "English, right-to-left")] {
        for page in Page::ALL {
            let h =
                Harness::builder().with_size(egui::vec2(width, 3000.0)).with_step_dt(0.05).build_ui_state(|ui, g: &mut Gallery| g.ui(ui), Gallery::default());
            bisque_ui::install(&h.ctx);
            // The other tests lint these pages.
            let mut u = User::new(h).unchecked();
            u.settle();
            u.click(locale);
            go(&mut u, page);
            report.check(&mut u, page, false);
            // Every disclosure open, one after the other: they move what is below them.
            let disclosures = |u: &User<'_, Gallery>| -> Vec<Pos2> {
                u.query_all_by(|n| n.role() == Role::Button && n.data().is_expanded().is_some() && n.has_popup().is_none()).map(|n| n.rect().center()).collect()
            };
            for i in 0..disclosures(&u).len() {
                let at = disclosures(&u)[i];
                u.click_at(at);
                report.check(&mut u, page, false);
                // The button of a combobox opens its list, which would be over what comes next.
                if layers(&mut u) > 0 {
                    close(&mut u);
                }
            }
            if locale == "English" && width > 1000.0 {
                let mut seen = Seen::new();
                open(&mut u, page, &mut report, &mut seen);
                open_others(&mut u, page, &mut report, &mut seen);
            }
        }
    }
    let Report { checked, problems } = report;
    let list = |all: std::collections::BTreeSet<String>| all.into_iter().collect::<Vec<_>>().join("\n");
    assert!(checked.len() > 800, "only {} found: is everything still opened?", checked.len());
    assert!(problems.is_empty(), "{} too small:\n{}", problems.len(), list(problems));
}

/// What is chosen, ticked and open, of everything that is there, and what was reported.
fn standing(u: &User<'_, Gallery>) -> (Vec<String>, Vec<String>) {
    let roles = [
        Role::Button,
        Role::CheckBox,
        Role::Switch,
        Role::RadioButton,
        Role::Tab,
        Role::Link,
        Role::ComboBox,
        Role::ListBoxOption,
        Role::TreeItem,
        Role::Row,
        Role::GridCell,
        Role::MenuItem,
        Role::Menu,
        Role::Dialog,
        Role::AlertDialog,
    ];
    let mut all = Vec::new();
    for role in roles {
        for n in u.query_all_by_role(role) {
            let n = n.accesskit_node();
            let open = n.data().is_expanded();
            if n.is_selected() == Some(true) || n.toggled().is_some_and(|t| t != egui::accesskit::Toggled::False) || open == Some(true) {
                all.push(format!("{role:?} {:?} {:?}", n.label(), n.value()));
            }
            if matches!(role, Role::Menu | Role::Dialog | Role::AlertDialog) {
                all.push(format!("{role:?} {:?} is open", n.label()));
            }
        }
    }
    (all, u.state().log.iter().cloned().collect())
}

/// A page is scrolled by finger from wherever the finger is. What is under it goes along with it, and must not
/// take that for a press.
#[test]
fn a_finger_that_scrolls_presses_nothing_on_any_page() {
    let roles = [Role::Button, Role::CheckBox, Role::Switch, Role::RadioButton, Role::Tab, Role::Link, Role::ComboBox, Role::MenuItem];
    let mut wrong = Vec::new();
    let mut scrolled = 0;
    for page in Page::ALL {
        // A new gallery for each, low enough that most pages scroll.
        let h = Harness::builder().with_size(egui::vec2(1180.0, 420.0)).with_step_dt(0.05).build_ui_state(|ui, g: &mut Gallery| g.ui(ui), Gallery::default());
        bisque_ui::install(&h.ctx);
        let mut u = User::new(h);
        go(&mut u, page);
        let (left, right) = (u.rect(Page::Buttons.title()).right(), u.rect("Events").left());
        for role in roles {
            let here = |n: &egui_kittest::Node<'_>| {
                let r = n.rect();
                r.left() > left && r.right() < right && r.center().y > 120.0 && r.center().y < 400.0 && !n.accesskit_node().is_disabled()
            };
            let found = u.query_all_by_role(role).rfind(here).map(|n| (n.accesskit_node().label(), n.rect().center()));
            let Some((name, from)) = found else { continue };
            let before = standing(&u);
            u.touch_down(from);
            for by in [6.0, 12.0, 18.0, 24.0] {
                u.touch_move(from - egui::vec2(0.0, by));
            }
            u.touch_up(from - egui::vec2(0.0, 24.0));
            u.settle();
            let after = standing(&u);
            // Where nothing scrolls, a finger that is still on the button presses it.
            let moved = u.query_all_by_role(role).any(|n| n.accesskit_node().label() == name && (n.rect().center().y - from.y).abs() > 8.0);
            if !moved {
                continue;
            }
            scrolled += 1;
            if after != before {
                let new = |a: &[String], b: &[String]| a.iter().filter(|x| !b.contains(x)).cloned().collect::<Vec<_>>();
                wrong.push(format!("{page:?}: {role:?} {name:?}: {:?} {:?}", new(&after.0, &before.0), new(&after.1, &before.1)));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(scrolled > 40, "only {scrolled} were tried");
}
