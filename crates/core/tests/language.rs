use cadence_core::language::{Language, LanguageSetting, SHIPPED_LANGUAGES, resolve_language};

fn fixed(language: Language) -> LanguageSetting {
    LanguageSetting::Fixed(language)
}

#[test]
fn an_explicit_language_wins_over_the_system() {
    assert_eq!(
        resolve_language(fixed(Language::French), &["es-MX"]),
        Language::French
    );
    assert_eq!(
        resolve_language(fixed(Language::Spanish), &[] as &[&str]),
        Language::Spanish
    );
    assert_eq!(
        resolve_language(fixed(Language::English), &["fr-FR"]),
        Language::English
    );
}

#[test]
fn system_picks_the_first_shipped_language_of_the_preference_list() {
    let system = LanguageSetting::System;
    assert_eq!(
        resolve_language(system, &["es-MX", "en-US"]),
        Language::Spanish
    );
    assert_eq!(
        resolve_language(system, &["fr-CA", "fr", "en"]),
        Language::French
    );
    assert_eq!(
        resolve_language(system, &["de-DE", "en-GB"]),
        Language::English
    );
    assert_eq!(
        resolve_language(system, &["de-DE", "it-IT"]),
        Language::English
    );
    assert_eq!(
        resolve_language(system, &["de", "ES_es"]),
        Language::Spanish
    );
    assert_eq!(resolve_language(system, &[] as &[&str]), Language::English);
}

#[test]
fn an_unknown_setting_is_refused_and_falls_back_to_system() {
    assert!("klingon".parse::<LanguageSetting>().is_err());
    assert!("".parse::<LanguageSetting>().is_err());

    let setting = "klingon".parse::<LanguageSetting>().unwrap_or_default();
    assert_eq!(resolve_language(setting, &["fr-BE"]), Language::French);
    let empty = "".parse::<LanguageSetting>().unwrap_or_default();
    assert_eq!(resolve_language(empty, &[] as &[&str]), Language::English);
}

#[test]
fn settings_parse_and_print_their_codes() {
    for (code, setting) in [
        ("system", LanguageSetting::System),
        ("en", fixed(Language::English)),
        ("es", fixed(Language::Spanish)),
        ("fr", fixed(Language::French)),
    ] {
        assert_eq!(code.parse::<LanguageSetting>(), Ok(setting));
        assert_eq!(setting.to_string(), code);
    }
}

#[test]
fn english_is_the_first_shipped_language() {
    assert_eq!(
        SHIPPED_LANGUAGES,
        [Language::English, Language::Spanish, Language::French]
    );
    assert_eq!(SHIPPED_LANGUAGES.map(Language::code), ["en", "es", "fr"]);
}
