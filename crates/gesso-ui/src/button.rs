//! Buttons: `button(ui, Button::new("Delete"), Variant::Destructive)`.

use super::theme::{colors, current, mix, off};
use bisque_ui::icon::Icon;
use bisque_ui::{plain, Button, ButtonOutput, ButtonState};
use egui::{pos2, vec2, Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, TextStyle, Ui, WidgetText};

/// An icon after the text, and the gap before it.
const ICON: f32 = 22.0;

/// What a button is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Variant {
    /// The most important one; one in a view.
    #[default]
    Primary,
    Secondary,
    /// An edge and no surface.
    Outline,
    /// Only text until the pointer is on it.
    Ghost,
    /// It can't be undone.
    Destructive,
}

/// How large a button is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Size {
    Small,
    #[default]
    Medium,
    Large,
}

impl Variant {
    /// Every one of them.
    pub const ALL: [Self; 5] = [Self::Primary, Self::Secondary, Self::Outline, Self::Ghost, Self::Destructive];

    /// This variant in another size: `Variant::Ghost.size(Size::Small)`.
    pub fn size(self, size: Size) -> (Self, Size) {
        (self, size)
    }
}

impl From<Variant> for (Variant, Size) {
    fn from(variant: Variant) -> Self {
        (variant, Size::Medium)
    }
}

/// Shows `button`, with its name as its text.
pub fn button(ui: &mut Ui, button: Button, look: impl Into<(Variant, Size)>) -> ButtonOutput<Rect> {
    let (look, text) = (look.into(), button.name().to_owned());
    // In a row that wraps it goes to the next line rather than being squeezed.
    let width = face_width(ui, &text, look.1, false);
    plain::next_line(ui, width);
    button.show(ui, |ui, state| paint(ui, state, text, look))
}

/// Between the edge of a button and its text.
fn pad(size: Size) -> f32 {
    match size {
        Size::Small => 10.0,
        Size::Medium => 14.0,
        Size::Large => 18.0,
    }
}

/// How wide a button that says `text` is, with or without an icon after it.
pub fn face_width(ui: &Ui, text: &str, size: Size, icon: bool) -> f32 {
    plain::text_width(ui, text, TextStyle::Button) + 2.0 * pad(size) + if icon { ICON } else { 0.0 }
}

/// Paints a button in this state, for `Button::show` with a text of your own.
pub fn paint(ui: &mut Ui, state: &ButtonState, text: impl Into<WidgetText>, look: impl Into<(Variant, Size)>) -> Rect {
    face(ui, state, text.into(), look.into(), None)
}

/// [`paint`] with an icon after the text.
pub fn face(ui: &mut Ui, state: &ButtonState, text: WidgetText, (variant, size): (Variant, Size), icon: Option<Icon>) -> Rect {
    let beside = if icon.is_some() { ICON } else { 0.0 };
    let (theme, c) = (current(ui.ctx()), colors(ui));
    let pad = pad(size);
    let height = match size {
        Size::Small => theme.height - 4.0,
        Size::Medium => theme.height,
        Size::Large => theme.height + 4.0,
    };
    // One that works is only busy, not faded.
    let disabled = state.disabled && !state.busy;
    let room = (ui.available_width() - 2.0 * pad - beside).max(0.0);
    let galley = text.into_galley(ui, None, room, TextStyle::Button);
    let (rect, _) = ui.allocate_exact_size(vec2(galley.size().x + 2.0 * pad + beside, (galley.size().y + 10.0).max(height)), Sense::hover());

    let (surface, ink) = match variant {
        Variant::Primary => (c.primary, c.primary_foreground),
        Variant::Secondary => (c.secondary, c.secondary_foreground),
        Variant::Outline | Variant::Ghost => (Color32::TRANSPARENT, c.foreground),
        Variant::Destructive => (c.destructive, c.destructive_foreground),
    };
    // Under the pointer a bit of the text's colour is mixed in, away from it on a strong surface.
    let strength = match state {
        ButtonState { disabled: true, .. } => 0.0,
        ButtonState { pressed: true, .. } => 0.16,
        ButtonState { hovered: true, .. } => 0.08,
        _ => 0.0,
    };
    let surface = match (variant, strength > 0.0) {
        (_, false) => surface,
        // They have no surface of their own, and may be on a card as on the page.
        (Variant::Outline | Variant::Ghost, true) => mix(c.accent, c.foreground, strength - 0.08),
        (Variant::Secondary, true) => mix(surface, c.foreground, strength / 2.0),
        (Variant::Primary | Variant::Destructive, true) => mix(surface, c.background, strength),
    };
    let line = if variant == Variant::Outline { Stroke::new(1.0, off(ui, c.input, disabled)) } else { Stroke::NONE };
    ui.painter().rect(rect, CornerRadius::same(theme.radius), off(ui, surface, disabled), line, StrokeKind::Inside);
    let ink = off(ui, ink, disabled);
    if state.busy {
        // Nothing turns: three dots say that it takes a moment.
        Icon::More.paint(ui.painter(), rect, 16.0, Stroke::new(1.5, ink));
    } else {
        let rtl = bisque_ui::locale(ui.ctx()).is_rtl();
        if let Some(icon) = icon {
            let x = if rtl { rect.left() + pad + 8.0 } else { rect.right() - pad - 8.0 };
            icon.paint(ui.painter(), Rect::from_center_size(pos2(x, rect.center().y), vec2(16.0, 16.0)), 16.0, Stroke::new(1.5, ink));
        }
        let middle = rect.center().x + if rtl { beside } else { -beside } / 2.0;
        let at = pos2(middle - galley.size().x / 2.0, plain::level(ui, rect, &TextStyle::Button, galley.size().y));
        ui.painter().galley_with_override_text_color(at, galley, ink);
    }
    ring(ui, rect, CornerRadius::same(theme.radius + 2), state.focus_visible);
    rect
}

/// The ring around what has the keyboard focus, with a gap so that it is seen beside any surface.
pub fn ring(ui: &Ui, rect: Rect, corner: CornerRadius, visible: bool) {
    if visible {
        ui.painter().rect_stroke(rect.expand(2.0), corner, Stroke::new(2.0, colors(ui).ring), StrokeKind::Outside);
    }
}
