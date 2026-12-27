//! What an eye would find on a picture, as rules: every page of the gallery and every popup of it, dark and light, wide
//! and narrow, in German and right to left (docs/changes/0126). `pictures.yml` draws the same scenes.

mod scenes;

use bisque_gallery::Page;
use bisque_ui::plain::contrast;
use egui::accesskit::Role;
use egui::{Color32, Rect, Shape, Vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use scenes::{for_each, page_rect, Stage, View};
use std::collections::BTreeMap;

const WIDE: View = View { size: Vec2::new(1180.0, 1360.0), scale: 1.0, dark: true, locale: None };

/// Words on the screen.
struct Words {
    text: String,
    /// The box of its lines, and what is inked of it.
    lines: Rect,
    ink: Rect,
    /// What it is painted in, and which of all shapes it is.
    clip: Rect,
    at: usize,
    rows: usize,
    size: f32,
    elided: bool,
    color: Color32,
    ground: Color32,
}

/// A filled rectangle nothing shows through, and which of all shapes it is.
struct Ground {
    rect: Rect,
    at: usize,
}

fn over(top: Color32, below: Color32) -> Color32 {
    let part = 1.0 - f32::from(top.a()) / 255.0;
    let [r, g, b] =
        [(top.r(), below.r()), (top.g(), below.g()), (top.b(), below.b())].map(|(t, b)| (f32::from(t) + f32::from(b) * part).round().min(255.0) as u8);
    Color32::from_rgb(r, g, b)
}

/// What is painted, in its order. The ground of words is what the filled rectangles before them make at their middle.
fn read(h: &Stage) -> (Vec<Words>, Vec<Ground>) {
    fn flat<'a>(shape: &'a Shape, clip: Rect, out: &mut Vec<(&'a Shape, Rect)>) {
        match shape {
            Shape::Vec(shapes) => shapes.iter().for_each(|s| flat(s, clip, out)),
            s => out.push((s, clip)),
        }
    }
    let mut shapes = Vec::new();
    for s in &h.output().shapes {
        flat(&s.shape, s.clip_rect, &mut shapes);
    }
    let (mut words, mut grounds) = (Vec::new(), Vec::new());
    let mut fills: Vec<(Rect, Color32)> = Vec::new();
    for (at, (shape, clip)) in shapes.into_iter().enumerate() {
        match shape {
            // A shadow isn't a ground.
            Shape::Rect(r) if r.fill.a() > 0 && r.blur_width == 0.0 => {
                let rect = r.rect.intersect(clip);
                fills.push((rect, r.fill));
                if r.fill.a() == 255 {
                    grounds.push(Ground { rect, at });
                }
            }
            Shape::Text(t) if !t.galley.text().trim().is_empty() => {
                let ink = t.visual_bounding_rect();
                let format = &t.galley.job.sections[0].format;
                let own = if format.color == Color32::PLACEHOLDER { t.fallback_color } else { format.color };
                let ground = fills.iter().filter(|(r, _)| r.contains(ink.center())).fold(Color32::BLACK, |below, (_, fill)| over(*fill, below));
                words.push(Words {
                    text: t.galley.text().to_owned(),
                    lines: t.galley.rect.translate(t.pos.to_vec2()),
                    ink,
                    clip,
                    at,
                    rows: t.galley.rows.len(),
                    size: format.font_id.size,
                    elided: t.galley.elided,
                    color: over(t.override_text_color.unwrap_or(own).gamma_multiply(t.opacity_factor), ground),
                    ground,
                });
            }
            _ => {}
        }
    }
    (words, grounds)
}

/// The controls whose words stand in one line in the middle.
const CONTROLS: [Role; 14] = [
    Role::Button,
    Role::Link,
    Role::ComboBox,
    Role::EditableComboBox,
    Role::ListBoxOption,
    Role::MenuItem,
    Role::MenuItemCheckBox,
    Role::MenuItemRadio,
    Role::Tab,
    Role::TextInput,
    Role::SearchInput,
    Role::PasswordInput,
    Role::NumberInput,
    Role::SpinButton,
];

/// What lies over the page and has to be in the window.
const POPUPS: [Role; 6] = [Role::ListBox, Role::Menu, Role::Dialog, Role::AlertDialog, Role::Tooltip, Role::Grid];

/// Everything wrong with what is on the screen, each with the rule it breaks.
fn faults(h: &Stage, page: Page) -> Vec<String> {
    let (words, grounds) = read(h);
    let screen = h.ctx.content_rect();
    let mut wrong = Vec::new();
    let nodes: Vec<_> = h.query_all(By::new()).filter(|n| n.accesskit_node().bounding_box().is_some()).collect();
    let disabled: Vec<Rect> = nodes.iter().filter(|n| n.accesskit_node().is_disabled()).map(|n| n.rect()).collect();
    let popups: Vec<_> = nodes.iter().filter(|n| POPUPS.contains(&n.accesskit_node().role())).map(|n| (n.accesskit_node().id(), n.rect())).collect();
    // Hidden below something that was painted later.
    let covered = |w: &Words| grounds.iter().any(|g| g.at > w.at && g.rect.contains(w.ink.center()));
    let seen: Vec<&Words> = words.iter().filter(|w| w.clip.contains(w.ink.center()) && screen.contains(w.ink.center()) && !covered(w)).collect();

    for w in &seen {
        // The columns of a grid may be too narrow for what is in them.
        if w.elided && page != Page::Grids {
            wrong.push(format!("cut short: {:?}", w.text));
        }
        // These two scroll to the side.
        let sideways = matches!(page, Page::ScrollAreas | Page::Grids);
        if !sideways && (w.ink.left() < w.clip.left() - 1.0 || w.ink.right() > w.clip.right() + 1.0) {
            wrong.push(format!("cut off at the side: {:?}, {} in {}", w.text, w.ink, w.clip));
        }
        // What can't be used needn't stand out.
        let needs = if w.size >= 24.0 { 3.0 } else { 4.5 };
        let ratio = contrast(w.color, w.ground);
        if ratio < needs - 0.01 && !disabled.iter().any(|d| d.contains(w.ink.center())) {
            wrong.push(format!("hard to read: {:?}, {ratio:.1} to 1, {:?} on {:?}", w.text, w.color, w.ground));
        }
    }

    // Two words at one place, with nothing between them.
    for (i, a) in seen.iter().enumerate() {
        for b in &seen[i + 1..] {
            let both = a.ink.intersect(a.clip).intersect(b.ink.intersect(b.clip));
            let between = |g: &Ground| (g.at > a.at) != (g.at > b.at) && g.rect.contains(both.center());
            if both.width() > 2.0 && both.height() > 3.0 && !grounds.iter().any(between) {
                wrong.push(format!("one over the other: {:?} and {:?}", a.text, b.text));
            }
        }
    }

    for n in &nodes {
        let (node, rect) = (n.accesskit_node(), n.rect());
        let (role, name) = (node.role(), node.label().unwrap_or_default());
        if POPUPS.contains(&role) && !page_scrolls(page, role) && !screen.expand(1.0).contains_rect(rect) {
            wrong.push(format!("out of the window: {role:?} {name:?} at {rect}"));
        }
        if !CONTROLS.contains(&role) || rect.height() > 48.0 {
            continue;
        }
        // The words of a popup over a control aren't the control's.
        let inside: Vec<_> = std::iter::successors(node.parent(), |p| p.parent()).collect();
        if popups.iter().any(|(id, popup)| *id != node.id() && !inside.iter().any(|p| p.id() == *id) && popup.intersects(rect)) {
            continue;
        }
        // Nor are the words of the page under a row that is scrolled out of its list.
        let scrolls = [Role::ScrollView, Role::ListBox, Role::Menu, Role::Tree];
        let list = inside.iter().filter(|p| scrolls.contains(&p.role())).filter_map(|p| p.bounding_box()).next();
        let scrolled_out = |l: egui::accesskit::Rect| !Rect::from_x_y_ranges(l.x0 as f32..=l.x1 as f32, l.y0 as f32..=l.y1 as f32).contains(rect.center());
        if list.is_some_and(scrolled_out) {
            continue;
        }
        let own: Vec<&&Words> = seen.iter().filter(|w| rect.contains(w.ink.center())).collect();
        for w in &own {
            if w.ink.left() < rect.left() - 1.0 || w.ink.right() > rect.right() + 1.0 {
                wrong.push(format!("wider than its control: {:?} in {role:?} {name:?}, {} in {rect}", w.text, w.ink));
            }
        }
        // One line, and nothing else above or below it.
        let line = own.first().map(|w| w.lines.center().y);
        if let Some(y) = line.filter(|y| own.iter().all(|w| w.rows == 1 && (w.lines.center().y - y).abs() < 3.0)) {
            if (y - rect.center().y).abs() > 1.5 {
                wrong.push(format!("not in the middle: {:?} in {role:?} {name:?}, {:.1} off", own[0].text, y - rect.center().y));
            }
        }
    }
    wrong
}

/// The page itself may be longer than the window.
fn page_scrolls(page: Page, role: Role) -> bool {
    match role {
        Role::Grid => matches!(page, Page::Calendars | Page::Grids),
        Role::ListBox => page == Page::ListBox,
        _ => false,
    }
}

/// The faults of all pages, the same one of several scenes once.
fn look_through(view: View) {
    let mut wrong: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut scenes = 0;
    for page in Page::ALL {
        for_each(page, view, |scene, h| {
            scenes += 1;
            for fault in faults(h, page) {
                let at = wrong.entry(format!("{page:?}: {fault}")).or_default();
                if at.last().map(String::as_str) != Some(scene) {
                    at.push(scene.to_owned());
                }
            }
        });
    }
    println!("{scenes} scenes");
    assert!(scenes > 2 * Page::ALL.len(), "the popups are found: {scenes}");
    let list: Vec<String> = wrong.iter().map(|(fault, at)| format!("{fault}  [{}, {} scenes]", at[0], at.len())).collect();
    assert!(list.is_empty(), "{} faults, {view:?}:\n{}", list.len(), list.join("\n"));
}

#[test]
fn nothing_looks_wrong_in_the_dark() {
    look_through(WIDE);
}

#[test]
fn nothing_looks_wrong_in_the_light() {
    look_through(View { dark: false, ..WIDE });
}

#[test]
fn nothing_looks_wrong_in_a_narrow_window() {
    look_through(View { size: Vec2::new(760.0, 1900.0), scale: 1.5, ..WIDE });
}

#[test]
fn nothing_looks_wrong_in_german() {
    look_through(View { locale: Some("Deutsch"), ..WIDE });
}

#[test]
fn nothing_looks_wrong_from_right_to_left() {
    look_through(View { dark: false, locale: Some("English, right-to-left"), ..WIDE });
}

/// The popups of each component are among the scenes, by the name of what opens them.
#[test]
fn the_scenes_have_the_popups_of_every_component() {
    let of = |page: Page| {
        let mut names = Vec::new();
        for_each(page, WIDE, |scene, h| {
            assert!(page_rect(h).is_positive());
            names.push(scene.to_owned());
        });
        names
    };
    for (page, some) in [
        (Page::Disclosure, "open Show details"),
        (Page::Dialogs, "open Edit profile"),
        (Page::Calendars, "open month"),
        (Page::DateFields, "open Calendar, Trip"),
        (Page::Select, "open Smoothie"),
        (Page::Combobox, "open Recipe"),
        (Page::Menus, "open Insert"),
        (Page::Tooltips, "hover Ada Lovelace"),
        (Page::Plain, "open Size"),
        (Page::PlainMore, "open File actions"),
        (Page::PlainFloats, "open Delete it"),
        (Page::PlainRest, "open Document"),
        (Page::Gesso, "open Best fruit"),
        (Page::GessoMore, "open Page"),
        (Page::GessoMore, "open More to do"),
        (Page::GessoFloats, "open Delete the page"),
        (Page::GessoFloats, "open What is this?"),
        (Page::GessoLists, "open A fruit"),
        (Page::GessoDates, "open Calendar, We meet on"),
        (Page::GessoTasks, "open View"),
    ] {
        let names = of(page);
        assert!(names.iter().any(|n| n == some), "{page:?}: {names:?}");
    }
}

/// The rules find what they are for.
#[test]
fn the_rules_find_what_is_wrong() {
    use egui_kittest::Harness;
    let faults_of = |draw: fn(&mut egui::Ui)| {
        let mut h: Stage = Harness::builder().with_size(Vec2::new(400.0, 300.0)).build_ui_state(
            move |ui, _: &mut bisque_gallery::Gallery| {
                ui.painter().rect_filled(ui.max_rect().expand(20.0), 0.0, Color32::WHITE);
                draw(ui);
            },
            bisque_gallery::Gallery::default(),
        );
        h.run_steps(2);
        faults(&h, Page::Buttons)
    };
    fn say(ui: &egui::Ui, x: f32, y: f32, color: Color32) {
        ui.painter().text(egui::pos2(x, y), egui::Align2::LEFT_CENTER, "words", egui::FontId::proportional(14.0), color);
    }
    fn button(ui: &mut egui::Ui, dx: f32, dy: f32) {
        let rect = Rect::from_min_size(egui::pos2(50.0, 40.0), Vec2::new(60.0, 30.0));
        let r = ui.interact(rect, ui.scope_id().with("b"), egui::Sense::click());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "it"));
        ui.painter().text(rect.center() + Vec2::new(dx, dy), egui::Align2::CENTER_CENTER, "words", egui::FontId::proportional(14.0), Color32::BLACK);
    }
    let has = |found: &[String], what: &str| assert!(found.iter().any(|f| f.starts_with(what)), "{what}: {found:?}");
    assert_eq!(faults_of(|ui| say(ui, 50.0, 50.0, Color32::BLACK)), Vec::<String>::new());
    assert_eq!(faults_of(|ui| button(ui, 0.0, 0.0)), Vec::<String>::new());
    has(&faults_of(|ui| say(ui, 50.0, 50.0, Color32::from_gray(170))), "hard to read");
    has(
        &faults_of(|ui| {
            say(ui, 50.0, 50.0, Color32::BLACK);
            say(ui, 60.0, 52.0, Color32::BLACK);
        }),
        "one over the other",
    );
    has(&faults_of(|ui| button(ui, 0.0, 4.0)), "not in the middle");
    has(&faults_of(|ui| button(ui, 20.0, 0.0)), "wider than its control");
    has(&faults_of(|ui| _ = ui.add_sized([40.0, 20.0], egui::Label::new("many words in a row").truncate())), "cut short");
    has(
        &faults_of(|ui| {
            ui.set_clip_rect(Rect::from_min_size(egui::pos2(50.0, 40.0), Vec2::new(30.0, 30.0)));
            say(ui, 50.0, 50.0, Color32::BLACK);
        }),
        "cut off at the side",
    );
}
