#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_core::accent::{Accent, Rgb, default_accent};
use cadence_core::document::DocumentError;
use cadence_core::language::{Language, LanguageSetting};
use cadence_core::settings_json::{
    AppSettings, Scheme, SoundMode, parse_settings, serialize_settings,
};

fn error_path(json: &str) -> String {
    match parse_settings(json) {
        Err(DocumentError::Schema { path, .. } | DocumentError::Invalid { path, .. }) => path,
        other => panic!("expected an error with a path, got {other:?}"),
    }
}

fn invalid_path(json: &str) -> String {
    match parse_settings(json) {
        Err(DocumentError::Invalid { path, .. }) => path,
        other => panic!("expected an invalid value, got {other:?}"),
    }
}

#[test]
fn settings_survive_a_serialize_and_parse_round_trip() {
    let original = AppSettings {
        start_minimized: true,
        sound: SoundMode::Silent,
        max_snoozes: 5,
        warn_day_no_longer_fits: false,
        default_reps: 15,
        language: LanguageSetting::Fixed(Language::French),
        ..AppSettings::default()
    };

    let text = serialize_settings(&original).expect("serializable");

    assert!(text.contains(r#""version": 1"#));
    assert!(text.contains(r#""sound": "silent""#));
    assert!(text.contains(r#""language": "fr""#));
    assert_eq!(parse_settings(&text).expect("parsable"), original);
}

#[test]
fn settings_default_to_the_documented_values() {
    let defaults = AppSettings::default();

    assert!(!defaults.start_minimized);
    assert_eq!(defaults.sound, SoundMode::Default);
    assert_eq!(defaults.max_snoozes, 2);
    assert!(defaults.warn_day_no_longer_fits);
    assert_eq!(defaults.default_reps, 10);
    assert_eq!(defaults.language, LanguageSetting::System);
    assert_eq!(defaults.appearance.accent, default_accent());
}

#[test]
fn the_language_defaults_to_system_and_rejects_unknown_codes() {
    let parsed = parse_settings(r#"{"version": 1}"#).expect("parsable");
    assert_eq!(parsed.language, LanguageSetting::System);
    assert_eq!(
        parse_settings(r#"{"version": 1, "language": "es"}"#)
            .expect("parsable")
            .language,
        LanguageSetting::Fixed(Language::Spanish)
    );
    assert_eq!(
        error_path(r#"{"version": 1, "language": "de"}"#),
        "language"
    );
}

#[test]
fn missing_keys_keep_their_defaults() {
    let parsed = parse_settings(r#"{"version": 1, "maxSnoozes": 0}"#).expect("parsable");

    assert_eq!(
        parsed,
        AppSettings {
            max_snoozes: 0,
            ..AppSettings::default()
        }
    );
    assert_eq!(
        parse_settings(r#"{"version": 1}"#).expect("parsable"),
        AppSettings::default()
    );
}

#[test]
fn every_settings_document_carries_a_known_version() {
    assert!(matches!(
        parse_settings("{}"),
        Err(DocumentError::MissingVersion)
    ));
    assert!(matches!(
        parse_settings(r#"{"version": 2}"#),
        Err(DocumentError::UnsupportedVersion {
            found: 2,
            expected: 1
        })
    ));
    assert!(matches!(
        parse_settings("nope"),
        Err(DocumentError::Syntax { .. })
    ));
    assert!(matches!(
        parse_settings("[]"),
        Err(DocumentError::NotAnObject)
    ));
}

#[test]
fn settings_parse_errors_name_the_offending_key() {
    assert_eq!(error_path(r#"{"version": 1, "sound": "loud"}"#), "sound");
    assert_eq!(
        invalid_path(r#"{"version": 1, "maxSnoozes": 99}"#),
        "maxSnoozes"
    );
    assert_eq!(
        invalid_path(r#"{"version": 1, "defaultReps": 0}"#),
        "defaultReps"
    );
    assert_eq!(
        invalid_path(r#"{"version": 1, "defaultReps": 501}"#),
        "defaultReps"
    );
    assert_eq!(
        error_path(r#"{"version": 1, "startMinimized": "yes"}"#),
        "startMinimized"
    );
    assert!(error_path(r#"{"version": 1, "quotes": {"show": false}}"#).contains("quotes"));
}

#[test]
fn the_accent_round_trips_and_defaults_to_lime() {
    let mut original = AppSettings::default();
    original.appearance.accent = Accent {
        preset: "custom".into(),
        colors: vec![Rgb::new(0xFF, 0xB0, 0x20), Rgb::new(0xFF, 0x7E, 0xB6)],
        angle: 45,
    };

    let text = serialize_settings(&original).expect("serializable");

    assert!(text.contains(r#""appearance""#));
    assert!(text.contains(r##""#FFB020""##));
    assert_eq!(parse_settings(&text).expect("parsable"), original);
    assert_eq!(
        parse_settings(r#"{"version": 1}"#)
            .expect("parsable")
            .appearance
            .accent,
        default_accent()
    );
    assert_eq!(
        parse_settings(
            r##"{"version": 1, "appearance": {"accent": {"preset": "sky", "colors": ["#5cc8ff"]}}}"##
        )
        .expect("parsable")
        .appearance
        .accent
        .colors,
        vec![Rgb::new(0x5C, 0xC8, 0xFF)]
    );
}

#[test]
fn a_bad_accent_is_refused_by_location() {
    assert!(
        error_path(r#"{"version": 1, "appearance": {"accent": {"colors": ["lime"]}}}"#)
            .starts_with("appearance.accent.colors")
    );
    assert_eq!(
        invalid_path(r#"{"version": 1, "appearance": {"accent": {"colors": []}}}"#),
        "appearance.accent.colors"
    );
    assert_eq!(
        invalid_path(
            r##"{"version": 1, "appearance": {"accent": {"colors": ["#000000", "#111111", "#222222"]}}}"##
        ),
        "appearance.accent.colors"
    );
    assert_eq!(
        invalid_path(r#"{"version": 1, "appearance": {"accent": {"angle": 360}}}"#),
        "appearance.accent.angle"
    );
    assert_eq!(
        invalid_path(r#"{"version": 1, "appearance": {"accent": {"preset": ""}}}"#),
        "appearance.accent.preset"
    );
}

#[test]
fn the_scheme_defaults_to_dark_and_reads_light() {
    assert_eq!(AppSettings::default().appearance.scheme, Scheme::Dark);
    let settings = parse_settings(r#"{"version":1,"appearance":{"scheme":"light"}}"#).unwrap();
    assert_eq!(settings.appearance.scheme, Scheme::Light);
    assert_eq!(
        error_path(r#"{"version":1,"appearance":{"scheme":"sepia"}}"#),
        "appearance.scheme"
    );
}
