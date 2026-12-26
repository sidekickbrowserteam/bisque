//! Plays input to the app and checks every frame. What random input found is played again from its list of steps, made
//! as short as it can be, and printed as the code of a test.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};
use std::panic::{catch_unwind, AssertUnwindSafe};

use egui::accesskit::{Action, ActionRequest, NodeId, Role, TreeId};
use egui::{pos2, Event, ImeEvent, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
use egui_kittest::kittest::{AccessKitNode, NodeT};
use egui_kittest::Harness;

use super::{app, App, Form, PAGE, PARTS, SETTINGS, TWIN};

pub const SIZE: Vec2 = Vec2::new(560.0, 480.0);

/// A control by its role and name, and which of those with the same.
#[derive(Clone, Debug, PartialEq)]
pub struct At(pub Cow<'static, str>, pub Cow<'static, str>, pub usize);

pub const fn at(role: &'static str, name: &'static str, nth: usize) -> At {
    At(Cow::Borrowed(role), Cow::Borrowed(name), nth)
}

/// One thing a person, the system or the app does.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// Down and up again.
    Press(Key, Modifiers),
    Hold(Key),
    Text(&'static str),
    /// An input method: composing this, or with nothing to compose the end of it.
    Compose(&'static str),
    Commit(&'static str),
    Click(At),
    /// Down and up in one frame.
    Quick(At),
    RightClick(At),
    /// The button goes down there, and up with `Release`.
    Down(At),
    Release,
    Over(At),
    Move(i32, i32),
    Gone,
    Wheel(At, i32),
    Tap(At),
    /// A finger rests there.
    LongPress(At),
    Ask(At, Action),
    Window(bool),
    Size(i32, i32),
    Scale(f32),
    Wait(usize),
    /// The app does it: takes parts away or brings them back, disables them, moves them.
    Part(usize),
    Off(usize),
    Push(i32),
    Reverse,
    Twice,
    Rtl,
    Settings(bool),
    Palette(bool),
    Alert(usize, bool),
    Tell,
    CloseAll,
    /// The form starts again.
    Fresh(usize),
    /// Only one frame passes before the next step.
    Hurry,
}

/// What went wrong, and which rule it breaks.
#[derive(Clone, Debug)]
pub struct Fault {
    pub rule: &'static str,
    pub what: String,
}

type Checked = Result<(), Fault>;

fn fault<T>(rule: &'static str, what: impl Into<String>) -> Result<T, Fault> {
    Err(Fault { rule, what: what.into() })
}

/// What the page and the dialog have, and how slowly dialogs open.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Setup {
    pub page: Vec<usize>,
    pub dialog: Vec<usize>,
    pub seconds: f32,
}

impl Setup {
    /// A page and a dialog with these parts.
    pub fn new(page: &[&str], dialog: &[&str]) -> Self {
        let of = |names: &[&str]| names.iter().map(|n| PARTS.iter().position(|p| p == n).unwrap_or_else(|| panic!("no part {n}"))).collect();
        Self { page: of(page), dialog: of(dialog), seconds: 0.0 }
    }

    fn random(rng: &mut Rng) -> Self {
        let mut some = |least: usize, most: usize| {
            let n = least + rng.below(most - least + 1);
            let mut parts: Vec<usize> = Vec::new();
            while parts.len() < n {
                let p = rng.below(PARTS.len());
                if !parts.contains(&p) {
                    parts.push(p);
                }
            }
            parts
        };
        let (page, dialog) = (some(3, 6), some(1, 4));
        Self { page, dialog, seconds: if rng.below(4) == 0 { 0.1 } else { 0.0 } }
    }
}

/// A control that is there now.
#[derive(Clone, Debug)]
pub struct Seen {
    pub at: At,
    pub rect: Rect,
    pub node: (NodeId, TreeId),
    pub actions: Vec<Action>,
    pub expanded: Option<bool>,
    /// In a list or grid whose rows scroll.
    pub in_rows: bool,
    pub disabled: bool,
}

pub struct Run {
    pub h: Harness<'static, App>,
    pointer: Option<Pos2>,
    down: bool,
    held: Option<Key>,
    window: bool,
    /// Frames each form has been under a modal dialog.
    inert: [usize; 3],
    /// The app changed something since nothing was open: what had the focus before may be gone, or was nothing.
    by_app: bool,
    /// The pointer went down when a dialog was open.
    pressed_in: bool,
    /// The focus was nowhere before it came to the toasts.
    from_nowhere: bool,
    /// What the app did last has not settled: the focus it takes away isn't lost to the next key.
    unsettled: bool,
    /// The app showed a part again while a modal dialog was over it: a popover in it opens over the dialog.
    came_back: bool,
    pub frames: usize,
}

/// egui lets a list a finger threw coast for some seconds, also at its end.
const MOST_FRAMES: usize = 400;

impl Run {
    pub fn new(setup: &Setup) -> Result<Self, Fault> {
        let s = App { page: setup.page.clone(), dialog: setup.dialog.clone(), seconds: setup.seconds, ..App::default() };
        let h = Harness::builder().with_size(SIZE).with_step_dt(1.0 / 60.0).build_ui_state(app, s);
        bisque_ui::install(&h.ctx);
        // egui writes on the screen that two widgets have the same id.
        h.ctx.options_mut(|o| o.warn_on_id_clash = true);
        let mut r = Self {
            h,
            pointer: None,
            down: false,
            held: None,
            window: true,
            inert: [0; 3],
            by_app: false,
            pressed_in: false,
            from_nowhere: true,
            unsettled: false,
            came_back: false,
            frames: 0,
        };
        r.settle()?;
        Ok(r)
    }

    /// Everything a screen reader is told of, in the order of the tree.
    pub fn seen(&self) -> Vec<Seen> {
        fn walk(n: &AccessKitNode<'_>, ppp: f32, in_rows: bool, count: &mut BTreeMap<(String, String), usize>, out: &mut Vec<Seen>) {
            let data = n.data();
            if data.is_hidden() {
                return;
            }
            if let Some(b) = n.bounding_box() {
                let (role, name) = (format!("{:?}", n.role()), n.label().unwrap_or_default());
                let nth = count.entry((role.clone(), name.clone())).or_default();
                let known = [
                    Action::Click,
                    Action::Focus,
                    Action::Expand,
                    Action::Collapse,
                    Action::Increment,
                    Action::Decrement,
                    Action::ShowContextMenu,
                    Action::ScrollIntoView,
                ];
                let rect = Rect::from_min_max(pos2(b.x0 as f32, b.y0 as f32) / ppp, pos2(b.x1 as f32, b.y1 as f32) / ppp);
                out.push(Seen {
                    at: At(role.into(), name.into(), *nth),
                    rect,
                    node: n.locate(),
                    actions: known.into_iter().filter(|a| data.supports_action(*a)).collect(),
                    expanded: data.is_expanded(),
                    in_rows,
                    disabled: data.is_disabled(),
                });
                *nth += 1;
            }
            let in_rows = in_rows || matches!(n.role(), Role::ListBox | Role::Tree | Role::Grid);
            for c in n.children() {
                walk(&c, ppp, in_rows, count, out);
            }
        }
        let mut out = Vec::new();
        walk(&self.h.root().accesskit_node(), self.h.ctx.pixels_per_point(), false, &mut BTreeMap::new(), &mut out);
        out
    }

    pub fn find(&self, at: &At) -> Option<Seen> {
        self.seen().into_iter().find(|s| s.at == *at)
    }

    /// Where everything is, but for the rows of lists that scroll, and what is said.
    fn places(&self) -> BTreeMap<String, Rect> {
        let name = |at: &At| format!("{} {:?} {}", at.0, at.1, at.2);
        self.seen().into_iter().filter(|s| !s.in_rows && !["Status", "Alert", "Label", "TextRun"].contains(&&*s.at.0)).map(|s| (name(&s.at), s.rect)).collect()
    }

    fn window_rect(&self) -> Rect {
        self.h.ctx.content_rect()
    }

    /// The place to press it, if any of it is in the window.
    fn place(&self, at: &At) -> Option<Pos2> {
        let r = self.find(at)?.rect.intersect(self.window_rect());
        (r.width() > 1.0 && r.height() > 1.0).then(|| r.center())
    }

    fn find_focus(&self) -> Option<Seen> {
        let node = self.h.ctx.memory(|m| m.focused())?.accesskit_id();
        self.seen().into_iter().find(|s| s.node.0 == node)
    }

    /// The name of what has the focus, or its id if it has none.
    pub fn focused(&self) -> Option<String> {
        let id = self.h.ctx.memory(|m| m.focused())?;
        let node = id.accesskit_id();
        Some(self.seen().iter().find(|s| s.node.0 == node).map_or(format!("{id:?}"), |s| format!("{} {:?}", s.at.0, s.at.1)))
    }

    /// One frame with these events, and what must hold after any frame.
    pub fn frame(&mut self, events: Vec<Event>) -> Checked {
        let before: Vec<bool> = [PAGE, TWIN, SETTINGS].into_iter().map(|f| self.h.state().inert(f)).collect();
        for (f, inert) in before.iter().enumerate() {
            self.inert[f] = if *inert { self.inert[f] + 1 } else { 0 };
        }
        // What was pressed before a dialog opened hears of the release: egui has no way to call that off.
        let released = events.iter().any(|e| matches!(e, Event::PointerButton { pressed: false, .. }));
        let pressed = events.iter().any(|e| matches!(e, Event::PointerButton { pressed: true, .. }));
        if pressed {
            // (In the first two frames the dialog is not on the screen yet: no hand is that fast.)
            self.pressed_in = self.inert[PAGE] > 2;
        }
        let late = released && !self.pressed_in;
        // (Such a popover closes at a press in the dialog.)
        let came_back = self.came_back;
        let print = |r: &Self, f: usize| {
            let form = format!("{:?}", r.h.state().forms[f]);
            if came_back {
                form.replace("about_tag: true", "about_tag: false").replace("share: true", "share: false")
            } else {
                form
            }
        };
        // A field that loses the focus to the dialog still takes what was typed in it.
        let watched: Vec<(usize, String)> = (0..3).filter(|f| self.inert[*f] > 3 && !late).map(|f| (f, print(self, f))).collect();
        let again = self.h.state().forms.each_ref().map(|f| f.again);
        let closed = self.h.state().closed;
        self.h.input_mut().events.extend(events);
        self.h.step();
        self.frames += 1;
        for (f, was) in watched {
            let now = print(self, f);
            // (Also in the frame the dialog closes in: the press that closes it is not one on the page.)
            // (To start again is what the dialog is for, and a toast may close everything.)
            if was != now && self.h.state().forms[f].again == again[f] && self.h.state().closed == closed {
                return fault("inert", format!("form {f} changed under a modal dialog, from\n  {was}\nto\n  {now}"));
            }
        }
        self.valid()
    }

    /// The tree is one a screen reader can read, and no id is used twice.
    fn valid(&self) -> Checked {
        let root = self.h.root();
        let node = root.accesskit_node();
        let problems = bisque_test::Lint::default().check(&node);
        if let Some(p) = problems.first() {
            return fault("lint", format!("{p}\n{}", bisque_test::tree(&node)));
        }
        let mut ids = HashSet::new();
        let mut all = vec![node];
        while let Some(n) = all.pop() {
            if !ids.insert(n.locate().0) {
                return fault("ids", format!("twice in the tree: {}", bisque_test::describe(&n)));
            }
            all.extend(n.children());
        }
        for s in &self.h.output().shapes {
            if let egui::Shape::Text(t) = &s.shape {
                let text = t.galley.text();
                if text.contains("use of") && text.contains(" ID ") {
                    return fault("ids", text);
                }
            }
        }
        Ok(())
    }

    /// Frames until nothing more is asked for at once, then what must hold at rest.
    pub fn settle(&mut self) -> Checked {
        for i in 0.. {
            self.frame(Vec::new())?;
            let out = self.h.output();
            let again = out.viewport_output.get(&egui::ViewportId::ROOT).is_some_and(|v| v.repaint_delay.is_zero());
            if !again && out.platform_output.num_completed_passes <= 1 {
                break;
            }
            if i > MOST_FRAMES {
                let mut why: Vec<String> = self.h.ctx.repaint_causes().iter().map(ToString::to_string).collect();
                why.extend(self.h.state().twice.iter().cloned());
                return fault("quiet", format!("still painting after {i} frames: {}, {:?}\n{}", why.join(", "), self.focused(), self.tree()));
            }
        }
        self.at_rest()
    }

    fn tree(&self) -> String {
        bisque_test::tree(&self.h.root().accesskit_node())
    }

    fn at_rest(&self) -> Checked {
        let ctx = &self.h.ctx;
        let s = self.h.state();
        let focused = ctx.memory(|m| m.focused());
        if let Some(f) = focused {
            let Some((layer, w)) = ctx.viewport(|v| v.prev_pass.widgets.order(f).map(|(l, _)| l).zip(v.prev_pass.widgets.get(f).copied())) else {
                return fault("focus", format!("the focus is on something that isn't there\n{}", self.tree()));
            };
            if !w.enabled {
                return fault("focus", format!("the focus is on something disabled: {:?}\n{}", self.focused(), self.tree()));
            }
            if !ctx.memory(|m| m.allows_interaction(layer)) && layer.order != egui::Order::Tooltip {
                return fault("focus under a modal", format!("{:?}\n{}", self.focused(), self.tree()));
            }
        } else if self.window && !self.down && (s.inert(PAGE) || s.inert(SETTINGS)) {
            return fault("modal without focus", self.tree());
        }
        self.owned()
    }

    /// What is open belongs to something that says so.
    fn owned(&self) -> Checked {
        let (mut open, mut controlled) = (Vec::new(), HashSet::new());
        let mut all = vec![self.h.root().accesskit_node()];
        while let Some(n) = all.pop() {
            let data = n.data();
            if data.is_hidden() {
                continue;
            }
            controlled.extend(data.controls().iter().copied());
            let name = n.label().unwrap_or_default();
            let popup = matches!(n.role(), Role::Menu | Role::Dialog) && !data.is_modal();
            // The toast, and the menu of a place, have no button; the menu below a search field is in its dialog.
            if popup && !["It is done", "Context"].contains(&name.as_str()) {
                open.push((n.locate().0, bisque_test::describe(&n)));
            }
            if data.has_popup().is_some() && data.is_expanded() == Some(true) && data.controls().is_empty() {
                return fault("open", format!("it says it is open, and nothing is: {}\n{}", bisque_test::describe(&n), self.tree()));
            }
            all.extend(n.children());
        }
        match open.into_iter().find(|(id, _)| !controlled.contains(id)) {
            Some((_, what)) => fault("owner", format!("open, and nothing says it opened it: {what}\n{}", self.tree())),
            None => Ok(()),
        }
    }

    fn button(&mut self, pos: Pos2, button: PointerButton, pressed: bool) -> [Event; 2] {
        self.pointer = Some(pos);
        if button == PointerButton::Primary {
            self.down = pressed;
        }
        [Event::PointerMoved(pos), Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE }]
    }

    fn touch(&mut self, pos: Pos2, pressed: bool) -> Vec<Event> {
        let phase = if pressed { egui::TouchPhase::Start } else { egui::TouchPhase::End };
        let mut events = vec![Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(1), phase, pos, force: None }];
        events.extend(self.button(pos, PointerButton::Primary, pressed));
        if !pressed {
            events.push(Event::PointerGone);
            self.pointer = None;
        }
        events
    }

    fn let_go(&mut self) -> Checked {
        if self.down {
            let pos = self.pointer.unwrap_or(pos2(1.0, 1.0));
            let up = self.button(pos, PointerButton::Primary, false);
            self.frame(up.into())?;
        }
        if let Some(key) = self.held.take() {
            self.frame(vec![pressed(key, Modifiers::NONE, false)])?;
        }
        Ok(())
    }

    /// Do it. A control that isn't there is left out, so that any part of a list of steps can be played.
    pub fn step(&mut self, step: &Step, hurry: bool) -> Checked {
        let gone = self.h.state().gone;
        let unsettled = std::mem::take(&mut self.unsettled);
        let order = |f| self.h.ctx.viewport(|v| v.prev_pass.widgets.order(f).map(|(l, _)| l.order));
        let of = self.h.ctx.memory(|m| m.focused()).and_then(order);
        // (Nor is what it came from there any more if the app took a part away meanwhile, or disabled it. A dialog in between gives it back.)
        match of {
            None => self.from_nowhere = true,
            Some(egui::Order::Background) => self.from_nowhere = false,
            Some(egui::Order::Tooltip) if matches!(step, Step::Part(_) | Step::Off(_)) => self.from_nowhere = true,
            _ => {}
        }
        let had = self.h.ctx.memory(|m| m.focused());
        if !bisque_ui::overlay::any_open(&self.h.ctx) {
            // What opens now has nothing to give the focus back to if nothing has it.
            self.by_app = had.is_none();
        }
        // egui's own fields let go of the focus on Escape, and on Enter.
        let own = |r: &Self| r.focused().is_some_and(|f| ["SpinButton \"Amount\"", "TextInput \"Amount\"", "TextInput \"Words\""].contains(&&*f));
        let was_own = own(self);
        // A page that has room again is no stop any more.
        let page = self.focused().is_some_and(|f| f == "ScrollView \"Page\"");
        // The app opened it, so nothing had the focus that it could go back to.
        let from_app = self.by_app;
        let closes = bisque_ui::overlay::any_open(&self.h.ctx) && !self.by_app;
        self.came_back = self.h.state().inert(PAGE) && (self.came_back || matches!(step, Step::Part(_)));
        let on_disabled = match step {
            Step::RightClick(at) | Step::LongPress(at) => self.find(at).is_some_and(|s| s.disabled),
            _ => false,
        };
        // A hand has one pointer: it lets go before it does something else with it.
        if matches!(step, Step::Click(_) | Step::Quick(_) | Step::RightClick(_) | Step::Down(_) | Step::Tap(_) | Step::LongPress(_)) {
            self.let_go()?;
        }
        match step {
            // Without the focus a window gets no keys.
            Step::Press(..) | Step::Hold(_) | Step::Text(_) | Step::Compose(_) | Step::Commit(_) if !self.window => {}
            Step::Press(key, m) => {
                self.frame(vec![Event::ModifiersChanged(*m), pressed(*key, *m, true)])?;
                self.frame(vec![pressed(*key, *m, false), Event::ModifiersChanged(Modifiers::NONE)])?;
            }
            Step::Hold(key) => {
                self.let_go()?;
                self.held = Some(*key);
                self.frame(vec![pressed(*key, Modifiers::NONE, true)])?;
                for _ in 0..3 {
                    self.frame(vec![Event::Key { key: *key, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE }])?;
                }
            }
            Step::Text(t) => self.frame(vec![Event::Text((*t).to_owned())])?,
            Step::Compose(t) => self.frame(vec![Event::Ime(ImeEvent::Preedit { text: (*t).to_owned(), active_range_chars: None })])?,
            Step::Commit(t) => self.frame(vec![Event::Ime(ImeEvent::Commit((*t).to_owned()))])?,
            Step::Click(at) | Step::RightClick(at) => {
                if let Some(pos) = self.place(at) {
                    let which = if matches!(step, Step::Click(_)) { PointerButton::Primary } else { PointerButton::Secondary };
                    let events = self.button(pos, which, true);
                    self.frame(events.into())?;
                    let events = self.button(pos, which, false);
                    self.frame(events.into())?;
                }
            }
            Step::Quick(at) => {
                if let Some(pos) = self.place(at) {
                    let mut events: Vec<Event> = self.button(pos, PointerButton::Primary, true).into();
                    events.extend(self.button(pos, PointerButton::Primary, false));
                    self.frame(events)?;
                }
            }
            Step::Down(at) => {
                if let Some(pos) = self.place(at) {
                    let events = self.button(pos, PointerButton::Primary, true);
                    self.frame(events.into())?;
                }
            }
            Step::Release => self.let_go()?,
            Step::Over(at) => {
                if let Some(pos) = self.place(at) {
                    self.pointer = Some(pos);
                    self.frame(vec![Event::PointerMoved(pos)])?;
                }
            }
            Step::Move(x, y) => {
                let pos = pos2(*x as f32, *y as f32);
                self.pointer = Some(pos);
                self.frame(vec![Event::PointerMoved(pos)])?;
            }
            Step::Gone => {
                self.let_go()?;
                self.pointer = None;
                self.frame(vec![Event::PointerGone])?;
            }
            Step::Wheel(at, lines) => {
                if let Some(pos) = self.place(at) {
                    self.pointer = Some(pos);
                    let wheel = Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Line,
                        delta: egui::vec2(0.0, *lines as f32),
                        modifiers: Modifiers::NONE,
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Wheel,
                    };
                    self.frame(vec![Event::PointerMoved(pos), wheel])?;
                }
            }
            Step::Tap(at) | Step::LongPress(at) => {
                if let Some(pos) = self.place(at) {
                    let events = self.touch(pos, true);
                    self.frame(events)?;
                    if matches!(step, Step::LongPress(_)) {
                        for _ in 0..50 {
                            self.frame(Vec::new())?;
                        }
                    }
                    let events = self.touch(pos, false);
                    self.frame(events)?;
                }
            }
            Step::Ask(at, action) => {
                if let Some((target_node, target_tree)) = self.find(at).map(|s| s.node) {
                    self.frame(vec![Event::AccessKitActionRequest(ActionRequest { action: *action, target_node, target_tree, data: None })])?;
                }
            }
            Step::Window(focused) => {
                self.window = *focused;
                self.h.input_mut().focused = *focused;
                self.frame(vec![Event::WindowFocused(*focused)])?;
            }
            Step::Size(x, y) => {
                // (A popover closes when its button leaves the window.)
                self.inert = [0; 3];
                self.h.set_size(egui::vec2(*x as f32, *y as f32));
            }
            Step::Scale(s) => {
                self.inert = [0; 3];
                self.h.set_pixels_per_point(*s);
            }
            Step::Wait(n) => {
                for _ in 0..*n {
                    self.frame(Vec::new())?;
                }
            }
            app => {
                self.app(app);
                self.unsettled = hurry;
            }
        }
        if hurry {
            self.unsettled = true;
            return self.frame(Vec::new());
        }
        self.settle()?;
        // Neither has a menu whose press took the focus away, to something that is disabled.
        if matches!(step, Step::RightClick(_) | Step::LongPress(_)) && bisque_ui::overlay::any_open(&self.h.ctx) {
            self.by_app |= on_disabled || self.h.ctx.memory(|m| m.focused()).is_none();
        }
        if let Step::Press(key, _) = step {
            let now = self.h.ctx.memory(|m| m.focused());
            if had.is_some()
                && now.is_none()
                && self.window
                && !was_own
                && !page
                && !from_app
                && gone == self.h.state().gone
                && !self.from_nowhere
                && !unsettled
                && (*key != Key::Escape || closes)
            {
                return fault("a key loses the focus", format!("{key:?}\n{}", self.tree()));
            }
            // (Who scrolls away from the focus may leave it there.)
            if let Some(id) = now.filter(|_| self.window && now != had) {
                let shown = self.h.ctx.viewport(|v| v.prev_pass.widgets.get(id).map(|w| w.interact_rect)).unwrap_or(Rect::NOTHING);
                // (What is empty has no size, and what the app pushed out of the window is out of it.)
                // (Nor does a list scroll under a button that is held.)
                // (The page scrolls up and down only: what is wider than a small window stays out of it.)
                let pushed = self.h.state().push > 100.0 || self.down || own(self);
                let empty = self.find_focus().is_some_and(|s| s.rect.size().min_elem() < 1.0);
                let window = self.window_rect();
                // (Neither does the dialog scroll.)
                let settings = self.h.state().settings;
                let outside = |r: Rect| r.top() >= window.bottom() - 5.0 || r.bottom() <= window.top() + 5.0;
                let beside = self
                    .find_focus()
                    .is_some_and(|s| s.rect.left() >= window.right() || s.rect.right() <= window.left() || (settings && outside(s.rect)));
                if !pushed && !empty && !beside && !shown.intersect(self.window_rect()).is_positive() {
                    return fault("focus out of view", format!("after {key:?}: {:?} at {shown:?} in {:?}", self.focused(), self.window_rect()));
                }
            }
        }
        Ok(())
    }

    /// What the app does by itself.
    fn app(&mut self, step: &Step) {
        let s = self.h.state_mut();
        match step {
            Step::Part(i) => s.gone ^= 1 << i,
            Step::Off(i) => s.off ^= 1 << i,
            Step::Push(by) => s.push = *by as f32,
            Step::Reverse => s.reversed ^= true,
            Step::Twice => s.twin ^= true,
            Step::Rtl => s.rtl ^= true,
            Step::Settings(open) => s.settings = *open,
            Step::Palette(open) => s.palette = *open,
            Step::Alert(f, open) => s.ask[*f] = *open,
            Step::Tell => s.tell += 1,
            Step::CloseAll => s.close_all(),
            Step::Fresh(f) => s.forms[*f] = Form::default(),
            _ => {}
        }
        self.by_app = true;
        // Not input to what was under a dialog.
        self.inert = [0; 3];
    }

    /// Input stops, everything is closed and the app puts all back: the page is as a new one is.
    pub fn end(&mut self, setup: &Setup) -> Checked {
        self.let_go()?;
        self.step(&Step::Window(true), false)?;
        self.step(&Step::Compose(""), false)?;
        self.step(&Step::Gone, false)?;
        // What was picked up by the keyboard is carried until it is dropped.
        if bisque_ui::is_dragging(&self.h.ctx) {
            self.frame(vec![pressed(Key::Escape, Modifiers::NONE, true)])?;
            self.frame(vec![pressed(Key::Escape, Modifiers::NONE, false)])?;
            self.settle()?;
        }
        if self.h.state().held != 0 {
            return fault("held", format!("{} controls show as pressed, with nothing down\n{}", self.h.state().held, self.tree()));
        }
        self.step(&Step::CloseAll, false)?;
        for _ in 0..4 {
            if !bisque_ui::overlay::any_open(&self.h.ctx) {
                break;
            }
            self.frame(vec![pressed(Key::Escape, Modifiers::NONE, true)])?;
            self.frame(vec![pressed(Key::Escape, Modifiers::NONE, false)])?;
            self.settle()?;
        }
        if bisque_ui::overlay::any_open(&self.h.ctx) {
            return fault("left open", format!("after four times Escape\n{}", self.tree()));
        }
        self.h.set_pixels_per_point(1.0);
        self.frame(Vec::new())?;
        self.h.set_size(SIZE);
        // What is typed in a field is taken when the focus leaves it: before the app puts all back, not after.
        self.h.ctx.memory_mut(|m| {
            if let Some(f) = m.focused() {
                m.surrender_focus(f);
            }
        });
        self.settle()?;
        let s = self.h.state_mut();
        (s.gone, s.off, s.push, s.reversed, s.twin, s.rtl) = (0, 0, 0.0, false, false, false);
        s.forms = Default::default();
        s.text.clear();
        s.top = true;
        self.inert = [0; 3];
        if let Some(t) = &mut self.h.state_mut().toasts {
            *t = bisque_ui::Toasts::new("toasts", 2);
        }
        // Without the focus, as a new one: a field with it looks the same, but its text may be scrolled.
        self.h.ctx.memory_mut(|m| {
            if let Some(f) = m.focused() {
                m.surrender_focus(f);
            }
        });
        self.settle()?;
        // What a button opens once more shows that nothing of the page is blocked.
        let new = Run::new(setup)?;
        let (now, new) = (self.places(), new.places());
        for (what, r) in &new {
            match now.get(what) {
                None => return fault("as before", format!("{what} is gone\n{}", self.tree())),
                Some(n) if (n.min - r.min).abs().max_elem() > 0.6 || (n.max - r.max).abs().max_elem() > 0.6 => {
                    return fault("as before", format!("{what} is at {n:?}, a new one at {r:?}"));
                }
                Some(_) => {}
            }
        }
        if let Some(more) = now.keys().find(|k| !new.contains_key(*k)) {
            return fault("as before", format!("{more} is still there\n{}", self.tree()));
        }
        Ok(())
    }
}

fn pressed(key: Key, modifiers: Modifiers, down: bool) -> Event {
    Event::Key { key, physical_key: None, pressed: down, repeat: false, modifiers }
}

// --- Random input -----------------------------------------------------------------------------

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn roll(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 16
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.roll() % n.max(1) as u64) as usize
    }
    pub fn one<T: Clone>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())].clone()
    }
}

/// Something to do next, seeing what is there now.
fn next_step(r: &Run, rng: &mut Rng) -> Step {
    let seen: Vec<Seen> = r.seen().into_iter().filter(|s| !s.actions.is_empty()).collect();
    if seen.is_empty() {
        return Step::Press(Key::Escape, Modifiers::NONE);
    }
    // What opened last is at the end of the tree, and used more.
    let from = if rng.below(2) == 0 { 0 } else { seen.len() * 2 / 3 };
    let target = seen[from + rng.below(seen.len() - from)].clone();
    let at = target.at.clone();
    let part = rng.below(PARTS.len());
    let parts: Vec<usize> = r.h.state().page.iter().chain(&r.h.state().dialog).copied().collect();
    let part = if rng.below(8) == 0 { part } else { rng.one(&parts) };
    match rng.below(100) {
        0..=21 => Step::Click(at),
        22..=24 => Step::Quick(at),
        25..=27 => Step::RightClick(at),
        28..=30 => Step::Down(at),
        31..=33 => Step::Release,
        34..=38 => Step::Over(at),
        39 => Step::Move(rng.below(SIZE.x as usize) as i32, rng.below(SIZE.y as usize) as i32),
        40 => Step::Gone,
        41..=42 => Step::Wheel(at, rng.below(7) as i32 - 3),
        43..=45 => Step::Tap(at),
        46 => Step::LongPress(at),
        47..=65 => {
            let keys = [
                (Key::Tab, 6),
                (Key::Enter, 5),
                (Key::Space, 3),
                (Key::Escape, 4),
                (Key::ArrowDown, 5),
                (Key::ArrowUp, 2),
                (Key::ArrowLeft, 2),
                (Key::ArrowRight, 2),
                (Key::Home, 1),
                (Key::End, 1),
                (Key::PageDown, 1),
                (Key::PageUp, 1),
                (Key::Delete, 1),
                (Key::Backspace, 1),
                (Key::F2, 1),
                (Key::F6, 1),
                (Key::F10, 1),
            ];
            let all: Vec<Key> = keys.iter().flat_map(|(k, n)| std::iter::repeat_n(*k, *n)).collect();
            let key = rng.one(&all);
            let shift = matches!(key, Key::F10) || rng.below(6) == 0;
            Step::Press(key, if shift { Modifiers::SHIFT } else { Modifiers::NONE })
        }
        66 => Step::Hold(rng.one(&[Key::ArrowDown, Key::Space, Key::Enter, Key::Tab])),
        67..=70 => Step::Text(rng.one(&["a", "b", "e", " ", "1", "9", "xyz"])),
        71 => Step::Compose(rng.one(&["e", ""])),
        72 => Step::Commit("é"),
        73..=80 => Step::Ask(at, rng.one(&target.actions)),
        81 => Step::Window(rng.below(2) == 0),
        82 => Step::Size(rng.one(&[560, 320, 900]), rng.one(&[480, 260, 700])),
        83 => Step::Scale(rng.one(&[1.0, 1.5, 2.0])),
        84 => Step::Wait(rng.one(&[5, 40, 80])),
        85..=87 => Step::Part(part),
        88..=89 => Step::Off(part),
        90 => Step::Push(rng.one(&[0, 30, 200])),
        91 => rng.one(&[Step::Reverse, Step::Twice, Step::Rtl]),
        92 => Step::Settings(rng.below(3) > 0),
        93 => Step::Palette(rng.below(3) > 0),
        94 => Step::Alert(rng.one(&[PAGE, SETTINGS]), rng.below(3) > 0),
        95 => Step::Tell,
        96 => Step::CloseAll,
        97 => Step::Fresh(rng.below(3)),
        _ => Step::Hurry,
    }
}

thread_local! {
    static QUIET: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Run it; a panic in it is a fault too, and says nothing.
fn guarded(run: impl FnOnce() -> Checked) -> Checked {
    static HOOK: std::sync::Once = std::sync::Once::new();
    HOOK.call_once(|| {
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let caught = QUIET.with_borrow_mut(|q| q.as_mut().map(|q| *q = info.to_string()).is_some());
            if !caught {
                before(info);
            }
        }));
    });
    QUIET.set(Some(String::new()));
    let done = catch_unwind(AssertUnwindSafe(run));
    let said = QUIET.take().unwrap_or_default();
    done.unwrap_or_else(|_| fault("panic", said))
}

/// Play these steps.
pub fn play(setup: &Setup, steps: &[Step]) -> Checked {
    guarded(|| {
        let mut r = Run::new(setup)?;
        let mut hurry = false;
        for step in steps {
            if *step == Step::Hurry {
                hurry = true;
                continue;
            }
            r.step(step, std::mem::take(&mut hurry))?;
        }
        r.end(setup)
    })
}

/// Random input from `seed`: how many frames it was, or the steps up to the fault.
pub fn storm(seed: u64, steps: usize) -> Result<usize, (Setup, Vec<Step>, Fault)> {
    let mut rng = Rng::new(seed);
    let setup = Setup::random(&mut rng);
    let (mut log, mut frames) = (Vec::new(), 0);
    let done = guarded(|| {
        let mut r = Run::new(&setup)?;
        let mut hurry = false;
        for _ in 0..steps {
            let step = next_step(&r, &mut rng);
            log.push(step.clone());
            if step == Step::Hurry {
                hurry = true;
                continue;
            }
            r.step(&step, std::mem::take(&mut hurry))?;
        }
        frames = r.frames;
        r.end(&setup)
    });
    match done {
        Ok(()) => Ok(frames),
        Err(f) => Err((setup, log, f)),
    }
}

/// Fewer steps and parts that break the same rule.
pub fn shrink(setup: &Setup, steps: &[Step], fault: &Fault) -> (Setup, Vec<Step>, Fault) {
    let (mut setup, mut steps, mut found) = (setup.clone(), steps.to_vec(), fault.clone());
    let mut tries = 0;
    let mut same = |setup: &Setup, steps: &[Step]| {
        tries += 1;
        play(setup, steps).err().filter(|f| f.rule == fault.rule && tries < 600)
    };
    let mut size = steps.len().div_ceil(2);
    loop {
        let mut i = 0;
        let mut less = false;
        while i < steps.len() {
            let mut fewer = steps.clone();
            fewer.drain(i..(i + size).min(steps.len()));
            if let Some(f) = same(&setup, &fewer) {
                (steps, found, less) = (fewer, f, true);
            } else {
                i += size;
            }
        }
        if size == 1 && !less {
            break;
        }
        size = (size / 2).max(1);
    }
    for i in (0..setup.page.len()).rev() {
        let mut fewer = setup.clone();
        fewer.page.remove(i);
        if let Some(f) = same(&fewer, &steps) {
            (setup, found) = (fewer, f);
        }
    }
    for i in (0..setup.dialog.len()).rev() {
        let mut fewer = setup.clone();
        fewer.dialog.remove(i);
        if let Some(f) = same(&fewer, &steps) {
            (setup, found) = (fewer, f);
        }
    }
    if setup.seconds > 0.0 {
        let faster = Setup { seconds: 0.0, ..setup.clone() };
        if let Some(f) = same(&faster, &steps) {
            (setup, found) = (faster, f);
        }
    }
    (setup, steps, found)
}

/// The steps as code to put into a test.
pub fn code(setup: &Setup, steps: &[Step]) -> String {
    let names = |parts: &[usize]| parts.iter().map(|p| format!("{:?}", PARTS[*p])).collect::<Vec<_>>().join(", ");
    let mut out = format!("Setup::new(&[{}], &[{}]) seconds {}\n", names(&setup.page), names(&setup.dialog), setup.seconds);
    for s in steps {
        let line = match s {
            Step::Press(key, m) => format!("Press(Key::{key:?}, Modifiers::{})", if m.shift { "SHIFT" } else { "NONE" }),
            Step::Hold(key) => format!("Hold(Key::{key:?})"),
            Step::Ask(at, action) => format!("Ask({at:?}, Action::{action:?})"),
            other => format!("{other:?}"),
        };
        out += &format!("    {},\n", line.replace("At(", "at("));
    }
    out
}
