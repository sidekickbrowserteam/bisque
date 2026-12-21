//! The gallery's look: Inter for text, Geist Mono for code, a type scale, and a calm dark and
//! light palette with one accent. Only the gallery uses it; Bisque itself draws nothing.

use egui::epaint::Shadow;
use egui::{Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, RichText, Stroke, TextStyle, Theme, Visuals};
use std::sync::Arc;

/// The semibold family, for headings and titles.
pub const SEMIBOLD: &str = "Inter SemiBold";

/// The accent: indigo.
pub const ACCENT: Color32 = Color32::from_rgb(99, 102, 241);

/// Install the fonts, the type scale and both palettes (once; fonts take effect next frame).
pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("Inter".into(), Arc::new(FontData::from_static(include_bytes!("../assets/Inter-Regular.ttf"))));
    fonts.font_data.insert(SEMIBOLD.into(), Arc::new(FontData::from_static(include_bytes!("../assets/Inter-SemiBold.otf"))));
    fonts.font_data.insert("Geist Mono".into(), Arc::new(FontData::from_static(include_bytes!("../assets/GeistMono-Regular.ttf"))));
    // Inter first; egui's own fonts stay behind it for symbols Inter lacks.
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "Inter".into());
    fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "Geist Mono".into());
    let mut semibold = vec![SEMIBOLD.to_string()];
    semibold.extend(fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
    fonts.families.insert(FontFamily::Name(SEMIBOLD.into()), semibold);
    ctx.set_fonts(fonts);

    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Small, FontId::new(11.5, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Heading, FontId::new(22.0, FontFamily::Name(SEMIBOLD.into()))),
            (TextStyle::Monospace, FontId::new(12.5, FontFamily::Monospace)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(8.0, 7.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.interact_size.y = 26.0;
    });
    ctx.set_visuals_of(Theme::Dark, dark());
    ctx.set_visuals_of(Theme::Light, light());
}

fn rounded(v: &mut Visuals) {
    let r = CornerRadius::same(6);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = r;
    }
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::new(1.5, Color32::from_rgb(165, 180, 252));
    v.hyperlink_color = Color32::from_rgb(129, 140, 248);
}

fn dark() -> Visuals {
    let mut v = Visuals::dark();
    let bg = Color32::from_rgb(14, 15, 19);
    let panel = Color32::from_rgb(19, 21, 26);
    let raised = Color32::from_rgb(28, 31, 38);
    let line = Color32::from_rgb(42, 46, 56);
    v.panel_fill = panel;
    v.window_fill = raised;
    v.extreme_bg_color = bg;
    v.faint_bg_color = Color32::from_rgb(24, 26, 32);
    v.window_stroke = Stroke::new(1.0, line);
    v.window_shadow = Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(110) };
    v.popup_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(100) };
    v.override_text_color = Some(Color32::from_rgb(226, 228, 234));
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, line);
    v.widgets.noninteractive.weak_bg_fill = Color32::from_rgb(24, 26, 32);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(150, 155, 168));
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(32, 35, 43);
    v.widgets.inactive.bg_fill = Color32::from_rgb(44, 48, 58);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(52, 57, 69));
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(40, 44, 54);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(78, 84, 100));
    v.widgets.active.weak_bg_fill = Color32::from_rgb(50, 55, 68);
    v.widgets.active.bg_stroke = Stroke::new(1.0, Color32::from_rgb(110, 116, 136));
    rounded(&mut v);
    v
}

fn light() -> Visuals {
    let mut v = Visuals::light();
    let line = Color32::from_rgb(226, 228, 234);
    v.panel_fill = Color32::from_rgb(250, 250, 252);
    v.window_fill = Color32::WHITE;
    v.extreme_bg_color = Color32::WHITE;
    v.faint_bg_color = Color32::from_rgb(244, 245, 248);
    v.window_stroke = Stroke::new(1.0, line);
    v.window_shadow = Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(28) };
    v.popup_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(30) };
    v.override_text_color = Some(Color32::from_rgb(24, 26, 32));
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, line);
    v.widgets.noninteractive.weak_bg_fill = Color32::from_rgb(244, 245, 248);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(100, 106, 120));
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(241, 242, 246);
    v.widgets.inactive.bg_fill = Color32::from_rgb(222, 225, 232);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(214, 217, 225));
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(233, 235, 241);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(180, 185, 198));
    v.widgets.active.weak_bg_fill = Color32::from_rgb(224, 227, 235);
    v.widgets.active.bg_stroke = Stroke::new(1.0, Color32::from_rgb(140, 146, 162));
    rounded(&mut v);
    v.selection.stroke = Stroke::new(1.5, Color32::from_rgb(67, 56, 202));
    v.hyperlink_color = Color32::from_rgb(79, 70, 229);
    v
}

/// Text in the semibold family.
pub fn strong(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).family(FontFamily::Name(SEMIBOLD.into()))
}

/// A card's frame: raised, rounded, a hairline border and a soft shadow.
pub fn card_frame(ui: &egui::Ui) -> egui::Frame {
    let v = ui.visuals();
    egui::Frame::new().fill(v.window_fill).stroke(v.window_stroke).corner_radius(10).inner_margin(Margin::same(16)).shadow(Shadow {
        offset: [0, 2],
        blur: 8,
        spread: 0,
        color: Color32::from_black_alpha(if v.dark_mode { 60 } else { 12 }),
    })
}

/// A menu or popover surface.
pub fn popup_frame(ui: &egui::Ui) -> egui::Frame {
    let v = ui.visuals();
    egui::Frame::new().fill(v.window_fill).stroke(v.window_stroke).corner_radius(8).inner_margin(Margin::same(5)).shadow(v.popup_shadow)
}
