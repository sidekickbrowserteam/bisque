//! The probe's checks without a window: the same fixture, the same steps in the same order, read from the AccessKit tree
//! that the UI Automation adapter gets. If a component changes on purpose, this fails on any machine and says which check
//! has to change with it.

use std::sync::{Arc, Mutex};

use bisque_test::{set_position, User};
use egui::accesskit::{Action, ActionData, ActionRequest, HasPopup, Live, Role, SortDirection, Toggled};
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{AccessKitNode, NodeT, Queryable};
use egui_kittest::Harness;

use crate::{Fixture, Shared, SAID, WIDE};

struct Page {
    u: User<'static, Fixture>,
    shared: Arc<Mutex<Shared>>,
}

impl Page {
    fn new() -> Self {
        let shared = Arc::new(Mutex::new(Shared::default()));
        let harness = Harness::builder().with_size(egui::vec2(660.0, 680.0)).build_ui_state(|ui, f: &mut Fixture| f.draw(ui), Fixture::new(shared.clone()));
        bisque_ui::install(&harness.ctx);
        // The fixture isn't a page anyone uses: its targets are small.
        let mut u = User::new_unchecked(harness);
        u.frames(4);
        Self { u, shared }
    }

    fn state(&self) -> Shared {
        self.shared.lock().unwrap().clone()
    }

    fn nodes<'a>(&'a mut self, role: Role, name: &'a str) -> Vec<AccessKitNode<'a>> {
        self.u.harness().query_all_by(move |n| n.role() == role && n.label().as_deref() == Some(name)).map(|n| n.accesskit_node()).collect()
    }

    fn has(&mut self, role: Role, name: &str) -> bool {
        !self.nodes(role, name).is_empty()
    }

    /// The one node with this role and name, inside `within` if that is given.
    #[track_caller]
    fn read_in<T>(&mut self, within: Option<(Role, &str)>, role: Role, name: &str, f: impl FnOnce(&AccessKitNode<'_>) -> T) -> T {
        let inside = |n: &AccessKitNode<'_>| {
            let Some((role, name)) = within else { return true };
            std::iter::successors(n.parent(), |p| p.parent()).any(|p| p.role() == role && p.label().as_deref() == Some(name))
        };
        let found: Vec<_> = self.nodes(role, name).into_iter().filter(inside).collect();
        assert_eq!(found.len(), 1, "{role:?} named {name:?}");
        f(&found[0])
    }

    #[track_caller]
    fn read<T>(&mut self, role: Role, name: &str, f: impl FnOnce(&AccessKitNode<'_>) -> T) -> T {
        self.read_in(None, role, name, f)
    }

    #[track_caller]
    fn act_in(&mut self, within: Option<(Role, &str)>, role: Role, name: &str, action: Action, data: Option<ActionData>) {
        // UI Automation focuses the element first, whatever pattern a client uses on it (`IUIAutomation2::AutoSetFocus`, on by
        // default).
        let ((target_node, target_tree), focusable) = self.read_in(within, role, name, |n| (n.locate(), n.data().supports_action(Action::Focus)));
        if focusable {
            self.u.harness().event(Event::AccessKitActionRequest(ActionRequest { action: Action::Focus, target_node, target_tree, data: None }));
            self.u.frames(1);
        }
        self.u.harness().event(Event::AccessKitActionRequest(ActionRequest { action, target_node, target_tree, data }));
        self.u.frames(30);
    }

    #[track_caller]
    fn act(&mut self, role: Role, name: &str, action: Action) {
        self.act_in(None, role, name, action, None);
    }

    /// The name of what a screen reader is told has the focus.
    fn focus(&mut self) -> String {
        self.u.harness().query_all_by(|n| n.is_focused()).filter_map(|n| n.accesskit_node().label()).collect::<Vec<_>>().join(" and ")
    }
}

fn expanded(n: &AccessKitNode<'_>) -> Option<bool> {
    n.data().is_expanded()
}

#[test]
fn the_checks_still_expect_what_the_components_do() {
    let mut p = Page::new();
    // P1, P2
    assert!(p.read(Role::Button, "Cut", |n| n.data().supports_action(Action::Click) && n.data().supports_action(Action::Focus)));
    assert_eq!(p.read(Role::CheckBox, "Wi-Fi", |n| n.toggled()), Some(Toggled::False));
    p.act(Role::CheckBox, "Wi-Fi", Action::Click);
    assert!(p.state().wifi);
    assert_eq!(p.read(Role::CheckBox, "Wi-Fi", |n| n.toggled()), Some(Toggled::True));
    // P3
    p.act(Role::EditableComboBox, "Fruit", Action::Expand);
    let list = Some((Role::ListBox, "Fruit"));
    assert_eq!(p.read_in(list, Role::ListBoxOption, "Apple", set_position), Some((1, 4)));
    assert!(p.read_in(list, Role::ListBoxOption, "Blueberry", |n| n.is_disabled()));
    assert_eq!(p.read(Role::EditableComboBox, "Fruit", expanded), Some(true));
    p.act(Role::EditableComboBox, "Fruit", Action::Collapse);
    assert!(!p.has(Role::ListBoxOption, "Apple"));
    // P4
    for live in [Live::Polite, Live::Assertive] {
        assert!(p.u.harness().query_all_by(|n| n.data().live() == Some(live)).next().is_some(), "{live:?}");
    }
    p.shared.lock().unwrap().say = true;
    p.u.frames(4);
    for (live, said) in [Live::Polite, Live::Assertive].into_iter().zip(SAID) {
        assert!(p.u.harness().query_all_by(|n| n.data().live() == Some(live) && n.label().is_some_and(|l| l.trim() == said)).next().is_some(), "{live:?}");
    }
    // P5
    p.act(Role::Button, "Settings", Action::Expand);
    assert!(p.state().dialog);
    assert_eq!(p.read(Role::Dialog, "Settings", |n| (n.data().is_modal(), n.description())), (true, Some("Changes apply at once.".into())));
    assert_eq!(p.focus(), "Dark mode");
    // P6
    let presses = p.state().settings_presses;
    if p.has(Role::Button, "Delete file") {
        p.act(Role::Button, "Delete file", Action::Expand);
        p.act(Role::Button, "Delete file", Action::Click);
    }
    assert!(!p.state().alert && p.state().dialog && p.state().settings_presses == presses);
    // P7
    p.act(Role::Button, "Close", Action::Click);
    assert!(!p.state().dialog && !p.has(Role::Dialog, "Settings"));
    assert_eq!(p.focus(), "Settings");
    // P8
    p.act(Role::Button, "Delete file", Action::Expand);
    assert_eq!(p.read(Role::AlertDialog, "Delete file?", |n| n.description()), Some("This can't be undone.".into()));
    assert_eq!(p.focus(), "Cancel");
    p.act(Role::Button, "Delete", Action::Click);
    assert!(p.state().deleted && !p.state().alert);
    // P9, P10
    p.act(Role::Button, "Bold", Action::Click);
    assert!(p.state().bold);
    assert_eq!(p.read(Role::Button, "Bold", |n| n.toggled()), Some(Toggled::True));
    p.act(Role::Switch, "Bluetooth", Action::Click);
    assert!(p.state().bluetooth);
    // P11
    assert!(p.has(Role::RadioGroup, "Size"));
    assert_eq!(p.read(Role::RadioButton, "Medium", set_position), Some((2, 3)));
    p.act(Role::RadioButton, "Medium", Action::Click);
    assert_eq!(p.state().size, Some("m"));
    // P12
    assert_eq!(p.read(Role::Link, "Docs", |n| n.data().url().map(str::to_owned)), Some("https://example.com/docs".into()));
    p.act(Role::Link, "Docs", Action::Click);
    assert_eq!(p.state().docs, 1);
    // P13
    assert!(p.has(Role::TabList, "Sections"));
    assert_eq!(p.read(Role::Tab, "Beta", set_position), Some((2, 3)));
    p.act(Role::Tab, "Beta", Action::Click);
    assert_eq!(p.state().section, Some("b"));
    assert_eq!(p.read(Role::Tab, "Beta", |n| n.is_selected()), Some(true));
    // P14
    assert!(p.has(Role::Toolbar, "Format"));
    p.act(Role::Button, "Copy", Action::Click);
    assert_eq!(p.state().copies, 1);
    // P15
    assert_eq!(p.read(Role::Button, "Details", expanded), Some(false));
    p.act(Role::Button, "Details", Action::Expand);
    assert!(p.state().details);
    assert_eq!(p.read(Role::Button, "Details", expanded), Some(true));
    p.act(Role::Button, "Details", Action::Collapse);
    assert!(!p.state().details);
    // P16
    assert!(p.u.harness().query_all_by(|n| n.role() == Role::Splitter).next().is_some());
    // P17
    let range = |n: &AccessKitNode<'_>| [n.min_numeric_value(), n.max_numeric_value(), n.numeric_value_step(), n.numeric_value_jump()];
    assert_eq!(p.read(Role::Slider, "Volume", range), [Some(0.0), Some(100.0), Some(1.0), Some(10.0)]);
    p.act_in(None, Role::Slider, "Volume", Action::SetValue, Some(ActionData::NumericValue(40.4)));
    assert_eq!(p.state().volume, 40.0);
    // P18
    p.act(Role::Button, "Increase Quantity", Action::Click);
    assert!(p.state().qty.is_some());
    p.act_in(None, Role::SpinButton, "Quantity", Action::SetValue, Some(ActionData::NumericValue(6.7)));
    assert_eq!(p.state().qty, Some(7.0));
    p.act(Role::Button, "Increase Quantity", Action::Click);
    assert_eq!(p.state().qty, Some(8.0));
    assert_eq!(p.read(Role::SpinButton, "Quantity", range)[..2], [Some(0.0), Some(10.0)]);
    // P19
    assert_eq!(p.read(Role::ProgressIndicator, "Upload", |n| (n.numeric_value(), n.is_read_only())), (Some(40.0), true));
    // P20
    let trigger = |n: &AccessKitNode<'_>| (n.data().has_popup(), n.data().is_expanded());
    assert_eq!(p.read(Role::Button, "Settings", trigger), (Some(HasPopup::Dialog), Some(false)));
    p.act(Role::Button, "Settings", Action::Expand);
    assert_eq!(p.read(Role::Button, "Settings", trigger), (Some(HasPopup::Dialog), Some(true)));
    p.act(Role::Button, "Close", Action::Click);
    assert_eq!(p.focus(), "Settings");
    // P21
    assert!(p.has(Role::Region, "Notifications") || p.has(Role::Group, "Notifications"));
    assert!(p.has(Role::Dialog, "Welcome back"));
    p.act(Role::Button, "Dismiss", Action::Click);
    assert_eq!(p.state().toasts, 0);
    assert!(!p.has(Role::Region, "Notifications") && !p.has(Role::Group, "Notifications"));
    // P22
    assert_eq!(p.read(Role::Button, "Actions", trigger), (Some(HasPopup::Menu), Some(false)));
    p.act(Role::Button, "Actions", Action::Expand);
    assert!(p.has(Role::Menu, "Actions"));
    assert_eq!(p.focus(), "Duplicate");
    assert_eq!(p.read(Role::Button, "Actions", trigger).1, Some(true));
    assert_eq!(p.read(Role::MenuItem, "Duplicate", set_position), Some((1, 3)));
    p.act(Role::MenuItem, "Duplicate", Action::Click);
    assert_eq!(p.state().chosen, ["Duplicate"]);
    assert!(!p.has(Role::Menu, "Actions"));
    assert_eq!(p.focus(), "Actions");
    // P23
    p.act(Role::Button, "Actions", Action::Expand);
    assert_eq!(p.read(Role::MenuItemCheckBox, "Word wrap", |n| n.toggled()), Some(Toggled::False));
    p.act(Role::MenuItemCheckBox, "Word wrap", Action::Click);
    assert!(p.state().word_wrap && !p.has(Role::Menu, "Actions"));
    // P24
    p.act(Role::Button, "Actions", Action::Expand);
    assert_eq!(p.read(Role::MenuItem, "Share", trigger), (Some(HasPopup::Menu), Some(false)));
    p.act(Role::MenuItem, "Share", Action::Expand);
    assert!(p.has(Role::Menu, "Share"));
    assert_eq!(p.focus(), "Email");
    assert_eq!(p.read(Role::MenuItem, "Share", trigger).1, Some(true));
    p.act(Role::MenuItem, "Email", Action::Click);
    assert_eq!(p.state().chosen.last(), Some(&"Email"));
    assert!(!p.has(Role::Menu, "Share") && !p.has(Role::Menu, "Actions"));
    // P25
    p.act(Role::Button, "Canvas", Action::Focus);
    assert_eq!(p.focus(), "Canvas");
    p.u.chord(Modifiers::SHIFT, Key::F10);
    p.u.frames(30);
    assert!(p.has(Role::Menu, "Canvas actions"));
    assert_eq!(p.focus(), "Paste");
    p.act(Role::MenuItem, "Paste", Action::Click);
    assert_eq!(p.state().chosen.last(), Some(&"Paste"));
    assert!(!p.has(Role::Menu, "Canvas actions"));
    // P26
    assert!(p.has(Role::MenuBar, "App"));
    assert_eq!(p.read(Role::MenuItem, "File", trigger), (Some(HasPopup::Menu), Some(false)));
    p.act(Role::MenuItem, "File", Action::Expand);
    assert!(p.has(Role::Menu, "File"));
    assert_eq!(p.focus(), "Quit");
    assert_eq!(p.read(Role::MenuItem, "File", trigger).1, Some(true));
    p.act(Role::MenuItem, "Quit", Action::Click);
    assert_eq!(p.state().chosen.last(), Some(&"Quit"));
    assert_eq!(p.focus(), "File");
    // P27
    assert!(p.read(Role::ListBox, "Colours", |n| n.data().is_multiselectable()));
    assert_eq!(p.read(Role::ListBoxOption, "Blue", set_position), Some((3, 3)));
    p.act(Role::ListBoxOption, "Blue", Action::Click);
    assert!(!p.state().colours.is_empty());
    assert_eq!(p.focus(), "Blue");
    p.act(Role::ListBoxOption, "Blue", Action::Click);
    assert!(p.state().colours.is_empty());
    p.act(Role::ListBoxOption, "Red", Action::Focus);
    assert_eq!(p.focus(), "Red");
    // P28
    let list = Some((Role::ListBox, "Theme colour"));
    assert_eq!(p.read(Role::ComboBox, "Theme colour", expanded), Some(false));
    p.act(Role::ComboBox, "Theme colour", Action::Expand);
    assert_eq!(p.focus(), "Red");
    assert_eq!(p.read(Role::ComboBox, "Theme colour", expanded), Some(true));
    p.act_in(list, Role::ListBoxOption, "Green", Action::Click, None);
    assert_eq!(p.state().theme, Some("green"));
    assert!(!p.has(Role::ListBox, "Theme colour"));
    assert_eq!(p.focus(), "Theme colour");
    assert_eq!(p.read(Role::ComboBox, "Theme colour", |n| n.value()), Some("Green".into()));
    // P29
    let list = Some((Role::ListBox, "Palette"));
    p.act(Role::EditableComboBox, "Palette", Action::Expand);
    assert!(p.read(Role::ListBox, "Palette", |n| n.data().is_multiselectable()));
    p.act_in(list, Role::ListBoxOption, "Red", Action::Click, None);
    p.act_in(list, Role::ListBoxOption, "Blue", Action::Click, None);
    assert!(!p.state().palette.is_empty());
    assert_eq!(p.read(Role::EditableComboBox, "Palette", |n| (n.data().is_expanded(), n.description())), (Some(true), Some("Red, Blue".into())));
    p.act(Role::EditableComboBox, "Palette", Action::Collapse);
    assert!(!p.has(Role::ListBox, "Palette"));
    // P30
    p.act(Role::EditableComboBox, "Search", Action::Expand);
    let list = Some((Role::ListBox, "Search"));
    assert_eq!(p.read_in(list, Role::ListBoxOption, "Green", |n| n.is_selected()), None);
    p.act_in(list, Role::ListBoxOption, "Green", Action::Click, None);
    assert_eq!(p.state().search, "Green");
    assert!(!p.has(Role::ListBox, "Search"));
    // P31
    let pane = p.read(Role::ScrollView, "History", |n| n.bounding_box()).expect("bounds");
    let beyond = (1..=30).map(|i| format!("Entry {i}")).find(|e| p.read(Role::Button, e, |n| n.bounding_box()).expect("bounds").y1 > pane.y1);
    let entry = beyond.expect("an entry beyond the edge");
    p.act(Role::Button, &entry, Action::ScrollIntoView);
    p.u.frames(30);
    assert!(p.state().history > 0.0);
    let at = p.read(Role::Button, &entry, |n| n.bounding_box()).expect("bounds");
    assert!(at.y0 >= pane.y0 - 1.0 && at.y1 <= pane.y1 + 1.0, "{entry} at {at:?} in {pane:?}");
    // P32
    assert!(p.has(Role::Tree, "Project files"));
    assert_eq!(p.read(Role::TreeItem, "src", expanded), Some(false));
    p.act(Role::TreeItem, "src", Action::Expand);
    assert!(p.state().open.contains(&"src"));
    assert_eq!(p.focus(), "src");
    assert_eq!(p.read(Role::TreeItem, "src", set_position), Some((1, 2)));
    assert_eq!(p.read(Role::TreeItem, "main.rs", |n| (set_position(n), n.data().is_expanded())), (Some((2, 2)), None));
    p.act(Role::TreeItem, "main.rs", Action::Click);
    assert_eq!(p.state().file, Some("main"));
    assert_eq!(p.focus(), "main.rs");
    p.act(Role::TreeItem, "src", Action::Collapse);
    assert!(!p.state().open.contains(&"src") && !p.has(Role::TreeItem, "main.rs"));
    assert_eq!(p.focus(), "src");
    // P33
    assert!(p.has(Role::Grid, "Team"));
    p.act(Role::ColumnHeader, "Job", Action::Click);
    assert!(p.state().order.is_some_and(|o| o.column == 1 && !o.descending));
    assert_eq!(p.focus(), "Job");
    assert_eq!(p.read(Role::ColumnHeader, "Job", |n| n.data().sort_direction()), Some(SortDirection::Ascending));
    p.act(Role::GridCell, "Manager", Action::Click);
    assert_eq!(p.state().member, Some("Manager"));
    assert_eq!(p.focus(), "Manager");
    assert!(p.read(Role::GridCell, "Manager", |n| n.description()).is_some_and(|d| d.contains("Cleo")));
    // P34
    assert!(p.has(Role::Grid, "Labels"));
    assert!(p.read(Role::GridCell, "Urgent", |n| n.description()).is_some_and(|d| d.contains("Press Delete")));
    p.act(Role::GridCell, "Urgent", Action::Click);
    assert!(!p.state().marked.is_empty());
    assert_eq!(p.focus(), "Urgent");
    p.act(Role::Button, "Remove Urgent", Action::Click);
    assert_eq!(p.state().removed, ["urgent"]);
    assert_eq!(p.focus(), "Later");
    // P35
    let list = p.read(Role::ListBox, "Commands", |n| n.locate().0);
    assert_eq!(p.read(Role::SearchInput, "Commands", |n| n.data().controls().to_vec()), [list]);
    p.act(Role::SearchInput, "Commands", Action::Focus);
    assert_eq!(p.focus(), "New note");
    p.u.key(Key::ArrowDown);
    p.u.frames(4);
    assert_eq!(p.focus(), "Open note");
    assert_eq!(p.read(Role::ListBoxOption, "Open note", |n| (set_position(n), n.is_selected())), (Some((2, 3)), None));
    p.act(Role::ListBoxOption, "Open note", Action::Click);
    assert_eq!(p.state().ran, ["open"]);
    assert_eq!(p.focus(), "Open note");
    // P36
    p.act(Role::EditableComboBox, "Town", Action::Expand);
    let bounds = |n: &AccessKitNode<'_>| n.bounding_box().expect("bounds");
    let field = p.read(Role::EditableComboBox, "Town", bounds);
    let list = p.read(Role::ListBox, "Town", bounds);
    let option = p.read(Role::ListBoxOption, WIDE, bounds);
    assert!(option.width() > 2.0 * field.width() && option.x0 >= list.x0 - 1.0 && option.x1 <= list.x1 + 1.0, "{field:?} {list:?} {option:?}");
    assert!(list.x0 >= 0.0 && list.x1 <= 660.0, "{list:?}");
    p.act(Role::EditableComboBox, "Town", Action::Collapse);
    assert!(!p.has(Role::ListBox, "Town"));
}

#[test]
fn a_click_is_enough_where_a_platform_has_no_expand() {
    // AccessKit offers a client of AT-SPI one action, the click.
    let mut p = Page::new();
    p.act(Role::Button, "Settings", Action::Click);
    assert!(p.state().dialog && p.has(Role::Dialog, "Settings"));
    p.act(Role::Button, "Close", Action::Click);
    assert_eq!(p.focus(), "Settings");
    p.act(Role::Button, "Details", Action::Click);
    assert!(p.state().details);
    p.act(Role::Button, "Details", Action::Click);
    assert!(!p.state().details);
    p.act(Role::Button, "Actions", Action::Click);
    assert_eq!(p.focus(), "Duplicate");
    p.act(Role::MenuItem, "Share", Action::Click);
    assert_eq!(p.focus(), "Email");
    p.act(Role::MenuItem, "Email", Action::Click);
    assert_eq!(p.state().chosen, ["Email"]);
    p.act(Role::MenuItem, "File", Action::Click);
    assert_eq!(p.focus(), "Quit");
    p.act(Role::MenuItem, "Quit", Action::Click);
    p.act(Role::ComboBox, "Theme colour", Action::Click);
    assert!(p.has(Role::ListBox, "Theme colour"));
    p.act_in(Some((Role::ListBox, "Theme colour")), Role::ListBoxOption, "Green", Action::Click, None);
    assert_eq!(p.state().theme, Some("green"));
    // A combobox has a button for that. An autocomplete has none, and a tree no click that expands: they need the keys.
    p.act(Role::EditableComboBox, "Search", Action::Focus);
    p.u.key(Key::ArrowDown);
    p.u.frames(8);
    assert!(p.has(Role::ListBox, "Search"));
    p.act_in(Some((Role::ListBox, "Search")), Role::ListBoxOption, "Green", Action::Click, None);
    assert_eq!(p.state().search, "Green");
    p.act(Role::TreeItem, "src", Action::Focus);
    p.u.key(Key::ArrowRight);
    p.u.frames(4);
    assert!(p.has(Role::TreeItem, "main.rs"));
}

#[test]
fn after_a_failure_what_was_open_is_closed_for_the_next_check() {
    let mut p = Page::new();
    p.act(Role::Button, "Delete file", Action::Expand);
    assert!(p.state().alert);
    let tidy = |p: &mut Page| {
        p.shared.lock().unwrap().escapes = 4;
        for _ in 0..4 {
            let mut raw = egui::RawInput::default();
            p.u.harness().state_mut().input(&mut raw);
            for event in raw.events {
                p.u.harness().event(event);
            }
            p.u.frames(8);
        }
        assert_eq!(p.state().escapes, 0);
    };
    tidy(&mut p);
    assert!(!p.state().alert && !p.has(Role::AlertDialog, "Delete file?"));
    p.act(Role::Button, "Actions", Action::Expand);
    p.act(Role::MenuItem, "Share", Action::Expand);
    assert!(p.has(Role::Menu, "Share"));
    tidy(&mut p);
    assert!(!p.has(Role::Menu, "Share") && !p.has(Role::Menu, "Actions"));
}
