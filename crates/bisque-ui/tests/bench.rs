//! Every component against every parameter of `spec/coverage-plan.md` section 2: place, text,
//! script, state, text size, screen scale, narrow windows, and changes while it is shown.

mod bench_scene;

use bench_scene::*;
use egui::accesskit::{Action, Role};
use egui::{Key, Rect, Vec2};
use egui_kittest::kittest::{AccessKitNode, NodeT, Queryable};
use egui_kittest::Harness;

const PLACES: [Room; 12] = [
    Room::Plain,
    Room::Narrow,
    Room::Rtl,
    Room::Line,
    Room::Scrolled,
    Room::Solid,
    Room::Wrapped,
    Room::Centered,
    Room::Justified,
    Room::Endless,
    Room::Nothing,
    Room::Cell,
];

const TEXTS: [(&str, &str); 11] = [
    ("empty", ""),
    ("one letter", "i"),
    ("sentence", "A sentence with enough words to need more than one line in a narrow place"),
    ("long word", "Donaudampfschifffahrtselektrizitätenhauptbetriebswerkbauunterbeamtengesellschaft"),
    ("lines", "One\nTwo\nThree"),
    ("arabic", "اختيار الخط المناسب للعنوان"),
    ("hebrew", "בחירת הגופן המתאים"),
    ("chinese", "选择合适的字体作为标题使用"),
    ("emoji", "👍🏽 👨‍👩‍👧 ❤"),
    ("marks", "e\u{301}\u{323}a\u{308}\u{304}"),
    ("mixed", "Save שמור 12 حفظ (3)"),
];

fn settled(mut h: Harness<'static, V>) -> Harness<'static, V> {
    h.run_steps(6);
    h
}

fn places(h: &Harness<'_, V>) -> [Rect; 3] {
    h.state().places.last().unwrap().1
}

/// What must hold for any component, anywhere, with any text.
fn sound(h: &Harness<'_, V>, case: &str, problems: &mut Vec<String>) {
    let [before, part, after] = places(h);
    if !part.is_finite() || part.width() > 5000.0 || part.height() > 5000.0 {
        problems.push(format!("{case}: size {:?}", part.size()));
        return;
    }
    // What comes before and after isn't drawn over.
    for (name, other) in [("before", before), ("after", after)] {
        let both = part.intersect(other);
        if both.width() > 0.6 && both.height() > 0.6 {
            problems.push(format!("{case}: over the text {name} it: {part:?} and {other:?}"));
        }
    }
    // Neither are its own parts: items next to each other don't overlap.
    walk(h.root().accesskit_node(), case, problems);
}

fn bounds(n: &AccessKitNode<'_>) -> Option<Rect> {
    let b = n.bounding_box()?;
    let r = Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32));
    r.is_positive().then_some(r)
}

/// Things to press or choose that are next to each other in the tree don't lie over each other.
fn walk(n: AccessKitNode<'_>, case: &str, problems: &mut Vec<String>) {
    let parts: Vec<_> = n.children().filter(|c| c.role() != egui::accesskit::Role::Label).filter_map(|c| Some((c.role(), bounds(&c)?))).collect();
    for (i, (role, a)) in parts.iter().enumerate() {
        // egui's own scroll bars share their corner.
        if *role == egui::accesskit::Role::ScrollBar {
            continue;
        }
        for (_, b) in parts[i + 1..].iter().filter(|(r, _)| r == role) {
            let both = a.intersect(*b);
            if both.width() > 0.6 && both.height() > 0.6 {
                problems.push(format!("{case}: two {role:?} lie over each other: {a:?} {b:?}"));
                return;
            }
        }
    }
    for c in n.children() {
        walk(c, case, problems);
    }
}

/// Painted text that says what the items say stays in the component.
fn text_stays_in(h: &Harness<'_, V>, case: &str, problems: &mut Vec<String>) {
    let part = places(h)[1];
    for s in &h.output().shapes {
        let egui::Shape::Text(t) = &s.shape else { continue };
        let said = t.galley.text();
        if said.is_empty() || ["before", "after", "cell"].contains(&said) {
            continue;
        }
        let seen = t.visual_bounding_rect().intersect(s.clip_rect);
        if seen.is_positive() && !part.expand(2.0).contains_rect(seen) {
            problems.push(format!("{case}: text sticks out: {seen:?} of {part:?}"));
            return;
        }
    }
}

fn same(a: [Rect; 3], b: [Rect; 3], within: f32) -> bool {
    (0..3).all(|i| (a[i].min - b[i].min).abs().max_elem() <= within && (a[i].max - b[i].max).abs().max_elem() <= within)
}

#[test]
fn sound_in_every_place() {
    let mut problems = vec![];
    for place in PLACES {
        for what in ALL {
            let case = format!("{what} in {place:?}");
            let mut h = harness(what, place);
            h.step();
            h.step();
            let first = places(&h);
            let h = settled(h);
            sound(&h, &case, &mut problems);
            if !same(first, places(&h), 0.6) {
                problems.push(format!("{case}: moves after its first frames: {first:?} {:?}", places(&h)));
            }
        }
    }
    report("places", &problems);
}

#[test]
fn sound_with_every_text() {
    let mut problems = vec![];
    for (kind, text) in TEXTS {
        for place in [Room::Plain, Room::Narrow, Room::Rtl, Room::Line] {
            for what in ALL {
                let case = format!("{what} with {kind} in {place:?}");
                let h = settled(harness_with(what, place, |v| v.say = Some(text.to_owned())));
                sound(&h, &case, &mut problems);
                text_stays_in(&h, &case, &mut problems);
            }
        }
    }
    report("texts", &problems);
}

/// A disabled component is as large as an enabled one.
#[test]
fn disabled_is_the_same_size() {
    let mut problems = vec![];
    for place in [Room::Plain, Room::Narrow, Room::Rtl] {
        for what in ALL {
            let (a, b) = (settled(harness(what, place)), settled(harness_with(what, place, |v| v.disabled = true)));
            if !same(places(&a), places(&b), 0.6) {
                problems.push(format!("{what} in {place:?}: {:?} disabled {:?}", places(&a), places(&b)));
            }
        }
    }
    report("disabled", &problems);
}

/// Text at one and a half and twice its size (WCAG 1.4.4).
#[test]
fn sound_with_large_text() {
    let mut problems = vec![];
    for size in [1.5, 2.0] {
        for place in [Room::Plain, Room::Narrow] {
            for what in ALL {
                let case = format!("{what} with text x{size} in {place:?}");
                let h = settled(harness_with(what, place, |v| v.text_size = size));
                sound(&h, &case, &mut problems);
                text_stays_in(&h, &case, &mut problems);
            }
        }
    }
    report("large text", &problems);
}

/// The same layout on every screen scale.
#[test]
fn the_screen_scale_changes_nothing() {
    let mut problems = vec![];
    for what in ALL {
        let plain = settled(harness(what, Room::Plain));
        for scale in [1.25, 1.5, 1.75, 2.0] {
            let h = settled(harness_with(what, Room::Plain, |v| v.scale = scale));
            sound(&h, &format!("{what} at {scale}"), &mut problems);
            // Text widths are rounded to pixels, so a few points may differ over a long line.
            if !same(places(&plain), places(&h), 4.0) {
                problems.push(format!("{what} at {scale}: {:?} instead of {:?}", places(&h), places(&plain)));
            }
        }
    }
    report("scale", &problems);
}

/// After a change, everything is where it would be if it had been so from the start.
#[test]
fn a_change_leaves_nothing_behind() {
    type Set = fn(&mut V);
    let changes: [(&str, Set, Set); 6] = [
        ("text grows", |_| {}, |v| v.say = Some(TEXTS[2].1.to_owned())),
        ("text shrinks", |v| v.say = Some(TEXTS[2].1.to_owned()), |v| v.say = None),
        ("narrower", |_| {}, |v| v.room = Room::Narrow),
        ("wider", |v| v.room = Room::Narrow, |v| v.room = Room::Plain),
        ("to right-to-left", |_| {}, |v| v.room = Room::Rtl),
        ("larger text", |_| {}, |v| v.text_size = 2.0),
    ];
    let mut problems = vec![];
    for what in ALL {
        for (name, start, then) in changes {
            let mut h = settled(harness_with(what, Room::Plain, start));
            then(h.state_mut());
            let h = settled(h);
            let fresh = settled(harness_with(what, Room::Plain, |v| {
                start(v);
                then(v);
            }));
            if !same(places(&h), places(&fresh), 0.6) {
                problems.push(format!("{what}, {name}: {:?}, fresh {:?}", places(&h), places(&fresh)));
            }
        }
    }
    report("changes", &problems);
}

/// A window 320 points wide shows all of it (WCAG 1.4.10), after being wider too.
#[test]
fn it_fits_a_narrow_window() {
    let mut problems = vec![];
    for what in ALL {
        let mut h = settled(harness(what, Room::Plain));
        h.set_size(Vec2::new(320.0, 460.0));
        let h = settled(h);
        let part = places(&h)[1];
        if part.right() > 312.6 || part.left() < 7.4 {
            problems.push(format!("{what}: {part:?}"));
        }
    }
    report("320 points", &problems);
}

/// Disabled by what is around it: a screen reader hears it at once, not a frame later.
#[test]
fn what_is_disabled_from_outside_says_so_on_the_same_frame() {
    let mut problems = vec![];
    for what in ALL {
        let mut h = settled(harness(what, Room::Plain));
        h.state_mut().disabled = true;
        h.step();
        for n in h.root().children_recursive() {
            let n = n.accesskit_node();
            let usable = n.data().supports_action(Action::Click) || n.data().supports_action(Action::Expand);
            if usable && !n.is_disabled() && n.role() != Role::Label {
                problems.push(format!("{what}: {:?} {:?}", n.role(), n.label()));
            }
        }
    }
    report("disabled", &problems);
}

/// A component that isn't on the bench isn't tested: every public one has to be.
#[test]
fn every_component_is_on_the_bench() {
    let scene = include_str!("bench_scene/mod.rs");
    // Shown over the window, or drawn by another one: `layout.rs` and their own tests have them.
    let elsewhere = ["Overlay", "Dialog", "HoverCard", "Tooltip", "Toasts", "ContextMenu"];
    let mut missing = vec![];
    for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
        let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
        let mut name = String::new();
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("impl") {
                let rest = if rest.starts_with('<') { rest.split_once("> ").map_or("", |r| r.1) } else { rest.trim_start() };
                name = rest.chars().take_while(|c| c.is_alphanumeric()).collect();
            }
            let shows = line.starts_with("    pub fn show") || line.starts_with("    pub fn trigger<");
            if shows && !scene.contains(&format!("{name}::")) && !elsewhere.contains(&name.as_str()) && !missing.contains(&name) {
                missing.push(name.clone());
            }
        }
    }
    assert!(missing.is_empty(), "not on the bench: {missing:?}");
}

const POPUPS: [(&str, Role); 5] =
    [("select", Role::ListBox), ("combobox", Role::ListBox), ("autocomplete", Role::ListBox), ("menu", Role::Menu), ("menubar", Role::Menu)];

fn open(h: &mut Harness<'static, V>) {
    h.key_press(Key::Tab);
    h.run_steps(2);
    h.key_press(Key::ArrowDown);
    h.run_steps(8);
}

/// The popup of `role`: in the window, next to its trigger, its items apart, its text inside.
fn popup_sound(h: &Harness<'_, V>, role: Role, size: Vec2, case: &str, problems: &mut Vec<String>) {
    let window = Rect::from_min_size(egui::Pos2::ZERO, size);
    let Some(popup) = h.query_all_by_role(role).next().and_then(|n| bounds(&n.accesskit_node())) else {
        problems.push(format!("{case}: no popup"));
        return;
    };
    let field = places(h)[1];
    if !window.expand(0.6).contains_rect(popup) {
        problems.push(format!("{case}: out of the window: {popup:?}"));
    }
    // Below, above, or at a side when it fits at neither.
    let beside = popup.expand(12.0).intersects(field) && !popup.shrink(1.0).intersects(field);
    if !beside {
        problems.push(format!("{case}: away from its trigger: {popup:?}, trigger {field:?}"));
    }
    walk(h.root().accesskit_node(), case, problems);
    for s in &h.output().shapes {
        let egui::Shape::Text(t) = &s.shape else { continue };
        let seen = t.visual_bounding_rect().intersect(s.clip_rect);
        // What the page shows behind it.
        if ["before", "after"].contains(&t.galley.text()) {
            continue;
        }
        if seen.is_positive() && popup.contains(seen.center()) && !popup.expand(2.0).contains_rect(seen) && !field.contains(seen.center()) {
            problems.push(format!("{case}: text sticks out of the popup: {seen:?} of {popup:?}"));
            return;
        }
    }
}

const WINDOW: Vec2 = Vec2::new(400.0, 460.0);

#[test]
fn popups_hold_every_text() {
    let mut problems = vec![];
    for (what, role) in POPUPS {
        // (With no text at all a menu here has no size.)
        for (kind, text) in TEXTS.into_iter().filter(|t| !t.1.is_empty() || !what.starts_with("menu")) {
            for place in [Room::Plain, Room::Narrow, Room::Rtl] {
                let mut h = settled(harness_with(what, place, |v| v.say = Some(text.to_owned())));
                open(&mut h);
                popup_sound(&h, role, WINDOW, &format!("{what} with {kind} in {place:?}"), &mut problems);
            }
        }
    }
    report("popup texts", &problems);
}

/// Changes while a popup is open: it follows, or it has closed.
#[test]
fn popups_follow_changes() {
    type Do = fn(&mut Harness<'static, V>) -> Vec2;
    fn sized(h: &mut Harness<'static, V>, x: f32, y: f32) -> Vec2 {
        h.set_size(Vec2::new(x, y));
        Vec2::new(x, y)
    }
    let changes: [(&str, Do); 6] = [
        ("narrow window", |h| sized(h, 200.0, 460.0)),
        ("low window", |h| sized(h, 400.0, 160.0)),
        ("tiny window", |h| sized(h, 200.0, 90.0)),
        ("trigger moves down", |h| {
            h.state_mut().push = 380.0;
            WINDOW
        }),
        ("text grows", |h| {
            h.state_mut().say = Some(TEXTS[2].1.to_owned());
            WINDOW
        }),
        ("larger text", |h| {
            h.state_mut().text_size = 2.0;
            WINDOW
        }),
    ];
    let mut problems = vec![];
    for (what, role) in POPUPS {
        for (name, change) in changes {
            let mut h = settled(harness(what, Room::Plain));
            open(&mut h);
            let size = change(&mut h);
            h.run_steps(8);
            popup_sound(&h, role, size, &format!("{what}, {name}"), &mut problems);
        }
    }
    report("popup changes", &problems);
}

/// A menu whose items change while it is open is as large as one opened with them.
#[test]
fn a_menu_is_as_large_as_its_items_are_now() {
    let size = |h: &Harness<'_, V>| h.query_all_by_role(Role::Menu).next().and_then(|n| bounds(&n.accesskit_node())).expect("open").size();
    for what in ["menu", "menubar"] {
        for (old, new) in [("Short", "Quite a bit longer than that"), ("Quite a bit longer than that", "Short")] {
            let mut fresh = settled(harness_with(what, Room::Plain, |v| v.say = Some(new.to_owned())));
            open(&mut fresh);
            let mut h = settled(harness_with(what, Room::Plain, |v| v.say = Some(old.to_owned())));
            open(&mut h);
            h.state_mut().say = Some(new.to_owned());
            h.run_steps(8);
            let (is, want) = (size(&h), size(&fresh));
            assert!((is - want).length() < 1.0, "{what}, {old:?} to {new:?}: {is:?}, not {want:?}");
        }
    }
}

/// What Tab or an arrow goes to is scrolled into view (WCAG 2.4.11).
#[test]
fn focus_is_in_view() {
    let window = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(400.0, 130.0));
    let mut problems = vec![];
    for what in ALL {
        let mut h = harness(what, Room::Scrolled);
        h.set_size(window.size());
        let mut h = settled(h);
        for key in [Key::Tab, Key::ArrowDown, Key::ArrowDown, Key::ArrowRight, Key::Tab] {
            h.key_press(key);
            h.run_steps(30);
            let Some(focus) = h.query_all_by(|n| n.is_focused()).next() else { continue };
            // A list's focus is on its current item.
            let Some(at) = bounds(&focus.accesskit_node()) else { continue };
            let seen = at.intersect(window);
            if seen.height() < at.height().min(18.0) || !seen.is_positive() {
                problems.push(format!("{what}, {key:?}: {:?} at {at:?} is out of view", focus.accesskit_node().role()));
            }
        }
    }
    report("focus", &problems);
}

/// Text higher than its row shows only in its own row, not over the next one.
#[test]
fn text_stays_in_its_row() {
    let mut problems = vec![];
    for what in ["list rows", "list sections", "tree rows", "grid"] {
        let h = settled(harness_with(what, Room::Plain, |v| v.say = Some(TEXTS[4].1.to_owned())));
        let rows: Vec<Rect> = h
            .query_all_by(|n| matches!(n.role(), Role::ListBoxOption | Role::TreeItem | Role::GridCell | Role::ColumnHeader))
            .filter_map(|n| bounds(&n.accesskit_node()))
            .collect();
        let mut seen = 0;
        for s in &h.output().shapes {
            let egui::Shape::Text(t) = &s.shape else { continue };
            if t.galley.text() != TEXTS[4].1 {
                continue;
            }
            let shown = Rect::from_min_size(t.pos, t.galley.size()).intersect(s.clip_rect);
            if shown.is_positive() {
                seen += 1;
                if !rows.iter().any(|r| r.expand(0.6).contains_rect(shown)) {
                    problems.push(format!("{what}: {shown:?} is in no row"));
                }
            }
        }
        assert!(seen > 1, "{what}: {seen} texts");
    }
    report("rows", &problems);
}
