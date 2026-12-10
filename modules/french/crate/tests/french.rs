#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::collections::BTreeMap;

use cadence_host::{ModuleStore, Profile, ProfileStores as _};
use cadence_manifest::SettingValue;
use cadence_module_french::{CardView, DATABASE, French, FrenchError, Preferences, Session, Today};

const NOW: i64 = 1_760_000_000;
const TODAY: Today = Today {
    start: NOW - 3600,
    end: NOW + 20 * 3600,
};
const FIXTURE: &str = include_str!("fixtures/french.txt");
const WORDS: &str = "---\ndeck: words\n---\n\nFR: chat\nES: el gato\nGENDER: m\n\nFR: \u{e9}cole\nES: la escuela\nGENDER: f\nIPA: /e.k\u{254}l/\n";

fn french() -> (tempfile::TempDir, ModuleStore, French) {
    let dir = tempfile::tempdir().unwrap();
    let store = Profile::new(dir.path()).module_store("french");
    let french = French::new(store.clone());
    (dir, store, french)
}

fn full(deck: Option<&str>) -> Session<'_> {
    Session {
        deck,
        mode: "full",
        sound: None,
        practiced: &[],
    }
}

fn next(french: &French, session: Session<'_>, now: i64) -> Option<CardView> {
    french
        .next(session, &Preferences::default(), TODAY, now)
        .unwrap()
}

#[test]
fn preferences_come_from_the_manifest_values() {
    let defaults = Preferences::from_values(&BTreeMap::new());
    assert_eq!(defaults, Preferences::default());
    assert!((defaults.slow_rate - 0.75).abs() < f64::EPSILON);

    let values = BTreeMap::from([
        ("new_cards_per_day".to_owned(), SettingValue::Number(3)),
        ("variant".to_owned(), SettingValue::Text("fr-CA".to_owned())),
        ("slow_rate".to_owned(), SettingValue::Number(60)),
        ("autoplay".to_owned(), SettingValue::Toggle(false)),
        (
            "show_ipa".to_owned(),
            SettingValue::Text("always".to_owned()),
        ),
        ("hints".to_owned(), SettingValue::Toggle(false)),
        ("mark_liaisons".to_owned(), SettingValue::Toggle(false)),
        ("ignore_punctuation".to_owned(), SettingValue::Toggle(false)),
    ]);
    let read = Preferences::from_values(&values);
    assert_eq!(read.new_cards_per_day, 3);
    assert_eq!(read.variant, "fr-CA");
    assert!((read.slow_rate - 0.6).abs() < 1e-12);
    assert_eq!(read.show_ipa, "always");
    assert!(!read.autoplay && !read.hints && !read.mark_liaisons && !read.ignore_punctuation);

    let wrong = BTreeMap::from([
        ("variant".to_owned(), SettingValue::Text("fr-BE".to_owned())),
        ("slow_rate".to_owned(), SettingValue::Number(20)),
        ("hints".to_owned(), SettingValue::Number(1)),
    ]);
    let fallback = Preferences::from_values(&wrong);
    assert_eq!(fallback.variant, "fr-FR");
    assert!((fallback.slow_rate - 0.75).abs() < f64::EPSILON);
    assert!(fallback.hints);
}

#[test]
fn an_import_writes_the_deck_and_the_overview_counts_today() {
    let (_dir, store, french) = french();
    let report = french.import("french", FIXTURE, NOW).unwrap();
    assert_eq!(report.file, "french.md");
    assert_eq!(report.deck, "french");
    assert_eq!((report.notes, report.cards), (6, 11));
    assert_eq!(report.errors.len(), 0);
    assert!(store.exists("decks/french.md").unwrap());
    assert!(store.exists(DATABASE).unwrap());

    let overview = french
        .overview(&Preferences::default(), TODAY, NOW)
        .unwrap();
    assert_eq!(overview.decks.len(), 1);
    let deck = &overview.decks[0];
    assert_eq!(deck.name, "french");
    assert_eq!(deck.files, vec!["french.md"]);
    assert_eq!((deck.words, deck.phrases, deck.cards), (2, 4, 11));
    assert_eq!((deck.due, deck.new_cards), (0, 6));
    assert_eq!(deck.listen, 3);
    assert_eq!(deck.minutes, 3);
    assert_eq!(overview.unplayable, 0);
    assert_eq!((overview.new_today, overview.new_limit), (0, 10));
}

#[test]
fn a_text_without_french_notes_is_refused_with_its_problems() {
    let (_dir, store, french) = french();
    let error = french
        .import("bad", "---\ndeck: x\n---\nQ: q\nA: a\n", NOW)
        .unwrap_err();
    assert!(matches!(error, FrenchError::EmptyDeck(_)));
    assert!(error.to_string().contains("Study module"));
    assert!(!store.exists("decks/bad.md").unwrap());
}

#[test]
fn the_full_session_shows_a_word_with_its_markup_articles_and_intervals() {
    let (_dir, _store, french) = french();
    french.import("french", FIXTURE, NOW).unwrap();
    let card = next(&french, full(None), NOW).unwrap();
    assert_eq!(card.id, "boulangerie#read");
    assert_eq!(card.kind, "read");
    assert!(card.is_new && !card.practice);
    assert_eq!(card.left, 6);
    assert_eq!(card.intervals[2], 600);
    let note = &card.note;
    assert_eq!(note.note_type, "word");
    assert_eq!(note.spanish, "la panader\u{ed}a");
    assert_eq!(note.gender_match, "same");
    let articles = note.articles.as_ref().unwrap();
    assert_eq!((articles.definite.as_str(), articles.elided), ("la", false));
    assert_eq!(note.syllables, vec!["bou", "lange", "rie"]);
    let kinds: Vec<(&str, String)> = note.words[0]
        .spans
        .iter()
        .map(|span| {
            (
                span.text.as_str(),
                serde_json::to_value(span.kind)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_owned(),
            )
        })
        .collect();
    assert_eq!(
        kinds,
        vec![
            ("boul", "text".to_owned()),
            ("an", "nasal".to_owned()),
            ("g", "text".to_owned()),
            ("e", "silent".to_owned()),
            ("ri", "text".to_owned()),
            ("e", "silent".to_owned()),
        ]
    );
}

#[test]
fn a_phrase_shows_each_liaison_after_its_word() {
    let (_dir, _store, french) = french();
    french.import("french", FIXTURE, NOW).unwrap();
    let card = next(
        &french,
        Session {
            mode: "listen",
            ..full(None)
        },
        NOW,
    )
    .unwrap();
    assert_eq!(card.kind, "listen");
    assert_eq!(card.note.french, "Les enfants sont en retard.");
    let words = &card.note.words;
    assert_eq!(words.len(), 5);
    let les = words[0].liaison.as_ref().unwrap();
    assert_eq!((les.sound.as_str(), les.optional), ("z", false));
    assert!(words[2].liaison.as_ref().unwrap().optional);
    assert_eq!(words[0].spans.last().unwrap().text, "s");
    assert_eq!(card.note.notes[0].lead, "les\u{203f}enfants");
}

#[test]
fn grading_schedules_the_card_buries_its_siblings_and_can_be_undone() {
    let (_dir, _store, french) = french();
    french.import("french", FIXTURE, NOW).unwrap();
    let first = next(&french, full(None), NOW).unwrap();
    let graded = french.grade(&first.id, 4, 3000, NOW).unwrap();
    assert_eq!(graded.state, "review");
    assert!(graded.interval >= 86_400);

    let mut seen = vec![first.id.clone()];
    let mut logs = vec![graded.log];
    while let Some(card) = next(&french, full(None), NOW + 60) {
        assert!(!seen.contains(&card.id), "{} came back", card.id);
        seen.push(card.id.clone());
        logs.push(french.grade(&card.id, 4, 0, NOW + 60).unwrap().log);
    }
    assert_eq!(seen.len(), 6);
    assert!(seen.iter().all(|id| !id.ends_with("#shadow")));

    french.undo(logs[0]).unwrap();
    let back = next(&french, full(None), NOW + 120).unwrap();
    assert_eq!(back.id, "boulangerie#read");
    assert!(french.undo(logs[0]).is_err());
}

#[test]
fn the_new_card_limit_counts_cards_introduced_today() {
    let (_dir, _store, french) = french();
    french.import("french", FIXTURE, NOW).unwrap();
    let preferences = Preferences {
        new_cards_per_day: 1,
        ..Preferences::default()
    };
    let first = french
        .next(full(None), &preferences, TODAY, NOW)
        .unwrap()
        .unwrap();
    assert_eq!(first.left, 1);
    french.grade(&first.id, 4, 0, NOW).unwrap();
    assert!(
        french
            .next(full(None), &preferences, TODAY, NOW)
            .unwrap()
            .is_none()
    );
}

#[test]
fn listen_mode_turns_to_practice_once_the_listen_cards_are_done() {
    let (_dir, _store, french) = french();
    french.import("words", WORDS, NOW).unwrap();
    let practiced = vec!["words\nchat".to_owned()];
    let session = Session {
        deck: Some("words"),
        mode: "listen",
        sound: None,
        practiced: &practiced,
    };
    let card = next(&french, session, NOW).unwrap();
    assert!(card.practice);
    assert_eq!(card.kind, "listen");
    assert_eq!(card.note_key, "words\n\u{e9}cole");
    assert_eq!(card.left, 1);
    let articles = card.note.articles.unwrap();
    assert_eq!(
        (articles.definite.as_str(), articles.elided),
        ("l\u{2019}", true)
    );

    let all = vec!["words\nchat".to_owned(), "words\n\u{e9}cole".to_owned()];
    assert!(
        next(
            &french,
            Session {
                practiced: &all,
                ..session
            },
            NOW
        )
        .is_none()
    );
}

#[test]
fn a_sound_narrows_the_session_to_the_notes_that_exercise_it() {
    let (_dir, _store, french) = french();
    french.import("french", FIXTURE, NOW).unwrap();
    let nasal = Session {
        mode: "listen",
        sound: Some("schwa"),
        ..full(None)
    };
    let card = next(&french, nasal, NOW).unwrap();
    assert_eq!(card.note.french, "Les enfants sont en retard.");
    let bad = french.next(
        Session {
            sound: Some("tones"),
            ..nasal
        },
        &Preferences::default(),
        TODAY,
        NOW,
    );
    assert!(matches!(bad, Err(FrenchError::Sound(_))));
    let mode = french.next(
        Session {
            mode: "shadow",
            ..nasal
        },
        &Preferences::default(),
        TODAY,
        NOW,
    );
    assert!(matches!(mode, Err(FrenchError::Mode(_))));
}

#[test]
fn a_dictation_is_checked_against_the_phrase_markup() {
    let (_dir, _store, french) = french();
    french.import("french", FIXTURE, NOW).unwrap();
    let card = next(
        &french,
        Session {
            mode: "listen",
            sound: Some("liaison"),
            ..full(None)
        },
        NOW,
    )
    .unwrap();
    assert_eq!(card.note.french, "Les enfants sont en retard.");
    let checked = french
        .check(
            &card.id,
            "Les enfants son en retard",
            &Preferences::default(),
        )
        .unwrap();
    assert_eq!(checked.hearing_errors, 1);
    assert_eq!(checked.suggested, 2);
    let value = serde_json::to_value(&checked).unwrap();
    assert_eq!(value["errors"][0]["kind"], "hearing");
    assert_eq!(value["errors"][0]["category"], "liaison");
    assert_eq!(value["errors"][0]["reason"], serde_json::Value::Null);
    assert_eq!(value["correct"][0]["mark"], "equal");

    let blank = french
        .check(&card.id, "   ", &Preferences::default())
        .unwrap();
    assert_eq!(blank.suggested, 1);
    assert!(french.check("nope", "x", &Preferences::default()).is_err());
}

#[test]
fn shadowing_cards_are_counted_as_unplayable_and_never_shown() {
    let (_dir, _store, french) = french();
    french
        .import(
            "shadow",
            "---\ndeck: s\n---\nPHRASE: Il est tard.\nES: Es tarde.\nCARDS: shadow\n",
            NOW,
        )
        .unwrap();
    let overview = french
        .overview(&Preferences::default(), TODAY, NOW)
        .unwrap();
    assert_eq!(overview.unplayable, 1);
    assert_eq!(overview.decks[0].new_cards, 0);
    assert!(next(&french, full(None), NOW).is_none());
}

#[test]
fn deleting_a_deck_removes_its_files_and_keeps_the_others() {
    let (_dir, store, french) = french();
    french.import("french", FIXTURE, NOW).unwrap();
    french.import("words", WORDS, NOW).unwrap();
    french.delete("french", NOW).unwrap();
    assert!(!store.exists("decks/french.md").unwrap());
    let overview = french
        .overview(&Preferences::default(), TODAY, NOW)
        .unwrap();
    let names: Vec<&str> = overview
        .decks
        .iter()
        .map(|deck| deck.name.as_str())
        .collect();
    assert_eq!(names, vec!["words"]);
    assert!(matches!(
        french.delete("french", NOW),
        Err(FrenchError::MissingDeck(_))
    ));
    assert!(matches!(
        french.grade("x", 9, 0, NOW),
        Err(FrenchError::Rating(9))
    ));
}
