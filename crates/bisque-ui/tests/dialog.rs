//! Dialog, AlertDialog and Popover: APG dialog-modal and alertdialog, ported cases from Radix,
//! Base UI, React Aria/Spectrum and Ariakit (docs/changes/0018), plus battle tests.

use bisque_test::User;
use bisque_ui::core::layer::DismissReason;
use bisque_ui::{Button, Dialog};
use egui::accesskit::{Action, HasPopup, Role};
use egui::{Key, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    dialog: bool,
    alert: bool,
    popover: bool,
    /// The popover traps focus.
    modal_popover: bool,
    /// The dialog has no title and no label (named by its trigger).
    untitled: bool,
    /// The dialog shows only text.
    text_only: bool,
    /// The dialog refuses every dismissal.
    veto: bool,
    /// The trigger "Edit" is disabled.
    disabled_trigger: bool,
    deleted: usize,
    saved: usize,
    closed: usize,
    dismissed: Vec<(&'static str, DismissReason)>,
    page_presses: Vec<String>,
}

fn btn(ui: &mut egui::Ui, label: &str, disabled: bool) -> (egui::Response, bool) {
    let out = Button::new(label).disabled(disabled).show(ui, |ui, _| {
        egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(label));
    });
    (out.response, out.pressed.is_some())
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    let ctx = ui.ctx().clone();
    ui.horizontal(|ui| {
        for l in ["Before"] {
            if btn(ui, l, false).1 {
                s.page_presses.push(l.into());
            }
        }
        let (edit, p) = btn(ui, "Edit", s.disabled_trigger);
        if p {
            s.dialog = true;
        }
        let (del, p) = btn(ui, "Delete file", false);
        if p {
            s.alert = true;
        }
        let (info, p) = btn(ui, "Info", false);
        if p {
            s.popover = !s.popover;
        }
        if btn(ui, "After", false).1 {
            s.page_presses.push("After".into());
        }

        let (untitled, text_only, veto) = (s.untitled, s.text_only, s.veto);
        let mut d = Dialog::new("edit", &mut s.dialog).trigger(&edit);
        if veto {
            d = d.prevent_dismiss(|_| true);
        }
        let out = d.show(&ctx, |ui, parts| {
            if !untitled {
                parts.title(ui, "Edit profile", |ui| ui.heading("Edit profile"));
            }
            parts.description(ui, "Change your name.", |ui| ui.label("Change your name."));
            if text_only {
                return 0;
            }
            if btn(ui, "Save", false).1 {
                parts.request_close();
                return 1;
            }
            parts.close(ui, "Close", |ui, _| ui.label("Close"));
            0
        });
        s.saved += out.inner.unwrap_or(0);
        s.closed += usize::from(out.closed);
        if let Some(r) = out.dismissed {
            s.dismissed.push(("dialog", r));
        }

        let out = Dialog::alert("delete", &mut s.alert).trigger(&del).show(&ctx, |ui, parts| {
            parts.title(ui, "Delete file?", |ui| ui.heading("Delete file?"));
            parts.description(ui, "This can't be undone.", |ui| ui.label("This can't be undone."));
            parts.description(ui, "The file is shared.", |ui| ui.label("The file is shared."));
            let deleted = btn(ui, "Delete", false).1;
            if deleted {
                parts.request_close();
            }
            parts.cancel(ui, "Cancel", |ui, _| ui.label("Cancel"));
            deleted
        });
        s.deleted += usize::from(out.inner == Some(true));
        if let Some(r) = out.dismissed {
            s.dismissed.push(("alert", r));
        }

        let out = Dialog::popover("info", &mut s.popover).trigger(&info).modal(s.modal_popover).show(&ctx, |ui, _| {
            btn(ui, "P1", false);
            btn(ui, "P2", false);
        });
        if let Some(r) = out.dismissed {
            s.dismissed.push(("popover", r));
        }
    });
}

fn user(s: S) -> User<'static, S> {
    let h = Harness::builder().with_size(egui::vec2(700.0, 400.0)).build_ui_state(scene, s);
    bisque_ui::install(&h.ctx);
    let mut u = User::new(h);
    u.settle();
    u
}

const OUTSIDE: Pos2 = Pos2::new(690.0, 390.0);

fn dialog_node<'u>(u: &'u User<'_, S>, role: Role) -> egui_kittest::Node<'u> {
    u.get_by_role(role)
}

fn open_with_keyboard(u: &mut User<'_, S>, trigger: &str) {
    u.tab_to(trigger);
    u.key(Key::Enter);
    u.settle();
}

#[test]
fn the_trigger_says_it_opens_a_dialog_and_controls_it_only_while_open() {
    // RX "should not reference a non-existent element while closed" / "should reference the
    // rendered content while open"; BU popupConformance aria-haspopup / aria-expanded.
    let mut u = user(S::default());
    for name in ["Edit", "Delete file", "Info"] {
        let t = u.find(name).accesskit_node();
        assert_eq!(t.data().has_popup(), Some(HasPopup::Dialog), "{name}");
        assert_eq!(t.data().is_expanded(), Some(false), "{name}");
        assert!(t.data().controls().is_empty(), "{name}");
    }
    u.click("Edit");
    u.settle();
    let d = dialog_node(&u, Role::Dialog).accesskit_node().locate().0;
    let t = u.find("Edit").accesskit_node();
    assert_eq!(t.data().is_expanded(), Some(true));
    assert_eq!(t.data().controls(), [d]);
    u.key(Key::Escape);
    u.settle();
    let t = u.find("Edit").accesskit_node();
    assert_eq!((t.data().is_expanded(), t.data().controls().is_empty()), (Some(false), true));
}

#[test]
fn the_title_names_it_and_descriptions_describe_it() {
    // RX "should reference `Title` and `Description` when they are rendered", "should
    // reference every rendered `Description`"; APG aria-labelledby, aria-describedby.
    let mut u = user(S::default());
    u.click("Delete file");
    u.settle();
    let n = dialog_node(&u, Role::AlertDialog).accesskit_node();
    assert_eq!(n.label().as_deref(), Some("Delete file?"));
    assert_eq!(n.data().labelled_by().len(), 1);
    assert_eq!(n.data().described_by().len(), 2);
    assert_eq!(n.data().description(), Some("This can't be undone. The file is shared."));
    assert!(n.data().is_modal());
    let title = u.get_by_role(Role::Heading).accesskit_node();
    assert_eq!(n.data().labelled_by(), [title.locate().0]);
}

#[test]
fn without_a_title_the_trigger_names_it() {
    // RAC "should get default aria label from trigger", "labels a standalone popover by its
    // trigger"; RX "should not set `aria-labelledby` when no `Title` is rendered".
    let mut u = user(S { untitled: true, ..S::default() });
    u.click("Edit");
    u.settle();
    let n = dialog_node(&u, Role::Dialog).accesskit_node();
    assert_eq!(n.label().as_deref(), Some("Edit"));
    u.key(Key::Escape);
    u.settle();
    u.click("Info");
    u.settle();
    assert_eq!(dialog_node(&u, Role::Dialog).accesskit_node().label().as_deref(), Some("Info"));
}

#[test]
fn the_screen_reader_hears_the_name_role_and_message() {
    let mut u = user(S::default());
    open_with_keyboard(&mut u, "Delete file");
    let spoken = u.spoken().join(" | ");
    assert!(spoken.contains("Delete file?, alert dialog"), "{spoken}");
    assert!(spoken.contains("This can't be undone."), "{spoken}");
    assert_eq!(u.focused().as_deref(), Some("Cancel"));
}

#[test]
fn a_dialog_focuses_its_first_part_and_an_alert_dialog_its_cancel() {
    // RX "should focus the close button" (first tabbable); RX AlertDialog "should focus the
    // cancel button"; AK "starts on Cancel"; APG alertdialog.
    let mut u = user(S::default());
    open_with_keyboard(&mut u, "Edit");
    assert_eq!(u.focused().as_deref(), Some("Save"));
    u.key(Key::Escape);
    u.settle();
    open_with_keyboard(&mut u, "Delete file");
    assert_eq!(u.focused().as_deref(), Some("Cancel"), "not Delete, which comes first");
    // Also when opened with the pointer.
    u.key(Key::Escape);
    u.settle();
    u.click("Delete file");
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Cancel"));
}

#[test]
fn a_dialog_with_nothing_focusable_focuses_itself() {
    // BU "focuses the popup and keeps focus on it on Tab when it has nothing tabbable"; S1
    // "auto focuses the dialog itself if there is no focusable child".
    let mut u = user(S { text_only: true, ..S::default() });
    open_with_keyboard(&mut u, "Edit");
    assert_eq!(u.focused_role(), Some(Role::Dialog));
    u.tab();
    assert_eq!(u.focused_role(), Some(Role::Dialog));
    u.key(Key::Escape);
    u.settle();
    assert_eq!(u.focused().as_deref(), Some("Edit"));
}

#[test]
fn close_and_cancel_parts_close_it_and_focus_goes_back() {
    // BU DialogClose; S1 DialogTrigger "should restore focus to the trigger"; AK "closes from
    // the dismiss button".
    let mut u = user(S::default());
    open_with_keyboard(&mut u, "Edit");
    u.tab_to("Close");
    u.key(Key::Enter);
    u.settle();
    assert!(!u.state().dialog);
    assert_eq!(u.state().closed, 1);
    assert!(u.state().dismissed.is_empty(), "a close part is not a dismissal");
    assert_eq!(u.focused().as_deref(), Some("Edit"));
    // request_close from your own button.
    open_with_keyboard(&mut u, "Edit");
    u.key(Key::Enter); // Save, focused first
    u.settle();
    assert_eq!((u.state().dialog, u.state().saved), (false, 1));
    assert_eq!(u.focused().as_deref(), Some("Edit"));
    // The alert's cancel.
    open_with_keyboard(&mut u, "Delete file");
    u.key(Key::Space);
    u.settle();
    assert_eq!((u.state().alert, u.state().deleted), (false, 0));
    assert_eq!(u.focused().as_deref(), Some("Delete file"));
    // The alert's action.
    u.click("Delete file");
    u.settle();
    u.click("Delete");
    u.settle();
    assert_eq!((u.state().alert, u.state().deleted), (false, 1));
}

#[test]
fn escape_closes_a_dialog_and_an_alert_dialog() {
    // APG "escape closes dialog", "escape closes alertdialog"; Radix and Base UI close an
    // alert dialog on Escape too; AK "closes on Escape without deleting".
    let mut u = user(S::default());
    for (trigger, which) in [("Edit", "dialog"), ("Delete file", "alert")] {
        open_with_keyboard(&mut u, trigger);
        u.key(Key::Escape);
        u.settle();
        assert!(!u.state().dialog && !u.state().alert);
        assert_eq!(u.state().dismissed.last(), Some(&(which, DismissReason::Escape)));
        assert_eq!(u.focused().as_deref(), Some(trigger));
    }
    assert_eq!(u.state().deleted, 0);
}

#[test]
fn a_press_outside_closes_a_dialog_but_not_an_alert_dialog() {
    // BU AlertDialog "does not close when the backdrop is clicked"; S1 "dismissable modals can
    // be closed by clicking outside"; the page below gets nothing.
    let mut u = user(S::default());
    u.click("Edit");
    u.settle();
    u.click_at(OUTSIDE);
    u.settle();
    assert!(!u.state().dialog);
    assert_eq!(u.state().dismissed.last(), Some(&("dialog", DismissReason::OutsidePress)));
    u.click("Delete file");
    u.settle();
    u.click_at(OUTSIDE);
    u.click_at(u.rect("After").center());
    u.settle();
    assert!(u.state().alert, "an alert dialog must be answered");
    assert!(u.state().page_presses.is_empty(), "the page below is inert");
    assert_eq!(u.focused().as_deref(), Some("Cancel"));
}

#[test]
fn right_click_outside_does_nothing() {
    // BU "does not close on a right-button outside press".
    let mut u = user(S::default());
    u.click("Edit");
    u.settle();
    u.press_at(OUTSIDE, egui::PointerButton::Secondary);
    u.release_at(OUTSIDE, egui::PointerButton::Secondary);
    u.settle();
    assert!(u.state().dialog);
}

#[test]
fn tab_and_shift_tab_stay_inside_a_modal_dialog() {
    // APG "tab changes focus within dialog", "shift tab changes focus within dialog".
    let mut u = user(S::default());
    open_with_keyboard(&mut u, "Delete file");
    let mut seen = Vec::new();
    for _ in 0..4 {
        u.tab();
        seen.push(u.focused().unwrap_or_default());
    }
    assert_eq!(seen, ["Delete", "Cancel", "Delete", "Cancel"]);
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Delete"));
    u.shift_tab();
    assert_eq!(u.focused().as_deref(), Some("Cancel"));
}

#[test]
fn a_vetoed_dialog_stays_open_but_its_close_part_still_closes_it() {
    // BU "reports every close request while `open={true}` keeps the popup open".
    let mut u = user(S { veto: true, ..S::default() });
    u.click("Edit");
    u.settle();
    u.key(Key::Escape);
    u.click_at(OUTSIDE);
    u.settle();
    assert!(u.state().dialog);
    u.click("Close");
    u.settle();
    assert!(!u.state().dialog);
}

#[test]
fn a_disabled_trigger_does_not_open() {
    // BU DialogTrigger "prop: disabled".
    let mut u = user(S { disabled_trigger: true, ..S::default() });
    u.click("Edit");
    u.at("Edit", Action::Click);
    u.settle();
    assert!(!u.state().dialog);
}

#[test]
fn screen_reader_click_opens_and_closes() {
    let mut u = user(S::default());
    u.at("Edit", Action::Click);
    u.settle();
    assert!(u.state().dialog);
    assert_eq!(u.focused().as_deref(), Some("Save"));
    u.at("Close", Action::Click);
    assert!(!u.state().dialog);
    assert_eq!(u.focused().as_deref(), Some("Edit"), "nothing was focused when it opened: back to the trigger");
}

#[test]
fn a_popover_toggles_on_its_trigger() {
    // BU "should close when the anchor is clicked twice"; S1 "popovers should be closeable by
    // clicking their trigger while they are open"; RX popover aria-controls only while open.
    let mut u = user(S::default());
    u.click("Info");
    u.settle();
    assert!(u.state().popover);
    let p = dialog_node(&u, Role::Dialog).accesskit_node();
    assert!(!p.data().is_modal());
    assert_eq!(u.find("Info").accesskit_node().data().controls(), [p.locate().0]);
    assert_eq!(u.focused().as_deref(), Some("P1"));
    u.click("Info");
    u.settle();
    assert!(!u.state().popover, "a press on the trigger toggles, it doesn't close and reopen");
    assert!(u.find("Info").accesskit_node().data().controls().is_empty());
    // By keyboard, the same.
    open_with_keyboard(&mut u, "Info");
    assert!(u.state().popover);
    assert_eq!(u.focused().as_deref(), Some("P1"));
}

#[test]
fn a_popover_closes_on_escape_outside_press_and_tabbing_out() {
    // AK "closes the live popover on Escape", "on a click outside"; BU "moves focus to the
    // element following the trigger ... when tabbing forward from the open popup".
    let mut u = user(S::default());
    open_with_keyboard(&mut u, "Info");
    u.key(Key::Escape);
    u.settle();
    assert!(!u.state().popover);
    assert_eq!(u.focused().as_deref(), Some("Info"));

    open_with_keyboard(&mut u, "Info");
    u.click_at(OUTSIDE);
    u.settle();
    assert!(!u.state().popover);

    open_with_keyboard(&mut u, "Info");
    u.tab(); // P2
    u.tab(); // out: the element after the trigger
    u.settle();
    assert!(!u.state().popover);
    assert_eq!(u.focused().as_deref(), Some("After"));
    assert_eq!(u.state().dismissed.last(), Some(&("popover", DismissReason::FocusOutside)));
}

#[test]
fn a_modal_popover_traps_focus_and_blocks_the_page() {
    // BU PopoverRoot "prop: modal"; RX "mounts focus guards when modal".
    let mut u = user(S { modal_popover: true, ..S::default() });
    open_with_keyboard(&mut u, "Info");
    assert!(dialog_node(&u, Role::Dialog).accesskit_node().data().is_modal());
    u.tab();
    u.tab();
    assert_eq!(u.focused().as_deref(), Some("P1"));
    u.click_at(u.rect("After").center());
    u.settle();
    assert!(u.state().page_presses.is_empty());
}

#[test]
fn fast_toggling_never_leaves_it_half_open() {
    let mut u = user(S::default());
    for i in 0..30 {
        let t = ["Edit", "Delete file", "Info"][i % 3];
        u.click(t);
        u.frames(1);
        u.key(Key::Escape);
        u.frames(1);
    }
    u.settle();
    assert!(!u.state().dialog && !u.state().alert && !u.state().popover);
    assert!(!bisque_ui::overlay::any_open(&u.harness().ctx));
    // The page works: nothing left modal.
    u.click("After");
    u.settle();
    assert_eq!(u.state().page_presses, ["After"]);
    assert_eq!(u.focused().as_deref(), Some("After"));
}

#[test]
fn random_use_keeps_one_consistent_state() {
    // Model test: random keys, clicks and AT actions; after each, the open flags, the tree and
    // focus agree.
    for seed in 1..=6u64 {
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let mut u = user(S::default());
        for step in 0..60 {
            match next() % 9 {
                0 => u.key(Key::Escape),
                1 => u.tab(),
                2 => u.shift_tab(),
                3 => u.key(Key::Enter),
                4 => u.click_at(OUTSIDE),
                5 => {
                    let t = ["Edit", "Delete file", "Info", "After"][(next() % 4) as usize];
                    if u.exists(t) {
                        u.click(t);
                    }
                }
                6 => {
                    let t = ["Close", "Cancel", "Save", "P1"][(next() % 4) as usize];
                    if u.exists(t) {
                        u.at(t, Action::Click);
                    }
                }
                7 => u.key(Key::Space),
                _ => u.frames(1),
            }
            u.settle();
            let s = u.state();
            let (d, a, p) = (s.dialog, s.alert, s.popover);
            let ctx = format!("seed {seed} step {step}");
            assert!(!(d && a), "two modal dialogs from one page: {ctx}");
            assert_eq!(u.query_by_role(Role::AlertDialog).is_some(), a, "{ctx}");
            assert_eq!(u.find("Edit").accesskit_node().data().is_expanded(), Some(d), "{ctx}");
            assert_eq!(u.find("Delete file").accesskit_node().data().is_expanded(), Some(a), "{ctx}");
            if a {
                assert!(matches!(u.focused().as_deref(), Some("Delete" | "Cancel")), "focus left the alert: {ctx} {:?}", u.focused());
            }
            if d && !a {
                assert!(matches!(u.focused().as_deref(), Some("Save" | "Close")), "focus left the dialog: {ctx} {:?}", u.focused());
            }
            if !d && !a && !p {
                assert!(!bisque_ui::overlay::any_open(&u.harness().ctx), "{ctx}");
            }
        }
    }
}
