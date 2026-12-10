use cadence_host::{ModuleStore, StoreError};

use crate::card::ParseError;
use crate::deck_parser::parse_deck;
use crate::fsrs::Memory;
use crate::repository::CardRecord;

pub const DECKS_DIR: &str = "decks";

#[derive(Debug, thiserror::Error)]
pub enum DeckFilesError {
    #[error("{0:?} is not a deck file name; use letters, digits, spaces, dots, - or _")]
    FileName(String),
    #[error("there is no deck file {0}")]
    Missing(String),
    #[error(transparent)]
    Store(#[from] StoreError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeckFile {
    pub file: String,
    pub deck: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeckText {
    pub file: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScanResult {
    pub cards: Vec<CardRecord>,
    pub errors: Vec<ParseError>,
    pub files: Vec<DeckFile>,
}

pub struct DeckFiles {
    store: ModuleStore,
}

fn is_markdown(name: &str) -> bool {
    name.get(name.len().saturating_sub(3)..)
        .is_some_and(|tail| tail.eq_ignore_ascii_case(".md"))
}

pub fn deck_file_name(name: &str) -> Result<String, DeckFilesError> {
    let name = name.trim();
    let allowed =
        |character: char| character.is_alphanumeric() || matches!(character, ' ' | '.' | '-' | '_');
    let file = if is_markdown(name) {
        name.to_owned()
    } else {
        format!("{name}.md")
    };
    let stem = &file[..file.len() - 3];
    if stem.trim().is_empty() || file.starts_with('.') || !file.chars().all(allowed) {
        return Err(DeckFilesError::FileName(name.to_owned()));
    }
    Ok(file)
}

fn path(file: &str) -> String {
    format!("{DECKS_DIR}/{file}")
}

impl DeckFiles {
    #[must_use]
    pub fn new(store: ModuleStore) -> Self {
        Self { store }
    }

    pub fn write(&self, name: &str, text: &str) -> Result<String, DeckFilesError> {
        let file = deck_file_name(name)?;
        self.store.write(path(&file), text.as_bytes())?;
        Ok(file)
    }

    pub fn remove(&self, file: &str) -> Result<(), DeckFilesError> {
        let file = deck_file_name(file)?;
        if !self.store.exists(path(&file))? {
            return Err(DeckFilesError::Missing(file));
        }
        self.store.remove(path(&file))?;
        Ok(())
    }

    pub fn read_all(&self) -> Result<Vec<DeckText>, DeckFilesError> {
        let mut texts = Vec::new();
        for file in self.store.list(DECKS_DIR)? {
            if !is_markdown(&file) {
                continue;
            }
            let bytes = self.store.read(path(&file))?;
            texts.push(DeckText {
                text: String::from_utf8_lossy(&bytes).into_owned(),
                file,
            });
        }
        Ok(texts)
    }

    pub fn scan(&self) -> Result<ScanResult, DeckFilesError> {
        let mut result = ScanResult::default();
        for DeckText { file, text } in self.read_all()? {
            let parsed = parse_deck(&text, &file);
            result.errors.extend(parsed.errors);
            result
                .cards
                .extend(parsed.cards.into_iter().map(|card| CardRecord {
                    id: card.id,
                    deck: parsed.deck.clone(),
                    kind: card.kind,
                    front: card.front,
                    back: card.back,
                    cloze_index: card.cloze_index,
                    tags: parsed.tags.clone(),
                    source_file: file.clone(),
                    source_line: card.line,
                    orphaned: false,
                    memory: Memory::default(),
                }));
            result.files.push(DeckFile {
                file,
                deck: parsed.deck,
            });
        }
        Ok(result)
    }
}
