//! The user-event driver: what a person does, one call each, with every frame settled,
//! linted and listened to (PLAN §6.2 item 1; Testing Library's `user-event` for egui).
//!
//! ```ignore
//! let mut u = User::new(Harness::new_ui_state(app, State::default()));
//! u.tab();
//! u.click("Open dialog");
//! assert_eq!(u.focused().as_deref(), Some("First"));
//! assert_eq!(u.spoken(), ["Settings, dialog", "First, button"]);
//! u.key(Key::Escape);
//! ```
//!
//! - **Settling:** each call delivers its events and runs frames until egui is idle (or the
//!   harness's step limit is reached, for animations), so a test never has to know how many
//!   frames a widget needs.
//! - **Linting:** after every call the tree is linted ([`Lint::default`] unless
//!   [`User::lint`] says otherwise) and a problem fails the test at the step that caused it.
//! - **Listening:** a [`VirtualSr`] observes every call; [`User::spoken`] returns what it said.
//! - **Targets:** controls are found by their accessible name, the way a user or a screen
//!   reader finds them. A name that matches more than one control fails with the candidates.
//! - **The harness is still there:** `User` derefs to the `Harness`, for state and queries.

use std::ops::{Deref, DerefMut};

use egui::accesskit::{Action, ActionData, ActionRequest, Role};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

use crate::lint::Lint;
use crate::sr::VirtualSr;

/// A harness driven like a user. See the [module docs](self).
pub struct User<'a, S = ()> {
    h: Harness<'a, S>,
    lint: Option<Lint>,
    sr: VirtualSr,
    browser: bool,
}

impl<'a, S> Deref for User<'a, S> {
    type Target = Harness<'a, S>;
    fn deref(&self) -> &Self::Target {
        &self.h
    }
}

impl<S> DerefMut for User<'_, S> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.h
    }
}

impl<'a, S> User<'a, S> {
    /// Take over `harness` and settle its first frames.
    #[track_caller]
    pub fn new(harness: Harness<'a, S>) -> Self {
        let mut u = Self { h: harness, lint: Some(Lint::default()), sr: VirtualSr::new(), browser: false };
        u.settle();
        u
    }

    /// Take over `harness` without linting (for tests of broken trees).
    pub fn new_unchecked(harness: Harness<'a, S>) -> Self {
        let mut u = Self { h: harness, lint: None, sr: VirtualSr::new(), browser: false };
        u.settle();
        u
    }

    /// Lint with this configuration after every call.
    pub fn lint(mut self, lint: Lint) -> Self {
        self.lint = Some(lint);
        self
    }

    /// Don't lint (for tests of broken trees).
    pub fn unchecked(mut self) -> Self {
        self.lint = None;
        self
    }

    /// From now on fingers come as eframe tells of them in a browser with `bisque-web`: the press before the finger, in one
    /// frame, and let go twice, first while the finger is still down. egui knows of the touch screen: else the first swipe
    /// would do nothing.
    #[track_caller]
    pub fn in_a_browser(&mut self) {
        self.browser = true;
        self.touch_cancel(Pos2::ZERO);
    }

    /// The harness itself.
    pub fn harness(&mut self) -> &mut Harness<'a, S> {
        &mut self.h
    }

    /// The screen reader listening to this harness.
    pub fn sr(&self) -> &VirtualSr {
        &self.sr
    }

    /// What the screen reader said since the last call.
    pub fn spoken(&mut self) -> Vec<String> {
        self.sr.take()
    }

    fn check(&mut self) {
        let root = self.h.root();
        let node = root.accesskit_node();
        if let Some(lint) = &self.lint {
            lint.assert(&node);
        }
        self.sr.observe(&node);
    }

    /// Run frames until idle, linting and listening after **every** frame, not only the last:
    /// a screen reader's adapter reads each update, and AccessKit panics on some invalid
    /// trees (0014). Idle is kittest's rule: no immediate repaint and no extra pass asked for.
    /// Bounded at [`User::MAX_FRAMES`] (animations keep asking).
    #[track_caller]
    pub fn settle(&mut self) {
        for _ in 0..Self::MAX_FRAMES {
            self.h.step();
            self.check();
            let out = self.h.output();
            let wants_repaint = out.viewport_output.get(&egui::ViewportId::ROOT).is_some_and(|v| v.repaint_delay.is_zero());
            let multipass = out.platform_output.num_completed_passes > 1;
            if !wants_repaint && !multipass {
                break;
            }
        }
    }

    /// The most frames one [`settle`](Self::settle) runs.
    pub const MAX_FRAMES: usize = 8;

    /// Exactly `n` frames, each linted and listened to (for animations and timers).
    #[track_caller]
    pub fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.h.step();
            self.check();
        }
    }

    // --- finding things ---------------------------------------------------------------------

    /// The label of the widget with keyboard focus.
    pub fn focused(&self) -> Option<String> {
        let id = self.h.ctx.memory(|m| m.focused())?.accesskit_id();
        self.h.query_by(|n| n.locate().0 == id).and_then(|n| n.accesskit_node().label())
    }

    /// The role of the widget with keyboard focus.
    pub fn focused_role(&self) -> Option<Role> {
        let id = self.h.ctx.memory(|m| m.focused())?.accesskit_id();
        self.h.query_by(|n| n.locate().0 == id).map(|n| n.accesskit_node().role())
    }

    /// Whether an exposed node has this name.
    pub fn exists(&self, name: &str) -> bool {
        self.h.query_all(egui_kittest::kittest::By::new().label(name).include_labels()).any(|n| !n.accesskit_node().data().is_hidden())
    }

    /// The control named `name`: the one exposed node with that name that can be clicked or
    /// focused, or else the one exposed node with that name.
    #[track_caller]
    pub fn find<'s>(&'s self, name: &'s str) -> egui_kittest::Node<'s> {
        // `include_labels`: by default kittest leaves out nodes that label another node, and a
        // trigger labels its panel (a tab its tab panel), so it would find the panel instead.
        let matched: Vec<_> =
            self.h.query_all(egui_kittest::kittest::By::new().label(name).include_labels()).filter(|n| !is_hidden(n.accesskit_node())).collect();
        // A control's own text (a label inside a button) is not a second candidate. Only a
        // control swallows what's inside it: a slider inside a group of the same name stays.
        let ids: Vec<_> = matched
            .iter()
            .filter(|n| {
                let d = n.accesskit_node();
                // A disabled control has no actions, but its text is still its own.
                let disabled_control = d.is_disabled() && !is_container(d.role()) && d.role() != Role::Label;
                d.data().supports_action(Action::Click) || d.data().supports_action(Action::Focus) || disabled_control
            })
            .map(|n| n.accesskit_node().locate().0)
            .collect();
        let inside_a_match = |n: &egui_kittest::Node<'_>| {
            let mut p = n.accesskit_node().parent();
            while let Some(a) = p {
                if ids.contains(&a.locate().0) {
                    return true;
                }
                p = a.parent();
            }
            false
        };
        let all: Vec<_> = matched.into_iter().filter(|n| !inside_a_match(n)).collect();
        let interactive: Vec<usize> = (0..all.len())
            .filter(|&i| {
                let d = all[i].accesskit_node();
                d.data().supports_action(Action::Click) || d.data().supports_action(Action::Focus)
            })
            .collect();
        // A control beats a region it labels: a tab and its focusable tab panel share a name.
        // Text that can be selected takes clicks too (egui), but is no control: a page's heading.
        let takes_clicks = |i: &usize| {
            let n = all[*i].accesskit_node();
            n.data().supports_action(Action::Click) && n.role() != Role::Label
        };
        let clickable: Vec<usize> = interactive.iter().copied().filter(takes_clicks).collect();
        // A disabled control has no actions: then a control beats a container of the same name
        // (a disabled slider in its group).
        let container = |i: usize| is_container(all[i].accesskit_node().role());
        let controls: Vec<usize> = (0..all.len()).filter(|&i| !container(i)).collect();
        let pick = match (clickable.len(), interactive.len(), all.len()) {
            (1, _, _) => clickable[0],
            (_, 1, _) => interactive[0],
            (_, 0, _) if controls.len() == 1 => controls[0],
            (_, 0, 1) => 0,
            _ => {
                let list: Vec<String> = all.iter().map(|n| crate::describe(&n.accesskit_node())).collect();
                panic!(
                    "{} nodes are named {name:?}{}:\n  {}\n\ntree:\n{}",
                    all.len(),
                    if all.is_empty() { "" } else { " (expected one control)" },
                    list.join("\n  "),
                    crate::tree(&self.h.root().accesskit_node())
                )
            }
        };
        all.into_iter().nth(pick).unwrap()
    }

    /// Where the control named `name` is.
    #[track_caller]
    pub fn rect(&self, name: &str) -> Rect {
        self.find(name).rect()
    }

    // --- keyboard -----------------------------------------------------------------------------

    /// Press and release `key`.
    #[track_caller]
    pub fn key(&mut self, key: Key) {
        self.h.key_press(key);
        self.settle();
    }

    /// Press and release `key` with `modifiers` held.
    #[track_caller]
    pub fn chord(&mut self, modifiers: Modifiers, key: Key) {
        self.h.key_press_modifiers(modifiers, key);
        self.settle();
    }

    #[track_caller]
    pub fn tab(&mut self) {
        self.key(Key::Tab);
    }

    #[track_caller]
    pub fn shift_tab(&mut self) {
        self.chord(Modifiers::SHIFT, Key::Tab);
    }

    /// Tab until `name` has focus (at most `limit` presses), from wherever focus is.
    #[track_caller]
    pub fn tab_to(&mut self, name: &str) {
        for _ in 0..64 {
            if self.focused().as_deref() == Some(name) {
                return;
            }
            self.tab();
        }
        panic!("couldn't Tab to {name:?}; focus is on {:?}", self.focused());
    }

    /// Press `key` down and keep it held (with the platform's key repeat if `repeats > 0`,
    /// one repeat per frame), without releasing it.
    #[track_caller]
    pub fn hold(&mut self, key: Key, repeats: usize) {
        self.h.key_down(key);
        self.settle();
        for _ in 0..repeats {
            self.h.event(Event::Key { key, physical_key: None, pressed: true, repeat: true, modifiers: Modifiers::NONE });
            self.settle();
        }
    }

    /// Release a held key.
    #[track_caller]
    pub fn let_go(&mut self, key: Key) {
        self.h.key_up(key);
        self.settle();
    }

    /// Type text into whatever has focus, in one frame (as a fast typist or a paste does).
    #[track_caller]
    pub fn type_text(&mut self, text: &str) {
        self.h.event(Event::Text(text.to_owned()));
        self.settle();
    }

    /// Type text one character per frame.
    #[track_caller]
    pub fn type_slowly(&mut self, text: &str) {
        for c in text.chars() {
            self.type_text(&c.to_string());
        }
    }

    // --- pointer ------------------------------------------------------------------------------

    fn button_event(&mut self, pos: Pos2, button: PointerButton, pressed: bool) {
        self.h.event(Event::PointerMoved(pos));
        self.h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
    }

    /// Move the pointer over `pos`.
    #[track_caller]
    pub fn hover_at(&mut self, pos: Pos2) {
        self.h.event(Event::PointerMoved(pos));
        self.settle();
    }

    /// Move the pointer over the control named `name`.
    #[track_caller]
    pub fn hover(&mut self, name: &str) {
        let at = self.rect(name).center();
        self.hover_at(at);
    }

    /// The pointer left the window.
    #[track_caller]
    pub fn pointer_gone(&mut self) {
        self.h.event(Event::PointerGone);
        self.settle();
    }

    /// Press `button` at `pos`, and settle (the release is a separate call).
    #[track_caller]
    pub fn press_at(&mut self, pos: Pos2, button: PointerButton) {
        self.button_event(pos, button, true);
        self.settle();
    }

    /// Deliver `events` together in one frame, as a slow app gets them, and settle. (Queued on the
    /// harness each event gets a frame of its own.)
    #[track_caller]
    pub fn one_frame(&mut self, events: impl IntoIterator<Item = Event>) {
        self.h.input_mut().events.extend(events);
        self.h.step();
        self.settle();
    }

    /// Release `button` at `pos`, and settle.
    #[track_caller]
    pub fn release_at(&mut self, pos: Pos2, button: PointerButton) {
        self.button_event(pos, button, false);
        self.settle();
    }

    /// A primary click at `pos`: press, a frame, release, a frame.
    #[track_caller]
    pub fn click_at(&mut self, pos: Pos2) {
        self.press_at(pos, PointerButton::Primary);
        self.release_at(pos, PointerButton::Primary);
    }

    /// Click the control named `name`, in its centre.
    #[track_caller]
    pub fn click(&mut self, name: &str) {
        let at = self.rect(name).center();
        self.click_at(at);
    }

    /// Right-click the control named `name`.
    #[track_caller]
    pub fn right_click(&mut self, name: &str) {
        let at = self.rect(name).center();
        self.press_at(at, PointerButton::Secondary);
        self.release_at(at, PointerButton::Secondary);
    }

    /// Press at `from`, move to `to` in `steps` frames, release there.
    #[track_caller]
    pub fn drag(&mut self, from: Pos2, to: Pos2, steps: usize) {
        self.press_at(from, PointerButton::Primary);
        let steps = steps.max(1);
        for i in 1..=steps {
            self.h.event(Event::PointerMoved(from + (to - from) * (i as f32 / steps as f32)));
            self.settle();
        }
        self.release_at(to, PointerButton::Primary);
    }

    /// Scroll the wheel over `pos` by `delta` points.
    #[track_caller]
    pub fn wheel_at(&mut self, pos: Pos2, delta: Vec2) {
        self.h.event(Event::PointerMoved(pos));
        self.h.event(Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta,
            modifiers: Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        });
        self.settle();
    }

    // --- touch --------------------------------------------------------------------------------

    fn touch(&mut self, pos: Pos2, phase: egui::TouchPhase) {
        self.h.event(Self::finger(pos, phase));
    }

    fn finger(pos: Pos2, phase: egui::TouchPhase) -> Event {
        Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(1), phase, pos, force: None }
    }

    fn primary(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    /// A finger touches down at `pos` (the platform also sends the pointer press).
    #[track_caller]
    pub fn touch_down(&mut self, pos: Pos2) {
        if self.browser {
            return self.one_frame([Self::primary(pos, true), Self::finger(pos, egui::TouchPhase::Start)]);
        }
        self.touch(pos, egui::TouchPhase::Start);
        self.button_event(pos, PointerButton::Primary, true);
        self.settle();
    }

    /// The finger moves to `pos` without lifting.
    #[track_caller]
    pub fn touch_move(&mut self, pos: Pos2) {
        if self.browser {
            return self.one_frame([Event::PointerMoved(pos), Self::finger(pos, egui::TouchPhase::Move)]);
        }
        self.touch(pos, egui::TouchPhase::Move);
        self.h.event(Event::PointerMoved(pos));
        self.settle();
    }

    /// The finger lifts at `pos`.
    #[track_caller]
    pub fn touch_up(&mut self, pos: Pos2) {
        if self.browser {
            self.one_frame([Self::primary(pos, false)]);
            return self.one_frame([Self::primary(pos, false), Event::PointerGone, Self::finger(pos, egui::TouchPhase::End)]);
        }
        self.touch(pos, egui::TouchPhase::End);
        self.button_event(pos, PointerButton::Primary, false);
        self.h.event(Event::PointerGone);
        self.settle();
    }

    /// The system takes the finger away at `pos`: a gesture of its own, a call.
    #[track_caller]
    pub fn touch_cancel(&mut self, pos: Pos2) {
        let gone = (!self.browser).then_some(Event::PointerGone);
        self.one_frame([Self::finger(pos, egui::TouchPhase::Cancel)].into_iter().chain(gone));
    }

    /// Tap at `pos`.
    #[track_caller]
    pub fn tap_at(&mut self, pos: Pos2) {
        self.touch_down(pos);
        self.touch_up(pos);
    }

    /// Tap the control named `name`.
    #[track_caller]
    pub fn tap(&mut self, name: &str) {
        let at = self.rect(name).center();
        self.tap_at(at);
    }

    // --- window -------------------------------------------------------------------------------

    /// The window loses focus (another app, Alt+Tab).
    #[track_caller]
    pub fn blur_window(&mut self) {
        self.h.event(Event::WindowFocused(false));
        self.settle();
    }

    /// The window gets focus back.
    #[track_caller]
    pub fn focus_window(&mut self) {
        self.h.event(Event::WindowFocused(true));
        self.settle();
    }

    // --- assistive technology -----------------------------------------------------------------

    /// An assistive technology asks the control named `name` to do `action` (a screen reader's
    /// "activate", a voice-control "click", a swipe to increment).
    #[track_caller]
    pub fn at(&mut self, name: &str, action: Action) {
        self.at_with(name, action, None);
    }

    /// [`at`](Self::at) with data (`SetValue`, `ScrollIntoView`...).
    #[track_caller]
    pub fn at_with(&mut self, name: &str, action: Action, data: Option<ActionData>) {
        let (target_node, target_tree) = self.find(name).accesskit_node().locate();
        self.h.event(Event::AccessKitActionRequest(ActionRequest { action, target_node, target_tree, data }));
        self.settle();
    }
}

fn is_container(role: Role) -> bool {
    matches!(role, Role::Group | Role::Region | Role::GenericContainer | Role::TabPanel | Role::Pane)
}

/// Hidden from assistive technologies, itself or by something around it.
fn is_hidden(node: egui_kittest::kittest::AccessKitNode<'_>) -> bool {
    let mut at = Some(node);
    while let Some(n) = at {
        if n.data().is_hidden() {
            return true;
        }
        at = n.parent();
    }
    false
}
