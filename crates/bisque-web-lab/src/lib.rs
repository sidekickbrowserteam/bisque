//! The page that `src/main.rs` opens in a browser, to see what a screen reader gets of Bisque there.
//!
//! - `?alone`: with `egui-web-accesskit` as it is,
//! - `?bisque`: with `bisque-web`, which has that crate inside.
//!
//! `&scene=gallery&show=N`: a page of the gallery. `&keep`: Tab stays in the app. Then `&scene=NAME`: other things to show than the five components, and `&page=NAME`: where the canvas is (`index.html`).
#![cfg(target_arch = "wasm32")]

mod costs;
mod hazards;
mod truth;

use bisque_ui::{Button, Checkbox, Collection, Dialog, Item, SearchList, Select};
use wasm_bindgen::prelude::*;

const FRUIT: [&str; 6] = ["Apple", "Apricot", "Banana", "Cherry", "Grape", "Mango"];

struct Lab {
    /// `window[name]` tells the state.
    name: String,
    hazards: Option<hazards::Hazards>,
    gallery: Option<bisque_gallery::Gallery>,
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
    /// A frame takes 80 ms.
    slow: bool,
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
    fn new(name: String, scene: &str, buttons: usize, show: usize) -> Self {
        let gallery = (scene == "gallery").then(|| {
            let mut g = bisque_gallery::Gallery::default();
            g.page = bisque_gallery::Page::ALL.get(show).copied();
            TITLE.set(g.page.map_or("", bisque_gallery::Page::title));
            g
        });
        let commands = (0..10_000).map(|i| Item::new(i, format!("{} {i}", FRUIT[i % FRUIT.len()])));
        Self {
            name,
            gallery,
            hazards: (scene == "hazards").then(hazards::Hazards::default),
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
            slow: false,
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
        let [update, first, nodes] = costs::costs();
        let hazards = self.hazards.as_ref().map_or(String::new(), hazards::Hazards::json);
        let s = self.save;
        let json = format!(
            "{{\"frames\":{},\"saves\":{},\"wifi\":{},\"choice\":{},\"text\":{:?},\"active\":{},\"chosen\":{},\"dialog\":{},\"renamed\":{},\"focus\":{focus},\
             \"save\":[{},{},{},{}],\"update_ms\":{update},\"nodes\":{nodes},\"first_ms\":{first}{hazards}}}",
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
            drop(js_sys::Reflect::set(&window, &(&self.name).into(), &json.into()));
        }
    }
}

impl eframe::App for Lab {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frames += 1;
        let began = costs::now();
        while self.slow && costs::now() - began < 80.0 {}
        if let Some(g) = &mut self.gallery {
            g.ui(ui);
            self.publish(ui.ctx());
            return;
        }
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(h) = &mut self.hazards {
                h.show(ui);
            } else if self.buttons > 0 {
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

thread_local! {
    static TITLE: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
}

/// The gallery's page.
#[wasm_bindgen]
pub fn title() -> String {
    TITLE.get().to_owned()
}

/// What egui says, as JSON.
#[wasm_bindgen]
pub fn tree() -> String {
    truth::tree()
}

/// Show the page on `canvas`, whose id is where its state goes. `options`: `alone` or `bisque`, then others after `&`.
#[wasm_bindgen]
pub fn start(canvas: web_sys::HtmlCanvasElement, options: String) {
    let option = |name: &str| options.split('&').find_map(|o| o.strip_prefix(name)).unwrap_or_default().to_owned();
    let alone = options.starts_with("alone");
    let keep = options.split('&').any(|o| o == "keep");
    let slow = options.split('&').any(|o| o == "slow");
    let (scene, buttons, show) = (option("scene="), option("buttons=").parse().unwrap_or(0), option("show=").parse().unwrap_or(0));
    let runner = eframe::WebRunner::new();
    wasm_bindgen_futures::spawn_local(async move {
        let mirrored = canvas.clone();
        let app: eframe::AppCreator<'static> = Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            let name = mirrored.id();
            bisque_ui::install(ctx);
            if scene == "gallery" {
                ctx.add_plugin(truth::Keep);
            }
            costs::before(ctx);
            if alone {
                ctx.add_plugin(egui_web_accesskit::WebAccessKitPlugin::from_canvas(mirrored));
            } else {
                bisque_web::install(ctx, mirrored)?;
                bisque_web::keep_tab(ctx, keep);
            }
            costs::after(ctx);
            Ok(Box::new(Lab { slow, ..Lab::new(name, &scene, buttons, show) }))
        });
        let started = runner.start(canvas, eframe::WebOptions::default(), app).await;
        if let (Err(e), Some(window)) = (started, web_sys::window()) {
            drop(js_sys::Reflect::set(&window, &"labError".into(), &e));
        }
        // It runs as long as the page.
        std::mem::forget(runner);
    });
}

/// What `install` says about a canvas that isn't in the page, and when it is called again.
#[wasm_bindgen]
pub fn install_errors(outside: web_sys::HtmlCanvasElement, inside: web_sys::HtmlCanvasElement) -> String {
    let ctx = egui::Context::default();
    let first = bisque_web::install(&ctx, outside);
    let second = bisque_web::install(&ctx, inside.clone());
    let third = bisque_web::install(&ctx, inside.clone());
    bisque_web::remove(&ctx);
    let fourth = bisque_web::install(&ctx, inside);
    bisque_web::remove(&ctx);
    format!("{first:?} {second:?} {third:?} {fourth:?}")
}
