#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::collections::BTreeSet;

use cadence_core::accent::{
    Accent, DARK_INK, LARGE_CONTRAST_MINIMUM, LIGHT_INK, Rgb, TEXT_CONTRAST_MINIMUM, accent_ink,
    accent_presets, accent_surface_colors, contrast_ratio, default_accent, hex_color, mix_colors,
    parse_hex_color, relative_luminance,
};

fn hex(text: &str) -> Rgb {
    parse_hex_color(text).expect("a hex color")
}

fn solid(color: &str) -> Accent {
    Accent {
        preset: "custom".into(),
        colors: vec![hex(color)],
        angle: 135,
    }
}

fn gradient(from: &str, to: &str) -> Accent {
    Accent {
        preset: "custom".into(),
        colors: vec![hex(from), hex(to)],
        angle: 135,
    }
}

fn close(actual: f64, expected: f64, margin: f64) -> bool {
    (actual - expected).abs() <= margin
}

#[test]
fn hex_colors_parse_with_or_without_the_hash_and_print_upper_case() {
    assert_eq!(parse_hex_color("#d6ff3f"), Some(Rgb::new(0xD6, 0xFF, 0x3F)));
    assert_eq!(parse_hex_color("D6FF3F"), Some(Rgb::new(0xD6, 0xFF, 0x3F)));
    assert_eq!(parse_hex_color("#D6FF3"), None);
    assert_eq!(parse_hex_color("#D6FF3G"), None);
    assert_eq!(parse_hex_color(""), None);
    assert_eq!(parse_hex_color("#+6FF3F"), None);
    assert_eq!(hex_color(Rgb::new(0xD6, 0xFF, 0x3F)), "#D6FF3F");
    assert_eq!(hex_color(Rgb::new(0, 0x0A, 0xFF)), "#000AFF");
    assert_eq!(Rgb::new(0, 0x0A, 0xFF).to_string(), "#000AFF");
}

#[test]
fn relative_luminance_and_contrast_follow_wcag() {
    assert!(close(relative_luminance(hex("#000000")), 0.0, 1e-9));
    assert!(close(relative_luminance(hex("#FFFFFF")), 1.0, 1e-9));
    assert!(close(relative_luminance(hex("#808080")), 0.2159, 0.0001));
    assert!(close(relative_luminance(hex("#FF0000")), 0.2126, 1e-6));
    assert!(close(relative_luminance(hex("#00FF00")), 0.7152, 1e-6));
    assert!(close(
        contrast_ratio(hex("#000000"), hex("#FFFFFF")),
        21.0,
        1e-6
    ));
    assert!(close(
        contrast_ratio(hex("#FFFFFF"), hex("#000000")),
        21.0,
        1e-6
    ));
    assert!(close(
        contrast_ratio(hex("#777777"), hex("#777777")),
        1.0,
        1e-9
    ));
    assert!(close(
        contrast_ratio(hex("#767676"), hex("#FFFFFF")),
        4.54,
        0.01
    ));
    assert!(contrast_ratio(hex("#777777"), hex("#FFFFFF")) < TEXT_CONTRAST_MINIMUM);
}

#[test]
fn the_default_lime_keeps_its_dark_ink() {
    let accent = default_accent();
    let ink = accent_ink(&accent);

    assert_eq!(accent.preset, "lime");
    assert_eq!(accent.colors, vec![hex("#D6FF3F")]);
    assert_eq!(accent, Accent::default());
    assert!(ink.readable);
    assert_eq!(ink.ink, DARK_INK);
    assert!(close(
        ink.contrast,
        contrast_ratio(DARK_INK, hex("#D6FF3F")),
        1e-9
    ));
    assert!(ink.contrast > 15.0);
    assert_ne!(ink.ink_muted, ink.ink);
    assert!(contrast_ratio(ink.ink_muted, hex("#D6FF3F")) >= TEXT_CONTRAST_MINIMUM);
}

#[test]
fn a_dark_accent_takes_light_ink() {
    let ink = accent_ink(&solid("#1E3A8A"));

    assert!(ink.readable);
    assert_eq!(ink.ink, LIGHT_INK);
    assert!(ink.contrast >= TEXT_CONTRAST_MINIMUM);
    assert!(ink.canvas_contrast < LARGE_CONTRAST_MINIMUM);
}

#[test]
fn a_mid_tone_accent_on_which_neither_ink_reaches_the_minimum_is_not_readable() {
    let grey = accent_ink(&solid("#6F6F6F"));

    assert!(!grey.readable);
    assert!(grey.contrast < TEXT_CONTRAST_MINIMUM);
    assert_eq!(grey.ink_muted, grey.ink);
    assert!(contrast_ratio(DARK_INK, hex("#6F6F6F")) < TEXT_CONTRAST_MINIMUM);
    assert!(contrast_ratio(LIGHT_INK, hex("#6F6F6F")) < TEXT_CONTRAST_MINIMUM);
}

#[test]
fn a_gradient_is_checked_against_every_stop_not_only_the_first() {
    let split = gradient("#D6FF3F", "#1E3A8A");

    assert!(accent_ink(&solid("#D6FF3F")).readable);
    assert!(accent_ink(&solid("#1E3A8A")).readable);
    let ink = accent_ink(&split);
    assert!(!ink.readable);
    assert!(ink.contrast < TEXT_CONTRAST_MINIMUM);
}

#[test]
fn the_ink_of_a_gradient_passes_on_both_stops_and_on_the_blend_between_them() {
    let aurora = gradient("#D6FF3F", "#3DDC97");
    let ink = accent_ink(&aurora);

    assert!(ink.readable);
    for color in accent_surface_colors(&aurora) {
        assert!(contrast_ratio(ink.ink, color) >= TEXT_CONTRAST_MINIMUM);
        assert!(contrast_ratio(ink.ink_muted, color) >= TEXT_CONTRAST_MINIMUM);
    }
    let stops =
        contrast_ratio(ink.ink, hex("#D6FF3F")).min(contrast_ratio(ink.ink, hex("#3DDC97")));
    assert!(close(ink.contrast, stops, 0.5));
}

#[test]
fn a_blend_darker_than_both_stops_decides_a_gradient() {
    let red = hex("#FF0000");
    let green = hex("#00FF00");
    let middle = mix_colors(red, green, 0.5);
    assert!(relative_luminance(middle) < relative_luminance(red));
    assert!(relative_luminance(middle) < relative_luminance(green));

    let accent = Accent {
        preset: "custom".into(),
        colors: vec![red, green],
        angle: 90,
    };
    let surface = accent_surface_colors(&accent);
    assert_eq!(surface.first(), Some(&red));
    assert_eq!(surface.last(), Some(&green));
    assert!(
        surface
            .iter()
            .any(|color| relative_luminance(*color) < relative_luminance(red))
    );

    let ink = accent_ink(&accent);
    assert!(ink.contrast < contrast_ratio(ink.ink, red).min(contrast_ratio(ink.ink, green)));
}

#[test]
fn mixing_clamps_the_amount_to_the_two_ends() {
    let from = hex("#000000");
    let to = hex("#FFFFFF");
    assert_eq!(mix_colors(from, to, -1.0), from);
    assert_eq!(mix_colors(from, to, 2.0), to);
    assert_eq!(mix_colors(from, to, 0.5), hex("#808080"));
}

#[test]
fn the_ink_with_the_better_worst_case_wins() {
    let blue = hex("#3B82F6");
    let ink = accent_ink(&solid("#3B82F6"));
    let dark = contrast_ratio(DARK_INK, blue);
    let light = contrast_ratio(LIGHT_INK, blue);

    assert_eq!(ink.ink, if dark >= light { DARK_INK } else { LIGHT_INK });
    assert!(close(ink.contrast, dark.max(light), 1e-9));
}

#[test]
fn every_preset_is_readable_and_has_a_unique_id() {
    let presets = accent_presets();
    assert!(presets.len() >= 11);
    assert_eq!(presets[0], default_accent());

    let mut ids = BTreeSet::new();
    let mut solids = 0;
    let mut gradients = 0;
    for preset in &presets {
        assert!(ids.insert(preset.preset.clone()), "{}", preset.preset);
        let ink = accent_ink(preset);
        assert!(ink.readable, "{}", preset.preset);
        assert!(
            ink.canvas_contrast >= LARGE_CONTRAST_MINIMUM,
            "{}",
            preset.preset
        );
        if preset.is_gradient() {
            gradients += 1;
        } else {
            solids += 1;
        }
    }
    assert!(solids >= 7);
    assert!(gradients >= 4);
}
