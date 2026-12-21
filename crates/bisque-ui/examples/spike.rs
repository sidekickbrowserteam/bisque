//! Phase 0 demo: Button, Checkbox and Combobox, painted with the wireframe look.
//!
//! Run:  vc cargo run -p bisque-ui --example spike --profile fast
//! Then try it with the keyboard only, and with NVDA or Narrator running.

use bisque_ui::core::PointerType;
use bisque_ui::wireframe::{self, Wireframe};
use bisque_ui::{Button, Checkbox, Combobox, Item};
use egui::{CornerRadius, Frame, Margin, StrokeKind};

fn main() -> eframe::Result {
    let options =
        eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([460.0, 420.0]).with_title("Bisque spike"), ..Default::default() };
    eframe::run_native("Bisque spike", options, Box::new(|_| Ok(Box::new(Demo::new()))))
}

struct Demo {
    fruits: Vec<Item<&'static str>>,
    fruit: Option<&'static str>,
    saves: usize,
    last_press: Option<PointerType>,
    subscribe: bool,
    log: Vec<String>,
}

impl Demo {
    fn new() -> Self {
        let names = [
            "Apple",
            "Apricot",
            "Avocado",
            "Banana",
            "Blackberry",
            "Blueberry",
            "Cherry",
            "Coconut",
            "Cranberry",
            "Date",
            "Dragonfruit",
            "Fig",
            "Grape",
            "Grapefruit",
            "Guava",
            "Kiwi",
            "Lemon",
            "Lime",
            "Lychee",
            "Mango",
            "Melon",
            "Nectarine",
            "Orange",
            "Papaya",
            "Peach",
            "Pear",
            "Pineapple",
            "Plum",
            "Pomegranate",
            "Raspberry",
            "Strawberry",
            "Watermelon",
        ];
        let fruits = names.iter().map(|&n| Item::new(n, n).disabled(n == "Coconut")).collect();
        Self { fruits, fruit: None, saves: 0, last_press: None, subscribe: false, log: vec![] }
    }
}

impl eframe::App for Demo {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Bisque · Phase 0 spike");
            ui.label("Headless components, wireframe look. Try Tab, arrows, Enter, Space, Escape.");
            ui.add_space(12.0);

            ui.label("Fruit");
            let out = Combobox::new("Fruit", &self.fruits, &mut self.fruit).placeholder("Type to filter…").show(ui, &mut Wireframe);
            if let Some(change) = out.changed {
                self.log.push(format!("fruit → {:?} ({:?})", change.value, change.reason));
            }
            ui.add_space(12.0);

            let out = Checkbox::new(&mut self.subscribe, "Subscribe to updates").show(ui, |ui, s| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                    let stroke = wireframe::stroke(ui, s.hovered, s.focused, s.focus_visible, s.disabled);
                    ui.painter().rect(rect, CornerRadius::same(3), wireframe::fill(ui, s.hovered, s.pressed, s.disabled), stroke, StrokeKind::Inside);
                    if s.checked == bisque_ui::core::toggle::Checked::True {
                        ui.painter().circle_filled(rect.center(), 4.0, ui.visuals().text_color());
                    }
                    ui.label("Subscribe to updates");
                });
            });
            if out.toggled.is_some() {
                self.log.push(format!("subscribe → {}", self.subscribe));
            }
            ui.add_space(12.0);

            let out = Button::new("Save").show(ui, |ui, s| {
                Frame::new()
                    .inner_margin(Margin::symmetric(14, 6))
                    .corner_radius(CornerRadius::same(4))
                    .fill(wireframe::fill(ui, s.hovered, s.pressed, s.disabled))
                    .stroke(wireframe::stroke(ui, s.hovered, s.focused, s.focus_visible, s.disabled))
                    .show(ui, |ui| ui.label("Save"));
            });
            if let Some(how) = out.pressed {
                self.saves += 1;
                self.last_press = Some(how);
                self.log.push(format!("save pressed by {how:?}"));
            }

            ui.add_space(16.0);
            ui.separator();
            ui.label(format!("Modality: {:?}", bisque_ui::modality::current(ui.ctx())));
            for line in self.log.iter().rev().take(6) {
                ui.weak(line);
            }
        });
    }
}
