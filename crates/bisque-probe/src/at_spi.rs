//! The AT-SPI client: finds the fixture window on the accessibility bus and checks it the way a screen reader for Linux
//! reads it. The checks are those of `uia.rs`, one by one.
//!
//! - AccessKit's adapter waits for `org.a11y.Status.IsEnabled` on the session bus. A screen reader sets `ScreenReaderEnabled`
//!   there, and the bus launcher (at-spi2-core) then sets the other one: so does this.
//! - The tree is read as libatspi does, with one call to the app's cache. Everything else is asked of the element itself.
//! - An element has the focus if its state says so and the app has told the bus, because a screen reader hears only the event.
//! - AccessKit offers one action, "click". What only Expand and Collapse do on Windows needs the keys here.

use std::cell::Cell;
use std::collections::HashMap;
use std::ops::Deref;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use atspi::{CacheItem, Interface, InterfaceSet, ObjectRefOwned, Politeness, RelationType, Role, ScrollType, State, StateSet};
use bisque_ui::core::SelectionConfig;
use bisque_ui::{Collection, Item};
use egui::{Key, Modifiers};
use zbus::blocking::{connection::Builder, Connection, MessageIterator};
use zbus::export::serde::Serialize;
use zbus::zvariant::{DynamicDeserialize, DynamicType, OwnedValue, Value};

use crate::run::{poll, poll_while, wide, Page, R};
use crate::{Log, Shared, SAID, WIDE};

pub const API: &str = "AT-SPI";

const ACCESSIBLE: &str = "org.a11y.atspi.Accessible";
const ROOT: &str = "/org/a11y/atspi/accessible/root";

/// Coordinates relative to the window.
const IN_WINDOW: u32 = 1;

fn e(err: impl std::fmt::Display) -> String {
    err.to_string()
}

/// One element, as the app's cache lists it.
#[derive(Clone, Debug)]
struct Node {
    path: String,
    parent: String,
    role: Role,
    name: String,
    description: String,
    states: StateSet,
    interfaces: InterfaceSet,
    index: i32,
}

impl From<CacheItem> for Node {
    fn from(i: CacheItem) -> Self {
        Self {
            path: i.object.path_as_str().into(),
            parent: i.parent.path_as_str().into(),
            role: i.role,
            // The cache's "short name" is the name, and its "name" the description.
            name: i.short_name,
            description: i.name,
            states: i.states,
            interfaces: i.ifaces,
            index: i.index,
        }
    }
}

impl Node {
    fn has(&self, state: State) -> bool {
        self.states.contains(state)
    }

    fn offers(&self, interface: Interface) -> bool {
        self.interfaces.contains(interface)
    }
}

/// All elements, each before its children.
struct Tree(Vec<Node>);

impl Tree {
    fn is(n: &Node, role: Role, name: &str) -> bool {
        n.role == role && n.name == name
    }

    /// Is `n` somewhere inside of `path`?
    fn inside(&self, n: &Node, path: &str) -> bool {
        let up = |n: &Node| self.0.iter().find(|p| p.path == n.parent);
        // As many steps as there are elements: an app could send a circle.
        std::iter::successors(up(n), |n| up(n)).take(self.0.len()).any(|p| p.path == path)
    }

    fn find(&self, within: Option<&Node>, role: Role, name: &str) -> Option<&Node> {
        self.0.iter().find(|n| Self::is(n, role, name) && within.is_none_or(|w| self.inside(n, &w.path)))
    }

    /// The next one after `from`, as someone reading along would find it.
    fn after(&self, from: &Node, role: Role, name: &str) -> Option<&Node> {
        self.0.iter().skip_while(|n| n.path != from.path).skip(1).find(|n| Self::is(n, role, name))
    }
}

/// What the app told the bus.
#[derive(Default)]
struct Heard {
    /// The path of what got the focus last.
    focus: String,
    announced: Vec<(String, i32)>,
}

struct Client {
    /// The accessibility bus, and the app's name on it.
    bus: Connection,
    app: String,
    heard: Arc<Mutex<Heard>>,
    /// How often the probe may still bring its window to the front.
    raises: Cell<u8>,
    page: Page,
}

impl Deref for Client {
    type Target = Page;

    fn deref(&self) -> &Page {
        &self.page
    }
}

/// Call a method and read its answer.
fn call<B, T>(bus: &Connection, to: &str, path: &str, interface: &str, method: &str, body: &B) -> R<T>
where
    B: Serialize + DynamicType,
    T: for<'d> DynamicDeserialize<'d>,
{
    let answer = bus.call_method(Some(to), path, Some(interface), method, body).map_err(|err| format!("{method}: {err}"))?;
    let body = answer.body();
    body.deserialize().map_err(|err| format!("the answer of {method}: {err}"))
}

fn get<T: TryFrom<OwnedValue>>(bus: &Connection, to: &str, path: &str, interface: &str, property: &str) -> R<T> {
    let value: OwnedValue = call(bus, to, path, "org.freedesktop.DBus.Properties", "Get", &(interface, property))?;
    T::try_from(value).map_err(|_| format!("{property} has another type"))
}

impl Client {
    fn call<B, T>(&self, n: &Node, interface: &str, method: &str, body: &B) -> R<T>
    where
        B: Serialize + DynamicType,
        T: for<'d> DynamicDeserialize<'d>,
    {
        call(&self.bus, &self.app, &n.path, &format!("org.a11y.atspi.{interface}"), method, body).map_err(|err| format!("{:?} {:?}: {err}", n.role, n.name))
    }

    /// Call something that answers whether it was done.
    fn done<B: Serialize + DynamicType>(&self, n: &Node, interface: &str, method: &str, body: &B) -> R<()> {
        let done: bool = self.call(n, interface, method, body)?;
        if done {
            Ok(())
        } else {
            Err(format!("{method} on {:?} {:?}: refused", n.role, n.name))
        }
    }

    fn tree(&self) -> R<Tree> {
        let all: Vec<CacheItem> = call(&self.bus, &self.app, "/org/a11y/atspi/cache", "org.a11y.atspi.Cache", "GetItems", &())?;
        Ok(Tree(all.into_iter().map(Node::from).collect()))
    }

    /// The first element with this role and name, waiting for it to appear.
    fn find(&self, role: Role, name: &str) -> R<Node> {
        self.find_in(None, role, name)
    }

    fn find_in(&self, within: Option<&Node>, role: Role, name: &str) -> R<Node> {
        poll(&self.ctx, || {
            let tree = self.tree()?;
            tree.find(within, role, name).cloned().ok_or_else(|| {
                let others: Vec<_> = tree.0.iter().filter(|n| n.role == role).map(|n| n.name.as_str()).collect();
                let focus = tree.0.iter().find(|n| n.has(State::Focused)).map(|n| (n.role, n.name.as_str()));
                format!("no {role:?} named {name:?}, only {others:?}; the focus is on {focus:?}")
            })
        })
    }

    fn gone(&self, role: Role, name: &str) -> R<()> {
        poll(&self.ctx, || match self.tree()?.find(None, role, name) {
            Some(_) => Err(format!("{role:?} {name:?} is still there")),
            None => Ok(()),
        })
    }

    /// `n` as it is now.
    fn now(&self, n: &Node) -> R<Node> {
        self.tree()?.0.into_iter().find(|m| m.path == n.path).ok_or_else(|| format!("{:?} {:?} is gone", n.role, n.name))
    }

    /// Wait until `n` has this state, or no longer has it.
    fn wait_for(&self, n: &Node, state: State, on: bool) -> R<()> {
        poll(&self.ctx, || {
            let now = self.now(n)?;
            if now.has(state) == on {
                Ok(())
            } else {
                Err(format!("{:?} {:?}: {state:?} isn't {on}, its states are {:?}", n.role, n.name, now.states))
            }
        })
    }

    fn focus(&self, n: &Node) -> R<()> {
        self.done(n, "Component", "GrabFocus", &())
    }

    fn click(&self, n: &Node) -> R<()> {
        let name: String = self.call(n, "Action", "GetName", &(0_i32,))?;
        if name != "click" {
            return Err(format!("{:?} {:?}: its action is {name:?}", n.role, n.name));
        }
        self.done(n, "Action", "DoAction", &(0_i32,))
    }

    /// Focus it if it can be, then its action. UI Automation does the first by itself; without it a popup gives the focus back to
    /// what had it before, not to its trigger.
    fn activate(&self, n: &Node) -> R<()> {
        if n.has(State::Focusable) {
            self.focus(n)?;
        }
        self.click(n)
    }

    fn press_button(&self, name: &str) -> R<()> {
        self.activate(&self.find(Role::Button, name)?)
    }

    fn key(&self, key: Key) -> R<()> {
        self.press(Modifiers::NONE, key)
    }

    /// "2 of 3".
    fn place(&self, n: &Node) -> R<String> {
        let all: HashMap<String, String> = self.call(n, "Accessible", "GetAttributes", &())?;
        let of = |key: &str| all.get(key).map_or("?", String::as_str);
        Ok(format!("{} of {}", of("posinset"), of("setsize")))
    }

    fn controls(&self, n: &Node, other: &Node) -> R<bool> {
        let all: Vec<(RelationType, Vec<ObjectRefOwned>)> = self.call(n, "Accessible", "GetRelationSet", &())?;
        Ok(all.iter().any(|(kind, to)| *kind == RelationType::ControllerFor && to.iter().any(|to| to.path_as_str() == other.path)))
    }

    fn value(&self, n: &Node, property: &str) -> R<f64> {
        get(&self.bus, &self.app, &n.path, "org.a11y.atspi.Value", property)
    }

    fn set_value(&self, n: &Node, value: f64) -> R<()> {
        let body = ("org.a11y.atspi.Value", "CurrentValue", Value::from(value));
        call(&self.bus, &self.app, &n.path, "org.freedesktop.DBus.Properties", "Set", &body)
    }

    /// Left, top, right, bottom.
    fn bounds(&self, n: &Node) -> R<[i32; 4]> {
        let (x, y, width, height): (i32, i32, i32, i32) = self.call(n, "Component", "GetExtents", &(IN_WINDOW,))?;
        Ok([x, y, x + width, y + height])
    }

    /// Open or close a combobox's list with the button beside its field, the only way without the keyboard.
    fn toggle_list(&self, field: &Node) -> R<()> {
        let tree = self.tree()?;
        let button = tree.after(field, Role::Button, "Show suggestions").ok_or("no button for the list")?;
        self.activate(button)
    }

    /// The API doesn't show `what`, unless `shown`: then a check can be added here.
    fn not_shown(&self, id: &'static str, what: &'static str, shown: bool) {
        if shown {
            self.log.about(format!("NEW: {id} can now check {what}"));
        } else {
            self.log.change(|r| r.gap(id, what));
        }
    }

    fn open_is_not_shown(&self, id: &'static str, open: &Node) -> R<()> {
        self.not_shown(id, OPEN, self.now(open)?.states.intersects(State::Expandable | State::Expanded | State::Collapsed));
        Ok(())
    }

    fn popup_is_not_shown(&self, id: &'static str, trigger: &Node) {
        self.not_shown(id, "that something opens a popup, and which (aria-haspopup)", trigger.has(State::HasPopup));
    }

    /// Wait for the focus to be on `name`. That can only be seen while the window is in front: otherwise it is noted in
    /// `unseen` and the check goes on.
    fn wait_focus(&self, name: &str) -> R<()> {
        let compare = || {
            let tree = self.tree()?;
            let Some(n) = tree.0.iter().find(|n| n.has(State::Focused)) else { return Err(format!("nothing has the focus, expected {name:?}")) };
            let told = self.heard.lock().unwrap().focus.clone();
            if n.name != name {
                Err(format!("focus is on {:?}, expected {name:?}", n.name))
            } else if told != n.path {
                let other = tree.0.iter().find(|n| n.path == told).map_or("nothing that is there", |n| n.name.as_str());
                Err(format!("focus is on {name:?}, but the last event said {other:?}"))
            } else {
                Ok(())
            }
        };
        while self.in_front() || self.bring_to_front() {
            let r = poll_while(&self.ctx, Duration::from_secs(5), || self.in_front(), compare);
            if r.is_ok() || self.in_front() {
                return r;
            }
        }
        self.unseen.borrow_mut().push(format!("on {name:?}"));
        Ok(())
    }

    /// Whether the keyboard focus is in the probe's window, as the bus says and as the app was told.
    fn in_front(&self) -> bool {
        self.ctx.input(|i| i.focused) && self.tree().is_ok_and(|t| t.0.iter().any(|n| n.role == Role::Frame && n.has(State::Active)))
    }

    fn wait_front(&self, limit: Duration) -> bool {
        poll_while(&self.ctx, limit, || true, || if self.in_front() { Ok(()) } else { Err(String::new()) }).is_ok()
    }

    /// Only with `--take-focus`, and not for ever.
    fn bring_to_front(&self) -> bool {
        let Some(left) = self.raises.get().checked_sub(1) else { return false };
        self.raises.set(left);
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        self.wait_front(Duration::from_secs(2))
    }
}

const OPEN: &str = "whether something is open or closed (aria-expanded)";

/// The accessibility bus, switched on as a screen reader does, and the app's name on it.
fn connect(ctx: &egui::Context, log: &Log) -> R<(Connection, String)> {
    let limit = Duration::from_secs(5);
    let session = Builder::session().and_then(|b| b.method_timeout(limit).build()).map_err(|err| format!("no session bus: {err}"))?;
    let (a11y, at) = ("org.a11y.Bus", "/org/a11y/bus");
    let enabled = || get::<bool>(&session, a11y, at, "org.a11y.Status", "IsEnabled");
    let before = enabled()?;
    let set = |property: &str| {
        let body = ("org.a11y.Status", property, Value::from(true));
        call::<_, ()>(&session, a11y, at, "org.freedesktop.DBus.Properties", "Set", &body)
    };
    set("ScreenReaderEnabled")?;
    let follows = poll(ctx, || if enabled()? { Ok(()) } else { Err(String::new()) }).is_ok();
    if !follows {
        set("IsEnabled")?;
    }
    let followed = if follows { "followed" } else { "didn't follow" };
    log.about(format!("org.a11y.Status: IsEnabled was {before}; after ScreenReaderEnabled was set it {followed}"));

    let address: String = call(&session, a11y, at, a11y, "GetAddress", &())?;
    let bus = Builder::address(address.as_str()).and_then(|b| b.method_timeout(limit).build()).map_err(|err| format!("no accessibility bus: {err}"))?;
    let app = poll_while(
        ctx,
        Duration::from_secs(60),
        || true,
        || {
            let apps: Vec<ObjectRefOwned> = call(&bus, "org.a11y.atspi.Registry", ROOT, ACCESSIBLE, "GetChildren", &())?;
            let dbus = "org.freedesktop.DBus";
            let pid = |name: &str| call::<_, u32>(&bus, dbus, "/org/freedesktop/DBus", dbus, "GetConnectionUnixProcessID", &(name,));
            let mine = apps.iter().filter_map(|a| a.name_as_str()).find(|name| pid(name) == Ok(std::process::id()));
            mine.map(str::to_owned).ok_or_else(|| format!("the probe's window never appeared to AT-SPI ({} other apps did)", apps.len()))
        },
    )?;
    Ok((bus, app))
}

/// Write down what the app tells the bus, on a thread of its own, for as long as the probe runs.
fn listen(bus: &Connection, app: &str) -> R<Arc<Mutex<Heard>>> {
    let rule = zbus::MatchRule::builder().msg_type(zbus::message::Type::Signal).sender(app).and_then(|r| r.interface("org.a11y.atspi.Event.Object"));
    let signals = MessageIterator::for_match_rule(rule.map_err(e)?.build(), bus, Some(10_000)).map_err(e)?;
    let heard = Arc::new(Mutex::new(Heard::default()));
    let all = heard.clone();
    std::thread::spawn(move || {
        for signal in signals.flatten() {
            let (header, body) = (signal.header(), signal.body());
            let Ok((kind, detail, _, data, _)) = body.deserialize::<(String, i32, i32, OwnedValue, HashMap<String, OwnedValue>)>() else { continue };
            let mut heard = all.lock().unwrap();
            match header.member().map(|m| m.as_str()) {
                Some("StateChanged") if kind == "focused" && detail == 1 => heard.focus = header.path().map(|p| p.as_str().to_owned()).unwrap_or_default(),
                Some("Announcement") => heard.announced.extend(String::try_from(data).ok().map(|text| (text, detail))),
                _ => {}
            }
        }
    });
    Ok(heard)
}

/// Every check, each into `log` as soon as it is made.
pub fn run(ctx: &egui::Context, shared: &Arc<Mutex<Shared>>, log: &Log, title: &str, take_focus: bool) {
    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| "none".into());
    log.about(format!("DISPLAY {}, WAYLAND_DISPLAY {}, XDG_CURRENT_DESKTOP {}", var("DISPLAY"), var("WAYLAND_DISPLAY"), var("XDG_CURRENT_DESKTOP")));
    let page = Page::new(ctx, shared, log);
    let (bus, app, heard) = match connect(ctx, log).and_then(|(bus, app)| listen(&bus, &app).map(|heard| (bus, app, heard))) {
        Ok(found) => found,
        Err(err) => return page.connected(API, Err(err)),
    };
    let c = Client { bus, app, heard, raises: Cell::new(if take_focus { 5 } else { 0 }), page };
    let window = poll(ctx, || c.tree()?.0.into_iter().find(|n| n.role == Role::Frame).ok_or("the app has no Frame".into()));
    c.connected(API, window.as_ref().map(|w| format!("found by process id: a Frame named {:?}", w.name)).map_err(Clone::clone));
    let Ok(window) = window else { return };
    c.not_shown("P0", "the window's title (egui gives its root no name)", window.name == title);
    let front = c.wait_front(Duration::from_secs(3)) || c.bring_to_front();
    let elsewhere = "another window, or none";
    log.about(if front {
        "the window is in front".into()
    } else {
        format!("THE WINDOW ISN'T IN FRONT, so nothing about the focus can be checked. In front: {elsewhere}")
    });
    let front_now = || String::from(if c.in_front() { "this window again" } else { elsewhere });
    // The checks are made one after another, each before this is called with what it found.
    let check = |id: &'static str, what: &str, found: R<String>| c.check(id, what, found, front_now);

    check(
        "P1",
        "a Bisque Button is a Button: named, focusable, with the action \"click\"",
        (|| {
            let b = c.find(Role::Button, "Cut")?;
            let name: String = c.call(&b, "Action", "GetName", &(0_i32,))?;
            if !b.has(State::Focusable) || !b.has(State::Enabled) || name != "click" {
                return Err(format!("action {name:?}, states {:?}", b.states));
            }
            Ok("Button \"Cut\", Focusable, Enabled, action \"click\"".into())
        })(),
    );

    // Something with two states: the action changes it in the app, and the state follows.
    let toggle = |name: &str, role: Role, state: State, on: fn(&Shared) -> bool| -> R<String> {
        let n = c.find(role, name)?;
        if n.has(state) {
            return Err(format!("starts {state:?}"));
        }
        c.activate(&n)?;
        c.wait_state(name, on)?;
        c.wait_for(&n, state, true)?;
        Ok(format!("{role:?}, not {state:?} -> click -> app on, {state:?}"))
    };
    check("P2", "the Checkbox is a CheckBox; its action reaches the app and the state follows", toggle("Wi-Fi", Role::CheckBox, State::Checked, |s| s.wifi));

    check(
        "P3",
        "the Combobox is a ComboBox; its button shows the list with positions, and hides it",
        (|| {
            let field = c.find(Role::ComboBox, "Fruit")?;
            c.toggle_list(&field)?;
            let list = c.find(Role::ListBox, "Fruit")?;
            let options = poll(&c.ctx, || {
                let tree = c.tree()?;
                let all: Vec<_> = tree.0.iter().filter(|n| n.role == Role::ListItem && tree.inside(n, &list.path)).cloned().collect();
                if all.len() == 4 {
                    Ok(all)
                } else {
                    Err(format!("{} options, expected 4", all.len()))
                }
            })?;
            let first = c.place(&options[0])?;
            let disabled: Vec<_> = options.iter().filter(|n| !n.has(State::Enabled)).map(|n| n.name.as_str()).collect();
            let controls = c.controls(&field, &list)?;
            c.open_is_not_shown("P3", &field)?;
            c.popup_is_not_shown("P3", &field);
            c.toggle_list(&field)?;
            c.gone(Role::ListBox, "Fruit")?;
            if first != "1 of 4" || disabled != ["Blueberry"] || !field.has(State::Editable) || !controls {
                return Err(format!("first item {first}, disabled {disabled:?}, controls its list: {controls}, field {:?}", field.states));
            }
            Ok("ComboBox, Editable, ControllerFor its ListBox of 4 ListItems (1 of 4 first, Blueberry not Enabled); the button hides it".into())
        })(),
    );

    c.shared.lock().unwrap().say = true;
    let want = [(SAID[0], Politeness::Polite as i32), (SAID[1], Politeness::Assertive as i32)];
    let said = poll(&c.ctx, || {
        let heard = &c.heard.lock().unwrap().announced;
        if want.iter().all(|w| heard.iter().any(|h| (h.0.trim(), h.1) == *w)) {
            Ok(format!("heard {want:?} (1 polite, 2 assertive)"))
        } else {
            Err(format!("heard only {heard:?}"))
        }
    });
    check("P4", "the announcer's live regions send Announcement events, polite and assertive", said);

    check(
        "P5",
        "a modal Dialog: role Dialog, Modal, Active, description, focus moves inside",
        (|| {
            c.press_button("Settings")?;
            c.wait_state("dialog open", |s| s.dialog)?;
            let d = c.find(Role::Dialog, "Settings")?;
            c.wait_focus("Dark mode")?;
            if c.in_front() {
                c.wait_for(&d, State::Active, true)?;
            }
            if !d.has(State::Modal) || d.description != "Changes apply at once." {
                return Err(format!("states {:?}, description {:?}", d.states, d.description));
            }
            Ok("Dialog \"Settings\", Modal, Active, described; focus on \"Dark mode\"".into())
        })(),
    );

    check(
        "P6",
        "under the modal, the action of a page button does nothing",
        (|| {
            let before = c.state().settings_presses;
            // The alert's trigger is on the page, under the open dialog.
            let page = c.tree()?;
            let there = page.find(None, Role::Button, "Delete file");
            if let Some(b) = there {
                let _ = c.activate(b);
            }
            std::thread::sleep(Duration::from_millis(400));
            let s = c.state();
            if s.alert || s.settings_presses != before {
                return Err("the page reacted under the modal".into());
            }
            if !s.dialog {
                return Err("the press on the page closed the dialog".into());
            }
            Ok(if there.is_some() { "ignored" } else { "the page isn't in the tree meanwhile" }.into())
        })(),
    );

    check(
        "P7",
        "closing the dialog returns focus to its trigger",
        (|| {
            c.press_button("Close")?;
            c.wait_state("dialog closed", |s| !s.dialog)?;
            c.gone(Role::Dialog, "Settings")?;
            c.wait_focus("Settings")?;
            Ok("dialog gone; focus on \"Settings\"".into())
        })(),
    );

    check(
        "P8",
        "an Alert dialog: role Alert, its message as description, focus inside",
        (|| {
            c.press_button("Delete file")?;
            c.wait_state("alert open", |s| s.alert)?;
            let d = c.find(Role::Alert, "Delete file?")?;
            c.wait_focus("Cancel")?;
            c.press_button("Delete")?;
            c.wait_state("deleted", |s| s.deleted && !s.alert)?;
            if !d.has(State::Modal) || d.description != "This can't be undone." {
                return Err(format!("states {:?}, description {:?}", d.states, d.description));
            }
            Ok("Alert, Modal, described; focus on \"Cancel\"; Delete works".into())
        })(),
    );

    check("P9", "a ToggleButton is a ToggleButton that is Pressed when on", toggle("Bold", Role::ToggleButton, State::Pressed, |s| s.bold));
    check(
        "P10",
        "a Switch is a ToggleButton that is Pressed when on",
        toggle("Bluetooth", Role::ToggleButton, State::Pressed, |s| s.bluetooth).and_then(|seen| {
            let all: HashMap<String, String> = c.call(&c.find(Role::ToggleButton, "Bluetooth")?, "Accessible", "GetAttributes", &())?;
            c.not_shown("P10", "that a switch is a switch, not a toggle button (Core-AAM: xml-roles)", all.contains_key("xml-roles"));
            Ok(seen)
        }),
    );

    check(
        "P11",
        "a RadioGroup is a Panel of RadioButtons with positions; the action checks one and only one",
        (|| {
            let group = c.find(Role::Panel, "Size")?;
            let medium = c.find_in(Some(&group), Role::RadioButton, "Medium")?;
            let place = c.place(&medium)?;
            c.activate(&medium)?;
            c.wait_state("size medium", |s| s.size == Some("m"))?;
            c.wait_for(&medium, State::Checked, true)?;
            let small = c.find(Role::RadioButton, "Small")?;
            if place != "2 of 3" || !medium.has(State::Checkable) || small.has(State::Checked) {
                return Err(format!("Medium {place} {:?}, Small {:?}", medium.states, small.states));
            }
            Ok("Panel; Medium 2 of 3, Checkable -> click -> app Medium, Checked; Small not".into())
        })(),
    );

    check(
        "P12",
        "a Link is a Link: its action follows it, Hyperlink gives the URL",
        (|| {
            let l = c.find(Role::Link, "Docs")?;
            let url: String = c.call(&l, "Hyperlink", "GetURI", &(0_i32,))?;
            c.activate(&l)?;
            c.wait_state("docs followed", |s| s.docs == 1)?;
            if url != "https://example.com/docs" {
                return Err(format!("URI {url:?}"));
            }
            Ok("Link; Hyperlink.GetURI is the URL; click follows once".into())
        })(),
    );

    check(
        "P13",
        "Tabs are a PageTabList of PageTabs with positions; the action selects one",
        (|| {
            let list = c.find(Role::PageTabList, "Sections")?;
            let beta = c.find_in(Some(&list), Role::PageTab, "Beta")?;
            let place = c.place(&beta)?;
            c.activate(&beta)?;
            c.wait_state("section b", |s| s.section == Some("b"))?;
            c.wait_for(&beta, State::Selected, true)?;
            let selected: i32 = get(&c.bus, &c.app, &list.path, "org.a11y.atspi.Selection", "NSelectedChildren")?;
            if place != "2 of 3" || selected != 1 {
                return Err(format!("Beta {place}, {selected} selected"));
            }
            Ok("PageTabList; Beta 2 of 3 -> click -> app Beta, Selected, the only one".into())
        })(),
    );

    check(
        "P14",
        "a Toolbar is a ToolBar; its buttons work",
        (|| {
            let bar = c.find(Role::ToolBar, "Format")?;
            c.activate(&c.find_in(Some(&bar), Role::Button, "Copy")?)?;
            c.wait_state("copied", |s| s.copies == 1)?;
            Ok("ToolBar; click on Copy inside it reaches the app once".into())
        })(),
    );

    check(
        "P15",
        "a Disclosure trigger is a Button whose action opens and closes",
        (|| {
            let b = c.find(Role::Button, "Details")?;
            c.activate(&b)?;
            c.wait_state("details open", |s| s.details)?;
            c.open_is_not_shown("P15", &b)?;
            c.activate(&b)?;
            c.wait_state("details closed", |s| !s.details)?;
            Ok("Button; click -> app open; click -> closed".into())
        })(),
    );

    check(
        "P16",
        "a Separator is a Separator",
        c.tree().and_then(|t| match t.0.iter().filter(|n| n.role == Role::Separator).count() {
            0 => Err("no Separator".into()),
            n => Ok(format!("{n} Separator element(s)")),
        }),
    );

    check(
        "P17",
        "a Slider is a Slider with a Value; setting it reaches the app, snapped",
        (|| {
            let s = c.find(Role::Slider, "Volume")?;
            let range = (c.value(&s, "MinimumValue")?, c.value(&s, "MaximumValue")?, c.value(&s, "MinimumIncrement")?);
            c.set_value(&s, 40.4)?;
            c.wait_state("volume 40", |s| s.volume == 40.0)?;
            poll(&c.ctx, || if c.value(&s, "CurrentValue")? == 40.0 { Ok(()) } else { Err("app at 40, CurrentValue not".into()) })?;
            if range != (0.0, 100.0, 1.0) {
                return Err(format!("minimum, maximum, increment: {range:?}"));
            }
            Ok("Slider; Value 0..100, increment 1; set to 40.4 -> app 40, CurrentValue 40".into())
        })(),
    );

    check(
        "P18",
        "a NumberField is a SpinButton with a Value; setting it snaps; its buttons work",
        (|| {
            c.press_button("Increase Quantity")?;
            c.wait_state("a first quantity", |s| s.qty.is_some())?;
            // The field starts empty, and AccessKit offers no Value without one.
            let field = poll(&c.ctx, || Some(c.find(Role::SpinButton, "Quantity")?).filter(|n| n.offers(Interface::Value)).ok_or("no Value".into()))?;
            c.set_value(&field, 6.7)?;
            c.wait_state("qty 7", |s| s.qty == Some(7.0))?;
            c.press_button("Increase Quantity")?;
            c.wait_state("qty 8", |s| s.qty == Some(8.0))?;
            let range = (c.value(&field, "MinimumValue")?, c.value(&field, "MaximumValue")?);
            if range != (0.0, 10.0) {
                return Err(format!("minimum, maximum: {range:?}"));
            }
            Ok("SpinButton; Value 0..10; set to 6.7 -> 7; click on Increase -> 8".into())
        })(),
    );

    check(
        "P19",
        "a ProgressBar is a ProgressBar with its Value",
        (|| {
            let p = c.find(Role::ProgressBar, "Upload")?;
            let value = c.value(&p, "CurrentValue")?;
            c.not_shown("P19", "that a progress bar is read-only", p.has(State::ReadOnly));
            if value != 40.0 {
                return Err(format!("value {value}"));
            }
            Ok("ProgressBar; Value 40".into())
        })(),
    );

    check(
        "P20",
        "a Dialog trigger controls its dialog while that is open",
        (|| {
            let t = c.find(Role::Button, "Settings")?;
            c.popup_is_not_shown("P20", &t);
            c.activate(&t)?;
            let d = c.find(Role::Dialog, "Settings")?;
            let controls = c.controls(&t, &d)?;
            c.open_is_not_shown("P20", &t)?;
            c.press_button("Close")?;
            c.wait_state("dialog closed", |s| !s.dialog)?;
            c.wait_focus("Settings")?;
            if !controls {
                return Err("no ControllerFor relation".into());
            }
            Ok("ControllerFor the open Dialog; focus back".into())
        })(),
    );

    check(
        "P21",
        "a toast: in a \"Notifications\" Landmark, a Dialog named by its text; its action closes it",
        (|| {
            let region = c.find(Role::Landmark, "Notifications")?;
            c.find_in(Some(&region), Role::Dialog, "Welcome back")?;
            c.press_button("Dismiss")?;
            c.wait_state("toast closed", |s| s.toasts == 0)?;
            c.gone(Role::Landmark, "Notifications")?;
            Ok("Landmark \"Notifications\" > Dialog \"Welcome back\"; Dismiss closes it".into())
        })(),
    );

    check(
        "P22",
        "a MenuButton opens a Menu of MenuItems with positions; choosing closes it",
        (|| {
            let t = c.find(Role::Button, "Actions")?;
            c.popup_is_not_shown("P22", &t);
            c.activate(&t)?;
            let menu = c.find(Role::Menu, "Actions")?;
            c.wait_focus("Duplicate")?;
            c.open_is_not_shown("P22", &t)?;
            let first = c.find_in(Some(&menu), Role::MenuItem, "Duplicate")?;
            let place = c.place(&first)?;
            c.activate(&first)?;
            c.wait_state("Duplicate chosen", |s| s.chosen == ["Duplicate"])?;
            c.gone(Role::Menu, "Actions")?;
            c.wait_focus("Actions")?;
            if place != "1 of 3" {
                return Err(format!("the first item is {place}"));
            }
            Ok("click -> Menu, focus on item 1 of 3; click chooses, closes, focus back".into())
        })(),
    );

    check(
        "P23",
        "a checkbox menu item is a CheckMenuItem",
        (|| {
            c.press_button("Actions")?;
            c.wait_focus("Duplicate")?;
            let w = c.find(Role::CheckMenuItem, "Word wrap")?;
            c.activate(&w)?;
            c.wait_state("word wrap on", |s| s.word_wrap)?;
            c.gone(Role::Menu, "Actions")?;
            if !w.has(State::Checkable) || w.has(State::Checked) {
                return Err(format!("it was {:?}", w.states));
            }
            Ok("CheckMenuItem, Checkable, not Checked -> click -> app on, menu closed".into())
        })(),
    );

    check(
        "P24",
        "a submenu item opens its Menu; choosing closes both",
        (|| {
            c.press_button("Actions")?;
            let share = c.find(Role::MenuItem, "Share")?;
            c.popup_is_not_shown("P24", &share);
            c.activate(&share)?;
            let menu = c.find(Role::Menu, "Share")?;
            c.wait_focus("Email")?;
            c.open_is_not_shown("P24", &share)?;
            c.activate(&c.find_in(Some(&menu), Role::MenuItem, "Email")?)?;
            c.wait_state("Email chosen", |s| s.chosen.last() == Some(&"Email"))?;
            c.gone(Role::Menu, "Share")?;
            c.gone(Role::Menu, "Actions")?;
            Ok("click -> Menu \"Share\", focus on Email; click on that closes both".into())
        })(),
    );

    check(
        "P25",
        "a ContextMenu: Shift+F10 on its target, focused through AT-SPI, opens a Menu",
        (|| {
            c.focus(&c.find(Role::Button, "Canvas")?)?;
            c.wait_focus("Canvas")?;
            c.press(Modifiers::SHIFT, Key::F10)?;
            c.find(Role::Menu, "Canvas actions")?;
            c.wait_focus("Paste")?;
            c.activate(&c.find(Role::MenuItem, "Paste")?)?;
            c.wait_state("Paste chosen", |s| s.chosen.last() == Some(&"Paste"))?;
            c.gone(Role::Menu, "Canvas actions")?;
            Ok("GrabFocus, Shift+F10 -> Menu \"Canvas actions\", focus on Paste; click chooses".into())
        })(),
    );

    check(
        "P26",
        "a Menubar is a MenuBar of MenuItems that open Menus",
        (|| {
            let bar = c.find(Role::MenuBar, "App")?;
            let file = c.find_in(Some(&bar), Role::MenuItem, "File")?;
            c.popup_is_not_shown("P26", &file);
            c.activate(&file)?;
            c.find(Role::Menu, "File")?;
            c.wait_focus("Quit")?;
            c.open_is_not_shown("P26", &file)?;
            c.activate(&c.find(Role::MenuItem, "Quit")?)?;
            c.wait_state("Quit chosen", |s| s.chosen.last() == Some(&"Quit"))?;
            c.wait_focus("File")?;
            Ok("MenuBar; File: click -> Menu, focus on Quit; click on that closes it, focus back".into())
        })(),
    );

    check(
        "P27",
        "a multiple ListBox: a ListBox whose ListItems select, deselect and take focus",
        (|| {
            let list = c.find(Role::ListBox, "Colours")?;
            let blue = c.find_in(Some(&list), Role::ListItem, "Blue")?;
            let place = c.place(&blue)?;
            c.done(&list, "Selection", "SelectChild", &(blue.index,))?;
            c.wait_state("Blue selected", |s| !s.colours.is_empty())?;
            c.wait_for(&blue, State::Selected, true)?;
            c.done(&list, "Selection", "DeselectChild", &(blue.index,))?;
            c.wait_state("Blue deselected", |s| s.colours.is_empty())?;
            c.wait_for(&blue, State::Selected, false)?;
            c.focus(&c.find_in(Some(&list), Role::ListItem, "Red")?)?;
            c.wait_focus("Red")?;
            if !list.has(State::Multiselectable) || !blue.has(State::Selectable) || place != "3 of 3" {
                return Err(format!("list {:?}, Blue {place} {:?}", list.states, blue.states));
            }
            Ok("ListBox, Multiselectable; Blue 3 of 3: SelectChild, DeselectChild reach the app; GrabFocus moves to Red".into())
        })(),
    );

    check(
        "P28",
        "a Select is a ComboBox; its action opens a ListBox, choosing closes it",
        (|| {
            let t = c.find(Role::ComboBox, "Theme colour")?;
            c.activate(&t)?;
            let list = c.find(Role::ListBox, "Theme colour")?;
            c.wait_focus("Red")?;
            c.open_is_not_shown("P28", &t)?;
            c.activate(&c.find_in(Some(&list), Role::ListItem, "Green")?)?;
            c.wait_state("Green chosen", |s| s.theme == Some("green"))?;
            c.gone(Role::ListBox, "Theme colour")?;
            c.wait_focus("Theme colour")?;
            let after = c.now(&t)?;
            let shown = after.offers(Interface::Text) || format!("{} {}", after.name, after.description).contains("Green");
            c.not_shown("P28", "what is chosen in a Select (its value)", shown);
            Ok("ComboBox -> click -> ListBox, focus on Red; click on Green: app Green, closed, focus back".into())
        })(),
    );

    check(
        "P29",
        "a multiple Combobox: its ListBox takes several, stays open, and the input is described by the choice",
        (|| {
            // A `Selection` also has an anchor, so compare the chosen keys.
            let colours = Collection::new(["red", "green", "blue"].map(|k| Item::new(k, k)).to_vec());
            let chosen = |s: &bisque_ui::core::Selection<&'static str>| s.keys_in_order(&colours, &SelectionConfig::MULTIPLE).copied().collect::<Vec<_>>();
            let field = c.find(Role::ComboBox, "Palette")?;
            c.toggle_list(&field)?;
            let list = c.find(Role::ListBox, "Palette")?;
            c.activate(&c.find_in(Some(&list), Role::ListItem, "Red")?)?;
            c.wait_state("Red chosen", |s| chosen(&s.palette) == ["red"])?;
            c.activate(&c.find_in(Some(&list), Role::ListItem, "Blue")?)?;
            c.wait_state("Red and Blue chosen", |s| chosen(&s.palette) == ["red", "blue"])?;
            let described = poll(&c.ctx, || match c.now(&field)?.description {
                d if d == "Red, Blue" => Ok(()),
                d => Err(format!("the field is described as {d:?}")),
            });
            c.now(&list)?;
            c.toggle_list(&field)?;
            c.gone(Role::ListBox, "Palette")?;
            described?;
            if !list.has(State::Multiselectable) {
                return Err(format!("list {:?}", list.states));
            }
            Ok("Multiselectable; click on Red and Blue: both chosen, still open; described as \"Red, Blue\"; the button closes".into())
        })(),
    );

    check(
        "P30",
        "an Autocomplete: Down opens it, a suggestion isn't something selected, and its action fills in the text",
        (|| {
            let field = c.find(Role::ComboBox, "Search")?;
            c.focus(&field)?;
            c.wait_focus("Search")?;
            c.key(Key::ArrowDown)?;
            let list = c.find(Role::ListBox, "Search")?;
            c.not_shown("P30", "a way to open an autocomplete without the keyboard (Expand)", false);
            let green = c.find_in(Some(&list), Role::ListItem, "Green")?;
            c.click(&green)?;
            c.wait_state("Green filled in", |s| s.search == "Green")?;
            c.gone(Role::ListBox, "Search")?;
            let text: String = poll(&c.ctx, || c.call(&field, "Text", "GetText", &(0_i32, -1_i32)))?;
            if green.has(State::Selectable) || text != "Green" {
                return Err(format!("option {:?}, text {text:?}", green.states));
            }
            Ok("ComboBox; Down -> ListBox; click on Green, not Selectable: Text \"Green\", closed".into())
        })(),
    );

    check(
        "P31",
        "a ScrollArea is a named Panel, and an item beyond its edge scrolls into view",
        (|| {
            let pane = c.find(Role::Panel, "History")?;
            let tree = c.tree()?;
            let bars = tree.0.iter().filter(|n| n.role == Role::ScrollBar && tree.inside(n, &pane.path)).count();
            let inside = |n: &Node| -> R<bool> {
                let (a, b) = (c.bounds(&pane)?, c.bounds(n)?);
                Ok(b[1] >= a[1] - 1 && b[3] <= a[3] + 1 && b[3] > b[1])
            };
            // AccessKit offers the items in view and the next one beyond the edge.
            let mut beyond = None;
            for i in 1..=30 {
                let Some(entry) = tree.find(Some(&pane), Role::Button, &format!("Entry {i}")) else { break };
                if !inside(entry)? {
                    beyond = Some(entry);
                    break;
                }
            }
            let entry = beyond.ok_or("no entry beyond the edge")?;
            c.done(entry, "Component", "ScrollTo", &(ScrollType::Anywhere as u32,))?;
            c.wait_state("it scrolled", |s| s.history > 0.0)?;
            poll(&c.ctx, || if inside(entry)? { Ok(()) } else { Err(format!("{} is still out of view", entry.name)) })?;
            if bars != 0 {
                return Err(format!("{bars} scroll bars in the tree"));
            }
            Ok(format!("Panel \"History\", no ScrollBar elements; Component.ScrollTo on {}: in view", entry.name))
        })(),
    );

    check(
        "P32",
        "a Tree: Tree and TreeItems with positions that select and take focus; the keys expand and collapse",
        (|| {
            let tree = c.find(Role::Tree, "Project files")?;
            let src = c.find_in(Some(&tree), Role::TreeItem, "src")?;
            c.focus(&src)?;
            c.wait_focus("src")?;
            c.key(Key::ArrowRight)?;
            c.wait_state("src open", |s| s.open.contains(&"src"))?;
            c.open_is_not_shown("P32", &src)?;
            let second: String = c.call(&src, "Action", "GetName", &(1_i32,))?;
            c.not_shown("P32", "a way to expand a tree's node without the keyboard (Expand)", !second.is_empty());
            let main = c.find_in(Some(&src), Role::TreeItem, "main.rs")?;
            let places = (c.place(&src)?, c.place(&main)?);
            let all: HashMap<String, String> = c.call(&main, "Accessible", "GetAttributes", &())?;
            c.not_shown("P32", "the level of a tree's node, except by what it is in", all.contains_key("level"));
            c.activate(&main)?;
            c.wait_state("main.rs chosen", |s| s.file == Some("main"))?;
            c.wait_focus("main.rs")?;
            c.key(Key::ArrowLeft)?;
            c.wait_focus("src")?;
            c.key(Key::ArrowLeft)?;
            c.wait_state("src closed", |s| !s.open.contains(&"src"))?;
            c.gone(Role::TreeItem, "main.rs")?;
            c.wait_focus("src")?;
            if places != ("1 of 2".into(), "2 of 2".into()) {
                return Err(format!("src, main.rs: {places:?}"));
            }
            Ok("Tree; src 1 of 2, main.rs inside it 2 of 2; Right, click and Left reach the app; focus goes to src".into())
        })(),
    );

    check(
        "P33",
        "a Grid: a Table; its header sorts, and a cell selects its row and takes focus",
        (|| {
            let grid = c.find(Role::Table, "Team")?;
            let header = c.find_in(Some(&grid), Role::ColumnHeader, "Job")?;
            c.activate(&header)?;
            c.wait_state("sorted by job", |s| s.order.is_some_and(|o| o.column == 1 && !o.descending))?;
            c.wait_focus("Job")?;
            let all: HashMap<String, String> = c.call(&header, "Accessible", "GetAttributes", &())?;
            c.not_shown("P33", "how a column is sorted (aria-sort)", all.contains_key("sort"));
            let cell = c.find_in(Some(&grid), Role::TableCell, "Manager")?;
            c.not_shown("P33", "the row and column of a cell (Table, TableCell)", grid.offers(Interface::Table) || cell.offers(Interface::TableCell));
            c.activate(&cell)?;
            c.wait_state("the manager's row chosen", |s| s.member == Some("Manager"))?;
            c.wait_focus("Manager")?;
            c.wait_for(&cell, State::Selected, true)?;
            let said = c.now(&cell)?.description;
            if !said.contains("Cleo") {
                return Err(format!("the cell is described as {said:?}"));
            }
            Ok(format!("Table; click on the ColumnHeader sorts; click on Manager chooses the row, Selected; described as {said:?}"))
        })(),
    );

    check(
        "P34",
        "a TagGroup: a Table; a tag is chosen, and its button removes it and moves on",
        (|| {
            let group = c.find(Role::Table, "Labels")?;
            let tag = c.find_in(Some(&group), Role::TableCell, "Urgent")?;
            c.activate(&tag)?;
            c.wait_state("Urgent chosen", |s| !s.marked.is_empty())?;
            c.wait_focus("Urgent")?;
            c.press_button("Remove Urgent")?;
            c.wait_state("Urgent removed", |s| s.removed == ["urgent"])?;
            c.gone(Role::TableCell, "Urgent")?;
            c.wait_focus("Later")?;
            if !tag.description.contains("Press Delete") {
                return Err(format!("described as {:?}", tag.description));
            }
            Ok(format!("Table of TableCells described as {:?}; click chooses; \"Remove Urgent\" removes it and focus goes to Later", tag.description))
        })(),
    );

    check(
        "P35",
        "a SearchList: an Entry that controls its ListBox; the arrows move among the ListItems, their action runs one",
        (|| {
            let field = c.find(Role::Entry, "Commands")?;
            let list = c.find(Role::ListBox, "Commands")?;
            let controls = c.controls(&field, &list)?;
            // The field keeps the keyboard; what has the focus for a screen reader is the current option.
            c.focus(&field)?;
            c.wait_focus("New note")?;
            c.key(Key::ArrowDown)?;
            c.wait_focus("Open note")?;
            let option = c.find_in(Some(&list), Role::ListItem, "Open note")?;
            let place = c.place(&option)?;
            c.click(&option)?;
            c.wait_state("Open note ran", |s| s.ran == ["open"])?;
            c.wait_focus("Open note")?;
            if !controls || place != "2 of 3" || option.has(State::Selectable) {
                return Err(format!("controls its list: {controls}, Open note {place} {:?}", option.states));
            }
            Ok("Entry, ControllerFor its ListBox; focus on New note, after Down on Open note, 2 of 3; click runs it once, focus stays".into())
        })(),
    );

    check(
        "P36",
        "a Combobox option wider than its field: the ListBox is as wide, and inside the window",
        (|| {
            let field = c.find(Role::ComboBox, "Town")?;
            c.toggle_list(&field)?;
            let list = c.find(Role::ListBox, "Town")?;
            let option = c.find_in(Some(&list), Role::ListItem, WIDE)?;
            let seen = poll(&c.ctx, || wide([c.bounds(&field)?, c.bounds(&list)?, c.bounds(&option)?, c.bounds(&window)?]));
            c.toggle_list(&field)?;
            c.gone(Role::ListBox, "Town")?;
            seen
        })(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(path: &str, parent: &str, role: Role, name: &str) -> Node {
        let (states, interfaces) = (StateSet::empty(), InterfaceSet::empty());
        Node { path: path.into(), parent: parent.into(), role, name: name.into(), description: String::new(), states, interfaces, index: 0 }
    }

    /// Two comboboxes, one with its list open, which has an option that is also in a list of the page.
    fn page() -> Tree {
        Tree(vec![
            node("/w", "/root", Role::Frame, ""),
            node("/a", "/w", Role::ComboBox, "Fruit"),
            node("/a-button", "/w", Role::Button, "Show suggestions"),
            node("/b", "/w", Role::ComboBox, "Palette"),
            node("/b-button", "/w", Role::Button, "Show suggestions"),
            node("/list", "/w", Role::ListBox, "Colours"),
            node("/list/red", "/list", Role::ListItem, "Red"),
            node("/popup", "/w", Role::ListBox, "Palette"),
            node("/popup/group", "/popup", Role::Panel, ""),
            node("/popup/red", "/popup/group", Role::ListItem, "Red"),
        ])
    }

    #[test]
    fn an_element_is_found_by_role_and_name_and_by_what_it_is_in() {
        let t = page();
        let path = |n: Option<&Node>| n.map(|n| n.path.clone());
        assert_eq!(path(t.find(None, Role::ListItem, "Red")).as_deref(), Some("/list/red"));
        let popup = t.find(None, Role::ListBox, "Palette").expect("the list, not the field of the same name");
        assert_eq!(path(t.find(Some(popup), Role::ListItem, "Red")).as_deref(), Some("/popup/red"), "also with something between");
        assert_eq!(path(t.find(Some(popup), Role::ListBox, "Palette")), None, "nothing is inside itself");
        assert_eq!(path(t.find(None, Role::Button, "Red")), None);
    }

    #[test]
    fn the_button_of_a_combobox_is_the_next_one_after_its_field() {
        let t = page();
        let of = |field: &str| t.find(None, Role::ComboBox, field).and_then(|f| t.after(f, Role::Button, "Show suggestions")).map(|n| n.path.as_str());
        assert_eq!((of("Fruit"), of("Palette")), (Some("/a-button"), Some("/b-button")));
        assert_eq!(t.after(&t.0[4], Role::Button, "Show suggestions").map(|n| &n.path), None);
    }

    #[test]
    fn parents_in_a_circle_end() {
        let t = Tree(vec![node("/a", "/b", Role::Panel, "a"), node("/b", "/a", Role::Panel, "b")]);
        assert!(t.inside(&t.0[0], "/b") && !t.inside(&t.0[0], "/c"));
    }

    #[test]
    fn the_cache_swaps_name_and_description() {
        let item = CacheItem { short_name: "Settings".into(), name: "Changes apply at once.".into(), role: Role::Dialog, ..CacheItem::default() };
        let n = Node::from(item);
        assert_eq!((n.name.as_str(), n.description.as_str(), n.role), ("Settings", "Changes apply at once.", Role::Dialog));
    }
}
