#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::collections::{BTreeMap, BTreeSet};

use cadence_module_french::note::{CardKind, FrenchNote, NoteType};
use cadence_module_french::session::{
    Mode, Plan, SessionCard, SessionInput, build_session, estimate_minutes, note_exercises,
};

const END_OF_TODAY: i64 = 1_000_000;

fn card(id: &str, note: &str, kind: CardKind, due: Option<i64>) -> SessionCard {
    SessionCard {
        id: id.to_owned(),
        note: note.to_owned(),
        kind,
        note_type: NoteType::Phrase,
        is_new: due.is_none(),
        due,
        playable: true,
        order: 0,
    }
}

fn with(mut card: SessionCard, playable: bool, order: usize) -> SessionCard {
    card.playable = playable;
    card.order = order;
    card
}

fn word(mut card: SessionCard) -> SessionCard {
    card.note_type = NoteType::Vocabulary;
    card
}

fn input(cards: Vec<SessionCard>, new_cards_left: u32) -> SessionInput {
    SessionInput {
        cards,
        end_of_today: END_OF_TODAY,
        new_cards_left,
        seen_today: BTreeMap::new(),
    }
}

fn ids(plan: &Plan) -> Vec<&str> {
    plan.items.iter().map(|item| item.id.as_str()).collect()
}

fn seen(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|id| (*id).to_owned()).collect()
}

#[test]
fn a_full_session_takes_due_cards_by_due_time_then_new_ones_up_to_the_limit() {
    let plan = build_session(
        Mode::Full,
        &input(
            vec![
                card("a#read", "a", CardKind::Read, Some(END_OF_TODAY - 10)),
                card("b#read", "b", CardKind::Read, Some(END_OF_TODAY - 50)),
                card("c#read", "c", CardKind::Read, Some(END_OF_TODAY + 5)),
                with(card("d#read", "d", CardKind::Read, None), true, 3),
                with(card("e#read", "e", CardKind::Read, None), true, 1),
                with(card("f#read", "f", CardKind::Read, None), true, 2),
            ],
            2,
        ),
    );
    assert_eq!(ids(&plan), vec!["b#read", "a#read", "e#read", "f#read"]);
    assert_eq!((plan.due, plan.fresh, plan.practice), (2, 2, 0));
    assert!(plan.items.iter().all(|item| !item.practice));
}

fn siblings() -> SessionInput {
    input(
        vec![
            card("p#read", "p", CardKind::Read, Some(END_OF_TODAY - 100)),
            card("p#listen", "p", CardKind::Listen, Some(END_OF_TODAY - 200)),
            with(card("p#shadow", "p", CardKind::Shadow, None), true, 1),
            with(card("q#read", "q", CardKind::Read, None), true, 2),
            with(card("q#listen", "q", CardKind::Listen, None), true, 3),
        ],
        10,
    )
}

#[test]
fn siblings_of_one_note_never_share_a_day() {
    let plan = build_session(Mode::Full, &siblings());
    assert_eq!(ids(&plan), vec!["p#listen", "q#read"]);
    assert_eq!(plan.buried, 3);
}

#[test]
fn a_note_reviewed_today_keeps_its_other_kinds_for_tomorrow() {
    let mut input = siblings();
    input.seen_today.insert("p".to_owned(), seen(&["p#read"]));
    input.seen_today.insert("q".to_owned(), seen(&["q#other"]));
    let plan = build_session(Mode::Full, &input);
    assert_eq!(ids(&plan), vec!["p#read"]);
}

#[test]
fn cards_that_cannot_play_are_skipped_and_counted() {
    let plan = build_session(
        Mode::Full,
        &input(
            vec![
                with(
                    card("a#listen", "a", CardKind::Listen, Some(END_OF_TODAY - 1)),
                    false,
                    0,
                ),
                card("b#read", "b", CardKind::Read, Some(END_OF_TODAY - 1)),
                with(card("c#shadow", "c", CardKind::Shadow, None), false, 1),
                with(card("d#listen", "d", CardKind::Listen, None), true, 2),
            ],
            10,
        ),
    );
    assert_eq!(ids(&plan), vec!["b#read", "d#listen"]);
    assert_eq!(plan.unplayable, 2);
}

#[test]
fn listen_mode_takes_listen_cards_then_every_playable_note_as_practice() {
    let mut input = input(
        vec![
            word(card("w#read", "w", CardKind::Read, Some(END_OF_TODAY - 1))),
            with(
                card("x#read", "x", CardKind::Read, Some(END_OF_TODAY + 99)),
                true,
                1,
            ),
            with(
                card("x#listen", "x", CardKind::Listen, Some(END_OF_TODAY - 5)),
                true,
                1,
            ),
            with(card("y#read", "y", CardKind::Read, None), true, 2),
            with(card("y#listen", "y", CardKind::Listen, None), true, 2),
            with(
                card("z#read", "z", CardKind::Read, Some(END_OF_TODAY + 99)),
                false,
                3,
            ),
            with(
                card("v#listen", "v", CardKind::Listen, Some(END_OF_TODAY + 50)),
                true,
                4,
            ),
        ],
        10,
    );
    input.seen_today.insert("v".to_owned(), seen(&["v#read"]));
    let plan = build_session(Mode::Listen, &input);
    assert_eq!(
        ids(&plan),
        vec!["x#listen", "y#listen", "w#read", "v#listen"]
    );
    assert_eq!(
        (plan.due, plan.fresh, plan.practice, plan.unplayable),
        (1, 1, 2, 1)
    );
    let practiced = &plan.items[2];
    assert!(practiced.practice);
    assert_eq!(practiced.kind, CardKind::Listen);
    assert_eq!(practiced.note, "w");
    assert!(plan.items[3].practice);
}

#[test]
fn a_sibling_buried_anyway_is_not_counted_as_unplayable() {
    let plan = build_session(
        Mode::Full,
        &input(
            vec![
                with(card("n#read", "n", CardKind::Read, None), true, 1),
                with(card("n#listen", "n", CardKind::Listen, None), false, 2),
                with(card("m#listen", "m", CardKind::Listen, None), false, 3),
            ],
            10,
        ),
    );
    assert_eq!(ids(&plan), vec!["n#read"]);
    assert_eq!((plan.buried, plan.unplayable), (1, 1));
}

#[test]
fn which_notes_exercise_a_sound() {
    let late = FrenchNote {
        note_type: NoteType::Phrase,
        french: "Les enfants sont en retard.".to_owned(),
        markup: "Les\u{203f}z {en}f{an}[ts] s{on}t\u{203f}t? {en} retar[d].".to_owned(),
        ipa: "le.z\u{203f}\u{251}\u{303}.f\u{251}\u{303} s\u{254}\u{303}.(t\u{203f})\u{251}\u{303} \u{281}\u{259}.ta\u{281}".to_owned(),
        ..FrenchNote::default()
    };
    assert!(note_exercises(&late, "liaison"));
    assert!(note_exercises(&late, "nasal"));
    assert!(note_exercises(&late, "schwa"));
    assert!(!note_exercises(&late, "u_ou"));
    assert!(note_exercises(&late, "other"));

    let mut word = FrenchNote {
        note_type: NoteType::Vocabulary,
        french: "seuil".to_owned(),
        ipa: "l\u{259} s\u{153}j".to_owned(),
        ..FrenchNote::default()
    };
    assert!(!note_exercises(&word, "liaison"));
    assert!(!note_exercises(&word, "nasal"));
    assert!(!note_exercises(&word, "u_ou"));
    assert!(note_exercises(&word, "schwa"));
    "vous".clone_into(&mut word.french);
    assert!(note_exercises(&word, "u_ou"));
    "tu".clone_into(&mut word.french);
    assert!(note_exercises(&word, "u_ou"));
    "quelque".clone_into(&mut word.french);
    assert!(!note_exercises(&word, "u_ou"));
    assert!(!note_exercises(&word, "tones"));
}

#[test]
fn minutes_for_today_at_thirty_seconds_a_card() {
    assert_eq!(estimate_minutes(0), 0);
    assert_eq!(estimate_minutes(1), 1);
    assert_eq!(estimate_minutes(37), 19);
    assert_eq!(estimate_minutes(10), 5);
}
