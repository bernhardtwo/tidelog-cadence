#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_module_french::note::{
    Articles, CardKind, FrenchNote, Gender, GenderComparison, NoteType, compare_gender,
    french_articles, spanish_gender,
};

fn articles(definite: &str, indefinite: &str, elided: bool) -> Articles {
    Articles {
        definite: definite.to_owned(),
        indefinite: indefinite.to_owned(),
        elided,
    }
}

fn word(french: &str, gender: Gender) -> FrenchNote {
    FrenchNote {
        note_type: NoteType::Vocabulary,
        french: french.to_owned(),
        gender,
        ..FrenchNote::default()
    }
}

#[test]
fn articles_come_from_the_gender_and_the_first_letter() {
    let cases = [
        (
            "boulangerie",
            Gender::Feminine,
            articles("la", "une", false),
        ),
        ("seuil", Gender::Masculine, articles("le", "un", false)),
        (
            "\u{e9}cole",
            Gender::Feminine,
            articles("l\u{2019}", "une", true),
        ),
        (
            "homme",
            Gender::Masculine,
            articles("l\u{2019}", "un", true),
        ),
        (
            "\u{e9}l\u{e8}ve",
            Gender::Both,
            articles("l\u{2019}", "un / une", true),
        ),
        (
            "journaliste",
            Gender::Both,
            articles("le / la", "un / une", false),
        ),
    ];
    for (french, gender, expected) in cases {
        assert_eq!(french_articles(&word(french, gender)), expected, "{french}");
    }

    let mut hero = word("h\u{e9}ros", Gender::Masculine);
    "le / un".clone_into(&mut hero.article_override);
    assert_eq!(french_articles(&hero), articles("le", "un", false));

    let phrase = FrenchNote {
        note_type: NoteType::Phrase,
        ..FrenchNote::default()
    };
    assert_eq!(french_articles(&phrase), Articles::default());
}

#[test]
fn the_spanish_article_tells_whether_the_gender_matches() {
    assert_eq!(spanish_gender("la panader\u{ed}a"), Gender::Feminine);
    assert_eq!(spanish_gender("El umbral"), Gender::Masculine);
    assert_eq!(spanish_gender("unas tijeras"), Gender::Feminine);
    assert_eq!(spanish_gender("panader\u{ed}a"), Gender::None);
    assert_eq!(spanish_gender("lavar"), Gender::None);

    let mut note = word("boulangerie", Gender::Feminine);
    "la panader\u{ed}a".clone_into(&mut note.spanish);
    assert_eq!(compare_gender(&note), GenderComparison::Same);
    "el puente".clone_into(&mut note.spanish);
    assert_eq!(compare_gender(&note), GenderComparison::Different);
    "puente".clone_into(&mut note.spanish);
    assert_eq!(compare_gender(&note), GenderComparison::Unknown);
    "el alumno".clone_into(&mut note.spanish);
    note.gender = Gender::Both;
    assert_eq!(compare_gender(&note), GenderComparison::Unknown);
}

#[test]
fn card_kinds_and_genders_have_names() {
    for (kind, name) in [
        (CardKind::Read, "read"),
        (CardKind::Listen, "listen"),
        (CardKind::Shadow, "shadow"),
    ] {
        assert_eq!(kind.name(), name);
        assert_eq!(CardKind::parse(name), Some(kind));
    }
    assert_eq!(CardKind::parse("speak"), None);
    assert_eq!(Gender::Both.name(), "mf");
    assert_eq!(Gender::None.name(), "");
    assert_eq!(GenderComparison::Different.name(), "different");
}
