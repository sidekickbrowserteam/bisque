use super::*;
use proptest::prelude::*;

const ANY: f32 = f32::INFINITY;

/// Columns named a, b, c…
struct T {
    keys: Vec<String>,
    sizes: Vec<(Option<f32>, f32, f32)>,
    room: f32,
    given: ColumnWidths,
    resizer: Resizer,
}

impl T {
    fn new(room: f32, sizes: &[(Option<f32>, f32, f32)]) -> Self {
        let keys = (0..sizes.len()).map(|i| char::from(b'a' + i as u8).to_string()).collect();
        T { keys, sizes: sizes.to_vec(), room, given: ColumnWidths::new(), resizer: Resizer::default() }
    }

    fn with<R>(&mut self, f: impl FnOnce(&Columns<'_>, &mut ColumnWidths, &mut Resizer) -> R) -> R {
        let keys: Vec<&str> = self.keys.iter().map(String::as_str).collect();
        let resizable = vec![true; keys.len()];
        f(&Columns { keys: &keys, sizes: &self.sizes, resizable: &resizable, room: self.room }, &mut self.given, &mut self.resizer)
    }

    fn widths(&mut self) -> Vec<f32> {
        self.with(|c, given, _| c.widths(given))
    }

    fn step(&mut self, column: usize, step: Step) -> bool {
        self.with(|c, given, _| c.step(given, column, step))
    }

    fn resize(&mut self, column: usize, to: f32) -> bool {
        self.with(|c, given, _| c.resize(given, column, to))
    }
}

/// React Aria `tableResizingTests.tsx`: "resizing the starter column will preserve fr column ratios
/// to the right", "resizing the last column will lock columns to pixels to the left".
#[test]
fn react_aria_columns_before_it_keep_their_width_and_those_after_it_share_the_rest() {
    let mut t = T::new(1000.0, &[(None, 80.0, ANY); 5]);
    assert_eq!(t.widths(), [200.0; 5]);
    assert!(t.resize(2, 300.0));
    assert_eq!(t.widths(), [200.0, 200.0, 300.0, 150.0, 150.0]);
    // Again, the other way, and then one before it.
    assert!(t.resize(2, 100.0));
    assert_eq!(t.widths(), [200.0, 200.0, 100.0, 250.0, 250.0]);
    assert!(t.resize(0, 400.0));
    assert_eq!(t.widths(), [400.0, 200.0, 100.0, 150.0, 150.0]);
    // The grid itself gets wider: "will not affect pixel widths", "will resize all fr columns".
    t.room = 1200.0;
    assert_eq!(t.widths(), [400.0, 200.0, 100.0, 250.0, 250.0]);
}

#[test]
fn widths_keep_to_the_limits_and_nonsense_is_ignored() {
    let mut t = T::new(600.0, &[(None, 80.0, 250.0), (Some(100.0), 50.0, ANY), (Some(70.0), 60.0, 40.0)]);
    assert!(t.resize(0, 100.0) && t.resize(0, 1000.0));
    assert_eq!(t.widths()[0], 250.0);
    assert!(!t.resize(0, 900.0), "it has that width already");
    assert!(t.resize(0, -20.0));
    assert_eq!(t.widths()[0], 80.0);
    for to in [f32::NAN, ANY] {
        assert!(!t.resize(1, to), "{to}");
    }
    assert!(!t.resize(7, 100.0) && !t.step(7, Step::Least), "no such column");
    assert!(t.resize(1, 123.4));
    assert_eq!(t.widths()[1], 123.0, "whole points");
    assert_eq!(t.widths()[2], 60.0, "the least wins over the most");
    t.sizes[1].1 = 30.0;
    assert!(t.resize(1, 40.0), "React Aria: can resize smaller if the minWidth gets smaller");
    // What was saved is kept to the limits of today, and those are not saved.
    t.given.set("a", 5000.0);
    assert_eq!((t.widths()[0], t.given.get("a")), (250.0, Some(5000.0)));
}

#[test]
fn steps_and_the_limits_by_keys() {
    let mut t = T::new(600.0, &[(Some(200.0), 80.0, 260.0), (Some(200.0), 80.0, ANY)]);
    assert!(t.step(0, Step::By(STEP)) && t.step(0, Step::By(-LARGE_STEP)));
    assert_eq!(t.widths()[0], 160.0);
    assert!(t.step(0, Step::Most) && !t.step(0, Step::By(STEP)));
    assert_eq!(t.widths()[0], 260.0);
    assert!(t.step(0, Step::Least));
    assert_eq!(t.widths()[0], 80.0);
    assert!(!t.step(1, Step::Most), "there is none");
}

#[test]
fn saved_widths_come_back_the_same() {
    let mut w = ColumnWidths::new();
    assert!(w.is_empty());
    w.set("size", 120.0);
    w.set("name", -4.0);
    w.set("size", f32::NAN);
    w.set("date", ANY);
    let pairs: Vec<(String, f32)> = w.iter().map(|(k, p)| (k.to_owned(), p)).collect();
    assert_eq!(pairs, [("name".to_owned(), 0.0), ("size".to_owned(), 120.0)]);
    assert_eq!(pairs.into_iter().collect::<ColumnWidths>(), w);
    w.remove("name");
    assert_eq!((w.get("name"), w.get("size")), (None, Some(120.0)));
    w.clear();
    assert!(w.is_empty());
}

#[test]
fn handles_are_24_wide_reach_over_the_edge_and_stay_inside() {
    assert_eq!(handle(200.0, 600.0), (180.0, 204.0));
    assert_eq!(handle(600.0, 600.0), (576.0, 600.0));
    assert_eq!(handle(5.0, 600.0), (0.0, 24.0));
    let edges = [0.0, 200.0, 400.0, 600.0];
    let at = |x| handle_at(&edges, &[true, false, true], 600.0, x);
    assert_eq!([at(179.0), at(180.0), at(204.0), at(205.0)], [None, Some(0), Some(0), None]);
    assert_eq!([at(400.0), at(575.0), at(600.0), at(601.0)], [None, None, Some(2), None]);
    // Two edges near each other: the nearer one. In the same place: the last, or it stays closed.
    let two = |b, x| handle_at(&[0.0, 100.0, b], &[true; 2], 600.0, x);
    assert_eq!([two(110.0, 103.0), two(110.0, 106.0), two(100.0, 98.0)], [Some(0), Some(1), Some(1)]);
}

#[test]
fn the_edge_stays_as_far_from_the_pointer_as_it_was_grabbed() {
    let mut t = T::new(600.0, &[(None, 80.0, ANY); 3]);
    t.with(|c, given, r| {
        r.press(c, given, 1, 390.0);
        assert!(!r.drag(c, given, 390.0), "not moved");
        assert_eq!((r.dragged(), given.is_empty()), (Some(1), true));
        assert!(r.drag(c, given, 440.0));
        assert_eq!(c.widths(given), [200.0, 250.0, 150.0]);
        // Far past its least, and back: it follows again where the pointer passes the edge.
        r.drag(c, given, -500.0);
        assert_eq!(c.widths(given)[1], 80.0);
        r.drag(c, given, 391.0);
        assert_eq!(c.widths(given)[1], 201.0);
        assert_eq!(r.release(given), Some(Released { column: 1, resized: true }));
        assert!(!r.drag(c, given, 100.0) && r.release(given).is_none(), "it is over");
    });
}

#[test]
fn a_click_on_a_handle_resizes_nothing_and_a_cancelled_drag_gives_everything_back() {
    let mut t = T::new(500.0, &[(None, 80.0, ANY); 3]);
    t.given.set("gone", 77.0);
    let before = t.given.clone();
    t.with(|c, given, r| {
        r.press(c, given, 1, 333.0);
        r.drag(c, given, 333.0);
        assert_eq!(r.release(given), Some(Released { column: 1, resized: false }));
        r.press(c, given, 1, 333.0);
        r.drag(c, given, 390.0);
        r.cancel(given);
        assert_eq!((&*given, r.dragged()), (&before, None));
    });
}

/// React Aria `tableResizingTests.tsx`: "can remove and re-add the resized column".
#[test]
fn a_dragged_column_is_followed_and_let_go_when_it_is_gone() {
    let mut t = T::new(600.0, &[(None, 80.0, ANY); 3]);
    t.with(|c, given, r| {
        r.press(c, given, 1, 400.0);
        r.drag(c, given, 450.0);
        assert!(!r.sync(c, given));
    });
    t.keys = ["b", "c", "a"].map(String::from).to_vec();
    t.with(|c, given, r| {
        assert!(!r.sync(c, given));
        assert_eq!(r.dragged(), Some(0));
    });
    t.keys = ["a", "c", "d"].map(String::from).to_vec();
    t.with(|c, given, r| {
        assert!(r.sync(c, given), "it was resized until then");
        assert_eq!((r.dragged(), given.get("b")), (None, Some(250.0)));
        assert!(!r.sync(c, given), "said once");
    });
}

#[test]
fn keys_give_back_what_was_there_when_the_handle_was_entered() {
    let mut t = T::new(600.0, &[(None, 80.0, ANY); 3]);
    t.with(|c, given, r| {
        assert!(r.enter(c, given, 0) && !r.enter(c, given, 0));
        assert!(r.entered(c, 0) && !r.entered(c, 1) && r.is_entered());
        c.step(given, 0, Step::By(STEP));
        r.give_up(given);
        assert!(given.is_empty() && !r.is_entered());
        r.enter(c, given, 0);
        assert!(!r.leave(given), "nothing changed");
        r.enter(c, given, 0);
        c.step(given, 0, Step::By(STEP));
        assert!(r.leave(given) && !r.leave(given));
        assert_eq!(given.get("a"), Some(210.0));
    });
    t.with(|c, given, r| assert!(r.enter(c, given, 0)));
    t.keys[0] = "z".into();
    t.with(|c, _, r| assert!(!r.entered(c, 0), "another column is there now"));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    /// Whatever the columns: the edge is under the pointer within its limits, nothing before it
    /// moves, and a cancelled drag leaves no trace.
    #[test]
    fn a_dragged_edge_is_where_the_pointer_is(
        sizes in prop::collection::vec((prop::option::of(0.0f32..400.0), 0.0f32..120.0, prop::option::of(0.0f32..500.0)), 1..8),
        room in 1.0f32..1500.0,
        at in 0usize..8,
        grab in -20.0f32..4.0,
        moves in prop::collection::vec(-300.0f32..2000.0, 1..12),
    ) {
        let sizes: Vec<_> = sizes.into_iter().map(|(w, least, more)| (w, least, more.map_or(ANY, |m| least + m))).collect();
        let column = at % sizes.len();
        let mut t = T::new(room, &sizes);
        let before = t.widths();
        t.with(|c, given, r| {
            let start: f32 = before[..column].iter().sum();
            let edge = start + before[column];
            r.press(c, given, column, edge + grab);
            for x in moves {
                r.drag(c, given, x);
                let now = c.widths(given);
                prop_assert_eq!(&now[..column], &before[..column]);
                let (_, least, most) = sizes[column];
                let wanted = (x - grab - start).clamp(least, most);
                prop_assert!((now[column] - wanted).abs() <= 0.51, "{} for {}", now[column], wanted);
            }
            r.cancel(given);
            prop_assert!(given.is_empty());
            Ok(())
        })?;
    }

    /// Every column that can be resized can be reached, also when several have no width at all.
    #[test]
    fn some_handle_is_under_every_edge(widths in prop::collection::vec(prop_oneof![Just(0.0f32), 0.0f32..200.0], 1..10)) {
        let mut edges = vec![0.0f32];
        for w in &widths {
            edges.push(edges[edges.len() - 1] + w);
        }
        let end = edges[widths.len()].max(300.0);
        let resizable = vec![true; widths.len()];
        for (column, edge) in edges[1..].iter().enumerate() {
            let hit = handle_at(&edges, &resizable, end, *edge);
            let last = (0..widths.len()).filter(|&c| edges[c + 1] == *edge).max();
            prop_assert_eq!(hit, last, "column {}", column);
        }
    }
}
