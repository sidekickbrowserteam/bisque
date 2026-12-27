//! An example app in the look of Gesso: things to do. It is a page of the gallery and an app of its own:
//! `cargo run -p bisque-gallery --example tasks`.
//!
//! In your app the look is in files of your own (`cargo gesso add`): `crate::ui` instead of `gesso_ui`.

use bisque_ui::core::Date;
use bisque_ui::{Button, Checkbox, Collection, DatePicker, Dialog, Item, Menubar, ProgressBar, Select, TextField, ToastOptions, Toasts, ToggleGroup};
use egui::{vec2, Align, Frame, Label, Layout, Margin, RichText, Ui, Vec2};
use gesso_ui::dialog::{cancel, close, text};
use gesso_ui::menu::{item, radio_item, separator};
use gesso_ui::{bar_menu, button, card, checkbox, date_picker, dialog, menubar, progress, select, text_field, toast, toggle_group, Size, Variant};

#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub key: u32,
    pub name: String,
    pub done: bool,
    pub due: Option<Date>,
    pub list: Option<u32>,
}

/// Which of them are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Show {
    All,
    Open,
    Done,
}

impl Show {
    const ALL: [(Self, &'static str); 3] = [(Self::All, "All"), (Self::Open, "Open"), (Self::Done, "Done")];

    fn has(self, task: &Task) -> bool {
        match self {
            Self::All => true,
            Self::Open => !task.done,
            Self::Done => task.done,
        }
    }
}

/// The app. Its state is what an app would save.
pub struct Tasks {
    today: Date,
    pub tasks: Vec<Task>,
    next: u32,
    typed: String,
    show: Option<Show>,
    lists: Collection<u32>,
    /// A copy while it is edited: "Cancel" only drops it.
    edited: Option<Task>,
    editing: bool,
    clearing: bool,
    /// Each has what "Undo" brings back.
    toasts: Toasts<Vec<Task>>,
}

impl Tasks {
    /// Some tasks. An app asks the clock for `today`.
    pub fn new(today: Date) -> Self {
        let task =
            |key, name: &str, done, days: Option<i32>, list| Task { key, name: name.into(), done, due: days.map(|d| today.plus_days(d)), list: Some(list) };
        Self {
            today,
            tasks: vec![
                task(1, "Book the train", true, None, 1),
                task(2, "Send the invoice", false, Some(1), 2),
                task(3, "Water the plants", false, Some(3), 1),
                task(4, "Write the report", false, None, 2),
            ],
            next: 5,
            typed: String::new(),
            show: Some(Show::All),
            lists: Collection::new(vec![Item::new(1, "Home"), Item::new(2, "Work")]),
            edited: None,
            editing: false,
            clearing: false,
            toasts: Toasts::new("tasks toasts", 3),
        }
    }

    /// The whole app. Its messages are at the bottom right, `offset` away from there.
    pub fn show(&mut self, ui: &mut Ui, offset: Vec2) {
        let ctx = ui.ctx().clone();
        ui.spacing_mut().item_spacing.y = 12.0;
        self.menus(ui);
        self.new_task(ui);
        let done = self.tasks.iter().filter(|t| t.done).count();
        if !self.tasks.is_empty() {
            progress(ui, ProgressBar::new("Done so far", Some(100.0 * done as f64 / self.tasks.len() as f64)));
        }
        let which: Vec<_> = Show::ALL.iter().map(|(key, name)| Item::new(*key, *name)).collect();
        toggle_group(ui, ToggleGroup::one("Which to show", &which, &mut self.show).keep_one(true));
        card(ui, |ui| self.list(ui));
        self.edit(ui);
        self.clear(ui);
        let mut back = Vec::new();
        self.toasts.show(&ctx, egui::Align2::RIGHT_BOTTOM, offset, |ui, parts| {
            if toast::with_action(ui, parts, "Undo") {
                back.extend(parts.content.iter().cloned());
            }
        });
        self.tasks.extend(back);
        self.tasks.sort_by_key(|t| t.key);
    }

    fn menus(&mut self, ui: &mut Ui) {
        menubar(ui, Menubar::new("Things to do"), |ui, bar| {
            bar_menu(ui, bar, "Tasks", |ui, menu| {
                if item(ui, menu, "All are done", "") {
                    self.tasks.iter_mut().for_each(|t| t.done = true);
                }
                separator(ui, menu);
                self.clearing |= item(ui, menu, "Delete what is done…", "");
            });
            bar_menu(ui, bar, "View", |ui, menu| {
                for (key, name) in Show::ALL {
                    radio_item(ui, menu, &mut self.show, Some(key), name);
                }
            });
        });
    }

    fn new_task(&mut self, ui: &mut Ui) {
        let entered = text_field(ui, TextField::new("A new task", &mut self.typed).description("Enter adds it.")).submitted;
        let name = self.typed.trim();
        let pressed = button(ui, Button::new("Add").disabled(name.is_empty()), Variant::Primary).pressed.is_some();
        if (entered || pressed) && !name.is_empty() {
            self.tasks.push(Task { key: self.next, name: name.to_owned(), done: false, due: None, list: None });
            self.next += 1;
            self.typed.clear();
        }
    }

    fn list(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 8.0;
        let show = self.show.unwrap_or(Show::All);
        let muted = gesso_ui::theme::colors(ui).muted_foreground;
        let mut edit = None;
        for task in self.tasks.iter_mut().filter(|t| show.has(t)) {
            let list = task.list.and_then(|key| self.lists.item(&key)).map(|list| list.label.clone());
            let due = task.due.map(|d| format!("due {d}"));
            let says = [list, due].into_iter().flatten().collect::<Vec<_>>().join(", ");
            let width = (ui.available_width() - gesso_ui::button::face_width(ui, "Edit", Size::Small, false) - ui.spacing().item_spacing.x).max(24.0);
            let rtl = bisque_ui::locale(ui.ctx()).is_rtl();
            let (line, column) = if rtl { (Layout::right_to_left(Align::Min), Align::Max) } else { (Layout::left_to_right(Align::Min), Align::Min) };
            // Its place in the list may change, its key doesn't.
            ui.push_id(task.key, |ui| {
                ui.with_layout(line, |ui| {
                    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(column), |ui| {
                        ui.set_width(width);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        // The button is higher than the line of a checkbox: both texts are in the middle of one line.
                        ui.add_space((gesso_ui::theme::current(ui.ctx()).height - 4.0 - 24.0) / 2.0);
                        checkbox(ui, Checkbox::new(&mut task.done, &task.name));
                        if !says.is_empty() {
                            // Under the name.
                            let side = if rtl { Margin { right: 24, ..Margin::ZERO } } else { Margin { left: 24, ..Margin::ZERO } };
                            let says = Label::new(RichText::new(says).small().color(muted)).selectable(false);
                            Frame::new().inner_margin(side).show(ui, |ui| ui.add(says));
                        }
                    });
                    // Every button says which task it is for; what is seen is short.
                    let look = Variant::Ghost.size(Size::Small);
                    let out = Button::new(format!("Edit {}", task.name)).show(ui, |ui, state| gesso_ui::button::paint(ui, state, "Edit", look));
                    if out.pressed.is_some() {
                        edit = Some(task.clone());
                    }
                });
            });
        }
        if !self.tasks.iter().any(|t| show.has(t)) {
            ui.label(RichText::new("Nothing here.").color(muted));
        }
        if edit.is_some() {
            (self.edited, self.editing) = (edit, true);
        }
    }

    fn edit(&mut self, ui: &Ui) {
        let Some(mut task) = self.edited.take() else { return };
        let (mut save, mut delete) = (false, false);
        dialog(ui.ctx(), Dialog::new("tasks edit", &mut self.editing), "Edit the task", |ui, d| {
            text_field(ui, TextField::new("Name", &mut task.name));
            select(ui, Select::single("List", &self.lists, &mut task.list).placeholder("None"));
            date_picker(ui, DatePicker::new("Due", &mut task.due, self.today));
            ui.horizontal_wrapped(|ui| {
                save = close(ui, d, "Save", Variant::Primary);
                cancel(ui, d, "Cancel");
                delete = close(ui, d, "Delete the task", Variant::Destructive);
            });
        });
        if delete {
            self.remove(ui, |t| t.key == task.key, "The task is deleted");
        } else if save {
            if let Some(old) = self.tasks.iter_mut().find(|t| t.key == task.key) {
                *old = task.clone();
            }
        }
        // Kept while the dialog is open.
        self.edited = self.editing.then_some(task);
    }

    fn clear(&mut self, ui: &Ui) {
        let mut delete = false;
        dialog(ui.ctx(), Dialog::alert("tasks clear", &mut self.clearing), "Delete all that is done?", |ui, d| {
            text(ui, d, "What is still open stays.");
            ui.horizontal_wrapped(|ui| {
                cancel(ui, d, "Keep them");
                delete = close(ui, d, "Delete them", Variant::Destructive);
            });
        });
        if delete {
            self.remove(ui, |t| t.done, "What was done is deleted");
        }
    }

    /// Takes tasks away, and says so with a way back.
    fn remove(&mut self, ui: &Ui, which: impl Fn(&Task) -> bool, says: &str) {
        let (gone, left) = std::mem::take(&mut self.tasks).into_iter().partition(which);
        self.tasks = left;
        // It stays until it is closed: who reads slowly needs the button too.
        self.toasts.add(ui.ctx(), says, gone, ToastOptions { timeout: None, ..ToastOptions::default() });
    }
}
