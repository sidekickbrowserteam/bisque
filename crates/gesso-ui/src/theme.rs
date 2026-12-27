//! The theme: every colour and size the components use. Change them here, or build a [`Theme`] of your own.

use egui::style::WidgetVisuals;
use egui::{Color32, Context, CornerRadius, Id, Stroke, Ui, Visuals};
use std::sync::Arc;

/// One set of colours. A pair `x` and `x_foreground` is a surface and what is written on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors {
    /// The page.
    pub background: Color32,
    pub foreground: Color32,
    /// What floats above the page: lists, menus, dialogs.
    pub popover: Color32,
    pub popover_foreground: Color32,
    /// The most important thing to press, and what is ticked.
    pub primary: Color32,
    pub primary_foreground: Color32,
    /// Something else to press.
    pub secondary: Color32,
    pub secondary_foreground: Color32,
    /// Less important text, on the page or on `muted`.
    pub muted: Color32,
    pub muted_foreground: Color32,
    /// The row under the pointer.
    pub accent: Color32,
    pub accent_foreground: Color32,
    /// What can't be undone, and what is wrong.
    pub destructive: Color32,
    pub destructive_foreground: Color32,
    /// Lines that only divide.
    pub border: Color32,
    /// The edge of what can be filled in: it has to be seen (3 to 1).
    pub input: Color32,
    /// The ring around what has the focus.
    pub ring: Color32,
}

/// The look of an app.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub light: Colors,
    pub dark: Colors,
    /// The corners of buttons and fields.
    pub radius: u8,
    /// The height of a button, a field and a select; the small and the large ones are 4 less and 4 more.
    pub height: f32,
}

const fn grey(v: u8) -> Color32 {
    Color32::from_gray(v)
}

impl Default for Theme {
    fn default() -> Self {
        let light = Colors {
            background: Color32::WHITE,
            foreground: grey(9),
            popover: Color32::WHITE,
            popover_foreground: grey(9),
            primary: grey(24),
            primary_foreground: grey(250),
            secondary: grey(240),
            secondary_foreground: grey(24),
            muted: grey(244),
            muted_foreground: grey(98),
            accent: grey(240),
            accent_foreground: grey(24),
            destructive: Color32::from_rgb(200, 30, 30),
            destructive_foreground: grey(250),
            border: grey(228),
            input: grey(138),
            ring: Color32::from_rgb(37, 99, 235),
        };
        let dark = Colors {
            background: grey(9),
            foreground: grey(250),
            popover: grey(18),
            popover_foreground: grey(250),
            primary: grey(250),
            primary_foreground: grey(24),
            secondary: grey(39),
            secondary_foreground: grey(250),
            muted: grey(30),
            muted_foreground: grey(161),
            accent: grey(39),
            accent_foreground: grey(250),
            destructive: Color32::from_rgb(248, 113, 113),
            destructive_foreground: grey(24),
            border: grey(45),
            input: grey(108),
            ring: Color32::from_rgb(96, 165, 250),
        };
        Self { light, dark, radius: 6, height: 32.0 }
    }
}

impl Theme {
    /// The neutral theme with blue for the most important button and for what is ticked.
    pub fn blue() -> Self {
        let mut theme = Self::default();
        for colors in [&mut theme.light, &mut theme.dark] {
            (colors.primary, colors.primary_foreground) = (Color32::from_rgb(37, 99, 235), Color32::WHITE);
        }
        theme
    }
}

fn key() -> Id {
    Id::unique("gesso::theme")
}

/// Use `theme` from now on. Call it once at the start, and again to change it.
///
/// egui's own widgets and `bisque_ui::plain` get the same colours.
pub fn install(ctx: &Context, theme: Theme) {
    ctx.set_visuals_of(egui::Theme::Light, theme.visuals(false));
    ctx.set_visuals_of(egui::Theme::Dark, theme.visuals(true));
    ctx.data_mut(|d| d.insert_temp(key(), Arc::new(theme)));
}

/// The theme in use.
pub fn current(ctx: &Context) -> Arc<Theme> {
    ctx.data_mut(|d| Arc::clone(d.get_temp_mut_or_default::<Arc<Theme>>(key())))
}

/// The colours in use here, dark or light.
pub fn colors(ui: &Ui) -> Colors {
    let theme = current(ui.ctx());
    if ui.visuals().dark_mode {
        theme.dark
    } else {
        theme.light
    }
}

impl Theme {
    /// egui's own settings in these colours.
    pub fn visuals(&self, dark: bool) -> Visuals {
        let (c, mut v) = if dark { (self.dark, Visuals::dark()) } else { (self.light, Visuals::light()) };
        let corner = CornerRadius::same(self.radius);
        let widget = |fill: Color32, line: Color32, text: Color32| WidgetVisuals {
            bg_fill: fill,
            weak_bg_fill: fill,
            bg_stroke: Stroke::new(1.0, line),
            corner_radius: corner,
            fg_stroke: Stroke::new(1.0, text),
            expansion: 0.0,
        };
        v.widgets.noninteractive = widget(c.background, c.border, c.foreground);
        v.widgets.inactive = widget(c.secondary, c.border, c.secondary_foreground);
        v.widgets.hovered = widget(mix(c.secondary, c.foreground, 0.06), c.input, c.secondary_foreground);
        v.widgets.active = widget(mix(c.secondary, c.foreground, 0.12), c.input, c.foreground);
        v.widgets.open = v.widgets.hovered;
        // egui also uses these for selected text and for the ring around what has the focus.
        v.selection.bg_fill = mix(c.background, c.foreground, 0.2);
        v.selection.stroke = Stroke::new(1.0, c.foreground);
        v.weak_text_color = Some(c.muted_foreground);
        v.hyperlink_color = c.ring;
        v.error_fg_color = c.destructive;
        v.panel_fill = c.background;
        v.window_fill = c.popover;
        v.extreme_bg_color = c.background;
        v.faint_bg_color = c.muted;
        v.window_stroke = Stroke::new(1.0, c.border);
        v.window_corner_radius = CornerRadius::same(self.radius + 4);
        v.menu_corner_radius = CornerRadius::same(self.radius + 2);
        // What floats has an edge instead.
        (v.popup_shadow, v.window_shadow) = (egui::Shadow::NONE, egui::Shadow::NONE);
        v
    }
}

/// `a` with a part of `b` in it.
pub fn mix(a: Color32, b: Color32, part: f32) -> Color32 {
    a.lerp_to_gamma(b, part)
}

/// `color` for something that can't be used. What egui already fades is not faded twice.
pub fn off(ui: &Ui, color: Color32, disabled: bool) -> Color32 {
    bisque_ui::plain::faded(ui, disabled, color)
}
