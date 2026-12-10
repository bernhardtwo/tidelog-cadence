#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_module_french::dictation::{
    DiffMark, ErrorKind, HOMOPHONES, HearingCategory, MarkedChar, Outcome, SpellingReason,
    compare_dictation, suggested_rating,
};
use cadence_module_french::markup::parse_markup;
use cadence_module_french::text::{
    base_letter, compose_french, is_apostrophe, is_punctuation, lower_letter,
};

const TWO_CHILDREN: &str = "Ils\u{203f}z {on}[t] deux\u{203f}z {en}f{an}[ts].";
const LATE_CHILDREN: &str = "Les\u{203f}z {en}f{an}[ts] s{on}t\u{203f}t? {en} retar[d].";
const COFFEE: &str = "Je voudrai[s] {un} caf\u{e9}.";

fn check_with(markup: &str, syllables: bool, answer: &str, ignore: bool) -> Outcome {
    compare_dictation(&parse_markup(markup, syllables).unwrap(), answer, ignore)
}

fn check(markup: &str, answer: &str) -> Outcome {
    check_with(markup, false, answer, true)
}

fn render(chars: &[MarkedChar]) -> String {
    chars
        .iter()
        .map(|marked| match marked.mark {
            DiffMark::Equal => marked.text.clone(),
            DiffMark::Extra => format!("[{}]", marked.text),
            DiffMark::Missing => format!("{{{}}}", marked.text),
        })
        .collect()
}

#[test]
fn a_liaison_heard_as_a_word_and_a_silent_plural() {
    let result = check(TWO_CHILDREN, "Ils sont deux enfant");
    assert_eq!(render(&result.answer), "Ils [s]ont deux enfant");
    assert_eq!(render(&result.correct), "Ils ont deux enfant{s}.");
    assert_eq!(result.errors.len(), 2);

    let heard = &result.errors[0];
    assert_eq!(heard.kind, ErrorKind::Hearing);
    assert_eq!(heard.category, HearingCategory::Liaison);
    assert_eq!(heard.expected, "Ils ont");
    assert_eq!(heard.answered, "Ils sont");

    let spelled = &result.errors[1];
    assert_eq!(spelled.kind, ErrorKind::Spelling);
    assert_eq!(spelled.reason, SpellingReason::Silent);
    assert_eq!(spelled.expected, "enfants");
    assert_eq!(spelled.answered, "enfant");

    assert_eq!(result.words, 4);
    assert_eq!(result.words_heard, 3);
    assert_eq!(result.words_spelled, 3);
    assert_eq!(result.hearing_errors, 1);
    assert_eq!(result.spelling_errors, 1);
    assert_eq!(suggested_rating(&result), 2);
}

#[test]
fn an_exact_answer_has_no_error_and_suggests_good() {
    let result = check(TWO_CHILDREN, "ils ont deux enfants");
    assert_eq!(result.errors.len(), 0);
    assert_eq!(result.words_heard, 4);
    assert_eq!(suggested_rating(&result), 3);
    assert_eq!(render(&result.answer), "ils ont deux enfants");
}

#[test]
fn a_consonant_dropped_at_a_liaison_boundary_is_a_liaison_error() {
    let result = check(LATE_CHILDREN, "Les enfants son en retard");
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.errors[0].kind, ErrorKind::Hearing);
    assert_eq!(result.errors[0].category, HearingCategory::Liaison);
    assert_eq!(render(&result.correct), "Les enfants son{t} en retard.");
}

#[test]
fn a_consonant_added_at_the_edge_of_a_word_counts_as_liaison() {
    let result = check(COFFEE, "je voudrais zun caf\u{e9}");
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.errors[0].category, HearingCategory::Liaison);
}

#[test]
fn a_nasal_vowel_heard_wrong_is_a_nasal_error() {
    let word = check_with("bou.l{an}g[e].ri[e]", true, "boulongerie", true);
    assert_eq!(word.errors.len(), 1);
    assert_eq!(word.errors[0].kind, ErrorKind::Hearing);
    assert_eq!(word.errors[0].category, HearingCategory::Nasal);

    let phrase = check("On se voi[t] dem{ain} ?", "on se voit demin");
    assert_eq!(phrase.errors.len(), 1);
    assert_eq!(phrase.errors[0].category, HearingCategory::Nasal);
}

#[test]
fn u_against_ou_and_a_dropped_schwa() {
    let vowel = check(COFFEE, "je vudrais un caf\u{e9}");
    assert_eq!(vowel.errors.len(), 1);
    assert_eq!(vowel.errors[0].category, HearingCategory::UOu);

    let schwa = check(COFFEE, "j voudrais un caf\u{e9}");
    assert_eq!(schwa.errors.len(), 1);
    assert_eq!(schwa.errors[0].category, HearingCategory::Schwa);
}

#[test]
fn letters_marked_silent_are_spelling_never_hearing() {
    let result = check(LATE_CHILDREN, "les enfant sont en retar");
    assert_eq!(result.errors.len(), 2);
    for error in &result.errors {
        assert_eq!(error.kind, ErrorKind::Spelling);
        assert_eq!(error.reason, SpellingReason::Silent);
    }
    assert_eq!(suggested_rating(&result), 3);
}

#[test]
fn diacritics_alone_are_spelling() {
    let result = check(COFFEE, "je voudrais un cafe");
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.errors[0].kind, ErrorKind::Spelling);
    assert_eq!(result.errors[0].reason, SpellingReason::Diacritics);
    assert_eq!(render(&result.correct), "Je voudrais un caf{\u{e9}}.");
    assert_eq!(render(&result.answer), "je voudrais un caf[e]");
}

#[test]
fn the_typographic_apostrophe_matches_and_a_missing_one_is_spelling() {
    let please = "s\u{2019}il vous pla\u{ee}[t].";
    assert_eq!(check(please, "s'il vous pla\u{ee}t").errors.len(), 0);
    assert_eq!(check(please, "s\u{2019}il vous pla\u{ee}t").errors.len(), 0);

    let glued = check(please, "sil vous pla\u{ee}t");
    assert_eq!(glued.errors.len(), 1);
    assert_eq!(glued.errors[0].kind, ErrorKind::Spelling);
    assert_eq!(glued.errors[0].reason, SpellingReason::Apostrophe);

    let spaced = check(please, "s il vous pla\u{ee}t");
    assert_eq!(spaced.errors.len(), 1);
    assert_eq!(spaced.errors[0].kind, ErrorKind::Spelling);
    assert_eq!(spaced.errors[0].reason, SpellingReason::Apostrophe);
    assert_eq!(spaced.words_heard, 3);
}

#[test]
fn homophones_from_the_table_are_spelling() {
    let result = check(
        "Il va \u{e0} Paris et elle est l\u{e0}.",
        "il va a paris est elle et l\u{e0}",
    );
    assert_eq!(result.errors.len(), 3);
    for error in &result.errors {
        assert_eq!(error.kind, ErrorKind::Spelling);
        assert_eq!(error.reason, SpellingReason::Homophone);
    }
    assert_eq!(HOMOPHONES.len(), 6);
}

#[test]
fn punctuation_and_case_count_only_when_the_setting_says_so() {
    let ignored = check_with(LATE_CHILDREN, false, "les enfants sont en retard", true);
    assert_eq!(ignored.errors.len(), 0);

    let counted = check_with(LATE_CHILDREN, false, "les enfants sont en retard", false);
    assert_eq!(counted.errors.len(), 2);
    for error in &counted.errors {
        assert_eq!(error.kind, ErrorKind::Spelling);
        assert_eq!(error.reason, SpellingReason::CaseOrPunctuation);
    }
    assert_eq!(counted.hearing_errors, 0);
}

#[test]
fn an_empty_answer_misses_every_word_and_suggests_again() {
    let result = check(TWO_CHILDREN, "");
    assert_eq!(result.errors.len(), 4);
    assert_eq!(result.hearing_errors, 4);
    assert_eq!(result.words_heard, 0);
    assert_eq!(
        render(&result.correct),
        "{I}{l}{s} {o}{n}{t} {d}{e}{u}{x} {e}{n}{f}{a}{n}{t}{s}."
    );
    assert_eq!(result.answer.len(), 0);
    assert_eq!(suggested_rating(&result), 1);
}

#[test]
fn an_extra_word_and_a_missing_word_are_hearing_errors() {
    let extra = check(TWO_CHILDREN, "ils ont deux petits enfants");
    assert_eq!(extra.errors.len(), 1);
    assert_eq!(extra.errors[0].kind, ErrorKind::Hearing);
    assert_eq!(extra.errors[0].answered, "petits");
    assert_eq!(extra.errors[0].expected, "");
    assert_eq!(
        render(&extra.answer),
        "ils ont deux [p][e][t][i][t][s] enfants"
    );
    assert_eq!(extra.words_heard, 4);

    let missing = check(TWO_CHILDREN, "ils ont enfants");
    assert_eq!(missing.errors.len(), 1);
    assert_eq!(missing.errors[0].kind, ErrorKind::Hearing);
    assert_eq!(missing.errors[0].expected, "deux");
    assert_eq!(missing.errors[0].answered, "");
    assert_eq!(missing.words_heard, 3);
    assert_eq!(suggested_rating(&missing), 2);
}

#[test]
fn two_hearing_errors_suggest_again() {
    let result = check(TWO_CHILDREN, "il son de enfants");
    assert!(result.hearing_errors >= 2);
    assert_eq!(suggested_rating(&result), 1);
}

#[test]
fn decomposed_accents_are_composed_before_comparing() {
    let result = check(COFFEE, "je voudrais un cafe\u{301}");
    assert_eq!(result.errors.len(), 0);
    assert_eq!(render(&result.answer), "je voudrais un caf\u{e9}");
}

#[test]
fn categories_and_reasons_have_stable_names() {
    assert_eq!(HearingCategory::UOu.name(), "u_ou");
    assert_eq!(HearingCategory::Liaison.name(), "liaison");
    assert_eq!(SpellingReason::CaseOrPunctuation.name(), "case");
    assert_eq!(SpellingReason::Silent.name(), "silent");
}

#[test]
fn french_folding_helpers() {
    assert_eq!(lower_letter('\u{c9}'), '\u{e9}');
    assert_eq!(lower_letter('\u{152}'), '\u{153}');
    assert_eq!(lower_letter('\u{178}'), '\u{ff}');
    assert_eq!(base_letter('\u{ea}'), 'e');
    assert_eq!(base_letter('\u{e7}'), 'c');
    assert!(is_punctuation('?'));
    assert!(!is_punctuation('\''));
    assert!(is_apostrophe('\u{2019}'));
    let input: Vec<char> = "cafe\u{301} ou\u{300}".chars().collect();
    let composed = compose_french(&input);
    assert_eq!(
        composed.text.iter().collect::<String>(),
        "caf\u{e9} o\u{f9}"
    );
    assert_eq!(composed.origin, vec![0, 1, 2, 3, 5, 6, 7]);
}
