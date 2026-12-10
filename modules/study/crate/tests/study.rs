#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::collections::BTreeMap;

use cadence_host::{ModuleStore, Profile, ProfileStores as _};
use cadence_manifest::SettingValue;
use cadence_module_study::{DATABASE, Study, StudyError, StudySettings, Today};

const NOW: i64 = 1_760_000_000;
const TODAY: Today = Today {
    start: NOW - 3600,
    end: NOW + 20 * 3600,
};

const SPANISH: &str = "---\ndeck: spanish\n---\n\nQ: perro\nA: dog\n\nT: gato\nA: cat\n\nC: el {{sol}} y la {{luna}}\n";
const NETWORKS: &str = "---\ndeck: networks\n---\n\nQ: DNS port\nA: 53\n";

fn study() -> (tempfile::TempDir, ModuleStore, Study) {
    let dir = tempfile::tempdir().unwrap();
    let store = Profile::new(dir.path()).module_store("study");
    let study = Study::new(store.clone());
    (dir, store, study)
}

fn settings(new_cards_per_day: u32) -> StudySettings {
    StudySettings {
        new_cards_per_day,
        ..StudySettings::default()
    }
}

#[test]
fn settings_come_from_the_manifest_values() {
    let defaults = StudySettings::from_values(&BTreeMap::new());
    assert_eq!(defaults.new_cards_per_day, 10);
    assert!((defaults.desired_retention - 0.9).abs() < f64::EPSILON);

    let values = BTreeMap::from([
        ("new_cards_per_day".to_owned(), SettingValue::Number(25)),
        ("retention".to_owned(), SettingValue::Number(85)),
    ]);
    let read = StudySettings::from_values(&values);
    assert_eq!(read.new_cards_per_day, 25);
    assert!((read.desired_retention - 0.85).abs() < 1e-12);

    let wrong = BTreeMap::from([
        ("new_cards_per_day".to_owned(), SettingValue::Number(-3)),
        (
            "retention".to_owned(),
            SettingValue::Text("high".to_owned()),
        ),
    ]);
    let fallback = StudySettings::from_values(&wrong);
    assert_eq!(fallback.new_cards_per_day, 10);
    assert!((fallback.desired_retention - 0.9).abs() < f64::EPSILON);
}

#[test]
fn an_import_writes_the_deck_file_and_the_database_inside_the_store() {
    let (_dir, store, study) = study();
    let report = study
        .import("spanish", &format!("{SPANISH}\nQ: broken\n"), NOW)
        .unwrap();
    assert_eq!(report.file, "spanish.md");
    assert_eq!(report.deck, "spanish");
    assert_eq!(report.cards, 4);
    assert_eq!(report.errors.len(), 1);
    assert!(store.exists("decks/spanish.md").unwrap());
    assert!(store.exists(DATABASE).unwrap());
}

#[test]
fn an_import_without_cards_writes_nothing() {
    let (_dir, store, study) = study();
    let refused = study.import("empty.md", "---\ndeck: e\n---\nQ: no answer\n", NOW);
    assert!(matches!(refused, Err(StudyError::EmptyDeck(errors)) if errors.len() == 1));
    assert!(!store.exists("decks/empty.md").unwrap());
    assert!(matches!(
        study.import("../up.md", NETWORKS, NOW),
        Err(StudyError::DeckFiles(_))
    ));
}

#[test]
fn the_overview_counts_due_and_new_cards_per_deck_within_the_daily_allowance() {
    let (_dir, _store, study) = study();
    study.import("spanish.md", SPANISH, NOW).unwrap();
    study.import("networks.md", NETWORKS, NOW).unwrap();
    let overview = study.overview(&settings(2), TODAY, NOW).unwrap();
    let decks: Vec<(&str, u32, u32, u32)> = overview
        .decks
        .iter()
        .map(|deck| (deck.name.as_str(), deck.cards, deck.due, deck.new_cards))
        .collect();
    assert_eq!(decks, vec![("networks", 1, 0, 1), ("spanish", 4, 0, 2)]);
    assert_eq!(overview.decks[1].files, vec!["spanish.md"]);
    assert_eq!((overview.new_today, overview.new_limit), (0, 2));
    assert_eq!(overview.errors.len(), 0);
}

#[test]
fn the_overview_picks_up_files_dropped_into_the_decks_folder() {
    let (_dir, store, study) = study();
    store
        .write(
            "decks/dropped.md",
            b"---\ndeck: dropped\n---\nQ: q\nA: a\n\nQ: bad\n",
        )
        .unwrap();
    let overview = study
        .overview(&StudySettings::default(), TODAY, NOW)
        .unwrap();
    assert_eq!(overview.decks.len(), 1);
    assert_eq!(overview.decks[0].cards, 1);
    assert_eq!(overview.errors.len(), 1);
    assert_eq!(overview.errors[0].file, "dropped.md");
}

#[test]
fn new_cards_come_in_file_order_with_decks_taking_turns() {
    let (_dir, _store, study) = study();
    study.import("spanish.md", SPANISH, NOW).unwrap();
    study.import("networks.md", NETWORKS, NOW).unwrap();
    let card = study
        .next(None, &StudySettings::default(), TODAY, NOW)
        .unwrap()
        .unwrap();
    assert_eq!(card.deck, "networks");
    assert_eq!(card.prompt, "DNS port");
    assert!(card.is_new);
    assert_eq!(card.intervals[..3], [60, 330, 600]);
    assert_eq!(card.left, 5);

    study
        .grade(&card.id, 3, &StudySettings::default(), 0, NOW)
        .unwrap();
    let second = study
        .next(None, &StudySettings::default(), TODAY, NOW)
        .unwrap()
        .unwrap();
    assert_eq!(
        (second.deck.as_str(), second.prompt.as_str()),
        ("spanish", "perro")
    );
}

#[test]
fn a_card_in_learning_comes_back_once_the_new_cards_are_done() {
    let (_dir, _store, study) = study();
    study.import("networks.md", NETWORKS, NOW).unwrap();
    let card = study
        .next(None, &StudySettings::default(), TODAY, NOW)
        .unwrap()
        .unwrap();
    let graded = study
        .grade(&card.id, 1, &StudySettings::default(), 1500, NOW)
        .unwrap();
    assert_eq!(graded.due, NOW + 60);
    assert_eq!(graded.state, "learning");
    let again = study
        .next(None, &StudySettings::default(), TODAY, NOW + 5)
        .unwrap()
        .unwrap();
    assert_eq!(again.id, card.id);
    assert!(!again.is_new);
    assert_eq!(again.left, 1);
}

#[test]
fn the_deck_filter_and_the_daily_limit_bound_the_queue() {
    let (_dir, _store, study) = study();
    study.import("spanish.md", SPANISH, NOW).unwrap();
    study.import("networks.md", NETWORKS, NOW).unwrap();
    let card = study
        .next(Some("spanish"), &settings(1), TODAY, NOW)
        .unwrap()
        .unwrap();
    assert_eq!(card.deck, "spanish");
    study.grade(&card.id, 4, &settings(1), 0, NOW).unwrap();
    assert!(
        study
            .next(None, &settings(1), TODAY, NOW)
            .unwrap()
            .is_none()
    );
    let overview = study.overview(&settings(1), TODAY, NOW).unwrap();
    assert_eq!((overview.new_today, overview.new_limit), (1, 1));
    assert!(overview.decks.iter().all(|deck| deck.new_cards == 0));
}

#[test]
fn typed_and_cloze_cards_reveal_their_answers() {
    let (_dir, _store, study) = study();
    study.import("spanish.md", SPANISH, NOW).unwrap();
    let mut seen = Vec::new();
    while let Some(card) = study
        .next(None, &StudySettings::default(), TODAY, NOW)
        .unwrap()
    {
        seen.push(card.clone());
        study
            .grade(&card.id, 4, &StudySettings::default(), 0, NOW)
            .unwrap();
    }
    let kinds: Vec<&str> = seen.iter().map(|card| card.kind.as_str()).collect();
    assert_eq!(kinds, vec!["question", "typein", "cloze", "cloze"]);

    let typed = &seen[1];
    assert_eq!(
        study.reveal(&typed.id, Some("  cat ")).unwrap().correct,
        Some(true)
    );
    let wrong = study.reveal(&typed.id, Some("Cat")).unwrap();
    assert_eq!((wrong.correct, wrong.answer.as_str()), (Some(false), "cat"));

    let gap = &seen[3];
    assert_eq!(gap.prompt, "el sol y la [...]");
    let shown = study.reveal(&gap.id, None).unwrap();
    assert_eq!(shown.answer, "luna");
    assert_eq!(shown.full, "el sol y la luna");
    assert_eq!(shown.correct, None);

    let question = study.reveal(&seen[0].id, Some("dog")).unwrap();
    assert_eq!((question.answer.as_str(), question.correct), ("dog", None));
}

#[test]
fn a_grade_can_be_undone() {
    let (_dir, _store, study) = study();
    study.import("networks.md", NETWORKS, NOW).unwrap();
    let card = study
        .next(None, &StudySettings::default(), TODAY, NOW)
        .unwrap()
        .unwrap();
    let graded = study
        .grade(&card.id, 4, &StudySettings::default(), 0, NOW)
        .unwrap();
    assert!(
        study
            .next(None, &StudySettings::default(), TODAY, NOW)
            .unwrap()
            .is_none()
    );
    study.undo(graded.log).unwrap();
    let back = study
        .next(None, &StudySettings::default(), TODAY, NOW)
        .unwrap()
        .unwrap();
    assert_eq!(back.id, card.id);
    assert!(back.is_new);
    assert!(matches!(
        study.undo(graded.log),
        Err(StudyError::Repository(_))
    ));
}

#[test]
fn the_retention_setting_moves_the_intervals() {
    let (_dir, _store, study) = study();
    study.import("networks.md", NETWORKS, NOW).unwrap();
    let relaxed = StudySettings {
        desired_retention: 0.8,
        ..StudySettings::default()
    };
    let normal = study
        .next(None, &StudySettings::default(), TODAY, NOW)
        .unwrap()
        .unwrap();
    let longer = study.next(None, &relaxed, TODAY, NOW).unwrap().unwrap();
    assert!(longer.intervals[3] > normal.intervals[3]);
}

#[test]
fn bad_grades_and_unknown_cards_are_refused() {
    let (_dir, _store, study) = study();
    study.import("networks.md", NETWORKS, NOW).unwrap();
    let card = study
        .next(None, &StudySettings::default(), TODAY, NOW)
        .unwrap()
        .unwrap();
    assert!(matches!(
        study.grade(&card.id, 5, &StudySettings::default(), 0, NOW),
        Err(StudyError::Rating(5))
    ));
    assert!(matches!(
        study.grade("nope", 3, &StudySettings::default(), 0, NOW),
        Err(StudyError::MissingCard(id)) if id == "nope"
    ));
    assert!(matches!(
        study.reveal("nope", None),
        Err(StudyError::MissingCard(_))
    ));
}

#[test]
fn deleting_a_deck_removes_its_files_and_a_reimport_keeps_the_progress() {
    let (_dir, store, study) = study();
    study.import("networks.md", NETWORKS, NOW).unwrap();
    study.import("spanish.md", SPANISH, NOW).unwrap();
    let card = study
        .next(Some("networks"), &StudySettings::default(), TODAY, NOW)
        .unwrap()
        .unwrap();
    study
        .grade(&card.id, 4, &StudySettings::default(), 0, NOW)
        .unwrap();

    study.delete("networks", NOW + 1).unwrap();
    assert!(!store.exists("decks/networks.md").unwrap());
    let overview = study
        .overview(&StudySettings::default(), TODAY, NOW + 1)
        .unwrap();
    let names: Vec<&str> = overview
        .decks
        .iter()
        .map(|deck| deck.name.as_str())
        .collect();
    assert_eq!(names, vec!["spanish"]);
    assert!(
        study
            .next(Some("networks"), &StudySettings::default(), TODAY, NOW + 1)
            .unwrap()
            .is_none()
    );
    assert!(matches!(
        study.delete("networks", NOW + 2),
        Err(StudyError::MissingDeck(name)) if name == "networks"
    ));

    study.import("networks.md", NETWORKS, NOW + 3).unwrap();
    let overview = study
        .overview(&StudySettings::default(), TODAY, NOW + 3)
        .unwrap();
    assert_eq!(overview.decks[0].new_cards, 0);
}
