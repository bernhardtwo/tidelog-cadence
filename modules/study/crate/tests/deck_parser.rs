#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_module_study::card::{CardKind, card_id, normalize_text, render_cloze};
use cadence_module_study::deck_parser::{DeckParseResult, parse_deck, parse_tags, read_header};

const FRONT_MATTER: &str = "---\ndeck: test\n---\n";

fn deck(body: &str) -> DeckParseResult {
    parse_deck(&format!("{FRONT_MATTER}{body}"), "d.md")
}

fn single_error(result: &DeckParseResult) -> (usize, &str) {
    assert_eq!(result.errors.len(), 1, "{:?}", result.errors);
    (result.errors[0].line, result.errors[0].message.as_str())
}

#[test]
fn the_sample_deck_covers_every_supported_card_type() {
    let result = parse_deck(include_str!("fixtures/sample.txt"), "sample.md");

    assert_eq!(result.deck, "redes/transporte");
    assert_eq!(result.tags, vec!["stage-4", "sample"]);
    assert_eq!(result.cards.len(), 5);

    let question = &result.cards[0];
    assert_eq!(question.kind, CardKind::Question);
    assert_eq!(
        question.front,
        "¿Por qué DNS usa UDP y cuándo cambia a TCP?"
    );
    assert!(question.back.contains("UDP evita el handshake"));
    assert!(
        question
            .back
            .contains("\ny en las transferencias de zona (AXFR).")
    );
    assert_eq!(question.line, 7);
    assert!(!question.pinned_id);
    assert_eq!(question.id, card_id("redes/transporte", &question.front, 0));

    let type_in = &result.cards[1];
    assert_eq!(type_in.kind, CardKind::TypeIn);
    assert_eq!(type_in.back, "tcp.flags.syn == 1 && tcp.flags.ack == 0");

    let (gap_one, gap_two) = (&result.cards[2], &result.cards[3]);
    assert_eq!(gap_one.kind, CardKind::Cloze);
    assert_eq!((gap_one.cloze_index, gap_one.back.as_str()), (1, "3"));
    assert_eq!((gap_two.cloze_index, gap_two.back.as_str()), (2, "SYN"));
    assert_eq!(gap_one.front, gap_two.front);
    assert_ne!(gap_one.id, gap_two.id);
    assert_eq!(
        render_cloze(&gap_one.front, 1, "[...]"),
        "El handshake de TCP tiene [...] paquetes: SYN, SYN-ACK y ACK."
    );
    assert_eq!(
        render_cloze(&gap_one.front, 2, "[...]"),
        "El handshake de TCP tiene 3 paquetes: [...], SYN-ACK y ACK."
    );

    let pinned = &result.cards[4];
    assert!(pinned.pinned_id);
    assert_eq!(pinned.id, "puerto-dns");
    assert_eq!(pinned.front, "¿Qué puerto usa DNS?");

    let (line, message) = single_error(&result);
    assert_eq!(line, 21);
    assert!(message.contains("not supported"), "{message}");
    assert_eq!(result.errors[0].file, "sample.md");
}

#[test]
fn a_pinned_id_survives_an_edit_of_the_front_and_a_hashed_one_does_not() {
    let before = deck("@id: keep\nQ: first wording\nA: x\n\nQ: other\nA: y\n");
    let after = deck("@id: keep\nQ: second wording\nA: x\n\nQ: other!\nA: y\n");
    assert_eq!(before.cards.len(), 2);
    assert_eq!(after.cards.len(), 2);
    assert_eq!(before.cards[0].id, after.cards[0].id);
    assert_ne!(before.cards[1].id, after.cards[1].id);
}

#[test]
fn cloze_gaps_pin_as_slug_and_index() {
    let result = deck("@id: tcp\nC: {{a}} and {{b}}\n");
    let ids: Vec<&str> = result.cards.iter().map(|card| card.id.as_str()).collect();
    assert_eq!(ids, vec!["tcp#1", "tcp#2"]);
}

#[test]
fn the_card_id_ignores_spacing_but_keeps_letters_and_the_deck() {
    assert_eq!(
        card_id("d", "  ¿Qué  puerto\tusa   DNS? ", 0),
        card_id("d", "¿Qué puerto usa DNS?", 0)
    );
    assert_ne!(
        card_id("d", "¿Qué puerto usa DNS?", 0),
        card_id("d", "¿qué puerto usa dns?", 0)
    );
    assert_ne!(card_id("d", "x", 0), card_id("e", "x", 0));
    assert_ne!(card_id("d", "x", 1), card_id("d", "x", 2));
    assert_eq!(card_id("d", "x", 0).len(), 16);
    assert_eq!(normalize_text(" a \n b "), "a b");
}

#[test]
fn the_card_id_is_the_fnv_hash_cadence_stores() {
    assert_eq!(card_id("d", "x", 0), "cbeb3218f580d7b9");
}

#[test]
fn one_bad_card_never_breaks_the_deck() {
    let result = deck("Q: fine\nA: yes\n\nQ: no answer here\n\nT: also fine\nA: ok\n");
    let fronts: Vec<&str> = result
        .cards
        .iter()
        .map(|card| card.front.as_str())
        .collect();
    assert_eq!(fronts, vec!["fine", "also fine"]);
    let (line, message) = single_error(&result);
    assert_eq!(line, 7);
    assert!(message.contains("missing answer"));
    assert_eq!(result.errors[0].file, "d.md");
}

#[test]
fn a_cloze_without_a_gap_is_reported_with_its_line() {
    let result = deck("C: nothing hidden\n");
    assert_eq!(result.cards.len(), 0);
    let (line, message) = single_error(&result);
    assert_eq!(line, 4);
    assert!(message.contains("no {{gap}}"));
}

#[test]
fn an_empty_cloze_gap_is_reported() {
    let result = deck("C: a {{}} b\n");
    assert_eq!(result.cards.len(), 0);
    assert!(single_error(&result).1.contains("gap 1 is empty"));
}

#[test]
fn a_cloze_with_an_answer_line_is_reported() {
    let result = deck("C: a {{b}}\nA: b\n");
    assert_eq!(result.cards.len(), 0);
    assert!(single_error(&result).1.contains("takes no A:"));
}

#[test]
fn image_occlusion_cards_are_reported_once_and_skipped() {
    let result = deck("IMG: a.png\nMASK: 1,2,3,4 | label\nMASK: 5,6,7,8\n\nQ: q\nA: a\n");
    assert_eq!(result.cards.len(), 1);
    let (line, message) = single_error(&result);
    assert_eq!(line, 4);
    assert!(message.contains("not supported"));
}

#[test]
fn french_notes_are_reported_once_and_skipped() {
    let result = deck("FR: chat\nES: gato\nGENDER: m\n\nPHRASE: bonjour\nES: hola\n");
    assert_eq!(result.cards.len(), 0);
    assert_eq!(result.errors.len(), 2);
    assert_eq!(result.errors[0].line, 4);
    assert_eq!(result.errors[1].line, 8);
    assert!(result.errors[1].message.contains("not supported"));
}

#[test]
fn a_mask_on_a_question_is_reported() {
    let result = deck("Q: q\nA: a\nMASK: 1,2,3,4\n");
    assert_eq!(result.cards.len(), 0);
    let (line, message) = single_error(&result);
    assert_eq!(line, 6);
    assert!(message.contains("IMG"));
}

#[test]
fn two_fronts_in_one_card_are_reported_on_the_second() {
    let result = deck("Q: q\nT: t\nA: a\n");
    assert_eq!(result.cards.len(), 0);
    assert_eq!(single_error(&result).0, 5);
}

#[test]
fn an_answer_without_a_front_is_reported() {
    let result = deck("A: orphan answer\n");
    assert_eq!(result.cards.len(), 0);
    assert!(single_error(&result).1.contains("must start with"));
}

#[test]
fn stray_text_is_reported_and_the_next_card_still_loads() {
    let result = deck("just some text\n\nQ: q\nA: a\n");
    assert_eq!(result.cards.len(), 1);
    assert_eq!(single_error(&result).0, 4);
}

#[test]
fn a_duplicate_id_keeps_the_first_card() {
    let result = deck("Q: same\nA: 1\n\nQ: same\nA: 2\n");
    assert_eq!(result.cards.len(), 1);
    assert!(single_error(&result).1.contains("duplicate card id"));
}

#[test]
fn an_empty_pinned_id_is_reported() {
    let result = deck("@id:\nQ: q\nA: a\n");
    assert_eq!(result.cards.len(), 0);
    assert!(single_error(&result).1.contains("@id"));
}

#[test]
fn an_empty_answer_is_reported() {
    let result = deck("Q: q\nA:\n");
    assert_eq!(result.cards.len(), 0);
    assert_eq!(result.errors.len(), 1);
}

#[test]
fn a_second_answer_or_id_line_is_reported() {
    assert!(
        single_error(&deck("Q: q\nA: a\nA: b\n"))
            .1
            .contains("one A:")
    );
    assert!(
        single_error(&deck("@id: x\n@id: y\nQ: q\nA: a\n"))
            .1
            .contains("one @id:")
    );
}

#[test]
fn a_file_without_a_deck_line_falls_back_to_its_name_and_says_so() {
    let result = parse_deck("Q: q\nA: a\n", "decks/inbox.md");
    assert_eq!(result.deck, "inbox");
    assert_eq!(result.cards.len(), 1);
    let (line, message) = single_error(&result);
    assert_eq!(line, 1);
    assert!(message.contains("no deck"));

    let unclosed = parse_deck("---\ndeck: x\nQ: q\nA: a\n", "x.md");
    assert!(unclosed.errors[0].message.contains("not closed"));
}

#[test]
fn front_matter_lines_without_a_colon_are_reported() {
    let result = parse_deck("---\ndeck: x\noops\n---\nQ: q\nA: a\n", "x.md");
    assert_eq!(result.deck, "x");
    assert_eq!(single_error(&result).0, 3);
}

#[test]
fn headings_windows_line_endings_and_a_byte_order_mark_are_tolerated() {
    let text = "\u{feff}---\r\ndeck: t\r\n---\r\n# Heading\r\n\r\nQ: q\r\nA: a\r\n";
    let result = parse_deck(text, "t.md");
    assert_eq!(result.errors.len(), 0);
    assert_eq!(result.cards.len(), 1);
    assert_eq!(result.cards[0].front, "q");
    assert_eq!(result.cards[0].back, "a");
}

#[test]
fn continuation_lines_join_the_front_of_a_cloze_and_unknown_prefixes_are_text() {
    let result = deck("C: first line {{x}}\nsecond line\n\nQ: q\nA: Note: this stays\nNext: too\n");
    assert_eq!(result.errors.len(), 0);
    assert_eq!(result.cards.len(), 2);
    assert_eq!(result.cards[0].front, "first line {{x}}\nsecond line");
    assert_eq!(result.cards[1].back, "Note: this stays\nNext: too");
}

#[test]
fn the_header_gives_deck_tags_and_numbered_body_lines() {
    let header = read_header(
        "\u{feff}---\r\ndeck: fr\r\ntags: [a, b]\r\n---\r\nFR: chat\r\nES: el gato\r\n",
        "fr.md",
    );
    assert_eq!(header.deck, "fr");
    assert_eq!(header.tags, vec!["a", "b"]);
    assert_eq!(header.errors.len(), 0);
    let lines: Vec<(usize, &str)> = header
        .body
        .iter()
        .map(|line| (line.number, line.text.as_str()))
        .collect();
    assert_eq!(lines, vec![(5, "FR: chat"), (6, "ES: el gato"), (7, "")]);

    let bare = read_header("FR: chat\n", "decks/words.md");
    assert_eq!(bare.deck, "words");
    assert_eq!(bare.errors.len(), 1);
    assert_eq!(bare.body[0].number, 1);
}

#[test]
fn tags_read_with_or_without_brackets() {
    assert_eq!(parse_tags("[read, listen]"), vec!["read", "listen"]);
    assert_eq!(parse_tags(" read ,shadow "), vec!["read", "shadow"]);
    assert_eq!(parse_tags("[]").len(), 0);
}

#[test]
fn french_kinds_have_the_names_cadence_stores() {
    for (kind, name) in [
        (CardKind::FrenchRead, "fr-read"),
        (CardKind::FrenchListen, "fr-listen"),
        (CardKind::FrenchShadow, "fr-shadow"),
    ] {
        assert_eq!(kind.name(), name);
        assert_eq!(CardKind::parse(name), Some(kind));
    }
}
