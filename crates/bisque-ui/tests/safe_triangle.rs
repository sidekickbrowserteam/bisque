//! The safe triangle in real menus, not in a trivial layout: three levels deep, at every corner
//! of the window (submenus flip to the other side or shift to fit), right-to-left, in a context
//! menu opened at the edges, in a menubar, at 30, 60 and 144 frames per second.
//!
//! The property (Floating UI `safePolygon`, Base UI, Radix "pointer grace"): any straight move,
//! faster than a crawl, from a point on a submenu's item to a point in its open submenu keeps the
//! whole chain open on every frame, never lets an item it crosses (in the parent or any ancestor
//! menu) take focus, and ends with the item under the pointer focused. A submenu item crossed
//! slowly on the way may open its own submenu: that one closes once the pointer stops. Plus what must close:
//! stopping over a sibling, turning away, crawling, and heading back to an ancestor.

use bisque_test::User;
use bisque_ui::core::locale::Direction;
use bisque_ui::{Button, ContextMenu, Locale, MenuButton, MenuParts, Menubar};
use egui::accesskit::Role;
use egui::{Event, PointerButton, Pos2, Rect, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

const W: f32 = 900.0;
const H: f32 = 620.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Root {
    /// A menu button at this point of the window.
    Button(Pos2),
    /// A context menu over the whole window, opened by a right-click at this point.
    Context(Pos2),
    /// A menubar at the top left.
    Bar,
    /// A menu button in a window this wide: submenus can't fit beside their parents, so level 3
    /// flips over level 1.
    Narrow(f32),
}

struct S {
    root: Root,
    rtl: bool,
}

const A: [&str; 8] = ["A1", "Sub", "A3", "A4", "A5", "A6", "A7", "A8"];
const B: [&str; 8] = ["B1", "B2", "Deep", "B4", "B5", "B6", "B7", "B8"];
const C: [&str; 6] = ["C1", "C2", "C3", "C4", "C5", "C6"];

fn row(ui: &mut egui::Ui, label: &str) {
    egui::Frame::new().inner_margin(4).show(ui, |ui| {
        ui.set_width(130.0);
        ui.label(label);
    });
}

fn level(ui: &mut egui::Ui, m: &mut MenuParts, names: &[&'static str], depth: usize) {
    for name in names {
        if (depth == 0 && *name == "Sub") || (depth == 1 && *name == "Deep") {
            m.submenu(ui, *name, false, |ui, _| row(ui, name), |ui, m| level(ui, m, if depth == 0 { &B } else { &C }, depth + 1));
        } else {
            m.item(ui, *name, false, |ui, _| row(ui, name));
        }
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.rtl {
        bisque_ui::set_locale(ui.ctx(), Locale::new("en").direction(Direction::Rtl));
    }
    match s.root {
        Root::Narrow(_) => {
            let rect = Rect::from_min_size(Pos2::new(4.0, 4.0), Vec2::new(70.0, 30.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                MenuButton::new("Root").show(ui, |ui, _| row_small(ui, "Root"), |ui, m| level(ui, m, &A, 0));
            });
        }
        Root::Button(at) => {
            let rect = Rect::from_min_size(at, Vec2::new(70.0, 30.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                MenuButton::new("Root").show(ui, |ui, _| row_small(ui, "Root"), |ui, m| level(ui, m, &A, 0));
            });
        }
        Root::Context(_) => {
            let area = Button::new("Canvas").show(ui, |ui, _| {
                ui.allocate_exact_size(Vec2::new(W - 20.0, H - 20.0), egui::Sense::hover());
            });
            ContextMenu::new("Root").show(&area.response, |ui, m| level(ui, m, &A, 0));
        }
        Root::Bar => {
            let layout = if s.rtl { egui::Layout::right_to_left(egui::Align::Min) } else { egui::Layout::left_to_right(egui::Align::Min) };
            ui.with_layout(layout, |ui| {
                Menubar::new("App").show(ui, |ui, bar| {
                    bar.menu(ui, "Root", false, |ui, _| row_small(ui, "Root"), |ui, m| level(ui, m, &A, 0));
                    bar.menu(ui, "Other", false, |ui, _| row_small(ui, "Other"), |ui, m| level(ui, m, &C, 2));
                });
            });
        }
    }
}

fn row_small(ui: &mut egui::Ui, label: &str) {
    egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(label));
}

fn user(root: Root, rtl: bool, fps: f32) -> User<'static, S> {
    let width = if let Root::Narrow(w) = root { w } else { W };
    let h = Harness::builder().with_size(egui::vec2(width, H)).with_step_dt(1.0 / fps).build_ui_state(scene, S { root, rtl });
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn menus(u: &User<'_, S>) -> Vec<String> {
    u.query_all_by_role(Role::Menu).map(|n| n.accesskit_node().label().unwrap_or_default()).collect()
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f32 {
        (self.next() % 10_000) as f32 / 10_000.0
    }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[(self.next() % xs.len() as u64) as usize]
    }
    /// A point inside `r`, 3 points from its edges.
    fn inside(&mut self, r: Rect) -> Pos2 {
        let r = r.shrink(3.0);
        Pos2::new(r.left() + r.width() * self.unit(), r.top() + r.height() * self.unit())
    }
}

/// Where the pointer is (the tests move it only through these helpers).
struct Mouse {
    at: Pos2,
}

impl Mouse {
    fn to(&mut self, u: &mut User<'_, S>, to: Pos2, frames: usize) {
        let from = self.at;
        for i in 1..=frames.max(1) {
            u.harness().event(Event::PointerMoved(from + (to - from) * (i as f32 / frames.max(1) as f32)));
            u.harness().step();
        }
        self.at = to;
    }

    fn rest(&self, u: &mut User<'_, S>, seconds: f32, fps: f32) {
        for _ in 0..(seconds * fps).ceil() as usize {
            u.harness().step();
        }
    }
}

/// Open the root menu and return the pointer where it is.
fn open_root(u: &mut User<'_, S>, root: Root) -> Mouse {
    match root {
        Root::Context(at) => {
            u.harness().event(Event::PointerMoved(at));
            u.press_at(at, PointerButton::Secondary);
            u.release_at(at, PointerButton::Secondary);
            u.settle();
            Mouse { at }
        }
        _ => {
            let at = u.rect("Root").center();
            u.click("Root");
            u.settle();
            Mouse { at }
        }
    }
}

/// Open `item`'s submenu by resting the pointer on it.
fn hover_open(u: &mut User<'_, S>, mouse: &mut Mouse, item: &str, fps: f32) {
    let target = u.rect(item).center();
    mouse.to(u, target, 8);
    mouse.rest(u, 0.25, fps);
    u.settle();
}

/// Move in a straight line from `mouse.at` to `to` at `speed` points per second, checking
/// every frame: the chain stays `chain`, and focus is only ever on `allowed`.
#[allow(clippy::too_many_arguments)]
fn dive(u: &mut User<'_, S>, mouse: &mut Mouse, to: Pos2, speed: f32, fps: f32, chain: &[&str], allowed: &[&str], what: &str) {
    let from = mouse.at;
    let frames = ((from.distance(to) / speed) * fps).ceil().max(1.0) as usize;
    for i in 1..=frames {
        let p = from + (to - from) * (i as f32 / frames as f32);
        u.harness().event(Event::PointerMoved(p));
        u.harness().step();
        let open = menus(u);
        // The chain must hold. A submenu item crossed slowly (over 100 ms on it) may open on the
        // way, and stays open while the pointer is in its own safe area: that's the polygon
        // working, as in Radix. It closes once the pointer stops (checked after landing).
        let holds = open.len() >= chain.len() && open[..chain.len()] == *chain && open.len() <= chain.len() + 1;
        assert!(holds, "{what}: frame {i}/{frames} at {p:?}: the chain broke: {open:?}");
        let f = u.focused();
        assert!(f.as_deref().is_some_and(|f| allowed.contains(&f)), "{what}: frame {i}/{frames} at {p:?}: focus went to {f:?}");
    }
    mouse.at = to;
}

fn label_at(u: &User<'_, S>, names: &[&'static str], p: Pos2) -> Option<&'static str> {
    names.iter().copied().find(|n| u.rect(n).contains(p))
}

/// Run `trials` random dives into level 2 (from Sub) and level 3 (from Deep) for a root.
fn battle(root: Root, rtl: bool, seed: u64, trials: usize) {
    // `SAFE_TRIANGLE_SCALE=10 cargo t --test safe_triangle` for a deeper search.
    let scale: usize = std::env::var("SAFE_TRIANGLE_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    let trials = trials * scale.max(1);
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for trial in 0..trials {
        let fps = [30.0, 60.0, 144.0][(rng.next() % 3) as usize];
        let speed = 300.0 + 1700.0 * rng.unit();
        let deep = rng.next().is_multiple_of(2);
        let mut u = user(root, rtl, fps);
        let mut mouse = open_root(&mut u, root);
        assert_eq!(menus(&u), ["Root"], "{root:?} trial {trial}: root opens");
        hover_open(&mut u, &mut mouse, "Sub", fps);
        assert_eq!(menus(&u), ["Root", "Sub"], "{root:?} trial {trial}: Sub opens on hover");

        let (trigger, names, chain): (&str, &[&'static str], Vec<&str>) = if deep {
            // Into level 2 first (itself a dive), then rest on Deep.
            let start = rng.inside(u.rect("Sub"));
            mouse.to(&mut u, start, 2);
            let deep_at = rng.inside(u.rect("Deep"));
            let mut allowed: Vec<&str> = B.to_vec();
            allowed.push("Sub");
            dive(&mut u, &mut mouse, deep_at, speed, fps, &["Root", "Sub"], &allowed, &format!("{root:?} rtl={rtl} trial {trial}: Sub -> Deep"));
            mouse.rest(&mut u, 0.25, fps);
            u.settle();
            assert_eq!(menus(&u), ["Root", "Sub", "Deep"], "{root:?} trial {trial}: Deep opens on hover");
            ("Deep", &C, vec!["Root", "Sub", "Deep"])
        } else {
            ("Sub", &B, vec!["Root", "Sub"])
        };
        let start = rng.inside(u.rect(trigger));
        mouse.to(&mut u, start, 2);
        let target_name = rng.pick(names);
        let to = rng.inside(u.rect(target_name));
        let mut allowed: Vec<&str> = names.to_vec();
        allowed.push(trigger);
        let what = format!("{root:?} rtl={rtl} trial {trial} ({fps} fps, {speed:.0} pt/s): {trigger} {start:?} -> {target_name} {to:?}");
        dive(&mut u, &mut mouse, to, speed, fps, &chain, &allowed, &what);
        // Rest past the 100 ms hover delay (settle doesn't wait for timers).
        mouse.rest(&mut u, 0.25, fps);
        u.settle();
        let mut expected = chain.clone();
        if target_name == "Deep" {
            expected.push("Deep"); // landed on a submenu item and rested: it opens
        }
        assert_eq!(menus(&u), expected, "{what}: after landing");
        assert_eq!(u.focused().as_deref(), label_at(&u, names, to), "{what}: the item under the pointer");
    }
}

// --- the property, everywhere ------------------------------------------------------------

#[test]
fn dives_from_the_top_left_where_submenus_open_to_the_right() {
    battle(Root::Button(Pos2::new(10.0, 10.0)), false, 1, 24);
}

#[test]
fn dives_from_the_top_right_where_submenus_flip_to_the_left() {
    battle(Root::Button(Pos2::new(W - 80.0, 10.0)), false, 2, 24);
}

#[test]
fn dives_from_the_bottom_left_where_menus_open_upwards_and_submenus_shift() {
    battle(Root::Button(Pos2::new(10.0, H - 40.0)), false, 3, 24);
}

#[test]
fn dives_from_the_bottom_right_where_everything_flips() {
    battle(Root::Button(Pos2::new(W - 80.0, H - 40.0)), false, 4, 24);
}

#[test]
fn dives_from_the_middle() {
    battle(Root::Button(Pos2::new(W / 2.0 - 35.0, H / 2.0 - 60.0)), false, 5, 16);
}

#[test]
fn dives_in_right_to_left_layouts() {
    battle(Root::Button(Pos2::new(W / 2.0, 10.0)), true, 6, 16);
    battle(Root::Button(Pos2::new(60.0, 10.0)), true, 7, 16);
}

#[test]
fn dives_in_context_menus_opened_at_the_edges() {
    for (i, at) in [Pos2::new(30.0, 30.0), Pos2::new(W - 30.0, 40.0), Pos2::new(40.0, H - 30.0), Pos2::new(W - 30.0, H - 30.0), Pos2::new(W / 2.0, H / 2.0)]
        .into_iter()
        .enumerate()
    {
        battle(Root::Context(at), false, 10 + i as u64, 10);
    }
}

#[test]
fn dives_in_narrow_windows_where_submenus_overlap_their_ancestors() {
    for (i, w) in [300.0, 330.0, 380.0, 420.0, 460.0].into_iter().enumerate() {
        battle(Root::Narrow(w), false, 30 + i as u64, 16);
    }
}

#[test]
fn dives_in_a_menubar() {
    battle(Root::Bar, false, 20, 16);
    battle(Root::Bar, true, 21, 12);
}

// --- what must close ---------------------------------------------------------------------

/// A scene with Sub open from the top left, the pointer on Sub's left part.
fn sub_open(fps: f32) -> (User<'static, S>, Mouse) {
    let root = Root::Button(Pos2::new(10.0, 10.0));
    let mut u = user(root, false, fps);
    let mut mouse = open_root(&mut u, root);
    hover_open(&mut u, &mut mouse, "Sub", fps);
    let start = u.rect("Sub").left_center() + Vec2::new(10.0, 0.0);
    mouse.to(&mut u, start, 2);
    assert_eq!(menus(&u), ["Root", "Sub"]);
    (u, mouse)
}

#[test]
fn stopping_on_a_sibling_on_the_way_closes_the_submenu_and_focuses_the_sibling() {
    // Floating UI: resting in the triangle (40 ms) means the user changed their mind. The item
    // under the resting pointer becomes current without waiting for it to move again.
    for fps in [30.0, 60.0, 144.0] {
        let (mut u, mut mouse) = sub_open(fps);
        let far = u.rect("B8").center();
        let a3 = u.rect("A3");
        // Along the line to B8, stop while still over A3.
        let from = mouse.at;
        let t = (a3.center().y - from.y) / (far.y - from.y);
        let stop = from + (far - from) * t;
        assert!(a3.contains(stop), "{fps}: the stop point is on A3");
        dive(&mut u, &mut mouse, stop, 900.0, fps, &["Root", "Sub"], &["Sub"], &format!("{fps} fps: towards B8"));
        mouse.rest(&mut u, 0.3, fps);
        u.settle();
        assert_eq!(menus(&u), ["Root"], "{fps}: resting closed it");
        assert_eq!(u.focused().as_deref(), Some("A3"), "{fps}: the sibling under the pointer is current");
    }
}

#[test]
fn turning_away_from_the_submenu_closes_it_at_once() {
    for fps in [30.0, 60.0, 144.0] {
        let (mut u, mut mouse) = sub_open(fps);
        // Down and to the left: away from the submenu (on the right), over A4.
        let a4 = u.rect("A4");
        let to = Pos2::new(a4.left() + 6.0, a4.center().y);
        mouse.to(&mut u, to, 4);
        u.frames(3);
        assert_eq!(menus(&u), ["Root"], "{fps}: turning away closed it");
        assert_eq!(u.focused().as_deref(), Some("A4"), "{fps}");
    }
}

#[test]
fn crawling_towards_the_submenu_is_not_heading_for_it() {
    // Slower than 100 points per second inside the triangle counts as not heading there.
    let fps = 60.0;
    let (mut u, mut mouse) = sub_open(fps);
    let to = u.rect("B6").center();
    let from = mouse.at;
    let mut closed_at = None;
    for i in 1..=240 {
        let p = from + (to - from) * (i as f32 / 600.0); // 40 % of the way in 4 s: ~ 30 pt/s
        u.harness().event(Event::PointerMoved(p));
        u.harness().step();
        if menus(&u) == ["Root"] {
            closed_at = Some(i);
            break;
        }
    }
    assert!(closed_at.is_some(), "a crawl never closed it");
    let _ = &mut mouse;
}

#[test]
fn heading_from_level_three_back_to_a_level_one_sibling_closes_both_submenus() {
    let fps = 60.0;
    let (mut u, mut mouse) = sub_open(fps);
    let deep = u.rect("Deep").center();
    mouse.to(&mut u, deep, 10);
    mouse.rest(&mut u, 0.25, fps);
    u.settle();
    assert_eq!(menus(&u), ["Root", "Sub", "Deep"]);
    let c3 = u.rect("C3").center();
    mouse.to(&mut u, c3, 10);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("C3"));
    // Straight back to A6 in the root menu, crossing level 2.
    let a6 = u.rect("A6").center();
    mouse.to(&mut u, a6, 12);
    mouse.rest(&mut u, 0.2, fps);
    u.settle();
    assert_eq!(menus(&u), ["Root"], "both submenus closed");
    assert_eq!(u.focused().as_deref(), Some("A6"));
}

#[test]
fn the_keyboard_inside_a_submenu_keeps_it_when_the_pointer_wanders_off() {
    let fps = 60.0;
    let (mut u, mut mouse) = sub_open(fps);
    let b2 = u.rect("B2").center();
    mouse.to(&mut u, b2, 8);
    u.key(egui::Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Deep"));
    // The pointer leaves for empty space, away from everything.
    mouse.to(&mut u, Pos2::new(W - 5.0, H - 5.0), 6);
    mouse.rest(&mut u, 0.3, fps);
    u.settle();
    assert_eq!(menus(&u), ["Root", "Sub"], "focus is inside: the submenu stays");
}

#[test]
fn many_round_trips_between_levels_never_leave_a_menu_behind() {
    let fps = 60.0;
    let (mut u, mut mouse) = sub_open(fps);
    let mut rng = Rng(99);
    for round in 0..30 {
        // Into Sub's submenu and Deep's, then back to a random root item, many times.
        let deep = rng.inside(u.rect("Deep"));
        mouse.to(&mut u, deep, 6);
        mouse.rest(&mut u, 0.2, fps);
        u.settle();
        let name = rng.pick(&C);
        let c = rng.inside(u.rect(name));
        mouse.to(&mut u, c, 6);
        u.settle();
        assert_eq!(menus(&u), ["Root", "Sub", "Deep"], "round {round}");
        let name = rng.pick(&["A3", "A4", "A5", "A6", "A7", "A8"]);
        let a = rng.inside(u.rect(name));
        mouse.to(&mut u, a, 6);
        mouse.rest(&mut u, 0.2, fps);
        u.settle();
        assert_eq!(menus(&u), ["Root"], "round {round}: back in the root, both closed");
        let sub = rng.inside(u.rect("Sub"));
        mouse.to(&mut u, sub, 4);
        mouse.rest(&mut u, 0.2, fps);
        u.settle();
        assert_eq!(menus(&u), ["Root", "Sub"], "round {round}: Sub again");
    }
    u.key(egui::Key::Escape);
    u.key(egui::Key::Escape);
    u.key(egui::Key::Escape);
    u.settle();
    assert!(!bisque_ui::overlay::any_open(&u.harness().ctx));
}

#[test]
fn keyboard_focus_two_levels_down_keeps_the_whole_chain_when_the_pointer_wanders_off() {
    // Focus in level 3 is outside level 2's layer: only "a deeper submenu is open" keeps level 2.
    let fps = 60.0;
    let (mut u, mut mouse) = sub_open(fps);
    let deep = u.rect("Deep").center();
    mouse.to(&mut u, deep, 8);
    mouse.rest(&mut u, 0.25, fps);
    u.settle();
    assert_eq!(menus(&u), ["Root", "Sub", "Deep"]);
    u.key(egui::Key::ArrowRight);
    assert_eq!(u.focused().as_deref(), Some("C1"));
    // Off the window: no item is crossed on the way.
    u.harness().event(Event::PointerGone);
    mouse.rest(&mut u, 0.3, fps);
    u.settle();
    assert_eq!(menus(&u), ["Root", "Sub", "Deep"], "focus is two levels down: the chain stays");
    assert_eq!(u.focused().as_deref(), Some("C1"));
}
