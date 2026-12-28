//! Battle tests for the overlay host, focus manager, announcer, AT actions and hover driver
//! (Phase 1 step 5). Sources: APG dialog (modal) and popover patterns, WCAG 2.2 (2.1.2, 2.4.3,
//! 2.4.7, 4.1.2, 1.4.13), Radix DismissableLayer/FocusScope/Presence, React Aria FocusScope and
//! useOverlay, and egui hazards (call order is Tab order, layers brought to front on click,
//! multi-pass frames, widgets that stop being shown). See `spec/test-matrix.md`.

use bisque_ui::core::layer::DismissReason;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::{announce, AtActions, Button, Combobox, Item, Overlay, OverlayState, Politeness, SetValue};
use egui::accesskit::{Action, ActionData, ActionRequest, Role};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Response};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

#[derive(Default)]
struct S {
    dialog: bool,
    popover: bool,
    nested: bool,
    alert: bool,
    anim: f32,
    combobox: bool,
    fruit: Option<usize>,
    items: Vec<Item<usize>>,
    /// The popover's owner stops calling `show` (a tab switched, a panel collapsed).
    hide_popover: bool,
    /// The popover is a panel that stays open when focus or a press goes elsewhere.
    sticky_popover: bool,
    discard: bool,
    pressed: Vec<String>,
    dismissals: Vec<(&'static str, DismissReason)>,
    dialog_state: Option<OverlayState>,
    app_keys: Vec<Key>,
    /// The dialog shows only text: nothing inside can take focus.
    empty_dialog: bool,
    /// "Open dialog" is no longer drawn (removed while the dialog is open).
    remove_trigger: bool,
    /// "Open dialog" is disabled.
    disable_trigger: bool,
    /// Give the dialog `initial_focus` = the widget with this label (ids from last frame).
    initial: Option<&'static str>,
    /// Each button's id and state, by label (last frame).
    ids: std::collections::HashMap<String, egui::Id>,
    states: std::collections::HashMap<String, bisque_ui::ButtonState>,
    /// "P2" in the popover opens the dialog and closes the popover (a menu item opening a dialog).
    p2_opens_dialog: bool,
    /// Pressing "First" removes it (the focused widget disappears inside the dialog).
    first_removes_itself: bool,
    first_gone: bool,
    /// "More" is disabled.
    disable_more: bool,
    /// The dialog refuses every dismissal.
    veto: bool,
    /// `final_focus` for the dialog, by label.
    final_target: Option<&'static str>,
    /// A second, unrelated modal dialog ("Second", with button "S1"), opened by the app.
    second: bool,
    /// The popover opens without taking focus (hover cards, tooltips).
    popover_no_focus: bool,
    /// The popover animates out over this many seconds.
    popover_anim: f32,
    /// A toast area (button "Toast") that never counts as outside.
    toast: bool,
    toast_exempt: bool,
    /// A scrollable page area and its offset.
    scroll_offset: f32,
    /// The alert dialog has no Escape (it must be answered).
    must_answer: bool,
}

/// A button; returns its response and whether it was pressed this frame (also logged).
fn btn(ui: &mut egui::Ui, s: &mut S, label: &str) -> (Response, bool) {
    btn_with(ui, s, label, false)
}

fn btn_with(ui: &mut egui::Ui, s: &mut S, label: &str, disabled: bool) -> (Response, bool) {
    let out = Button::new(label).disabled(disabled).show(ui, |ui, state| {
        egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(label));
        *state
    });
    s.ids.insert(label.to_string(), out.response.id);
    s.states.insert(label.to_string(), out.inner);
    if out.pressed.is_some() {
        s.pressed.push(label.to_string());
    }
    (out.response, out.pressed.is_some())
}

fn scene(ui: &mut egui::Ui, s: &mut S) {
    if s.discard {
        ui.ctx().request_discard("battle test: multi-pass");
    }
    let ctx = ui.ctx().clone();
    // One row along the top: the popover opens below it and covers none of it, the centered
    // dialog doesn't either.
    let open_popover = ui
        .horizontal(|ui| {
            btn(ui, s, "Before");
            if !s.remove_trigger && btn_with(ui, s, "Open dialog", s.disable_trigger).1 {
                s.dialog = true;
            }
            let (open_popover, toggled) = btn(ui, s, "Open popover");
            if toggled {
                s.popover = !s.popover;
            }
            btn(ui, s, "After");
            open_popover
        })
        .inner;
    // A scrollable area on the page (wheel under a modal must not scroll it).
    let out = egui::ScrollArea::vertical().id_salt("page scroll").max_height(60.0).show(ui, |ui| {
        for i in 0..30 {
            ui.label(format!("line {i}"));
        }
    });
    s.scroll_offset = out.state.clamped_offset().y;
    if s.toast {
        let area = egui::Area::new(egui::Id::unique("toast")).order(egui::Order::Foreground).fixed_pos(egui::pos2(380.0, 340.0)).show(ui.ctx(), |ui| {
            btn(ui, s, "Toast");
        });
        if s.toast_exempt {
            bisque_ui::host::keep_overlays_open_on(ui.ctx(), area.response.layer_id);
        }
    }

    // The popover is shown at the end of the UI, far from its trigger in call order (the hard
    // case for Tab order).
    if !s.hide_popover {
        let mut open = s.popover;
        let mut overlay = Overlay::popover("popover", &mut open).label("Options").trigger(&open_popover);
        if s.sticky_popover {
            overlay =
                overlay.layer(bisque_ui::core::layer::LayerConfig { focus_outside: false, outside_press: false, ..bisque_ui::core::layer::LayerConfig::POPUP });
        }
        if s.popover_no_focus {
            overlay =
                overlay.focus(bisque_ui::core::focus_scope::FocusScopeConfig { auto_focus: false, ..bisque_ui::core::focus_scope::FocusScopeConfig::POPUP });
        }
        let mut item_opens_dialog = false;
        let out = overlay.animation(s.popover_anim).show(&ctx, |ui, _| {
            btn(ui, s, "P1");
            item_opens_dialog = btn(ui, s, "P2").1 && s.p2_opens_dialog;
        });
        if item_opens_dialog {
            open = false;
            s.dialog = true;
        }
        s.popover = open;
        if let Some(r) = out.dismissed {
            s.dismissals.push(("popover", r));
        }
    }

    let mut open = s.dialog;
    let mut close = false;
    let mut overlay = if s.alert { Overlay::alert_dialog("dialog", &mut open) } else { Overlay::dialog("dialog", &mut open) };
    if let Some(id) = s.initial.and_then(|l| s.ids.get(l)) {
        overlay = overlay.initial_focus(*id);
    }
    if let Some(id) = s.final_target.and_then(|l| s.ids.get(l)) {
        overlay = overlay.final_focus(*id);
    }
    if s.alert {
        overlay = overlay.description("Delete the file? This can't be undone.");
    }
    if s.must_answer {
        overlay = overlay.layer(bisque_ui::core::layer::LayerConfig { escape: false, ..bisque_ui::core::layer::LayerConfig::ALERT_DIALOG });
    }
    let veto = s.veto;
    overlay = overlay.prevent_dismiss(move |_| veto);
    let out = overlay.label("Settings").animation(s.anim).show(&ctx, |ui, state| {
        s.dialog_state = Some(*state);
        if s.empty_dialog {
            ui.label("Saved. Press Escape to close.");
            return;
        }
        if !s.first_gone && btn(ui, s, "First").1 && s.first_removes_itself {
            s.first_gone = true;
        }
        let disable_more = s.disable_more;
        let (more, toggled) = btn_with(ui, s, "More", disable_more);
        if toggled {
            s.nested = !s.nested;
        }
        if s.combobox {
            let items = std::mem::take(&mut s.items);
            Combobox::new("Fruit", &items, &mut s.fruit).show(ui, &mut Wireframe);
            s.items = items;
        }
        if btn(ui, s, "Close").1 {
            close = true;
        }
        let mut nested = s.nested;
        let n = Overlay::popover("nested", &mut nested).label("More options").trigger(&more).show(&ctx, |ui, _| {
            btn(ui, s, "N1");
            btn(ui, s, "N2");
        });
        s.nested = nested;
        if let Some(r) = n.dismissed {
            s.dismissals.push(("nested", r));
        }
    });
    s.dialog = open && !close;
    if !s.dialog {
        s.nested = false;
    }
    if out.inner.is_none() {
        s.dialog_state = None;
    }
    if let Some(r) = out.dismissed {
        s.dismissals.push(("dialog", r));
    }
    let mut second = s.second;
    Overlay::dialog("second", &mut second).label("Second").show(&ctx, |ui, _| {
        btn(ui, s, "S1");
    });
    s.second = second;
    // A second trigger drawn *after* the dialog (a status bar button): egui strips its focus
    // while last frame's modal layer still covers it.
    if btn(ui, s, "Late").1 {
        s.dialog = true;
    }
    let keys: Vec<Key> = ui.input(|i| {
        i.events
            .iter()
            .filter_map(|e| match e {
                Event::Key { key, pressed: true, .. } => Some(*key),
                _ => None,
            })
            .collect()
    });
    s.app_keys.extend(keys);
}

fn harness(setup: impl FnOnce(&mut S)) -> Harness<'static, S> {
    let mut state = S { items: ["Apple", "Banana", "Cherry"].iter().enumerate().map(|(i, l)| Item::new(i, *l)).collect(), ..S::default() };
    setup(&mut state);
    let mut h = Harness::builder().with_size(egui::vec2(500.0, 400.0)).with_step_dt(1.0 / 60.0).build_ui_state(scene, state);
    bisque_ui::install(&h.ctx);
    run(&mut h);
    h
}

fn run(h: &mut Harness<'_, S>) {
    if h.state().discard || h.state().anim > 0.0 || h.state().popover_anim > 0.0 {
        // Frames that keep asking for more (a discard, an animation): a few, not "until quiet".
        h.run_steps(3);
    } else {
        h.run();
    }
    bisque_test::assert_accessible(&h.root().accesskit_node());
}

fn focused_label(h: &Harness<'_, S>) -> Option<String> {
    let id = h.ctx.memory(|m| m.focused())?.accesskit_id();
    h.query_by(|n| n.locate().0 == id).and_then(|n| n.accesskit_node().label())
}

fn key(h: &mut Harness<'_, S>, k: Key) {
    h.key_press(k);
    run(h);
}

fn shift_tab(h: &mut Harness<'_, S>) {
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    run(h);
}

fn rect(h: &Harness<'_, S>, label: &str) -> egui::Rect {
    h.get_by_role_and_label(Role::Button, label).rect()
}

fn exists(h: &Harness<'_, S>, label: &str) -> bool {
    h.query_by_role_and_label(Role::Button, label).is_some()
}

/// Click at `pos`; afterwards `pressed` lists what that click pressed.
fn click_at(h: &mut Harness<'_, S>, pos: Pos2) {
    h.state_mut().pressed.clear();
    h.event(Event::PointerMoved(pos));
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    run(h);
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    run(h);
}

fn click(h: &mut Harness<'_, S>, label: &str) {
    let at = rect(h, label).center();
    click_at(h, at);
}

/// Focus `label` by Tab from nothing (keyboard modality).
fn tab_to(h: &mut Harness<'_, S>, label: &str) {
    h.ctx.memory_mut(|m| {
        if let Some(f) = m.focused() {
            m.surrender_focus(f);
        }
    });
    for _ in 0..12 {
        key(h, Key::Tab);
        if focused_label(h).as_deref() == Some(label) {
            return;
        }
    }
    panic!("couldn't Tab to {label}, at {:?}", focused_label(h));
}

fn open_dialog_by_keyboard(h: &mut Harness<'_, S>) {
    tab_to(h, "Open dialog");
    key(h, Key::Enter);
    assert!(h.state().dialog);
}

// --- dialog: focus (APG dialog, WCAG 2.1.2 / 2.4.3) ----------------------------------------------------

#[test]
fn apg_dialog_moves_focus_inside_on_open() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    assert_eq!(focused_label(&h).as_deref(), Some("First"));
}

#[test]
fn apg_dialog_traps_tab_and_shift_tab() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    let mut seen = Vec::new();
    for _ in 0..6 {
        key(&mut h, Key::Tab);
        seen.push(focused_label(&h).unwrap_or_default());
    }
    assert_eq!(seen, ["More", "Close", "First", "More", "Close", "First"]);
    shift_tab(&mut h);
    assert_eq!(focused_label(&h).as_deref(), Some("Close"), "Shift+Tab wraps backwards");
}

#[test]
fn apg_escape_closes_the_dialog_and_returns_focus_to_the_trigger() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    key(&mut h, Key::Tab);
    key(&mut h, Key::Escape);
    assert!(!h.state().dialog);
    assert_eq!(h.state().dismissals, [("dialog", DismissReason::Escape)]);
    assert_eq!(focused_label(&h).as_deref(), Some("Open dialog"));
}

#[test]
fn closing_with_a_button_returns_focus_too() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    key(&mut h, Key::Tab);
    key(&mut h, Key::Tab);
    assert_eq!(focused_label(&h).as_deref(), Some("Close"));
    key(&mut h, Key::Enter);
    assert!(!h.state().dialog);
    assert_eq!(focused_label(&h).as_deref(), Some("Open dialog"));
}

#[test]
fn escape_is_not_leaked_to_the_app_when_it_closes_a_dialog() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    h.state_mut().app_keys.clear();
    key(&mut h, Key::Escape);
    assert!(!h.state().app_keys.contains(&Key::Escape));
    key(&mut h, Key::Escape);
    assert!(h.state().app_keys.contains(&Key::Escape), "no layer open: the app gets it");
}

// --- dialog: the page below is inert ------------------------------------------------------------------

#[test]
fn a_click_on_the_page_below_a_modal_does_not_activate_it() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    let before = rect(&h, "Before");
    click_at(&mut h, before.center());
    assert!(!h.state().pressed.contains(&"Before".to_string()));
    assert!(!h.state().dialog, "a press outside a dialog closes it (Radix)");
    assert_eq!(h.state().dismissals, [("dialog", DismissReason::OutsidePress)]);
}

#[test]
fn the_page_is_interactive_again_right_after_close() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    key(&mut h, Key::Escape);
    click(&mut h, "Before");
    assert_eq!(h.state().pressed, ["Before"]);
    assert!(!bisque_ui::overlay::any_open(&h.ctx));
}

#[test]
fn dialog_semantics_role_name_modal() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    let d = h.get_by_role_and_label(Role::Dialog, "Settings");
    assert!(d.accesskit_node().is_modal());
}

// --- alert dialog ---------------------------------------------------------------------------------

#[test]
fn apg_alert_dialog_ignores_outside_presses_and_closes_on_escape() {
    // APG alertdialog uses the modal dialog's keys (Escape closes); Radix AlertDialog blocks
    // only outside interaction.
    let mut h = harness(|s| s.alert = true);
    open_dialog_by_keyboard(&mut h);
    assert!(h.query_by_role(Role::AlertDialog).is_some());
    click_at(&mut h, Pos2::new(490.0, 390.0));
    assert!(h.state().dialog);
    assert!(h.state().dismissals.is_empty());
    assert!(focused_label(&h).is_some_and(|l| ["First", "More", "Close"].contains(&l.as_str())), "focus stays inside: {:?}", focused_label(&h));
    key(&mut h, Key::Escape);
    assert!(!h.state().dialog);
    assert_eq!(h.state().dismissals, [("dialog", DismissReason::Escape)]);
    assert_eq!(focused_label(&h).as_deref(), Some("Open dialog"));
}

#[test]
fn a_must_answer_alert_dialog_keeps_escape_and_pulls_focus_back_in() {
    // With Escape turned off, egui still drops focus on Escape; the trap puts it back.
    let mut h = harness(|s| {
        s.alert = true;
        s.must_answer = true;
    });
    open_dialog_by_keyboard(&mut h);
    key(&mut h, Key::Escape);
    assert!(h.state().dialog);
    assert!(focused_label(&h).is_some_and(|l| ["First", "More", "Close"].contains(&l.as_str())), "focus pulled back in: {:?}", focused_label(&h));
}

#[test]
fn focus_that_is_lost_in_a_dialog_comes_back_to_where_it_was() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    key(&mut h, Key::Tab);
    let at = focused_label(&h);
    assert_ne!(at.as_deref(), Some("First"));
    h.ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
    run(&mut h);
    assert_eq!(focused_label(&h), at, "not to the first one");
}

// --- nesting: Escape and presses go to the right layer ----------------------------------------------------

fn open_nested(h: &mut Harness<'_, S>) {
    open_dialog_by_keyboard(h);
    key(h, Key::Tab);
    key(h, Key::Enter);
    assert!(h.state().nested);
    assert_eq!(focused_label(h).as_deref(), Some("N1"));
}

#[test]
fn radix_escape_closes_only_the_top_layer() {
    let mut h = harness(|_| {});
    open_nested(&mut h);
    key(&mut h, Key::Escape);
    assert!(!h.state().nested);
    assert!(h.state().dialog);
    assert_eq!(focused_label(&h).as_deref(), Some("More"), "back to the nested popover's trigger");
    key(&mut h, Key::Escape);
    assert!(!h.state().dialog);
    assert_eq!(focused_label(&h).as_deref(), Some("Open dialog"));
}

#[test]
fn radix_a_press_in_a_child_popover_is_not_outside_its_dialog() {
    let mut h = harness(|_| {});
    open_nested(&mut h);
    click(&mut h, "N2");
    assert!(h.state().dialog && h.state().nested);
    assert_eq!(h.state().pressed, ["N2"]);
}

#[test]
fn radix_a_press_in_the_dialog_closes_only_the_child() {
    let mut h = harness(|_| {});
    open_nested(&mut h);
    click(&mut h, "First");
    assert!(h.state().dialog);
    assert!(!h.state().nested);
    assert_eq!(h.state().pressed, ["First"], "the press still activates what it landed on");
}

#[test]
fn the_child_stays_above_its_dialog_when_the_dialog_is_raised() {
    // egui raises an area when it is clicked or dragged (or the app calls move_to_top); a child
    // popover drawn over its dialog must stay on top, or clicks on it land in the dialog.
    let mut h = harness(|_| {});
    open_nested(&mut h);
    let n1 = rect(&h, "N1");
    let dialog_layer = h.ctx.layer_id_at(rect(&h, "First").center()).unwrap();
    assert_ne!(h.ctx.layer_id_at(n1.center()), Some(dialog_layer), "the child is drawn over the dialog");
    for _ in 0..3 {
        h.ctx.move_to_top(dialog_layer);
        run(&mut h);
        assert_ne!(h.ctx.layer_id_at(n1.center()), Some(dialog_layer));
    }
    click_at(&mut h, n1.center());
    assert_eq!(h.state().pressed, ["N1"]);
    assert!(h.state().dialog && h.state().nested);
}

#[test]
fn closing_the_dialog_closes_its_child_and_restores_once() {
    let mut h = harness(|_| {});
    open_nested(&mut h);
    h.state_mut().dialog = false; // closed by the app
    run(&mut h);
    run(&mut h);
    assert!(!h.state().nested);
    assert!(!exists(&h, "N1"));
    assert_eq!(focused_label(&h).as_deref(), Some("Open dialog"));
}

#[test]
fn focus_returns_to_a_trigger_drawn_after_the_dialog() {
    let mut h = harness(|_| {});
    tab_to(&mut h, "Late");
    key(&mut h, Key::Enter);
    assert!(h.state().dialog);
    key(&mut h, Key::Escape);
    assert!(!h.state().dialog);
    assert_eq!(focused_label(&h).as_deref(), Some("Late"));
    // And when the app closes it.
    key(&mut h, Key::Enter);
    assert!(h.state().dialog);
    h.state_mut().dialog = false;
    run(&mut h);
    assert_eq!(focused_label(&h).as_deref(), Some("Late"));
}

#[test]
fn escape_closes_the_top_layer_even_when_a_lower_one_is_drawn_first() {
    // A panel that stays open (drawn earlier in the frame) under a dialog opened by the app:
    // Escape is the dialog's, then the panel's.
    let mut h = harness(|s| s.sticky_popover = true);
    h.state_mut().popover = true;
    run(&mut h);
    h.state_mut().dialog = true;
    run(&mut h);
    run(&mut h);
    key(&mut h, Key::Escape);
    assert!(!h.state().dialog, "the dialog is on top");
    assert!(h.state().popover, "the panel below stays");
    key(&mut h, Key::Escape);
    assert!(!h.state().popover);
}

// --- combobox inside a dialog ---------------------------------------------------------------------------

#[test]
fn a_combobox_list_in_a_dialog_is_part_of_it() {
    let mut h = harness(|s| s.combobox = true);
    open_dialog_by_keyboard(&mut h);
    key(&mut h, Key::Tab);
    key(&mut h, Key::Tab);
    h.get_by_role(Role::EditableComboBox).focus();
    run(&mut h);
    key(&mut h, Key::ArrowDown);
    let cherry = h.get_by_role_and_label(Role::ListBoxOption, "Cherry").rect();
    click_at(&mut h, cherry.center());
    assert_eq!(h.state().fruit, Some(2), "the option click chose");
    assert!(h.state().dialog, "and was not an outside press for the dialog");
    // Escape: the open list first, then the dialog.
    key(&mut h, Key::ArrowDown);
    key(&mut h, Key::Escape);
    assert!(h.state().dialog);
    assert!(h.query_by_role(Role::ListBox).is_none());
    key(&mut h, Key::Escape);
    assert!(!h.state().dialog);
}

// --- popover (non-modal) ------------------------------------------------------------------------------

fn open_popover_by_keyboard(h: &mut Harness<'_, S>) {
    tab_to(h, "Open popover");
    key(h, Key::Enter);
    assert!(h.state().popover);
    assert_eq!(focused_label(h).as_deref(), Some("P1"));
}

#[test]
fn clicking_the_trigger_of_an_open_popover_closes_it_once() {
    let mut h = harness(|_| {});
    click(&mut h, "Open popover");
    assert!(h.state().popover);
    click(&mut h, "Open popover");
    assert!(!h.state().popover, "toggled closed, not closed by the outside press and reopened");
    assert!(h.state().dismissals.is_empty());
}

#[test]
fn react_aria_tab_out_of_a_popover_goes_after_its_trigger() {
    let mut h = harness(|_| {});
    open_popover_by_keyboard(&mut h);
    key(&mut h, Key::Tab);
    assert_eq!(focused_label(&h).as_deref(), Some("P2"));
    key(&mut h, Key::Tab);
    assert_eq!(focused_label(&h).as_deref(), Some("After"), "as if the popover followed its trigger");
    assert!(!h.state().popover, "focus left: it closed");
}

#[test]
fn react_aria_shift_tab_out_of_a_popover_goes_before_its_trigger() {
    let mut h = harness(|_| {});
    open_popover_by_keyboard(&mut h);
    shift_tab(&mut h);
    assert_eq!(focused_label(&h).as_deref(), Some("Open dialog"));
    assert!(!h.state().popover);
}

#[test]
fn focus_moved_elsewhere_by_assistive_technology_closes_the_popover() {
    let mut h = harness(|_| {});
    open_popover_by_keyboard(&mut h);
    h.get_by_role_and_label(Role::Button, "Before").focus();
    run(&mut h);
    run(&mut h);
    assert!(!h.state().popover);
    assert_eq!(h.state().dismissals, [("popover", DismissReason::FocusOutside)]);
    assert_eq!(focused_label(&h).as_deref(), Some("Before"), "focus stays where the user put it");
}

#[test]
fn an_outside_click_closes_the_popover_and_still_activates_what_was_clicked() {
    let mut h = harness(|_| {});
    click(&mut h, "Open popover");
    click(&mut h, "After");
    assert!(!h.state().popover);
    assert_eq!(h.state().pressed, ["After"], "non-modal: the page isn't blocked");
}

#[test]
fn an_overlay_whose_owner_stops_showing_it_is_cleaned_up() {
    let mut h = harness(|_| {});
    open_popover_by_keyboard(&mut h);
    h.state_mut().hide_popover = true;
    run(&mut h);
    run(&mut h);
    assert!(!bisque_ui::overlay::any_open(&h.ctx), "no stale layer left");
    assert_eq!(focused_label(&h).as_deref(), Some("Open popover"), "focus was inside: it goes back");
    key(&mut h, Key::Escape);
    click(&mut h, "Before");
    assert_eq!(h.state().pressed, ["Before"]);
}

// --- presence ------------------------------------------------------------------------------------------

#[test]
fn radix_presence_an_exiting_dialog_is_inert_and_hidden_then_unmounted() {
    let mut h = harness(|s| s.anim = 0.25);
    open_dialog_by_keyboard(&mut h);
    h.run_steps(30);
    assert_eq!(h.state().dialog_state.map(|s| s.presence), Some(1.0));
    key_once(&mut h, Key::Escape);
    let st = h.state().dialog_state.expect("still mounted while animating out");
    assert!(!st.open && st.presence > 0.0 && st.presence < 1.0, "{st:?}");
    assert_eq!(focused_label(&h).as_deref(), Some("Open dialog"), "focus returns at the start of the exit");
    assert!(h.get_by_role_and_label(Role::Dialog, "Settings").accesskit_node().is_hidden(), "hidden from AT while exiting");
    // The page is usable at once; the exiting dialog's buttons are not.
    let before = rect(&h, "Before");
    h.state_mut().pressed.clear();
    h.event(Event::PointerMoved(before.center()));
    h.event(Event::PointerButton { pos: before.center(), button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    h.event(Event::PointerButton { pos: before.center(), button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.step();
    assert_eq!(h.state().pressed, ["Before"]);
    h.run_steps(30);
    assert!(h.state().dialog_state.is_none(), "unmounted after the animation");
    assert!(h.query_by_role_and_label(Role::Dialog, "Settings").is_none());
}

#[test]
fn reopening_during_the_exit_animation_works() {
    let mut h = harness(|s| s.anim = 0.25);
    open_dialog_by_keyboard(&mut h);
    h.run_steps(30);
    key_once(&mut h, Key::Escape);
    h.step();
    key_once(&mut h, Key::Enter); // focus is back on "Open dialog"
    h.run_steps(30);
    let st = h.state().dialog_state.expect("open");
    assert!(st.open && st.presence == 1.0);
    assert_eq!(focused_label(&h).as_deref(), Some("First"));
}

fn key_once(h: &mut Harness<'_, S>, k: Key) {
    h.key_press(k);
    h.step();
    h.step();
}

// --- egui multi-pass --------------------------------------------------------------------------------------

#[test]
fn multi_pass_frames_open_trap_and_close_cleanly() {
    let mut h = harness(|s| s.discard = true);
    open_dialog_by_keyboard(&mut h);
    assert_eq!(focused_label(&h).as_deref(), Some("First"));
    key(&mut h, Key::Tab);
    assert_eq!(focused_label(&h).as_deref(), Some("More"));
    key(&mut h, Key::Escape);
    assert!(!h.state().dialog);
    assert_eq!(h.state().dismissals.len(), 1, "closed once: {:?}", h.state().dismissals);
    click(&mut h, "Before");
    assert_eq!(h.state().pressed, ["Before"]);
}

// --- announcer ---------------------------------------------------------------------------------------

#[derive(Default)]
struct A {
    say: Option<(String, Politeness)>,
}

fn announcer() -> Harness<'static, A> {
    let mut h = Harness::builder().with_step_dt(0.25).build_ui_state(
        |ui, s: &mut A| {
            ui.label("page");
            if let Some((text, p)) = s.say.take() {
                announce(ui.ctx(), text, p);
            }
        },
        A::default(),
    );
    bisque_ui::install(&h.ctx);
    h.run();
    h
}

fn region(h: &Harness<'_, A>, role: Role) -> String {
    h.get_by_role(role).accesskit_node().label().unwrap_or_default()
}

#[test]
fn react_aria_live_regions_exist_before_anything_is_said() {
    let h = announcer();
    let polite = h.get_by_role(Role::Status);
    assert_eq!(polite.accesskit_node().data().live(), Some(egui::accesskit::Live::Polite));
    let assertive = h.get_by_role(Role::Alert);
    assert_eq!(assertive.accesskit_node().data().live(), Some(egui::accesskit::Live::Assertive));
    assert_eq!(region(&h, Role::Status), "");
}

#[test]
fn announcements_go_out_are_repeated_and_clear_after_seven_seconds() {
    let mut h = announcer();
    h.state_mut().say = Some(("Saved".into(), Politeness::Polite));
    h.run();
    let first = region(&h, Role::Status);
    assert_eq!(first, "Saved");
    h.state_mut().say = Some(("Saved".into(), Politeness::Polite));
    h.run();
    assert_ne!(region(&h, Role::Status), first, "the same message again changes the name");
    h.state_mut().say = Some(("Disk full".into(), Politeness::Assertive));
    h.run();
    assert_eq!(region(&h, Role::Alert), "Disk full");
    h.run_steps(30); // 7.5 s
    assert_eq!((region(&h, Role::Status), region(&h, Role::Alert)), (String::new(), String::new()));
}

// --- AT actions -----------------------------------------------------------------------------------------

#[derive(Default)]
struct T {
    got: Vec<AtActions>,
}

#[test]
fn at_actions_are_read_per_node_with_their_data() {
    let mut h = Harness::new_ui_state(
        |ui, s: &mut T| {
            let r = ui.allocate_response(egui::vec2(100.0, 20.0), egui::Sense::click());
            bisque_ui::A11y::new(r.id)
                .role(Role::Slider)
                .label("Volume")
                .numeric(5.0, 0.0, 10.0, Some(1.0))
                .action(Action::Increment)
                .action(Action::Decrement)
                .action(Action::SetValue)
                .write(ui.ctx());
            let a = AtActions::read(ui.ctx(), r.id);
            if a.any() {
                s.got.push(a);
            }
        },
        T::default(),
    );
    h.run();
    let node = h.get_by_role_and_label(Role::Slider, "Volume").accesskit_node().locate();
    let send = |h: &mut Harness<'_, T>, action, data| {
        h.event(Event::AccessKitActionRequest(ActionRequest { action, target_node: node.0, target_tree: node.1, data }));
    };
    send(&mut h, Action::Increment, None);
    send(&mut h, Action::Increment, None);
    send(&mut h, Action::SetValue, Some(ActionData::NumericValue(7.5)));
    send(&mut h, Action::SetValue, Some(ActionData::NumericValue(f64::NAN)));
    h.run();
    // kittest hands the app one request per frame; a screen reader may batch them. Either way
    // nothing is lost or doubled.
    let got = &h.state().got;
    assert_eq!(got.iter().map(|a| a.increment).sum::<u32>(), 2, "two swipes, two steps");
    let values: Vec<_> = got.iter().filter_map(|a| a.set_value.clone()).collect();
    assert_eq!(values, [SetValue::Number(7.5)], "a NaN from a buggy AT is ignored");
    assert!(got.iter().all(|a| !a.click && a.decrement == 0));
}

// --- hover driver ---------------------------------------------------------------------------------------

#[derive(Default)]
struct HoverS {
    open: bool,
    opened_at: Option<f64>,
}

#[test]
fn hover_opens_after_its_delay_with_no_further_input() {
    let mut h = Harness::builder().with_step_dt(1.0 / 60.0).build_ui_state(
        |ui, s: &mut HoverS| {
            let r = Button::new("Info").show(ui, |ui, _| ui.label("Info")).response;
            let hover = bisque_ui::Hover::new(r.id, bisque_ui::core::HoverConfig::TOOLTIP);
            let out = hover.update(ui.ctx(), &r, None, bisque_ui::core::Side::Bottom, false);
            if out.opened {
                s.opened_at = Some(ui.input(|i| i.time));
            }
            s.open = out.open;
        },
        HoverS::default(),
    );
    h.run();
    let info = h.get_by_role_and_label(Role::Button, "Info").rect();
    h.event(Event::PointerMoved(info.center()));
    let start = h.ctx.input(|i| i.time);
    h.step();
    h.step();
    h.step();
    // With no more input, egui would sleep: the driver must have asked to be woken at its deadline.
    let delay = h.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay;
    assert!((0.5..0.6).contains(&delay.as_secs_f64()), "asked to wake in {delay:?}");
    for _ in 0..57 {
        h.step();
    }
    assert!(h.state().open, "opened by its own deadline");
    let at = h.state().opened_at.unwrap() - start;
    assert!((0.58..0.65).contains(&at), "opened after {at} s");
}

// --- stress ------------------------------------------------------------------------------------------

/// The layer of the focused widget (last pass).
fn focused_layer(h: &Harness<'_, S>) -> Option<egui::LayerId> {
    let f = h.ctx.memory(|m| m.focused())?;
    h.ctx.viewport(|v| v.prev_pass.widgets.order(f).map(|(l, _)| l))
}

fn layer_of_button(h: &Harness<'_, S>, label: &str) -> Option<egui::LayerId> {
    let at = h.query_by_role_and_label(Role::Button, label)?.rect().center();
    h.ctx.layer_id_at(at)
}

/// What must hold after every step, whatever happened before.
fn invariants(h: &Harness<'_, S>, step: &str) {
    let s = h.state();
    let expect_open = s.dialog || (s.popover && !s.hide_popover);
    assert_eq!(bisque_ui::overlay::any_open(&h.ctx), expect_open, "after {step}: stack vs app state");
    assert!(!s.nested || s.dialog, "after {step}: a child outlived its dialog");
    if s.dialog && s.anim == 0.0 {
        // The trap: focus is in the dialog or in its child popover, never on the page.
        let allowed = [layer_of_button(h, "First"), layer_of_button(h, "N1")];
        let at = focused_layer(h);
        assert!(at.is_some() && allowed.contains(&at), "after {step}: focus escaped the dialog to {:?} ({:?})", focused_label(h), at);
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[test]
fn open_close_spam_by_keyboard_settles_cleanly() {
    let mut h = harness(|_| {});
    tab_to(&mut h, "Open dialog");
    for i in 0..200 {
        // Enter opens (focus goes in to "First", Enter there does nothing), Escape closes.
        h.key_press(Key::Enter);
        h.step();
        h.key_press(Key::Escape);
        h.step();
        if i % 50 == 0 {
            run(&mut h);
            invariants(&h, "spam");
        }
    }
    run(&mut h);
    assert!(!h.state().dialog);
    assert!(!bisque_ui::overlay::any_open(&h.ctx));
    assert_eq!(focused_label(&h).as_deref(), Some("Open dialog"), "focus ends where it started");
    click(&mut h, "Before");
    assert_eq!(h.state().pressed, ["Before"], "the page is not left blocked");
}

#[test]
fn clicking_a_trigger_fast_toggles_cleanly() {
    let mut h = harness(|_| {});
    let at = rect(&h, "Open popover").center();
    for _ in 0..101 {
        h.event(Event::PointerMoved(at));
        h.event(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
        h.step();
        h.event(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
        h.step();
    }
    run(&mut h);
    assert!(h.state().popover, "an odd number of clicks: open");
    assert!(h.state().dismissals.is_empty(), "the trigger is never 'outside': {:?}", &h.state().dismissals[..h.state().dismissals.len().min(3)]);
    invariants(&h, "fast trigger clicks");
}

#[test]
fn random_storms_over_nested_overlays_keep_the_invariants() {
    let labels = ["Before", "Open dialog", "Open popover", "After", "First", "More", "Close", "P1", "P2", "N1", "N2", "Late"];
    for seed in 1..=40u64 {
        let mut rng = Rng(seed * 0x9E37_79B9_7F4A_7C15);
        let mut h = harness(|s| {
            s.combobox = seed % 4 == 0;
            s.sticky_popover = seed % 3 == 0;
        });
        let mut log: Vec<String> = Vec::new();
        for _ in 0..60 {
            let step = match rng.below(10) {
                0 => {
                    key(&mut h, Key::Tab);
                    "Tab".to_string()
                }
                1 => {
                    shift_tab(&mut h);
                    "Shift+Tab".into()
                }
                2 => {
                    key(&mut h, Key::Escape);
                    "Escape".into()
                }
                3 | 4 => {
                    key(&mut h, Key::Enter);
                    "Enter".into()
                }
                5 | 6 => {
                    let l = labels[rng.below(labels.len() as u64) as usize];
                    if h.query_by_role_and_label(Role::Button, l).is_some() {
                        click(&mut h, l);
                    }
                    format!("click {l}")
                }
                7 => {
                    let p = Pos2::new(rng.below(500) as f32, rng.below(400) as f32);
                    click_at(&mut h, p);
                    format!("click {p:?}")
                }
                8 => {
                    h.state_mut().dialog = false;
                    run(&mut h);
                    "app closes dialog".into()
                }
                _ => {
                    h.state_mut().discard ^= true;
                    run(&mut h);
                    "toggle multi-pass".into()
                }
            };
            log.push(step);
            run(&mut h); // let deferred focus settle
            let name = format!("seed {seed}: {}", log.join(", "));
            invariants(&h, &name);
        }
        // Close everything; the page must work again.
        h.state_mut().discard = false;
        h.state_mut().dialog = false;
        h.state_mut().popover = false;
        run(&mut h);
        run(&mut h);
        assert!(!bisque_ui::overlay::any_open(&h.ctx), "seed {seed}: stale layers");
        click(&mut h, "Before");
        assert_eq!(h.state().pressed, ["Before"], "seed {seed}: page still blocked");
    }
}

// --- time budget ----------------------------------------------------------------------------------------

#[derive(Default)]
struct Many {
    open: Vec<bool>,
}

#[test]
fn speed_a_frame_with_fifty_nested_popovers_stays_fast() {
    // A chain of 50 popovers, each opened from the one before (deep submenus).
    fn chain(ctx: &egui::Context, open: &mut [bool], depth: usize) {
        let Some((first, rest)) = open.split_first_mut() else { return };
        Overlay::popover(("chain", depth), first)
            .layer(bisque_ui::core::layer::LayerConfig::POPUP)
            .at(Pos2::new(10.0 + depth as f32 * 4.0, 10.0 + depth as f32 * 6.0))
            .show(ctx, |ui, _| {
                Button::new(format!("Item {depth}")).show(ui, |ui, _| ui.label(format!("Item {depth}")));
                chain(ctx, rest, depth + 1);
            });
    }
    let mut h = Harness::builder().with_size(egui::vec2(800.0, 800.0)).build_ui_state(
        |ui, s: &mut Many| {
            let ctx = ui.ctx().clone();
            chain(&ctx, &mut s.open, 0);
        },
        Many { open: vec![true; 50] },
    );
    bisque_ui::install(&h.ctx);
    h.run_steps(5);
    assert_eq!(h.state().open.iter().filter(|o| **o).count(), 50, "all still open");
    let frames = 200;
    let start = std::time::Instant::now();
    for _ in 0..frames {
        h.step();
    }
    let per = start.elapsed() / frames;
    eprintln!("50 nested popovers: {per:?} per frame");
    assert!(per < std::time::Duration::from_millis(8), "{per:?} per frame");
    // Escape closes from the top, one per press.
    for left in (0..50).rev() {
        h.key_press(Key::Escape);
        h.step();
        h.step();
        assert_eq!(h.state().open.iter().filter(|o| **o).count(), left);
    }
}

// --- edge cases from the standards review ----------------------------------------------------------------

#[test]
fn apg_initial_focus_goes_to_the_chosen_element() {
    // APG: focus the element that fits the task (e.g. the least destructive action).
    let mut h = harness(|s| s.initial = Some("Close"));
    // Learn the ids (the dialog content must have been drawn once).
    open_dialog_by_keyboard(&mut h);
    key(&mut h, Key::Escape);
    key(&mut h, Key::Enter);
    assert_eq!(focused_label(&h).as_deref(), Some("Close"));
}

#[test]
fn opening_with_the_mouse_also_moves_focus_in() {
    let mut h = harness(|_| {});
    click(&mut h, "Open dialog");
    assert_eq!(focused_label(&h).as_deref(), Some("First"));
    click(&mut h, "Close");
    assert_eq!(focused_label(&h).as_deref(), Some("Open dialog"), "restored after a mouse close too");
}

#[test]
fn wcag_2_4_7_restored_focus_is_visible_after_keyboard_use_only() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    key(&mut h, Key::Escape);
    assert!(h.state().states["Open dialog"].focus_visible, "keyboard user sees where focus went");
    click(&mut h, "Open dialog");
    click(&mut h, "Close");
    assert_eq!(focused_label(&h).as_deref(), Some("Open dialog"));
    assert!(!h.state().states["Open dialog"].focus_visible, "no ring after mouse use");
}

#[test]
fn apg_a_dialog_with_nothing_focusable_takes_focus_itself() {
    // APG / Radix / React Aria: with no focusable content, the dialog container gets focus, so
    // the screen reader reads it and keyboard focus isn't left on the page below.
    let mut h = harness(|s| s.empty_dialog = true);
    open_dialog_by_keyboard(&mut h);
    let f = h.ctx.memory(|m| m.focused()).expect("something has focus");
    let node = h.query_by(|n| n.locate().0 == f.accesskit_id()).expect("a node");
    assert_eq!(node.accesskit_node().role(), Role::Dialog);
    key(&mut h, Key::Tab);
    assert_eq!(h.ctx.memory(|m| m.focused()), Some(f), "Tab stays on it");
    key(&mut h, Key::Escape);
    assert!(!h.state().dialog);
    assert_eq!(focused_label(&h).as_deref(), Some("Open dialog"));
}

#[test]
fn react_aria_restore_target_removed_while_open() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    h.state_mut().remove_trigger = true;
    run(&mut h);
    key(&mut h, Key::Escape);
    assert!(!h.state().dialog);
    assert_eq!(h.ctx.memory(|m| m.focused()), None, "nothing to restore to: focus goes nowhere, no panic");
    // No pending restore keeps the app repainting.
    h.run();
    key(&mut h, Key::Tab);
    assert_eq!(focused_label(&h).as_deref(), Some("Before"), "Tab starts again from the top");
}

#[test]
fn restore_target_disabled_while_open() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    h.state_mut().disable_trigger = true;
    run(&mut h);
    key(&mut h, Key::Escape);
    assert!(!h.state().dialog);
    assert_ne!(focused_label(&h).as_deref(), Some("Open dialog"), "a disabled button never takes focus");
    h.run();
}

fn at_action(h: &mut Harness<'_, S>, label: &str, action: Action) {
    let node = h.get_by_role_and_label(Role::Button, label).accesskit_node().locate();
    h.event(Event::AccessKitActionRequest(ActionRequest { action, target_node: node.0, target_tree: node.1, data: None }));
    run(h);
    run(h);
}

#[test]
fn aria_modal_screen_reader_focus_on_the_page_is_pulled_back_in() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    at_action(&mut h, "Before", Action::Focus);
    assert!(h.state().dialog);
    let l = focused_label(&h).unwrap_or_default();
    assert!(["First", "More", "Close"].contains(&l.as_str()), "focus is back in the dialog, not on {l:?}");
}

#[test]
fn aria_modal_screen_reader_click_on_the_page_does_nothing() {
    // The page below a modal dialog is inert, for assistive technology too (aria-modal, inert).
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    h.state_mut().pressed.clear();
    at_action(&mut h, "Before", Action::Click);
    assert!(!h.state().pressed.contains(&"Before".to_string()), "pressed: {:?}", h.state().pressed);
    at_action(&mut h, "First", Action::Click);
    assert!(h.state().pressed.contains(&"First".to_string()), "inside the dialog it works");
}

// --- dismissal: when a press counts (Radix DismissableLayer, Base UI, Floating UI useDismiss) ----------

fn touch_at(h: &mut Harness<'_, S>, pos: Pos2, phase: egui::TouchPhase) {
    h.event(Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(1), phase, pos, force: None });
}

fn tap_down(h: &mut Harness<'_, S>, pos: Pos2) {
    touch_at(h, pos, egui::TouchPhase::Start);
    h.event(Event::PointerMoved(pos));
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    run(h);
}

fn tap_up(h: &mut Harness<'_, S>, pos: Pos2) {
    touch_at(h, pos, egui::TouchPhase::End);
    h.event(Event::PointerMoved(pos));
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    run(h);
}

fn down(h: &mut Harness<'_, S>, pos: Pos2, button: PointerButton) {
    h.event(Event::PointerMoved(pos));
    h.event(Event::PointerButton { pos, button, pressed: true, modifiers: Modifiers::NONE });
    run(h);
}

fn up(h: &mut Harness<'_, S>, pos: Pos2, button: PointerButton) {
    h.event(Event::PointerMoved(pos));
    h.event(Event::PointerButton { pos, button, pressed: false, modifiers: Modifiers::NONE });
    run(h);
}

const EMPTY: Pos2 = Pos2::new(460.0, 380.0);

#[test]
fn radix_a_touch_outside_dismisses_on_the_tap_not_the_touch_down() {
    let mut h = harness(|_| {});
    click(&mut h, "Open popover");
    tap_down(&mut h, EMPTY);
    assert!(h.state().popover, "a scroll may be starting: not yet");
    tap_up(&mut h, EMPTY);
    assert!(!h.state().popover);
}

/// There the press comes before the finger that makes it, and a cancelled finger is all that is said.
#[test]
fn in_a_browser_a_touch_outside_dismisses_on_the_tap_too() {
    let finger = |phase| Event::Touch { device_id: egui::TouchDeviceId(0), id: egui::TouchId(0), phase, pos: EMPTY, force: None };
    let press = |pressed| Event::PointerButton { pos: EMPTY, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    let frame = |h: &mut Harness<'_, S>, events: Vec<Event>| {
        h.input_mut().events.extend(events);
        run(h);
    };
    let mut h = harness(|_| {});
    click(&mut h, "Open popover");
    frame(&mut h, vec![press(true), finger(egui::TouchPhase::Start)]);
    assert!(h.state().popover, "a scroll may be starting: not yet");
    frame(&mut h, vec![finger(egui::TouchPhase::Cancel)]);
    frame(&mut h, vec![press(false)]);
    assert!(h.state().popover, "the finger was taken away: that is no tap");
    frame(&mut h, vec![press(true), finger(egui::TouchPhase::Start)]);
    frame(&mut h, vec![press(false), Event::PointerGone, finger(egui::TouchPhase::End)]);
    assert!(!h.state().popover);
}

#[test]
fn radix_a_touch_that_comes_back_inside_does_not_dismiss() {
    let mut h = harness(|_| {});
    click(&mut h, "Open popover");
    let p1 = rect(&h, "P1").center();
    tap_down(&mut h, EMPTY);
    tap_up(&mut h, p1);
    assert!(h.state().popover);
}

#[test]
fn base_ui_a_modal_backdrop_closes_on_release_not_on_press() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    down(&mut h, EMPTY, PointerButton::Primary);
    assert!(h.state().dialog, "still open while the button is down");
    up(&mut h, EMPTY, PointerButton::Primary);
    assert!(!h.state().dialog);
    assert_eq!(h.state().dismissals, [("dialog", DismissReason::OutsidePress)]);
}

#[test]
fn base_ui_a_drag_from_inside_a_dialog_released_outside_does_not_close_it() {
    // Selecting text in a dialog and letting go over the backdrop.
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    let inside = h.get_by_role_and_label(Role::Dialog, "Settings").rect().left_top() + egui::vec2(2.0, 2.0);
    down(&mut h, inside, PointerButton::Primary);
    up(&mut h, EMPTY, PointerButton::Primary);
    assert!(h.state().dialog);
}

#[test]
fn a_press_on_the_backdrop_released_inside_the_dialog_does_not_close_it() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    let first = rect(&h, "First").center();
    down(&mut h, EMPTY, PointerButton::Primary);
    up(&mut h, first, PointerButton::Primary);
    assert!(h.state().dialog);
}

#[test]
fn a_drag_from_inside_a_popover_released_outside_does_not_close_it() {
    let mut h = harness(|_| {});
    click(&mut h, "Open popover");
    let p1 = rect(&h, "P1").center();
    down(&mut h, p1, PointerButton::Primary);
    up(&mut h, EMPTY, PointerButton::Primary);
    assert!(h.state().popover);
}

#[test]
fn radix_a_right_or_middle_press_outside_also_dismisses() {
    for button in [PointerButton::Secondary, PointerButton::Middle] {
        let mut h = harness(|_| {});
        click(&mut h, "Open popover");
        down(&mut h, EMPTY, button);
        up(&mut h, EMPTY, button);
        assert!(!h.state().popover, "{button:?}");
    }
}

#[test]
fn radix_a_page_press_closes_a_dialog_and_its_non_modal_child_together() {
    // Radix: both layers get the outside press (only a *modal* child dismisses alone, see core).
    let mut h = harness(|_| {});
    open_nested(&mut h);
    click_at(&mut h, EMPTY);
    assert!(!h.state().nested && !h.state().dialog);
}

#[test]
fn floating_ui_a_modal_closed_by_an_outside_press_returns_focus_to_its_trigger() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    click_at(&mut h, EMPTY);
    assert!(!h.state().dialog);
    assert_eq!(focused_label(&h).as_deref(), Some("Open dialog"));
}

#[test]
fn ariakit_after_an_outside_close_a_reopened_dialog_restores_normally() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    click_at(&mut h, EMPTY);
    key(&mut h, Key::Enter);
    assert!(h.state().dialog);
    key(&mut h, Key::Escape);
    assert_eq!(focused_label(&h).as_deref(), Some("Open dialog"));
}

#[test]
fn floating_ui_presses_on_an_exempt_area_are_not_outside() {
    // A toast floating above the page: using it must not close a popover (Ariakit persistent
    // elements, Floating UI third-party elements). Without the exemption it counts as outside.
    for (exempt, stays_open) in [(true, true), (false, false)] {
        let mut h = harness(|s| {
            s.toast = true;
            s.toast_exempt = exempt;
        });
        click(&mut h, "Open popover");
        click(&mut h, "Toast");
        assert_eq!(h.state().popover, stays_open, "exempt: {exempt}");
        assert_eq!(h.state().pressed, ["Toast"]);
    }
}

// --- focus: recovery, chains, final focus -------------------------------------------------------------

#[test]
fn radix_when_the_focused_widget_inside_a_dialog_disappears_focus_stays_inside() {
    let mut h = harness(|s| s.first_removes_itself = true);
    open_dialog_by_keyboard(&mut h);
    assert_eq!(focused_label(&h).as_deref(), Some("First"));
    key(&mut h, Key::Enter);
    run(&mut h);
    assert!(h.state().first_gone);
    assert!(h.state().dialog);
    let l = focused_label(&h).unwrap_or_default();
    assert!(["More", "Close"].contains(&l.as_str()), "focus recovered inside, not on {l:?}");
}

#[test]
fn react_aria_a_dialog_opened_from_a_popover_item_restores_to_the_popover_trigger() {
    // FocusScope "tracks node to restore if the node to restore was removed in another part of
    // the tree": the item is gone when the dialog closes; focus goes where the popover would
    // have sent it.
    let mut h = harness(|s| s.p2_opens_dialog = true);
    open_popover_by_keyboard(&mut h);
    key(&mut h, Key::Tab);
    assert_eq!(focused_label(&h).as_deref(), Some("P2"));
    key(&mut h, Key::Enter);
    run(&mut h);
    assert!(h.state().dialog && !h.state().popover);
    assert_eq!(focused_label(&h).as_deref(), Some("First"));
    key(&mut h, Key::Escape);
    assert_eq!(focused_label(&h).as_deref(), Some("Open popover"));
}

#[test]
fn base_ui_final_focus_sends_focus_elsewhere_on_close() {
    let mut h = harness(|s| s.final_target = Some("After"));
    open_dialog_by_keyboard(&mut h);
    key(&mut h, Key::Escape);
    assert_eq!(focused_label(&h).as_deref(), Some("After"));
}

#[test]
fn react_aria_the_tab_trap_skips_disabled_widgets_also_when_wrapping() {
    let mut h = harness(|s| s.disable_more = true);
    open_dialog_by_keyboard(&mut h);
    let mut seen = Vec::new();
    for _ in 0..4 {
        key(&mut h, Key::Tab);
        seen.push(focused_label(&h).unwrap_or_default());
    }
    assert_eq!(seen, ["Close", "First", "Close", "First"]);
    shift_tab(&mut h);
    assert_eq!(focused_label(&h).as_deref(), Some("Close"));
}

#[test]
fn base_ui_a_popover_opened_by_hover_does_not_take_focus() {
    let mut h = harness(|s| s.popover_no_focus = true);
    tab_to(&mut h, "Open popover");
    h.state_mut().popover = true; // opened by hover intent
    run(&mut h);
    run(&mut h);
    assert!(h.state().popover);
    assert_eq!(focused_label(&h).as_deref(), Some("Open popover"), "focus stays on the trigger");
    key(&mut h, Key::Escape);
    assert!(!h.state().popover, "Escape still closes it");
}

#[test]
fn react_aria_a_popover_opened_while_nothing_has_focus_tabs_out_safely() {
    for backwards in [false, true] {
        let mut h = harness(|_| {});
        h.state_mut().popover = true;
        run(&mut h);
        run(&mut h);
        assert_eq!(focused_label(&h).as_deref(), Some("P1"));
        if backwards {
            shift_tab(&mut h);
        } else {
            key(&mut h, Key::Tab);
            key(&mut h, Key::Tab);
        }
        run(&mut h);
        assert!(!h.state().popover, "tabbed out: closed");
        h.run();
    }
}

#[test]
fn react_aria_an_overlay_open_on_the_first_frame_closes_cleanly() {
    let mut h = harness(|s| s.dialog = true);
    run(&mut h);
    assert_eq!(focused_label(&h).as_deref(), Some("First"));
    key(&mut h, Key::Escape);
    assert!(!h.state().dialog);
    assert_eq!(h.ctx.memory(|m| m.focused()), None, "nowhere to go back to");
    key(&mut h, Key::Tab);
    assert_eq!(focused_label(&h).as_deref(), Some("Before"));
}

#[test]
fn base_ui_tab_skips_a_popover_that_is_animating_out() {
    let mut h = harness(|s| s.popover_anim = 0.25);
    open_popover_by_keyboard(&mut h);
    h.run_steps(20);
    key_once(&mut h, Key::Escape);
    assert!(!h.state().popover);
    assert_eq!(focused_label(&h).as_deref(), Some("Open popover"));
    key_once(&mut h, Key::Tab);
    assert_eq!(focused_label(&h).as_deref(), Some("After"), "not into the fading popover");
    h.run_steps(30);
}

// --- input methods, window focus, vetoes --------------------------------------------------------------

#[test]
fn floating_ui_escape_during_an_ime_composition_does_not_close_the_dialog() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    h.event(Event::Ime(egui::ImeEvent::Preedit { text: "ka".into(), active_range_chars: None }));
    run(&mut h);
    key(&mut h, Key::Escape);
    assert!(h.state().dialog, "Escape cancelled the composition");
    h.event(Event::Ime(egui::ImeEvent::Preedit { text: String::new(), active_range_chars: None }));
    run(&mut h);
    key(&mut h, Key::Escape);
    assert!(!h.state().dialog, "after the composition, Escape closes");
}

#[test]
fn radix_window_blur_and_refocus_do_not_dismiss_a_popover() {
    let mut h = harness(|_| {});
    open_popover_by_keyboard(&mut h);
    h.event(Event::WindowFocused(false));
    run(&mut h);
    h.event(Event::WindowFocused(true));
    run(&mut h);
    assert!(h.state().popover);
    assert!(h.state().dismissals.is_empty());
}

#[test]
fn react_aria_focus_returns_inside_a_dialog_after_the_window_comes_back() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    key(&mut h, Key::Tab);
    h.event(Event::WindowFocused(false));
    run(&mut h);
    h.event(Event::WindowFocused(true));
    run(&mut h);
    let l = focused_label(&h).unwrap_or_default();
    assert!(["First", "More", "Close"].contains(&l.as_str()), "{l:?}");
}

#[test]
fn ariakit_a_vetoed_dialog_stays_open_for_escape_and_outside_press() {
    let mut h = harness(|s| s.veto = true);
    open_dialog_by_keyboard(&mut h);
    h.state_mut().app_keys.clear();
    key(&mut h, Key::Escape);
    click_at(&mut h, EMPTY);
    assert!(h.state().dialog);
    assert!(h.state().dismissals.is_empty());
    assert!(!h.state().app_keys.contains(&Key::Escape), "a vetoed Escape is still the dialog's key");
    key(&mut h, Key::Tab);
    key(&mut h, Key::Tab);
    key(&mut h, Key::Enter); // "Close": the app closes it itself
    assert!(!h.state().dialog);
}

// --- modality across several layers -------------------------------------------------------------------

#[test]
fn ra_two_modals_closed_out_of_order_keep_the_page_inert_until_both_are_gone() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    h.state_mut().second = true;
    run(&mut h);
    run(&mut h);
    assert_eq!(focused_label(&h).as_deref(), Some("S1"));
    h.state_mut().dialog = false; // the lower one closes first
    run(&mut h);
    run(&mut h);
    assert_eq!(focused_label(&h).as_deref(), Some("S1"), "focus stays in the remaining modal");
    click(&mut h, "Before");
    assert!(h.state().pressed.is_empty(), "the page is still inert under the second modal");
    assert!(!h.state().second, "that press outside closed the second one (on release)");
    click(&mut h, "Before");
    assert_eq!(h.state().pressed, ["Before"], "both gone: the page works");
}

#[test]
fn radix_wheel_over_the_page_under_a_modal_does_not_scroll_it() {
    let mut h = harness(|_| {});
    let over = Pos2::new(30.0, 60.0);
    h.event(Event::PointerMoved(over));
    h.event(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -40.0),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    h.run_steps(30);
    let scrolled = h.state().scroll_offset;
    assert!(scrolled > 0.0, "the wheel scrolls the page normally ({scrolled})");
    open_dialog_by_keyboard(&mut h);
    h.event(Event::PointerMoved(over));
    h.event(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -40.0),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    h.run_steps(30);
    assert_eq!(h.state().scroll_offset, scrolled, "inert page: no scrolling");
}

#[test]
fn react_aria_live_regions_stay_exposed_and_working_under_a_modal() {
    let mut h = harness(|_| {});
    open_dialog_by_keyboard(&mut h);
    bisque_ui::announce(&h.ctx, "Saved", Politeness::Polite);
    run(&mut h);
    run(&mut h);
    let node = h.get_by_role(Role::Status).accesskit_node();
    assert!(!node.is_hidden());
    assert_eq!(node.label().as_deref().map(|l| l.trim_end_matches('\u{a0}')), Some("Saved"));
}

#[test]
fn apg_alert_dialog_has_its_message_as_description() {
    let mut h = harness(|s| s.alert = true);
    open_dialog_by_keyboard(&mut h);
    let d = h.get_by_role(Role::AlertDialog).accesskit_node();
    assert_eq!(d.description().as_deref(), Some("Delete the file? This can't be undone."));
}

#[test]
fn apg_the_combobox_button_controls_the_list_while_open() {
    let mut h = harness(|s| s.combobox = true);
    open_dialog_by_keyboard(&mut h);
    h.get_by_role(Role::EditableComboBox).focus();
    run(&mut h);
    key(&mut h, Key::ArrowDown);
    let button = h.get_by_role_and_label(Role::Button, "Show suggestions").accesskit_node();
    let list = h.get_by_role(Role::ListBox).accesskit_node().locate().0;
    assert!(button.data().controls().contains(&list));
}

#[derive(Default)]
struct Behind {
    modal: bool,
    got: u32,
}

#[test]
fn aria_modal_screen_reader_actions_on_page_widgets_are_dropped() {
    // A slider on the page: TalkBack/VoiceOver swipe to increment. Under a modal dialog the
    // page is inert, so AtActions::read reports nothing for it.
    let mut h = Harness::new_ui_state(
        |ui, s: &mut Behind| {
            let r = ui.allocate_response(egui::vec2(100.0, 20.0), egui::Sense::click());
            bisque_ui::A11y::new(r.id).role(Role::Slider).label("Volume").numeric(5.0, 0.0, 10.0, None).action(Action::Increment).write(ui.ctx());
            s.got += AtActions::read(ui.ctx(), r.id).increment;
            let mut open = s.modal;
            Overlay::dialog("behind", &mut open).label("Modal").show(ui.ctx(), |ui, _| {
                Button::new("OK").show(ui, |ui, _| ui.label("OK"));
            });
        },
        Behind::default(),
    );
    bisque_ui::install(&h.ctx);
    h.run();
    let node = h.get_by_role_and_label(Role::Slider, "Volume").accesskit_node().locate();
    let inc = |h: &mut Harness<'_, Behind>| {
        h.event(Event::AccessKitActionRequest(ActionRequest { action: Action::Increment, target_node: node.0, target_tree: node.1, data: None }));
        h.run();
    };
    inc(&mut h);
    assert_eq!(h.state().got, 1, "works on an ordinary page");
    h.state_mut().modal = true;
    h.run();
    h.run();
    inc(&mut h);
    assert_eq!(h.state().got, 1, "dropped under the modal");
}
