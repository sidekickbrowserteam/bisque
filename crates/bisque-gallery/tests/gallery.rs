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
        assert_eq!(u.query_all_by_role(Role::TabPanel).count(), 1 + usize::from(page == Page::Tabs) * 3, "{page:?}: one page panel (plus the Tabs demos)");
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
                    let r = n.rect();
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
        assert_eq!(style.visuals.selection.bg_fill, egui::Color32::from_rgb(99, 102, 241), "{theme:?}: the accent");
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
        for (page, role) in [(Page::Grids, Role::Grid), (Page::ListBox, Role::ListBox), (Page::Trees, Role::Tree)] {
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
                    "Rows" | "Big tree" => 196.0,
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
