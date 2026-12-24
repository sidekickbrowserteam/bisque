//! Meter and ProgressBar: APG meter, ported cases from React Aria/Spectrum and Base UI
//! (docs/changes/0017), plus battle tests.

use bisque_test::User;
use bisque_ui::{Button, Locale, Meter, MeterState, ProgressBar};
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Clone)]
struct S {
    value: f64,
    progress: Option<f64>,
    min: f64,
    max: f64,
    custom: bool,
    locale: &'static str,
    meter: Option<MeterState>,
    bar: Option<MeterState>,
}

impl Default for S {
    fn default() -> Self {
        Self { value: 25.0, progress: Some(40.0), min: 0.0, max: 100.0, custom: false, locale: "en-US", meter: None, bar: None }
    }
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    bisque_ui::set_locale(ui.ctx(), Locale::new(s.locale));
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let mut m = Meter::new("Disk", s.value).range(s.min, s.max);
    if s.custom {
        m = m.format(|v, _| format!("{v} of {} GB", 100));
    }
    let mut meter = None;
    m.show(ui, egui::vec2(200.0, 10.0), |_, st| meter = Some(st.clone()));
    s.meter = meter;
    let mut bar = None;
    ProgressBar::new("Upload", s.progress).range(s.min, s.max).show(ui, egui::vec2(200.0, 10.0), |_, st| bar = Some(st.clone()));
    s.bar = bar;
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(400.0, 200.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn node<'u>(u: &'u User<'_, S>, role: Role) -> egui_kittest::Node<'u> {
    u.get_by_role(role)
}

#[test]
fn meter_semantics() {
    // APG meter: role, labelled, valuemin/max/now; RA useMeter "with value of 25%".
    let u = user(S::default());
    let n = node(&u, Role::Meter).accesskit_node();
    assert_eq!(n.label().as_deref(), Some("Disk"));
    let d = n.data();
    assert_eq!((d.numeric_value(), d.min_numeric_value(), d.max_numeric_value()), (Some(25.0), Some(0.0), Some(100.0)));
    assert_eq!(d.value(), Some("25%"));
    assert!(d.is_read_only());
    assert!(!d.supports_action(egui::accesskit::Action::Focus));
}

#[test]
fn progress_semantics() {
    // RA useProgressBar "with value of 25%"; defaults 0..100.
    let u = user(S::default());
    let d = node(&u, Role::ProgressIndicator).accesskit_node();
    assert_eq!(d.label().as_deref(), Some("Upload"));
    assert_eq!(d.data().numeric_value(), Some(40.0));
    assert_eq!(d.data().value(), Some("40%"));
    assert!(d.data().is_read_only());
}

#[test]
fn indeterminate_progress_has_a_range_but_no_value() {
    // RA "with indeterminate prop"; RAC "supports indeterminate state"; BU: NaN/Infinity count
    // as indeterminate.
    for v in [None, Some(f64::NAN), Some(f64::INFINITY), Some(f64::NEG_INFINITY)] {
        let u = user(S { progress: v, ..S::default() });
        let d = node(&u, Role::ProgressIndicator).accesskit_node();
        assert_eq!(d.data().numeric_value(), None, "{v:?}");
        assert_eq!(d.data().value(), None, "{v:?}");
        assert_eq!((d.data().min_numeric_value(), d.data().max_numeric_value()), (Some(0.0), Some(100.0)));
        assert_eq!(u.state().bar.clone().unwrap().value, None);
        assert_eq!(u.state().bar.clone().unwrap().fraction, 0.0);
    }
}

#[test]
fn values_outside_are_clamped() {
    // S1 Meter/ProgressBar "clamps values to 0/100"; BU "clamps aria-valuenow".
    let u = user(S { value: 150.0, progress: Some(-20.0), ..S::default() });
    assert_eq!(node(&u, Role::Meter).accesskit_node().data().numeric_value(), Some(100.0));
    assert_eq!(node(&u, Role::Meter).accesskit_node().data().value(), Some("100%"));
    assert_eq!(node(&u, Role::ProgressIndicator).accesskit_node().data().value(), Some("0%"));
    let u = user(S { value: f64::NAN, ..S::default() });
    assert_eq!(node(&u, Role::Meter).accesskit_node().data().numeric_value(), Some(0.0), "a NaN meter reads its minimum");
}

#[test]
fn a_custom_range_and_negative_values() {
    // S1 "can handle negative values" (−5..5, 0 → 50%); RAC "supports a custom range".
    let u = user(S { min: -5.0, max: 5.0, value: 0.0, progress: Some(2.5), ..S::default() });
    assert_eq!(node(&u, Role::Meter).accesskit_node().data().value(), Some("50%"));
    assert_eq!(node(&u, Role::ProgressIndicator).accesskit_node().data().value(), Some("75%"));
    assert_eq!(u.state().meter.clone().unwrap().fraction, 0.5);
}

#[test]
fn an_empty_range_reads_zero_percent_not_nan() {
    // RAC "renders 0 percent for an empty range" (+ non-zero bound); BU "normalizes when min
    // equals max".
    for b in [0.0, 7.0] {
        let u = user(S { min: b, max: b, value: b, progress: Some(b), ..S::default() });
        assert_eq!(node(&u, Role::Meter).accesskit_node().data().value(), Some("0%"));
        assert_eq!(u.state().meter.clone().unwrap().fraction, 0.0);
    }
}

#[test]
fn a_broken_range_is_repaired() {
    let u = user(S { min: 100.0, max: 0.0, value: 25.0, ..S::default() });
    let d = node(&u, Role::Meter).accesskit_node();
    assert_eq!((d.data().min_numeric_value(), d.data().max_numeric_value()), (Some(0.0), Some(100.0)));
    let u = user(S { min: f64::NAN, max: f64::INFINITY, ..S::default() });
    assert_eq!(node(&u, Role::Meter).accesskit_node().data().value(), Some("25%"));
}

#[test]
fn custom_value_text_and_locale_percent() {
    // S1 "with custom text value"; BU "prop: format", "prop: locale".
    let u = user(S { custom: true, ..S::default() });
    assert_eq!(node(&u, Role::Meter).accesskit_node().data().value(), Some("25 of 100 GB"));
    let u = user(S { min: 0.0, max: 100_000.0, value: 100_000.0, ..S::default() });
    assert_eq!(node(&u, Role::Meter).accesskit_node().data().value(), Some("100%"));
}

#[test]
fn progress_is_complete_at_its_maximum() {
    // BU "reports complete when the value reaches or exceeds max".
    let u = user(S { progress: Some(100.0), ..S::default() });
    assert!(u.state().bar.clone().unwrap().complete);
    let u = user(S { progress: Some(250.0), ..S::default() });
    assert!(u.state().bar.clone().unwrap().complete);
    let u = user(S { progress: Some(99.9), ..S::default() });
    assert!(!u.state().bar.clone().unwrap().complete);
    let u = user(S { value: 100.0, ..S::default() });
    assert!(!u.state().meter.clone().unwrap().complete, "a meter at its maximum is full, never 'complete'");
}

#[test]
fn neither_is_a_tab_stop() {
    let mut u = user(S::default());
    u.tab_to("Before");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("After"));
}

#[test]
fn screen_reader_reads_them_in_order() {
    let u = user(S::default());
    let all = bisque_test::sr::read_all(&u.root().accesskit_node()).join(" | ");
    assert_eq!(all, "Before, button | Disk, meter, 25% | Upload, progress bar, 40% | After, button");
}

#[test]
fn changing_values_every_frame_stays_consistent() {
    let mut u = user(S::default());
    for i in 0..200 {
        let v = f64::from(i) * 0.5;
        u.state_mut().value = v;
        u.state_mut().progress = if i % 7 == 0 { None } else { Some(v) };
        u.frames(1);
        let m = u.state().meter.clone().unwrap();
        assert_eq!(m.value, Some(v.min(100.0)));
        assert_eq!(node(&u, Role::Meter).accesskit_node().data().numeric_value(), Some(v.min(100.0)));
    }
}

#[test]
fn the_percentage_rounds_to_the_nearest_whole() {
    // RA: Intl percent formatting rounds (2 of 3 → 67%).
    let u = user(S { value: 33.7, ..S::default() });
    assert_eq!(node(&u, Role::Meter).accesskit_node().data().value(), Some("34%"));
    let u = user(S { min: 0.0, max: 3.0, value: 2.0, progress: Some(0.4), ..S::default() });
    assert_eq!(node(&u, Role::Meter).accesskit_node().data().value(), Some("67%"));
    assert_eq!(node(&u, Role::ProgressIndicator).accesskit_node().data().value(), Some("13%"));
}

#[test]
fn base_ui_the_text_to_show_is_the_one_that_is_read() {
    let of = |s: S| {
        let u = user(s);
        let read = |role| u.get_by_role(role).accesskit_node().data().value().map(str::to_owned);
        let (meter, bar) = (u.state().meter.clone().unwrap(), u.state().bar.clone().unwrap());
        assert_eq!((meter.text.clone(), bar.text.clone()), (read(Role::Meter), read(Role::ProgressIndicator)));
        (meter.text.unwrap_or_default(), bar.text.unwrap_or_default())
    };
    let s = S::default();
    assert_eq!(of(s.clone()), ("25%".into(), "40%".into()));
    assert_eq!(of(S { locale: "de-DE", ..s.clone() }), ("25\u{A0}%".into(), "40\u{A0}%".into()));
    assert_eq!(of(S { locale: "tr", ..s.clone() }), ("%25".into(), "%40".into()));
    assert_eq!(of(S { custom: true, value: 150.0, progress: None, ..s.clone() }), ("100 of 100 GB".into(), String::new()), "the value within the range");
    assert_eq!(of(S { min: 5.0, max: 5.0, value: 5.0, progress: Some(9.0), ..s }), ("0%".into(), "0%".into()));
}

#[test]
fn base_ui_range_and_text_follow_in_the_same_frame() {
    let mut u = user(S::default());
    for (min, max, value, text) in [(0.0, 50.0, 25.0, "50%"), (20.0, 40.0, 30.0, "50%"), (20.0, 40.0, 10.0, "0%"), (0.0, 40.0, 50.0, "100%")] {
        let s = u.state_mut();
        (s.min, s.max, s.value, s.progress) = (min, max, value, Some(value));
        u.frames(1);
        for role in [Role::Meter, Role::ProgressIndicator] {
            let n = u.get_by_role(role);
            let d = n.accesskit_node().data().clone();
            assert_eq!((d.min_numeric_value(), d.max_numeric_value()), (Some(min), Some(max)));
            assert_eq!((d.numeric_value(), d.value()), (Some(value.clamp(min, max)), Some(text)), "{role:?} {min}..{max}: {value}");
        }
    }
    u.state_mut().progress = None;
    u.frames(1);
    assert_eq!(u.get_by_role(Role::ProgressIndicator).accesskit_node().data().value(), None);
}
