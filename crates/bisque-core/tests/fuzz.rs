//! Property tests over random input sequences for the press and combobox machines, plus
//! metamorphic checks for positioning. They state invariants that must hold whatever the user
//! does, in any order (see `spec/test-matrix.md`).

use bisque_core::combobox::{Combobox, Effect, Event, Key, Props, SelectReason};
use bisque_core::locale::Message;
use bisque_core::navigation::Wrap;
use bisque_core::position::{self, Config, Placement};
use bisque_core::press::{Press, PressConfig, PressEvent, PressInput, PressKey};
use bisque_core::{Collection, Item, PointerType, Rect};
use proptest::prelude::*;

// --- press ------------------------------------------------------------------------------------------

fn pointer_type() -> impl Strategy<Value = PointerType> {
    prop_oneof![Just(PointerType::Mouse), Just(PointerType::Touch), Just(PointerType::Pen)]
}

fn press_key() -> impl Strategy<Value = PressKey> {
    prop_oneof![Just(PressKey::Enter), Just(PressKey::Space)]
}

fn press_input() -> impl Strategy<Value = PressInput> {
    prop_oneof![
        pointer_type().prop_map(PressInput::PointerDown),
        any::<bool>().prop_map(|inside| PressInput::PointerMove { inside }),
        any::<bool>().prop_map(|inside| PressInput::PointerUp { inside }),
        Just(PressInput::PointerCancel),
        (press_key(), any::<bool>()).prop_map(|(key, repeat)| PressInput::KeyDown { key, repeat }),
        press_key().prop_map(PressInput::KeyUp),
        Just(PressInput::Blur),
        Just(PressInput::Virtual),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    /// Whatever arrives: the pressed look toggles cleanly (no on-on or off-off), it always matches
    /// `is_pressed`, and Start/End stay paired.
    #[test]
    fn press_events_stay_consistent(inputs in prop::collection::vec((press_input(), any::<bool>(), any::<bool>()), 0..80)) {
        let mut p = Press::default();
        let mut look = false;
        let mut open = 0i32;
        for (input, toggle_only, disabled) in inputs {
            let config = if toggle_only { PressConfig::TOGGLE } else { PressConfig::BUTTON }.disabled(disabled);
            let mut out = Vec::new();
            p.send(&config, input, &mut out);
            for e in &out {
                match *e {
                    PressEvent::Change(on) => {
                        prop_assert_ne!(on, look, "the look changed to what it already was: {:?}", out);
                        look = on;
                    }
                    PressEvent::Start(_) => open += 1,
                    PressEvent::End(_) => open -= 1,
                    PressEvent::Press(_) if disabled => prop_assert!(false, "a disabled target activated"),
                    PressEvent::Press(PointerType::Keyboard) if toggle_only => {
                        prop_assert!(input != PressInput::KeyUp(PressKey::Enter), "Enter pressed a checkbox");
                    }
                    _ => {}
                }
                prop_assert!((0..=1).contains(&open), "unbalanced Start/End: {:?}", out);
            }
            prop_assert_eq!(look, p.is_pressed());
            prop_assert_eq!(open == 1, p.is_pressed());
        }
    }

    /// One activation per gesture: a pointer press activates at most once until the next
    /// PointerDown, a key press at most once until its KeyUp, however many repeats arrive.
    #[test]
    fn at_most_one_activation_per_gesture(inputs in prop::collection::vec(press_input(), 0..80)) {
        let mut p = Press::default();
        let mut since_start = 0;
        for input in inputs {
            if matches!(input, PressInput::PointerDown(_) | PressInput::KeyDown { repeat: false, .. } | PressInput::Virtual) {
                since_start = 0;
            }
            let mut out = Vec::new();
            p.send(&PressConfig::BUTTON, input, &mut out);
            since_start += out.iter().filter(|e| matches!(e, PressEvent::Press(_))).count();
            prop_assert!(since_start <= 1, "{:?} activated twice", input);
        }
    }

    /// Losing focus and the platform cancelling the pointer always leave nothing pressed.
    #[test]
    fn blur_and_cancel_release_everything(inputs in prop::collection::vec(press_input(), 0..60)) {
        let mut p = Press::default();
        let mut out = Vec::new();
        for input in inputs {
            p.send(&PressConfig::BUTTON, input, &mut out);
        }
        p.send(&PressConfig::BUTTON, PressInput::Blur, &mut out);
        p.send(&PressConfig::BUTTON, PressInput::PointerCancel, &mut out);
        prop_assert!(!p.is_pressed());
        out.clear();
        p.send(&PressConfig::BUTTON, PressInput::PointerUp { inside: true }, &mut out);
        p.send(&PressConfig::BUTTON, PressInput::KeyUp(PressKey::Space), &mut out);
        prop_assert!(!out.iter().any(|e| matches!(e, PressEvent::Press(_))), "a cancelled press fired late: {:?}", out);
    }
}

// --- combobox -------------------------------------------------------------------------------------

const LABELS: [&str; 10] = ["Apple", "Apricot", "Banana", "Blueberry", "Cherry", "Date", "Fig", "Grape", "Kiwi", "Lime"];

#[derive(Clone, Debug)]
enum Step {
    Type(char),
    Backspace,
    Clear,
    Key(Key),
    Trigger,
    Option(usize),
    Hover(usize),
    AtFocus(usize),
    Expand,
    Collapse,
    Blur,
    Input,
    ClearButton,
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        3 => prop::sample::select(vec!['a', 'b', 'e', 'r', 'x', ' ', 'A']).prop_map(Step::Type),
        1 => Just(Step::Backspace),
        1 => Just(Step::Clear),
        4 => prop::sample::select(vec![Key::Down, Key::Up, Key::AltDown, Key::AltUp, Key::PageDown, Key::PageUp, Key::Enter, Key::Escape, Key::Tab, Key::Caret]).prop_map(Step::Key),
        1 => Just(Step::Trigger),
        1 => (0..10usize).prop_map(Step::Option),
        1 => (0..10usize).prop_map(Step::Hover),
        1 => (0..10usize).prop_map(Step::AtFocus),
        1 => Just(Step::Expand),
        1 => Just(Step::Collapse),
        1 => Just(Step::Blur),
        1 => Just(Step::Input),
        1 => Just(Step::ClearButton),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    /// Whatever the user does:
    /// - the highlight is a visible, enabled option, and only while the list is open;
    /// - a selection is only ever an enabled option (or none);
    /// - scrolling targets a visible option;
    /// - after Blur (without custom values) the text is the selected option's label or empty;
    /// - read-only, nothing is ever chosen; while loading, no count is said.
    #[test]
    fn combobox_invariants(
        disabled in prop::collection::vec(any::<bool>(), 10),
        allow_custom_value: bool,
        auto_highlight: bool,
        wrap: bool,
        read_only: bool,
        loading: bool,
        steps in prop::collection::vec(step(), 0..60),
    ) {
        let items: Vec<Item<usize>> = LABELS.iter().enumerate().map(|(i, l)| Item::new(i, *l).disabled(disabled[i])).collect();
        let mut m: Combobox<usize> = Combobox::default();
        let mut selected: Option<usize> = read_only.then_some(3);
        let mut fx = Vec::new();
        for s in steps {
            let props = Props {
                allow_custom_value,
                auto_highlight,
                read_only,
                loading,
                wrap: if wrap { Wrap::Wrap } else { Wrap::Stop },
                ..Props::new(&items, selected.as_ref())
            };
            m.sync(&props, &mut fx);
            let event = match s {
                // The field takes no text then.
                Step::Type(_) | Step::Backspace | Step::Clear if read_only => None,
                Step::Type(c) => { m.text.push(c); Some(Event::TextEdited) }
                Step::Backspace => { m.text.pop(); Some(Event::TextEdited) }
                Step::Clear => { m.text.clear(); Some(Event::TextEdited) }
                // Tab and the caret keys are never taken, but always sent.
                Step::Key(k) => (m.wants_key(&props, k) || matches!(k, Key::Tab | Key::Caret)).then_some(Event::Key(k)),
                Step::Trigger => Some(Event::TriggerPressed),
                Step::Option(i) => (m.is_open() && m.visible().contains(&i)).then_some(Event::OptionPressed(i, PointerType::Mouse)),
                Step::Hover(i) => (m.is_open() && m.visible().contains(&i)).then_some(Event::OptionHovered(i)),
                Step::AtFocus(i) => (m.is_open() && m.visible().contains(&i)).then_some(Event::OptionFocusRequested(i)),
                Step::Expand => Some(Event::Expand),
                Step::Collapse => Some(Event::Collapse),
                Step::Blur => Some(Event::Blur),
                Step::Input => Some(Event::InputPressed),
                Step::ClearButton => Some(Event::ClearPressed),
            };
            if let Some(e) = event {
                m.send(&props, e, &mut fx);
            }
            for effect in fx.drain(..) {
                match effect {
                    Effect::Select(change) => {
                        prop_assert!(!read_only, "read-only: {:?}", change);
                        if let Some(k) = change.value {
                            prop_assert!(!items[k].disabled, "selected disabled {}", k);
                        } else {
                            prop_assert!(change.reason == SelectReason::Cleared || allow_custom_value, "{:?}", change);
                        }
                        selected = change.value;
                    }
                    Effect::Announce(said) => prop_assert!(!loading || said == Message::Loading, "{:?}", said),
                    Effect::ScrollIntoView(k) => prop_assert!(m.visible().contains(&k), "scroll to hidden {}", k),
                    _ => {}
                }
            }
            if let Some(&h) = m.highlighted() {
                prop_assert!(m.is_open(), "highlight while closed");
                prop_assert!(m.visible().contains(&h), "highlight {} not visible in {:?}", h, m.visible());
                prop_assert!(!items[h].disabled, "highlight on disabled {}", h);
            }
            if matches!(s, Step::Blur) && !allow_custom_value {
                let props = Props { allow_custom_value, auto_highlight, ..Props::new(&items, selected.as_ref()) };
                m.sync(&props, &mut fx);
                fx.clear();
                let expected = selected.map_or("", |k| items[k].label.as_str());
                prop_assert_eq!(m.text.as_str(), expected);
                prop_assert!(!m.is_open());
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    /// Multiple selection with sections, whatever the user does:
    /// - only Enter or a press on an enabled option toggles, and never `Select`;
    /// - a toggle leaves the list open with that option highlighted, and the text empty;
    /// - the shown sections cover the shown options exactly, in order, and none is empty;
    /// - a closed list has no search text (without custom values).
    #[test]
    fn multiple_combobox_invariants(
        disabled in prop::collection::vec(any::<bool>(), 10),
        cuts in prop::collection::vec(0..=10usize, 0..4),
        allow_custom_value: bool,
        auto_highlight: bool,
        steps in prop::collection::vec(step(), 0..60),
    ) {
        let item = |i: usize| Item::new(i, LABELS[i]).disabled(disabled[i]);
        let mut cuts = cuts;
        cuts.extend([0, 10]);
        cuts.sort_unstable();
        let items = Collection::with_sections(cuts.windows(2).map(|w| (format!("{}", w[0]), (w[0]..w[1]).map(item).collect())));
        let mut m: Combobox<usize> = Combobox::default();
        let mut chosen = std::collections::BTreeSet::new();
        for s in steps {
            let mut fx = Vec::new();
            let is_chosen = |k: &usize| chosen.contains(k);
            let props = Props { sections: items.sections(), multiple: Some(&is_chosen), allow_custom_value, auto_highlight, ..Props::new(items.items(), None) };
            m.sync(&props, &mut fx);
            let shown = |m: &Combobox<usize>, i: &usize| m.is_open() && m.visible().contains(i);
            let typed = matches!(s, Step::Type(_) | Step::Backspace | Step::Clear);
            let event = match s {
                Step::Type(c) => { m.text.push(c); Some(Event::TextEdited) }
                Step::Backspace => { m.text.pop(); Some(Event::TextEdited) }
                Step::Clear => { m.text.clear(); Some(Event::TextEdited) }
                // Tab and the caret keys are never taken, but always sent.
                Step::Key(k) => (m.wants_key(&props, k) || matches!(k, Key::Tab | Key::Caret)).then_some(Event::Key(k)),
                Step::Trigger => Some(Event::TriggerPressed),
                Step::Option(i) => shown(&m, &i).then_some(Event::OptionPressed(i, PointerType::Mouse)),
                Step::Hover(i) => shown(&m, &i).then_some(Event::OptionHovered(i)),
                Step::AtFocus(i) => shown(&m, &i).then_some(Event::OptionFocusRequested(i)),
                Step::Expand => Some(Event::Expand),
                Step::Collapse => Some(Event::Collapse),
                Step::Blur => Some(Event::Blur),
                Step::Input => Some(Event::InputPressed),
                Step::ClearButton => Some(Event::ClearPressed),
            };
            let may_toggle = matches!(event, Some(Event::Key(Key::Enter) | Event::OptionPressed(..)));
            if let Some(e) = event {
                m.send(&props, e, &mut fx);
            }
            let sections = m.visible_sections(&props);
            let covered: Vec<usize> = sections.iter().flat_map(|s| s.range.clone()).collect();
            prop_assert_eq!(covered, (0..m.visible().len()).collect::<Vec<_>>());
            for s in &sections {
                prop_assert!(!s.range.is_empty());
                let whole = items.sections().iter().find(|w| w.title == s.title && !w.range.is_empty()).unwrap();
                prop_assert!(s.range.clone().all(|at| whole.range.contains(&m.visible()[at])));
            }
            let mut toggles = Vec::new();
            for effect in fx {
                match effect {
                    Effect::Select(c) => prop_assert!(false, "selected {:?}", c),
                    Effect::Toggle(c) => toggles.push(c.value),
                    Effect::Clear => {
                        prop_assert!(matches!(s, Step::ClearButton));
                        chosen.clear();
                    }
                    Effect::ScrollIntoView(k) => prop_assert!(m.visible().contains(&k)),
                    _ => {}
                }
            }
            prop_assert!(toggles.len() <= usize::from(may_toggle));
            for k in toggles {
                prop_assert!(!items.is_disabled(k));
                prop_assert!(m.is_open());
                prop_assert_eq!(m.highlighted(), Some(&k));
                if !chosen.remove(&k) {
                    chosen.insert(k);
                }
            }
            if !m.is_open() && !allow_custom_value && !typed {
                prop_assert_eq!(m.text.as_str(), "");
                prop_assert_eq!(m.highlighted(), None);
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    /// Free text, whatever the user does and whatever suggestions come and go:
    /// - the value changes only by editing, clearing, choosing, or accepting a completion; never by moving,
    ///   hovering, opening or Escape;
    /// - the input shows the value, except for a completion, which needs `inline` and an open list;
    /// - the list never shows empty;
    /// - a choice is an enabled option, and its label is then the value.
    #[test]
    fn free_text_invariants(
        disabled in prop::collection::vec(any::<bool>(), 10),
        inline: bool,
        auto_highlight: bool,
        complete_typing: bool,
        steps in prop::collection::vec((step(), 0..=10usize), 0..60),
    ) {
        let all: Vec<Item<usize>> = LABELS.iter().enumerate().map(|(i, l)| Item::new(i, *l).disabled(disabled[i])).collect();
        let mut m: Combobox<usize> = Combobox::default();
        let mut value = String::new();
        let (inline, auto_highlight) = (inline || complete_typing, auto_highlight || complete_typing);
        for (s, items) in steps {
            let mut fx = Vec::new();
            let props = Props { free_text: true, inline, auto_highlight, complete_typing, ..Props::new(&all[..items], None) };
            m.sync(&props, &mut fx);
            prop_assert_eq!(m.value(), value.as_str());
            let shown = |m: &Combobox<usize>, i: &usize| m.is_open() && m.visible().contains(i);
            let event = match s {
                // A completion of the typing is selected: an edit replaces it.
                Step::Type(c) => { m.completion().is_some().then(|| m.text.clone_from(&value)); m.text.push(c); Some(Event::TextInserted) }
                Step::Backspace => { if m.completion().is_some() { m.text.clone_from(&value) } else { m.text.pop(); } Some(Event::TextEdited) }
                Step::Clear => { m.text.clear(); Some(Event::TextEdited) }
                // Never taken, or not always, but always sent.
                Step::Key(k) => (m.wants_key(&props, k) || matches!(k, Key::Tab | Key::Caret | Key::Enter | Key::Escape)).then_some(Event::Key(k)),
                Step::Trigger => None,
                Step::Option(i) => shown(&m, &i).then_some(Event::OptionPressed(i, PointerType::Mouse)),
                Step::Hover(i) => shown(&m, &i).then_some(Event::OptionHovered(i)),
                Step::AtFocus(i) => shown(&m, &i).then_some(Event::OptionFocusRequested(i)),
                Step::Expand => Some(Event::Expand),
                Step::Collapse => Some(Event::Collapse),
                Step::Blur => Some(Event::Blur),
                Step::Input => Some(Event::InputPressed),
                Step::ClearButton => Some(Event::ClearPressed),
            };
            let edited = matches!(event, Some(Event::TextEdited | Event::TextInserted));
            let pressed = matches!(event, Some(Event::OptionPressed(..)));
            let cleared = matches!(event, Some(Event::ClearPressed));
            let accepts = matches!(event, Some(Event::Key(Key::Tab | Key::Caret | Key::AltUp | Key::Enter) | Event::Collapse | Event::Blur));
            let (field, typed) = (m.text.clone(), value.clone());
            if let Some(e) = event {
                m.send(&props, e, &mut fx);
            }
            m.sync(&props, &mut fx);
            value = m.value().to_owned();
            let chosen: Vec<usize> = fx.iter().filter_map(|e| if let Effect::Select(c) = e { Some(c.value.expect("never cleared")) } else { None }).collect();
            prop_assert!(chosen.len() <= 1);
            if let Some(&k) = chosen.first() {
                prop_assert!((accepts || pressed) && !all[k].disabled && k < items);
                prop_assert_eq!(value.as_str(), LABELS[k]);
            } else if cleared {
                prop_assert_eq!((value.as_str(), m.is_open()), ("", false));
            } else if edited || accepts {
                prop_assert_eq!(&value, &field, "what the field showed");
            } else {
                prop_assert_eq!(&value, &typed);
            }
            if m.text != value {
                prop_assert!(inline && m.is_open() && m.highlighted().is_some());
            }
            if let Some(from) = m.completion() {
                prop_assert!(complete_typing && m.text.chars().count() > from && m.text.starts_with(value.as_str()));
            }
            if m.is_open() {
                prop_assert!(!m.visible().is_empty());
            } else {
                prop_assert_eq!(m.highlighted(), None);
            }
        }
    }
}

// --- positioning: metamorphic ------------------------------------------------------------------------

fn placement() -> impl Strategy<Value = Placement> {
    prop::sample::select(vec![
        Placement::TOP,
        Placement::BOTTOM,
        Placement::LEFT,
        Placement::RIGHT,
        Placement::BOTTOM_START,
        Placement::BOTTOM_END,
        Placement::TOP_START,
        Placement::TOP_END,
    ])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    /// Moving the reference and the boundary together moves the result by the same amount.
    #[test]
    fn positioning_is_translation_invariant(
        p in placement(),
        rx in 0.0f32..700.0, ry in 0.0f32..500.0, rw in 1.0f32..200.0, rh in 1.0f32..60.0,
        fw in 1.0f32..300.0, fh in 1.0f32..300.0,
        dx in -2000.0f32..2000.0, dy in -2000.0f32..2000.0,
    ) {
        let boundary = Rect { x: 0.0, y: 0.0, width: 900.0, height: 700.0 };
        let reference = Rect { x: rx, y: ry, width: rw, height: rh };
        let a = position::compute(reference, (fw, fh), &Config::popup(p, boundary, 4.0).fit(true, true));
        let moved = |r: Rect| Rect { x: r.x + dx, y: r.y + dy, ..r };
        let b = position::compute(moved(reference), (fw, fh), &Config::popup(p, moved(boundary), 4.0).fit(true, true));
        prop_assert_eq!(a.placement, b.placement);
        prop_assert!((a.x + dx - b.x).abs() < 0.05 && (a.y + dy - b.y).abs() < 0.05, "{:?} vs {:?}", a, b);
        prop_assert!((a.width - b.width).abs() < 0.05 && (a.height - b.height).abs() < 0.05);
    }

    /// Mirroring the scene horizontally mirrors the result when the placement mirrors too
    /// (what RTL does to start/end).
    #[test]
    fn positioning_mirrors(
        rx in 0.0f32..700.0, ry in 0.0f32..500.0, rw in 1.0f32..200.0, rh in 1.0f32..60.0,
        fw in 1.0f32..300.0, fh in 1.0f32..300.0,
        side in prop::sample::select(vec![(Placement::BOTTOM_START, Placement::BOTTOM_END), (Placement::TOP_END, Placement::TOP_START), (Placement::BOTTOM, Placement::BOTTOM)]),
    ) {
        let boundary = Rect { x: 0.0, y: 0.0, width: 900.0, height: 700.0 };
        let reference = Rect { x: rx, y: ry, width: rw, height: rh };
        let mirrored = Rect { x: 900.0 - rx - rw, ..reference };
        // Where it changes its side, rounding decides: mirrored, that can be the other way.
        let edges = [rx, rx + rw, rx + fw, rx + rw - fw];
        prop_assume!(edges.iter().all(|e| (e - 5.0).abs() > 0.01 && (e - 895.0).abs() > 0.01));
        let a = position::compute(reference, (fw, fh), &Config::popup(side.0, boundary, 4.0));
        let b = position::compute(mirrored, (fw, fh), &Config::popup(side.1, boundary, 4.0));
        prop_assert!((a.x - (900.0 - b.x - b.width)).abs() < 0.05, "{:?} vs {:?}", a, b);
        prop_assert!((a.y - b.y).abs() < 0.05);
    }
}

proptest! {
    /// Plain text takes a shorter way through the filter: with the same answer.
    #[test]
    fn the_filter_finds_the_same_with_and_without_other_letters(label in "[abAB ]{0,12}", query in "[abAB ]{0,5}", mixed in "[aBéÅ\u{301}漢İ ]{0,8}") {
        let find = bisque_core::collection::contains_words;
        prop_assert_eq!(find(&label, &query), find(&format!("{label}漢"), &query));
        // What contains a text finds it, whatever letters it has.
        let around = format!("x{mixed}y");
        prop_assert!(find(&around, &mixed), "{:?}", mixed);
        let words: Vec<String> = query.split(' ').map(str::to_lowercase).collect();
        prop_assert_eq!(find(&label, &query), words.iter().all(|w| label.to_lowercase().contains(w.as_str())));
    }
}
