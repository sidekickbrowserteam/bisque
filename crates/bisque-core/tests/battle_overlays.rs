//! Property and model tests for the toast queue, the tooltip machine (0018) and menu focus (0020). Any number of
//! cases with `PROPTEST_CASES`.

use bisque_core::toast::{ToastQueue, MIN_TIMEOUT};
use bisque_core::tooltip::{Tooltip, TooltipChange, TooltipConfig, TooltipFrame};
use proptest::prelude::*;

fn cases() -> u32 {
    std::env::var("PROPTEST_CASES").ok().and_then(|v| v.parse().ok()).unwrap_or(2000)
}

#[derive(Clone, Debug)]
enum Op {
    Add(Option<f64>),
    Close(usize),
    Pause(bool),
    /// Quarter seconds, then a tick.
    Advance(u32),
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        3 => prop_oneof![Just(None), Just(Some(1.0)), Just(Some(5.0)), Just(Some(5.5)), Just(Some(7.25)), Just(Some(f64::NAN))].prop_map(Op::Add),
        1 => (0usize..8).prop_map(Op::Close),
        1 => any::<bool>().prop_map(Op::Pause),
        4 => (0u32..30).prop_map(Op::Advance),
    ]
}

/// The reference: each toast's shown, unpaused time so far.
#[derive(Clone, Debug)]
struct Model {
    key: u64,
    timeout: Option<f64>,
    ran: f64,
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(cases()))]

    /// Toasts close exactly when their shown, unpaused time reaches their timeout (at least 5 s),
    /// never earlier, and the queue shows at most `max` toasts, newest first.
    #[test]
    fn the_toast_queue_matches_a_simple_model(max in 1usize..4, ops in prop::collection::vec(op(), 1..80)) {
        let mut q = ToastQueue::new(max);
        let mut model: Vec<Model> = Vec::new();
        let (mut now, mut paused) = (0.0f64, false);
        for op in ops {
            match op {
                Op::Add(t) => {
                    let key = q.add((), t, now);
                    let timeout = t.map(|t| if t.is_nan() { 5.0 } else { t.max(MIN_TIMEOUT) });
                    model.insert(0, Model { key, timeout, ran: 0.0 });
                }
                Op::Close(i) => {
                    if let Some(m) = model.get(i) {
                        let key = m.key;
                        prop_assert!(q.close(key, now));
                        model.remove(i);
                    } else {
                        prop_assert!(!q.close(u64::MAX, now));
                    }
                }
                Op::Pause(p) => {
                    q.set_paused(p, now);
                    paused = p;
                }
                Op::Advance(quarters) => {
                    let dt = f64::from(quarters) * 0.25;
                    if !paused {
                        for m in model.iter_mut().take(max) {
                            m.ran += dt;
                        }
                    }
                    now += dt;
                    let expired = q.tick(now);
                    // The model: close what has run its time, most overdue first; a toast shown
                    // by a close starts now (it has run nothing more).
                    let mut want = Vec::new();
                    loop {
                        let due = model.iter().take(max).enumerate().filter(|(_, m)| m.timeout.is_some_and(|t| m.ran >= t)).max_by(|a, b| {
                            let over = |m: &Model| m.ran - m.timeout.unwrap_or(0.0);
                            over(a.1).total_cmp(&over(b.1)).then(b.0.cmp(&a.0))
                        }).map(|(i, _)| i);
                        let Some(i) = due else { break };
                        want.push(model.remove(i).key);
                    }
                    let (mut a, mut b) = (expired.clone(), want.clone());
                    a.sort_unstable();
                    b.sort_unstable();
                    prop_assert_eq!(a, b, "at {}: closed {:?}, model {:?}", now, expired, want);
                }
            }
            let keys: Vec<u64> = q.all().iter().map(|t| t.key).collect();
            let want: Vec<u64> = model.iter().map(|m| m.key).collect();
            prop_assert_eq!(&keys, &want);
            prop_assert!(q.visible().len() <= max);
            prop_assert!(keys.windows(2).all(|w| w[0] > w[1]), "newest first");
            if paused {
                prop_assert_eq!(q.next_deadline(), None);
            }
            for (t, m) in q.visible().iter().zip(&model) {
                if let (Some(left), Some(timeout)) = (t.remaining(now), m.timeout) {
                    prop_assert!((left - (timeout - m.ran).max(0.0)).abs() < 1e-9, "time left {} vs model {}", left, timeout - m.ran);
                }
            }
        }
    }

    /// Whatever happens, a tooltip is open only while hovered or keyboard-focused, never while
    /// disabled or in a background window, opens by hover only after the delay (or warm), and
    /// stays closed after a press or Escape until the pointer and focus have left.
    #[test]
    fn tooltip_invariants(frames in prop::collection::vec((0u8..6, any::<[bool; 7]>()), 1..120)) {
        let config = TooltipConfig::default();
        let mut t = Tooltip::default();
        let mut now = 0.0;
        let mut hovered_since: Option<f64> = None;
        let mut held = false;
        for (dt, [hovered, focus_visible, pressed, escape, disabled, blurred, warm]) in frames {
            now += f64::from(dt) * 0.1;
            let f = TooltipFrame { now, hovered, focus_visible, pressed: pressed && hovered, escape, disabled: disabled && dt == 0, window_focused: !(blurred && dt == 1), warm: warm && dt == 2 };
            let was_open = t.is_open();
            let change = t.update(&config, &f);
            let open = t.is_open();
            prop_assert_eq!(change.is_some(), was_open != open);
            if f.hovered {
                hovered_since.get_or_insert(now);
            } else {
                hovered_since = None;
            }
            if f.disabled || !f.window_focused {
                // Closed, and nothing held against later (a press on a disabled trigger is none).
                prop_assert!(!open);
                held = false;
            } else if f.pressed || (f.escape && was_open) {
                prop_assert!(!open);
                held = true;
            } else if held && !f.hovered && !f.focus_visible {
                held = false;
            }
            if open {
                prop_assert!(f.hovered || f.focus_visible, "open with neither hover nor focus");
                prop_assert!(!held, "reopened before the pointer and focus left");
            }
            if change == Some(TooltipChange::Opened) && !f.focus_visible && !f.warm {
                let since = hovered_since.unwrap_or(now);
                prop_assert!(now - since >= config.delay - 1e-6, "opened by hover after {} s", now - since);
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: cases(), ..ProptestConfig::default() })]

    /// A menu opens on its first or last enabled item, or on none when every item is disabled
    /// or the pointer opened it; the target is always an enabled item in range.
    #[test]
    fn a_menu_opens_on_its_first_or_last_enabled_item(disabled in proptest::collection::vec(any::<bool>(), 0..20)) {
        use bisque_core::menu::FocusStrategy;
        let len = disabled.len();
        let is_disabled = |i: usize| disabled[i];
        let first = (0..len).find(|&i| !disabled[i]);
        let last = (0..len).rev().find(|&i| !disabled[i]);
        prop_assert_eq!(FocusStrategy::First.target(len, is_disabled), first);
        prop_assert_eq!(FocusStrategy::Last.target(len, is_disabled), last);
        prop_assert_eq!(FocusStrategy::None.target(len, is_disabled), None);
        for s in [FocusStrategy::First, FocusStrategy::Last] {
            if let Some(t) = s.target(len, is_disabled) {
                prop_assert!(t < len && !disabled[t]);
            }
        }
    }
}
