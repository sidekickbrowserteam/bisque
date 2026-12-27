//! What there is to see in the gallery: every page at rest, with the keyboard on a control, and with each of its popups
//! open. The visual rules (`tests/visual.rs`) and the pictures (`examples/pictures.rs`) go through the same scenes. The
//! popups are found in the accessibility tree, so those of a new component come by themselves.

use bisque_gallery::{Gallery, Page};
use bisque_ui::core::Date;
use egui::accesskit::{Action, Role};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use egui_kittest::Harness;

/// The gallery without a window.
pub type Stage = Harness<'static, Gallery>;

/// How it is looked at.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub size: Vec2,
    pub scale: f32,
    pub dark: bool,
    /// The name of a locale of the gallery other than the first.
    pub locale: Option<&'static str>,
}

/// What is done to a page before it is looked at.
#[derive(Clone, Copy, Debug)]
enum Scene {
    /// Tab until the page has the focus.
    Focus,
    /// A click on the n-th control that opens something.
    Open(usize),
    /// The pointer rests on it.
    Hover(&'static str),
    /// A click with the other button.
    Context(&'static str),
    /// Clicks, one after the other.
    Click(&'static [&'static str]),
}

/// What no control of the page says that it opens.
fn others(page: Page) -> &'static [Scene] {
    match page {
        Page::Tooltips => &[
            Scene::Hover("Bold"),
            Scene::Hover("Top"),
            Scene::Hover("Left"),
            Scene::Hover("Right"),
            Scene::Hover("Shipping info"),
            Scene::Hover("Ada Lovelace"),
        ],
        Page::Toasts => &[Scene::Click(&["Five at once"]), Scene::Click(&["Error (urgent)", "With Undo (stays)"])],
        Page::Menus => &[Scene::Context("Canvas"), Scene::Click(&["Insert", "Shape"])],
        _ => &[],
    }
}

/// `page`, as `view` says, on the same day every day.
pub fn stage(page: Page, view: View) -> Stage {
    let today = Date::new(2026, 6, 17).expect("a date");
    let mut h = Harness::builder()
        .with_size(view.size)
        .with_pixels_per_point(view.scale)
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(|ui, g: &mut Gallery| g.ui(ui), Gallery::on(today));
    bisque_ui::install(&h.ctx);
    h.state_mut().page = Some(page);
    h.run_steps(3);
    if !view.dark {
        click(&mut h, "Dark theme");
    }
    if let Some(locale) = view.locale {
        click(&mut h, locale);
    }
    h.event(Event::PointerGone);
    // What these clicks said isn't part of the page.
    h.state_mut().log.clear();
    h.run_steps(8);
    h
}

/// Every scene of `page`: a name for it, and the page after it. Each begins with a new gallery.
pub fn for_each(page: Page, view: View, mut look: impl FnMut(&str, &mut Stage)) {
    let mut h = stage(page, view);
    look("rest", &mut h);
    let openers = openers(&h);
    let scenes = [Scene::Focus].into_iter().chain((0..openers.len()).map(Scene::Open)).chain(others(page).iter().copied());
    for scene in scenes {
        let mut h = stage(page, view);
        let name = match scene {
            Scene::Focus => {
                focus(&mut h);
                "focus".to_owned()
            }
            Scene::Open(n) => {
                press(&mut h, openers[n].1, PointerButton::Primary);
                // A click in the field of a combobox only puts the focus there.
                let field = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
                    n.is_focused() && n.role() == Role::EditableComboBox && n.data().is_expanded() == Some(false)
                };
                if h.query_all(By::new().predicate(field)).next().is_some() {
                    h.key_press(Key::ArrowDown);
                    h.run_steps(16);
                }
                format!("open {}", openers[n].0)
            }
            Scene::Hover(name) => {
                let at = place(&h, name);
                h.event(Event::PointerMoved(at));
                h.run_steps(60);
                format!("hover {name}")
            }
            Scene::Context(name) => {
                let at = place(&h, name);
                press(&mut h, at, PointerButton::Secondary);
                format!("context {name}")
            }
            Scene::Click(names) => {
                for name in names {
                    click(&mut h, name);
                }
                format!("click {}", names.join(" then "))
            }
        };
        look(&name, &mut h);
    }
}

/// The controls of the page that open something, by name and place.
fn openers(h: &Stage) -> Vec<(String, Pos2)> {
    let page = page_rect(h);
    let mut found: Vec<(String, Pos2)> = Vec::new();
    for n in h.query_all(By::new()) {
        let node = n.accesskit_node();
        let opens = node.has_popup().is_some() || (node.role() == Role::Button && node.data().is_expanded() == Some(false));
        let role = node.role();
        if !opens || node.is_disabled() || !(node.data().supports_action(Action::Click) || role == Role::ComboBox || role == Role::EditableComboBox) {
            continue;
        }
        let at = n.rect();
        if !page.contains(at.center()) || found.iter().any(|(_, p)| (*p - at.center()).length() < 1.0) {
            continue;
        }
        let name = node.label().unwrap_or_else(|| format!("{:?}", node.role()));
        let same = found.iter().filter(|(f, _)| *f == name || f.starts_with(&format!("{name} #"))).count();
        found.push((if same == 0 { name } else { format!("{name} #{}", same + 1) }, at.center()));
    }
    found
}

/// Where the page is: between the list of pages and the events.
pub fn page_rect(h: &Stage) -> egui::Rect {
    let screen = h.ctx.content_rect();
    let nav = h.get_all_by_label(Page::Buttons.title()).next().expect("the list of pages").rect();
    let events = h.get_all_by_label("Events").next().expect("the events").rect();
    if nav.left() < events.left() {
        egui::Rect::from_min_max(egui::pos2(nav.right(), nav.top() - 4.0), egui::pos2(events.left(), screen.bottom()))
    } else {
        egui::Rect::from_min_max(egui::pos2(events.right(), nav.top() - 4.0), egui::pos2(nav.left(), screen.bottom()))
    }
}

fn focus(h: &mut Stage) {
    let page = page_rect(h);
    for _ in 0..14 {
        h.key_press(Key::Tab);
        h.run_steps(2);
        if h.query_all(By::new().predicate(|n| n.is_focused())).any(|n| page.contains(n.rect().center()) && n.rect().width() < page.width() * 0.9) {
            break;
        }
    }
    h.run_steps(10);
}

/// The middle of the control `name`.
fn place(h: &Stage, name: &str) -> Pos2 {
    let all: Vec<_> = h.query_all_by_label(name).collect();
    let can = all.iter().find(|n| n.accesskit_node().data().supports_action(Action::Click) || n.accesskit_node().is_text_input());
    can.or(all.first()).unwrap_or_else(|| panic!("no {name}")).rect().center()
}

fn click(h: &mut Stage, name: &str) {
    let at = place(h, name);
    press(h, at, PointerButton::Primary);
}

fn press(h: &mut Stage, at: Pos2, button: PointerButton) {
    h.event(Event::PointerMoved(at));
    h.run_steps(1);
    for pressed in [true, false] {
        h.event(Event::PointerButton { pos: at, button, pressed, modifiers: Modifiers::NONE });
        h.run_steps(1);
    }
    h.run_steps(16);
}
