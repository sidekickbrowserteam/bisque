//! # bisque-probe: the L2 platform probe (PLAN §6.1)
//!
//! The kittest tests (L1) check the AccessKit tree Bisque builds. This checks the next hop:
//! what the operating system's accessibility API, the one screen readers use, actually
//! exposes. On Windows that is UI Automation (NVDA, Narrator and JAWS read it).
//!
//! It opens a small window with the fixture (buttons, a checkbox, a combobox, a dialog, an
//! alert dialog, the announcer's live regions). A second thread connects to it as a UI
//! Automation client, exactly as a screen reader would, and checks:
//! - names, control types, ARIA roles, descriptions, live settings and positions;
//! - focus;
//! - that UI Automation patterns (Invoke, Toggle, ExpandCollapse) drive the widgets;
//! - that the page under a modal dialog ignores them.
//!
//! Then it writes `target/probe-report.txt`, prints it, closes the window, and exits with 1
//! if anything failed.
//!
//! Run: `vc cargo run -p bisque-probe --profile fast`. The window shows for a few seconds;
//! don't touch the mouse or keyboard meanwhile. `-- --manual` only shows the fixture, for
//! trying it with NVDA or Narrator by hand.
//!
//! Unsafe code is needed for the COM calls, and lives only in this crate, which is a dev
//! tool and isn't shipped.

use std::sync::{Arc, Mutex};

use bisque_ui::wireframe::Wireframe;
use bisque_ui::{
    Button, Checkbox, Collection, Column, Combobox, ContextMenu, Dialog, Disclosure, Grid, Item, Link, ListBox, MenuButton, Menubar, RadioGroup, Select,
    Selection, Separator, Switch, Tabs, ToastOptions, Toasts, ToggleButton, Toolbar, Tree, TreeData, TreeNode,
};

/// The fixture's state, shared with the probe thread.
#[derive(Default, Clone, Debug)]
pub struct Shared {
    pub wifi: bool,
    pub dialog: bool,
    pub alert: bool,
    pub fruit: Option<&'static str>,
    pub deleted: bool,
    pub settings_presses: u32,
    pub bold: bool,
    pub bluetooth: bool,
    pub size: Option<&'static str>,
    pub docs: u32,
    pub section: Option<&'static str>,
    pub copies: u32,
    pub details: bool,
    pub volume: f64,
    pub qty: Option<f64>,
    /// Menu items chosen, in order.
    pub chosen: Vec<&'static str>,
    pub word_wrap: bool,
    /// Colours selected in the listbox.
    pub colours: Selection<&'static str>,
    /// The select's choice.
    pub theme: Option<&'static str>,
    /// The multiple combobox's choice.
    pub palette: Selection<&'static str>,
    /// The autocomplete's text.
    pub search: String,
    /// The tree's choice and open nodes.
    pub file: Option<&'static str>,
    pub open: bisque_ui::Expanded<&'static str>,
    /// The grid's row and order.
    pub member: Option<&'static str>,
    pub order: Option<bisque_ui::Sort>,
    /// The tags chosen and removed.
    pub marked: Selection<&'static str>,
    pub removed: Vec<&'static str>,
    /// How far the scroll area is scrolled.
    pub history: f32,
    /// The probe asks the app to receive Shift+F10 (UIA can't send keys).
    pub press_context_key: bool,
    /// Toasts shown.
    pub toasts: usize,
    pub done: Option<i32>,
    /// Checks finished so far, shown in the window.
    pub checked: usize,
}

struct Fixture {
    items: Vec<Item<&'static str>>,
    sizes: Vec<Item<&'static str>>,
    colours: Collection<&'static str>,
    files: TreeData<&'static str>,
    team: Collection<&'static str>,
    columns: [Column; 2],
    s: Shared,
    shared: Arc<Mutex<Shared>>,
    toasts: Toasts<()>,
    toast_added: bool,
}

fn button(ui: &mut egui::Ui, label: &str) -> bool {
    button_r(ui, label).1
}

fn button_r(ui: &mut egui::Ui, label: &str) -> (egui::Response, bool) {
    let out = Button::new(label).show(ui, |ui, _| {
        egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(label));
    });
    (out.response, out.pressed.is_some())
}

/// A menu button with a submenu and a checkbox item, a context menu and a menubar.
fn menus(ui: &mut egui::Ui, s: &mut Shared) {
    let Shared { chosen, word_wrap, .. } = s;
    let mut item = |ui: &mut egui::Ui, m: &mut bisque_ui::MenuParts, label: &'static str| {
        if m.item(ui, label, false, |ui, _| ui.label(label)).chosen.is_some() {
            chosen.push(label);
        }
    };
    MenuButton::new("Actions").show(
        ui,
        |ui, _| {
            ui.label("Actions");
        },
        |ui, m| {
            item(ui, m, "Duplicate");
            m.checkbox(ui, word_wrap, "Word wrap", false, |ui, st| ui.label(if st.checked == Some(true) { "x Word wrap" } else { "Word wrap" }));
            m.submenu(
                ui,
                "Share",
                false,
                |ui, _| {
                    ui.label("Share >");
                },
                |ui, m| item(ui, m, "Email"),
            );
        },
    );
    let canvas = Button::new("Canvas").show(ui, |ui, _| ui.label("Canvas"));
    ContextMenu::new("Canvas actions").show(&canvas.response, |ui, m| item(ui, m, "Paste"));
    Menubar::new("App").show(ui, |ui, bar| {
        bar.menu(ui, "File", false, |ui, _| drop(ui.label("File")), |ui, m| item(ui, m, "Quit"));
        bar.menu(ui, "Help", false, |ui, _| drop(ui.label("Help")), |ui, m| item(ui, m, "About"));
    });
}

impl eframe::App for Fixture {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if std::mem::take(&mut self.shared.lock().unwrap().press_context_key) {
            for pressed in [true, false] {
                raw.events.push(egui::Event::Key { key: egui::Key::F10, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::SHIFT });
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let checked = self.shared.lock().unwrap().checked;
        let ctx = ui.ctx().clone();
        let s = &mut self.s;
        if !std::mem::replace(&mut self.toast_added, true) {
            self.toasts.add(&ctx, "Welcome back", (), ToastOptions { timeout: None, ..ToastOptions::default() });
        }
        let mut triggers = None;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label(format!("Checking, please wait: {checked} checks done. This window closes itself."));
            ui.horizontal(|ui| {
                let (settings, pressed) = button_r(ui, "Settings");
                if pressed {
                    s.dialog = true;
                    s.settings_presses += 1;
                }
                let (delete, pressed) = button_r(ui, "Delete file");
                if pressed {
                    s.alert = true;
                }
                triggers = Some((settings, delete));
            });
            Checkbox::new(&mut s.wifi, "Wi-Fi").show(ui, |ui, _| ui.label("Wi-Fi"));
            Combobox::new("Fruit", &self.items, &mut s.fruit).show(ui, &mut Wireframe);
            ui.horizontal(|ui| {
                ToggleButton::new(&mut s.bold, "Bold").show(ui, |ui, st| ui.label(if st.on { "[Bold]" } else { "Bold" }));
                Switch::new(&mut s.bluetooth, "Bluetooth").show(ui, |ui, st| ui.label(if st.on { "Bluetooth: on" } else { "Bluetooth: off" }));
            });
            RadioGroup::new("Size", &self.sizes, &mut s.size).show(ui, |ui, item, st| {
                ui.label(format!("{} {}", if st.checked { "(o)" } else { "( )" }, item.label));
            });
            if Link::new("Docs").url("https://example.com/docs").show(ui, |ui, _| ui.label("Docs")).followed.is_some() {
                s.docs += 1;
            }
            Separator::new().show(ui, |ui| {
                ui.separator();
            });
            let tabs = Tabs::new("Sections", &mut s.section).show(ui, |list, ui| {
                ui.horizontal(|ui| {
                    for (k, l) in [("a", "Alpha"), ("b", "Beta"), ("c", "Gamma")] {
                        list.tab(ui, k, l, false, |ui, st| {
                            ui.label(if st.selected { format!("[{l}]") } else { l.to_owned() });
                        });
                    }
                });
            });
            tabs.panel(ui, |ui, k| {
                ui.label(format!("Section {k}"));
            });
            let copies = &mut s.copies;
            Toolbar::new("Format").show(ui, |ui| {
                ui.horizontal(|ui| {
                    button(ui, "Cut");
                    if button(ui, "Copy") {
                        *copies += 1;
                    }
                });
            });
            Disclosure::new("Details", &mut s.details)
                .trigger(ui, |ui, st| {
                    ui.label(if st.open { "v Details" } else { "> Details" });
                })
                .panel(ui, |ui| {
                    ui.label("Shipping takes 3 days.");
                });
            ui.horizontal(|ui| {
                bisque_ui::NumberField::new("Quantity", &mut s.qty).range(Some(0.0), Some(10.0), None).show(ui, |ui, p| {
                    p.decrement(ui, |ui, _| ui.label(" - "));
                    p.input(ui, 60.0);
                    p.increment(ui, |ui, _| ui.label(" + "));
                });
            });
            bisque_ui::ProgressBar::new("Upload", Some(40.0)).show(ui, egui::vec2(200.0, 6.0), |ui, st| {
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(st.rect.min, egui::vec2(st.rect.width() * st.fraction as f32, st.rect.height())),
                    2.0,
                    ui.visuals().selection.bg_fill,
                );
            });
            bisque_ui::Slider::single("Volume", &mut s.volume).show(ui, egui::vec2(200.0, 20.0), |ui, st| {
                let p = ui.painter();
                p.line_segment([st.point_at(0.0), st.point_at(1.0)], ui.visuals().widgets.inactive.fg_stroke);
                for t in &st.thumbs {
                    p.circle_filled(t.rect.center(), 6.0, ui.visuals().widgets.active.fg_stroke.color);
                }
            });
        });
        egui::Area::new(egui::Id::unique("menus")).fixed_pos(egui::pos2(260.0, 40.0)).show(&ctx, |ui| menus(ui, s));
        egui::Area::new(egui::Id::unique("colours")).fixed_pos(egui::pos2(260.0, 200.0)).show(&ctx, |ui| {
            ListBox::multiple("Colours", &self.colours, &mut s.colours).show(ui, |ui, item, st| {
                ui.label(format!("{} {}", if st.selected { "[x]" } else { "[ ]" }, item.label));
            });
        });
        egui::Area::new(egui::Id::unique("theme")).fixed_pos(egui::pos2(260.0, 290.0)).show(&ctx, |ui| {
            let select = Select::single("Theme colour", &self.colours, &mut s.theme).placeholder("Pick one").frame(egui::Frame::popup(ui.style()));
            select.show(
                ui,
                |ui, st| {
                    egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(format!("{} v", st.text)));
                },
                |ui, item, _| {
                    ui.label(&item.label);
                },
            );
        });
        egui::Area::new(egui::Id::unique("palette")).fixed_pos(egui::pos2(260.0, 330.0)).show(&ctx, |ui| {
            ui.spacing_mut().text_edit_width = 180.0;
            Combobox::multiple("Palette", &self.colours, &mut s.palette).show(ui, &mut Wireframe);
            bisque_ui::Autocomplete::new("Search", &self.colours, &mut s.search).show(ui, &mut Wireframe);
        });
        egui::Area::new(egui::Id::unique("history")).fixed_pos(egui::pos2(260.0, 460.0)).show(&ctx, |ui| {
            ui.set_width(180.0);
            let out = bisque_ui::ScrollArea::vertical("History").max_height(90.0).show(ui, Wireframe::scroll_bar, |ui| {
                for i in 1..=30 {
                    button(ui, &format!("Entry {i}"));
                }
            });
            s.history = out.offset.y;
        });
        egui::Area::new(egui::Id::unique("files")).fixed_pos(egui::pos2(260.0, 560.0)).show(&ctx, |ui| {
            Tree::single("Project files", &self.files, &mut s.open, &mut s.file).show(ui, |ui, item, row| {
                ui.horizontal(|ui| {
                    ui.add_space(row.level as f32 * 16.0);
                    let mark = [" ", "+", "-"][row.expanded.map_or(0, |open| 1 + usize::from(open))];
                    row.toggle(ui, |ui, _| ui.label(mark));
                    ui.label(&item.label);
                });
            });
        });
        egui::Area::new(egui::Id::unique("team")).fixed_pos(egui::pos2(460.0, 560.0)).show(&ctx, |ui| {
            ui.set_width(180.0);
            let Shared { member, order, .. } = s;
            Grid::single("Team", &self.columns, &self.team, member).sort(order).row_height(20.0).show(
                ui,
                |ui, h| drop(ui.label(h.label)),
                |ui, c| drop(c.text(ui, if c.column == 0 { &c.row.label } else { c.row.key })),
            );
        });
        egui::Area::new(egui::Id::unique("labels")).fixed_pos(egui::pos2(460.0, 500.0)).show(&ctx, |ui| {
            ui.set_width(180.0);
            let names = [("urgent", "Urgent"), ("later", "Later"), ("done", "Done")];
            let tags = Collection::new(names.iter().filter(|n| !s.removed.contains(&n.0)).map(|n| Item::new(n.0, n.1)).collect());
            let out = bisque_ui::TagGroup::multiple("Labels", &tags, &mut s.marked).removable(true).show(ui, |ui, item, tag| {
                ui.label(&item.label);
                tag.remove(ui, |ui, _| drop(ui.label("x")));
            });
            s.removed.extend(out.removed);
        });
        let (settings, delete) = triggers.expect("drawn");
        Dialog::new("settings", &mut s.dialog).trigger(&settings).show(&ctx, |ui, parts| {
            parts.title(ui, "Settings", |ui| ui.heading("Settings"));
            parts.description(ui, "Changes apply at once.", |ui| ui.label("Changes apply at once."));
            button(ui, "Dark mode");
            parts.close(ui, "Close", |ui, _| ui.label("Close"));
        });
        let mut deleted = false;
        Dialog::alert("delete", &mut s.alert).trigger(&delete).show(&ctx, |ui, parts| {
            parts.title(ui, "Delete file?", |ui| ui.heading("Delete file?"));
            parts.description(ui, "This can't be undone.", |ui| ui.label("This can't be undone."));
            // Delete first: the cancel part still takes focus.
            if button(ui, "Delete") {
                deleted = true;
                parts.request_close();
            }
            parts.cancel(ui, "Cancel", |ui, _| ui.label("Cancel"));
        });
        s.deleted |= deleted;
        self.toasts.show(&ctx, egui::Align2::RIGHT_BOTTOM, egui::vec2(-8.0, -8.0), |ui, t| {
            egui::Frame::new().inner_margin(6).show(ui, |ui| {
                ui.label(t.text);
                t.action(ui, "Dismiss", |ui, _| ui.label("Dismiss"));
            });
        });
        s.toasts = self.toasts.keys().len();
        let mut shared = self.shared.lock().unwrap();
        // What the probe thread sets stays as it is now, not as it was when the frame began.
        let done = shared.done;
        *shared = Shared { done, checked: shared.checked, press_context_key: shared.press_context_key, ..s.clone() };
        if done.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

#[cfg(windows)]
mod uia;

fn main() {
    let manual = std::env::args().any(|a| a == "--manual");
    // Replaces the last run's report: a crash before the first check must not leave it standing.
    #[cfg(windows)]
    if !manual {
        write_report("UNFINISHED: the window hasn't opened yet, or never did.\n");
    }
    let shared = Arc::new(Mutex::new(Shared::default()));
    let items =
        vec![Item::new("apple", "Apple"), Item::new("banana", "Banana"), Item::new("blueberry", "Blueberry").disabled(true), Item::new("cherry", "Cherry")];
    let sizes = vec![Item::new("s", "Small"), Item::new("m", "Medium"), Item::new("l", "Large")];
    let colours = Collection::new(vec![Item::new("red", "Red"), Item::new("green", "Green"), Item::new("blue", "Blue")]);
    let files = TreeData::new([
        TreeNode::new("src", "src").children([TreeNode::new("lib", "lib.rs"), TreeNode::new("main", "main.rs")]),
        TreeNode::new("readme", "README.md"),
    ]);
    let team = Collection::new(vec![Item::new("Engineer", "Ada"), Item::new("Manager", "Cleo")]);
    let columns = [Column::new("Name"), Column::new("Job").sortable(true)];
    let options =
        eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([660.0, 680.0]).with_title(uia_title()), ..Default::default() };
    let for_app = shared.clone();
    let result = eframe::run_native(
        "bisque-probe",
        options,
        Box::new(move |cc| {
            bisque_ui::install(&cc.egui_ctx);
            if !manual {
                start_probe(cc.egui_ctx.clone(), for_app.clone());
            }
            Ok(Box::new(Fixture {
                items,
                sizes,
                colours,
                files,
                team,
                columns,
                s: Shared::default(),
                shared: for_app,
                toasts: Toasts::new("probe", 3),
                toast_added: false,
            }))
        }),
    );
    if let Err(e) = result {
        eprintln!("bisque-probe: the window failed: {e}");
        std::process::exit(2);
    }
    let (done, checked) = {
        let s = shared.lock().unwrap();
        (s.done, s.checked)
    };
    if done.is_none() && !manual {
        eprintln!("bisque-probe: the window was closed after {checked} checks, before the probe finished");
        std::process::exit(3);
    }
    std::process::exit(done.unwrap_or(0));
}

fn uia_title() -> &'static str {
    "Bisque probe"
}

/// Written after every check, so a run that is cut short still says how far it got.
#[cfg(windows)]
pub(crate) fn write_report(text: &str) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/probe-report.txt");
    if let Err(e) = std::fs::write(&path, text) {
        eprintln!("bisque-probe: can't write {}: {e}", path.display());
    }
}

#[cfg(windows)]
fn start_probe(ctx: egui::Context, shared: Arc<Mutex<Shared>>) {
    std::thread::spawn(move || {
        let report = uia::run(&ctx, &shared, uia_title());
        let failed = report.iter().any(|r| !r.ok);
        let text = uia::format(&report);
        println!("{text}");
        write_report(&text);
        shared.lock().unwrap().done = Some(i32::from(failed));
        ctx.request_repaint();
    });
}

#[cfg(not(windows))]
fn start_probe(ctx: egui::Context, shared: Arc<Mutex<Shared>>) {
    eprintln!("bisque-probe: only the Windows (UI Automation) probe exists so far; AT-SPI and NSAccessibility come later");
    shared.lock().unwrap().done = Some(0);
    ctx.request_repaint();
}
