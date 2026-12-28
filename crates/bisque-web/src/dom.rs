//! The half that needs a browser: `egui-web-accesskit`'s elements, finished, and their keys.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use egui::accesskit::NodeId;
use egui::{Context, Event, FullOutput, Key, Modifiers, Plugin, RawInput};
use egui_web_accesskit::WebAccessKitPlugin;
use wasm_bindgen::prelude::*;
use web_sys::{Document, DocumentFragment, Element, EventTarget, FocusEvent, FocusOptions, HtmlCanvasElement, HtmlElement, HtmlInputElement};
use web_sys::{KeyboardEvent, Node, ShadowRoot};

use crate::keys::{field_keeps, is_ours_alone, Field};
use crate::tab::Tab;
use crate::tree::{rewrite, Extra, Message, Rest, Value};
use crate::view::View;

/// Why [`install`] did nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The canvas isn't in the page. Its elements go beside it, so put it there first.
    CanvasNotInPage,
    /// This app has it already, or uses `egui-web-accesskit` itself.
    AlreadyInstalled,
    /// The browser didn't let the elements be made.
    NoElements,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::CanvasNotInPage => "bisque-web: the canvas isn't in the page yet. Add it to the document before `install`",
            Self::AlreadyInstalled => {
                "bisque-web: this app has it already, or adds egui-web-accesskit's plugin itself. Call `install` once, and leave the other out"
            }
            Self::NoElements => "bisque-web: the browser didn't let the elements for screen readers be made",
        })
    }
}

impl std::error::Error for Error {}

thread_local! {
    /// egui's plugins must be `Send`, and elements aren't. So the plugin has only the number of its app here.
    static APPS: RefCell<HashMap<u64, App>> = RefCell::default();
    static NEXT: Cell<u64> = const { Cell::new(0) };
}

/// The app is taken out while its elements change: focusing one calls listeners.
fn with_app<R>(id: u64, f: impl FnOnce(&mut App) -> R) -> Option<R> {
    let mut app = APPS.with_borrow_mut(|a| a.remove(&id))?;
    let result = f(&mut app);
    APPS.with_borrow_mut(|a| a.insert(id, app));
    Some(result)
}

/// Give screen readers this app. Call it once, in the function that makes the app, with the canvas it draws on.
///
/// # Errors
/// If the canvas isn't in the page, or the app has this already. The app works, without a screen reader.
pub fn install(ctx: &Context, canvas: HtmlCanvasElement) -> Result<(), Error> {
    if !canvas.is_connected() {
        return Err(Error::CanvasNotInPage);
    }
    let ours = ctx.plugin_opt::<Mirror>();
    if ours.as_ref().is_some_and(|m| m.lock().inner.is_some()) || ctx.plugin_opt::<WebAccessKitPlugin>().is_some() {
        return Err(Error::AlreadyInstalled);
    }
    let parent = canvas.parent_node().ok_or(Error::CanvasNotInPage)?;
    let mut app = App::new(&canvas);
    let last = parent.last_child();
    let mut inner = WebAccessKitPlugin::from_canvas(canvas);
    inner.setup(ctx);
    // It adds one element, at the end.
    let mirror = parent.last_child().filter(|new| Some(new) != last.as_ref()).and_then(|e| e.dyn_into::<Element>().ok()).ok_or(Error::NoElements)?;
    let id = NEXT.replace(NEXT.get() + 1);
    app.start(&parent, mirror, ctx, id).ok_or(Error::NoElements)?;
    APPS.with_borrow_mut(|a| a.insert(id, app));
    match ours {
        Some(m) => *m.lock() = Mirror { id, inner: Some(inner), view: View::default() },
        None => ctx.add_plugin(Mirror { id, inner: Some(inner), view: View::default() }),
    }
    ctx.request_repaint();
    Ok(())
}

/// Take the elements out of the page again. eframe's `WebRunner::destroy` does it too.
pub fn remove(ctx: &Context) {
    if let Some(m) = ctx.plugin_opt::<Mirror>() {
        m.lock().remove();
    }
}

/// Keep Tab in the app: from the last control it goes to the first again, as in a program of its own. For a page that is
/// nothing but the app, and only there: elsewhere a keyboard can't reach the rest of the page then.
pub fn keep_tab(ctx: &Context, keep: bool) {
    if let Some(m) = ctx.plugin_opt::<Mirror>() {
        let id = m.lock().id;
        with_app(id, |app| app.tab.keep = keep);
    }
}

struct Mirror {
    id: u64,
    /// Not added to egui by itself: so the order is ours, and what [`Plugin::on_exit`] does.
    inner: Option<WebAccessKitPlugin>,
    view: View,
}

impl Mirror {
    fn remove(&mut self) {
        // Dropping it removes its elements.
        self.inner = None;
        drop(APPS.with_borrow_mut(|a| a.remove(&self.id)));
    }
}

impl Plugin for Mirror {
    fn debug_name(&self) -> &'static str {
        "bisque_web"
    }

    fn on_exit(&mut self, _ctx: &Context) {
        // eframe also says so when the page is about to be left. The user may stay, or it was the link of a download.
        let event = web_sys::window().and_then(|w| w.event().dyn_into::<web_sys::Event>().ok());
        if event.is_none_or(|e| e.type_() != "beforeunload") {
            self.remove();
        }
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        let Some(inner) = &mut self.inner else { return };
        inner.input_hook(ctx, input);
        // After it: it has where the focus went, and the keys are for that.
        with_app(self.id, |app| input.events.append(&mut app.keys));
        self.view.before(ctx, &mut input.events);
    }

    fn output_hook(&mut self, ctx: &Context, output: &mut FullOutput) {
        let Some(inner) = &mut self.inner else { return };
        // A pass that is done again. The crate skips it too, and leaves the tree as it is.
        if output.platform_output.requested_discard() && output.platform_output.num_completed_passes < ctx.options(|o| o.max_passes.get()) {
            return;
        }
        let rest = output.platform_output.accesskit_update.as_mut().map(rewrite);
        inner.output_hook(ctx, output);
        with_app(self.id, |app| {
            app.finish(rest);
            app.tab.after(ctx);
        });
    }
}

/// A listener that goes with its app.
struct Listener {
    target: EventTarget,
    event: &'static str,
    call: Closure<dyn FnMut(web_sys::Event)>,
}

impl Listener {
    fn new(target: &EventTarget, event: &'static str, call: impl FnMut(web_sys::Event) + 'static) -> Option<Self> {
        let call = Closure::<dyn FnMut(web_sys::Event)>::new(call);
        // On the way down: before the crate's own.
        target.add_event_listener_with_callback_and_bool(event, call.as_ref().unchecked_ref(), true).ok()?;
        Some(Self { target: target.clone(), event, call })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(self.event, self.call.as_ref().unchecked_ref(), true);
    }
}

/// One app of the page.
struct App {
    canvas: HtmlCanvasElement,
    /// eframe's hidden text field beside the canvas.
    agent: Option<Element>,
    /// Attributes of these two that were changed, as they were.
    before: Vec<(Element, &'static str, Option<String>)>,
    /// The element the others are in.
    mirror: Option<Element>,
    /// What the ids of its elements start with.
    prefix: Option<String>,
    /// Polite and assertive, and what they say.
    regions: Vec<(Element, Message)>,
    /// Empty, before and after the others: from here the browser goes on when Tab leaves.
    ends: Vec<HtmlElement>,
    tab: Tab,
    listeners: Vec<Listener>,
    /// Keys for egui.
    keys: Vec<Event>,
    /// The keys that are down, by their place on the keyboard: with Shift their name may be another when they go up.
    down: Vec<(String, Key)>,
    /// As egui knows it.
    held: Modifiers,
    /// The attributes there are.
    extras: HashMap<(NodeId, &'static str), (Element, Value)>,
    warned: bool,
}

impl Drop for App {
    fn drop(&mut self) {
        for (region, _) in &self.regions {
            region.remove();
        }
        for end in &self.ends {
            end.remove();
        }
        for (e, name, value) in &self.before {
            let _ = match value {
                Some(value) => e.set_attribute(name, value),
                None => e.remove_attribute(name),
            };
        }
    }
}

/// `document`, or the shadow root the element is in.
fn by_id(root: &Node, id: &str) -> Option<Element> {
    match root.dyn_ref::<Document>() {
        Some(d) => d.get_element_by_id(id),
        None => root.dyn_ref::<DocumentFragment>()?.get_element_by_id(id),
    }
}

fn active(root: &Node) -> Option<Element> {
    match root.dyn_ref::<Document>() {
        Some(d) => d.active_element(),
        None => root.dyn_ref::<ShadowRoot>()?.active_element(),
    }
}

/// A phone or a tablet. Not a laptop whose screen can be touched too: egui would take its mouse for a finger.
fn finger_first() -> bool {
    web_sys::window().and_then(|w| w.match_media("(pointer: coarse)").ok().flatten()).is_some_and(|m| m.matches())
}

/// eframe hears of a finger twice: by `pointerdown`, for which it runs a frame at once that knows nothing of a finger and
/// takes the press for a mouse's, and by `touchstart`, with the finger and its press. The second is enough, where there is one.
fn fingers_are_told(window: &web_sys::Window) -> bool {
    web_sys::js_sys::Reflect::has(window, &"ontouchstart".into()).unwrap_or(false)
}

/// For the first frame. egui only lets a page be dragged by a finger once it has seen one, and that is too late for the
/// finger it sees: the first swipe after the start would do nothing. This one was never there.
fn there_is_a_touch_screen() -> Event {
    let phase = egui::TouchPhase::Cancel;
    Event::Touch { device_id: egui::TouchDeviceId(0), id: egui::TouchId(0), phase, pos: egui::Pos2::ZERO, force: None }
}

fn field(e: &Element) -> Field {
    if e.tag_name().eq_ignore_ascii_case("textarea") {
        Field::Lines
    } else if e.has_type::<HtmlInputElement>() && e.get_attribute("data-ak-kind").as_deref() == Some("text") {
        Field::Line { list: e.has_attribute("aria-autocomplete") }
    } else {
        Field::No
    }
}

impl App {
    fn new(canvas: &HtmlCanvasElement) -> Self {
        // Not next to it any more once an app has added more there.
        let agent = canvas.next_element_sibling().filter(|e| e.has_type::<HtmlInputElement>());
        let mut app = Self {
            canvas: canvas.clone(),
            agent,
            before: Vec::new(),
            mirror: None,
            prefix: None,
            regions: Vec::new(),
            ends: Vec::new(),
            tab: Tab::default(),
            listeners: Vec::new(),
            keys: Vec::from_iter(finger_first().then(there_is_a_touch_screen)),
            down: Vec::new(),
            held: Modifiers::NONE,
            extras: HashMap::new(),
            warned: false,
        };
        // eframe focuses one of these when it starts, so they need a name: the app's, or the page's. The crate reads it for
        // the element around its others.
        let title = web_sys::window().and_then(|w| w.document()).map(|d| d.title()).unwrap_or_default();
        let name = canvas.get_attribute("aria-label").filter(|n| !n.is_empty()).unwrap_or(title);
        for e in [Some(Element::from(canvas.clone())), app.agent.clone()].into_iter().flatten() {
            app.set(&e, "aria-label", &name);
            // Not a stop for Tab: the elements are.
            app.set(&e, "tabindex", "-1");
        }
        // A browser shows it all the same while it has the focus, and then it has the name.
        if let Some(agent) = app.agent.clone() {
            app.set(&agent, "aria-hidden", "true");
        }
        app
    }

    fn set(&mut self, e: &Element, name: &'static str, value: &str) {
        self.before.push((e.clone(), name, e.get_attribute(name)));
        let _ = e.set_attribute(name, value);
    }

    fn start(&mut self, parent: &Node, mirror: Element, ctx: &Context, id: u64) -> Option<()> {
        let window = web_sys::window()?;
        // Beside the mirror: a modal dialog makes the rest of that inert, and its messages would be silent. They are there
        // before the first message, as screen readers want it.
        for live in ["polite", "assertive"] {
            let e = window.document()?.create_element("div").ok()?;
            e.set_attribute("aria-live", live).ok()?;
            e.set_attribute("aria-atomic", "true").ok()?;
            e.set_attribute("style", "position:fixed;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);pointer-events:none").ok()?;
            parent.append_child(&e).ok()?;
            self.regions.push((e, Message::default()));
        }
        for before in [Some(&mirror), None] {
            let end = window.document()?.create_element("span").ok()?.dyn_into::<HtmlElement>().ok()?;
            end.set_attribute("style", "position:fixed;outline:none;pointer-events:none").ok()?;
            parent.insert_before(&end, before.map(AsRef::as_ref)).ok()?;
            // Only while it is needed: a screen reader would find something without a name.
            let gone = end.clone();
            self.listeners.push(Listener::new(&end, "blur", move |_| drop(gone.remove_attribute("tabindex")))?);
            self.ends.push(end);
        }
        let repaint = ctx.clone();
        self.listeners.push(Listener::new(&mirror, "keydown", move |e| {
            if with_app(id, |app| app.on_down(&repaint, &e)) == Some(true) {
                repaint.request_repaint();
            }
        })?);
        // Anywhere: the element that had the focus may be gone when the key goes up.
        let repaint = ctx.clone();
        self.listeners.push(Listener::new(&window, "keyup", move |e| {
            if with_app(id, |app| app.on_up(&e)) == Some(true) {
                repaint.request_repaint();
            }
        })?);
        let repaint = ctx.clone();
        self.listeners.push(Listener::new(&window, "blur", move |e| {
            // Another window has the keys now, and the crate keeps this from egui.
            if e.target().is_some_and(|t| t.has_type::<web_sys::Window>()) && with_app(id, App::on_blur) == Some(true) {
                repaint.request_repaint();
            }
        })?);
        if fingers_are_told(&window) {
            self.listeners.push(Listener::new(&self.canvas, "pointerdown", |e| {
                if e.dyn_ref::<web_sys::PointerEvent>().is_some_and(|p| p.pointer_type() == "touch") {
                    e.stop_immediate_propagation();
                }
            })?);
        }
        self.mirror = Some(mirror.clone());
        let inside = mirror.clone();
        self.listeners.push(Listener::new(&mirror, "focusout", move |e| {
            let to = e.dyn_ref::<FocusEvent>().and_then(FocusEvent::related_target).and_then(|t| t.dyn_into::<Node>().ok());
            if !inside.contains(to.as_ref()) {
                with_app(id, |app| app.hold(Modifiers::NONE));
            }
        })?);
        Some(())
    }

    /// Did it change?
    fn hold(&mut self, modifiers: Modifiers) -> bool {
        let new = self.held != modifiers;
        if new {
            self.held = modifiers;
            self.keys.push(Event::ModifiersChanged(modifiers));
        }
        new
    }

    fn on_blur(&mut self) -> bool {
        let held = self.hold(Modifiers::NONE);
        let any = !self.down.is_empty();
        self.down.clear();
        if any {
            // Not that they were let go, which would press a button.
            self.keys.push(Event::WindowFocused(false));
        }
        any || held
    }

    /// Does egui get something?
    fn on_down(&mut self, ctx: &Context, e: &web_sys::Event) -> bool {
        let Some(e) = e.dyn_ref::<KeyboardEvent>() else { return false };
        let Some(target) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return false };
        let name = e.key();
        let key = Key::from_name(if name == " " { "Space" } else { &name });
        // As eframe has them.
        let command = e.ctrl_key() || e.meta_key();
        let modifiers = Modifiers { alt: e.alt_key(), ctrl: e.ctrl_key(), shift: e.shift_key(), mac_cmd: e.meta_key(), command };
        let held = self.hold(modifiers);
        if e.is_composing() || field_keeps(field(&target), key, modifiers) {
            return held;
        }
        if key == Some(Key::Tab) && (modifiers.is_none() || modifiers.shift_only()) && self.leave(ctx, &target, modifiers.shift) {
            // The browser moves the focus on. Shift goes up in the page.
            e.stop_propagation();
            self.hold(Modifiers::NONE);
            return true;
        }
        if let Some(key) = key {
            self.keys.push(Event::Key { key, physical_key: None, pressed: true, repeat: e.repeat(), modifiers });
            let code = e.code();
            if !self.down.iter().any(|d| d.0 == code) {
                self.down.push((code, key));
            }
        }
        // Typing to find an option.
        let text = name.chars().count() == 1 && !modifiers.command && !modifiers.alt;
        if text {
            self.keys.push(Event::Text(name));
        }
        if key.is_none() && !text {
            return held;
        }
        if is_ours_alone(key, modifiers) {
            e.prevent_default();
        }
        e.stop_propagation();
        true
    }

    /// Tab was pressed on `from`. If it leaves the app, the browser's focus is at that end of it afterwards.
    fn leave(&mut self, ctx: &Context, from: &Element, back: bool) -> bool {
        // egui hasn't moved the focus yet.
        if self.keys.iter().any(|e| matches!(e, Event::Key { pressed: true, .. })) {
            return false;
        }
        let focus = ctx.memory(|m| m.focused()).and_then(|id| self.dom_id(id.accesskit_id()));
        if focus.is_none_or(|id| id != from.id()) || !self.tab.leaves(ctx, back, field(from) == Field::Lines) {
            return false;
        }
        let Some(end) = self.ends.get(usize::from(!back)) else { return false };
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        end.set_attribute("tabindex", "-1").is_ok() && end.focus_with_options(&options).is_ok()
    }

    fn on_up(&mut self, e: &web_sys::Event) -> bool {
        let Some(e) = e.dyn_ref::<KeyboardEvent>() else { return false };
        let command = e.ctrl_key() || e.meta_key();
        let modifiers = Modifiers { alt: e.alt_key(), ctrl: e.ctrl_key(), shift: e.shift_key(), mac_cmd: e.meta_key(), command };
        // Also when Shift goes up somewhere else.
        let held = self.held != Modifiers::NONE && self.hold(modifiers);
        let code = e.code();
        let Some(at) = self.down.iter().position(|d| d.0 == code) else { return held };
        let (_, key) = self.down.remove(at);
        self.keys.push(Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers });
        e.stop_propagation();
        true
    }

    /// The crate has made its elements: add what it left out.
    fn finish(&mut self, rest: Option<Rest>) {
        let Some(rest) = rest else {
            if !self.warned {
                self.warned = true;
                let why = "bisque-web: egui gave no AccessKit tree, so screen readers get nothing of this app. \
                           Something called `Context::disable_accesskit`, or a plugin took the tree.";
                web_sys::console::error_1(&why.into());
            }
            return;
        };
        let root = self.canvas.get_root_node();
        self.attributes(&root, rest.extras);
        for ((region, said), say) in self.regions.iter_mut().zip(rest.say) {
            if *said == say {
                continue;
            }
            if !say.language.is_empty() && said.language != say.language {
                let _ = region.set_attribute("lang", &say.language);
            }
            let _ = region.set_attribute("dir", if say.rtl { "rtl" } else { "ltr" });
            if said.text != say.text {
                region.set_text_content(Some(&say.text));
            }
            *said = say;
        }
        self.focus(&root, rest.focus);
    }

    fn element(&mut self, root: &Node, node: NodeId) -> Option<Element> {
        by_id(root, &self.dom_id(node)?)
    }

    fn dom_id(&mut self, node: NodeId) -> Option<String> {
        if self.prefix.is_none() {
            // `egui-ak-<number of the mirror>-<node>`. Another app has another number.
            let first = self.mirror.as_ref()?.query_selector("[data-accesskit-id]").ok()??.id();
            self.prefix = first.rfind('-').map(|end| first[..=end].to_owned());
        }
        Some(format!("{}{}", self.prefix.as_ref()?, node.0))
    }

    fn attributes(&mut self, root: &Node, extras: Vec<Extra>) {
        let mut old = std::mem::take(&mut self.extras);
        for Extra { node, name, value } in extras {
            // An element that was made anew has lost it.
            if let Some(same) = old.remove(&(node, name)).filter(|(e, v)| *v == value && e.is_connected()) {
                self.extras.insert((node, name), same);
                continue;
            }
            let Some(e) = self.element(root, node) else { continue };
            let text = match &value {
                Value::Text(t) => t.clone(),
                Value::Nodes(to) => to.iter().filter_map(|n| self.dom_id(*n)).collect::<Vec<_>>().join(" "),
            };
            if e.set_attribute(name, &text).is_ok() {
                self.extras.insert((node, name), (e, value));
            }
        }
        for ((_, name), (e, _)) in old {
            let _ = e.remove_attribute(name);
        }
    }

    /// The canvas has the browser's focus, or eframe's text field: neither says anything. So it goes to the element.
    fn focus(&mut self, root: &Node, focus: Option<NodeId>) -> Option<()> {
        let active = active(root)?;
        if active != *AsRef::<Element>::as_ref(&self.canvas) && self.agent.as_ref() != Some(&active) {
            return None;
        }
        let e = self.element(root, focus?)?.dyn_into::<HtmlElement>().ok()?;
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        e.focus_with_options(&options).ok()
    }
}
