//! What the parts for the platforms share: talking to the app, waiting for it, and making the checks one after another.

use std::cell::{Cell, RefCell};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::report::{judge, Row, Verdict, CHECKS};
use crate::{Log, Shared};

pub type R<T> = Result<T, String>;

/// Wait up to 5 s for `f` to give `Ok`, repainting so AccessKit sends tree updates.
pub fn poll<T>(ctx: &egui::Context, f: impl FnMut() -> R<T>) -> R<T> {
    poll_while(ctx, Duration::from_secs(5), || true, f)
}

/// [`poll`], given up as soon as `worth_it` says no.
pub fn poll_while<T>(ctx: &egui::Context, limit: Duration, worth_it: impl Fn() -> bool, mut f: impl FnMut() -> R<T>) -> R<T> {
    let start = Instant::now();
    loop {
        match f() {
            Ok(v) => return Ok(v),
            Err(err) if start.elapsed() > limit || !worth_it() => return Err(err),
            Err(_) => {
                ctx.request_repaint();
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

/// The app as the probe's thread sees it, and the checks made on it.
pub struct Page {
    pub ctx: egui::Context,
    pub shared: Arc<Mutex<Shared>>,
    pub log: Log,
    /// Where the focus should have been, in this check, while the window wasn't in front.
    pub unseen: RefCell<Vec<String>>,
    /// How often the window had lost the focus when the last check ended.
    blurs: Cell<usize>,
}

impl Page {
    pub fn new(ctx: &egui::Context, shared: &Arc<Mutex<Shared>>, log: &Log) -> Self {
        Self { ctx: ctx.clone(), shared: shared.clone(), log: log.clone(), unseen: RefCell::default(), blurs: Cell::default() }
    }

    pub fn state(&self) -> Shared {
        self.shared.lock().unwrap().clone()
    }

    pub fn wait_state(&self, what: &str, f: impl Fn(&Shared) -> bool) -> R<()> {
        poll(&self.ctx, || if f(&self.state()) { Ok(()) } else { Err(format!("the app never saw: {what}")) })
    }

    /// The app receives this key, as if it was pressed: no accessibility API here can send one to a window of its own.
    ///
    /// Not in the first frame after something got the focus: egui moves the focus with an arrow key then, whatever the widget
    /// wants with it (0099). The probe is that fast, a person isn't.
    pub fn press(&self, modifiers: egui::Modifiers, key: egui::Key) -> R<()> {
        let frame = self.ctx.cumulative_frame_nr();
        poll(&self.ctx, || if self.ctx.cumulative_frame_nr() >= frame + 2 { Ok(()) } else { Err("the window isn't drawn any more".into()) })?;
        self.shared.lock().unwrap().press = Some((modifiers, key));
        self.wait_state(&format!("the key {key:?}"), |s| s.press.is_none())
    }

    /// Check 0: whether the window could be found through `api`. Without it nothing is known about any component.
    pub fn connected(&self, api: &str, found: R<String>) {
        let what = format!("connect to the window through {api}");
        match found {
            Ok(how) => self.add(CHECKS[0], what, Verdict::Passed, how),
            Err(why) => self.add(CHECKS[0], what, Verdict::Unchecked, why),
        }
        self.blurs.set(self.state().blurs);
    }

    /// Add a check that was just made, with what it found. `in_front` says which window has the focus now.
    pub fn check(&self, id: &'static str, what: &str, found: R<String>, in_front: impl Fn() -> String) {
        let unseen = std::mem::take(&mut *self.unseen.borrow_mut());
        let now = self.state().blurs;
        let lost = self.blurs.replace(now) != now;
        let failed = found.is_err();
        let (verdict, mut detail) = judge(found, &unseen, lost);
        if verdict == Verdict::Unchecked {
            detail = format!("{detail}. In front: {}", in_front());
        }
        self.add(id, what.into(), verdict, detail);
        if failed {
            // What it left open is no reason for the next ones to fail.
            self.shared.lock().unwrap().escapes = 4;
            let _ = poll(&self.ctx, || if self.state().escapes == 0 { Ok(()) } else { Err(String::new()) });
            std::thread::sleep(Duration::from_millis(300));
        }
    }

    fn add(&self, id: &'static str, what: String, verdict: Verdict, detail: String) {
        eprintln!("{:?} {id}: {}", verdict, if verdict == Verdict::Passed { &what } else { &detail });
        let report = self.log.change(|r| r.rows.push(Row { id, what, verdict, detail }));
        self.shared.lock().unwrap().checked = report.rows.len();
    }
}

/// P36, from the rectangles (left, top, right, bottom) of the field, its list, the wide option and the window.
pub fn wide([field, list, option, window]: [[i32; 4]; 4]) -> R<String> {
    let width = |r: [i32; 4]| r[2] - r[0];
    let inside = |a: [i32; 4], b: [i32; 4]| a[0] >= b[0] - 1 && a[1] >= b[1] - 1 && a[2] <= b[2] + 1 && a[3] <= b[3] + 1;
    let seen = format!("field {} wide, list {}, option {}", width(field), width(list), width(option));
    if width(option) > 2 * width(field) && inside(option, list) && inside(list, window) {
        Ok(format!("{seen}; the option is inside the list, the list inside the window"))
    } else {
        Err(format!("{seen}; field {field:?}, list {list:?}, option {option:?}, window {window:?} (left, top, right, bottom)"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_option_has_to_be_wide_and_inside() {
        let (field, window) = ([100, 100, 200, 120], [0, 0, 640, 480]);
        let judged = |list, option| wide([field, list, option, window]).is_ok();
        assert!(judged([100, 124, 500, 170], [104, 146, 496, 168]));
        assert!(!judged([100, 124, 200, 170], [104, 146, 196, 168]), "cut off");
        assert!(!judged([100, 124, 200, 170], [104, 146, 496, 168]), "it sticks out of the list");
        assert!(!judged([300, 124, 700, 170], [304, 146, 696, 168]), "the list sticks out of the window");
    }
}
