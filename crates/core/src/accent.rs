use std::fmt;

use serde::{Deserialize, Serialize};

const GRADIENT_SAMPLES: u8 = 32;
const MUTED_BLEND_MAXIMUM_PERCENT: u8 = 25;
const DEFAULT_ANGLE: u16 = 135;

pub const TEXT_CONTRAST_MINIMUM: f64 = 4.5;
pub const LARGE_CONTRAST_MINIMUM: f64 = 3.0;
pub const DARK_INK: Rgb = Rgb::new(0x0B, 0x0B, 0x0B);
pub const LIGHT_INK: Rgb = Rgb::new(0xF2, 0xF0, 0xEA);
pub const CANVAS: Rgb = Rgb::new(0x0B, 0x0B, 0x0B);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    const fn channels(self) -> [u8; 3] {
        [self.r, self.g, self.b]
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("\"{0}\" is not a #RRGGBB color")]
pub struct BadColor(pub String);

impl TryFrom<String> for Rgb {
    type Error = BadColor;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        parse_hex_color(&text).ok_or(BadColor(text))
    }
}

impl From<Rgb> for String {
    fn from(color: Rgb) -> Self {
        color.to_string()
    }
}

#[must_use]
pub fn parse_hex_color(text: &str) -> Option<Rgb> {
    let digits = text.strip_prefix('#').unwrap_or(text);
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();
    Some(Rgb::new(channel(0)?, channel(2)?, channel(4)?))
}

#[must_use]
pub fn hex_color(color: Rgb) -> String {
    color.to_string()
}

fn linear_channel(value: u8) -> f64 {
    let channel = f64::from(value) / 255.0;
    if channel <= 0.040_45 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

#[must_use]
pub fn relative_luminance(color: Rgb) -> f64 {
    0.2126 * linear_channel(color.r)
        + 0.7152 * linear_channel(color.g)
        + 0.0722 * linear_channel(color.b)
}

#[must_use]
pub fn contrast_ratio(first: Rgb, second: Rgb) -> f64 {
    let a = relative_luminance(first);
    let b = relative_luminance(second);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to the channel range first"
)]
fn to_channel(value: f64) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

#[must_use]
pub fn mix_colors(from: Rgb, to: Rgb, amount: f64) -> Rgb {
    let t = amount.clamp(0.0, 1.0);
    let channel = |a: u8, b: u8| to_channel(f64::from(a) + (f64::from(b) - f64::from(a)) * t);
    Rgb::new(
        channel(from.r, to.r),
        channel(from.g, to.g),
        channel(from.b, to.b),
    )
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Accent {
    pub preset: String,
    pub colors: Vec<Rgb>,
    pub angle: u16,
}

impl Accent {
    fn solid(preset: &str, color: Rgb) -> Self {
        Self {
            preset: preset.to_owned(),
            colors: vec![color],
            angle: DEFAULT_ANGLE,
        }
    }

    fn gradient(preset: &str, from: Rgb, to: Rgb) -> Self {
        Self {
            preset: preset.to_owned(),
            colors: vec![from, to],
            angle: DEFAULT_ANGLE,
        }
    }

    #[must_use]
    pub fn is_gradient(&self) -> bool {
        self.colors.len() > 1
    }
}

impl Default for Accent {
    fn default() -> Self {
        default_accent()
    }
}

#[must_use]
pub fn accent_surface_colors(accent: &Accent) -> Vec<Rgb> {
    if !accent.is_gradient() {
        return accent.colors.clone();
    }
    let mut surface: Vec<Rgb> = accent
        .colors
        .windows(2)
        .flat_map(|stops| {
            (0..GRADIENT_SAMPLES).map(move |sample| {
                mix_colors(
                    stops[0],
                    stops[1],
                    f64::from(sample) / f64::from(GRADIENT_SAMPLES),
                )
            })
        })
        .collect();
    surface.extend(accent.colors.last());
    surface
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AccentInk {
    pub readable: bool,
    pub ink: Rgb,
    pub ink_muted: Rgb,
    pub contrast: f64,
    pub canvas_contrast: f64,
}

fn worst_contrast(ink: Rgb, surface: &[Rgb]) -> f64 {
    surface
        .iter()
        .map(|color| contrast_ratio(ink, *color))
        .fold(21.0, f64::min)
}

fn average(colors: &[Rgb]) -> Rgb {
    let mut sums = [0.0_f64; 3];
    let mut count = 0.0_f64;
    for color in colors {
        for (sum, channel) in sums.iter_mut().zip(color.channels()) {
            *sum += f64::from(channel);
        }
        count += 1.0;
    }
    let count = count.max(1.0);
    let [r, g, b] = sums.map(|sum| to_channel(sum / count));
    Rgb::new(r, g, b)
}

#[must_use]
pub fn accent_ink(accent: &Accent) -> AccentInk {
    let surface = accent_surface_colors(accent);
    if surface.is_empty() {
        return AccentInk {
            readable: false,
            ink: DARK_INK,
            ink_muted: DARK_INK,
            contrast: 0.0,
            canvas_contrast: 0.0,
        };
    }
    let dark = worst_contrast(DARK_INK, &surface);
    let light = worst_contrast(LIGHT_INK, &surface);
    let (ink, contrast) = if dark >= light {
        (DARK_INK, dark)
    } else {
        (LIGHT_INK, light)
    };
    let readable = contrast >= TEXT_CONTRAST_MINIMUM;
    let toward = average(&accent.colors);
    let ink_muted = if readable {
        (1..=MUTED_BLEND_MAXIMUM_PERCENT)
            .rev()
            .map(|percent| mix_colors(ink, toward, f64::from(percent) / 100.0))
            .find(|candidate| worst_contrast(*candidate, &surface) >= TEXT_CONTRAST_MINIMUM)
            .unwrap_or(ink)
    } else {
        ink
    };
    AccentInk {
        readable,
        ink,
        ink_muted,
        contrast,
        canvas_contrast: worst_contrast(CANVAS, &surface),
    }
}

#[must_use]
pub fn accent_presets() -> Vec<Accent> {
    let lime = Rgb::new(0xD6, 0xFF, 0x3F);
    let amber = Rgb::new(0xFF, 0xB0, 0x20);
    let peach = Rgb::new(0xFF, 0xB3, 0x8A);
    let rose = Rgb::new(0xFF, 0x7E, 0xB6);
    let violet = Rgb::new(0xB3, 0x9D, 0xFF);
    let sky = Rgb::new(0x5C, 0xC8, 0xFF);
    let mint = Rgb::new(0x3D, 0xDC, 0x97);
    vec![
        Accent::solid("lime", lime),
        Accent::solid("amber", amber),
        Accent::solid("peach", peach),
        Accent::solid("rose", rose),
        Accent::solid("violet", violet),
        Accent::solid("sky", sky),
        Accent::solid("mint", mint),
        Accent::gradient("aurora", lime, mint),
        Accent::gradient("sunset", amber, rose),
        Accent::gradient("lagoon", sky, mint),
        Accent::gradient("dusk", rose, violet),
    ]
}

#[must_use]
pub fn default_accent() -> Accent {
    Accent::solid("lime", Rgb::new(0xD6, 0xFF, 0x3F))
}
