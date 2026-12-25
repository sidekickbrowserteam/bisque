use super::*;
use crate::collection::Item;
use crate::selection::SelectionMode;
use proptest::prelude::*;

use listbox::Key as L;
use Key::{End, Home, Next, Prev, Row};

const NONE: Modifiers = Modifiers { shift: false, toggle: false };
const SHIFT: Modifiers = Modifiers { shift: true, toggle: false };
const CTRL: Modifiers = Modifiers { shift: false, toggle: true };

struct T {
    rows: Collection<usize>,
    sortable: Vec<bool>,
    mode: SelectionMode,
    actions: bool,
    grid: Grid<usize>,
    selection: Selection<usize>,
}

fn rows(n: usize, off: &[usize]) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, format!("{} {i}", ["Ann", "Bob", "Cid"][i % 3])).disabled(off.contains(&i))).collect())
}

impl T {
    /// Three columns, the last one sortable if `header`.
    fn new(rows: Collection<usize>, header: bool) -> Self {
        let mut t =
            T { rows, sortable: vec![false, false, header], mode: SelectionMode::Multiple, actions: false, grid: Grid::default(), selection: Selection::new() };
        t.focus_in();
        t
    }
    fn with<R>(&mut self, f: impl FnOnce(&mut Grid<usize>, &Props<'_, usize>, &mut Selection<usize>) -> R) -> R {
        let selection = SelectionConfig { mode: self.mode, ..SelectionConfig::MULTIPLE };
        let props = Props { rows: &self.rows, sortable: &self.sortable, enter_header: false, selection, page: 3, actions: self.actions };
        f(&mut self.grid, &props, &mut self.selection)
    }
    fn focus_in(&mut self) {
        self.with(|g, p, s| {
            g.sync(p);
            g.focus_in(p, s);
        });
    }
    fn sync(&mut self) -> bool {
        self.with(|g, p, _| g.sync(p))
    }
    fn key(&mut self, key: Key) -> Outcome<usize> {
        self.key_with(key, NONE)
    }
    fn key_with(&mut self, key: Key, m: Modifiers) -> Outcome<usize> {
        self.with(|g, p, s| g.key(p, s, key, m))
    }
    /// The current row (`None`: the header) and column.
    fn at(&self) -> (Option<usize>, usize) {
        let c = self.grid.active().expect("a current cell");
        (c.row, c.column)
    }
    fn chosen(&self) -> Vec<usize> {
        self.selection.keys_in_order(&self.rows, &SelectionConfig::MULTIPLE).copied().collect()
    }
}

#[test]
fn apg_left_right_home_and_end_stay_in_the_row_and_stop_at_its_ends() {
    let mut t = T::new(rows(4, &[]), false);
    assert_eq!(t.at(), (Some(0), 0));
    for (key, column) in [(Prev, 0), (Next, 1), (Next, 2), (Next, 2), (Home, 0), (End, 2), (Prev, 1)] {
        assert!(t.key(key).handled);
        assert_eq!(t.at(), (Some(0), column), "{key:?}");
    }
    t.key_with(Next, SHIFT);
    assert!(t.chosen().is_empty(), "rows are selected, not cells");
}

#[test]
fn apg_down_and_up_keep_the_column() {
    let mut t = T::new(rows(4, &[1]), false);
    t.key(Next);
    t.key(Row(L::Next));
    assert_eq!(t.at(), (Some(2), 1), "past the disabled row");
    t.key(Row(L::PageDown));
    assert_eq!(t.at(), (Some(3), 1));
    for _ in 0..3 {
        t.key(Row(L::Prev));
    }
    assert_eq!(t.at(), (Some(0), 1), "no header to go to");
}

#[test]
fn apg_ctrl_home_and_ctrl_end_go_to_the_first_and_last_cell() {
    let mut t = T::new(rows(5, &[4]), true);
    t.key_with(End, CTRL);
    assert_eq!(t.at(), (Some(3), 2));
    t.key_with(Home, CTRL);
    assert_eq!(t.at(), (Some(0), 0));
    assert!(t.chosen().is_empty());
    t.key(Row(L::Space));
    t.key_with(End, Modifiers { shift: true, toggle: true });
    assert_eq!(t.chosen(), [0, 1, 2, 3], "with Shift the rows between");
    t.key_with(Home, SHIFT);
    assert_eq!((t.at(), t.chosen().len()), ((Some(3), 0), 4), "Shift+Home only moves");
}

#[test]
fn react_aria_up_from_the_first_row_goes_to_the_header_if_it_sorts() {
    let mut t = T::new(rows(4, &[0]), true);
    t.key(End);
    assert_eq!(t.at(), (Some(1), 2));
    t.key_with(Row(L::Prev), SHIFT);
    assert_eq!(t.at(), (Some(1), 2), "extending a range stays in the rows");
    t.key(Row(L::Prev));
    assert_eq!(t.at(), (None, 2));
    t.key(Row(L::Prev));
    t.key(Row(L::PageUp));
    assert_eq!(t.at(), (None, 2), "nothing above it");
    t.key(Prev);
    assert_eq!(t.at(), (None, 1));
    t.key(Row(L::Next));
    assert_eq!(t.at(), (Some(1), 1), "down to the first row");
}

#[test]
fn react_aria_the_header_leads_to_the_first_row_wherever_you_were() {
    let mut t = T::new(rows(6, &[]), true);
    t.with(|g, p, _| {
        g.activate(p, &Cell { row: Some(4), column: 0 });
        g.activate(p, &Cell { row: None, column: 0 });
    });
    t.key(Row(L::Next));
    assert_eq!(t.at(), (Some(0), 0));
}

#[test]
fn apg_space_and_enter_on_a_header_sort_by_it_and_select_nothing() {
    let mut t = T::new(rows(4, &[]), true);
    t.key(End);
    t.key(Row(L::Prev));
    for key in [L::Space, L::Enter] {
        let out = t.key(Row(key));
        assert_eq!((out.sort, out.changed, out.handled), (Some(2), false, true));
    }
    t.key(Home);
    let out = t.key(Row(L::Space));
    assert_eq!((out.sort, out.handled), (None, false), "a column that doesn't sort");
}

#[test]
fn react_aria_sorting_again_turns_it_round() {
    let one = Sort::next(None, 1);
    assert_eq!(one, Sort { column: 1, descending: false });
    let two = Sort::next(Some(one), 1);
    assert!(two.descending);
    assert!(!Sort::next(Some(two), 1).descending);
    assert_eq!(Sort::next(Some(two), 0), Sort { column: 0, descending: false }, "another column starts ascending");
}

#[test]
fn selecting_pressing_and_acting_work_on_the_row() {
    let mut t = T::new(rows(4, &[2]), true);
    let press = |t: &mut T, row: usize, column: usize, action: bool| t.with(|g, p, s| g.press(p, s, &row, column, PointerType::Mouse, NONE, action));
    assert!(press(&mut t, 1, 2, false).changed);
    assert_eq!((t.at(), t.chosen()), ((Some(1), 2), vec![1]));
    assert!(!press(&mut t, 2, 0, false).handled, "disabled");
    assert_eq!(t.at(), (Some(1), 2));
    t.actions = true;
    assert_eq!(press(&mut t, 3, 1, true).action, Some(3));
    assert_eq!(t.key(Row(L::Enter)).action, Some(3));
    t.key(Row(L::SelectAll));
    assert_eq!(t.chosen(), [0, 1, 3]);
    t.key(Row(L::Escape));
    assert!(t.chosen().is_empty());
}

#[test]
fn react_aria_typing_finds_rows_and_leaves_the_header() {
    let mut t = T::new(rows(6, &[]), true);
    t.key(Next);
    t.key(Row(L::Prev));
    t.with(|g, p, s| g.type_char(p, s, 'c', 0.0));
    assert_eq!(t.at(), (Some(2), 1), "the column stays");
    t.with(|g, p, s| g.type_char(p, s, 'z', 9.0));
    assert_eq!(t.at(), (Some(2), 1));
}

#[test]
fn rows_and_columns_that_go_away_leave_a_current_cell() {
    let mut t = T::new(rows(4, &[]), true);
    t.key(End);
    t.key(Row(L::End));
    t.key(Row(L::Prev));
    assert_eq!(t.at(), (Some(2), 2));
    t.sortable = vec![false, true];
    assert!(t.sync());
    assert_eq!(t.at(), (Some(2), 1));
    t.rows = rows(0, &[]);
    assert!(t.sync());
    assert_eq!(t.at(), (None, 1), "no rows: the header");
    t.rows = rows(2, &[]);
    t.sortable = vec![false, false];
    assert!(t.sync());
    assert_eq!(t.at(), (Some(0), 1), "no header any more: the first row");
    t.rows = rows(0, &[]);
    t.sync();
    assert_eq!(t.grid.active(), None);
    assert!(!t.key(Next).handled, "nothing to move to");
    t.rows = rows(2, &[]);
    t.sortable = vec![];
    t.focus_in();
    assert!(!t.key(Next).handled, "no columns");
    t.sortable = vec![false];
    t.focus_in();
    assert_eq!(t.at(), (Some(0), 0));
    t.sortable = vec![];
    assert!(t.sync(), "the columns went away");
    assert!(!t.with(|g, p, s| g.type_char(p, s, 'r', 0.0)).handled);
    assert_eq!(t.grid.active(), None);
}

#[test]
fn focus_comes_back_to_the_header_it_left() {
    let mut t = T::new(rows(2, &[]), false);
    t.sortable = vec![true];
    t.focus_in();
    t.key(Row(L::Prev));
    t.grid.focus_out();
    t.focus_in();
    assert_eq!(t.at(), (None, 0));
}

proptest! {
    /// Whatever is pressed: there is a current cell while anything is usable, it is never a
    /// disabled row or a missing column, sorting is only asked of sortable columns, and only rows
    /// that can be selected are.
    #[test]
    fn any_keys_keep_a_usable_current_cell(
        n in 0usize..8,
        off in prop::collection::vec(0usize..8, 0..5),
        sortable in prop::collection::vec(any::<bool>(), 1..5),
        mode in 0usize..3,
        steps in prop::collection::vec((0usize..15, any::<bool>(), any::<bool>(), 0usize..8), 1..40),
    ) {
        let mut t = T::new(rows(n, &off), false);
        t.sortable = sortable;
        t.mode = [SelectionMode::None, SelectionMode::Single, SelectionMode::Multiple][mode];
        t.focus_in();
        for (what, shift, toggle, x) in steps {
            let m = Modifiers { shift, toggle };
            let before = t.chosen();
            let keys = [L::Next, L::Prev, L::PageDown, L::PageUp, L::Space, L::Enter, L::SelectAll, L::Escape];
            let out = match what {
                0..=7 => t.key_with(Row(keys[what]), m),
                8 => t.key_with(Next, m),
                9 => t.key_with(Prev, m),
                10 => t.key_with(Home, m),
                11 => t.key_with(End, m),
                12 => t.with(|g, p, s| g.press(p, s, &x, x % 5, PointerType::Touch, m, shift)),
                13 => t.with(|g, p, _| g.press_header(p, x)),
                _ => {
                    t.rows = rows(x, &off);
                    t.focus_in();
                    Outcome::default()
                }
            };
            if let Some(c) = out.sort {
                prop_assert!(t.sortable[c]);
                prop_assert_eq!(t.at(), (None, c));
            }
            prop_assert!(!out.changed || out.handled);
            if what != 14 {
                // Not the other way: deselecting a row that is gone doesn't show.
                prop_assert!(out.changed || before == t.chosen());
            }
            prop_assert!(t.chosen().iter().all(|k| !t.rows.item(k).unwrap().disabled));
            let header = t.sortable.contains(&true);
            match t.grid.active() {
                Some(Cell { row: Some(k), column }) => prop_assert!(!t.rows.item(&k).unwrap().disabled && column < t.sortable.len()),
                Some(Cell { row: None, column }) => prop_assert!(header && column < t.sortable.len()),
                None => prop_assert!(!header && t.rows.items().iter().all(|i| i.disabled)),
            }
        }
    }
}

#[test]
fn columns_share_the_room_within_their_limits() {
    const ANY: f32 = f32::INFINITY;
    let w = |room, c: &[(Option<f32>, f32, f32)]| column_widths(room, c);
    assert_eq!(w(900.0, &[(None, 80.0, ANY); 3]), [300.0; 3]);
    assert_eq!(w(900.0, &[(Some(100.0), 80.0, ANY), (None, 80.0, ANY), (None, 80.0, ANY)]), [100.0, 400.0, 400.0]);
    // One needs more than its share, one takes less: the others share the difference.
    assert_eq!(w(900.0, &[(None, 500.0, ANY), (None, 80.0, ANY), (None, 80.0, ANY)]), [500.0, 200.0, 200.0]);
    assert_eq!(w(900.0, &[(None, 0.0, 100.0), (None, 80.0, ANY), (None, 80.0, ANY)]), [100.0, 400.0, 400.0]);
    // Both at once; only one of them is off once the other is settled.
    assert_eq!(w(900.0, &[(None, 500.0, ANY), (None, 0.0, 250.0), (None, 0.0, ANY)]), [500.0, 200.0, 200.0]);
    assert_eq!(w(1000.0, &[(None, 0.0, 200.0), (None, 0.0, 300.0), (None, 0.0, ANY)]), [200.0, 300.0, 500.0]);
    // A given width keeps to its limits too, and the least wins over the most.
    assert_eq!(w(900.0, &[(Some(50.0), 80.0, ANY), (Some(500.0), 0.0, 300.0), (Some(10.0), 60.0, 40.0)]), [80.0, 300.0, 60.0]);
    // Too little room: the least, and wider than the room.
    assert_eq!(w(100.0, &[(None, 80.0, ANY); 3]), [80.0; 3]);
    assert_eq!(w(-5.0, &[(None, 0.0, ANY)]), [0.0]);
    assert!(w(900.0, &[]).is_empty());
}

#[test]
fn random_columns_fill_the_room_and_keep_their_limits() {
    let mut x = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = |n: u64| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n) as f32
    };
    for round in 0..20_000 {
        let columns: Vec<_> = (0..1 + next(7) as usize)
            .map(|_| {
                let min = next(200);
                let max = if next(2) == 0.0 { f32::INFINITY } else { min + next(300) };
                ((next(4) == 0.0).then(|| next(400)), min, max)
            })
            .collect();
        let room = next(1500) + 0.3;
        let widths = column_widths(room, &columns);
        let all: f32 = widths.iter().sum();
        for (w, c) in widths.iter().zip(&columns) {
            assert!(*w >= c.1 && *w <= c.2, "round {round}: {w} in {c:?}");
            // Shared widths differ only where a limit says so.
            if c.0.is_none() && all < room - 0.1 {
                assert!(*w == c.2, "round {round}: room is left, {columns:?} {widths:?}");
            }
            if c.0.is_none() && all > room + 0.1 {
                assert!(*w == c.1, "round {round}: too wide, {columns:?} {widths:?}");
            }
        }
    }
}
