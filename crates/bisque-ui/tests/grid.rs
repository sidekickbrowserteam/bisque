//! Grid (Phase 2, group 7, step 3): APG Grid (data grid examples) and sortable table, cases ported
//! from React Aria (`Table.test.js`), plus battle, stress and model tests.

use bisque_test::{assert_snapshot, User};
use bisque_ui::core::locale::Direction;
use bisque_ui::core::{SelectionConfig, SelectionMode};
use bisque_ui::{Collection, Column, Grid, GridCell, GridHeader, Item, Locale, PointerType, Selection, Sort};
use egui::accesskit::{Action, Role, SortDirection};
use egui::{Event, Key, Modifiers, PointerButton};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use std::collections::BTreeSet;

const PEOPLE: [(&str, &str, u32); 6] =
    [("Ada", "Engineer", 36), ("Ben", "Designer", 41), ("Cleo", "Manager", 29), ("Dan", "Engineer", 52), ("Eve", "Analyst", 33), ("Finn", "Designer", 47)];

struct S {
    rows: Collection<usize>,
    columns: Vec<Column>,
    mode: SelectionMode,
    follow: bool,
    actions: bool,
    disabled: bool,
    rtl: bool,
    /// The last column holds two buttons.
    controls: bool,
    /// The last column is a number that can be edited.
    editable: bool,
    ages: Vec<Option<f64>>,
    height: f32,
    sort: Option<Sort>,
    one: Option<usize>,
    many: Selection<usize>,
    log: Vec<String>,
    left: Vec<String>,
    /// Cells that looked pressed, current or entered, and focus rings.
    busy: usize,
    rings: usize,
    entered: Option<(usize, usize)>,
}

fn people() -> Collection<usize> {
    Collection::new(PEOPLE.iter().enumerate().map(|(i, p)| Item::new(i, p.0).disabled(p.0 == "Ben")).collect())
}

fn numbered(n: usize) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, format!("Row {i}"))).collect())
}

fn columns(sortable: bool) -> Vec<Column> {
    vec![Column::new("Name").sortable(sortable), Column::new("Job"), Column::new("Age").sortable(sortable).width(100.0)]
}

impl Default for S {
    fn default() -> Self {
        S {
            rows: people(),
            columns: columns(true),
            mode: SelectionMode::Single,
            follow: false,
            actions: false,
            disabled: false,
            rtl: false,
            controls: false,
            editable: false,
            ages: PEOPLE.iter().map(|p| Some(f64::from(p.2))).collect(),
            height: 320.0,
            sort: None,
            one: None,
            many: Selection::new(),
            log: Vec::new(),
            left: Vec::new(),
            busy: 0,
            rings: 0,
            entered: None,
        }
    }
}

/// What a cell says.
fn text(row: &Item<usize>, column: usize) -> String {
    match column {
        0 => row.label.clone(),
        1 => PEOPLE[row.key % 6].1.to_owned(),
        _ => (PEOPLE[row.key % 6].2 as usize + row.key / 6).to_string(),
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    bisque_ui::Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let S { rows, columns, mode, follow, actions, disabled, controls, editable, ages, height, sort, one, many, log, busy, rings, entered, .. } = s;
    (*busy, *rings, *entered) = (0, 0, None);
    let last = columns.len().wrapping_sub(1);
    let grid = match mode {
        SelectionMode::None => Grid::action("People", columns, rows),
        SelectionMode::Single => Grid::single("People", columns, rows, one),
        SelectionMode::Multiple => Grid::multiple("People", columns, rows, many),
    };
    let grid = grid.sort(sort).follow_focus(*follow).actions(*actions).disabled(*disabled).row_height(24.0).max_height(*height);
    let (mut head_busy, mut head_rings, mut pressed) = (0, 0, None);
    let header = |ui: &mut egui::Ui, h: &GridHeader<'_>| {
        head_busy += usize::from(h.active || h.pressed);
        head_rings += usize::from(h.focus_visible);
        ui.label(h.label);
    };
    let cell = |ui: &mut egui::Ui, c: &mut GridCell<'_, usize>| {
        *busy += usize::from(c.active || c.pressed || c.entered);
        *rings += usize::from(c.focus_visible);
        if c.entered {
            *entered = Some((c.row.key, c.column));
        }
        if *controls && c.column == last {
            c.name("Tools");
            for what in ["Edit", "Remove"] {
                let name = format!("{what} {}", c.row.label);
                if bisque_ui::Button::new(&name).show(ui, |ui, _| ui.label(what)).pressed.is_some() {
                    pressed = Some(name);
                }
            }
        } else if *editable && c.column == last {
            let age = &mut ages[c.row.key];
            if c.edit() {
                bisque_ui::NumberField::new(format!("Age of {}", c.row.label), age).show(ui, |ui, f| drop(f.input(ui, 60.0)));
            } else {
                c.text(ui, age.map_or(String::new(), |a| a.to_string()));
            }
        } else {
            let t = text(c.row, c.column);
            c.text(ui, t);
        }
    };
    let out = grid.show(ui, header, cell);
    *busy += head_busy;
    *rings += head_rings;
    log.extend(pressed);
    if let Some(how) = out.changed {
        log.push(format!("changed {how:?}"));
    }
    if let Some((k, how)) = out.action {
        log.push(format!("action {k} {how:?}"));
    }
    if out.sorted {
        log.push("sorted".to_owned());
        sort_rows(s);
    }
    let left = ui.input(|i| {
        let of = |e: &Event| match e {
            Event::Key { key, pressed: true, .. } => Some(format!("{key:?}")),
            _ => None,
        };
        i.events.iter().filter_map(of).collect::<Vec<_>>()
    });
    s.left.extend(left);
    bisque_ui::Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn sort_rows(s: &mut S) {
    let Some(by) = s.sort else { return };
    let mut items = s.rows.items().to_vec();
    items.sort_by_key(|i| (text(i, by.column), i.key));
    if by.descending {
        items.reverse();
    }
    s.rows = Collection::new(items);
}

fn harness(s: S) -> Harness<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(600.0, 420.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    h
}

fn user(s: S) -> User<'static, S> {
    User::new(harness(s))
}

fn on_grid(s: S) -> User<'static, S> {
    let mut u = user(s);
    u.tab_to("People");
    u
}

/// The current cell as a screen reader gets it: the focused grid's active descendant.
fn active(u: &User<'_, S>) -> Option<String> {
    u.get_by_role(Role::Grid).accesskit_node().active_descendant().and_then(|n| n.label())
}

fn at(u: &User<'_, S>) -> String {
    active(u).unwrap_or_default()
}

fn many(u: &User<'_, S>) -> Vec<usize> {
    let s = u.state();
    let mut keys: Vec<usize> = s.many.keys_in_order(&s.rows, &SelectionConfig::MULTIPLE).copied().collect();
    keys.sort_unstable();
    keys
}

fn names(u: &User<'_, S>) -> Vec<String> {
    u.query_all_by_role(Role::Row).filter_map(|n| n.accesskit_node().label()).filter(|l| !l.is_empty()).collect()
}

fn cell<'u>(u: &'u User<'_, S>, name: &'u str) -> egui_kittest::kittest::AccessKitNode<'u> {
    u.get_by_role_and_label(Role::GridCell, name).accesskit_node()
}

fn keys(u: &mut User<'_, S>, steps: &[(Key, &str)]) {
    for (key, expected) in steps {
        u.key(*key);
        assert_eq!(at(u), *expected, "{key:?}");
    }
}

// --- what it says ---------------------------------------------------------------------------

#[test]
fn apg_the_grid_its_rows_and_cells_say_what_they_are() {
    let mut u = user(S { one: Some(3), sort: Some(Sort { column: 2, descending: true }), ..S::default() });
    let g = u.get_by_role(Role::Grid).accesskit_node();
    assert_eq!((g.label().as_deref(), g.data().row_count(), g.data().column_count()), (Some("People"), Some(7), Some(3)), "the header counts");
    assert!(!g.is_multiselectable());
    let rows: Vec<_> = u.query_all_by_role(Role::Row).map(|n| n.accesskit_node()).collect();
    assert_eq!(rows.len(), 7);
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row.data().row_index(), Some(i));
        assert_eq!(row.data().is_selected(), (i > 0).then_some(i == 4));
        assert_eq!(row.is_disabled(), i == 2);
        let cells: Vec<_> = row.children().map(|c| (c.role(), c.data().row_index(), c.data().column_index())).collect();
        let role = if i == 0 { Role::ColumnHeader } else { Role::GridCell };
        assert_eq!(cells, [0, 1, 2].map(|c| (role, Some(i), Some(c))));
    }
    let sorted: Vec<_> = rows[0].children().map(|h| (h.label().unwrap(), h.sort_direction())).collect();
    assert_eq!(sorted, [("Name".to_owned(), None), ("Job".to_owned(), None), ("Age".to_owned(), Some(SortDirection::Descending))]);
    drop(rows);
    assert_eq!(cell(&u, "52").data().is_selected(), Some(true), "Windows only lets cells be selected");
    u.state_mut().mode = SelectionMode::Multiple;
    u.settle();
    assert!(u.get_by_role(Role::Grid).accesskit_node().is_multiselectable());
    u.state_mut().mode = SelectionMode::None;
    u.settle();
    assert!(u.query_all_by_role(Role::GridCell).all(|n| n.accesskit_node().data().is_selected().is_none()));
}

#[test]
fn apg_tree_of_a_grid() {
    let u = on_grid(S { one: Some(0), sort: Some(Sort { column: 0, descending: false }), ..S::default() });
    assert_snapshot!("tree_grid", bisque_test::tree(&u.root().accesskit_node()));
}

#[test]
fn a_disabled_grid_is_no_tab_stop_and_ignores_everything() {
    let mut u = user(S { disabled: true, one: Some(3), ..S::default() });
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
    u.click("Cleo");
    u.click("Age");
    u.at("Cleo", Action::Click);
    u.at("Age", Action::Click);
    assert_eq!((u.state().one, u.state().sort, u.state().log.len()), (Some(3), None, 0));
    assert_eq!(u.focused(), None);
}

// --- keyboard -------------------------------------------------------------------------------

#[test]
fn apg_one_tab_stop_that_enters_on_the_selected_row_or_the_first() {
    let mut u = user(S::default());
    u.tab_to("Before");
    u.tab();
    assert_eq!((u.focused().as_deref(), at(&u).as_str()), (Some("People"), "Ada"));
    u.key(Key::ArrowRight);
    u.tab();
    assert_eq!((u.focused().as_deref(), active(&u)), (Some("After"), None));
    u.state_mut().one = Some(4);
    u.shift_tab();
    assert_eq!(at(&u), "Analyst", "Eve's row, in the column where it was");
    assert_eq!(u.state().one, Some(4));
}

#[test]
fn apg_arrows_move_by_cell_and_stop_at_the_edges() {
    let mut u = on_grid(S { columns: columns(false), ..S::default() });
    let steps = [
        (Key::ArrowLeft, "Ada"),
        (Key::ArrowRight, "Engineer"),
        (Key::ArrowDown, "Manager"),
        (Key::ArrowRight, "29"),
        (Key::ArrowRight, "29"),
        (Key::ArrowDown, "52"),
        (Key::Home, "Dan"),
        (Key::End, "52"),
        (Key::ArrowUp, "29"),
        (Key::ArrowUp, "36"),
        (Key::ArrowUp, "36"),
    ];
    keys(&mut u, &steps);
    u.chord(Modifiers::COMMAND, Key::End);
    assert_eq!(at(&u), "47");
    u.chord(Modifiers::COMMAND, Key::Home);
    assert_eq!(at(&u), "Ada");
    assert_eq!((u.state().one, u.focused().as_deref()), (None, Some("People")));
}

#[test]
fn react_aria_right_to_left_mirrors_the_arrows_and_the_columns() {
    let mut u = on_grid(S { rtl: true, ..S::default() });
    keys(&mut u, &[(Key::ArrowLeft, "Engineer"), (Key::ArrowLeft, "36"), (Key::ArrowRight, "Engineer"), (Key::Home, "Ada")]);
    let left = |name: &str| cell(&u, name).data().bounds().unwrap().x0;
    assert!(left("Ada") > left("36"), "the first column is on the right");
}

#[test]
fn react_aria_up_goes_to_a_header_that_sorts_and_space_sorts() {
    let mut u = on_grid(S::default());
    keys(&mut u, &[(Key::End, "36"), (Key::ArrowUp, "Age"), (Key::ArrowUp, "Age")]);
    u.key(Key::Space);
    assert_eq!((u.state().sort, names(&u)[0].as_str()), (Some(Sort { column: 2, descending: false }), "Cleo"));
    assert_eq!((at(&u).as_str(), u.focused().as_deref()), ("Age", Some("People")), "it stays on the header");
    u.key(Key::Enter);
    assert_eq!((u.state().sort, names(&u)[0].as_str()), (Some(Sort { column: 2, descending: true }), "Dan"));
    keys(&mut u, &[(Key::ArrowLeft, "Job")]);
    u.state_mut().left.clear();
    u.key(Key::Space);
    assert_eq!((u.state().left.as_slice(), u.state().log.len()), (&["Space".to_owned()][..], 2), "Job doesn't sort");
    keys(&mut u, &[(Key::ArrowDown, "Engineer")]);
    assert_eq!((u.state().one, u.state().log.clone()), (None, vec!["sorted".to_owned(); 2]));
}

#[test]
fn page_keys_and_ctrl_end_scroll_the_rows() {
    let mut u = on_grid(S { rows: numbered(1000), height: 120.0, ..S::default() });
    keys(&mut u, &[(Key::PageDown, "Row 5"), (Key::PageDown, "Row 10"), (Key::PageUp, "Row 5"), (Key::PageUp, "Row 0")]);
    u.chord(Modifiers::COMMAND, Key::End);
    let grid = u.get_by_role(Role::Grid).rect();
    assert!(grid.expand(0.5).contains_rect(u.rect("Row 999")));
    assert!(names(&u).len() <= 7, "{} rows for 5", names(&u).len());
    assert!(u.exists("Name"), "the header stays");
}

#[test]
fn space_and_enter_select_the_row_from_any_cell() {
    let mut u = on_grid(S { mode: SelectionMode::Multiple, ..S::default() });
    u.key(Key::End);
    u.key(Key::Space);
    assert_eq!((many(&u), at(&u).as_str()), (vec![0], "36"));
    u.chord(Modifiers::SHIFT, Key::ArrowDown);
    u.chord(Modifiers::SHIFT, Key::ArrowDown);
    assert_eq!((many(&u), at(&u).as_str()), (vec![0, 2, 3], "52"));
    u.key(Key::Enter);
    assert_eq!(many(&u), [0, 2]);
    u.chord(Modifiers::COMMAND, Key::A);
    assert_eq!(many(&u), [0, 2, 3, 4, 5]);
    u.key(Key::Escape);
    assert!(many(&u).is_empty());
}

#[test]
fn selection_follows_focus_between_rows_not_along_them() {
    let mut u = on_grid(S { follow: true, ..S::default() });
    u.key(Key::ArrowRight);
    assert_eq!(u.state().one, None);
    u.key(Key::ArrowDown);
    assert_eq!(u.state().one, Some(2));
    u.key(Key::ArrowUp);
    u.key(Key::ArrowUp);
    assert_eq!((at(&u).as_str(), u.state().one), ("Job", Some(0)), "the header selects nothing");
}

#[test]
fn react_aria_typeahead_finds_rows_and_keeps_the_column() {
    let mut u = on_grid(S::default());
    u.key(Key::End);
    u.type_text("e");
    assert_eq!(at(&u), "33", "Eve's age");
    u.frames(70);
    u.type_text("b");
    assert_eq!(at(&u), "33", "Ben is disabled");
}

#[test]
fn react_aria_rows_with_an_action_run_it() {
    let mut u = on_grid(S { actions: true, ..S::default() });
    u.key(Key::Enter);
    u.click("Cleo");
    u.click("Cleo");
    assert_eq!(u.state().log, ["action 0 Keyboard", "changed Mouse", "action 2 Mouse"]);
    let mut u = on_grid(S { mode: SelectionMode::None, ..S::default() });
    u.click("Dan");
    assert_eq!(u.state().log, ["action 3 Mouse"]);
}

#[test]
fn keys_the_grid_does_not_use_reach_the_app() {
    let mut u = on_grid(S::default());
    u.state_mut().left.clear();
    u.key(Key::Escape);
    u.key(Key::F2);
    u.chord(Modifiers::ALT, Key::ArrowRight);
    assert_eq!(u.state().left, ["Escape", "F2", "ArrowRight"]);
    u.state_mut().left.clear();
    for key in [Key::ArrowRight, Key::ArrowRight, Key::ArrowRight, Key::ArrowDown, Key::Home] {
        u.key(key);
    }
    assert!(u.state().left.is_empty(), "{:?}", u.state().left);
}

// --- controls in cells ----------------------------------------------------------------------

#[test]
fn apg_enter_and_f2_go_into_a_cell_and_escape_and_f2_come_back() {
    for (go, back) in [(Key::Enter, Key::Escape), (Key::F2, Key::F2)] {
        let mut u = on_grid(S { controls: true, ..S::default() });
        u.key(Key::End);
        assert_eq!(at(&u), "Tools");
        u.key(go);
        assert_eq!((u.focused().as_deref(), u.state().entered), (Some("Edit Ada"), Some((0, 2))), "{go:?}");
        u.tab();
        assert_eq!(u.focused().as_deref(), Some("Remove Ada"));
        u.key(Key::Space);
        assert_eq!((u.state().log.clone(), u.state().one), (vec!["Remove Ada".to_owned()], None), "the button's, not the row's");
        u.key(back);
        assert_eq!((u.focused().as_deref(), at(&u).as_str(), u.state().entered), (Some("People"), "Tools", None), "{back:?}");
        u.key(Key::ArrowDown);
        u.key(Key::Enter);
        assert_eq!(u.focused().as_deref(), Some("Edit Cleo"));
    }
}

#[test]
fn controls_in_cells_are_no_tab_stops_until_entered() {
    let mut u = on_grid(S { controls: true, ..S::default() });
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"), "past twelve buttons");
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("People"));
    u.key(Key::End);
    u.key(Key::Enter);
    u.shift_tab();
    assert_eq!((u.focused().as_deref(), at(&u).as_str()), (Some("People"), "Tools"), "React Aria: back to the cell");
    u.key(Key::Enter);
    u.tab();
    u.tab();
    assert_eq!((u.focused().as_deref(), u.state().entered), (Some("After"), None), "past the cell's last control");
}

#[test]
fn react_aria_clicking_a_control_presses_it_and_not_the_row() {
    let mut u = user(S { controls: true, ..S::default() });
    u.click("Remove Dan");
    assert_eq!((u.state().log.clone(), u.state().one), (vec!["Remove Dan".to_owned()], None));
    u.tab_to("People");
    u.click("Edit Cleo");
    assert_eq!((u.state().log.len(), u.state().one), (2, None));
}

#[test]
fn a_press_on_a_slider_or_a_disabled_button_in_a_cell_is_not_the_rows() {
    // egui's own slider doesn't sense clicks.
    struct T {
        rows: Collection<usize>,
        columns: Vec<Column>,
        one: Option<usize>,
        size: f32,
    }
    let scene = |ui: &mut egui::Ui, s: &mut T| {
        let size = &mut s.size;
        let cell = |ui: &mut egui::Ui, c: &mut GridCell<'_, usize>| match c.column {
            0 => drop(c.text(ui, "One")),
            _ => {
                c.name("Size");
                if c.row.key == 0 {
                    ui.add(egui::Slider::new(size, 0.0..=10.0).show_value(false).text("cm"));
                } else {
                    bisque_ui::Button::new("Reset").disabled(true).show(ui, |ui, _| ui.label("Reset"));
                }
            }
        };
        Grid::single("Sizes", &s.columns, &s.rows, &mut s.one).show(ui, |ui, h| drop(ui.label(h.label)), cell);
    };
    let s = T { rows: numbered(2), columns: vec![Column::new("Name"), Column::new("Size")], one: None, size: 5.0 };
    let h = Harness::builder().with_size(egui::vec2(600.0, 200.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    let at = u.get_by_role(Role::Slider).rect().center() + egui::vec2(20.0, 0.0);
    u.click_at(at);
    assert_ne!(u.state().size, 5.0, "it moved");
    assert_eq!(u.state().one, None);
    u.click("Reset");
    assert_eq!(u.state().one, None);
}

#[test]
fn apg_a_cell_is_edited_in_place_and_f2_keeps_what_was_typed() {
    let mut u = on_grid(S { editable: true, ..S::default() });
    keys(&mut u, &[(Key::End, "36")]);
    u.key(Key::F2);
    assert_eq!((u.focused().as_deref(), u.state().entered), (Some("Age of Ada"), Some((0, 2))));
    assert!(u.query_by_role_and_label(Role::GridCell, "Age").is_some(), "a cell being edited is named by its column");
    // Keys are the field's: they move no cell, find no row and select nothing.
    u.chord(Modifiers::COMMAND, Key::A);
    u.type_text("40");
    u.key(Key::ArrowLeft);
    u.key(Key::Home);
    assert_eq!((u.focused().as_deref(), u.state().one), (Some("Age of Ada"), None));
    u.key(Key::F2);
    u.settle();
    assert_eq!((u.focused().as_deref(), at(&u).as_str(), u.state().ages[0]), (Some("People"), "40", Some(40.0)));
    u.key(Key::ArrowDown);
    assert_eq!(at(&u), "29");
}

#[test]
fn apg_escape_gives_up_an_edit_and_leaving_keeps_it() {
    let mut u = on_grid(S { editable: true, ..S::default() });
    u.key(Key::End);
    let retype = |u: &mut User<'_, S>, text: &str| {
        u.key(Key::Enter);
        u.chord(Modifiers::COMMAND, Key::A);
        u.type_text(text);
    };
    retype(&mut u, "50");
    u.key(Key::Escape);
    u.settle();
    assert_eq!((u.focused().as_deref(), at(&u).as_str(), u.state().ages[0]), (Some("People"), "36", Some(36.0)));
    retype(&mut u, "51");
    u.tab();
    u.settle();
    assert_eq!((u.focused().as_deref(), u.state().ages[0], u.state().entered), (Some("After"), Some(51.0), None));
    u.tab_to("People");
    retype(&mut u, "52");
    u.click("Dan");
    u.settle();
    assert_eq!((u.state().ages[0], u.state().one, u.state().entered), (Some(52.0), Some(3), None), "a click elsewhere");
    // A cell that can't be edited isn't entered.
    u.key(Key::Home);
    u.state_mut().left.clear();
    u.key(Key::F2);
    assert_eq!(u.state().left, ["F2"]);
}

#[test]
fn a_click_in_the_field_of_a_cell_is_the_fields() {
    let mut u = on_grid(S { editable: true, ..S::default() });
    u.key(Key::End);
    u.key(Key::Enter);
    u.click("Age of Ada");
    assert_eq!((u.focused().as_deref(), u.state().one, u.state().log.len()), (Some("Age of Ada"), None, 0));
}

#[test]
fn a_focused_control_that_goes_away_gives_focus_back_to_the_grid() {
    let mut u = on_grid(S { controls: true, ..S::default() });
    keys(&mut u, &[(Key::ArrowDown, "Cleo"), (Key::End, "Tools")]);
    u.key(Key::Enter);
    assert_eq!(u.focused().as_deref(), Some("Edit Cleo"));
    u.state_mut().rows = Collection::new(people().items().iter().filter(|i| i.key != 2).cloned().collect());
    u.settle();
    assert_eq!((u.focused().as_deref(), u.state().entered), (Some("People"), None));
    u.key(Key::Home);
    assert_eq!(at(&u), "Dan", "the row now in its place");
    let mut u = on_grid(S { editable: true, ..S::default() });
    u.key(Key::End);
    u.key(Key::Enter);
    u.state_mut().rows = Collection::new(people().items().iter().cloned().map(|i| i.disabled(true)).collect());
    u.settle();
    assert_eq!((u.focused().as_deref(), u.state().entered), (Some("People"), None), "a disabled row can't be edited");
}

#[test]
fn enter_goes_in_once_and_the_keys_after_it_are_the_controls() {
    let mut u = on_grid(S { controls: true, ..S::default() });
    let press = |key| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
    // Still held from the first cell, where it chose the row: egui makes it a repeat.
    u.one_frame([press(Key::Enter)]);
    u.key(Key::End);
    u.one_frame([press(Key::Enter)]);
    assert_eq!((u.focused().as_deref(), u.state().one), (Some("People"), Some(0)));
    u.let_go(Key::Enter);
    u.one_frame([press(Key::Enter), press(Key::ArrowDown)]);
    u.settle();
    assert_eq!((u.focused().as_deref(), at(&u).as_str()), (Some("Edit Ada"), ""));
    u.key(Key::Escape);
    u.key(Key::Home);
    assert_eq!(at(&u), "Ada");
}

#[test]
fn an_edited_cell_stays_when_it_is_scrolled_away() {
    let mut u = on_grid(S { editable: true, height: 48.0, ..S::default() });
    u.key(Key::End);
    u.key(Key::Enter);
    let grid = u.get_by_role(Role::Grid).rect();
    for _ in 0..4 {
        u.wheel_at(egui::pos2(grid.left() + 20.0, grid.center().y), egui::vec2(0.0, -100.0));
    }
    assert!(!u.exists("Cleo") && u.rect("Ada").bottom() < grid.top(), "scrolled away, past the header");
    assert_eq!((u.focused().as_deref(), u.state().entered), (Some("Age of Ada"), Some((0, 2))));
}

// --- pointer --------------------------------------------------------------------------------

#[test]
fn a_click_selects_the_row_makes_the_cell_current_and_keeps_focus() {
    let mut u = user(S::default());
    let job = cell(&u, "Manager").data().bounds().unwrap();
    // The free part of the cell counts too.
    u.click_at(egui::pos2(job.x1 as f32 - 3.0, job.y0 as f32 + 3.0));
    assert_eq!((u.state().one, u.focused().as_deref(), at(&u).as_str()), (Some(2), Some("People"), "Manager"));
    assert_eq!(u.state().rings, 0, "no ring for the pointer");
    u.key(Key::ArrowDown);
    assert_eq!((at(&u).as_str(), u.state().rings), ("Engineer", 1));
    u.click("Ben");
    assert_eq!(u.state().one, Some(2), "disabled");
}

#[test]
fn react_aria_clicking_a_header_sorts_by_it() {
    let mut u = user(S::default());
    u.click("Age");
    u.click("Age");
    assert_eq!(u.state().sort, Some(Sort { column: 2, descending: true }));
    u.click("Job");
    u.tap("Name");
    assert_eq!(u.state().sort, Some(Sort { column: 0, descending: false }), "another column starts ascending");
    assert_eq!((u.state().log.len(), u.state().one), (3, None));
}

#[test]
fn two_clicks_on_a_header_in_one_frame_both_count() {
    let mut u = user(S::default());
    let pos = u.rect("Age").center();
    u.hover_at(pos);
    let click = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    u.one_frame([click(true), click(false), click(true), click(false)]);
    assert_eq!(u.state().sort, Some(Sort { column: 2, descending: true }));
}

#[test]
fn a_finger_that_scrolls_selects_nothing() {
    let mut u = user(S { rows: numbered(100), height: 120.0, ..S::default() });
    let from = u.rect("Row 4").center();
    u.touch_down(from);
    for i in 1..=6 {
        u.harness().event(Event::PointerMoved(from - egui::vec2(0.0, 8.0 * i as f32)));
        u.harness().step();
    }
    u.touch_up(from - egui::vec2(0.0, 48.0));
    assert!(!u.exists("Row 1"), "it scrolled");
    assert_eq!(u.state().one, None);
}

// --- columns and scrolling ------------------------------------------------------------------

#[test]
fn columns_share_the_room_and_scroll_sideways_with_their_headers() {
    let mut u = on_grid(S::default());
    let (name, job, age) = (cell(&u, "Ada"), cell(&u, "Manager").data().bounds(), cell(&u, "36"));
    let width = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.data().bounds().map(|b| b.width()).unwrap();
    assert!((width(&age) - 100.0).abs() < 0.5);
    assert!((width(&name) - job.unwrap().width()).abs() < 0.5, "the others share the rest");
    u.state_mut().columns = (0..10).map(|i| Column::new(format!("Column {i}")).width(150.0)).collect();
    u.settle();
    u.key(Key::End);
    let grid = u.get_by_role(Role::Grid).rect().expand(0.5);
    let header = |u: &User<'_, S>, name: &str| u.get_by_role_and_label(Role::ColumnHeader, name).rect();
    assert!(grid.contains_rect(header(&u, "Column 9")), "the header scrolled along");
    let current = u.get_by_role(Role::Grid).accesskit_node().active_descendant().unwrap().data().bounds().unwrap();
    assert!((current.x0 as f32 - header(&u, "Column 9").left()).abs() < 0.5, "{current:?}");
    u.key(Key::Home);
    assert!(grid.contains_rect(header(&u, "Column 0")));
}

#[test]
fn right_to_left_starts_at_the_first_column() {
    let columns = (0..10).map(|i| Column::new(format!("Column {i}")).width(150.0)).collect();
    let u = user(S { rtl: true, columns, ..S::default() });
    let grid = u.get_by_role(Role::Grid).rect().expand(0.5);
    assert!(grid.contains_rect(u.get_by_role_and_label(Role::ColumnHeader, "Column 0").rect()));
}

#[test]
fn the_current_cell_stays_in_the_tree_when_scrolled_away() {
    let mut u = on_grid(S { rows: numbered(1000), height: 120.0, ..S::default() });
    let grid = u.get_by_role(Role::Grid).rect();
    u.key(Key::ArrowDown);
    for _ in 0..10 {
        u.wheel_at(grid.center(), egui::vec2(0.0, -300.0));
    }
    assert!(!u.exists("Row 0"));
    assert_eq!(at(&u), "Row 1");
    u.key(Key::ArrowDown);
    assert!(grid.expand(0.5).contains_rect(u.rect("Row 2")), "back in view");
}

#[test]
fn react_aria_sorting_and_removing_rows_keep_the_current_cell() {
    let mut u = on_grid(S { mode: SelectionMode::Multiple, ..S::default() });
    keys(&mut u, &[(Key::ArrowDown, "Cleo"), (Key::ArrowRight, "Manager")]);
    u.key(Key::Space);
    u.state_mut().sort = Some(Sort { column: 0, descending: true });
    sort_rows(u.state_mut());
    u.settle();
    assert_eq!((at(&u).as_str(), many(&u)), ("Manager", vec![2]));
    u.key(Key::ArrowUp);
    assert_eq!(at(&u), "Engineer", "Dan is above now");
    u.state_mut().rows = Collection::new(vec![Item::new(4, "Eve")]);
    u.settle();
    assert_eq!((u.focused().as_deref(), at(&u).as_str()), (Some("People"), "Analyst"));
    u.state_mut().rows = Collection::new(vec![]);
    u.settle();
    assert_eq!(at(&u), "Job", "no rows: the header");
    u.state_mut().columns.clear();
    u.settle();
    assert_eq!((u.focused().as_deref(), active(&u)), (Some("People"), None));
}

// --- screen readers -------------------------------------------------------------------------

#[test]
fn a_screen_reader_can_focus_choose_and_sort() {
    let mut u = user(S { mode: SelectionMode::Multiple, ..S::default() });
    u.at("Manager", Action::Focus);
    u.settle();
    assert_eq!((u.focused().as_deref(), at(&u).as_str(), many(&u).len()), (Some("People"), "Manager", 0));
    u.at("33", Action::Click);
    u.at("47", Action::Click);
    assert_eq!(many(&u), [4, 5]);
    u.at("Ben", Action::Click);
    u.at("Age", Action::Click);
    assert_eq!((many(&u), u.state().sort.map(|s| s.column)), (vec![4, 5], Some(2)));
    u.at("Job", Action::Focus);
    assert_eq!(at(&u), "Job");
}

#[test]
fn apg_grid_session() {
    let mut u = user(S { one: Some(3), ..S::default() });
    u.tab_to("People");
    assert_eq!(u.sr().last(), Some("Dan, selected, Name"), "both row and column when it enters; the row is its own name");
    u.spoken();
    u.key(Key::ArrowRight);
    assert_eq!(u.spoken(), ["Engineer, selected, Job"], "along the row: the column");
    u.key(Key::ArrowDown);
    assert_eq!(u.spoken(), ["Analyst, Eve"], "down: the row");
    u.key(Key::Space);
    assert_eq!(u.spoken(), ["selected"]);
    u.chord(Modifiers::COMMAND, Key::Home);
    u.key(Key::ArrowUp);
    u.spoken();
    u.key(Key::Space);
    u.frames(10);
    assert_eq!(u.spoken(), ["sorted by column Name in ascending order"]);
    u.key(Key::Space);
    u.frames(10);
    u.key(Key::ArrowRight);
    u.key(Key::ArrowLeft);
    assert_snapshot!("sr_grid", u.sr().log().join("\n"));
}

#[derive(Default)]
struct Two {
    a: Option<usize>,
    b: Option<usize>,
}

#[test]
fn two_grids_with_one_name_and_a_grid_in_a_toolbar_stay_apart() {
    let (rows, columns) = (people(), columns(false));
    let h = Harness::builder().with_size(egui::vec2(600.0, 600.0)).build_ui_state(
        move |ui, s: &mut Two| {
            let cell = |ui: &mut egui::Ui, c: &mut GridCell<'_, usize>| {
                let t = text(c.row, c.column);
                c.text(ui, t);
            };
            Grid::single("People", &columns, &rows, &mut s.a).show(ui, |ui, h| drop(ui.label(h.label)), cell);
            bisque_ui::Toolbar::new("Tools").show(ui, |ui| {
                bisque_ui::Button::new("Cut").show(ui, |ui, _| ui.label("Cut"));
                Grid::single("People", &columns, &rows, &mut s.b).show(ui, |ui, h| drop(ui.label(h.label)), cell);
            });
            bisque_ui::Button::new("End").show(ui, |ui, _| ui.label("End"));
        },
        Two::default(),
    );
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.tab();
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    assert_eq!((u.state().a, u.state().b), (Some(2), None));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("End"), "a toolbar is one Tab stop");
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Cut"));
    u.key(Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("People"), "the toolbar's other item");
    u.key(Key::ArrowRight);
    u.key(Key::Space);
    assert_eq!((u.focused().as_deref(), u.state().a, u.state().b), (Some("People"), Some(2), Some(0)), "its keys are its own");
}

// --- battle ---------------------------------------------------------------------------------

#[test]
fn many_keys_in_one_frame_all_count_in_order() {
    let mut u = on_grid(S { mode: SelectionMode::Multiple, controls: true, ..S::default() });
    let press = |key| [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
    let steps = [Key::Space, Key::ArrowDown, Key::ArrowDown, Key::Space, Key::ArrowRight, Key::ArrowRight, Key::ArrowLeft];
    u.one_frame(steps.into_iter().flat_map(press));
    assert_eq!((many(&u), at(&u).as_str()), (vec![0, 3], "Engineer"));
}

#[test]
fn held_keys_move_on_but_act_once() {
    let mut u = on_grid(S { mode: SelectionMode::Multiple, rows: numbered(200), height: 120.0, ..S::default() });
    u.hold(Key::Space, 20);
    u.let_go(Key::Space);
    assert_eq!((many(&u), u.state().log.len()), (vec![0], 1));
    u.hold(Key::ArrowDown, 50);
    u.let_go(Key::ArrowDown);
    assert_eq!(at(&u), "Row 51");
}

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// The widget against a model a few lines long, on random grids.
#[test]
fn keys_on_random_grids_match_the_model() {
    for seed in 1..=30u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let (n, width) = (1 + r.next(10), 1 + r.next(4));
        let off: Vec<bool> = (0..n).map(|_| r.next(4) == 0).collect();
        let on: Vec<usize> = (0..n).filter(|&i| !off[i]).collect();
        let header = r.next(2) == 0;
        let rows = Collection::new((0..n).map(|i| Item::new(i, format!("Row {i}")).disabled(off[i])).collect());
        let columns = (0..width).map(|c| Column::new(format!("Column {c}")).sortable(header && c == 0)).collect();
        let mut u = on_grid(S { rows, columns, mode: SelectionMode::Multiple, height: [72.0, 400.0][r.next(2)], ..S::default() });
        // The row's place in `on`, or -1 for the header.
        let mut at = if on.is_empty() { -1 } else { 0 };
        if on.is_empty() && !header {
            assert_eq!(active(&u), None);
            continue;
        }
        let (mut column, mut chosen) = (0, BTreeSet::new());
        let last = on.len() as i32 - 1;
        for step in 0..40 {
            let key = [Key::ArrowUp, Key::ArrowDown, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::Home, Key::End, Key::Space][r.next(8)];
            if key == Key::Space && at < 0 {
                continue;
            }
            u.key(key);
            match key {
                Key::ArrowUp => at = (at - 1).max(if header { -1 } else { 0 }),
                Key::ArrowDown => at = (at + 1).min(last),
                Key::ArrowLeft => column = usize::max(column, 1) - 1,
                Key::ArrowRight => column = (column + 1).min(width - 1),
                Key::Home => column = 0,
                Key::End => column = width - 1,
                _ => {
                    let row = on[at as usize];
                    if !chosen.remove(&row) {
                        chosen.insert(row);
                    }
                }
            }
            let node = u.get_by_role(Role::Grid).accesskit_node().active_descendant().unwrap();
            let expected = if at < 0 { 0 } else { on[at as usize] + 1 };
            assert_eq!((node.data().row_index(), node.data().column_index()), (Some(expected), Some(column)), "seed {seed} step {step} {key:?}");
            assert_eq!(many(&u), chosen.iter().copied().collect::<Vec<_>>(), "seed {seed} step {step}");
        }
    }
}

/// Keys, clicks, wheel, taps, screen-reader actions, controls and changing rows and columns: every
/// frame is linted by the driver, nothing disabled is ever selected, and focus never gets stuck.
#[test]
fn a_storm_of_input_keeps_the_tree_valid_and_the_selection_legal() {
    let all = [
        Key::ArrowDown,
        Key::ArrowUp,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::Home,
        Key::End,
        Key::PageDown,
        Key::Space,
        Key::Enter,
        Key::F2,
        Key::Escape,
        Key::A,
        Key::Tab,
    ];
    let mods = [Modifiers::NONE, Modifiers::NONE, Modifiers::SHIFT, Modifiers::COMMAND, Modifiers::COMMAND | Modifiers::SHIFT];
    for seed in 1..=10u64 {
        let mut r = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let mut u = user(S {
            mode: SelectionMode::Multiple,
            follow: seed % 2 == 0,
            controls: seed % 3 == 0,
            editable: seed % 3 == 1,
            ages: vec![Some(5.0); 30],
            rtl: seed % 4 == 0,
            height: 100.0,
            ..S::default()
        });
        for step in 0..100 {
            let pos = egui::pos2(r.next(600) as f32, r.next(180) as f32);
            match r.next(10) {
                0..=3 => u.chord(mods[r.next(mods.len())], all[r.next(all.len())]),
                4 | 5 => u.click_at(pos),
                6 => u.wheel_at(pos, egui::vec2(r.next(100) as f32 - 50.0, r.next(200) as f32 - 100.0)),
                7 => u.tap_at(pos),
                8 => u.type_text(["a", "r", "c", " ", "3"][r.next(5)]),
                _ => {
                    let (n, odd) = (r.next(30), r.next(5) + 2);
                    u.state_mut().many = Selection::new();
                    u.state_mut().rows = Collection::new((0..n).map(|i| Item::new(i, format!("Row {i}")).disabled(i % odd == 0)).collect());
                    u.state_mut().columns = (0..r.next(6)).map(|i| Column::new(format!("Column {i}")).sortable(i % 2 == 0).width(150.0)).collect();
                    u.settle();
                }
            }
            let s = u.state();
            assert!(many(&u).iter().all(|k| !s.rows.item(k).unwrap().disabled), "seed {seed} step {step}");
        }
        u.tab_to("Before");
        u.tab_to("After");
        assert_eq!(u.state().busy, 0, "seed {seed}: nothing stuck");
    }
}

#[test]
fn an_empty_cell_is_fine_and_says_its_column() {
    let mut u = on_grid(S { editable: true, ages: vec![None; 6], ..S::default() });
    u.spoken();
    u.key(Key::End);
    assert_eq!((active(&u), u.spoken()), (None, vec!["Age".to_owned()]));
}

#[test]
fn speed_a_hundred_thousand_row_grid_stays_fast() {
    // First on a small one: laying out every row would take minutes on the big one, not fail.
    let small = harness(S { rows: numbered(1_000), ..S::default() });
    let laid_out = small.query_all_by_role(Role::Row).count();
    assert!((1..200).contains(&laid_out), "{laid_out} rows laid out");
    let mut h = harness(S { rows: numbered(100_000), mode: SelectionMode::Multiple, many: Selection::from_keys(0..100_000), ..S::default() });
    h.key_press(Key::Tab);
    h.key_press(Key::Tab);
    h.run_steps(3);
    let start = std::time::Instant::now();
    for _ in 0..60 {
        h.event(Event::Key { key: Key::ArrowDown, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE });
        h.step();
    }
    let per = start.elapsed() / 60;
    eprintln!("100k rows, all selected, arrow held: {per:?} per frame");
    assert!(per < std::time::Duration::from_millis(8), "{per:?} per frame");
}

#[test]
fn how_it_was_pressed_is_reported() {
    let mut u = user(S::default());
    u.at("Ada", Action::Click);
    assert_eq!((u.focused().as_deref(), at(&u).as_str()), (Some("People"), "Ada"), "it takes the focus along");
    u.tap("Cleo");
    u.click("Dan");
    u.key(Key::ArrowDown);
    u.key(Key::Space);
    let how = [PointerType::Virtual, PointerType::Touch, PointerType::Mouse, PointerType::Keyboard].map(|p| format!("changed {p:?}"));
    assert_eq!(u.state().log, how);
}
