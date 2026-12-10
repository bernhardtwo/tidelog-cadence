#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_module_study::card::CardKind;
use cadence_module_study::database::Database;
use cadence_module_study::fsrs::{CardState, Memory, Rating, SECONDS_PER_DAY};
use cadence_module_study::repository::{CardRecord, Repository, RepositoryError};

const NOW: i64 = 1_760_000_000;
const END_OF_DAY: i64 = NOW + 6 * 3600;

fn card(id: &str, deck: &str, line: usize) -> CardRecord {
    CardRecord {
        id: id.to_owned(),
        deck: deck.to_owned(),
        kind: CardKind::Question,
        front: format!("front of {id}"),
        back: "back".to_owned(),
        cloze_index: 0,
        tags: vec!["t1".to_owned(), "t2".to_owned()],
        source_file: format!("{deck}.md"),
        source_line: line,
        orphaned: false,
        memory: Memory::default(),
    }
}

fn reviewed(due: i64) -> Memory {
    Memory {
        state: CardState::Review,
        stability: 2.0,
        difficulty: 5.0,
        due: Some(due),
        last_review: Some(NOW - 3 * SECONDS_PER_DAY),
        reps: 1,
        ..Memory::default()
    }
}

#[test]
fn cards_sync_from_a_scan_and_orphan_when_they_leave() {
    let database = Database::open_in_memory().unwrap();
    let repository = Repository::new(&database);
    repository
        .sync_cards(
            &[card("a", "d1", 1), card("b", "d1", 5), card("c", "d2", 1)],
            NOW,
        )
        .unwrap();
    let counts = repository.counts(END_OF_DAY).unwrap();
    assert_eq!((counts.cards, counts.new_cards), (3, 3));

    repository
        .sync_cards(&[card("a", "d1", 1), card("c", "d2", 1)], NOW + 10)
        .unwrap();
    assert!(repository.card("b").unwrap().unwrap().orphaned);
    let counts = repository.counts(END_OF_DAY).unwrap();
    assert_eq!((counts.cards, counts.orphaned), (2, 1));
    assert_eq!(repository.new_cards(10, None).unwrap().len(), 2);

    let mut edited = card("b", "d1", 9);
    edited.front = "new wording".to_owned();
    repository
        .sync_cards(&[card("a", "d1", 1), edited, card("c", "d2", 1)], NOW + 20)
        .unwrap();
    let back = repository.card("b").unwrap().unwrap();
    assert!(!back.orphaned);
    assert_eq!(back.front, "new wording");
    assert_eq!(back.source_line, 9);
    assert_eq!(back.tags, vec!["t1", "t2"]);
}

#[test]
fn a_review_updates_the_card_logs_both_states_and_can_be_undone() {
    let database = Database::open_in_memory().unwrap();
    let repository = Repository::new(&database);
    repository.sync_cards(&[card("a", "d1", 1)], NOW).unwrap();
    let before = repository.card("a").unwrap().unwrap();
    assert_eq!(before.memory.state, CardState::New);

    let after = Memory {
        state: CardState::Learning,
        stability: 3.173,
        difficulty: 5.2,
        due: Some(NOW + 600),
        last_review: Some(NOW),
        reps: 1,
        lapses: 0,
        step: 1,
    };
    let log = repository
        .record_review(&before, &after, Rating::Good, 4200, NOW)
        .unwrap();
    assert!(log > 0);
    assert_eq!(
        repository.new_cards_introduced(NOW - 1, NOW + 1).unwrap(),
        1
    );
    assert_eq!(repository.card("a").unwrap().unwrap().memory, after);
    assert_eq!(repository.due_cards(END_OF_DAY, None).unwrap().len(), 1);
    assert_eq!(repository.new_cards(10, None).unwrap().len(), 0);

    repository
        .sync_cards(&[card("a", "d1", 1)], NOW + 5)
        .unwrap();
    assert_eq!(repository.card("a").unwrap().unwrap().memory, after);

    repository.undo_review(log).unwrap();
    assert_eq!(repository.card("a").unwrap().unwrap().memory, before.memory);
    assert_eq!(
        repository.new_cards_introduced(NOW - 1, NOW + 1).unwrap(),
        0
    );
    assert_eq!(repository.new_cards(10, None).unwrap().len(), 1);
    assert!(matches!(
        repository.undo_review(log),
        Err(RepositoryError::MissingLog(id)) if id == log
    ));
}

#[test]
fn the_queue_is_due_cards_by_due_time_and_new_cards_in_file_order() {
    let database = Database::open_in_memory().unwrap();
    let repository = Repository::new(&database);
    let mut gap = card("gap2", "d2", 1);
    gap.kind = CardKind::Cloze;
    gap.cloze_index = 2;
    let mut first_gap = card("gap1", "d2", 1);
    first_gap.kind = CardKind::Cloze;
    first_gap.cloze_index = 1;
    repository
        .sync_cards(
            &[
                card("late", "d1", 3),
                card("early", "d1", 1),
                gap,
                first_gap,
            ],
            NOW,
        )
        .unwrap();
    let late = repository.card("late").unwrap().unwrap();
    let early = repository.card("early").unwrap().unwrap();
    repository
        .record_review(&late, &reviewed(NOW + 200), Rating::Good, 0, NOW - 1)
        .unwrap();
    repository
        .record_review(&early, &reviewed(NOW + 100), Rating::Good, 0, NOW - 1)
        .unwrap();

    let due: Vec<String> = repository
        .due_cards(END_OF_DAY, None)
        .unwrap()
        .into_iter()
        .map(|card| card.id)
        .collect();
    assert_eq!(due, vec!["early", "late"]);
    assert_eq!(repository.due_cards(NOW + 150, None).unwrap().len(), 1);
    assert_eq!(
        repository.due_cards(END_OF_DAY, Some("d2")).unwrap().len(),
        0
    );

    let fresh: Vec<String> = repository
        .new_cards(10, None)
        .unwrap()
        .into_iter()
        .map(|card| card.id)
        .collect();
    assert_eq!(fresh, vec!["gap1", "gap2"]);
    assert_eq!(repository.new_cards(1, Some("d2")).unwrap().len(), 1);
    assert_eq!(repository.new_cards(10, Some("d1")).unwrap().len(), 0);
    assert_eq!(repository.new_cards(0, None).unwrap().len(), 0);

    let counts = repository.counts(END_OF_DAY).unwrap();
    assert_eq!((counts.cards, counts.due, counts.new_cards), (4, 2, 2));
    assert_eq!(repository.due_between(NOW + 100, END_OF_DAY).unwrap(), 1);
}

#[test]
fn deck_counts_group_cards_that_are_still_in_a_file() {
    let database = Database::open_in_memory().unwrap();
    let repository = Repository::new(&database);
    repository
        .sync_cards(
            &[card("a", "d1", 1), card("b", "d1", 2), card("c", "d2", 1)],
            NOW,
        )
        .unwrap();
    let a = repository.card("a").unwrap().unwrap();
    repository
        .record_review(&a, &reviewed(NOW + 100), Rating::Good, 0, NOW)
        .unwrap();
    repository
        .sync_cards(&[card("a", "d1", 1), card("b", "d1", 2)], NOW + 1)
        .unwrap();
    let decks = repository.deck_counts(END_OF_DAY).unwrap();
    assert_eq!(decks.len(), 1);
    let d1 = &decks[0];
    assert_eq!(
        (d1.deck.as_str(), d1.cards, d1.due, d1.new_cards),
        ("d1", 2, 1, 1)
    );
}

#[test]
fn a_missing_card_is_none() {
    let database = Database::open_in_memory().unwrap();
    let repository = Repository::new(&database);
    assert!(repository.card("nope").unwrap().is_none());
}

#[test]
fn present_cards_come_in_file_order_with_their_memory() {
    let database = Database::open_in_memory().unwrap();
    let repository = Repository::new(&database);
    let mut french = card("c", "d1", 2);
    french.kind = CardKind::FrenchListen;
    repository
        .sync_cards(
            &[card("b", "d1", 9), french.clone(), card("a", "d2", 1)],
            NOW,
        )
        .unwrap();
    repository
        .sync_cards(&[card("b", "d1", 9), french], NOW + 1)
        .unwrap();
    let before = repository.card("c").unwrap().unwrap();
    assert_eq!(before.kind, CardKind::FrenchListen);
    let after = reviewed(NOW + SECONDS_PER_DAY);
    repository
        .record_review(&before, &after, Rating::Good, 0, NOW)
        .unwrap();
    let present = repository.present_cards().unwrap();
    let ids: Vec<&str> = present.iter().map(|card| card.id.as_str()).collect();
    assert_eq!(ids, vec!["c", "b"]);
    assert_eq!(present[0].memory.due, after.due);
}

#[test]
fn reviews_inside_a_window_name_their_cards_once() {
    let database = Database::open_in_memory().unwrap();
    let repository = Repository::new(&database);
    repository
        .sync_cards(
            &[card("a", "d", 1), card("b", "d", 2), card("c", "d", 3)],
            NOW,
        )
        .unwrap();
    for (id, at) in [
        ("b", NOW),
        ("a", NOW + 10),
        ("b", NOW + 20),
        ("c", NOW - 100),
    ] {
        let before = repository.card(id).unwrap().unwrap();
        repository
            .record_review(
                &before,
                &reviewed(NOW + SECONDS_PER_DAY),
                Rating::Good,
                0,
                at,
            )
            .unwrap();
    }
    assert_eq!(
        repository.reviewed_between(NOW, NOW + 3600).unwrap(),
        vec!["a", "b"]
    );
    assert_eq!(
        repository
            .reviewed_between(NOW + 21, NOW + 3600)
            .unwrap()
            .len(),
        0
    );
}
