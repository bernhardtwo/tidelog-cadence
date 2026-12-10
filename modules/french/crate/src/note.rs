use cadence_module_study::card::CardKind as StoredKind;

use crate::markup::{Markup, parse_markup, plain_markup};

const ELIDING: &str = "aeiouyh\u{e0}\u{e2}\u{e4}\u{e6}\u{e9}\u{e8}\u{ea}\u{eb}\u{ee}\u{ef}\u{f4}\u{f6}\u{153}\u{f9}\u{fb}\u{fc}\u{ff}\
                       AEIOUYH\u{c0}\u{c2}\u{c4}\u{c6}\u{c9}\u{c8}\u{ca}\u{cb}\u{ce}\u{cf}\u{d4}\u{d6}\u{152}\u{d9}\u{db}\u{dc}\u{178}";
const ELIDED: &str = "l\u{2019}";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoteType {
    #[default]
    Vocabulary,
    Phrase,
}

impl NoteType {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Vocabulary => "word",
            Self::Phrase => "phrase",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gender {
    #[default]
    None,
    Masculine,
    Feminine,
    Both,
}

impl Gender {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Masculine => "m",
            Self::Feminine => "f",
            Self::Both => "mf",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardKind {
    Read,
    Listen,
    Shadow,
}

impl CardKind {
    pub const ALL: [Self; 3] = [Self::Read, Self::Listen, Self::Shadow];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Listen => "listen",
            Self::Shadow => "shadow",
        }
    }

    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    #[must_use]
    pub fn stored(self) -> StoredKind {
        match self {
            Self::Read => StoredKind::FrenchRead,
            Self::Listen => StoredKind::FrenchListen,
            Self::Shadow => StoredKind::FrenchShadow,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Hint {
    pub fragment: String,
    pub ipa: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Example {
    pub french: String,
    pub spanish: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FrenchNote {
    pub note_type: NoteType,
    pub french: String,
    pub markup: String,
    pub spanish: String,
    pub literal: String,
    pub ipa: String,
    pub gender: Gender,
    pub article_override: String,
    pub hints: Vec<Hint>,
    pub examples: Vec<Example>,
    pub notes: Vec<String>,
    pub audio: String,
    pub source: String,
    pub kinds: Vec<CardKind>,
}

impl FrenchNote {
    #[must_use]
    pub fn markup(&self) -> Markup {
        if !self.markup.is_empty()
            && let Ok(parsed) = parse_markup(&self.markup, self.note_type == NoteType::Vocabulary)
        {
            return parsed;
        }
        plain_markup(&self.french)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Articles {
    pub definite: String,
    pub indefinite: String,
    pub elided: bool,
}

fn elides(word: &str) -> bool {
    word.chars()
        .next()
        .is_some_and(|first| ELIDING.contains(first))
}

fn trim_spaces(text: &str) -> &str {
    text.trim_matches(' ')
}

#[must_use]
pub fn french_articles(note: &FrenchNote) -> Articles {
    if note.note_type != NoteType::Vocabulary {
        return Articles::default();
    }
    if !note.article_override.is_empty() {
        let (definite, indefinite) = note
            .article_override
            .split_once('/')
            .unwrap_or((note.article_override.as_str(), ""));
        let definite = trim_spaces(definite).to_owned();
        return Articles {
            elided: definite == ELIDED || definite == "l'",
            definite,
            indefinite: trim_spaces(indefinite).to_owned(),
        };
    }
    let vowel = elides(&note.french);
    let (definite, indefinite) = match note.gender {
        Gender::None => return Articles::default(),
        Gender::Masculine => (if vowel { ELIDED } else { "le" }, "un"),
        Gender::Feminine => (if vowel { ELIDED } else { "la" }, "une"),
        Gender::Both => (if vowel { ELIDED } else { "le / la" }, "un / une"),
    };
    Articles {
        definite: definite.to_owned(),
        indefinite: indefinite.to_owned(),
        elided: vowel,
    }
}

#[must_use]
pub fn spanish_gender(spanish: &str) -> Gender {
    let Some((first, _)) = trim_spaces(spanish).split_once(' ') else {
        return Gender::None;
    };
    match first.to_ascii_lowercase().as_str() {
        "el" | "los" | "un" | "unos" => Gender::Masculine,
        "la" | "las" | "una" | "unas" => Gender::Feminine,
        _ => Gender::None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenderComparison {
    Unknown,
    Same,
    Different,
}

impl GenderComparison {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Same => "same",
            Self::Different => "different",
        }
    }
}

#[must_use]
pub fn compare_gender(note: &FrenchNote) -> GenderComparison {
    if note.note_type != NoteType::Vocabulary
        || !matches!(note.gender, Gender::Masculine | Gender::Feminine)
    {
        return GenderComparison::Unknown;
    }
    match spanish_gender(&note.spanish) {
        Gender::None => GenderComparison::Unknown,
        spanish if spanish == note.gender => GenderComparison::Same,
        _ => GenderComparison::Different,
    }
}
