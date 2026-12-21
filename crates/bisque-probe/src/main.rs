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
use bisque_ui::{Button, Checkbox, Combobox, Disclosure, Item, Link, Overlay, RadioGroup, Separator, Switch, Tabs, ToggleButton, Toolbar};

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
    pub done: Option<i32>,
}

struct Fixture {
    items: Vec<Item<&'static str>>,
    sizes: Vec<Item<&'static str>>,
    s: Shared,
    shared: Arc<Mutex<Shared>>,
}

fn button(ui: &mut egui::Ui, label: &str) -> bool {
    Button::new(label)
        .show(ui, |ui, _| {
            egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(label));
        })
        .pressed
        .is_some()
}

impl eframe::App for Fixture {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // The probe thread may change the state (it never does; it only reads), but it decides
        // when we're done.
        let done = self.shared.lock().unwrap().done;
        let ctx = ui.ctx().clone();
        let s = &mut self.s;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                if button(ui, "Settings") {
                    s.dialog = true;
                    s.settings_presses += 1;
                }
                if button(ui, "Delete file") {
                    s.alert = true;
                }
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
        let mut open = s.dialog;
        Overlay::dialog("settings", &mut open).label("Settings").description("Changes apply at once.").show(&ctx, |ui, _| {
            button(ui, "Dark mode");
            if button(ui, "Close") {
                s.dialog = false;
            }
        });
        s.dialog &= open;
        let mut open = s.alert;
        Overlay::alert_dialog("delete", &mut open).label("Delete file?").description("This can't be undone.").show(&ctx, |ui, _| {
            if button(ui, "Cancel") {
                s.alert = false;
            }
            if button(ui, "Delete") {
                s.alert = false;
                s.deleted = true;
            }
        });
        s.alert &= open;
        let mut shared = self.shared.lock().unwrap();
        *shared = Shared { done, ..s.clone() };
        if done.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

#[cfg(windows)]
mod uia;

fn main() {
    let manual = std::env::args().any(|a| a == "--manual");
    let shared = Arc::new(Mutex::new(Shared::default()));
    let items =
        vec![Item::new("apple", "Apple"), Item::new("banana", "Banana"), Item::new("blueberry", "Blueberry").disabled(true), Item::new("cherry", "Cherry")];
    let sizes = vec![Item::new("s", "Small"), Item::new("m", "Medium"), Item::new("l", "Large")];
    let options =
        eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([480.0, 680.0]).with_title(uia_title()), ..Default::default() };
    let for_app = shared.clone();
    let result = eframe::run_native(
        "bisque-probe",
        options,
        Box::new(move |cc| {
            bisque_ui::install(&cc.egui_ctx);
            if !manual {
                start_probe(cc.egui_ctx.clone(), for_app.clone());
            }
            Ok(Box::new(Fixture { items, sizes, s: Shared::default(), shared: for_app }))
        }),
    );
    if let Err(e) = result {
        eprintln!("bisque-probe: the window failed: {e}");
        std::process::exit(2);
    }
    let code = shared.lock().unwrap().done.unwrap_or(0);
    std::process::exit(code);
}

fn uia_title() -> &'static str {
    "Bisque probe"
}

#[cfg(windows)]
fn start_probe(ctx: egui::Context, shared: Arc<Mutex<Shared>>) {
    std::thread::spawn(move || {
        let report = uia::run(&ctx, &shared, uia_title());
        let failed = report.iter().any(|r| !r.ok);
        let text = uia::format(&report);
        println!("{text}");
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/probe-report.txt");
        if let Err(e) = std::fs::write(&path, &text) {
            eprintln!("bisque-probe: can't write {}: {e}", path.display());
        }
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
