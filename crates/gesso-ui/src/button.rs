//! Buttons: `button(ui, Button::new("Delete"), Variant::Destructive)`.

use super::theme::{colors, current, mix, off};
use bisque_ui::icon::Icon;
use bisque_ui::{plain, Button, ButtonOutput, ButtonState};
use egui::{pos2, vec2, Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, TextStyle, Ui, WidgetText};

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
    let width = plain::text_width(ui, &text, TextStyle::Button) + 2.0 * pad(look.1);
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

/// Paints a button in this state, for `Button::show` with a text of your own.
pub fn paint(ui: &mut Ui, state: &ButtonState, text: impl Into<WidgetText>, look: impl Into<(Variant, Size)>) -> Rect {
    let (variant, size) = look.into();
    let (theme, c) = (current(ui.ctx()), colors(ui));
    let pad = pad(size);
    let height = match size {
        Size::Small => theme.height - 4.0,
        Size::Medium => theme.height,
        Size::Large => theme.height + 4.0,
    };
    // One that works is only busy, not faded.
    let disabled = state.disabled && !state.busy;
    let room = (ui.available_width() - 2.0 * pad).max(0.0);
    let galley = text.into().into_galley(ui, None, room, TextStyle::Button);
    let (rect, _) = ui.allocate_exact_size(vec2(galley.size().x + 2.0 * pad, (galley.size().y + 10.0).max(height)), Sense::hover());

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
        (Variant::Outline | Variant::Ghost, true) => mix(c.background, c.foreground, strength),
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
        let at = pos2(rect.center().x - galley.size().x / 2.0, plain::level(ui, rect, &TextStyle::Button, galley.size().y));
        ui.painter().galley_with_override_text_color(at, galley, ink);
    }
    ring(ui, rect, state.focus_visible);
    rect
}

/// The ring around what has the keyboard focus, with a gap so that it is seen beside any surface.
pub fn ring(ui: &Ui, rect: Rect, visible: bool) {
    if visible {
        let radius = CornerRadius::same(current(ui.ctx()).radius + 2);
        ui.painter().rect_stroke(rect.expand(2.0), radius, Stroke::new(2.0, colors(ui).ring), StrokeKind::Outside);
    }
}
