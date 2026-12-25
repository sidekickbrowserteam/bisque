//! What can go wrong around the components: controls that vanish, a password, everything changing at once.

use egui::{Key, Ui};

use crate::button;

#[derive(Default)]
pub struct Hazards {
    secret: String,
    /// Pressed, and so gone.
    vanished: bool,
    /// Gone while its key was still down.
    fled: bool,
    after: u32,
    /// Every label is another in each frame.
    changing: bool,
    frame: u32,
    without_accesskit: bool,
}

impl Hazards {
    pub fn show(&mut self, ui: &mut Ui) {
        self.frame += 1;
        button(ui, "Before");
        if !self.vanished {
            self.vanished = button(ui, "Vanish").1;
        }
        if !self.fled {
            let (response, _) = button(ui, "Flee");
            self.fled = response.has_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        }
        self.after += u32::from(button(ui, "After").1);
        let label = ui.label("Password");
        ui.add(egui::TextEdit::singleline(&mut self.secret).password(true)).labelled_by(label.id);
        self.changing |= button(ui, "Change all").1;
        self.without_accesskit |= button(ui, "Break").1;
        if self.without_accesskit {
            ui.ctx().disable_accesskit();
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for i in 0..1000 {
                let n = if self.changing { self.frame } else { 0 };
                ui.label(format!("Row {i}, {n}"));
            }
        });
    }

    pub fn json(&self) -> String {
        format!(",\"secret\":{:?},\"vanished\":{},\"fled\":{},\"after\":{}", self.secret, self.vanished, self.fled, self.after)
    }
}
