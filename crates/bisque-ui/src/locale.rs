//! The app's locale for Bisque components: writing direction and the words components use.
//!
//! ```
//! # let ctx = egui::Context::default();
//! // Arabic layout, with your own translations of what components say:
//! struct Arabic;
//! impl bisque_ui::core::Strings for Arabic {
//!     fn language(&self) -> std::borrow::Cow<'_, str> { "ar".into() }
//!     fn no_results(&self) -> std::borrow::Cow<'_, str> { "لا توجد نتائج.".into() }
//! }
//! bisque_ui::set_locale(&ctx, bisque_ui::Locale::new("ar-EG").strings(Arabic));
//! ```
//!
//! egui itself lays text out left to right and has no bidi; the direction here drives what
//! Bisque decides: arrow keys along rows, which edge "start" placements align to, and the text
//! direction reported to screen readers.

use std::sync::Arc;

use bisque_core::locale::{arrow_step, Arrow, Direction, English, Step, Strings};
use bisque_core::Axis;
use egui::{Context, Id, Key};

/// Direction and strings. Cheap to clone.
#[derive(Clone)]
pub struct Locale {
    tag: Arc<str>,
    direction: Direction,
    strings: Arc<dyn Strings>,
}

impl std::fmt::Debug for Locale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Locale").field("tag", &self.tag).field("direction", &self.direction).field("language", &self.strings.language()).finish()
    }
}

impl Default for Locale {
    fn default() -> Self {
        Self::new("en-US")
    }
}

impl Locale {
    /// For a BCP 47 tag: its direction ([`Direction::of`]) and the English strings.
    pub fn new(tag: &str) -> Self {
        Self { tag: tag.into(), direction: Direction::of(tag), strings: Arc::new(English) }
    }

    /// Use these strings (translations, or English with some words changed).
    pub fn strings(mut self, strings: impl Strings) -> Self {
        self.strings = Arc::new(strings);
        self
    }

    /// Override the direction worked out from the tag.
    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// The tag it was made from.
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// Its writing direction.
    pub fn dir(&self) -> Direction {
        self.direction
    }

    /// Right to left?
    pub fn is_rtl(&self) -> bool {
        self.direction.is_rtl()
    }

    /// Its strings.
    pub fn text(&self) -> &dyn Strings {
        &*self.strings
    }

    /// The step an arrow key takes through items along `axis` in this locale (see
    /// [`bisque_core::locale::arrow_step`]); `None` for other keys.
    pub fn arrow_step(&self, key: Key, axis: Axis) -> Option<Step> {
        arrow_step(arrow(key)?, axis, self.direction)
    }
}

fn locale_id() -> Id {
    Id::unique("bisque::locale")
}

/// Set the locale every Bisque component in `ctx` uses (default: `en-US`, English).
pub fn set_locale(ctx: &Context, locale: Locale) {
    ctx.data_mut(|d| d.insert_temp(locale_id(), locale));
}

/// The current locale.
pub fn locale(ctx: &Context) -> Locale {
    ctx.data(|d| d.get_temp(locale_id())).unwrap_or_default()
}

/// An egui arrow key as a [`bisque_core::locale::Arrow`].
pub fn arrow(key: Key) -> Option<Arrow> {
    match key {
        Key::ArrowUp => Some(Arrow::Up),
        Key::ArrowDown => Some(Arrow::Down),
        Key::ArrowLeft => Some(Arrow::Left),
        Key::ArrowRight => Some(Arrow::Right),
        _ => None,
    }
}
