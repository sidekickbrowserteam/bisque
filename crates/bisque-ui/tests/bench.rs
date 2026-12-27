//! Every component against every parameter of `spec/coverage-plan.md` section 2: place, text,
//! script, state, text size, screen scale, narrow windows, and changes while it is shown.

mod bench_scene;

use bench_scene::*;
use egui::accesskit::{Action, Role};
use egui::{Key, Rect, Vec2};
use egui_kittest::kittest::{AccessKitNode, NodeT, Queryable};
use egui_kittest::Harness;

const PLACES: [Room; 13] = [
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
    Room::Dialog,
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
            // (The two sliders of a colour area are one thumb.)
            let one_thumb = *role == egui::accesskit::Role::Slider && a == b && case.starts_with("color area");
            if !one_thumb && both.width() > 0.6 && both.height() > 0.6 {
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
        for place in [Room::Plain, Room::Narrow, Room::Rtl, Room::Line, Room::Dialog] {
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
    for place in [Room::Plain, Room::Narrow, Room::Rtl, Room::Dialog] {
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
        for place in [Room::Plain, Room::Narrow, Room::Dialog] {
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
/// egui puts a node that is asked for before its `Ui` is there into the window itself: a screen reader then
/// doesn't say the dialog, and may not find what is in it (0108).
#[test]
fn all_of_a_component_in_a_dialog_belongs_to_the_dialog() {
    let (mut problems, mut checked) = (vec![], 0);
    for what in ALL {
        let mut h = harness(what, Room::Dialog);
        h.run_steps(4);
        let ids: Vec<_> = h.ctx.viewport(|v| {
            let widgets = &v.prev_pass.widgets;
            let above = widgets.layer_ids().filter(|l| l.order == egui::Order::Foreground);
            above.flat_map(|l| widgets.get_layer(l)).map(|w| w.id.accesskit_id()).collect()
        });
        for node in h.root().children_recursive() {
            let mut at = Some(node.accesskit_node());
            // (The frame around the dialog and its scroll bar are outside of it.)
            let frame = matches!(node.accesskit_node().role(), Role::GenericContainer | Role::ScrollBar);
            if frame || !ids.contains(&node.accesskit_node().locate().0) {
                continue;
            }
            checked += 1;
            while let Some(n) = at.filter(|n| n.role() != Role::Dialog) {
                at = n.parent();
            }
            if at.is_none() {
                problems.push(format!("{what}: {}", bisque_test::describe(&node.accesskit_node())));
            }
        }
    }
    assert!(checked > 3 * ALL.len(), "{checked}");
    report("in a dialog", &problems);
}

#[test]
fn every_component_is_on_the_bench() {
    let scene = include_str!("bench_scene/mod.rs");
    // Shown over the window, or drawn by another one: `layout.rs` and their own tests have them.
    let elsewhere = ["Overlay", "Dialog", "HoverCard", "Tooltip", "Toasts", "ContextMenu"];
    let mut missing = vec![];
    for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
        let path = file.unwrap().path();
        // No component is in a folder of its own.
        if path.is_dir() {
            continue;
        }
        let text = std::fs::read_to_string(path).unwrap();
        let mut name = String::new();
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("impl") {
                let rest = if rest.starts_with('<') { rest.split_once("> ").map_or("", |r| r.1) } else { rest.trim_start() };
                name = rest.chars().take_while(|c| c.is_alphanumeric()).collect();
            }
            let shows =
                ["(", "<"].iter().any(|c| line.strip_prefix("    pub fn show").is_some_and(|l| l.starts_with(c))) || line.starts_with("    pub fn trigger<");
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
            for place in [Room::Plain, Room::Narrow, Room::Rtl, Room::Dialog] {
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
    for what in ["list rows", "list sections", "tree rows", "grid", "search list"] {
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

/// Everything in the tree, and every popup: what, and where.
fn parts(h: &Harness<'_, V>) -> Vec<(String, Rect)> {
    let mut all: Vec<_> = h
        .root()
        .children_recursive()
        .filter_map(|n| {
            let n = n.accesskit_node();
            Some((format!("{:?} {:?}", n.role(), n.label().unwrap_or_default()), bounds(&n)?))
        })
        .collect();
    let popups = h.ctx.memory(|m| {
        let layers = m.layer_ids().filter(|l| l.order == egui::Order::Foreground && m.areas().is_visible(l));
        layers.filter_map(|l| m.area_rect(l.id)).collect::<Vec<_>>()
    });
    all.extend(popups.into_iter().map(|r| ("popup".to_owned(), r)));
    all.extend(["before", "part", "after"].into_iter().map(str::to_owned).zip(places(h)));
    all
}

/// The first part that isn't where it was.
fn moved(old: &[(String, Rect)], new: &[(String, Rect)]) -> Option<String> {
    if let Some(((what, a), (_, b))) = old.iter().zip(new).find(|(a, b)| a.0 != b.0 || far(a.1, b.1)) {
        return Some(format!("{what}: {a:?} -> {b:?}"));
    }
    (old.len() != new.len()).then(|| format!("{} parts, then {}", old.len(), new.len()))
}

const CAN_BE_INVALID: [&str; 17] = [
    "checkbox",
    "checkbox group",
    "radio",
    "select",
    "select search",
    "combobox",
    "combobox several",
    "combobox clearable",
    "chips",
    "autocomplete",
    "date field",
    "date picker",
    "date range picker",
    "text field",
    "text lines",
    "password",
    "code field",
];
const CAN_WAIT: [&str; 9] = ["button", "select", "select search", "combobox", "combobox several", "combobox clearable", "chips", "autocomplete", "search list"];

const INVALID: (&str, &[&str], fn(&mut V, bool)) = ("invalid", &CAN_BE_INVALID, |v, on| v.invalid = on);
const WAITING: (&str, &[&str], fn(&mut V, bool)) = ("busy", &CAN_WAIT, |v, on| v.busy = on);

/// Another component that can be invalid or busy has to join the lists above.
#[test]
fn every_component_with_a_state_is_tried_in_it() {
    let mut found = vec![];
    for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
        let path = file.unwrap().path();
        // No component is in a folder of its own.
        if path.is_dir() {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for state in ["invalid", "busy", "loading"] {
            for _ in text.matches(&format!("pub fn {state}(mut self")) {
                found.push(format!("{} {state}", path.file_stem().unwrap().to_string_lossy()));
            }
        }
    }
    found.sort();
    let known = [
        "autocomplete invalid",
        "autocomplete loading",
        "button busy",
        "checkbox invalid", // a checkbox
        "checkbox invalid", // a group of them
        "code_field invalid",
        "combobox invalid",
        "combobox loading",
        "datefield invalid",
        "radio invalid",
        "search_list loading",
        "select invalid",
        "select loading",
        "textfield invalid",
    ];
    assert_eq!(found, known);
}

/// Invalid or busy, and not any more, moves no part of it on any frame: alone, and while it is
/// focused, hovered, pressed or disabled. The focus stays.
#[test]
fn invalid_and_busy_move_nothing() {
    type Do = fn(&mut Harness<'static, V>, egui::Pos2);
    let with: [(&str, Do); 6] = [
        ("alone", |_, _| {}),
        ("focused", |h, _| h.key_press(Key::Tab)),
        ("hovered", |h, at| h.hover_at(at)),
        ("focused and hovered", |h, at| {
            h.key_press(Key::Tab);
            h.hover_at(at);
        }),
        ("pressed", |h, at| {
            h.hover_at(at);
            h.step();
            h.drag_at(at);
        }),
        ("disabled", |h, _| h.state_mut().disabled = true),
    ];
    let mut problems = vec![];
    for (state, able, set) in [INVALID, WAITING] {
        for &what in able {
            for place in [Room::Plain, Room::Narrow, Room::Rtl, Room::Line, Room::Dialog] {
                for (name, go) in with {
                    let case = format!("{what} in {place:?}, {name}");
                    let mut h = settled(harness(what, place));
                    let at = bounds(
                        &h.query_all_by(|n| n.data().supports_action(Action::Click) && n.label().as_deref() != Some("About")).next().unwrap().accesskit_node(),
                    );
                    go(&mut h, at.unwrap().center());
                    let mut h = settled(h);
                    let (start, focus) = (parts(&h), h.ctx.memory(|m| m.focused()));
                    for on in [true, false] {
                        set(h.state_mut(), on);
                        for frame in 0..4 {
                            h.step();
                            if let Some(m) = moved(&start, &parts(&h)) {
                                problems.push(format!("{case}, {state} {on}, frame {frame}: {m}"));
                                break;
                            }
                        }
                        if h.ctx.memory(|m| m.focused()) != focus {
                            problems.push(format!("{case}, {state} {on}: the focus went"));
                        }
                    }
                }
            }
        }
    }
    report("invalid and busy", &problems);
}

/// The fields with a list of options.
const LISTS: [&str; 7] = ["select", "select search", "combobox", "combobox several", "combobox clearable", "chips", "autocomplete"];

/// The same with the list of options open.
#[test]
fn invalid_and_busy_leave_an_open_list_where_it_is() {
    let mut problems = vec![];
    for (state, _, set) in [INVALID, WAITING] {
        for what in LISTS {
            for place in [Room::Plain, Room::Narrow, Room::Rtl, Room::Dialog] {
                let case = format!("{what} in {place:?}, {state}");
                let mut h = settled(harness(what, place));
                open(&mut h);
                let start = parts(&h);
                assert!(start.iter().any(|p| p.0.starts_with("ListBoxOption")), "{case}: no options");
                for on in [true, false] {
                    set(h.state_mut(), on);
                    for frame in 0..4 {
                        h.step();
                        if let Some(m) = moved(&start, &parts(&h)) {
                            problems.push(format!("{case} {on}, frame {frame}: {m}"));
                            break;
                        }
                    }
                    let says = h.root().children_recursive().any(|n| {
                        let n = n.accesskit_node();
                        n.data().is_busy() || n.data().invalid().is_some()
                    });
                    assert_eq!(says, on, "{case} {on}: the tree says otherwise");
                }
            }
        }
    }
    report("open lists", &problems);
}

/// A list that says it is loading is as large as one with a single option. When the options arrive
/// the field stays, and the list is where one opened with them would be.
#[test]
fn a_list_that_was_loading_is_as_one_opened_with_its_options() {
    // A Select wide enough for "Loading" on one line.
    let wide = || Some("Quite long".to_owned());
    let mut problems = vec![];
    for what in LISTS {
        for place in [Room::Plain, Room::Narrow, Room::Rtl, Room::Dialog] {
            for push in [0.0, 330.0] {
                // (A dialog that high has another place.)
                if push > 0.0 && place == Room::Dialog {
                    continue;
                }
                let case = format!("{what} in {place:?}, {push} down");
                let popup = |h: &Harness<'_, V>| parts(h).into_iter().filter(|p| p.0 == "popup").map(|p| p.1).min_by(|a, b| a.area().total_cmp(&b.area()));
                let with = |options| {
                    let mut h = settled(harness_with(what, place, |v| {
                        (v.push, v.options, v.say) = (push, options, wide());
                        v.many = bisque_ui::Selection::new();
                    }));
                    open(&mut h);
                    popup(&h).expect("open")
                };
                let (one, want) = (with(1), with(40));
                let mut h = settled(harness_with(what, place, |v| {
                    (v.push, v.say) = (push, wide());
                    // (Chips have no names without options.)
                    v.many = bisque_ui::Selection::new();
                    (v.busy, v.options) = (true, 0);
                }));
                let field = places(&h);
                open(&mut h);
                let loading = h.output().shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text().starts_with("Loading")));
                assert!(loading, "{case}: doesn't say it is loading");
                let waiting = popup(&h).expect("open");
                if far(waiting, one) {
                    problems.push(format!("{case}: loading {waiting:?}, with one option {one:?}"));
                }
                (h.state_mut().busy, h.state_mut().options) = (false, 40);
                for frame in 0..8 {
                    h.step();
                    if !same(field, places(&h), 0.6) {
                        problems.push(format!("{case}, frame {frame}: the field moves: {field:?} -> {:?}", places(&h)));
                        break;
                    }
                }
                let is = popup(&h).expect("open");
                if far(is, want) {
                    problems.push(format!("{case}: {is:?}, opened with them {want:?}"));
                }
            }
        }
    }
    report("loaded", &problems);
}

/// Opens or closes what the component is in.
fn show(h: &mut Harness<'static, V>, on: bool) {
    if h.state().room == Room::Card {
        h.hover_at(if on { ABOUT.center() } else { egui::pos2(395.0, 455.0) });
    } else {
        h.state_mut().shown = on;
    }
}

/// While a dialog, popover or hover card animates in or out, what is in it is where it is without
/// an animation; also when it turns around half way.
#[test]
fn nothing_moves_while_an_overlay_animates() {
    let mut problems = vec![];
    for place in [Room::Dialog, Room::Popover, Room::Card] {
        for what in ALL {
            let case = format!("{what} in {place:?}");
            let closed = |seconds| settled(harness_with(what, place, |v| (v.shown, v.animation) = (false, seconds)));
            let (mut h, mut still) = (closed(0.2), closed(0.0));
            assert!(h.state().places.is_empty(), "{case}: shown while closed");
            // In, half way out, in again, out: 12 frames each way.
            for (on, frames) in [(true, 20), (false, 6), (true, 20), (false, 20)] {
                let rest = still.state().places.last().map(|p| p.1);
                for h in [&mut h, &mut still] {
                    h.state_mut().places.clear();
                    show(h, on);
                    h.run_steps(frames);
                }
                let (seen, want) = (&h.state().places, &still.state().places);
                // It is there all the while, and gone in the end.
                let there = if on { frames - 2..=frames } else { frames.min(10)..=frames.min(15) };
                if !there.contains(&seen.len()) {
                    problems.push(format!("{case}, open {on}: seen on {} of {frames} frames", seen.len()));
                }
                // Opening, frame by frame; closing, where it was, as without an animation it is gone.
                for (n, p) in seen.iter().enumerate() {
                    let want = if on { want.get(n).or(want.last()).map(|p| p.1) } else { rest };
                    if !same(p.1, want.unwrap(), 0.6) {
                        problems.push(format!("{case}, open {on}, frame {n}: {:?}, without an animation {want:?}", p.1));
                        break;
                    }
                }
            }
        }
    }
    report("animation", &problems);
}

/// Opened `times` times: the last time it is where it stays from the first frame it shows, which is
/// where it was the first time.
fn no_jump_when_opened(times: usize) {
    let mut problems = vec![];
    for place in [Room::Dialog, Room::Popover, Room::Card] {
        for what in ALL {
            let mut h = settled(harness_with(what, place, |v| v.shown = false));
            let mut stayed = None;
            for time in 1..=times {
                h.state_mut().places.clear();
                show(&mut h, true);
                h.run_steps(10);
                stayed = stayed.or(Some(places(&h)));
                if time < times {
                    show(&mut h, false);
                    h.run_steps(10);
                }
            }
            let (first, last) = (h.state().places[0].1, places(&h));
            if !same(first, last, 0.6) {
                problems.push(format!("{what} in {place:?}: {first:?}, then {last:?}"));
            }
            if !same(stayed.unwrap(), last, 0.6) {
                problems.push(format!("{what} in {place:?}: {stayed:?} the first time, later {last:?}"));
            }
        }
    }
    report("opening", &problems);
}

#[test]
fn an_overlay_opens_where_it_stays() {
    no_jump_when_opened(1);
}

#[test]
fn an_overlay_opens_again_where_it_stays() {
    no_jump_when_opened(2);
}

/// A list or menu that is open in a dialog that animates out: beside its field or gone, and gone
/// with the dialog.
#[test]
fn a_popup_goes_with_the_dialog_it_is_in() {
    let mut problems = vec![];
    for (what, role) in POPUPS {
        let mut h = settled(harness_with(what, Room::Dialog, |v| v.shown = false));
        h.state_mut().animation = 0.2;
        show(&mut h, true);
        h.run_steps(20);
        open(&mut h);
        popup_sound(&h, role, WINDOW, what, &mut problems);
        let find = |h: &Harness<'_, V>| h.query_all_by_role(role).next().and_then(|n| bounds(&n.accesskit_node()));
        let at = find(&h).expect("open");
        show(&mut h, false);
        for frame in 0..20 {
            h.step();
            if let Some(r) = find(&h).filter(|r| far(*r, at)) {
                problems.push(format!("{what}, frame {frame}: {at:?} -> {r:?}"));
            }
        }
        if let Some(r) = find(&h) {
            problems.push(format!("{what}: still there: {r:?}"));
        }
    }
    report("popups in a dialog that closes", &problems);
}
