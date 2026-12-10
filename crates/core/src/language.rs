use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

const SYSTEM: &str = "system";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    English,
    Spanish,
    French,
}

pub const SHIPPED_LANGUAGES: [Language; 3] =
    [Language::English, Language::Spanish, Language::French];

impl Language {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
            Self::French => "fr",
        }
    }

    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        SHIPPED_LANGUAGES
            .into_iter()
            .find(|language| language.code() == code)
    }

    fn from_tag(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_']).next().unwrap_or_default();
        SHIPPED_LANGUAGES
            .into_iter()
            .find(|language| language.code().eq_ignore_ascii_case(primary))
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum LanguageSetting {
    #[default]
    System,
    Fixed(Language),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown language \"{0}\", expected system, en, es or fr")]
pub struct UnknownLanguage(pub String);

impl FromStr for LanguageSetting {
    type Err = UnknownLanguage;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text == SYSTEM {
            return Ok(Self::System);
        }
        Language::from_code(text)
            .map(Self::Fixed)
            .ok_or_else(|| UnknownLanguage(text.to_owned()))
    }
}

impl TryFrom<String> for LanguageSetting {
    type Error = UnknownLanguage;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<LanguageSetting> for String {
    fn from(setting: LanguageSetting) -> Self {
        setting.to_string()
    }
}

impl fmt::Display for LanguageSetting {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::System => SYSTEM,
            Self::Fixed(language) => language.code(),
        })
    }
}

#[must_use]
pub fn resolve_language<S: AsRef<str>>(
    setting: LanguageSetting,
    system_preferences: &[S],
) -> Language {
    match setting {
        LanguageSetting::Fixed(language) => language,
        LanguageSetting::System => system_preferences
            .iter()
            .find_map(|preference| Language::from_tag(preference.as_ref()))
            .unwrap_or(Language::English),
    }
}
