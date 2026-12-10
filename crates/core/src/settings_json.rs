use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::accent::Accent;
use crate::document::{self, DocumentError};
use crate::language::LanguageSetting;

pub const SETTINGS_VERSION: u32 = 1;
pub const MAX_SNOOZES_RANGE: RangeInclusive<u32> = 0..=20;
pub const DEFAULT_REPS_RANGE: RangeInclusive<u32> = 1..=500;
pub const ACCENT_STOPS_RANGE: RangeInclusive<usize> = 1..=2;
pub const ACCENT_ANGLE_RANGE: RangeInclusive<u16> = 0..=359;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SoundMode {
    #[default]
    Default,
    Soft,
    Silent,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scheme {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Appearance {
    pub accent: Accent,
    pub scheme: Scheme,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct AppSettings {
    pub start_minimized: bool,
    pub sound: SoundMode,
    pub max_snoozes: u32,
    pub warn_day_no_longer_fits: bool,
    pub default_reps: u32,
    pub language: LanguageSetting,
    pub appearance: Appearance,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            start_minimized: false,
            sound: SoundMode::Default,
            max_snoozes: 2,
            warn_day_no_longer_fits: true,
            default_reps: 10,
            language: LanguageSetting::System,
            appearance: Appearance::default(),
        }
    }
}

impl AppSettings {
    pub fn validate(&self) -> Result<(), DocumentError> {
        check_range("maxSnoozes", self.max_snoozes, &MAX_SNOOZES_RANGE)?;
        check_range("defaultReps", self.default_reps, &DEFAULT_REPS_RANGE)?;
        let accent = &self.appearance.accent;
        if accent.preset.is_empty() {
            return Err(DocumentError::invalid(
                "appearance.accent.preset",
                "expected a preset id or custom",
            ));
        }
        if !ACCENT_STOPS_RANGE.contains(&accent.colors.len()) {
            return Err(DocumentError::invalid(
                "appearance.accent.colors",
                "expected one color or the two stops of a gradient",
            ));
        }
        check_range("appearance.accent.angle", accent.angle, &ACCENT_ANGLE_RANGE)
    }
}

fn check_range<T: Copy + PartialOrd + std::fmt::Display>(
    path: &str,
    value: T,
    range: &RangeInclusive<T>,
) -> Result<(), DocumentError> {
    if range.contains(&value) {
        Ok(())
    } else {
        Err(DocumentError::invalid(
            path,
            format!(
                "{value} must lie between {} and {}",
                range.start(),
                range.end()
            ),
        ))
    }
}

pub fn parse_settings(text: &str) -> Result<AppSettings, DocumentError> {
    let settings: AppSettings = document::parse(text, SETTINGS_VERSION)?;
    settings.validate()?;
    Ok(settings)
}

pub fn serialize_settings(settings: &AppSettings) -> Result<String, DocumentError> {
    document::serialize(settings, SETTINGS_VERSION)
}
