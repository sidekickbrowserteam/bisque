//! The toast queue: short messages that appear, wait, and leave on their own (React Aria
//! `ToastQueue` / `useToast`, Radix Toast, Base UI Toast).
//!
//! - **Order:** the newest toast is first. Only the first `max_visible` are shown; the rest
//!   wait their turn and show as earlier ones close.
//! - **Timers** run only while a toast is shown, so a queued toast gets its full time.
//! - **Pausing:** while the pointer is over the toasts, focus is in them, or the window is in
//!   the background, every timer stops; on resume each continues with the time it had left
//!   (WCAG 2.2.1).
//! - **A minimum time:** a timed toast stays at least [`MIN_TIMEOUT`] seconds (React Aria
//!   enforces 5 s, so there is time to read it). Toasts without a timeout stay until closed;
//!   use that for toasts with actions (React Aria's advice).
//!
//! Pure: the caller gives the time.

/// The shortest time a timed toast stays (React Aria: 5 s).
pub const MIN_TIMEOUT: f64 = 5.0;
/// The default time (React Aria, Radix and Base UI: 5 s).
pub const DEFAULT_TIMEOUT: f64 = 5.0;

/// One toast.
#[derive(Clone, Debug, PartialEq)]
pub struct Toast<T> {
    /// Its key (unique in the queue, never reused).
    pub key: u64,
    /// What the app put in it.
    pub content: T,
    /// Seconds it stays once shown (`None`: until closed).
    pub timeout: Option<f64>,
    /// Seconds left while its timer is stopped (`None` before it was first shown).
    remaining: Option<f64>,
    /// When its timer was started, while it runs.
    running_since: Option<f64>,
}

impl<T> Toast<T> {
    /// Seconds left at `now` (`None` for a toast without a timeout or not shown yet).
    pub fn remaining(&self, now: f64) -> Option<f64> {
        let left = self.remaining?;
        Some(match self.running_since {
            Some(t) => (left - (now - t)).max(0.0),
            None => left,
        })
    }

    fn start(&mut self, now: f64) {
        if self.timeout.is_none() || self.running_since.is_some() {
            return;
        }
        if self.remaining.is_none() {
            self.remaining = self.timeout;
        }
        self.running_since = Some(now);
    }

    fn stop(&mut self, now: f64) {
        if self.running_since.is_some() {
            self.remaining = self.remaining(now);
            self.running_since = None;
        }
    }

    fn deadline(&self) -> Option<f64> {
        Some(self.running_since? + self.remaining?)
    }
}

fn time(timeout: Option<f64>) -> Option<f64> {
    timeout.map(|t| if t.is_nan() { DEFAULT_TIMEOUT } else { t.max(MIN_TIMEOUT) })
}

/// The queue. See the module docs.
#[derive(Clone, Debug)]
pub struct ToastQueue<T> {
    toasts: Vec<Toast<T>>,
    next_key: u64,
    max_visible: usize,
    paused: bool,
}

impl<T> Default for ToastQueue<T> {
    fn default() -> Self {
        Self::new(5)
    }
}

impl<T> ToastQueue<T> {
    /// A queue showing at most `max_visible` toasts at once (at least 1).
    pub fn new(max_visible: usize) -> Self {
        Self { toasts: Vec::new(), next_key: 0, max_visible: max_visible.max(1), paused: false }
    }

    /// Add a toast at `now`, staying `timeout` seconds once shown (at least [`MIN_TIMEOUT`];
    /// `None`: until closed). Returns its key.
    pub fn add(&mut self, content: T, timeout: Option<f64>, now: f64) -> u64 {
        let key = self.next_key;
        self.next_key += 1;
        self.toasts.insert(0, Toast { key, content, timeout: time(timeout), remaining: None, running_since: None });
        self.sync(now);
        key
    }

    /// Close a toast (shown or waiting). Returns whether it was there.
    pub fn close(&mut self, key: u64, now: f64) -> bool {
        let before = self.toasts.len();
        self.toasts.retain(|t| t.key != key);
        let closed = self.toasts.len() != before;
        if closed {
            self.sync(now);
        }
        closed
    }

    /// Put `content` in a toast and start its time again, with this `timeout` (as for
    /// [`add`](Self::add)). It keeps its place. Returns whether it was there.
    pub fn update(&mut self, key: u64, content: T, timeout: Option<f64>, now: f64) -> bool {
        let Some(t) = self.toasts.iter_mut().find(|t| t.key == key) else { return false };
        *t = Toast { key, content, timeout: time(timeout), remaining: None, running_since: None };
        self.sync(now);
        true
    }

    /// Show at most `max_visible` at once from now on (at least 1).
    pub fn set_max_visible(&mut self, max_visible: usize, now: f64) {
        self.max_visible = max_visible.max(1);
        self.sync(now);
    }

    /// Close every toast.
    pub fn clear(&mut self) {
        self.toasts.clear();
    }

    /// Stop or restart every timer (pointer over the toasts, focus in them, the window in the
    /// background).
    pub fn set_paused(&mut self, paused: bool, now: f64) {
        if self.paused != paused {
            self.paused = paused;
            self.sync(now);
        }
    }

    /// Paused now?
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Close the toasts whose time is up at `now`; returns their keys (oldest deadline first).
    pub fn tick(&mut self, now: f64) -> Vec<u64> {
        let mut expired = Vec::new();
        loop {
            // One at a time: closing one shows a waiting one, whose timer starts now.
            let due = self
                .visible()
                .iter()
                .filter(|t| t.deadline().is_some_and(|d| d <= now))
                .min_by(|a, b| a.deadline().partial_cmp(&b.deadline()).unwrap_or(std::cmp::Ordering::Equal))
                .map(|t| t.key);
            let Some(key) = due else { break };
            self.close(key, now);
            expired.push(key);
        }
        expired
    }

    /// The toasts shown, newest first.
    pub fn visible(&self) -> &[Toast<T>] {
        &self.toasts[..self.toasts.len().min(self.max_visible)]
    }

    /// Every toast, shown and waiting, newest first.
    pub fn all(&self) -> &[Toast<T>] {
        &self.toasts
    }

    /// When the next shown toast's time is up (repaint then).
    pub fn next_deadline(&self) -> Option<f64> {
        self.visible().iter().filter_map(Toast::deadline).reduce(f64::min)
    }

    /// Number of toasts, shown and waiting.
    pub fn len(&self) -> usize {
        self.toasts.len()
    }

    /// No toasts?
    pub fn is_empty(&self) -> bool {
        self.toasts.is_empty()
    }

    fn sync(&mut self, now: f64) {
        let (visible, paused) = (self.max_visible, self.paused);
        for (i, t) in self.toasts.iter_mut().enumerate() {
            if i < visible && !paused {
                t.start(now);
            } else {
                // Paused, or pushed back into the queue by a newer toast: keep what it had left.
                t.stop(now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_first_and_only_max_visible_shown() {
        let mut q = ToastQueue::new(2);
        let a = q.add("a", Some(5.0), 0.0);
        let b = q.add("b", Some(5.0), 0.0);
        let c = q.add("c", Some(5.0), 0.0);
        assert_eq!(q.visible().iter().map(|t| t.key).collect::<Vec<_>>(), [c, b]);
        assert_eq!(q.all().iter().map(|t| t.key).collect::<Vec<_>>(), [c, b, a]);
        assert!(q.close(c, 1.0));
        assert_eq!(q.visible().iter().map(|t| t.key).collect::<Vec<_>>(), [b, a]);
        assert!(!q.close(c, 1.0), "already closed");
    }

    #[test]
    fn a_timed_toast_closes_after_its_time_and_not_before() {
        let mut q = ToastQueue::new(5);
        let a = q.add("a", Some(6.0), 10.0);
        assert!(q.tick(15.999).is_empty());
        assert_eq!(q.next_deadline(), Some(16.0));
        assert_eq!(q.tick(16.0), [a]);
        assert!(q.is_empty());
    }

    #[test]
    fn the_timeout_is_at_least_five_seconds_and_none_stays() {
        let mut q = ToastQueue::new(5);
        q.add("short", Some(1.0), 0.0);
        q.add("nan", Some(f64::NAN), 0.0);
        q.add("negative", Some(-3.0), 0.0);
        let stay = q.add("stay", None, 0.0);
        assert!(q.tick(4.99).is_empty());
        assert_eq!(q.tick(5.0).len(), 3);
        assert!(q.tick(1e9).is_empty());
        assert_eq!(q.all()[0].key, stay);
        assert_eq!(q.next_deadline(), None);
    }

    #[test]
    fn pausing_keeps_the_time_left() {
        let mut q = ToastQueue::new(5);
        let a = q.add("a", Some(5.0), 0.0);
        q.set_paused(true, 2.0);
        assert_eq!(q.all()[0].remaining(100.0), Some(3.0));
        assert!(q.tick(100.0).is_empty(), "nothing closes while paused");
        assert_eq!(q.next_deadline(), None);
        q.set_paused(false, 100.0);
        assert!(q.tick(102.9).is_empty());
        assert_eq!(q.tick(103.0), [a]);
    }

    #[test]
    fn a_waiting_toast_gets_its_full_time_once_shown() {
        let mut q = ToastQueue::new(1);
        let a = q.add("a", Some(5.0), 0.0);
        let b = q.add("b", Some(5.0), 1.0);
        // b is shown at 1; a went back to the queue with 4 s left.
        assert_eq!(q.all()[1].remaining(50.0), Some(4.0));
        assert_eq!(q.tick(6.0), [b]);
        // a is shown again at 6 and has its 4 s left.
        assert!(q.tick(9.9).is_empty());
        assert_eq!(q.tick(10.0), [a]);
        // A toast never shown waits with its whole time.
        let mut q = ToastQueue::new(1);
        q.add("x", Some(5.0), 0.0);
        q.add("y", Some(7.0), 0.0);
        q.close(q.visible()[0].key, 30.0);
        assert_eq!(q.next_deadline(), Some(35.0));
    }

    #[test]
    fn one_tick_closes_everything_due_in_order_and_starts_the_next() {
        let mut q = ToastQueue::new(1);
        let a = q.add("a", Some(5.0), 0.0);
        let b = q.add("b", Some(5.0), 0.0);
        // b runs 0..5; a was pushed back at once (5 s left) and runs 5..10.
        assert_eq!(q.tick(5.0), [b]);
        assert_eq!(q.next_deadline(), Some(10.0));
        assert_eq!(q.tick(10.0), [a]);
        // A late tick (no frames for a while): the next toast starts when it is actually
        // shown, at the tick, so it isn't closed unseen.
        let mut q = ToastQueue::new(1);
        q.add("a", Some(5.0), 0.0);
        let d = q.add("d", Some(5.0), 0.0);
        assert_eq!(q.tick(100.0), [d]);
        assert_eq!(q.next_deadline(), Some(105.0));
    }

    #[test]
    fn max_visible_is_at_least_one() {
        let mut q = ToastQueue::new(0);
        q.add(1, None, 0.0);
        assert_eq!(q.visible().len(), 1);
    }
}
