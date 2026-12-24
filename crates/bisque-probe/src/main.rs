//! # bisque-probe: the L2 platform probe (PLAN §6.1)
//!
//! The kittest tests (L1) check the AccessKit tree Bisque builds. This checks the next hop:
//! what the operating system's accessibility API, the one screen readers use, actually
//! exposes. On Windows that is UI Automation (NVDA, Narrator and JAWS read it): `uia.rs`. On Linux
//! it is AT-SPI (Orca reads it): `at_spi.rs`. Both make the same checks on the same page.
//!
//! It opens a small window with the fixture (buttons, a checkbox, a combobox, a dialog, an
//! alert dialog, the announcer's live regions). A second thread connects to it as a client of
//! that API, exactly as a screen reader would, and checks:
//! - names, roles, states, descriptions, live regions and positions;
//! - focus;
//! - that the API's own actions (Invoke, Toggle, ExpandCollapse; DoAction, SelectChild) drive the widgets;
//! - that the page under a modal dialog ignores them.
//!
//! It writes `target/probe-report.txt` and `target/probe-summary.md` (Markdown, for a workflow's
//! summary) as it goes, closes the window by itself, at the latest after [`TIME_LIMIT`], and exits
//! with 0 only if every check was made and passed ([`report::Report::exit_code`]). Whether the
//! focus is right can only be seen while the window is in front: a check without that is "not
//! checked", which isn't a failure of the component.
//!
//! What the API or AccessKit doesn't show can't be checked; the report lists it.
//!
//! GitHub runs it (`.github/workflows/probe.yml`), without a graphics card: on Windows with the
//! feature `software-renderer`, DirectX 12 on the processor, on Linux with Mesa's OpenGL on the
//! processor and a virtual X server. By hand: `vc cargo run -p bisque-probe --profile fast`. The
//! window shows for a few seconds; don't touch the mouse or keyboard meanwhile.
//! - `-- --take-focus` brings the window to the front, also from behind others. For a machine
//!   nobody sits at.
//! - `-- --manual` only shows the fixture, for trying it with NVDA or Narrator by hand.
//!
//! Unsafe code is needed for the COM calls, and lives only in this crate, which is a dev
//! tool and isn't shipped.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use bisque_ui::wireframe::Wireframe;
use bisque_ui::{
    announce, Button, Checkbox, Collection, Column, Combobox, ContextMenu, Dialog, Disclosure, Grid, Item, Link, ListBox, MenuButton, Menubar, Politeness,
    RadioGroup, SearchList, Select, Selection, Separator, Switch, Tabs, ToastOptions, Toasts, ToggleButton, Toolbar, Tree, TreeData, TreeNode,
};

use eframe::glow::HasContext as _;
use report::{End, Report};

#[cfg_attr(not(any(windows, target_os = "linux")), allow(dead_code, reason = "no checks there yet"))]
mod report;
#[cfg(any(windows, target_os = "linux"))]
mod run;

/// The probe ends by itself after this. One in which everything passes takes seconds; every check that fails can take several.
const TIME_LIMIT: Duration = Duration::from_secs(240);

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
    /// The commands the search list ran, and its text.
    pub ran: Vec<&'static str>,
    pub command: String,
    /// The choice of the combobox with an option wider than itself.
    pub town: Option<&'static str>,
    /// The probe asks the app to receive a key (an accessibility API can't send any).
    pub press: Option<(egui::Modifiers, egui::Key)>,
    /// The probe asks the app to announce [`SAID`].
    pub say: bool,
    /// After a failure the probe asks the app to close what is open: this many times Escape, and the dialogs.
    pub escapes: u8,
    /// How often the window lost the focus.
    pub blurs: usize,
    /// Toasts shown.
    pub toasts: usize,
    /// The probe has finished: the window closes.
    pub done: bool,
    /// Checks finished so far, shown in the window.
    pub checked: usize,
}

/// What the app announces if the probe asks for it: politely, and at once.
pub const SAID: [&str; 2] = ["Saved", "Connection lost"];

/// An option much wider than its combobox.
pub const WIDE: &str = "Llanfairpwllgwyngyllgogerychwyrndrobwll";

struct Fixture {
    items: Vec<Item<&'static str>>,
    sizes: Vec<Item<&'static str>>,
    colours: Collection<&'static str>,
    files: TreeData<&'static str>,
    team: Collection<&'static str>,
    columns: [Column; 2],
    commands: Collection<&'static str>,
    towns: Vec<Item<&'static str>>,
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
        self.input(raw);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}

impl Fixture {
    fn new(shared: Arc<Mutex<Shared>>) -> Self {
        Self {
            items: vec![
                Item::new("apple", "Apple"),
                Item::new("banana", "Banana"),
                Item::new("blueberry", "Blueberry").disabled(true),
                Item::new("cherry", "Cherry"),
            ],
            sizes: vec![Item::new("s", "Small"), Item::new("m", "Medium"), Item::new("l", "Large")],
            colours: Collection::new(vec![Item::new("red", "Red"), Item::new("green", "Green"), Item::new("blue", "Blue")]),
            files: TreeData::new([
                TreeNode::new("src", "src").children([TreeNode::new("lib", "lib.rs"), TreeNode::new("main", "main.rs")]),
                TreeNode::new("readme", "README.md"),
            ]),
            team: Collection::new(vec![Item::new("Engineer", "Ada"), Item::new("Manager", "Cleo")]),
            columns: [Column::new("Name"), Column::new("Job").sortable(true)],
            commands: Collection::new(vec![Item::new("new", "New note"), Item::new("open", "Open note"), Item::new("close", "Close note")]),
            towns: vec![Item::new("ulm", "Ulm"), Item::new("wide", WIDE)],
            s: Shared::default(),
            shared,
            toasts: Toasts::new("probe", 3),
            toast_added: false,
        }
    }

    /// The keys the probe asked for.
    fn input(&mut self, raw: &mut egui::RawInput) {
        let mut press = |key, modifiers| {
            raw.events.extend([true, false].map(|pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers }));
        };
        let mut shared = self.shared.lock().unwrap();
        if let Some((modifiers, key)) = shared.press.take() {
            press(key, modifiers);
        }
        if shared.escapes > 0 {
            shared.escapes -= 1;
            press(egui::Key::Escape, egui::Modifiers::NONE);
            (self.s.dialog, self.s.alert) = (false, false);
        }
    }

    fn draw(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let (checked, say) = {
            let mut shared = self.shared.lock().unwrap();
            (shared.checked, std::mem::take(&mut shared.say))
        };
        if say {
            announce(&ctx, SAID[0], Politeness::Polite);
            announce(&ctx, SAID[1], Politeness::Assertive);
        }
        let s = &mut self.s;
        s.blurs += ctx.input(|i| i.events.iter().filter(|e| matches!(e, egui::Event::WindowFocused(false))).count());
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
        egui::Area::new(egui::Id::unique("commands")).fixed_pos(egui::pos2(460.0, 200.0)).show(&ctx, |ui| {
            ui.set_width(180.0);
            let search = SearchList::new("Commands", &self.commands, &mut s.command).rows(20.0, 60.0);
            let out = search.show(ui, |ui, edit| ui.add(edit), |ui, item, _| drop(ui.label(&item.label)));
            s.ran.extend(out.chosen.map(|(command, _)| command));
        });
        egui::Area::new(egui::Id::unique("town")).fixed_pos(egui::pos2(460.0, 330.0)).show(&ctx, |ui| {
            ui.spacing_mut().text_edit_width = 100.0;
            Combobox::new("Town", &self.towns, &mut s.town).show(ui, &mut Wireframe);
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
        let Shared { done, checked, press, say, escapes, .. } = *shared;
        *shared = Shared { done, checked, press, say, escapes, ..s.clone() };
        if escapes > 0 {
            ctx.request_repaint();
        }
        if done {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

#[cfg(target_os = "linux")]
mod at_spi;
#[cfg(target_os = "linux")]
use at_spi as client;

#[cfg(windows)]
mod uia;
#[cfg(windows)]
use uia as client;

#[cfg(all(windows, feature = "software-renderer"))]
mod software;

#[cfg(test)]
mod tests;

/// The report, shared by the threads. It is written to disk after every change, so a run that is cut short still says how
/// far it got.
#[derive(Clone, Default)]
pub struct Log(Arc<Mutex<Report>>);

impl Log {
    pub fn change(&self, f: impl FnOnce(&mut Report)) -> Report {
        // A thread that panicked has left a report that is still worth having.
        let mut report = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        f(&mut report);
        let target = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
        for (file, text) in [("probe-report.txt", report.text()), ("probe-summary.md", report.summary())] {
            if let Err(e) = std::fs::write(target.join(file), text) {
                eprintln!("bisque-probe: can't write target/{file}: {e}");
            }
        }
        report.clone()
    }

    pub fn about(&self, line: String) {
        eprintln!("     {line}");
        self.change(|r| r.about.push(line));
    }

    /// Print the report and exit. If the run hasn't finished, `why` says how it ended.
    fn exit(&self, why: End) -> ! {
        let report = self.change(|r| {
            if r.end == End::Running {
                r.end = why;
            }
        });
        println!("{}", report.text());
        std::process::exit(report.exit_code());
    }
}

fn main() {
    let has = |flag: &str| std::env::args().any(|a| a == flag);
    let (manual, take_focus) = (has("--manual"), has("--take-focus"));
    let mut options =
        eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([660.0, 680.0]).with_title(TITLE), ..Default::default() };
    if take_focus {
        // All of it on a small screen.
        options.viewport = options.viewport.with_position([0.0, 0.0]);
    }
    #[cfg(all(windows, feature = "software-renderer"))]
    software::draw_with_the_processor(&mut options);
    let shared = Arc::new(Mutex::new(Shared::default()));
    let log = Log::default();
    if !manual {
        // Replaces the last run's report: a crash before the first check must not leave it standing.
        #[cfg(any(windows, target_os = "linux"))]
        log.change(|r| r.api = client::API);
        let log = log.clone();
        // Everything else can hang: the graphics driver, the accessibility API, the window.
        std::thread::spawn(move || {
            std::thread::sleep(TIME_LIMIT);
            log.exit(End::TimeUp(TIME_LIMIT.as_secs()));
        });
    }
    let (for_app, for_probe) = (shared.clone(), log.clone());
    let result = eframe::run_native(
        "bisque-probe",
        options,
        Box::new(move |cc| {
            bisque_ui::install(&cc.egui_ctx);
            if !manual {
                for_probe.about(renderer(cc));
                start_probe(cc.egui_ctx.clone(), for_app.clone(), for_probe, take_focus);
            }
            Ok(Box::new(Fixture::new(for_app)))
        }),
    );
    if manual {
        if let Err(e) = result {
            eprintln!("bisque-probe: the window failed: {e}");
            std::process::exit(2);
        }
        return;
    }
    log.exit(match result {
        Err(e) => End::NoWindow(e.to_string()),
        Ok(()) => End::Stopped("the window was closed before the last check".into()),
    });
}

const TITLE: &str = "Bisque probe";

/// What draws the window.
fn renderer(cc: &eframe::CreationContext<'_>) -> String {
    #[cfg(all(windows, feature = "software-renderer"))]
    if let Some(state) = &cc.wgpu_render_state {
        let info = state.adapter.get_info();
        return format!("drawn by wgpu, {:?}, {:?} ({:?}, driver {:?})", info.backend, info.name, info.device_type, info.driver_info);
    }
    match &cc.gl {
        // SAFETY: eframe has made the context current on this thread.
        Some(gl) => format!("drawn by OpenGL, {}", unsafe { gl.get_parameter_string(eframe::glow::RENDERER) }),
        None => "drawn by something unknown".into(),
    }
}

#[cfg(any(windows, target_os = "linux"))]
fn start_probe(ctx: egui::Context, shared: Arc<Mutex<Shared>>, log: Log, take_focus: bool) {
    std::thread::spawn(move || {
        let run = std::panic::AssertUnwindSafe(|| client::run(&ctx, &shared, &log, TITLE, take_focus));
        let end = match std::panic::catch_unwind(run) {
            Ok(()) => End::Finished,
            Err(_) => End::Stopped("the probe itself panicked (the message is above)".into()),
        };
        log.change(|r| r.end = end);
        shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner).done = true;
        ctx.request_repaint();
    });
}

#[cfg(not(any(windows, target_os = "linux")))]
fn start_probe(ctx: egui::Context, shared: Arc<Mutex<Shared>>, log: Log, _take_focus: bool) {
    log.change(|r| r.end = End::Stopped("only Windows (UI Automation) and Linux (AT-SPI) have checks so far".into()));
    shared.lock().unwrap().done = true;
    ctx.request_repaint();
}
