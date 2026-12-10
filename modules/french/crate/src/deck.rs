use std::collections::{BTreeMap, BTreeSet};

use cadence_module_study::card::{ParseError, fnv1a64, normalize_text};
use cadence_module_study::deck_parser::{parse_tags, read_header};

use crate::markup::{contains_markup, parse_markup};
use crate::note::{CardKind, Example, FrenchNote, Gender, Hint, NoteType};

const SINGLE_KEYS: [&str; 9] = [
    "ES", "GENDER", "ART", "IPA", "SPELL", "AUDIO", "SOURCE", "LIT", "CARDS",
];
const REPEATED_KEYS: [&str; 3] = ["HINT", "EX", "NOTE"];
const EXTENDABLE_KEYS: [&str; 3] = ["NOTE", "HINT", "LIT"];
const STUDY_KEYS: [&str; 4] = ["Q", "T", "C", "IMG"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCard {
    pub id: String,
    pub kind: CardKind,
    pub note: FrenchNote,
    pub line: usize,
    pub pinned_id: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FrenchDeck {
    pub deck: String,
    pub tags: Vec<String>,
    pub cards: Vec<ParsedCard>,
    pub errors: Vec<ParseError>,
}

#[must_use]
pub fn french_card_id(deck: &str, display: &str, kind: CardKind) -> String {
    let material = format!("{deck}\n{}\n@{}", normalize_text(display), kind.name());
    format!("{:016x}", fnv1a64(&material))
}

#[must_use]
pub fn pinned_french_card_id(slug: &str, kind: CardKind) -> String {
    format!("{}#{}", normalize_text(slug), kind.name())
}

fn trim(text: &str) -> &str {
    text.trim_matches(|character| character == ' ' || character == '\t')
}

fn keyed_line(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.split_once(':')?;
    if key.is_empty() || (key != "@id" && !key.bytes().all(|byte| byte.is_ascii_uppercase())) {
        return None;
    }
    Some((key, trim(value)))
}

fn french_start(line: &str) -> Option<(NoteType, &str)> {
    [("FR:", NoteType::Vocabulary), ("PHRASE:", NoteType::Phrase)]
        .into_iter()
        .find_map(|(prefix, note_type)| {
            line.strip_prefix(prefix)
                .map(|value| (note_type, trim(value)))
        })
}

fn split_bars(value: &str) -> Vec<String> {
    value.split('|').map(|part| trim(part).to_owned()).collect()
}

fn is_ipa_character(character: char) -> bool {
    character.is_ascii_lowercase()
        || ('\u{250}'..='\u{36f}').contains(&character)
        || matches!(
            character,
            ' ' | '.'
                | '('
                | ')'
                | '\u{203f}'
                | '\u{e6}'
                | '\u{e7}'
                | '\u{f0}'
                | '\u{f8}'
                | '\u{153}'
                | '\u{14b}'
                | '\u{3b2}'
                | '\u{3b8}'
                | '\u{3c7}'
        )
}

fn check_ipa(value: &str) -> Result<String, String> {
    let mut inner = trim(value);
    if let Some(stripped) = inner
        .strip_prefix('/')
        .and_then(|rest| rest.strip_suffix('/'))
    {
        inner = trim(stripped);
    }
    match inner
        .chars()
        .find(|character| !is_ipa_character(*character))
    {
        Some(bad) => Err(format!(
            "character U+{:04X} \"{bad}\" is not IPA",
            u32::from(bad)
        )),
        None => Ok(inner.to_owned()),
    }
}

#[derive(Debug, Clone)]
struct LineValue {
    line: usize,
    value: String,
}

#[derive(Default)]
struct Block {
    line: usize,
    kind_line: usize,
    note_type: Option<NoteType>,
    front: String,
    id: Option<String>,
    fields: BTreeMap<String, Vec<LineValue>>,
    extending: Option<String>,
    rejected: bool,
    errors: Vec<ParseError>,
}

struct Parser<'a> {
    file: &'a str,
    deck: String,
    seen: BTreeSet<String>,
    cards: Vec<ParsedCard>,
    errors: Vec<ParseError>,
}

fn error(file: &str, line: usize, message: impl Into<String>) -> ParseError {
    ParseError {
        file: file.to_owned(),
        line,
        message: message.into(),
    }
}

impl Parser<'_> {
    fn read_line(&self, block: &mut Block, number: usize, line: &str) {
        if block.note_type.is_some() {
            self.read_field(block, number, line);
            return;
        }
        if block.rejected {
            return;
        }
        if let Some((note_type, value)) = french_start(line) {
            block.note_type = Some(note_type);
            block.kind_line = number;
            value.clone_into(&mut block.front);
            return;
        }
        match keyed_line(line) {
            Some(("@id", value)) if block.id.is_none() => block.id = Some(value.to_owned()),
            Some(("@id", _)) => {
                block
                    .errors
                    .push(error(self.file, number, "a note has one @id: line"));
            }
            Some((key, _)) if STUDY_KEYS.contains(&key) => {
                block.errors.push(error(
                    self.file,
                    number,
                    "Q:, T:, C: and IMG: cards belong to the Study module",
                ));
                block.rejected = true;
            }
            _ => {
                block.errors.push(error(
                    self.file,
                    number,
                    "a note must start with FR: or PHRASE:",
                ));
                block.rejected = true;
            }
        }
    }

    fn read_field(&self, block: &mut Block, number: usize, line: &str) {
        let Some((key, value)) = keyed_line(line) else {
            let extended = block
                .extending
                .as_ref()
                .and_then(|key| block.fields.get_mut(key))
                .and_then(|values| values.last_mut());
            match extended {
                Some(target) => {
                    target.value.push(' ');
                    target.value.push_str(line);
                }
                None => block.errors.push(error(
                    self.file,
                    number,
                    "a line of a French note starts with a field such as ES: or NOTE:",
                )),
            }
            return;
        };
        if key == "FR" || key == "PHRASE" {
            block.errors.push(error(
                self.file,
                number,
                "a note has one FR: or PHRASE: line",
            ));
            return;
        }
        if key == "@id" {
            if block.id.is_some() {
                block
                    .errors
                    .push(error(self.file, number, "a note has one @id: line"));
            } else {
                block.id = Some(value.to_owned());
                block.extending = None;
            }
            return;
        }
        if !SINGLE_KEYS.contains(&key) && !REPEATED_KEYS.contains(&key) {
            block.errors.push(error(
                self.file,
                number,
                format!("unknown field {key}: in a French note"),
            ));
            return;
        }
        block
            .fields
            .entry(key.to_owned())
            .or_default()
            .push(LineValue {
                line: number,
                value: value.to_owned(),
            });
        block.extending = EXTENDABLE_KEYS.contains(&key).then(|| key.to_owned());
    }

    fn finish(&mut self, block: Block) {
        if !block.errors.is_empty() {
            self.errors.extend(block.errors);
            return;
        }
        let Some(note_type) = block.note_type else {
            if block.id.is_some() {
                self.errors.push(error(
                    self.file,
                    block.line,
                    "a note must start with FR: or PHRASE:",
                ));
            }
            return;
        };
        let mut problems = Vec::new();
        let note = Note {
            file: self.file,
            block: &block,
            problems: &mut problems,
        }
        .read(note_type);
        if !problems.is_empty() {
            problems.sort_by_key(|problem: &ParseError| problem.line);
            self.errors.extend(problems);
            return;
        }
        let mut made = Vec::new();
        for kind in &note.kinds {
            let id = match &block.id {
                Some(slug) => pinned_french_card_id(slug, *kind),
                None => french_card_id(&self.deck, &note.french, *kind),
            };
            if !self.seen.insert(id.clone()) {
                self.errors.push(error(
                    self.file,
                    block.kind_line,
                    format!("duplicate card id \"{id}\""),
                ));
                return;
            }
            made.push(ParsedCard {
                id,
                kind: *kind,
                note: note.clone(),
                line: block.kind_line,
                pinned_id: block.id.is_some(),
            });
        }
        self.cards.extend(made);
    }
}

struct Note<'a> {
    file: &'a str,
    block: &'a Block,
    problems: &'a mut Vec<ParseError>,
}

impl Note<'_> {
    fn problem(&mut self, line: usize, message: impl Into<String>) {
        self.problems.push(error(self.file, line, message));
    }

    fn all(&self, key: &str) -> &[LineValue] {
        self.block.fields.get(key).map_or(&[], Vec::as_slice)
    }

    fn single(&self, key: &str) -> Option<LineValue> {
        self.all(key).first().cloned()
    }

    fn read(mut self, note_type: NoteType) -> FrenchNote {
        let vocabulary = note_type == NoteType::Vocabulary;
        let kind_line = self.block.kind_line;
        let mut note = FrenchNote {
            note_type,
            ..FrenchNote::default()
        };
        for key in SINGLE_KEYS {
            if let Some(second) = self.all(key).get(1).map(|value| value.line) {
                self.problem(second, format!("a note has one {key}: line"));
            }
        }
        self.read_front(&mut note, vocabulary);
        match self.single("ES") {
            Some(es) if !normalize_text(&es.value).is_empty() => {
                note.spanish = normalize_text(&es.value);
            }
            _ => self.problem(kind_line, "missing ES: with the Spanish meaning"),
        }
        self.read_word_fields(&mut note, vocabulary);
        if let Some(ipa) = self.single("IPA") {
            match check_ipa(&ipa.value) {
                Ok(read) => note.ipa = read,
                Err(message) => self.problem(ipa.line, format!("IPA: {message}")),
            }
        }
        self.read_lists(&mut note);
        if let Some(literal) = self.single("LIT") {
            note.literal = normalize_text(&literal.value);
        }
        if let Some(source) = self.single("SOURCE") {
            note.source = normalize_text(&source.value);
        }
        if let Some(audio) = self.single("AUDIO") {
            let path = normalize_text(&audio.value);
            if path.is_empty() {
                self.problem(audio.line, "AUDIO: needs a path relative to the deck file");
            } else if path.starts_with(['/', '\\']) || path.as_bytes().get(1) == Some(&b':') {
                self.problem(audio.line, "AUDIO: the path is relative to the deck file");
            } else {
                note.audio = path;
            }
        }
        self.read_kinds(&mut note, vocabulary);
        if self
            .block
            .id
            .as_deref()
            .is_some_and(|id| normalize_text(id).is_empty())
        {
            self.problem(kind_line, "@id: needs a slug");
        }
        note
    }

    fn read_front(&mut self, note: &mut FrenchNote, vocabulary: bool) {
        let kind_line = self.block.kind_line;
        let written = normalize_text(&self.block.front);
        if written.is_empty() {
            self.problem(
                kind_line,
                if vocabulary {
                    "FR: is empty"
                } else {
                    "PHRASE: is empty"
                },
            );
        } else if vocabulary {
            if contains_markup(&written) {
                self.problem(
                    kind_line,
                    "FR: is plain text; put the pronunciation markup on a SPELL: line",
                );
            }
            note.french = written;
        } else {
            match parse_markup(&written, false) {
                Ok(parsed) => {
                    note.french = parsed.text;
                    note.markup = written;
                }
                Err(message) => self.problem(kind_line, format!("PHRASE: {message}")),
            }
        }
    }

    fn read_word_fields(&mut self, note: &mut FrenchNote, vocabulary: bool) {
        match self.single("GENDER") {
            Some(gender) if !vocabulary => {
                self.problem(gender.line, "GENDER: only belongs to an FR: note");
            }
            Some(gender) => match gender.value.as_str() {
                "m" => note.gender = Gender::Masculine,
                "f" => note.gender = Gender::Feminine,
                "mf" => note.gender = Gender::Both,
                _ => self.problem(gender.line, "GENDER: is m, f or mf"),
            },
            None if vocabulary => self.problem(self.block.kind_line, "missing GENDER: m, f or mf"),
            None => {}
        }
        if let Some(article) = self.single("ART") {
            if !vocabulary {
                self.problem(article.line, "ART: only belongs to an FR: note");
            } else if normalize_text(&article.value).is_empty() {
                self.problem(article.line, "ART: needs the articles, such as le / un");
            } else {
                note.article_override = normalize_text(&article.value);
            }
        }
        if let Some(spell) = self.single("SPELL") {
            if !vocabulary {
                self.problem(
                    spell.line,
                    "SPELL: only belongs to an FR: note; a PHRASE: carries its markup inline",
                );
                return;
            }
            let markup = normalize_text(&spell.value);
            match parse_markup(&markup, true) {
                Err(message) => self.problem(spell.line, format!("SPELL: {message}")),
                Ok(parsed) if !note.french.is_empty() && parsed.text != note.french => {
                    self.problem(
                        spell.line,
                        format!(
                            "SPELL: the markup changes the letters: \"{}\" against FR: \"{}\"",
                            parsed.text, note.french
                        ),
                    );
                }
                Ok(_) => note.markup = markup,
            }
        }
    }

    fn read_lists(&mut self, note: &mut FrenchNote) {
        for hint in self.all("HINT").to_vec() {
            let parts = split_bars(&hint.value);
            let well_formed = (2..=3).contains(&parts.len())
                && parts.first().is_some_and(|part| !part.is_empty())
                && parts.last().is_some_and(|part| !part.is_empty());
            if !well_formed {
                self.problem(
                    hint.line,
                    "HINT: is fragment | IPA | text, the IPA optional",
                );
                continue;
            }
            let ipa = match parts.get(1).filter(|_| parts.len() == 3) {
                Some(written) if !written.is_empty() => match check_ipa(written) {
                    Ok(read) => read,
                    Err(message) => {
                        self.problem(hint.line, format!("HINT: {message}"));
                        continue;
                    }
                },
                _ => String::new(),
            };
            note.hints.push(Hint {
                fragment: parts[0].clone(),
                ipa,
                text: parts[parts.len() - 1].clone(),
            });
        }
        for example in self.all("EX").to_vec() {
            match split_bars(&example.value).as_slice() {
                [french, spanish] if !french.is_empty() && !spanish.is_empty() => {
                    note.examples.push(Example {
                        french: french.clone(),
                        spanish: spanish.clone(),
                    });
                }
                _ => self.problem(example.line, "EX: is French | Spanish"),
            }
        }
        for line in self.all("NOTE").to_vec() {
            let text = normalize_text(&line.value);
            if text.is_empty() {
                self.problem(line.line, "NOTE: is empty");
            } else {
                note.notes.push(text);
            }
        }
    }

    fn read_kinds(&mut self, note: &mut FrenchNote, vocabulary: bool) {
        let Some(kinds) = self.single("CARDS") else {
            note.kinds = if vocabulary {
                vec![CardKind::Read]
            } else {
                vec![CardKind::Read, CardKind::Listen]
            };
            return;
        };
        let names = parse_tags(&kinds.value);
        if names.is_empty() {
            self.problem(
                kinds.line,
                "CARDS: names at least one of read, listen or shadow",
            );
        }
        for name in names {
            match CardKind::parse(&name) {
                Some(kind) if !note.kinds.contains(&kind) => note.kinds.push(kind),
                Some(_) => {}
                None => self.problem(
                    kinds.line,
                    format!("CARDS: unknown kind \"{name}\", expected read, listen or shadow"),
                ),
            }
        }
    }
}

#[must_use]
pub fn parse_french_deck(text: &str, file_name: &str) -> FrenchDeck {
    let header = read_header(text, file_name);
    let mut parser = Parser {
        file: file_name,
        deck: header.deck.clone(),
        seen: BTreeSet::new(),
        cards: Vec::new(),
        errors: header.errors,
    };
    let mut block: Option<Block> = None;
    for line in &header.body {
        let trimmed = trim(&line.text);
        if trimmed.is_empty() {
            if let Some(done) = block.take() {
                parser.finish(done);
            }
            continue;
        }
        if block.is_none() && trimmed.starts_with('#') {
            continue;
        }
        let open = block.get_or_insert_with(|| Block {
            line: line.number,
            ..Block::default()
        });
        parser.read_line(open, line.number, trimmed);
    }
    if let Some(done) = block.take() {
        parser.finish(done);
    }
    FrenchDeck {
        deck: header.deck,
        tags: header.tags,
        cards: parser.cards,
        errors: parser.errors,
    }
}
