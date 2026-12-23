//! Grid: selecting ranges and everything, where the focus goes when rows and columns come and go,
//! typing, controls in cells, column widths. Ported from React Spectrum (`TableTests.js`,
//! `TableSizing.test.tsx`), React Aria (`Table.test.js`, `GridList.test.js`) and the APG data grids.

use std::collections::BTreeSet;

use bisque_test::User;
use bisque_ui::core::locale::Direction;
use bisque_ui::{Button, Collection, Column, Grid, Item, Locale, MenuButton, Overlay, Selection, Sort};
use egui::accesskit::Role;
use egui::{vec2, Event, Key, Modifiers, PointerButton};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

type U = User<'static, S>;

struct S {
    /// The keys of the rows; every multiple of `off` can't be used.
    rows: Vec<usize>,
    off: usize,
    columns: Vec<Column>,
    /// One row at most, in `one`.
    single: bool,
    one: Option<usize>,
    replace: bool,
    disallow_empty: bool,
    actions: bool,
    rtl: bool,
    dialog: bool,
    open: bool,
    /// The second column holds a text field, the third a menu button.
    controls: bool,
    typed: String,
    sort: Option<Sort>,
    many: Selection<usize>,
    log: Vec<String>,
    width: f32,
    height: f32,
    hovered: usize,
}

impl Default for S {
    fn default() -> Self {
        let columns = ["Name", "Job", "Age"].map(Column::new).to_vec();
        S {
            rows: (1..=9).collect(),
            off: usize::MAX,
            columns,
            single: false,
            one: None,
            replace: false,
            disallow_empty: false,
            actions: false,
            rtl: false,
            dialog: false,
            open: true,
            controls: false,
            typed: String::new(),
            sort: None,
            many: Selection::new(),
            log: Vec::new(),
            width: 580.0,
            height: 320.0,
            hovered: 0,
        }
    }
}

fn name(key: usize) -> String {
    const NAMES: [&str; 9] = ["Ada", "Anna", "Abel", "Ben", "Cleo", "Dan", "Eve", "Finn", "Gus"];
    NAMES.get(key.wrapping_sub(1)).map_or_else(|| format!("Row {key}"), |n| (*n).to_owned())
}

fn grid(ui: &mut egui::Ui, s: &mut S) {
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let rows = Collection::new(s.rows.iter().map(|&k| Item::new(k, name(k)).disabled(k % s.off == 0)).collect());
    s.hovered = 0;
    let S { columns, single, one, replace, disallow_empty, actions, controls, typed, sort, many, log, height, hovered, .. } = s;
    let grid = if *single { Grid::single("People", columns, &rows, one) } else { Grid::multiple("People", columns, &rows, many) };
    let grid = grid.sort(sort).disallow_empty(*disallow_empty).actions(*actions).follow_focus(*replace);
    let out = grid.row_height(24.0).max_height(*height).show(
        ui,
        |ui, h| {
            ui.label(h.label);
        },
        |ui, c| {
            *hovered += usize::from(c.hovered);
            match (*controls, c.column) {
                (true, 1) => {
                    if c.edit() {
                        let id = ui.make_persistent_id(("note", c.row.key));
                        ui.add(egui::TextEdit::singleline(typed).id(id).desired_width(80.0));
                        ui.ctx().accesskit_node_builder(id, |n| n.set_label(format!("Note on {}", c.row.label)));
                    }
                    c.name("Note");
                }
                (true, 2) => {
                    c.name("More");
                    let label = format!("More for {}", c.row.label);
                    MenuButton::new(&label).show(
                        ui,
                        |ui, _| drop(ui.label("More")),
                        |ui, m| {
                            for what in ["Copy", "Drop"] {
                                if m.item(ui, what, false, |ui, _| ui.label(what)).chosen.is_some() {
                                    log.push(what.into());
                                }
                            }
                        },
                    );
                }
                (_, 0) => drop(c.text(ui, c.row.label.clone())),
                (_, n) => drop(c.text(ui, format!("{} {n}", c.row.label))),
            }
        },
    );
    if out.changed.is_some() {
        log.push("changed".into());
    }
    if let Some((k, _)) = out.action {
        log.push(format!("action {k}"));
    }
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    ui.set_max_width(s.width);
    if s.dialog {
        let mut open = s.open;
        Overlay::dialog(egui::Id::unique("staff"), &mut open).label("Staff").show(ui.ctx(), |ui, _| {
            ui.set_max_width(s.width);
            grid(ui, s);
        });
        s.open = open;
    } else {
        grid(ui, s);
    }
}

fn user(f: impl FnOnce(&mut S)) -> U {
    let mut s = S::default();
    f(&mut s);
    let h = Harness::builder().with_size(vec2(600.0, 420.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn on_grid(f: impl FnOnce(&mut S)) -> U {
    let mut u = user(f);
    u.tab_to("People");
    u
}

fn at(u: &U) -> String {
    u.get_by_role(Role::Grid).accesskit_node().active_descendant().and_then(|n| n.label()).unwrap_or_default()
}

/// The selected rows, as the rows say.
fn chosen(u: &U) -> BTreeSet<usize> {
    let selected = |n: &egui_kittest::Node<'_>| n.accesskit_node().data().is_selected() == Some(true);
    let names: Vec<_> = u.query_all_by_role(Role::Row).filter(selected).filter_map(|n| n.accesskit_node().label()).collect();
    u.state().rows.iter().copied().filter(|k| names.contains(&name(*k))).collect()
}

/// The selected rows by the value, also those out of view.
fn chosen_all(u: &U) -> BTreeSet<usize> {
    let s = u.state();
    let rows = Collection::new(s.rows.iter().map(|&k| Item::new(k, name(k))).collect());
    s.many.keys_in_order(&rows, &bisque_ui::core::SelectionConfig::MULTIPLE).copied().collect()
}

fn set(keys: impl IntoIterator<Item = usize>) -> BTreeSet<usize> {
    keys.into_iter().collect()
}

fn click(u: &mut U, what: &str, modifiers: Modifiers) {
    let pos = u.get_by_role_and_label(Role::GridCell, what).rect().center();
    u.hover_at(pos);
    for pressed in [true, false] {
        u.harness().event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers });
        u.harness().step();
    }
    u.settle();
}

const SHIFT: Modifiers = Modifiers::SHIFT;
const CTRL_SHIFT: Modifiers = Modifiers { shift: true, ..Modifiers::COMMAND };

// --- selecting --------------------------------------------------------------------------------

#[test]
fn spectrum_a_range_by_the_pointer_starts_at_the_last_click_and_skips_disabled_rows() {
    let mut u = user(|s| s.off = 4);
    click(&mut u, "Anna 1", Modifiers::NONE);
    click(&mut u, "Eve 2", SHIFT);
    assert_eq!(chosen(&u), set([2, 3, 5, 6, 7]));
    // The other way from the same row.
    click(&mut u, "Ada", SHIFT);
    assert_eq!(chosen(&u), set([1, 2]));
}

#[test]
fn spectrum_shift_and_the_keys_extend_the_selection() {
    let start = || {
        let mut u = on_grid(|_| {});
        for _ in 0..4 {
            u.key(Key::ArrowDown);
        }
        u.key(Key::Space);
        assert_eq!(chosen(&u), set([5]));
        u
    };
    let mut u = start();
    u.chord(SHIFT, Key::ArrowDown);
    u.chord(SHIFT, Key::ArrowDown);
    assert_eq!(chosen(&u), set(5..=7));
    for _ in 0..3 {
        u.chord(SHIFT, Key::ArrowUp);
    }
    assert_eq!(chosen(&u), set(4..=5));
    let mut u = start();
    u.chord(CTRL_SHIFT, Key::End);
    assert_eq!(chosen(&u), set(5..=9));
    u.chord(CTRL_SHIFT, Key::Home);
    assert_eq!(chosen(&u), set(1..=5));
}

#[test]
fn spectrum_everything_is_selected_and_cleared() {
    let mut u = on_grid(|s| s.off = 4);
    u.chord(Modifiers::COMMAND, Key::A);
    assert_eq!(chosen(&u), set([1, 2, 3, 5, 6, 7, 9]));
    // One less, by a click.
    click(&mut u, "Anna", Modifiers::NONE);
    assert_eq!(chosen(&u), set([1, 3, 5, 6, 7, 9]));
    u.key(Key::Escape);
    assert_eq!(chosen(&u), set([]));
    let said = u.state().log.len();
    u.key(Key::Escape);
    assert_eq!(u.state().log.len(), said, "nothing to clear: nothing changed");
}

#[test]
fn react_aria_escape_closes_the_dialog_when_there_is_nothing_to_clear() {
    // The selection can't be emptied.
    let mut u = on_grid(|s| (s.dialog, s.disallow_empty) = (true, true));
    u.key(Key::Space);
    assert_eq!(chosen(&u), set([1]));
    u.key(Key::Escape);
    assert!(!u.state().open);
    // It can: first it is cleared, then the dialog closes.
    let mut u = on_grid(|s| s.dialog = true);
    u.key(Key::Space);
    u.key(Key::Escape);
    assert!(u.state().open && chosen(&u).is_empty());
    u.key(Key::Escape);
    assert!(!u.state().open);
}

#[test]
fn spectrum_replacing_a_click_selects_one_row_and_with_ctrl_adds_it() {
    let mut u = user(|s| s.replace = true);
    click(&mut u, "Ada", Modifiers::NONE);
    click(&mut u, "Dan", Modifiers::NONE);
    assert_eq!(chosen(&u), set([6]));
    click(&mut u, "Eve", Modifiers::COMMAND);
    assert_eq!(chosen(&u), set([6, 7]));
    // The keys: moving selects; Ctrl moves without, and Ctrl+Space adds.
    u.key(Key::ArrowUp);
    assert_eq!(chosen(&u), set([6]));
    u.chord(Modifiers::COMMAND, Key::ArrowUp);
    u.chord(Modifiers::COMMAND, Key::ArrowUp);
    assert_eq!(chosen(&u), set([6]));
    u.chord(Modifiers::COMMAND, Key::Space);
    assert_eq!(chosen(&u), set([4, 6]));
}

#[test]
fn a_press_outside_the_rows_selects_nothing() {
    let mut u = user(|_| {});
    click(&mut u, "Ada", Modifiers::NONE);
    u.click("After");
    assert_eq!(chosen(&u), set([1]));
}

#[test]
fn spectrum_shift_and_the_page_keys_extend_the_selection() {
    let mut u = on_grid(|s| (s.rows, s.height) = ((1..=60).collect(), 240.0));
    u.key(Key::Space);
    u.chord(SHIFT, Key::PageDown);
    let far = chosen_all(&u);
    assert!(far.len() > 5 && far == set(1..=far.len()), "{far:?}");
    u.chord(SHIFT, Key::PageDown);
    assert!(chosen_all(&u).len() > far.len());
    u.chord(SHIFT, Key::PageUp);
    assert_eq!(chosen_all(&u), far);
    // Back past the start, it is the other way round.
    u.chord(CTRL_SHIFT, Key::Home);
    assert_eq!(chosen_all(&u), set([1]));
}

#[test]
fn spectrum_a_click_with_shift_after_selecting_everything() {
    let mut u = on_grid(|_| {});
    u.chord(Modifiers::COMMAND, Key::A);
    click(&mut u, "Ben", SHIFT);
    let now = chosen(&u);
    assert!(now.contains(&4) && now.len() < 9, "a range, no longer everything: {now:?}");
}

#[test]
fn spectrum_rows_with_an_action_run_it_by_double_click_tap_and_enter() {
    let mut u = user(|s| (s.replace, s.actions, s.off) = (true, true, 4));
    click(&mut u, "Ada", Modifiers::NONE);
    assert_eq!((u.state().log.clone(), chosen(&u)), (vec!["changed".to_owned()], set([1])));
    u.frames(60);
    u.state_mut().log.clear();
    let to = u.get_by_role_and_label(Role::GridCell, "Dan").rect().center();
    u.click_at(to);
    u.click_at(to);
    assert_eq!(u.state().log, ["changed", "action 6"]);
    u.state_mut().log.clear();
    u.key(Key::Enter);
    assert_eq!(u.state().log, ["action 6"]);
    // One that can't be used has none.
    u.state_mut().log.clear();
    u.frames(60);
    let to = u.get_by_role_and_label(Role::GridCell, "Ben").rect().center();
    u.click_at(to);
    u.click_at(to);
    u.tap_at(to);
    assert!(u.state().log.is_empty(), "{:?}", u.state().log);
}

#[test]
fn react_aria_ctrl_a_does_nothing_when_one_row_can_be_chosen() {
    let mut u = on_grid(|s| s.single = true);
    u.chord(Modifiers::COMMAND, Key::A);
    assert_eq!((u.state().one, u.state().log.len()), (None, 0));
}

#[test]
fn react_aria_only_one_row_is_chosen_at_a_time() {
    let mut u = user(|s| s.single = true);
    for (name, key) in [("Ada", 1), ("Dan", 6), ("Eve", 7)] {
        click(&mut u, name, Modifiers::NONE);
        assert_eq!((u.state().one, chosen(&u)), (Some(key), set([key])));
    }
    click(&mut u, "Ada", SHIFT);
    assert_eq!(chosen(&u), set([1]));
}

#[test]
fn react_aria_choosing_the_chosen_row_again_changes_nothing() {
    let mut u = on_grid(|s| s.replace = true);
    click(&mut u, "Ada", Modifiers::NONE);
    u.state_mut().log.clear();
    u.key(Key::Space);
    u.key(Key::Enter);
    u.frames(60);
    click(&mut u, "Ada", Modifiers::NONE);
    assert_eq!((u.state().log.len(), chosen(&u)), (0, set([1])));
}

#[test]
fn spectrum_taps_toggle_rows() {
    let mut u = user(|_| {});
    for (name, expected) in [("Ada", set([1])), ("Dan", set([1, 6])), ("Ada", set([6]))] {
        let to = u.get_by_role_and_label(Role::GridCell, name).rect().center();
        u.tap_at(to);
        assert_eq!(chosen(&u), expected);
    }
}

// --- rows and columns come and go ---------------------------------------------------------------

#[test]
fn spectrum_the_row_below_takes_over_from_one_that_goes_else_the_one_above() {
    let mut u = on_grid(|_| {});
    u.key(Key::ArrowDown);
    u.key(Key::ArrowRight);
    assert_eq!(at(&u), "Anna 1");
    u.state_mut().rows.remove(1);
    u.settle();
    assert_eq!((at(&u).as_str(), u.focused().as_deref()), ("Abel 1", Some("People")));
    u.chord(Modifiers::COMMAND, Key::End);
    assert_eq!(at(&u), "Gus 2");
    u.state_mut().rows.truncate(5);
    u.settle();
    assert_eq!(at(&u), "Dan 2", "several at the end went at once");
    // Its row and its column.
    u.state_mut().rows.pop();
    u.state_mut().columns.pop();
    u.settle();
    assert_eq!(at(&u), "Cleo 1");
    u.key(Key::ArrowUp);
    assert_eq!(at(&u), "Ben 1");
}

#[test]
fn spectrum_columns_come_and_go() {
    let mut u = on_grid(|_| {});
    u.key(Key::End);
    assert_eq!(at(&u), "Ada 2");
    u.state_mut().columns.truncate(1);
    u.settle();
    assert_eq!(at(&u), "Ada");
    let name = u.get_by_role_and_label(Role::GridCell, "Ada").rect();
    u.state_mut().columns = ["Name", "Job", "Age", "Town"].map(Column::new).to_vec();
    u.settle();
    assert_eq!((at(&u).as_str(), u.query_all_by_role(Role::ColumnHeader).count()), ("Ada", 4));
    let now = u.get_by_role_and_label(Role::GridCell, "Ada").rect();
    assert!((now.width() - name.width() / 4.0).abs() < 1.0, "{name:?} {now:?}");
    u.key(Key::End);
    assert_eq!(at(&u), "Ada 3");
}

#[test]
fn spectrum_an_empty_grid_keeps_the_focus_and_works_again_with_rows() {
    let mut u = on_grid(|s| s.columns = vec![Column::new("Name").sortable(true), Column::new("Job")]);
    u.key(Key::ArrowDown);
    let rows = std::mem::take(&mut u.state_mut().rows);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("People"));
    for key in [Key::ArrowDown, Key::ArrowRight, Key::PageDown, Key::End, Key::Space, Key::Enter, Key::ArrowUp, Key::A] {
        u.key(key);
        u.chord(Modifiers::COMMAND, key);
        u.chord(SHIFT, key);
    }
    u.type_text("a");
    assert!(chosen(&u).is_empty());
    assert_eq!(u.focused().as_deref(), Some("People"));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("People"));
    u.state_mut().rows = rows;
    u.settle();
    u.chord(Modifiers::COMMAND, Key::Home);
    assert_eq!(at(&u), "Ada");
    u.key(Key::ArrowDown);
    assert_eq!(at(&u), "Anna");
}

#[test]
fn react_aria_rows_that_come_after_the_focus_left_do_not_take_it() {
    let mut u = user(|s| s.rows.clear());
    u.tab_to("After");
    u.state_mut().rows = vec![1, 2];
    u.settle();
    assert_eq!((u.focused().as_deref(), at(&u).as_str()), (Some("After"), ""));
}

#[test]
fn spectrum_tab_leaves_from_any_row_and_comes_back_to_the_same_cell() {
    let mut u = on_grid(|_| {});
    for key in [Key::ArrowDown, Key::ArrowDown, Key::ArrowRight] {
        u.key(key);
    }
    assert_eq!(at(&u), "Abel 1");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.shift_tab();
    assert_eq!(at(&u), "Abel 1");
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Before"));
    u.tab();
    assert_eq!(at(&u), "Abel 1");
}

#[test]
fn react_aria_the_last_usable_row_that_goes_leaves_the_focus_on_the_grid() {
    let mut u = on_grid(|s| (s.rows, s.off) = (vec![1, 4], 4));
    assert_eq!(at(&u), "Ada");
    u.state_mut().rows.remove(0);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("People"));
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    assert!(chosen(&u).is_empty());
}

#[test]
fn spectrum_a_row_disabled_while_it_is_current_can_be_left() {
    let mut u = on_grid(|_| {});
    for _ in 0..3 {
        u.key(Key::ArrowDown);
    }
    assert_eq!(at(&u), "Ben");
    u.state_mut().off = 4;
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("People"));
    u.key(Key::Space);
    assert!(!chosen(&u).contains(&4));
    u.key(Key::ArrowDown);
    assert!(["Cleo", "Dan"].contains(&at(&u).as_str()), "{}", at(&u));
}

#[test]
fn spectrum_rows_added_above_keep_the_current_cell_in_view() {
    let mut u = on_grid(|s| (s.rows, s.height) = ((100..200).collect(), 240.0));
    for _ in 0..4 {
        u.key(Key::PageDown);
    }
    let was = at(&u);
    u.state_mut().rows = (50..200).collect();
    u.settle();
    assert_eq!(at(&u), was);
    u.key(Key::ArrowDown);
    let grid = u.get_by_role(Role::Grid).rect();
    let now = at(&u);
    let cell = u.get_by_role_and_label(Role::GridCell, &now).rect();
    assert!(cell.top() >= grid.top() && cell.bottom() <= grid.bottom() + 0.5, "{now}: {cell:?} in {grid:?}");
}

// --- typing -----------------------------------------------------------------------------------

#[test]
fn react_aria_typing_repeats_wraps_and_starts_over_after_a_pause() {
    let mut u = on_grid(|_| {});
    u.key(Key::ArrowRight);
    for expected in ["Anna 1", "Abel 1", "Ada 1"] {
        u.type_text("a");
        assert_eq!(at(&u), expected, "the same letter goes on, and round");
    }
    u.frames(70);
    u.type_text("ab");
    assert_eq!(at(&u), "Abel 1");
    u.frames(70);
    u.type_text("e");
    assert_eq!(at(&u), "Eve 1", "after a pause it starts over");
}

// --- controls in cells ------------------------------------------------------------------------

#[test]
fn react_aria_keys_in_a_field_of_a_cell_are_the_fields() {
    let mut u = on_grid(|s| s.controls = true);
    u.key(Key::ArrowRight);
    u.key(Key::Enter);
    assert_eq!(u.focused().as_deref(), Some("Note on Ada"));
    u.type_text("g b");
    for key in [Key::ArrowLeft, Key::ArrowLeft, Key::Home, Key::ArrowDown, Key::ArrowUp, Key::PageDown] {
        u.key(key);
        assert_eq!(u.focused().as_deref(), Some("Note on Ada"), "{key:?}");
    }
    u.chord(Modifiers::COMMAND, Key::A);
    assert_eq!((u.state().typed.as_str(), chosen(&u)), ("g b", set([])));
    u.key(Key::Escape);
    assert_eq!(u.focused().as_deref(), Some("People"));
    u.key(Key::ArrowDown);
    assert_eq!(at(&u), "Note");
    u.key(Key::ArrowLeft);
    assert_eq!(at(&u), "Anna");
}

#[test]
fn spectrum_a_menu_in_a_cell_is_opened_used_and_left_by_the_keys() {
    let mut u = on_grid(|s| s.controls = true);
    u.key(Key::End);
    u.key(Key::Enter);
    assert_eq!(u.focused().as_deref(), Some("More for Ada"));
    u.key(Key::Enter);
    assert_eq!(u.focused().as_deref(), Some("Copy"));
    // Its keys and letters are not the grid's.
    u.key(Key::ArrowDown);
    u.type_text("c");
    assert_eq!(u.focused().as_deref(), Some("Copy"));
    u.key(Key::Enter);
    assert_eq!((u.state().log.clone(), u.focused().as_deref()), (vec!["Copy".to_owned()], Some("More for Ada")));
    u.key(Key::Escape);
    assert_eq!((u.focused().as_deref(), at(&u).as_str()), (Some("People"), "More"));
    u.key(Key::ArrowDown);
    u.key(Key::ArrowLeft);
    u.key(Key::ArrowLeft);
    assert_eq!((at(&u).as_str(), chosen(&u)), ("Anna", set([])));
}

// --- hovering ---------------------------------------------------------------------------------

#[test]
fn react_aria_a_row_that_can_not_be_used_is_not_hovered() {
    let mut u = user(|s| s.off = 4);
    let to = u.get_by_role_and_label(Role::GridCell, "Cleo").rect().center();
    u.hover_at(to);
    assert_eq!(u.state().hovered, 3, "every cell of the row");
    let to = u.get_by_role_and_label(Role::GridCell, "Ben").rect().center();
    u.hover_at(to);
    assert_eq!(u.state().hovered, 0);
}

// --- widths -----------------------------------------------------------------------------------

/// The widths of the headers, and of the cells of the first row: they are the same.
fn widths(u: &U) -> Vec<f32> {
    let heads: Vec<_> = u.query_all_by_role(Role::ColumnHeader).map(|n| n.rect()).collect();
    let cells: Vec<_> = u.query_all_by_role(Role::GridCell).take(heads.len()).map(|n| n.rect()).collect();
    for (h, c) in heads.iter().zip(&cells) {
        assert!((h.left() - c.left()).abs() < 0.5 && (h.right() - c.right()).abs() < 0.5, "{h:?} {c:?}");
    }
    for pair in heads.windows(2) {
        assert!((pair[0].right() - pair[1].left()).abs() < 0.01, "no gap: {pair:?}");
    }
    heads.iter().map(|r| r.width().round()).collect()
}

#[test]
fn spectrum_columns_share_the_room_within_their_limits() {
    let c = |f: fn(Column) -> Column| f(Column::new("Name"));
    let of = |columns: Vec<Column>| {
        let u = user(|s| (s.width, s.rows, s.columns) = (500.0, vec![1, 2], columns));
        widths(&u)
    };
    assert_eq!(of(vec![c(|c| c), c(|c| c)]), [250.0, 250.0]);
    assert_eq!(of((0..8).map(|_| c(|c| c)).collect()), [80.0; 8], "no narrower: the grid scrolls sideways");
    assert_eq!(of(vec![c(|c| c.width(100.0)), c(|c| c), c(|c| c)]), [100.0, 200.0, 200.0]);
    assert_eq!(of(vec![c(|c| c.at_least(300.0)), c(|c| c), c(|c| c)]), [300.0, 100.0, 100.0]);
    assert_eq!(of(vec![c(|c| c.at_most(100.0)), c(|c| c), c(|c| c)]), [100.0, 200.0, 200.0]);
    assert_eq!(of(vec![c(|c| c.at_least(30.0)), c(|c| c.width(460.0))]), [40.0, 460.0]);
    assert_eq!(of(vec![c(|c| c.width(60.0).at_least(90.0)), c(|c| c)]), [90.0, 410.0]);
    assert_eq!(of(vec![c(|c| c.width(60.0)), c(|c| c)]), [60.0, 440.0], "a width of its own may be small");
}

#[test]
fn spectrum_columns_stay_flush_at_any_width() {
    for i in 0..40 {
        let width = 330.0 + i as f32 * 7.3;
        let columns = (0..7).map(|k| if k % 3 == 0 { Column::new("C").at_most(61.7) } else { Column::new("C").at_least(33.3) }).collect();
        let u = user(|s| (s.width, s.rows, s.columns) = (width, vec![1], columns));
        let all: f32 = u.query_all_by_role(Role::ColumnHeader).map(|n| n.rect().width()).sum();
        widths(&u);
        assert!((all - width).abs() < 1.0, "{all} in {width}");
    }
}

#[test]
fn long_text_stays_in_its_cell_and_the_header_in_line_when_scrolled() {
    let long = "A very long title that no column of this grid has any room for at all";
    let mut u =
        on_grid(|s| (s.width, s.columns) = (300.0, vec![Column::new(long).width(150.0), Column::new("Job").width(150.0), Column::new("Age").width(200.0)]));
    assert_eq!(widths(&u), [150.0, 150.0, 200.0]);
    u.key(Key::End);
    u.settle();
    assert_eq!(widths(&u), [150.0, 150.0, 200.0], "in line after scrolling sideways");
    let grid = u.get_by_role(Role::Grid).rect();
    let last = u.get_by_role_and_label(Role::GridCell, "Ada 2").rect();
    assert!(last.right() <= grid.right() + 0.5, "{last:?} in {grid:?}");
}

#[test]
fn what_moves_the_selection_is_said_once() {
    let mut u = on_grid(|_| {});
    u.key(Key::Space);
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    assert_eq!(u.state().log, ["changed", "changed"]);
}

#[test]
fn spectrum_how_many_rows_are_selected_is_said_when_it_is_more_than_the_current_one() {
    let mut u = on_grid(|s| s.off = 4);
    let said = |u: &mut U| {
        u.frames(15);
        u.spoken().into_iter().filter(|l| l.contains("selected.")).collect::<Vec<_>>()
    };
    u.spoken();
    u.key(Key::Space);
    assert_eq!(said(&mut u), [""; 0], "the row says it itself");
    u.chord(SHIFT, Key::ArrowDown);
    assert_eq!(said(&mut u), ["2 rows selected."]);
    u.chord(Modifiers::COMMAND, Key::A);
    assert_eq!(said(&mut u), ["All rows selected."]);
    u.key(Key::Escape);
    assert_eq!(said(&mut u), ["No rows selected."]);
    // One row, cleared from another.
    u.key(Key::Space);
    u.key(Key::ArrowDown);
    said(&mut u);
    u.key(Key::Escape);
    assert_eq!(said(&mut u), ["No rows selected."]);
}

#[test]
fn spectrum_going_from_many_rows_to_one_is_said() {
    let mut u = on_grid(|s| s.replace = true);
    let said = |u: &mut U| {
        u.frames(15);
        u.spoken().into_iter().filter(|l| l.contains("selected.")).collect::<Vec<_>>()
    };
    u.chord(Modifiers::COMMAND, Key::A);
    assert_eq!(said(&mut u), ["All rows selected."]);
    u.key(Key::ArrowDown);
    assert_eq!(said(&mut u), ["1 row selected."]);
    u.key(Key::ArrowDown);
    assert_eq!(said(&mut u), [""; 0], "from one to the next: the row says it");
}

#[test]
fn spectrum_the_arrows_go_along_the_headers() {
    for rtl in [false, true] {
        let mut u = on_grid(|s| (s.rtl, s.columns) = (rtl, ["Name", "Job", "Age"].map(|c| Column::new(c).sortable(true)).to_vec()));
        let (on, back) = if rtl { (Key::ArrowLeft, Key::ArrowRight) } else { (Key::ArrowRight, Key::ArrowLeft) };
        u.key(Key::ArrowUp);
        for (key, expected) in [(back, "Name"), (on, "Job"), (on, "Age"), (on, "Age"), (back, "Job"), (Key::End, "Age"), (Key::Home, "Name")] {
            u.key(key);
            assert_eq!(at(&u), expected, "rtl {rtl}, {key:?}");
        }
    }
}

#[test]
fn spectrum_new_rows_are_selected_after_select_all_and_not_after_selecting_each() {
    let mut u = on_grid(|s| s.rows = vec![1, 2, 3]);
    u.chord(Modifiers::COMMAND, Key::A);
    u.state_mut().rows = (1..=5).collect();
    u.settle();
    assert_eq!(chosen(&u), set(1..=5));
    let mut u = on_grid(|s| s.rows = vec![1, 2, 3]);
    for _ in 0..3 {
        u.key(Key::Space);
        u.key(Key::ArrowDown);
    }
    u.state_mut().rows = (1..=5).collect();
    u.settle();
    assert_eq!(chosen(&u), set(1..=3));
}

#[test]
fn spectrum_going_to_a_header_does_not_scroll_the_rows() {
    let mut u = on_grid(|s| (s.rows, s.height, s.columns) = ((1..=60).collect(), 240.0, vec![Column::new("Name").sortable(true), Column::new("Job")]));
    for _ in 0..3 {
        u.key(Key::PageDown);
    }
    let was = at(&u);
    let top = |u: &U| u.get_by_role_and_label(Role::GridCell, &was).rect().top();
    let before = top(&u);
    let to = u.get_by_role_and_label(Role::ColumnHeader, "Name").rect().center();
    u.click_at(to);
    assert_eq!((at(&u).as_str(), top(&u)), ("Name", before));
}

#[test]
fn spectrum_typing_matches_the_first_column_only_and_several_letters() {
    let mut u = on_grid(|s| s.rows = (1..=12).collect());
    u.type_text("cl");
    assert_eq!(at(&u), "Cleo");
    u.frames(70);
    // In the second column "Cleo 1" is all there is of a 1: only the rows' names count.
    u.type_text("row");
    u.key(Key::Space);
    u.type_text("12");
    assert_eq!(at(&u), "Row 12");
    u.frames(70);
    u.type_text("1");
    assert_eq!(at(&u), "Row 12");
}

#[test]
fn spectrum_the_rows_are_numbered_anew_when_one_goes() {
    let mut u = on_grid(|_| {});
    let numbers = |u: &U| u.query_all_by_role(Role::Row).map(|n| n.accesskit_node().data().row_index()).collect::<Vec<_>>();
    assert_eq!(numbers(&u), (0..10).map(Some).collect::<Vec<_>>());
    u.state_mut().rows.drain(2..4);
    u.settle();
    assert_eq!(numbers(&u), (0..8).map(Some).collect::<Vec<_>>());
    assert_eq!(u.get_by_role(Role::Grid).accesskit_node().data().row_count(), Some(8));
}
