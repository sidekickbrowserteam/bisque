//! Resizing the columns of a Grid, by mouse, touch, keys and assistive technology. Ported from React
//! Aria (`tableResizingTests.tsx`), React Spectrum (`TableSizing.test.tsx`) and the APG window
//! splitter.

use bisque_test::User;
use bisque_ui::core::locale::Direction;
use bisque_ui::{Button, Collection, Column, ColumnWidths, Grid, GridHandle, Item, Locale, Selection, Sort};
use egui::accesskit::{Action, ActionData, Role};
use egui::{pos2, vec2, CursorIcon, Event, Key, Modifiers, PointerButton, Pos2, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

type U = User<'static, S>;

struct S {
    rows: usize,
    /// How long the text of each row is.
    text: String,
    columns: Vec<Column>,
    widths: ColumnWidths,
    /// Hand the widths to the grid.
    given: bool,
    /// What the app says of all rows.
    all: Option<f32>,
    disabled: bool,
    rtl: bool,
    /// The second column is edited, and each header holds a button.
    controls: bool,
    cover: bool,
    typed: String,
    sort: Option<Sort>,
    many: Selection<usize>,
    log: Vec<String>,
    width: f32,
    resizing: Option<usize>,
    /// What the last frame drew.
    cells: usize,
    hovered: usize,
    cut: usize,
    rows_at: Vec<f32>,
    handles: Vec<Option<GridHandle>>,
}

fn shared() -> Vec<Column> {
    ["Name", "Job", "Age"].map(|c| Column::new(c).sortable(true).resizable(true)).to_vec()
}

fn fixed(n: usize, points: f32) -> Vec<Column> {
    (0..n).map(|i| Column::new(format!("C{i}")).width(points).sortable(true).resizable(true)).collect()
}

impl Default for S {
    fn default() -> Self {
        S {
            rows: 9,
            text: "Some text".into(),
            columns: shared(),
            widths: ColumnWidths::new(),
            given: true,
            all: None,
            disabled: false,
            rtl: false,
            controls: false,
            cover: false,
            typed: String::new(),
            sort: None,
            many: Selection::new(),
            log: Vec::new(),
            width: 580.0,
            resizing: None,
            cells: 0,
            hovered: 0,
            cut: 0,
            rows_at: Vec::new(),
            handles: Vec::new(),
        }
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    ui.set_max_width(s.width);
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let rows = Collection::new((0..s.rows).map(|k| Item::new(k, format!("Row {k}"))).collect());
    (s.cells, s.hovered, s.cut) = (0, 0, 0);
    s.rows_at = vec![f32::NAN; s.columns.len()];
    s.handles = vec![None; s.columns.len()];
    let S { columns, widths, given, all, controls, typed, sort, many, log, cells, hovered, cut, rows_at, handles, text, .. } = s;
    let mut grid = Grid::multiple("People", columns, &rows, many).sort(sort).disabled(s.disabled).row_height(24.0).max_height(200.0);
    if *given {
        grid = grid.widths(widths);
    }
    if let Some(all) = *all {
        grid = grid.content_width(move |_| all);
    }
    let controls = *controls;
    let out = grid.show(
        ui,
        |ui, h| {
            handles[h.column] = h.handle;
            h.text(ui, h.label);
            if controls {
                Button::new(format!("Filter {}", h.label)).show(ui, |ui, _| ui.label("F"));
            }
        },
        |ui, c| {
            *cells += 1;
            *hovered += usize::from(c.hovered);
            rows_at[c.column] = ui.max_rect().left();
            if controls && c.column == 1 {
                if c.edit() {
                    let id = ui.make_persistent_id(("note", c.row.key));
                    ui.add(egui::TextEdit::singleline(typed).id(id).desired_width(60.0));
                    ui.ctx().accesskit_node_builder(id, |n| n.set_label(format!("Note on {}", c.row.label)));
                }
                c.name("Note");
                return;
            }
            let shown = c.text(ui, format!("{text} {}", c.row.key));
            // A whole text is up to a pixel narrower than egui says it would be.
            *cut += usize::from(shown.intrinsic_size().is_some_and(|size| size.x > shown.rect.width() + 1.5));
        },
    );
    if out.changed.is_some() {
        log.push("selected".into());
    }
    if out.sorted {
        log.push("sorted".into());
    }
    if out.resized {
        log.push("resized".into());
    }
    s.resizing = out.resizing;
    Button::new("After").show(ui, |ui, _| ui.label("After"));
    if s.cover {
        egui::Area::new(egui::Id::unique("cover")).fixed_pos(pos2(150.0, 0.0)).show(ui.ctx(), |ui| ui.allocate_space(vec2(100.0, 200.0)));
    }
}

fn user_at(scale: f32, f: impl FnOnce(&mut S)) -> U {
    let mut s = S::default();
    f(&mut s);
    let h = Harness::builder().with_size(vec2(600.0, 420.0)).with_step_dt(1.0 / 60.0).with_pixels_per_point(scale).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn user(f: impl FnOnce(&mut S)) -> U {
    user_at(1.0, f)
}

/// The focus on the header of the first column.
fn on_header(f: impl FnOnce(&mut S)) -> U {
    let mut u = user(f);
    u.tab_to("People");
    u.key(Key::ArrowUp);
    assert_eq!(at(&u), title(&u, 0));
    u
}

fn at(u: &U) -> String {
    u.get_by_role(Role::Grid).accesskit_node().active_descendant().and_then(|n| n.label()).unwrap_or_default()
}

fn title(u: &U, column: usize) -> String {
    u.query_all_by_role(Role::ColumnHeader).nth(column).and_then(|n| n.accesskit_node().label()).unwrap_or_default()
}

fn header(u: &U, column: usize) -> Rect {
    u.query_all_by_role(Role::ColumnHeader).nth(column).expect("a header").rect()
}

fn widths(u: &U) -> Vec<f32> {
    (0..u.state().columns.len()).map(|c| header(u, c).width().round()).collect()
}

fn handle_name(u: &U, column: usize) -> String {
    format!("Resize column {}", title(u, column))
}

fn handle(u: &U, column: usize) -> Rect {
    u.get_by_role_and_label(Role::Slider, &handle_name(u, column)).rect()
}

fn move_to(u: &mut U, to: Pos2) {
    u.harness().event(Event::PointerMoved(to));
    u.settle();
}

/// Press the handle of `column`; returns where.
fn grab(u: &mut U, column: usize) -> Pos2 {
    let from = handle(u, column).center();
    u.press_at(from, PointerButton::Primary);
    from
}

fn drag_by(u: &mut U, column: usize, by: f32) {
    let from = handle(u, column).center();
    u.drag(from, from + vec2(by, 0.0), 4);
}

/// The rows' cells are under their headers.
fn in_line(u: &U) {
    for (column, x) in u.state().rows_at.iter().enumerate().filter(|(_, x)| !x.is_nan()) {
        assert!((header(u, column).left() - x).abs() < 0.6, "column {column}: cells at {x}, header at {:?}", header(u, column));
    }
}

fn is_idle(u: &mut U) -> bool {
    u.frames(12);
    !u.harness().output().viewport_output[&egui::ViewportId::ROOT].repaint_delay.is_zero()
}

// --- the pointer ------------------------------------------------------------------------------

/// "dragging the resizer works - desktop", "resizing the starter column will preserve fr column
/// ratios to the right", "resizing the last column will lock columns to pixels to the left".
#[test]
fn react_aria_a_drag_moves_the_edge_with_the_pointer() {
    for scale in [1.0, 2.0] {
        let mut u = user_at(scale, |_| {});
        let before = widths(&u);
        let from = grab(&mut u, 1);
        assert_eq!((u.state().resizing, u.state().widths.is_empty()), (Some(1), true), "nothing has moved yet");
        let off = header(&u, 1).right() - from.x;
        for x in [3.0, 40.4, 111.7, -20.0, -60.0] {
            move_to(&mut u, from + vec2(x, 0.0));
            assert!((header(&u, 1).right() - (from.x + x) - off).abs() <= 1.0, "the edge is under the pointer");
            assert_eq!(widths(&u)[0], before[0], "what is before it stays");
            in_line(&u);
            assert!(u.state().log.is_empty(), "not over yet");
        }
        u.release_at(from - vec2(60.0, 0.0), PointerButton::Primary);
        assert_eq!((u.state().log.clone(), u.state().resizing), (vec!["resized".to_owned()], None));
        let now = widths(&u);
        assert_eq!(now[1], before[1] - 60.0);
        assert!((now[0] + now[1] + now[2] - 580.0).abs() < 2.0, "the last one takes the rest: {now:?}");
        assert!(is_idle(&mut u));
    }
}

/// "onResize end called with values even if no resizing took place": here only if there is
/// something to save.
#[test]
fn a_click_on_a_handle_does_nothing_and_the_rest_of_the_header_sorts() {
    let mut u = user(|_| {});
    let on = handle(&u, 0);
    u.click_at(on.center());
    u.click_at(pos2(on.right() - 1.0, on.center().y));
    u.tap_at(on.center());
    assert!(u.state().log.is_empty() && u.state().widths.is_empty() && u.state().sort.is_none(), "{:?}", u.state().log);
    u.click_at(pos2(on.left() - 2.0, on.center().y));
    assert_eq!(u.state().sort.map(|s| s.column), Some(0));
    u.tap_at(pos2(on.right() + 2.0, on.center().y));
    assert_eq!(u.state().sort.map(|s| s.column), Some(1));
    // All in one frame, by a finger: the header isn't pressed either.
    let to = handle(&u, 2).center();
    let button = |pressed| Event::PointerButton { pos: to, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    u.one_frame([Event::PointerMoved(to), button(true), button(false), Event::PointerGone]);
    assert_eq!(u.state().sort.map(|s| s.column), Some(1));
}

/// "dragging the resizer works - mobile" (touch).
#[test]
fn react_spectrum_a_finger_drags_it() {
    let mut u = user(|_| {});
    let from = handle(&u, 0).center();
    u.touch_down(from);
    for i in 1..=5 {
        u.touch_move(from + vec2(10.0 * i as f32, 3.0 * i as f32));
    }
    assert_eq!(widths(&u)[0], 243.0);
    u.touch_up(from + vec2(50.0, 15.0));
    assert_eq!((widths(&u)[0], u.state().log.clone()), (243.0, vec!["resized".to_owned()]));
    // The platform takes the touch away: it stays as it is.
    let from = handle(&u, 0).center();
    u.touch_down(from);
    u.touch_move(from + vec2(-30.0, 0.0));
    u.harness().event(Event::PointerGone);
    u.settle();
    assert_eq!((u.state().resizing, u.state().log.len()), (None, 2));
    u.touch_move(from + vec2(90.0, 0.0));
    assert_eq!(widths(&u)[0], 213.0);
}

/// "cannot resize to be less than a minWidth", "… more than a maxWidth", and back.
#[test]
fn react_aria_it_keeps_to_the_limits_and_the_cursor_says_which_way() {
    for rtl in [false, true] {
        let columns = vec![Column::new("A").at_least(100.0).at_most(300.0).resizable(true), Column::new("B")];
        let mut u = user(|s| (s.columns, s.rtl) = (columns, rtl));
        let icon = |u: &mut U| u.harness().output().platform_output.cursor_icon;
        let on = handle(&u, 0).center();
        u.hover_at(on);
        let [wider, narrower] = if rtl { [CursorIcon::ResizeWest, CursorIcon::ResizeEast] } else { [CursorIcon::ResizeEast, CursorIcon::ResizeWest] };
        assert!(u.state().handles[0].is_some_and(|h| h.hovered && !h.dragged));
        let from = grab(&mut u, 0);
        let sign = if rtl { -1.0 } else { 1.0 };
        for (by, width, shows) in [(-400.0, 100.0, wider), (-100.0, 190.0, CursorIcon::ResizeColumn), (400.0, 300.0, narrower)] {
            move_to(&mut u, from + vec2(by * sign, 300.0));
            assert_eq!((widths(&u)[0], icon(&mut u)), (width, shows), "rtl {rtl}, by {by}");
        }
        assert!(u.state().handles[0].is_some_and(|h| h.dragged && !h.hovered));
        u.release_at(from, PointerButton::Primary);
        u.hover("After");
        assert!(!matches!(icon(&mut u), CursorIcon::ResizeColumn | CursorIcon::ResizeEast | CursorIcon::ResizeWest));
    }
}

#[test]
fn right_to_left_the_handle_is_on_the_left_and_dragging_left_widens() {
    let mut u = user(|s| s.rtl = true);
    let (on, head) = (handle(&u, 0), header(&u, 0));
    assert!((head.left() - on.left() - 4.0).abs() < 0.1, "{on:?} {head:?}");
    drag_by(&mut u, 0, -50.0);
    assert_eq!(widths(&u)[0], 243.0);
    assert_eq!(header(&u, 0).right(), head.right());
    in_line(&u);
}

/// Scrolled sideways, also while an edge is held, and to the end, where narrowing leaves less to
/// scroll.
#[test]
fn the_edge_stays_under_the_pointer_when_the_columns_scroll() {
    for rtl in [false, true] {
        let mut u = user(|s| (s.columns, s.rtl) = (fixed(8, 150.0), rtl));
        let sign = if rtl { -1.0 } else { 1.0 };
        let over = header(&u, 0).center();
        let rows = over + vec2(0.0, 50.0);
        u.wheel_at(rows, vec2(-300.0 * sign, 0.0));
        u.frames(30);
        in_line(&u);
        let end = |u: &U, c: usize| if rtl { header(u, c).left() } else { header(u, c).right() };
        let column = 3;
        let from = grab(&mut u, column);
        let off = end(&u, column) - from.x;
        move_to(&mut u, from + vec2(30.0 * sign, 60.0));
        assert_eq!(widths(&u)[column], 180.0);
        // The wheel turns meanwhile.
        let held = from + vec2(30.0 * sign, 60.0);
        u.wheel_at(held, vec2(-40.0 * sign, 0.0));
        u.frames(30);
        assert!((end(&u, column) - held.x - off).abs() <= 1.0, "rtl {rtl}: {} for {}", end(&u, column), held.x + off);
        in_line(&u);
        u.release_at(held, PointerButton::Primary);
        // To the end.
        u.wheel_at(rows, vec2(-9000.0 * sign, 0.0));
        u.frames(40);
        let from = grab(&mut u, 7);
        let off = end(&u, 7) - from.x;
        for by in [10.0, 30.0, 60.0, 80.0, 40.0] {
            let to = from - vec2(by * sign, 0.0);
            u.harness().event(Event::PointerMoved(to));
            for _ in 0..4 {
                u.frames(1);
                assert!((end(&u, 7) - to.x - off).abs() <= 1.0, "rtl {rtl}: it ran away from the pointer");
                in_line(&u);
            }
        }
        u.harness().event(Event::PointerButton { pos: from, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
        for _ in 0..4 {
            u.frames(1);
            in_line(&u);
        }
        assert!(is_idle(&mut u));
    }
}

/// egui turns the wheel after the rows are drawn: the header goes with them, not ahead of them.
#[test]
fn the_header_goes_with_the_rows_while_the_wheel_turns() {
    for rtl in [false, true] {
        let mut u = user(|s| (s.columns, s.rtl) = (fixed(8, 150.0), rtl));
        let sign = if rtl { -1.0 } else { 1.0 };
        let over = header(&u, 0).center() + vec2(0.0, 50.0);
        u.harness().event(Event::PointerMoved(over));
        let mut moved = 0;
        for by in [-300.0, 120.0, -9000.0, 9000.0] {
            u.harness().event(Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(by * sign, 0.0),
                modifiers: Modifiers::NONE,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
            });
            for _ in 0..20 {
                let was = u.state().rows_at.clone();
                u.harness().step();
                in_line(&u);
                moved += usize::from(was != u.state().rows_at);
            }
        }
        assert!(moved > 12, "rtl {rtl}: it scrolled on {moved} frames");
    }
}

#[test]
fn a_pointer_that_leaves_the_window_still_drags_and_a_lost_one_ends_it() {
    let mut u = user(|_| {});
    let from = grab(&mut u, 0);
    move_to(&mut u, from + vec2(20.0, 0.0));
    u.pointer_gone();
    assert_eq!((widths(&u)[0], u.state().resizing), (213.0, Some(0)), "the button is still held");
    move_to(&mut u, from + vec2(2000.0, -300.0));
    assert_eq!(widths(&u)[0], 2193.0, "outside of the window");
    move_to(&mut u, from + vec2(40.0, 0.0));
    u.blur_window();
    assert_eq!((widths(&u)[0], u.state().resizing, u.state().log.len()), (233.0, None, 1));
    u.focus_window();
    move_to(&mut u, from + vec2(90.0, 0.0));
    assert_eq!(widths(&u)[0], 233.0, "it was let go");
}

#[test]
fn escape_gives_up_a_drag_and_nothing_else() {
    let mut u = user(|s| s.many = Selection::from_keys([1, 2]));
    let before = widths(&u);
    let from = grab(&mut u, 0);
    move_to(&mut u, from + vec2(70.0, 0.0));
    assert_ne!(widths(&u), before);
    u.key(Key::Escape);
    assert_eq!((widths(&u), u.state().widths.is_empty(), u.state().resizing), (before.clone(), true, None));
    assert!(u.state().many.is_several(), "the selection is still there");
    move_to(&mut u, from + vec2(90.0, 0.0));
    u.release_at(from + vec2(90.0, 0.0), PointerButton::Primary);
    assert_eq!((widths(&u), u.state().log.len()), (before, 0));
}

/// "can handle removing a column", "can remove and re-add the resized column".
#[test]
fn react_aria_columns_come_and_go() {
    let mut u = user(|_| {});
    drag_by(&mut u, 1, 50.0);
    let name = u.state_mut().columns.remove(0);
    u.settle();
    assert_eq!(widths(&u)[0], 243.0, "a width belongs to the column, not to its place");
    let job = u.state_mut().columns.remove(0);
    u.settle();
    u.state_mut().columns = vec![name, job, Column::new("New").resizable(true)];
    u.settle();
    assert_eq!(widths(&u)[1], 243.0, "it comes back as it was");
    // One goes away under the pointer.
    let from = grab(&mut u, 1);
    move_to(&mut u, from + vec2(10.0, 0.0));
    let said = u.state().log.len();
    u.state_mut().columns.remove(1);
    u.settle();
    assert_eq!((u.state().resizing, u.state().log.len()), (None, said + 1));
    let before = widths(&u);
    move_to(&mut u, from + vec2(-60.0, 0.0));
    u.release_at(from, PointerButton::Primary);
    assert_eq!(widths(&u), before, "the others don't follow the pointer");
    // One in front of it goes away: the same one is dragged, and its edge comes to the pointer.
    u.state_mut().columns = shared();
    u.settle();
    let from = grab(&mut u, 1);
    move_to(&mut u, from + vec2(5.0, 0.0));
    u.state_mut().columns.remove(0);
    u.settle();
    assert_eq!(u.state().resizing, Some(0));
    assert!((header(&u, 0).right() - from.x - 13.0).abs() <= 1.0, "{:?} for {from:?}", header(&u, 0));
    u.release_at(from + vec2(5.0, 0.0), PointerButton::Primary);
}

#[test]
fn a_double_press_fits_the_column_to_what_is_in_view() {
    for rtl in [false, true] {
        let mut u = user(|s| (s.text, s.rtl) = ("A text that is much too long for it".into(), rtl));
        let on = handle(&u, 0).center();
        assert!(u.state().cut > 0);
        u.click_at(on);
        u.click_at(on);
        let fits = widths(&u)[0];
        assert_eq!(u.state().log, ["resized"], "rtl {rtl}");
        u.state_mut().columns.truncate(1);
        u.settle();
        assert_eq!((widths(&u)[0], u.state().cut), (fits, 0), "nothing is cut off");
        u.state_mut().widths.set("Name", fits - 12.0);
        u.settle();
        assert!(u.state().cut > 0, "and it is no wider than that");
    }
    // The header counts too, and what the app knows of the other rows.
    let mut u = user(|s| (s.text, s.columns[0]) = ("x".into(), Column::new("A title that is long, and not cut").resizable(true)));
    let on = handle(&u, 0).center();
    u.click_at(on);
    u.click_at(on);
    assert!(widths(&u)[0] > 150.0, "{:?}", widths(&u));
    let mut u = user(|s| s.all = Some(321.2));
    let on = handle(&u, 0).center();
    u.click_at(on);
    u.click_at(on);
    assert_eq!(widths(&u)[0], 322.0);
}

#[test]
fn something_over_the_header_is_not_pressed_through() {
    let mut u = user(|s| s.cover = true);
    let from = handle(&u, 0).center();
    assert!((150.0..250.0).contains(&from.x));
    u.drag(from, from + vec2(60.0, 0.0), 3);
    assert!(u.state().widths.is_empty() && u.state().handles[0].is_some_and(|h| !h.hovered));
}

#[test]
fn rows_are_neither_selected_nor_pointed_at_by_a_drag_that_ends_on_them() {
    let mut u = user(|_| {});
    let from = grab(&mut u, 0);
    let to = from + vec2(40.0, 70.0);
    move_to(&mut u, to);
    assert_eq!(u.state().hovered, 0);
    u.release_at(to, PointerButton::Primary);
    assert_eq!((u.state().log.clone(), u.state().hovered), (vec!["resized".to_owned()], 3), "pointed at once it is let go");
    assert_eq!(u.focused().as_deref(), Some("People"), "a press on the grid gives it the focus");
}

#[test]
fn pressing_a_handle_ends_an_edit_and_keeps_what_was_typed() {
    let mut u = user(|s| s.controls = true);
    u.tab_to("People");
    u.key(Key::ArrowRight);
    u.key(Key::F2);
    u.type_text("abc");
    assert_eq!(u.focused().as_deref(), Some("Note on Row 0"));
    drag_by(&mut u, 0, 30.0);
    assert_eq!((u.state().typed.as_str(), u.focused().as_deref(), widths(&u)[0]), ("abc", Some("People"), 223.0));
    // And back into the cell, which is elsewhere now.
    u.key(Key::F2);
    assert_eq!(u.focused().as_deref(), Some("Note on Row 0"));
}

// --- keys ---------------------------------------------------------------------------------------

/// "arrow keys the resizer works", "can exit resize via Enter".
#[test]
fn react_spectrum_the_arrows_resize_and_enter_keeps_it() {
    let mut u = on_header(|_| {});
    u.key(Key::F2);
    assert_eq!((u.focused_role(), u.state().resizing), (Some(Role::Slider), Some(0)));
    assert!(u.state().handles[0].is_some_and(|h| h.focused && h.focus_visible));
    for (key, width) in [
        (Key::ArrowRight, 203.0),
        (Key::ArrowUp, 213.0),
        (Key::ArrowLeft, 203.0),
        (Key::ArrowDown, 193.0),
        (Key::PageUp, 243.0),
        (Key::PageDown, 193.0),
        (Key::Home, 80.0),
        (Key::End, 80.0),
    ] {
        u.key(key);
        assert_eq!(widths(&u)[0], width, "{key:?}");
    }
    u.chord(Modifiers::SHIFT, Key::ArrowRight);
    assert_eq!(widths(&u)[0], 130.0);
    u.hold(Key::ArrowRight, 3);
    u.let_go(Key::ArrowRight);
    assert_eq!(widths(&u)[0], 170.0, "held down");
    assert!(u.state().log.is_empty());
    u.key(Key::Enter);
    assert_eq!((u.focused().as_deref(), at(&u).as_str(), u.state().log.clone()), (Some("People"), "Name", vec!["resized".to_owned()]));
    u.key(Key::ArrowRight);
    assert_eq!((at(&u).as_str(), widths(&u)[0]), ("Job", 170.0), "the arrows are the grid's again");
    assert!(is_idle(&mut u));
}

#[test]
fn escape_gives_the_width_back_and_goes_back_to_the_header() {
    let mut u = on_header(|_| {});
    u.state_mut().many = Selection::from_keys([1]);
    u.settle();
    let before = widths(&u);
    for last in [Key::Escape, Key::F2] {
        u.key(Key::F2);
        u.key(Key::PageUp);
        assert_ne!(widths(&u), before);
        u.key(last);
        assert_eq!((u.focused().as_deref(), at(&u).as_str()), (Some("People"), "Name"));
        assert_eq!(widths(&u) == before, last == Key::Escape, "{last:?}");
    }
    assert_eq!(u.state().log, ["resized"]);
    assert!(!u.state().many.is_empty());
}

/// "can exit resize via Tab", "can exit resize via shift Tab". Unlike there the focus goes on.
#[test]
fn react_spectrum_tab_keeps_the_width() {
    for back in [false, true] {
        let mut u = on_header(|_| {});
        u.key(Key::F2);
        u.key(Key::ArrowRight);
        if back {
            u.shift_tab();
        } else {
            u.tab();
        }
        assert_eq!(u.focused().as_deref(), Some(if back { "People" } else { "After" }));
        assert_eq!((widths(&u)[0], u.state().log.clone()), (203.0, vec!["resized".to_owned()]));
    }
}

#[test]
fn enter_sorts_where_it_can_and_else_goes_to_the_handle() {
    let mut u = on_header(|s| s.columns[1] = Column::new("Job").resizable(true));
    u.key(Key::Enter);
    assert_eq!((u.state().log.clone(), u.state().resizing), (vec!["sorted".to_owned()], None));
    u.key(Key::ArrowRight);
    // Held down it doesn't leave again.
    u.hold(Key::Enter, 3);
    u.let_go(Key::Enter);
    assert_eq!((u.state().resizing, u.state().log.len()), (Some(1), 1));
}

#[test]
fn keys_of_one_frame_act_in_their_order() {
    let event = |key, pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
    let press = |key| [event(key, true), event(key, false)];
    let mut u = on_header(|_| {});
    u.one_frame([Key::F2, Key::Home, Key::ArrowRight, Key::ArrowRight, Key::Enter, Key::ArrowRight].into_iter().flat_map(press));
    assert_eq!((widths(&u)[0], at(&u).as_str(), u.state().log.len()), (100.0, "Job", 1));
    u.one_frame([Key::F2, Key::ArrowRight, Key::Escape, Key::F2, Key::ArrowLeft].into_iter().flat_map(press));
    assert_eq!((u.state().resizing, widths(&u)[1]), (Some(1), 230.0));
    u.key(Key::Escape);
    assert_eq!(widths(&u)[1], 240.0, "from when it was entered the last time");
    // One key in each frame, with none in between.
    for (last, width) in [(Key::Escape, 240.0), (Key::Enter, 250.0)] {
        for key in [Key::F2, Key::ArrowRight, last] {
            u.harness().input_mut().events.extend(press(key));
            u.frames(1);
        }
        u.settle();
        assert_eq!((widths(&u)[1], u.focused().as_deref()), (width, Some("People")), "{last:?}");
    }
    u.harness().input_mut().events.extend(press(Key::F2));
    u.frames(1);
    u.harness().input_mut().events.extend(press(Key::Escape));
    u.settle();
    assert_eq!((u.focused().as_deref(), at(&u).as_str()), (Some("People"), "Job"));
    // The frame after F2 the handle has the focus, but egui hasn't seen it with that yet: an arrow
    // must not go to the button below, and Escape gives back what the frame of F2 did.
    u.key(Key::ArrowLeft);
    let before = widths(&u)[0];
    u.harness().input_mut().events.extend(press(Key::F2));
    u.frames(1);
    u.harness().input_mut().events.extend(press(Key::ArrowDown));
    u.settle();
    assert_eq!((u.focused_role(), widths(&u)[0]), (Some(Role::Slider), before - 10.0));
    u.key(Key::Escape);
    u.harness().input_mut().events.extend([Key::F2, Key::ArrowRight].into_iter().flat_map(press));
    u.frames(1);
    assert_eq!(widths(&u)[0], before + 10.0);
    u.harness().input_mut().events.extend(press(Key::Escape));
    u.settle();
    assert_eq!((widths(&u)[0], u.focused().as_deref()), (before, Some("People")));
}

#[test]
fn right_to_left_the_arrows_move_the_edge_where_they_point() {
    let mut u = on_header(|s| s.rtl = true);
    u.key(Key::F2);
    u.key(Key::ArrowLeft);
    assert_eq!(widths(&u)[0], 203.0);
    u.key(Key::ArrowRight);
    u.key(Key::ArrowRight);
    assert_eq!(widths(&u)[0], 183.0);
}

#[test]
fn space_fits_and_escape_gives_that_back_too() {
    let mut u = on_header(|s| s.all = Some(250.0));
    u.key(Key::F2);
    u.key(Key::Space);
    assert_eq!((widths(&u)[0], u.state().log.len()), (250.0, 0));
    u.key(Key::Escape);
    assert_eq!((widths(&u)[0], u.state().log.len()), (193.0, 0));
    u.key(Key::F2);
    u.key(Key::Space);
    u.key(Key::Enter);
    assert_eq!((widths(&u)[0], u.state().log.clone()), (250.0, vec!["resized".to_owned()]));
}

#[test]
fn an_edge_out_of_view_is_brought_into_view() {
    let mut u = on_header(|s| s.columns = fixed(2, 900.0));
    let grid = u.get_by_role(Role::Grid).rect();
    assert!(!grid.contains_rect(handle(&u, 0)));
    u.key(Key::F2);
    assert!(grid.expand(0.5).contains_rect(handle(&u, 0)), "{:?} in {grid:?}", handle(&u, 0));
    for _ in 0..5 {
        u.key(Key::PageUp);
    }
    assert!(grid.expand(0.5).contains_rect(handle(&u, 0)), "and it stays there");
    in_line(&u);
}

/// The header's own controls come first, the handle after them.
#[test]
fn a_header_with_controls_has_its_handle_after_them() {
    let mut u = on_header(|s| s.controls = true);
    u.key(Key::F2);
    assert_eq!(u.focused().as_deref(), Some("Filter Name"));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Resize column Name"));
    u.key(Key::ArrowRight);
    u.key(Key::Enter);
    assert_eq!((widths(&u)[0], u.focused().as_deref()), (203.0, Some("People")));
}

#[test]
fn a_column_that_goes_away_under_the_focus_is_not_replaced_by_the_next() {
    let mut u = on_header(|_| {});
    u.key(Key::F2);
    u.key(Key::ArrowRight);
    u.state_mut().columns.remove(0);
    u.settle();
    assert_eq!((u.focused().as_deref(), u.state().resizing, u.state().log.len()), (Some("People"), None, 1));
    u.key(Key::F2);
    u.state_mut().columns.clear();
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("People"));
}

// --- assistive technology ---------------------------------------------------------------------

#[test]
fn a_screen_reader_resizes_without_the_keyboard() {
    let mut u = user(|s| (s.all, s.columns[2]) = (Some(222.0), Column::new("Age").at_most(300.0).resizable(true)));
    {
        let node = u.get_by_role_and_label(Role::Slider, "Resize column Age");
        let node = node.accesskit_node();
        let node = node.data();
        assert_eq!((node.value(), node.numeric_value()), (Some("193 pixels"), Some(193.0)));
        assert_eq!((node.min_numeric_value(), node.max_numeric_value()), (Some(80.0), Some(300.0)));
        assert_eq!((node.numeric_value_step(), node.numeric_value_jump()), (Some(10.0), Some(50.0)));
    }
    let name = "Resize column Name";
    assert_eq!(u.find(name).accesskit_node().data().max_numeric_value(), Some(9_007_199_254_740_991.0));
    u.at(name, Action::Increment);
    assert_eq!((widths(&u)[0], u.state().log.len()), (203.0, 1));
    u.at(name, Action::Decrement);
    u.at_with(name, Action::SetValue, Some(ActionData::NumericValue(151.0)));
    assert_eq!(widths(&u)[0], 151.0);
    u.at_with(name, Action::SetValue, Some(ActionData::Value("180".into())));
    assert_eq!(widths(&u)[0], 180.0);
    u.at_with(name, Action::SetValue, Some(ActionData::Value("wide".into())));
    assert_eq!((widths(&u)[0], u.state().log.len()), (180.0, 4));
    u.at(name, Action::Click);
    assert_eq!((widths(&u)[0], u.state().log.len()), (222.0, 5));
    assert!(u.state().sort.is_none() && u.focused().as_deref() != Some("People"), "nothing else happened");
    u.at(name, Action::Focus);
    assert_eq!((u.focused().as_deref(), u.state().resizing), (Some(name), Some(0)));
    u.at(name, Action::Increment);
    assert_eq!(u.state().log.len(), 5, "with the focus on it it can still be given back");
    u.key(Key::Escape);
    assert_eq!(widths(&u)[0], 222.0);
    assert!(u.state().log.iter().all(|l| l == "resized"));
}

#[test]
fn a_screen_reader_hears_each_step_and_nothing_of_a_drag() {
    let mut u = on_header(|_| {});
    u.key(Key::F2);
    u.spoken();
    u.key(Key::ArrowRight);
    let said = u.spoken();
    assert_eq!(said.iter().filter(|s| s.contains("203 pixels")).count(), 1, "{said:?}");
    u.key(Key::Enter);
    u.spoken();
    drag_by(&mut u, 1, 60.0);
    let said = u.spoken();
    assert!(said.iter().all(|s| !s.contains("pixel")), "{said:?}");
}

#[test]
fn a_header_that_can_be_resized_says_how() {
    let u = on_header(|_| {});
    let hint = |c: usize| u.query_all_by_role(Role::ColumnHeader).nth(c).and_then(|n| n.accesskit_node().description());
    assert_eq!((hint(0).as_deref(), hint(1)), (Some("Press F2 to resize."), None));
}

// --- the app's part -----------------------------------------------------------------------------

#[test]
fn a_grid_without_widths_is_as_it_was() {
    let look = |u: &U| (widths(u), u.query_all_by_role(Role::Slider).count(), u.state().handles.iter().flatten().count());
    let mut u = user(|s| s.given = false);
    assert_eq!(look(&u), (vec![193.0; 3], 0, 0));
    let edge = header(&u, 0).right_center();
    u.click_at(edge - vec2(5.0, 0.0));
    assert_eq!(u.state().sort.map(|s| s.column), Some(0), "the whole header sorts");
    // Widths, but nothing that can be resized: a header that does nothing is not focused.
    let mut u = user(|s| s.columns = ["A", "B"].map(Column::new).to_vec());
    assert_eq!(look(&u), (vec![290.0; 2], 0, 0));
    u.tab_to("People");
    u.key(Key::ArrowUp);
    assert_eq!(at(&u), "Some text 0");
    u.key(Key::F2);
    assert_eq!(u.focused().as_deref(), Some("People"));
}

/// On every frame the grid and what is below it stay as large and where they are.
#[test]
fn nothing_around_the_grid_moves() {
    let place = |u: &U| (u.get_by_role(Role::Grid).rect(), u.rect("After"));
    let before = place(&user(|s| (s.columns, s.given) = (fixed(6, 120.0), false)));
    let mut u = user(|s| s.columns = fixed(6, 120.0));
    assert_eq!(place(&u), before, "the same as without handles");
    let from = handle(&u, 1).center();
    let button = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    let moves = (0..30).map(|i| Event::PointerMoved(from + vec2(if i < 15 { 25.0 } else { -25.0 } * i as f32, 0.0)));
    for event in [button(from, true)].into_iter().chain(moves).chain([button(from, false)]) {
        u.harness().event(event);
        u.frames(1);
        assert_eq!(place(&u), before);
    }
}

/// "should handle default pixel widths", and widths the app kept.
#[test]
fn saved_widths_are_put_back_by_the_columns_keys() {
    let mut u = user(|_| {});
    drag_by(&mut u, 0, 37.0);
    let saved: Vec<(String, f32)> = u.state().widths.iter().map(|(k, w)| (k.to_owned(), w)).collect();
    assert_eq!(saved, [("Name".to_owned(), 230.0)]);
    let titled = vec![Column::new("Alter"), Column::new("Der Name").key("Name").resizable(true)];
    let mut u = user(|s| (s.widths, s.columns) = (saved.into_iter().collect(), titled));
    assert_eq!(widths(&u), [350.0, 230.0]);
    // Changed or cleared by the app at any time.
    u.state_mut().widths.set("Name", 5000.0);
    u.settle();
    assert_eq!(widths(&u)[1], 5000.0);
    u.state_mut().widths.clear();
    u.settle();
    assert_eq!(widths(&u), [290.0; 2]);
    assert!(u.state().log.is_empty(), "the app did that");
}

#[test]
fn a_disabled_grid_keeps_its_widths_and_has_no_working_handle() {
    let mut u = user(|s| (s.disabled, s.widths) = (true, [("Name", 150.0)].into_iter().collect()));
    drag_by(&mut u, 0, 60.0);
    u.at("Resize column Name", Action::Increment);
    assert_eq!((widths(&u)[0], u.state().log.len()), (150.0, 0));
    assert!(u.find("Resize column Name").accesskit_node().is_disabled());
    // Disabled while it is dragged.
    let mut u = user(|_| {});
    let from = grab(&mut u, 0);
    move_to(&mut u, from + vec2(10.0, 0.0));
    u.state_mut().disabled = true;
    u.settle();
    move_to(&mut u, from + vec2(50.0, 0.0));
    assert_eq!((widths(&u)[0], u.state().resizing), (203.0, None));
}

/// WCAG 2.2, 2.5.8: 24 points for the handle, and as much left of the header to sort by.
#[test]
fn handles_and_what_is_left_of_the_headers_are_large_enough() {
    let mut u = user(|s| s.columns = fixed(4, 10.0));
    assert_eq!(widths(&u), [52.0; 4]);
    for c in 0..4 {
        let on = handle(&u, c);
        assert_eq!((on.width(), on.height()), (24.0, 24.0));
        let from = if c == 0 { header(&u, c).left() } else { handle(&u, c - 1).right() };
        assert!(on.left() - from >= 24.0, "column {c}");
        u.click_at(pos2(from + 12.0, on.center().y));
        assert_eq!(u.state().sort.map(|s| s.column), Some(c));
    }
    // An app that says so can go below, and none is lost.
    let mut u = user(|s| s.columns = (0..3).map(|i| Column::new(format!("C{i}")).width(50.0).at_least(0.0).resizable(true)).collect());
    drag_by(&mut u, 1, -200.0);
    assert_eq!(widths(&u), [50.0, 0.0, 50.0]);
    drag_by(&mut u, 1, 60.0);
    assert!(widths(&u)[1] > 40.0, "{:?}", widths(&u));
}

// --- stress and cost ----------------------------------------------------------------------------

#[test]
fn a_storm_of_everything_keeps_the_columns_in_line() {
    let mut x = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n as u64) as usize
    };
    for rtl in [false, true] {
        let mut u = user(|s| (s.columns, s.rtl, s.controls) = (fixed(7, 130.0), rtl, true));
        for round in 0..400 {
            let pos = pos2(next(640) as f32 - 20.0, 20.0 + next(120) as f32);
            match next(12) {
                0 | 1 => u.press_at(pos, PointerButton::Primary),
                2 => u.release_at(pos, PointerButton::Primary),
                3..=5 => move_to(&mut u, pos),
                6 => {
                    u.wheel_at(pos, vec2(next(400) as f32 - 200.0, next(100) as f32 - 50.0));
                    // Until it has scrolled the header is a frame ahead of the rows.
                    u.frames(30);
                }
                7 => u.key([Key::F2, Key::Enter, Key::Escape, Key::Tab][next(4)]),
                8 | 9 => u.key([Key::ArrowUp, Key::ArrowLeft, Key::ArrowRight, Key::Space, Key::Home, Key::PageUp][next(6)]),
                10 => u.pointer_gone(),
                _ => {
                    let (from, to) = (next(7), next(7));
                    let columns = &mut u.state_mut().columns;
                    let (a, b) = (from % columns.len(), to % columns.len());
                    columns.swap(a, b);
                    u.settle();
                }
            }
            in_line(&u);
            for w in widths(&u) {
                assert!(w >= 52.0, "round {round}: {:?}", widths(&u));
            }
        }
        u.release_at(pos2(1.0, 1.0), PointerButton::Primary);
        u.pointer_gone();
        assert!(u.state().resizing.is_none() || u.focused_role() == Some(Role::Slider));
    }
}

/// While dragging, as when nothing happens, only the rows in view are laid out.
#[test]
fn speed_dragging_in_ten_thousand_rows_costs_no_more_than_the_rows_in_view() {
    let columns: Vec<Column> = (0..12).map(|i| Column::new(format!("C{i}")).width(90.0).resizable(true)).collect();
    let mut s = S { rows: 10_000, columns, ..S::default() };
    s.widths.set("C1", 100.0);
    let mut h = Harness::builder().with_size(vec2(600.0, 420.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    h.run_steps(5);
    // The mean of 120 frames, the best of five times.
    let time = |h: &mut Harness<'static, S>, event: &dyn Fn(usize) -> Event| {
        let once = |h: &mut Harness<'static, S>| {
            let start = std::time::Instant::now();
            for i in 0..120 {
                h.event(event(i));
                h.step();
            }
            start.elapsed() / 120
        };
        (0..5).map(|_| once(h)).min().unwrap_or_default()
    };
    let mut at = h.get_by_role_and_label(Role::Slider, "Resize column C1").rect().center();
    at.y += 0.5;
    h.state_mut().given = false;
    let without = time(&mut h, &|i| Event::PointerMoved(at + vec2(0.0, (i % 2) as f32)));
    h.state_mut().given = true;
    let still = time(&mut h, &|i| Event::PointerMoved(at + vec2(0.0, (i % 2) as f32)));
    let cells = h.state().cells;
    h.event(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    let moving = time(&mut h, &|i| Event::PointerMoved(at + vec2((i % 60) as f32, 0.0)));
    assert_eq!(h.state().resizing, Some(1));
    assert!(h.state().cells <= cells && cells <= 12 * 12, "{} cells laid out, {cells} before", h.state().cells);
    eprintln!("10,000 rows of 12: {without:?} per frame without widths, {still:?} with them, {moving:?} while dragging an edge");
    assert!(moving < std::time::Duration::from_millis(16) && moving < still * 3 + std::time::Duration::from_millis(2), "{moving:?} for {still:?}");
}
