#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_module_french::deck::{FrenchDeck, ParsedCard, french_card_id, parse_french_deck};
use cadence_module_french::note::{CardKind, Example, Gender, Hint, NoteType};
use cadence_module_study::card::{ParseError, fnv1a64};

const FIXTURE: &str = include_str!("fixtures/french.txt");
const FRONT_MATTER: &str = "---\ndeck: fr\n---\n";

fn parse(body: &str) -> FrenchDeck {
    parse_french_deck(&format!("{FRONT_MATTER}{body}"), "fr.md")
}

fn only_error(body: &str) -> ParseError {
    let result = parse(body);
    assert_eq!(result.cards.len(), 0, "{body}");
    assert_eq!(result.errors.len(), 1, "{:?}", result.errors);
    result.errors[0].clone()
}

fn find<'a>(deck: &'a FrenchDeck, front: &str, kind: CardKind) -> Option<&'a ParsedCard> {
    deck.cards
        .iter()
        .find(|card| card.note.french == front && card.kind == kind)
}

#[test]
fn the_fixture_parses_into_one_card_per_note_and_kind() {
    let result = parse_french_deck(FIXTURE, "french.md");
    assert_eq!(result.errors.len(), 0, "{:?}", result.errors);
    assert_eq!(result.deck, "french");
    assert_eq!(result.tags, vec!["fr"]);
    assert_eq!(result.cards.len(), 11);

    let word = find(&result, "boulangerie", CardKind::Read).unwrap();
    let note = &word.note;
    assert_eq!(word.id, "boulangerie#read");
    assert!(word.pinned_id);
    assert_eq!(note.spanish, "la panader\u{ed}a");
    assert_eq!(word.line, 8);
    assert_eq!(note.note_type, NoteType::Vocabulary);
    assert_eq!(note.gender, Gender::Feminine);
    assert_eq!(note.ipa, "bu.l\u{251}\u{303}\u{292}.\u{281}i");
    assert_eq!(note.markup, "bou.l{an}g[e].ri[e]");
    assert_eq!(note.hints.len(), 4);
    assert_eq!(
        note.hints[1],
        Hint {
            fragment: "lan".to_owned(),
            ipa: "\u{251}\u{303}".to_owned(),
            text: "Nasal: di \u{ab}a\u{bb} con la boca abierta y deja salir aire por la nariz. \
                   La n no se pronuncia."
                .to_owned(),
        }
    );
    assert_eq!(
        note.examples,
        vec![Example {
            french: "Je vais \u{e0} la boulangerie.".to_owned(),
            spanish: "Voy a la panader\u{ed}a.".to_owned(),
        }]
    );
    assert_eq!(note.audio, "audio/boulangerie.ogg");
    assert_eq!(note.source, "Lingua Libre");
    assert_eq!(note.kinds, vec![CardKind::Read]);

    let threshold = find(&result, "seuil", CardKind::Read).unwrap();
    assert_eq!(threshold.note.audio, "");
    assert!(!threshold.pinned_id);
    assert_eq!(
        threshold.id,
        french_card_id("french", "seuil", CardKind::Read)
    );

    let late = "Les enfants sont en retard.";
    for kind in [CardKind::Read, CardKind::Listen, CardKind::Shadow] {
        let card = find(&result, late, kind).unwrap();
        assert_eq!(card.note.note_type, NoteType::Phrase);
        assert_eq!(card.note.literal, "los ni\u{f1}os est\u{e1}n en retraso");
        assert_eq!(card.note.notes.len(), 3);
        assert_eq!(
            card.note.markup,
            "Les\u{203f}z {en}f{an}[ts] s{on}t\u{203f}t? {en} retar[d]."
        );
    }
    let coffee = "Je voudrais un caf\u{e9}, s\u{2019}il vous pla\u{ee}t.";
    assert!(find(&result, coffee, CardKind::Shadow).is_some());
    assert!(find(&result, coffee, CardKind::Listen).is_none());
    assert!(find(&result, "On se voit demain\u{a0}?", CardKind::Listen).is_some());
}

#[test]
fn the_card_id_is_the_fnv_hash_of_deck_text_and_kind() {
    assert_eq!(
        french_card_id("fr", "  Bonjour.", CardKind::Read),
        format!("{:016x}", fnv1a64("fr\nBonjour.\n@read"))
    );
}

#[test]
fn default_kinds_are_read_for_words_and_read_and_listen_for_phrases() {
    let word = parse("FR: chat\nES: el gato\nGENDER: m\n");
    assert_eq!(word.errors.len(), 0);
    assert_eq!(word.cards.len(), 1);
    assert_eq!(word.cards[0].kind, CardKind::Read);

    let phrase = parse("PHRASE: Bonjour.\nES: Buenos d\u{ed}as.\n");
    assert_eq!(phrase.errors.len(), 0);
    let kinds: Vec<CardKind> = phrase.cards.iter().map(|card| card.kind).collect();
    assert_eq!(kinds, vec![CardKind::Read, CardKind::Listen]);
}

#[test]
fn card_ids_ignore_the_markup_and_depend_on_the_kind() {
    let plain = parse("PHRASE: Les enfants sont en retard.\nES: x\nCARDS: read, listen\n");
    let marked = parse(
        "PHRASE: Les\u{203f}z {en}f{an}[ts] s{on}t\u{203f}t? {en} retar[d].\nES: y\nCARDS: read, listen\n",
    );
    let fixed =
        parse("PHRASE: Les_z {en}f{an}[ts] s{on}t_t {en} retar[d].\nES: y\nCARDS: listen, read\n");
    assert_eq!(plain.cards.len(), 2);
    assert_eq!(plain.cards[0].id, marked.cards[0].id);
    assert_eq!(plain.cards[1].id, marked.cards[1].id);
    assert_eq!(fixed.cards[1].id, plain.cards[0].id);
    assert_eq!(fixed.cards[0].id, plain.cards[1].id);
    assert_ne!(plain.cards[0].id, plain.cards[1].id);
    assert_eq!(
        plain.cards[0].id,
        french_card_id("fr", "Les enfants sont en retard.", CardKind::Read)
    );

    let word = parse("FR: boulangerie\nES: la panader\u{ed}a\nGENDER: f\n");
    let spelled =
        parse("FR: boulangerie\nES: la panader\u{ed}a\nGENDER: f\nSPELL: bou.l{an}g[e].ri[e]\n");
    assert_eq!(word.cards[0].id, spelled.cards[0].id);

    let pinned = parse("@id: tard\nPHRASE: Il est tard.\nES: Es tarde.\nCARDS: read, shadow\n");
    let ids: Vec<&str> = pinned.cards.iter().map(|card| card.id.as_str()).collect();
    assert_eq!(ids, vec!["tard#read", "tard#shadow"]);
}

#[test]
fn continuation_lines_extend_note_hint_and_lit() {
    let result = parse(
        "PHRASE: Il est tard.\nES: Es tarde.\nNOTE: est: la s no suena,\nni la t.\nLIT: es\ntarde\n",
    );
    assert_eq!(result.errors.len(), 0);
    assert_eq!(
        result.cards[0].note.notes,
        vec!["est: la s no suena, ni la t."]
    );
    assert_eq!(result.cards[0].note.literal, "es tarde");
}

#[test]
fn study_cards_are_left_to_the_study_module() {
    let result = parse(
        "Q: What does NOTE mean?\nA: A remark.\nNOTE: part of the answer\n\nFR: chat\nES: el gato\nGENDER: m\n",
    );
    assert_eq!(result.cards.len(), 1);
    assert_eq!(result.cards[0].note.french, "chat");
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.errors[0].line, 4);
    assert!(result.errors[0].message.contains("Study module"));
}

const PROBLEMS: [(&str, usize, &str); 24] = [
    ("FR: chat\nES: el gato\n", 4, "missing GENDER:"),
    ("FR: chat\nES: el gato\nGENDER: n\n", 6, "m, f or mf"),
    (
        "PHRASE: Les {en}f{an[ts].\nES: Los ni\u{f1}os.\n",
        4,
        "PHRASE:",
    ),
    (
        "FR: boulangerie\nES: la panader\u{ed}a\nGENDER: f\nSPELL: bou l{an}g[e]ri[e]\n",
        7,
        "changes the letters",
    ),
    (
        "PHRASE: Le[s]_z enfants.\nES: Los ni\u{f1}os.\n",
        4,
        "never marked silent",
    ),
    (
        "FR: boul{an}gerie\nES: la panader\u{ed}a\nGENDER: f\n",
        4,
        "SPELL:",
    ),
    (
        "PHRASE: Bonjour.\nES: Hola.\nCARDS: read, speak\n",
        6,
        "unknown kind \"speak\"",
    ),
    (
        "PHRASE: Bonjour.\nES: Hola.\nIPA: b\u{254}\u{303}.\u{292}uR\n",
        6,
        "U+0052",
    ),
    (
        "PHRASE: Bonjour.\nES: Hola.\nNOTES: typo\n",
        6,
        "unknown field NOTES:",
    ),
    (
        "PHRASE: Bonjour.\nES: Hola.\nES: Buenos d\u{ed}as.\n",
        6,
        "one ES:",
    ),
    (
        "PHRASE: Bonjour.\nES: Hola.\nSPELL: bonjour\n",
        6,
        "only belongs to an FR: note",
    ),
    (
        "PHRASE: Bonjour.\nES: Hola.\nAUDIO: C:/audio/bonjour.ogg\n",
        6,
        "relative",
    ),
    (
        "PHRASE: Bonjour.\nES: Hola.\nsomething\n",
        6,
        "starts with a field",
    ),
    ("@id: x\nES: Hola.\n", 5, "FR: or PHRASE:"),
    (
        "@id: x\n@id: y\nPHRASE: Bonjour.\nES: Hola.\n",
        5,
        "one @id:",
    ),
    (
        "@id:\nPHRASE: Bonjour.\nES: Hola.\n",
        5,
        "@id: needs a slug",
    ),
    (
        "PHRASE: Bonjour.\nES: Hola.\nPHRASE: Salut.\n",
        6,
        "one FR: or PHRASE:",
    ),
    (
        "PHRASE: Bonjour.\nES: Hola.\nCARDS: []\n",
        6,
        "at least one",
    ),
    ("PHRASE: Bonjour.\nES: Hola.\nNOTE:\n", 6, "NOTE: is empty"),
    (
        "PHRASE: Bonjour.\nES: Hola.\nART: le / un\n",
        6,
        "ART: only",
    ),
    (
        "PHRASE: Bonjour.\nES: Hola.\nGENDER: m\n",
        6,
        "GENDER: only",
    ),
    ("FR: chat\nES: el gato\nGENDER: m\nART:\n", 7, "ART: needs"),
    ("PHRASE: Bonjour.\nES: Hola.\nAUDIO:\n", 6, "AUDIO: needs"),
    ("FR:\nES: el gato\nGENDER: m\n", 4, "FR: is empty"),
];

#[test]
fn french_notes_report_their_problems_with_the_line() {
    let error = only_error("FR: chat\nGENDER: m\n");
    assert_eq!((error.line, error.file.as_str()), (4, "fr.md"));
    assert!(error.message.contains("missing ES:"));

    for (body, line, reason) in PROBLEMS {
        let error = only_error(body);
        assert_eq!(error.line, line, "{body}");
        assert!(error.message.contains(reason), "{body}: {}", error.message);
    }
}

#[test]
fn ipa_in_slashes_and_articles_given_by_hand_are_read() {
    let result = parse("PHRASE: Bonjour.\nES: Hola.\nIPA: /b\u{254}\u{303}.\u{292}u\u{281}/\n");
    assert_eq!(result.errors.len(), 0);
    assert_eq!(result.cards[0].note.ipa, "b\u{254}\u{303}.\u{292}u\u{281}");

    let hero = parse("FR: h\u{e9}ros\nES: el h\u{e9}roe\nGENDER: m\nART: le / un\n");
    assert_eq!(hero.errors.len(), 0);
    assert_eq!(hero.cards[0].note.article_override, "le / un");
}

#[test]
fn a_malformed_hint_and_example_are_both_reported() {
    let result = parse("PHRASE: Bonjour.\nES: Hola.\nHINT: bon\nEX: Bonjour !\n");
    assert_eq!(result.cards.len(), 0);
    let lines: Vec<(usize, bool)> = result
        .errors
        .iter()
        .map(|error| (error.line, error.message.contains(':')))
        .collect();
    assert_eq!(lines, vec![(6, true), (7, true)]);
    assert!(result.errors[0].message.contains("HINT:"));
    assert!(result.errors[1].message.contains("EX:"));
}

#[test]
fn a_broken_note_does_not_stop_the_rest_of_the_file() {
    let result = parse("FR: chat\nGENDER: m\n\nFR: chien\nES: el perro\nGENDER: m\n");
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.cards.len(), 1);
    assert_eq!(result.cards[0].note.french, "chien");
}

#[test]
fn a_duplicate_note_keeps_the_first() {
    let result = parse("FR: chat\nES: el gato\nGENDER: m\n\nFR: chat\nES: gato\nGENDER: m\n");
    assert_eq!(result.cards.len(), 1);
    assert_eq!(result.errors.len(), 1);
    assert!(result.errors[0].message.contains("duplicate card id"));
}
