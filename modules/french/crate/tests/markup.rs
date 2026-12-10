#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_module_french::markup::{
    Liaison, Markup, MarkupSpan, SpanKind, contains_markup, parse_markup,
};

fn parsed(text: &str, syllables: bool) -> Markup {
    parse_markup(text, syllables).unwrap()
}

fn span(kind: SpanKind, text: &str, start: usize, length: usize) -> MarkupSpan {
    MarkupSpan {
        kind,
        text: text.to_owned(),
        start,
        length,
    }
}

fn error(text: &str, syllables: bool) -> String {
    parse_markup(text, syllables).unwrap_err().to_string()
}

#[test]
fn markup_splits_a_word_into_silent_nasal_and_plain_spans() {
    let markup = parsed("bou.l{an}g[e].ri[e]", true);
    assert_eq!(markup.text, "boulangerie");
    assert_eq!(markup.syllables, vec!["bou", "lange", "rie"]);
    assert_eq!(
        markup.spans,
        vec![
            span(SpanKind::Text, "boul", 0, 4),
            span(SpanKind::Nasal, "an", 4, 2),
            span(SpanKind::Text, "g", 6, 1),
            span(SpanKind::Silent, "e", 7, 1),
            span(SpanKind::Text, "ri", 8, 2),
            span(SpanKind::Silent, "e", 10, 1),
        ]
    );
    assert_eq!(markup.liaisons.len(), 0);
}

#[test]
fn liaisons_attach_to_the_last_letter_before_the_marker() {
    let markup = parsed(
        "Les\u{203f}z {en}f{an}[ts] s{on}t\u{203f}t? {en} retar[d].",
        false,
    );
    assert_eq!(markup.text, "Les enfants sont en retard.");
    assert_eq!(
        markup.liaisons,
        vec![
            Liaison {
                letter: 2,
                sound: "z".to_owned(),
                optional: false
            },
            Liaison {
                letter: 15,
                sound: "t".to_owned(),
                optional: true
            },
        ]
    );
    assert_eq!(markup.syllables.len(), 0);
}

#[test]
fn an_underscore_stands_for_the_liaison_marker() {
    assert_eq!(
        parsed("Les_z {en}f{an}[ts]", false),
        parsed("Les\u{203f}z {en}f{an}[ts]", false)
    );
}

#[test]
fn a_dot_is_a_letter_outside_spell() {
    assert_eq!(parsed("retar[d].", false).text, "retard.");
}

#[test]
fn text_without_markup_comes_back_as_one_span() {
    let markup = parsed("On se voit demain ?", false);
    assert_eq!(markup.text, "On se voit demain ?");
    assert_eq!(markup.spans.len(), 1);
    assert_eq!(markup.spans[0].length, 19);
}

#[test]
fn positions_count_letters_not_bytes() {
    let markup = parsed("caf[é]s", false);
    assert_eq!(
        markup.spans,
        vec![
            span(SpanKind::Text, "caf", 0, 3),
            span(SpanKind::Silent, "é", 3, 1),
            span(SpanKind::Text, "s", 4, 1),
        ]
    );
}

#[test]
fn malformed_markup_is_refused_with_a_reason() {
    for (text, syllables, reason) in [
        ("retar[d", false, "not closed"),
        ("retard]", false, "unbalanced ]"),
        ("{en}f{an", false, "not closed"),
        ("f[a{n}]", false, "cannot nest"),
        ("retar[]d", false, "empty"),
        ("Le[s]\u{203f}z enfants", false, "never marked silent"),
        ("Les\u{203f} enfants", false, "needs the sound"),
        ("Les\u{203f}zenfants", false, "joins two words"),
        ("\u{203f}z les", false, "follows the letter"),
        ("[s\u{203f}z] les", false, "inside"),
        ("bou..lan", true, "between two syllables"),
        ("boulan.", true, "between two syllables"),
    ] {
        let message = error(text, syllables);
        assert!(message.contains(reason), "{text}: {message}");
    }
}

#[test]
fn markup_characters_are_spotted_on_plain_lines() {
    assert!(contains_markup("bou{l}"));
    assert!(contains_markup("les_z"));
    assert!(!contains_markup("boulangerie"));
    assert!(!contains_markup("s\u{2019}il vous pla\u{ee}t."));
}
