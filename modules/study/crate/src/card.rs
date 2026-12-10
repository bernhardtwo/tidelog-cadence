use serde::Serialize;

pub const GAP_PLACEHOLDER: &str = "[...]";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardKind {
    Question,
    TypeIn,
    Cloze,
    FrenchRead,
    FrenchListen,
    FrenchShadow,
}

impl CardKind {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Question => "question",
            Self::TypeIn => "typein",
            Self::Cloze => "cloze",
            Self::FrenchRead => "fr-read",
            Self::FrenchListen => "fr-listen",
            Self::FrenchShadow => "fr-shadow",
        }
    }

    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        [
            Self::Question,
            Self::TypeIn,
            Self::Cloze,
            Self::FrenchRead,
            Self::FrenchListen,
            Self::FrenchShadow,
        ]
        .into_iter()
        .find(|kind| kind.name() == name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCard {
    pub id: String,
    pub kind: CardKind,
    pub front: String,
    pub back: String,
    pub cloze_index: u32,
    pub line: usize,
    pub pinned_id: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParseError {
    pub file: String,
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClozeGap {
    pub start: usize,
    pub length: usize,
    pub answer: String,
}

fn is_space(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\n' | '\r' | '\x0c' | '\x0b')
}

#[must_use]
pub fn normalize_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending_space = false;
    for character in text.chars() {
        if is_space(character) {
            pending_space = !out.is_empty();
            continue;
        }
        if pending_space {
            out.push(' ');
            pending_space = false;
        }
        out.push(character);
    }
    out
}

#[must_use]
pub fn fnv1a64(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[must_use]
pub fn card_id(deck: &str, front: &str, cloze_index: u32) -> String {
    let mut material = format!("{deck}\n{}", normalize_text(front));
    if cloze_index > 0 {
        material = format!("{material}\n#{cloze_index}");
    }
    format!("{:016x}", fnv1a64(&material))
}

#[must_use]
pub fn pinned_card_id(slug: &str, cloze_index: u32) -> String {
    let slug = normalize_text(slug);
    if cloze_index > 0 {
        format!("{slug}#{cloze_index}")
    } else {
        slug
    }
}

#[must_use]
pub fn cloze_gaps(text: &str) -> Vec<ClozeGap> {
    let mut gaps = Vec::new();
    let mut from = 0;
    while let Some(open) = text[from..].find("{{").map(|at| at + from) {
        let Some(close) = text[open + 2..].find("}}").map(|at| at + open + 2) else {
            break;
        };
        gaps.push(ClozeGap {
            start: open,
            length: close + 2 - open,
            answer: text[open + 2..close].to_owned(),
        });
        from = close + 2;
    }
    gaps
}

#[must_use]
pub fn render_cloze(text: &str, index: u32, placeholder: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0;
    for (number, gap) in (1..).zip(cloze_gaps(text)) {
        out.push_str(&text[cursor..gap.start]);
        out.push_str(if number == index {
            placeholder
        } else {
            &gap.answer
        });
        cursor = gap.start + gap.length;
    }
    out.push_str(&text[cursor..]);
    out
}
