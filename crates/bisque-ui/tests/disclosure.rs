//! Disclosure, Accordion, Separator: APG disclosure and accordion, ported cases from React
//! Aria (RAC, S1), Radix, Base UI and ariakit (docs/changes/0016), plus battle tests.

use bisque_test::User;
use bisque_ui::{Accordion, Button, Disclosure, Orientation, Separator};
use egui::accesskit::{Action, Role};
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    open: bool,
    disabled: bool,
    locked: bool,
    toggles: usize,
    faq: Vec<&'static str>,
    multiple: bool,
    not_collapsible: bool,
    item_disabled: bool,
    all_disabled: bool,
    changes: Vec<(&'static str, bool)>,
    nested: bool,
    inner_open: bool,
    decorative: bool,
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    Button::new("Before").show(ui, |ui, _| ui.label("Before"));
    let before = s.open;
    let t = Disclosure::new("Details", &mut s.open).disabled(s.disabled).heading(2).trigger(ui, |ui, st| {
        ui.label(if st.open { "v Details" } else { "> Details" });
    });
    if t.toggled.is_some() {
        s.toggles += 1;
    }
    let nested = s.nested;
    let inner_open = &mut s.inner_open;
    t.panel(ui, |ui| {
        ui.label("Shipping takes 3 days.");
        Button::new("Track").show(ui, |ui, _| ui.label("Track"));
        if nested {
            let inner = Disclosure::new("More", inner_open).trigger(ui, |ui, _| {
                ui.label("More");
            });
            inner.panel(ui, |ui| {
                ui.label("Even more.");
            });
        }
    });
    if s.locked {
        s.open = before;
    }
    Separator::new().decorative(s.decorative).show(ui, |ui| {
        ui.separator();
    });
    let (_, changed) = Accordion::new("FAQ", &mut s.faq).multiple(s.multiple).collapsible(!s.not_collapsible).disabled(s.all_disabled).show(ui, |acc, ui| {
        for (k, label) in [("ship", "Shipping"), ("ret", "Returns"), ("pay", "Payment")] {
            let item = acc.item(ui, k, label, s.item_disabled && k == "ret", |ui, st| {
                ui.label(format!("{} {label}", if st.open { "v" } else { ">" }));
            });
            item.panel(ui, |ui| {
                ui.label(format!("About {label}"));
                let b = format!("Link in {label}");
                Button::new(&b).show(ui, |ui, _| ui.label(&b));
            });
        }
    });
    if let Some((k, open, _)) = changed {
        s.changes.push((k, open));
    }
    Button::new("After").show(ui, |ui, _| ui.label("After"));
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(400.0, 700.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

fn trigger<'a>(u: &'a User<'_, S>, name: &'a str) -> egui_kittest::Node<'a> {
    u.get_by_role_and_label(Role::Button, name)
}

// --- Disclosure ------------------------------------------------------------------------------

#[test]
fn disclosure_enter_space_and_click_toggle() {
    // APG "key ENTER/SPACE expands details"; ariakit "toggles disclosure with click, Enter, and Space".
    let mut u = user(S::default());
    u.tab_to("Details");
    u.key(Key::Enter);
    assert!(u.state().open);
    u.key(Key::Space);
    assert!(!u.state().open);
    u.click("Details");
    assert!(u.state().open);
    assert_eq!(u.state().toggles, 3);
}

#[test]
fn disclosure_held_key_toggles_once() {
    // RAC "should not expand or collapse on repeat keydown events".
    let mut u = user(S::default());
    u.tab_to("Details");
    u.hold(Key::Enter, 8);
    u.let_go(Key::Enter);
    assert_eq!(u.state().toggles, 1);
}

#[test]
fn disclosure_semantics_closed_and_open() {
    // APG aria-expanded; Radix/Base UI "aria-controls only while open"; RAC panel role group
    // labelled by the trigger; the trigger sits in a heading.
    let mut u = user(S::default());
    let t = trigger(&u, "Details").accesskit_node();
    assert_eq!(t.data().is_expanded(), Some(false));
    assert!(t.data().controls().is_empty(), "no panel, no controls");
    assert!(!u.exists("Shipping takes 3 days."), "a closed panel isn't there");
    assert_eq!(t.parent().map(|p| (p.role(), p.level())), Some((Role::Heading, Some(1))));
    u.click("Details");
    let t = trigger(&u, "Details").accesskit_node();
    assert_eq!(t.data().is_expanded(), Some(true));
    let panel = u.query_by(|n| n.role() == Role::Group && n.data().labelled_by() == [t.locate().0]).expect("panel");
    assert_eq!(t.data().controls(), [panel.accesskit_node().locate().0]);
    assert_eq!(panel.accesskit_node().label().as_deref(), Some("Details"));
}

#[test]
fn disclosure_tab_reaches_the_panel_content() {
    let mut u = user(S { open: true, ..S::default() });
    u.tab_to("Details");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Track"));
}

#[test]
fn disabled_disclosure_is_inert_but_an_open_panel_stays() {
    // BU "does not toggle or call onOpenChange when disabled"; RAC "should expand a disabled
    // disclosure via isExpanded"; BU "removes a disabled non-native trigger from the tab order".
    let mut u = user(S { disabled: true, open: true, ..S::default() });
    assert!(u.exists("Shipping takes 3 days."));
    u.click("Details");
    u.at("Details", Action::Click);
    assert!(u.state().open);
    assert_eq!(u.state().toggles, 0);
    u.tab_to("Before");
    u.tab();
    assert_ne!(u.focused().as_deref(), Some("Details"));
}

#[test]
fn controlled_disclosure_reports_but_follows_the_app() {
    // Radix "given an open controlled Collapsible › should not close the content"; BU.
    let mut u = user(S { open: true, locked: true, ..S::default() });
    u.click("Details");
    assert_eq!(u.state().toggles, 1);
    assert!(u.state().open);
    assert!(u.exists("Shipping takes 3 days."));
    assert_eq!(trigger(&u, "Details").accesskit_node().data().is_expanded(), Some(true));
}

#[test]
fn nested_disclosures_are_independent() {
    // RAC "should support nested Disclosures".
    let mut u = user(S { open: true, nested: true, ..S::default() });
    u.click("More");
    assert!(u.state().inner_open && u.state().open);
    u.click("Details");
    assert!(!u.state().open && u.state().inner_open, "the inner state is kept");
    assert!(!u.exists("Even more."));
}

#[test]
fn closing_while_focus_is_inside_the_panel_gives_it_to_the_trigger() {
    let mut u = user(S { open: true, ..S::default() });
    u.tab_to("Track");
    u.state_mut().open = false;
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Details"));
}

#[test]
fn screen_reader_hears_heading_and_state() {
    let mut u = user(S::default());
    u.tab_to("Before");
    u.spoken();
    u.tab();
    let said = u.spoken().join(" | ");
    assert!(said.contains("Details, button, collapsed"), "{said}");
    u.key(Key::Enter);
    let said = u.spoken().join(" | ");
    assert!(said.contains("expanded"), "{said}");
}

// --- Accordion -------------------------------------------------------------------------------

#[test]
fn accordion_semantics() {
    // APG "h3 element should wrap accordion button", aria-expanded, aria-controls, region,
    // aria-labelledby.
    let mut u = user(S { faq: vec!["ret"], ..S::default() });
    for (name, open) in [("Shipping", false), ("Returns", true)] {
        let t = trigger(&u, name).accesskit_node();
        assert_eq!(t.parent().map(|p| (p.role(), p.level())), Some((Role::Heading, Some(2))), "{name}");
        assert_eq!(t.data().is_expanded(), Some(open), "{name}");
        assert_eq!(t.data().controls().len(), usize::from(open), "{name}");
    }
    let region = u.get_by_role(Role::Region).accesskit_node();
    assert_eq!(region.label().as_deref(), Some("Returns"));
    u.click("Shipping");
    assert_eq!(u.query_all_by_role(Role::Region).count(), 1, "single mode: one region");
}

#[test]
fn single_mode_opens_one_and_closes_the_other() {
    // Radix "then clicking another trigger › should hide the previous content"; RAC; BU.
    let mut u = user(S::default());
    u.click("Shipping");
    u.click("Payment");
    assert_eq!(u.state().faq, ["pay"]);
    assert!(!u.exists("About Shipping") && u.exists("About Payment"));
    assert_eq!(u.state().changes, [("ship", true), ("pay", true)]);
}

#[test]
fn single_collapsible_closes_on_a_second_press() {
    // Radix "single collapsible: closes in one click"; RAC lets the last one close (our default).
    let mut u = user(S::default());
    u.click("Returns");
    u.click("Returns");
    assert!(u.state().faq.is_empty());
}

#[test]
fn single_not_collapsible_keeps_the_open_item_and_marks_it_disabled() {
    // Radix "should not close the content", "should not call onValueChange"; APG aria-disabled
    // on the expanded header that can't collapse (no library tests it).
    let mut u = user(S { not_collapsible: true, ..S::default() });
    u.click("Returns");
    u.click("Returns");
    assert_eq!(u.state().faq, ["ret"]);
    assert_eq!(u.state().changes, [("ret", true)]);
    let t = trigger(&u, "Returns").accesskit_node();
    assert!(t.is_disabled(), "announced as disabled");
    u.tab_to("Returns");
    assert_eq!(u.focused().as_deref(), Some("Returns"), "but still focusable");
    u.click("Payment");
    assert_eq!(u.state().faq, ["pay"]);
    assert!(!trigger(&u, "Returns").accesskit_node().is_disabled());
}

#[test]
fn multiple_mode_keeps_others_open() {
    // Radix "given a multiple Accordion"; RAC allowsMultipleExpanded; BU.
    let mut u = user(S { multiple: true, ..S::default() });
    u.click("Shipping");
    u.click("Payment");
    assert_eq!(u.state().faq, ["ship", "pay"]);
    u.click("Shipping");
    assert_eq!(u.state().faq, ["pay"]);
}

#[test]
fn single_mode_trims_an_over_full_value() {
    let u = user(S { faq: vec!["ship", "pay"], ..S::default() });
    assert_eq!(u.state().faq, ["ship"]);
}

#[test]
fn tab_moves_through_headers_and_open_panels_and_arrows_do_nothing() {
    // APG "TAB moves focus between headers and displayed inputs"; S1; no arrow keys (APG removed them).
    let mut u = user(S { faq: vec!["ret"], ..S::default() });
    u.tab_to("Shipping");
    u.key(Key::ArrowDown);
    assert_eq!(u.focused().as_deref(), Some("Shipping"));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Returns"));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Link in Returns"));
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Payment"));
}

#[test]
fn disabled_item_and_disabled_accordion() {
    // BU "can disable one accordion item", "can disable the whole accordion"; S1.
    let mut u = user(S { item_disabled: true, ..S::default() });
    u.click("Returns");
    u.at("Returns", Action::Click);
    assert!(u.state().faq.is_empty());
    u.tab_to("Shipping");
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("Payment"));
    let mut u = user(S { all_disabled: true, ..S::default() });
    for name in ["Shipping", "Returns", "Payment"] {
        u.click(name);
        assert!(trigger(&u, name).accesskit_node().is_disabled());
    }
    assert!(u.state().faq.is_empty());
}

#[test]
fn fast_clicking_an_accordion() {
    let mut u = user(S { multiple: true, ..S::default() });
    for _ in 0..25 {
        u.click("Payment");
    }
    assert_eq!(u.state().faq, ["pay"], "odd number of clicks: open");
    assert_eq!(u.state().changes.len(), 25);
}

// --- Separator -------------------------------------------------------------------------------

#[test]
fn separator_is_exposed_or_decorative() {
    // RAC/BU role separator; aria-orientation only when vertical (RAC, Radix); Radix decorative.
    let u = user(S::default());
    let sep = u.get_by_role(Role::Splitter).accesskit_node();
    assert_eq!(sep.data().orientation(), None);
    assert!(!sep.data().supports_action(Action::Focus), "not focusable");
    let u = user(S { decorative: true, ..S::default() });
    assert!(u.query_all_by_role(Role::Splitter).all(|n| n.accesskit_node().data().is_hidden()));
    let _ = Orientation::Vertical;
}

#[test]
fn screen_reader_expand_and_collapse() {
    // UIA ExpandCollapse pattern / AT-SPI: Expand opens, Collapse closes, each once; a
    // non-collapsible open header offers no Collapse.
    let mut u = user(S::default());
    u.at("Details", Action::Expand);
    assert!(u.state().open);
    u.at("Details", Action::Expand);
    assert_eq!(u.state().toggles, 1, "Expand on an open disclosure does nothing");
    assert!(trigger(&u, "Details").accesskit_node().data().supports_action(Action::Collapse));
    u.at("Details", Action::Collapse);
    assert!(!u.state().open);
    let mut u = user(S { not_collapsible: true, ..S::default() });
    u.at("Returns", Action::Expand);
    assert_eq!(u.state().faq, ["ret"]);
    assert!(!trigger(&u, "Returns").accesskit_node().data().supports_action(Action::Collapse));
    u.at("Returns", Action::Collapse);
    assert_eq!(u.state().faq, ["ret"]);
}

#[test]
fn screen_reader_expand_on_a_disabled_disclosure_does_nothing() {
    let mut u = user(S { disabled: true, ..S::default() });
    u.at("Details", Action::Expand);
    assert!(!u.state().open);
}
