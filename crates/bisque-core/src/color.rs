//! Colours for pickers (React Stately `Color`): red, green and blue, or hue with saturation and
//! lightness or brightness, read from and written as CSS does, with a name for screen readers.
//!
//! A [`Color`] keeps the numbers it was given, in the space they are in: a grey still has the hue it
//! was made from. In red, green and blue alone that hue would be gone, and a hue slider at zero.

use std::borrow::Cow;
use std::fmt;

/// What the numbers of a [`Color`] are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorSpace {
    /// Red, green and blue.
    Rgb,
    /// Hue, saturation and lightness: at the full lightness every colour is white.
    Hsl,
    /// Hue, saturation and brightness (also called HSV): the usual square of a picker.
    Hsb,
}

/// One number of a colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Channel {
    /// 0 to 360 degrees.
    Hue,
    /// 0 to 100 percent, of the space the colour is in (hue, saturation and brightness if it has none).
    Saturation,
    /// 0 to 100 percent.
    Lightness,
    /// 0 to 100 percent.
    Brightness,
    /// 0 to 255.
    Red,
    /// 0 to 255.
    Green,
    /// 0 to 255.
    Blue,
    /// 0, which can't be seen, to 1.
    Alpha,
}

impl Channel {
    /// The largest number; the smallest is 0.
    pub fn max(self) -> f64 {
        match self {
            Self::Hue => 360.0,
            Self::Saturation | Self::Lightness | Self::Brightness => 100.0,
            Self::Red | Self::Green | Self::Blue => 255.0,
            Self::Alpha => 1.0,
        }
    }

    /// How far an arrow key goes.
    pub fn step(self) -> f64 {
        if self == Self::Alpha {
            0.01
        } else {
            1.0
        }
    }

    /// How far Page Up goes.
    pub fn page(self) -> f64 {
        match self {
            Self::Hue => 15.0,
            Self::Saturation | Self::Lightness | Self::Brightness => 10.0,
            Self::Red | Self::Green | Self::Blue => 17.0,
            Self::Alpha => 0.1,
        }
    }
}

impl ColorSpace {
    /// Its three channels, in order.
    pub fn channels(self) -> [Channel; 3] {
        match self {
            Self::Rgb => [Channel::Red, Channel::Green, Channel::Blue],
            Self::Hsl => [Channel::Hue, Channel::Saturation, Channel::Lightness],
            Self::Hsb => [Channel::Hue, Channel::Saturation, Channel::Brightness],
        }
    }

    fn index(self, channel: Channel) -> Option<usize> {
        self.channels().iter().position(|c| *c == channel)
    }
}

/// A colour, with how much of it is seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    space: ColorSpace,
    values: [f64; 3],
    alpha: f64,
}

impl Default for Color {
    /// White.
    fn default() -> Self {
        Self::from_rgb([255, 255, 255])
    }
}

impl Color {
    /// The three numbers of `space` and the alpha, brought into their ranges. What is no number is 0.
    pub fn new(space: ColorSpace, values: [f64; 3], alpha: f64) -> Self {
        let mut color = Self { space, values: [0.0; 3], alpha: within(alpha, 1.0) };
        for (i, channel) in space.channels().into_iter().enumerate() {
            color.values[i] = fit(channel, values[i]);
        }
        color
    }

    /// From red, green and blue.
    pub fn from_rgb(rgb: [u8; 3]) -> Self {
        Self::from_rgba([rgb[0], rgb[1], rgb[2], 255])
    }

    /// From red, green, blue and alpha (not multiplied with it).
    pub fn from_rgba([r, g, b, a]: [u8; 4]) -> Self {
        Self { space: ColorSpace::Rgb, values: [r, g, b].map(f64::from), alpha: f64::from(a) / 255.0 }
    }

    /// Red, green, blue and alpha (not multiplied with it).
    pub fn rgba(&self) -> [u8; 4] {
        let [r, g, b] = self.to(ColorSpace::Rgb).values.map(byte);
        [r, g, b, byte(self.alpha * 255.0)]
    }

    /// Reads `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, and `rgb()`, `hsl()` and `hsb()` as CSS has them: with
    /// commas, or with spaces and a `/` before the alpha.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        if text.starts_with('#') {
            return Self::parse_hex(text);
        }
        let (name, rest) = text.split_once('(')?;
        let rest = rest.strip_suffix(')')?;
        let space = match name {
            "rgb" | "rgba" => ColorSpace::Rgb,
            "hsl" | "hsla" => ColorSpace::Hsl,
            "hsb" | "hsba" => ColorSpace::Hsb,
            _ => return None,
        };
        let (parts, alpha): (Vec<&str>, _) = if rest.contains(',') {
            let mut parts: Vec<&str> = rest.split(',').map(str::trim).collect();
            let alpha = (parts.len() == 4).then(|| parts.pop()).flatten();
            (parts, alpha)
        } else {
            let (numbers, alpha) = rest.split_once('/').map_or((rest, None), |(n, a)| (n, Some(a.trim())));
            (numbers.split_whitespace().collect(), alpha)
        };
        let &[a, b, c] = parts.as_slice() else { return None };
        let percent = |text: &str| text.strip_suffix('%').and_then(plain_number);
        let values = if space == ColorSpace::Rgb {
            let part = |text| percent(text).map(|v| (v * 2.55).round()).or_else(|| plain_number(text));
            [part(a)?, part(b)?, part(c)?]
        } else {
            [plain_number(a.strip_suffix("deg").unwrap_or(a))?, percent(b)?, percent(c)?]
        };
        let alpha = match alpha {
            Some(text) => percent(text).map(|v| v / 100.0).or_else(|| plain_number(text))?,
            None => 1.0,
        };
        Some(Self::new(space, values, alpha))
    }

    /// Reads a hex colour with or without the `#`, as people type it.
    pub fn parse_hex(text: &str) -> Option<Self> {
        let text = text.trim();
        let digits: Vec<u8> = text.strip_prefix('#').unwrap_or(text).chars().map(|c| c.to_digit(16).map(|d| d as u8)).collect::<Option<_>>()?;
        let mut bytes = [255; 4];
        match digits.len() {
            3 | 4 => digits.iter().zip(&mut bytes).for_each(|(d, b)| *b = d * 17),
            6 | 8 => digits.chunks(2).zip(&mut bytes).for_each(|(d, b)| *b = d[0] * 16 + d[1]),
            _ => return None,
        }
        Some(Self::from_rgba(bytes))
    }

    /// `#RRGGBB`, without the alpha.
    pub fn hex(&self) -> String {
        let [r, g, b, _] = self.rgba();
        format!("#{r:02X}{g:02X}{b:02X}")
    }

    /// `#RRGGBBAA`.
    pub fn hexa(&self) -> String {
        format!("{}{:02X}", self.hex(), self.rgba()[3])
    }

    /// The space its numbers are in.
    pub fn space(&self) -> ColorSpace {
        self.space
    }

    /// How much of it is seen, 0 to 1.
    pub fn alpha(&self) -> f64 {
        self.alpha
    }

    /// The same colour in another space. Red, green and blue are whole numbers.
    pub fn to(&self, space: ColorSpace) -> Self {
        use ColorSpace::{Hsb, Hsl, Rgb};
        let [a, b, c] = self.values;
        let values = match (self.space, space) {
            (from, to) if from == to => self.values,
            (Hsl, Hsb) => {
                let (s, l) = (b / 100.0, c / 100.0);
                let v = l + s * l.min(1.0 - l);
                [a, if v == 0.0 { 0.0 } else { 200.0 * (1.0 - l / v) }, v * 100.0]
            }
            (Hsb, Hsl) => {
                let (s, v) = (b / 100.0, c / 100.0);
                let l = v * (1.0 - s / 2.0);
                let room = l.min(1.0 - l);
                [a, if room <= 0.0 { 0.0 } else { 100.0 * (v - l) / room }, l * 100.0]
            }
            (Hsl, Rgb) => {
                let (s, l) = (b / 100.0, c / 100.0);
                let part = |n: f64| {
                    let k = (n + a / 30.0) % 12.0;
                    l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
                };
                [part(0.0), part(8.0), part(4.0)].map(|v| (v * 255.0).round())
            }
            (Hsb, Rgb) => {
                let (s, v) = (b / 100.0, c / 100.0);
                let part = |n: f64| {
                    let k = (n + a / 60.0) % 6.0;
                    v - s * v * k.min(4.0 - k).clamp(0.0, 1.0)
                };
                [part(5.0), part(3.0), part(1.0)].map(|v| (v * 255.0).round())
            }
            (_, to) => {
                let [r, g, b] = self.values.map(|v| v / 255.0);
                let (max, min) = (r.max(g).max(b), r.min(g).min(b));
                let chroma = max - min;
                let hue = if chroma == 0.0 {
                    0.0
                } else if max == r {
                    ((g - b) / chroma).rem_euclid(6.0)
                } else if max == g {
                    (b - r) / chroma + 2.0
                } else {
                    (r - g) / chroma + 4.0
                };
                let l = (max + min) / 2.0;
                let (s, last) = if to == Hsl { (chroma / (2.0 * l.min(1.0 - l)), l) } else { (chroma / max, max) };
                [hue * 60.0, if chroma == 0.0 { 0.0 } else { s * 100.0 }, last * 100.0]
            }
        };
        Self { space, values, alpha: self.alpha }
    }

    /// The space in which this colour has `channel`: its own if it can, so that nothing is lost.
    fn space_of(&self, channel: Channel) -> ColorSpace {
        let spaces = [self.space, ColorSpace::Hsb, ColorSpace::Hsl, ColorSpace::Rgb];
        spaces.into_iter().find(|s| s.index(channel).is_some()).unwrap_or(self.space)
    }

    /// One number of it, whatever space it is in.
    pub fn get(&self, channel: Channel) -> f64 {
        let space = self.space_of(channel);
        space.index(channel).map_or(self.alpha, |i| self.to(space).values[i])
    }

    /// The colour with another number for `channel`, in a space that has it.
    pub fn with(&self, channel: Channel, value: f64) -> Self {
        let space = self.space_of(channel);
        let Some(i) = space.index(channel) else { return Self { alpha: fit(channel, value), ..*self } };
        let mut color = self.to(space);
        color.values[i] = fit(channel, value);
        color
    }

    /// This colour in the space of `old`, with the hue and the saturation of that where it has none of its
    /// own: a grey has no hue, and black no saturation. For a colour that was typed or picked, which must
    /// not set the hue slider back.
    pub fn after(&self, old: &Self) -> Self {
        let mut new = self.to(old.space);
        if new.space != ColorSpace::Rgb {
            let [_, s, last] = new.values;
            let nothing = last == 0.0 || (new.space == ColorSpace::Hsl && last == 100.0);
            if s == 0.0 {
                new.values[0] = old.values[0];
            }
            if nothing {
                new.values[1] = old.values[1];
            }
        }
        new
    }

    /// Would both be painted the same?
    pub fn looks_like(&self, other: &Self) -> bool {
        self.rgba() == other.rgba()
    }

    /// What it is called.
    pub fn name(&self) -> ColorName {
        let [l, chroma, hue] = oklch(self.rgba());
        let (mut l, tone) = (l, if chroma < GRAY { Tone::Gray } else { Tone::Red });
        let transparent = 1.0 - self.alpha;
        let plain = |tone| ColorName { shade: None, strength: None, tone, transparent };
        if l > 0.999 {
            return plain(Tone::White);
        }
        if l < 0.001 {
            return plain(Tone::Black);
        }
        let tone = if tone == Tone::Gray { tone } else { hue_tone(&mut l, hue) };
        let strength = match chroma {
            c if c < GRAY => None,
            c if c <= 0.1 => Some(if l >= 0.7 { Strength::Pale } else { Strength::Grayish }),
            c if c >= 0.15 => Some(Strength::Vibrant),
            _ => None,
        };
        let shade = match l {
            l if l < 0.3 => Some(Shade::VeryDark),
            l if l < DARK => Some(Shade::Dark),
            l if l < 0.7 => None,
            l if l < 0.85 => Some(Shade::Light),
            _ => Some(Shade::VeryLight),
        };
        ColorName { shade, strength, tone, transparent }
    }

    /// What its hue is called, whatever its saturation and brightness: a hue slider says this, also on grey.
    pub fn hue_name(&self) -> Tone {
        let full = Self::new(ColorSpace::Hsb, [self.get(Channel::Hue), 100.0, 100.0], 1.0);
        full.name().tone
    }
}

/// As CSS writes it: `rgba(…)`, `hsla(…)` or `hsba(…)`; without the alpha where all of it is seen.
impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [a, b, c] = self.values.map(|v| rounded(v, 100.0));
        let (name, percent) = match self.space {
            ColorSpace::Rgb => ("rgb", ""),
            ColorSpace::Hsl => ("hsl", "%"),
            ColorSpace::Hsb => ("hsb", "%"),
        };
        if self.alpha < 1.0 {
            write!(f, "{name}a({a}, {b}{percent}, {c}{percent}, {})", rounded(self.alpha, 1000.0))
        } else {
            write!(f, "{name}({a}, {b}{percent}, {c}{percent})")
        }
    }
}

/// A colour in words. [`crate::Strings::color_name`] says it in the language of the app.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorName {
    /// How light it is, if that is worth saying.
    pub shade: Option<Shade>,
    /// How strong it is, if that is worth saying.
    pub strength: Option<Strength>,
    /// The colour itself.
    pub tone: Tone,
    /// How much of what is behind it is seen, 0 to 1.
    pub transparent: f64,
}

macro_rules! words {
    ($(#[$doc:meta])* $name:ident { $($word:ident = $text:literal),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name {
            $(#[doc = $text] $word),*
        }
        impl $name {
            /// All of them, for a translation.
            pub const ALL: &'static [Self] = &[$(Self::$word),*];
            /// In English.
            pub fn english(self) -> &'static str {
                match self { $(Self::$word => $text),* }
            }
        }
    };
}

words! {
    /// How light a colour is.
    Shade { VeryDark = "very dark", Dark = "dark", Light = "light", VeryLight = "very light" }
}
words! {
    /// How strong a colour is.
    Strength { Pale = "pale", Grayish = "grayish", Vibrant = "vibrant" }
}
words! {
    /// A colour without its lightness and strength.
    Tone {
        Black = "black", White = "white", Gray = "gray", Pink = "pink", PinkRed = "pink red", Red = "red", RedOrange = "red orange",
        Brown = "brown", BrownYellow = "brown yellow", Orange = "orange", OrangeYellow = "orange yellow", Yellow = "yellow",
        YellowGreen = "yellow green", Green = "green", GreenCyan = "green cyan", Cyan = "cyan", CyanBlue = "cyan blue", Blue = "blue",
        BluePurple = "blue purple", Purple = "purple", PurpleMagenta = "purple magenta", Magenta = "magenta", MagentaPink = "magenta pink",
    }
}

impl ColorName {
    /// In English: "dark vibrant blue".
    pub fn english(&self) -> Cow<'static, str> {
        let words = [self.shade.map(Shade::english), self.strength.map(Strength::english)];
        if words == [None, None] {
            return Cow::Borrowed(self.tone.english());
        }
        let mut text = String::new();
        for word in words.into_iter().flatten() {
            text.push_str(word);
            text.push(' ');
        }
        Cow::Owned(text + self.tone.english())
    }
}

/// Below this there is no colour to be seen.
const GRAY: f64 = 0.001;
/// Orange below this is brown.
const BROWN: f64 = 0.68;
/// Yellow below this turns to green.
const YELLOW_GREEN: f64 = 0.85;
/// Up to here a colour is dark.
const DARK: f64 = 0.55;

/// Where each colour begins on the circle of OKLCH, and what one in the far half of it is called.
const TONES: [(f64, Tone, Tone); 10] = [
    (0.0, Tone::Pink, Tone::PinkRed),
    (15.0, Tone::Red, Tone::RedOrange),
    (48.0, Tone::Orange, Tone::OrangeYellow),
    (94.0, Tone::Yellow, Tone::YellowGreen),
    (135.0, Tone::Green, Tone::GreenCyan),
    (175.0, Tone::Cyan, Tone::CyanBlue),
    (264.0, Tone::Blue, Tone::BluePurple),
    (284.0, Tone::Purple, Tone::PurpleMagenta),
    (320.0, Tone::Magenta, Tone::MagentaPink),
    (349.0, Tone::Pink, Tone::Pink),
];

fn hue_tone(l: &mut f64, hue: f64) -> Tone {
    let i = TONES.iter().rposition(|t| hue >= t.0).unwrap_or(0);
    let (from, near, far) = TONES[i];
    let to = TONES.get(i + 1).map_or(360.0, |t| t.0);
    let far_half = hue > from + (to - from) / 2.0;
    match near {
        Tone::Orange if *l < BROWN => return if far_half { Tone::BrownYellow } else { Tone::Brown },
        // Orange is light: it is measured from where brown ends.
        Tone::Orange => *l = *l - BROWN + DARK,
        Tone::Yellow if *l < YELLOW_GREEN => return Tone::YellowGreen,
        _ => {}
    }
    if far_half {
        far
    } else {
        near
    }
}

/// Lightness, chroma and hue as the eye sees them (OKLCH), from the numbers in CSS Color 4.
#[allow(clippy::excessive_precision)]
fn oklch([r, g, b, _]: [u8; 4]) -> [f64; 3] {
    let linear = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let times = |m: [[f64; 3]; 3], v: [f64; 3]| m.map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2]);
    let xyz = times(
        [
            [506752.0 / 1228815.0, 87881.0 / 245763.0, 12673.0 / 70218.0],
            [87098.0 / 409605.0, 175762.0 / 245763.0, 12673.0 / 175545.0],
            [7918.0 / 409605.0, 87881.0 / 737289.0, 1001167.0 / 1053270.0],
        ],
        [linear(r), linear(g), linear(b)],
    );
    let lms = times(
        [
            [0.819022437996703, 0.3619062600528904, -0.1288737815209879],
            [0.0329836539323885, 0.9292868615863434, 0.0361446663506424],
            [0.0481771893596242, 0.2642395317527308, 0.6335478284694309],
        ],
        xyz,
    );
    let [l, a, b] = times(
        [
            [0.210454268309314, 0.7936177747023054, -0.0040720430116193],
            [1.9779985324311684, -2.4285922420485799, 0.450593709617411],
            [0.0259040424655478, 0.7827717124575296, -0.8086757549230774],
        ],
        lms.map(f64::cbrt),
    );
    [l, a.hypot(b), b.atan2(a).to_degrees().rem_euclid(360.0)]
}

fn within(value: f64, max: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, max)
    }
}

/// `value` as a number of `channel`: a hue goes round, the others stop at their ends.
fn fit(channel: Channel, value: f64) -> f64 {
    let round = channel == Channel::Hue && value.is_finite() && value != 360.0;
    within(if round { value.rem_euclid(360.0) } else { value }, channel.max())
}

fn byte(value: f64) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

fn rounded(value: f64, to: f64) -> f64 {
    (value * to).round() / to
}

/// Digits with a sign and a point; not "inf", "nan" or an exponent, which Rust would also read.
fn plain_number(text: &str) -> Option<f64> {
    text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '+' | '-')).then(|| text.parse().ok()).flatten()
}

#[cfg(test)]
mod tests;
