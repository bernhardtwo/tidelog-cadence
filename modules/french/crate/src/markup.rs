use serde::Serialize;

pub const LIAISON_MARK: char = '\u{203f}';

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SpanKind {
    Text,
    Silent,
    Nasal,
}

impl SpanKind {
    fn opener(self) -> char {
        if self == Self::Silent { '[' } else { '{' }
    }

    fn closer(self) -> char {
        if self == Self::Silent { ']' } else { '}' }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkupSpan {
    pub kind: SpanKind,
    pub text: String,
    pub start: usize,
    pub length: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Liaison {
    pub letter: usize,
    pub sound: String,
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Markup {
    pub text: String,
    pub spans: Vec<MarkupSpan>,
    pub liaisons: Vec<Liaison>,
    pub syllables: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct MarkupError(String);

fn fail<T>(message: impl Into<String>) -> Result<T, MarkupError> {
    Err(MarkupError(message.into()))
}

fn is_letter(character: char) -> bool {
    let code = u32::from(character);
    character.is_ascii_alphabetic()
        || ((0xc0..=0x24f).contains(&code) && code != 0xd7 && code != 0xf7)
}

fn is_space(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\u{a0}' | '\u{202f}')
}

fn is_liaison_mark(character: char) -> bool {
    character == LIAISON_MARK || character == '_'
}

struct Builder {
    display: Vec<char>,
    spans: Vec<MarkupSpan>,
    pending: Vec<char>,
    pending_start: usize,
    kind: SpanKind,
}

impl Builder {
    fn flush(&mut self) {
        if !self.pending.is_empty() {
            self.spans.push(MarkupSpan {
                kind: self.kind,
                text: self.pending.iter().collect(),
                start: self.pending_start,
                length: self.pending.len(),
            });
        }
        self.pending.clear();
        self.pending_start = self.display.len();
    }

    fn add(&mut self, character: char) {
        if self.pending.is_empty() {
            self.pending_start = self.display.len();
        }
        self.pending.push(character);
        self.display.push(character);
    }

    fn open(&mut self, kind: SpanKind) {
        self.flush();
        self.kind = kind;
    }
}

#[must_use]
pub fn contains_markup(text: &str) -> bool {
    text.chars()
        .any(|character| matches!(character, '[' | ']' | '{' | '}') || is_liaison_mark(character))
}

fn read_liaison(
    input: &[char],
    at: &mut usize,
    builder: &Builder,
    silent_end: Option<usize>,
) -> Result<Liaison, MarkupError> {
    if builder.kind != SpanKind::Text {
        return fail("a liaison marker cannot sit inside [...] or {...}");
    }
    if !builder.display.last().copied().is_some_and(is_letter) {
        return fail("a liaison marker follows the letter that links");
    }
    if silent_end == Some(builder.display.len()) {
        return fail(
            "the linking letter before a liaison is never marked silent; write Les\u{203f}z, not Le[s]\u{203f}z",
        );
    }
    let Some(&sound) = input.get(*at + 1).filter(|next| is_letter(**next)) else {
        return fail("a liaison marker needs the sound it makes, such as \u{203f}z");
    };
    *at += 1;
    let optional = input.get(*at + 1) == Some(&'?');
    if optional {
        *at += 1;
    }
    if !input.get(*at + 1).copied().is_some_and(is_space) {
        let question = if optional { "?" } else { "" };
        return fail(format!(
            "a liaison joins two words: put a space after {LIAISON_MARK}{sound}{question}"
        ));
    }
    Ok(Liaison {
        letter: builder.display.len() - 1,
        sound: sound.to_string(),
        optional,
    })
}

pub fn parse_markup(text: &str, syllable_breaks: bool) -> Result<Markup, MarkupError> {
    let input: Vec<char> = text.chars().collect();
    let mut builder = Builder {
        display: Vec::with_capacity(input.len()),
        spans: Vec::new(),
        pending: Vec::new(),
        pending_start: 0,
        kind: SpanKind::Text,
    };
    let mut liaisons = Vec::new();
    let mut breaks: Vec<usize> = Vec::new();
    let mut silent_end = None;
    let mut at = 0;
    while at < input.len() {
        let character = input[at];
        let inside = builder.kind != SpanKind::Text;
        match character {
            '[' | '{' => {
                if inside {
                    return fail(format!(
                        "markup cannot nest: {character} inside a span opened before it"
                    ));
                }
                builder.open(if character == '[' {
                    SpanKind::Silent
                } else {
                    SpanKind::Nasal
                });
            }
            ']' | '}' => {
                let wanted = if character == ']' {
                    SpanKind::Silent
                } else {
                    SpanKind::Nasal
                };
                if builder.kind != wanted {
                    return fail(format!(
                        "unbalanced {character}: no {} opens it",
                        wanted.opener()
                    ));
                }
                if builder.pending.is_empty() {
                    return fail(format!("{}{character} is empty", wanted.opener()));
                }
                if wanted == SpanKind::Silent {
                    silent_end = Some(builder.display.len());
                }
                builder.open(SpanKind::Text);
            }
            _ if is_liaison_mark(character) => {
                liaisons.push(read_liaison(&input, &mut at, &builder, silent_end)?);
            }
            '.' if syllable_breaks => {
                if inside {
                    return fail("a syllable break cannot sit inside [...] or {...}");
                }
                if builder.display.is_empty() || breaks.last() == Some(&builder.display.len()) {
                    return fail("a syllable break sits between two syllables");
                }
                breaks.push(builder.display.len());
            }
            _ => builder.add(character),
        }
        at += 1;
    }
    if builder.kind != SpanKind::Text {
        return fail(format!(
            "{} is not closed with {}",
            builder.kind.opener(),
            builder.kind.closer()
        ));
    }
    builder.flush();
    if breaks.last() == Some(&builder.display.len()) {
        return fail("a syllable break sits between two syllables");
    }
    let mut syllables = Vec::new();
    if !breaks.is_empty() {
        let mut from = 0;
        for end in breaks.into_iter().chain([builder.display.len()]) {
            syllables.push(builder.display[from..end].iter().collect());
            from = end;
        }
    }
    Ok(Markup {
        text: builder.display.iter().collect(),
        spans: builder.spans,
        liaisons,
        syllables,
    })
}

#[must_use]
pub fn plain_markup(text: &str) -> Markup {
    Markup {
        text: text.to_owned(),
        spans: vec![MarkupSpan {
            kind: SpanKind::Text,
            text: text.to_owned(),
            start: 0,
            length: text.chars().count(),
        }],
        liaisons: Vec::new(),
        syllables: Vec::new(),
    }
}
