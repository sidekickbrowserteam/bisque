//! `egui-web-accesskit`, and around it what Bisque's tree says that it doesn't pass on (0.38.1, read and tried):
//!
//! | Bisque writes | The crate alone | Here |
//! |---|---|---|
//! | the text of a button as its child | takes it out of the `<button>`, which then says "expanded" | leaves out such children |
//! | `selected` | reads only `toggled` | `toggled` as well, on options, tabs, rows, cells |
//! | the size of a set on the container | writes `aria-setsize` there, where it means nothing | on the items |
//! | `active_descendant` | moves the DOM focus to the option, out of the text field | the attribute, the focus stays |
//! | `has_popup`, `controls`, `multiselectable`, `busy`, `hidden`, language, direction | nothing | the attributes |
//! | a live region's text as its name | `aria-label`, which isn't text, and `inert` under a dialog | a text outside of the mirror |
//! | keys of a list, menu, tab list | the DOM keeps them | go to egui, Tab too |
//! | the scale, on the root | leaves elements where they were when it changes | in the bounds |
//! | the focus while the canvas has the DOM's | nothing | moves the DOM focus to the mirrored element |
//!
//! Two plugins: egui calls plugins in the order they were added, so [`Before`] changes the tree the crate gets, and
//! [`After`] finishes the DOM it made.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use egui::accesskit::{HasPopup, Live, Node, NodeId, Role, TextDirection, Toggled, TreeUpdate};
use egui::{Context, Event, FullOutput, Key, Modifiers, Plugin, RawInput};
use egui_web_accesskit::WebAccessKitPlugin;
use wasm_bindgen::prelude::*;
use web_sys::{Element, FocusOptions, HtmlCanvasElement, HtmlElement, KeyboardEvent};

#[derive(Default)]
struct State {
    /// Off: only measures.
    fix: bool,
    canvas: Option<HtmlCanvasElement>,
    /// Keys pressed on the mirror, for egui.
    keys: Vec<Event>,
    /// The attributes to add in this update, and those there are.
    add: Vec<(NodeId, &'static str, String)>,
    there: HashSet<(NodeId, &'static str)>,
    /// egui's focus, if a widget has it.
    focus: Option<NodeId>,
    /// What the live regions say: polite, assertive.
    say: [String; 2],
    regions: Option<[Element; 2]>,
    /// When the tree was ready.
    began: f64,
    costs: [f64; 4],
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

/// The last update: milliseconds for both plugins and the mirror, for the mirror alone, the number of nodes. And the
/// milliseconds of the longest so far, which is the first with all elements to make.
pub fn costs() -> [f64; 4] {
    STATE.with_borrow(|s| s.costs)
}

fn now() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.now())
}

pub fn install(ctx: &Context, canvas: HtmlCanvasElement, fix: bool) {
    STATE.with_borrow_mut(|s| {
        s.fix = fix;
        s.canvas = Some(canvas.clone());
    });
    ctx.add_plugin(Before);
    ctx.add_plugin(WebAccessKitPlugin::from_canvas(canvas));
    ctx.add_plugin(After);
    if fix {
        let _ = (listen(ctx.clone()), regions());
    }
}

/// The element the mirror is in.
fn mirror() -> Option<Element> {
    web_sys::window()?.document()?.query_selector("[data-egui-accesskit]").ok()?
}

/// Two live regions beside the mirror, so that a modal dialog, which makes the rest of the mirror inert, doesn't
/// silence them. They are there before the first message.
fn regions() -> Option<()> {
    let document = web_sys::window()?.document()?;
    let make = |live: &str| {
        let e = document.create_element("div").ok()?;
        e.set_attribute("aria-live", live).ok()?;
        e.set_attribute("aria-atomic", "true").ok()?;
        e.set_attribute("style", "position:fixed;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)").ok()?;
        document.body()?.append_child(&e).ok()?;
        Some(e)
    };
    let both = [make("polite")?, make("assertive")?];
    STATE.with_borrow_mut(|s| s.regions = Some(both));
    Some(())
}

/// The keys the text field keeps: egui gets the text it makes of them.
fn is_the_fields(target: &Element, key: Option<Key>) -> bool {
    let text = target.tag_name().eq_ignore_ascii_case("textarea")
        || (target.tag_name().eq_ignore_ascii_case("input") && target.get_attribute("data-ak-kind").as_deref() == Some("text"));
    if !text {
        return false;
    }
    let of_a_list = target.has_attribute("aria-autocomplete");
    match key {
        Some(Key::Tab | Key::Escape) => false,
        Some(Key::Enter) => target.tag_name().eq_ignore_ascii_case("textarea"),
        Some(Key::ArrowUp | Key::ArrowDown | Key::PageUp | Key::PageDown) => !of_a_list,
        _ => true,
    }
}

/// The mirror's keys go to egui, before the crate sees them.
fn listen(ctx: Context) -> Option<()> {
    let mirror = mirror()?;
    let on_key = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
        let Some(target) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        let name = e.key();
        let key = Key::from_name(if name == " " { "Space" } else { &name });
        if e.is_composing() || is_the_fields(&target, key) {
            return;
        }
        let modifiers = Modifiers { alt: e.alt_key(), ctrl: e.ctrl_key(), shift: e.shift_key(), mac_cmd: false, command: e.ctrl_key() || e.meta_key() };
        let pressed = e.type_() == "keydown";
        STATE.with_borrow_mut(|s| {
            if let Some(key) = key {
                s.keys.push(Event::Key { key, physical_key: None, pressed, repeat: e.repeat(), modifiers });
            }
            // Typing to find an option.
            if pressed && name.chars().count() == 1 && !modifiers.command && !modifiers.alt {
                s.keys.push(Event::Text(name.clone()));
            }
        });
        // The browser would also click the button, or move the focus itself. Its own shortcuts stay.
        if !modifiers.command && !modifiers.alt {
            e.prevent_default();
        }
        e.stop_propagation();
        ctx.request_repaint();
    });
    for event in ["keydown", "keyup"] {
        mirror.add_event_listener_with_callback_and_bool(event, on_key.as_ref().unchecked_ref(), true).ok()?;
    }
    on_key.forget();
    Some(())
}

/// ARIA: what is in these is their name, not elements of their own. (A text field's children are the lines egui reads
/// the selection from, which the crate needs.)
fn is_leaf(role: Role) -> bool {
    use Role::*;
    matches!(
        role,
        Button | DefaultButton | CheckBox | Switch | RadioButton | Link | ComboBox | Tab | MenuItem | MenuItemCheckBox | MenuItemRadio | DisclosureTriangle
    )
}

fn popup(p: HasPopup) -> &'static str {
    match p {
        HasPopup::Menu => "menu",
        HasPopup::Listbox => "listbox",
        HasPopup::Tree => "tree",
        HasPopup::Grid => "grid",
        HasPopup::Dialog => "dialog",
    }
}

impl State {
    /// Change the tree to what the crate understands, and note the rest.
    fn before(&mut self, update: &mut TreeUpdate) {
        let root = update.tree.as_ref().map(|t| t.root);
        self.focus = Some(update.focus).filter(|f| Some(*f) != root);
        self.add.clear();
        let nodes = &mut update.nodes;
        let at: HashMap<NodeId, usize> = nodes.iter().enumerate().map(|(i, n)| (n.0, i)).collect();
        // Nothing may point at a node that isn't there.
        let named: HashSet<NodeId> =
            nodes.iter().flat_map(|(_, n)| n.labelled_by().iter().chain(n.described_by()).chain(n.controls()).copied()).chain(self.focus).collect();
        let mut gone: HashSet<NodeId> = HashSet::new();
        let mut sizes: Vec<(usize, usize)> = Vec::new();
        for (_, n) in nodes.iter() {
            if is_leaf(n.role()) {
                let mut inside: Vec<NodeId> = n.children().to_vec();
                let mut i = 0;
                while let Some(id) = inside.get(i).copied() {
                    i += 1;
                    inside.extend(at.get(&id).into_iter().flat_map(|c| nodes[*c].1.children()));
                }
                let plain = |id: &NodeId| {
                    !named.contains(id)
                        && at.get(id).is_some_and(|c| matches!(nodes[*c].1.role(), Role::Label | Role::Image | Role::TextRun | Role::GenericContainer))
                };
                if inside.iter().all(plain) {
                    gone.extend(inside);
                }
            }
            if let Some(size) = n.size_of_set() {
                let mut inside: Vec<NodeId> = n.children().to_vec();
                while let Some(c) = inside.pop().and_then(|id| at.get(&id).copied()) {
                    if nodes[c].1.position_in_set().is_some() {
                        sizes.push((c, size));
                    } else if nodes[c].1.size_of_set().is_none() {
                        inside.extend(nodes[c].1.children());
                    }
                }
            }
        }
        for (_, n) in nodes.iter_mut() {
            if n.position_in_set().is_none() {
                n.clear_size_of_set();
            }
            if is_leaf(n.role()) && n.children().iter().any(|c| gone.contains(c)) {
                n.clear_children();
            }
        }
        for (i, size) in sizes {
            nodes[i].1.set_size_of_set(size);
        }
        nodes.retain(|(id, _)| !gone.contains(id));
        // The scale is on the root alone. When only that changes (the browser's zoom, another screen), the crate
        // leaves the others where they were, so it goes into their bounds.
        let scale = nodes.iter_mut().find(|n| Some(n.0) == root).and_then(|(_, n)| {
            let t = n.transform().copied();
            n.clear_transform();
            t
        });
        self.say = Default::default();
        for (id, n) in nodes {
            if let (Some(scale), Some(bounds)) = (scale, n.bounds()) {
                n.set_bounds(scale.transform_rect_bbox(bounds));
            }
            self.node(*id, n);
        }
    }

    fn node(&mut self, id: NodeId, n: &mut Node) {
        let mut add = |name, value: String| self.add.push((id, name, value));
        if let (Some(selected), Role::ListBoxOption | Role::Tab | Role::TreeItem | Role::GridCell | Role::Row) = (n.is_selected(), n.role()) {
            n.set_toggled(if selected { Toggled::True } else { Toggled::False });
        }
        if let Some(to) = n.active_descendant() {
            add("aria-activedescendant", to.0.to_string());
            n.clear_active_descendant();
        }
        if let [first, ..] = n.controls() {
            add("aria-controls", first.0.to_string());
        }
        if let Some(p) = n.has_popup() {
            add("aria-haspopup", popup(p).to_owned());
        }
        if n.is_multiselectable() {
            add("aria-multiselectable", "true".to_owned());
        }
        if n.is_busy() {
            add("aria-busy", "true".to_owned());
        }
        if n.is_hidden() {
            add("aria-hidden", "true".to_owned());
        }
        if let Some(lang) = n.language() {
            add("lang", lang.to_owned());
        }
        if let Some(dir) = n.text_direction() {
            add("dir", if dir == TextDirection::RightToLeft { "rtl" } else { "ltr" }.to_owned());
        }
        if let (Some(live @ (Live::Polite | Live::Assertive)), Role::Status | Role::Alert) = (n.live(), n.role()) {
            // Said by the regions outside of the mirror.
            add("aria-hidden", "true".to_owned());
            self.say[usize::from(live == Live::Assertive)] = n.label().unwrap_or_default().to_owned();
            n.clear_live();
            n.set_role(Role::GenericContainer);
            n.clear_label();
        }
    }

    /// Write what was noted on the elements there are now.
    fn after(&mut self) -> Option<()> {
        let document = web_sys::window()?.document()?;
        let mirror = mirror()?;
        // `egui-ak-<number of the mirror>-<node>`
        let first = mirror.query_selector("[data-accesskit-id]").ok()??.id();
        let prefix = &first[..=first.rfind('-')?];
        let element = |id: NodeId| document.get_element_by_id(&format!("{prefix}{}", id.0));
        let mut now = HashSet::new();
        for (id, name, value) in std::mem::take(&mut self.add) {
            let Some(e) = element(id) else { continue };
            let value = if matches!(name, "aria-activedescendant" | "aria-controls") { format!("{prefix}{value}") } else { value };
            if e.get_attribute(name).as_deref() != Some(value.as_str()) {
                e.set_attribute(name, &value).ok()?;
            }
            now.insert((id, name));
        }
        for (id, name) in self.there.difference(&now) {
            if let Some(e) = element(*id) {
                e.remove_attribute(name).ok()?;
            }
        }
        self.there = now;
        for (region, text) in self.regions.iter().flatten().zip(&self.say) {
            if region.text_content().as_deref() != Some(text.as_str()) {
                region.set_text_content(Some(text));
            }
        }
        // The app has the DOM's focus on its canvas, or on eframe's hidden text field beside it: neither says anything.
        let canvas = self.canvas.as_ref()?;
        let active = document.active_element()?;
        let agent = canvas.next_element_sibling().filter(|e| e.tag_name().eq_ignore_ascii_case("input"));
        let silent: Vec<Element> = [Some(Element::from(canvas.clone())), agent].into_iter().flatten().collect();
        for silent in &silent {
            if silent.get_attribute("tabindex").as_deref() != Some("-1") {
                silent.set_attribute("tabindex", "-1").ok()?;
                // eframe focuses the canvas when it starts, so it needs a name: the page's.
                let (name, value) = if silent.has_type::<HtmlCanvasElement>() { ("aria-label", document.title()) } else { ("aria-hidden", "true".to_owned()) };
                silent.set_attribute(name, &value).ok()?;
            }
        }
        if silent.contains(&active) {
            let e = element(self.focus?)?.dyn_into::<HtmlElement>().ok()?;
            let options = FocusOptions::new();
            options.set_prevent_scroll(true);
            e.focus_with_options(&options).ok()?;
        }
        Some(())
    }
}

struct Before;
struct After;

impl Plugin for Before {
    fn debug_name(&self) -> &'static str {
        "bisque_web_before"
    }

    fn output_hook(&mut self, _ctx: &Context, output: &mut FullOutput) {
        let Some(update) = &mut output.platform_output.accesskit_update else { return };
        STATE.with_borrow_mut(|s| {
            let began = now();
            s.costs[2] = update.nodes.len() as f64;
            if s.fix {
                s.before(update);
            }
            s.began = now();
            s.costs[0] = s.began - began;
        });
    }
}

impl Plugin for After {
    fn debug_name(&self) -> &'static str {
        "bisque_web_after"
    }

    fn input_hook(&mut self, _ctx: &Context, input: &mut RawInput) {
        input.events.append(&mut STATE.with_borrow_mut(|s| std::mem::take(&mut s.keys)));
    }

    fn output_hook(&mut self, _ctx: &Context, _output: &mut FullOutput) {
        let done = now();
        // Not while it is borrowed: focusing calls the crate's listeners, and may call ours.
        let mut s = STATE.take();
        if s.fix {
            s.after();
        }
        s.costs[1] = done - s.began;
        s.costs[0] += now() - s.began;
        s.costs[3] = s.costs[3].max(s.costs[0]);
        s.keys.append(&mut STATE.with_borrow_mut(|new| std::mem::take(&mut new.keys)));
        STATE.set(s);
    }
}
