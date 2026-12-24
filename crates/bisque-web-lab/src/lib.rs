//! An experiment, not part of Bisque: what does a screen reader get of Bisque's components in a browser?
//!
//! eframe draws on a `<canvas>` and drops AccessKit's output there. `egui-web-accesskit` turns that output into a
//! hidden ARIA DOM over the canvas. This page shows five components (Button, Checkbox, Select, SearchList, Dialog)
//! - `?alone`: with that crate as it is,
//! - `?companion`: with [`companion`] around it, which adds what Bisque writes and the crate leaves out.
//!
//! `src/main.rs` opens both in a real browser, presses real keys and reads the browser's own accessibility tree.
//! The results are in `research/06-web.md`.
#![cfg(target_arch = "wasm32")]

mod companion;

use bisque_ui::{Button, Checkbox, Collection, Dialog, Item, SearchList, Select};
use wasm_bindgen::prelude::*;

const FRUIT: [&str; 6] = ["Apple", "Apricot", "Banana", "Cherry", "Grape", "Mango"];

struct Lab {
    fruit: Collection<usize>,
    commands: Collection<usize>,
    /// Instead of the components: this many buttons.
    buttons: usize,
    frames: u32,
    saves: u32,
    wifi: bool,
    choice: Option<usize>,
    text: String,
    active: Option<usize>,
    chosen: Option<usize>,
    dialog: bool,
    renamed: u32,
    /// Of the Save button, in points of the canvas.
    save: egui::Rect,
}

fn button(ui: &mut egui::Ui, label: &str) -> (egui::Response, bool) {
    let out = Button::new(label).show(ui, |ui, _| {
        egui::Frame::new().inner_margin(6).show(ui, |ui| ui.label(label));
    });
    (out.response, out.pressed.is_some())
}

impl Lab {
    fn new(buttons: usize) -> Self {
        let commands = (0..10_000).map(|i| Item::new(i, format!("{} {i}", FRUIT[i % FRUIT.len()])));
        Self {
            fruit: Collection::new(FRUIT.iter().enumerate().map(|(i, name)| Item::new(i, *name)).collect()),
            commands: Collection::new(commands.collect()),
            buttons,
            frames: 0,
            saves: 0,
            wifi: false,
            choice: Some(2),
            text: String::new(),
            active: None,
            chosen: None,
            dialog: false,
            renamed: 0,
            save: egui::Rect::ZERO,
        }
    }

    fn scene(&mut self, ui: &mut egui::Ui) {
        let (save, pressed) = button(ui, "Save");
        self.save = save.rect;
        self.saves += u32::from(pressed);
        let text = if self.wifi { "[x] Wi-Fi" } else { "[ ] Wi-Fi" };
        Checkbox::new(&mut self.wifi, "Wi-Fi").show(ui, |ui, _| ui.label(text));
        Select::single("Fruit", &self.fruit, &mut self.choice).frame(egui::Frame::popup(ui.style())).show(
            ui,
            |ui, st| {
                ui.label(format!("{} v", st.text));
            },
            |ui, item, _| {
                ui.label(&item.label);
            },
        );
        let (rename, pressed) = button(ui, "Rename");
        self.dialog |= pressed;
        let out = SearchList::new("Commands", &self.commands, &mut self.text).rows(20.0, 160.0).show(
            ui,
            |ui, edit| ui.add(edit),
            |ui, item, _| {
                ui.label(&item.label);
            },
        );
        self.active = out.active;
        self.chosen = out.chosen.map(|(k, _)| k).or(self.chosen);
        button(ui, "Last");
        let ctx = ui.ctx().clone();
        let renamed = &mut self.renamed;
        Dialog::new("rename", &mut self.dialog).trigger(&rename).show(&ctx, |ui, parts| {
            parts.title(ui, "Rename file", |ui| ui.heading("Rename file"));
            parts.description(ui, "The old name is lost.", |ui| ui.label("The old name is lost."));
            if button(ui, "Do it").1 {
                *renamed += 1;
                bisque_ui::announce(&ctx, "Renamed.", bisque_ui::Politeness::Polite);
            }
            parts.close(ui, "Close", |ui, _| ui.label("Close"));
        });
    }

    /// What the program outside is to see of the app, as JSON in `window.lab`.
    fn publish(&self, ctx: &egui::Context) {
        let number = |n: Option<usize>| n.map_or("null".to_owned(), |n| n.to_string());
        let focus = ctx.memory(|m| m.focused()).map_or("null".to_owned(), |id| format!("\"{}\"", id.accesskit_id().0));
        let [update, mirror, nodes, first] = companion::costs();
        let s = self.save;
        let json = format!(
            "{{\"frames\":{},\"saves\":{},\"wifi\":{},\"choice\":{},\"text\":{:?},\"active\":{},\"chosen\":{},\"dialog\":{},\"renamed\":{},\"focus\":{focus},\
             \"save\":[{},{},{},{}],\"update_ms\":{update},\"mirror_ms\":{mirror},\"nodes\":{nodes},\"first_ms\":{first}}}",
            self.frames,
            self.saves,
            self.wifi,
            number(self.choice),
            self.text,
            number(self.active),
            number(self.chosen),
            self.dialog,
            self.renamed,
            s.min.x,
            s.min.y,
            s.width(),
            s.height(),
        );
        if let Some(window) = web_sys::window() {
            drop(js_sys::Reflect::set(&window, &"lab".into(), &json.into()));
        }
    }
}

impl eframe::App for Lab {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frames += 1;
        egui::CentralPanel::default().show(ui, |ui| {
            if self.buttons > 0 {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for i in 0..self.buttons {
                        self.saves += u32::from(button(ui, &format!("Button {i}")).1);
                    }
                });
            } else {
                self.scene(ui);
            }
        });
        self.publish(ui.ctx());
    }
}

/// Show the page on `canvas`. `options`: `alone` or `companion`, then `&buttons=N` for a long page.
#[wasm_bindgen]
pub fn start(canvas: web_sys::HtmlCanvasElement, options: &str) {
    let fix = options.starts_with("companion");
    let buttons = options.split("buttons=").nth(1).and_then(|n| n.parse().ok()).unwrap_or(0);
    let runner = eframe::WebRunner::new();
    wasm_bindgen_futures::spawn_local(async move {
        let mirrored = canvas.clone();
        let app: eframe::AppCreator<'static> = Box::new(move |cc| {
            bisque_ui::install(&cc.egui_ctx);
            companion::install(&cc.egui_ctx, mirrored, fix);
            Ok(Box::new(Lab::new(buttons)))
        });
        let started = runner.start(canvas, eframe::WebOptions::default(), app).await;
        if let (Err(e), Some(window)) = (started, web_sys::window()) {
            drop(js_sys::Reflect::set(&window, &"labError".into(), &e));
        }
        // It runs as long as the page.
        std::mem::forget(runner);
    });
}
