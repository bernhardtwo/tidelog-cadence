use serde::Serialize;

use crate::dictation::{DictationError, ErrorKind, MarkedChar, Outcome, suggested_rating};
use crate::markup::{Markup, SpanKind};
use crate::note::{FrenchNote, compare_gender, french_articles, spanish_gender};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SegmentKind {
    Text,
    Silent,
    Nasal,
    Link,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Segment {
    pub text: String,
    pub kind: SegmentKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LiaisonView {
    pub sound: String,
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WordView {
    pub text: String,
    pub spans: Vec<Segment>,
    pub liaison: Option<LiaisonView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArticlesView {
    pub definite: String,
    pub indefinite: String,
    pub elided: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HintView {
    pub fragment: String,
    pub ipa: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExampleView {
    pub french: String,
    pub spanish: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NoteLine {
    pub lead: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteView {
    #[serde(rename = "type")]
    pub note_type: &'static str,
    pub french: String,
    pub spanish: String,
    pub literal: String,
    pub ipa: String,
    pub gender: &'static str,
    pub articles: Option<ArticlesView>,
    pub spanish_gender: &'static str,
    pub gender_match: &'static str,
    pub words: Vec<WordView>,
    pub syllables: Vec<String>,
    pub hints: Vec<HintView>,
    pub examples: Vec<ExampleView>,
    pub notes: Vec<NoteLine>,
    pub word_count: u32,
}

fn is_word_char(character: char) -> bool {
    !matches!(character, ' ' | '\u{a0}' | '\u{202f}' | '\t')
}

#[must_use]
pub fn words_of(markup: &Markup) -> Vec<WordView> {
    let letters: Vec<char> = markup.text.chars().collect();
    let mut kinds = vec![SegmentKind::Text; letters.len()];
    for span in &markup.spans {
        let kind = match span.kind {
            SpanKind::Text => SegmentKind::Text,
            SpanKind::Silent => SegmentKind::Silent,
            SpanKind::Nasal => SegmentKind::Nasal,
        };
        for slot in kinds.iter_mut().skip(span.start).take(span.length) {
            *slot = kind;
        }
    }
    let mut liaison_at = vec![None; letters.len()];
    for liaison in &markup.liaisons {
        if let Some(slot) = liaison_at.get_mut(liaison.letter) {
            *slot = Some(LiaisonView {
                sound: liaison.sound.clone(),
                optional: liaison.optional,
            });
            kinds[liaison.letter] = SegmentKind::Link;
        }
    }
    let mut words = Vec::new();
    let mut at = 0;
    while at < letters.len() {
        if !is_word_char(letters[at]) {
            at += 1;
            continue;
        }
        let mut word = WordView {
            text: String::new(),
            spans: Vec::new(),
            liaison: None,
        };
        while at < letters.len() && is_word_char(letters[at]) {
            match word.spans.last_mut() {
                Some(segment) if segment.kind == kinds[at] => segment.text.push(letters[at]),
                _ => word.spans.push(Segment {
                    text: letters[at].to_string(),
                    kind: kinds[at],
                }),
            }
            word.text.push(letters[at]);
            if let Some(liaison) = liaison_at[at].take() {
                word.liaison = Some(liaison);
            }
            at += 1;
        }
        words.push(word);
    }
    words
}

fn is_count_letter(character: char) -> bool {
    character.is_ascii_alphabetic() || ('\u{c0}'..='\u{24f}').contains(&character)
}

#[must_use]
pub fn word_count(french: &str) -> u32 {
    let mut count = 0;
    let mut inside = false;
    for character in french.chars() {
        let letter = is_count_letter(character);
        if letter && !inside {
            count += 1;
        }
        if letter {
            inside = true;
        } else if !matches!(character, '\'' | '\u{2019}' | '-') {
            inside = false;
        }
    }
    count
}

fn note_line(text: &str) -> NoteLine {
    match text.split_once(": ") {
        Some((lead, rest)) => NoteLine {
            lead: lead.to_owned(),
            text: rest.to_owned(),
        },
        None => NoteLine {
            lead: String::new(),
            text: text.to_owned(),
        },
    }
}

#[must_use]
pub fn note_view(note: &FrenchNote) -> NoteView {
    let markup = note.markup();
    let articles = french_articles(note);
    NoteView {
        note_type: note.note_type.name(),
        french: note.french.clone(),
        spanish: note.spanish.clone(),
        literal: note.literal.clone(),
        ipa: note.ipa.clone(),
        gender: note.gender.name(),
        articles: (!articles.definite.is_empty()).then_some(ArticlesView {
            definite: articles.definite,
            indefinite: articles.indefinite,
            elided: articles.elided,
        }),
        spanish_gender: spanish_gender(&note.spanish).name(),
        gender_match: compare_gender(note).name(),
        words: words_of(&markup),
        syllables: markup.syllables,
        hints: note
            .hints
            .iter()
            .map(|hint| HintView {
                fragment: hint.fragment.clone(),
                ipa: hint.ipa.clone(),
                text: hint.text.clone(),
            })
            .collect(),
        examples: note
            .examples
            .iter()
            .map(|example| ExampleView {
                french: example.french.clone(),
                spanish: example.spanish.clone(),
            })
            .collect(),
        notes: note.notes.iter().map(|text| note_line(text)).collect(),
        word_count: word_count(&note.french),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ErrorView {
    pub kind: ErrorKind,
    pub category: Option<&'static str>,
    pub reason: Option<&'static str>,
    pub expected: String,
    pub answered: String,
}

impl From<&DictationError> for ErrorView {
    fn from(error: &DictationError) -> Self {
        let hearing = error.kind == ErrorKind::Hearing;
        Self {
            kind: error.kind,
            category: hearing.then_some(error.category.name()),
            reason: (!hearing).then_some(error.reason.name()),
            expected: error.expected.clone(),
            answered: error.answered.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DictationView {
    pub typed: String,
    pub answer: Vec<MarkedChar>,
    pub correct: Vec<MarkedChar>,
    pub errors: Vec<ErrorView>,
    pub words: u32,
    pub heard: u32,
    pub spelled: u32,
    pub hearing_errors: u32,
    pub spelling_errors: u32,
    pub suggested: u8,
    pub ignore_punctuation: bool,
}

#[must_use]
pub fn dictation_view(typed: &str, outcome: &Outcome, ignore_punctuation: bool) -> DictationView {
    DictationView {
        typed: typed.to_owned(),
        answer: outcome.answer.clone(),
        correct: outcome.correct.clone(),
        errors: outcome.errors.iter().map(ErrorView::from).collect(),
        words: outcome.words,
        heard: outcome.words_heard,
        spelled: outcome.words_spelled,
        hearing_errors: outcome.hearing_errors,
        spelling_errors: outcome.spelling_errors,
        suggested: if typed.trim().is_empty() {
            1
        } else {
            suggested_rating(outcome)
        },
        ignore_punctuation,
    }
}
