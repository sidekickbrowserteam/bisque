//! The gallery's look: Inter for text, Geist Mono for code, a type scale, and a calm dark and
//! light palette: Tailwind's neutral greys and one blue. Only the gallery uses it; Bisque itself draws nothing.

use egui::epaint::Shadow;
use egui::{Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, RichText, Stroke, TextStyle, Theme, Visuals};
use std::sync::Arc;

/// The semibold family, for headings and titles.
pub const SEMIBOLD: &str = "Inter SemiBold";

/// The accent: Tailwind's blue 600, dark enough for white text (5.2 to 1).
pub const ACCENT: Color32 = Color32::from_rgb(37, 99, 235);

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
        style.spacing.item_spacing = egui::vec2(8.0, 7.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.interact_size.y = 26.0;
        style.spacing.scroll = bisque_ui::plain::scroll_style(bisque_ui::ShowBars::Hover);
        // A state shows at once.
        style.animation_time = 0.0;
    });
    ctx.set_visuals_of(Theme::Dark, crisp(dark()));
    ctx.set_visuals_of(Theme::Light, crisp(light()));
    sync(ctx);
}

/// The type scale in points: small, body, button, heading, code.
const SCALE: [(TextStyle, f32); 5] =
    [(TextStyle::Small, 12.0), (TextStyle::Body, 14.0), (TextStyle::Button, 14.0), (TextStyle::Heading, 22.0), (TextStyle::Monospace, 13.0)];

/// A text size that is a whole number of physical pixels at the current scale. At 125 % or
/// 150 % (common on Windows laptops) 14 pt is 17.5 or 21 px: a fractional pixel size puts the
/// glyph stems between pixels and the text looks soft. 14 pt at 125 % becomes 14.4 pt (18 px).
pub fn px(ctx: &Context, points: f32) -> f32 {
    let ppp = ctx.pixels_per_point();
    (points * ppp).round().max(1.0) / ppp
}

/// Re-snap the type scale when the scale changes (another monitor, a zoom). Call every frame;
/// it does nothing while the scale stays the same.
pub fn sync(ctx: &Context) {
    let key = egui::Id::NULL.with("gallery::theme-ppp");
    let ppp = ctx.pixels_per_point();
    if ctx.data(|d| d.get_temp::<f32>(key)) == Some(ppp) {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(key, ppp));
    let styles: std::collections::BTreeMap<TextStyle, FontId> = SCALE
        .iter()
        .map(|(style, points)| {
            let family = match style {
                TextStyle::Heading => FontFamily::Name(SEMIBOLD.into()),
                TextStyle::Monospace => FontFamily::Monospace,
                _ => FontFamily::Proportional,
            };
            (style.clone(), FontId::new(px(ctx, *points), family))
        })
        .collect();
    ctx.all_styles_mut(|style| style.text_styles = styles.clone());
}

/// Sharp text: no sub-pixel binning (it places each glyph at one of four fractional offsets,
/// and egui's own docs say it looks blurrier); hinting on (egui's default, set explicitly).
/// The colour transfer stays egui's per theme (sharper white-on-dark, plain dark-on-light).
fn crisp(mut v: Visuals) -> Visuals {
    v.text_options.subpixel_binning = false;
    v.text_options.font_hinting = true;
    v
}

fn rounded(v: &mut Visuals) {
    let r = CornerRadius::same(6);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = r;
    }
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    // What is chosen in a list and the text on it, which egui and the library take from here: blue 900 and 300.
    v.selection.bg_fill = Color32::from_rgb(30, 58, 138);
    v.selection.stroke = Stroke::new(1.5, Color32::from_rgb(147, 197, 253));
    v.hyperlink_color = Color32::from_rgb(96, 165, 250);
}

fn dark() -> Visuals {
    let mut v = Visuals::dark();
    let bg = Color32::from_gray(10);
    let panel = Color32::from_gray(10);
    let raised = Color32::from_gray(23);
    let line = Color32::from_gray(38);
    v.panel_fill = panel;
    v.window_fill = raised;
    v.extreme_bg_color = bg;
    v.faint_bg_color = Color32::from_gray(38);
    v.window_stroke = Stroke::new(1.0, line);
    v.window_shadow = Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(110) };
    v.popup_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(100) };
    v.override_text_color = Some(Color32::from_gray(245));
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, line);
    v.widgets.noninteractive.weak_bg_fill = Color32::from_gray(38);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Color32::from_gray(163));
    v.widgets.inactive.weak_bg_fill = Color32::from_gray(38);
    v.widgets.inactive.bg_fill = Color32::from_gray(64);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_gray(64));
    v.widgets.hovered.weak_bg_fill = Color32::from_gray(64);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_gray(82));
    v.widgets.active.weak_bg_fill = Color32::from_gray(82);
    v.widgets.active.bg_stroke = Stroke::new(1.0, Color32::from_gray(115));
    rounded(&mut v);
    // Red 400.
    v.error_fg_color = Color32::from_rgb(248, 113, 113);
    v
}

fn light() -> Visuals {
    let mut v = Visuals::light();
    let line = Color32::from_gray(229);
    v.panel_fill = Color32::from_gray(250);
    v.window_fill = Color32::WHITE;
    v.extreme_bg_color = Color32::WHITE;
    v.faint_bg_color = Color32::from_gray(245);
    v.window_stroke = Stroke::new(1.0, line);
    v.window_shadow = Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(28) };
    v.popup_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(30) };
    v.override_text_color = Some(Color32::from_gray(23));
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, line);
    v.widgets.noninteractive.weak_bg_fill = Color32::from_gray(245);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Color32::from_gray(82));
    v.widgets.inactive.weak_bg_fill = Color32::from_gray(245);
    v.widgets.inactive.bg_fill = Color32::from_gray(212);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_gray(212));
    v.widgets.hovered.weak_bg_fill = Color32::from_gray(229);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_gray(163));
    v.widgets.active.weak_bg_fill = Color32::from_gray(212);
    v.widgets.active.bg_stroke = Stroke::new(1.0, Color32::from_gray(115));
    rounded(&mut v);
    // Blue 100 and 700.
    v.selection.bg_fill = Color32::from_rgb(219, 234, 254);
    v.selection.stroke = Stroke::new(1.5, Color32::from_rgb(29, 78, 216));
    v.hyperlink_color = ACCENT;
    // Red 700.
    v.error_fg_color = Color32::from_rgb(185, 28, 28);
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
