use std::collections::BTreeMap;
use std::fmt::Write as _;

use cadence_host::{ModuleStore, StoreError};
use cadence_manifest::SettingValue;
use serde::{Deserialize, Serialize};

use crate::card::{CardKind, GAP_PLACEHOLDER, ParseError, render_cloze};
use crate::database::{Database, DatabaseError};
use crate::deck_files::{DeckFiles, DeckFilesError, ScanResult, deck_file_name};
use crate::deck_parser::parse_deck;
use crate::fsrs::{
    CardState, Config, DEFAULT_RETENTION, Rating, SECONDS_PER_DAY, Scheduler, SchedulerError,
};
use crate::queue::{answer_matches, interleave_by_deck};
use crate::repository::{CardRecord, Repository, RepositoryError};

pub const DATABASE: &str = "study.sqlite3";
const NEW_CARDS_PER_DAY: &str = "new_cards_per_day";
const RETENTION: &str = "retention";
const DEFAULT_NEW_CARDS_PER_DAY: u32 = 10;

fn describe(errors: &[ParseError]) -> String {
    errors.iter().fold(String::new(), |mut out, error| {
        let _ = write!(out, "; line {}: {}", error.line, error.message);
        out
    })
}

#[derive(Debug, thiserror::Error)]
pub enum StudyError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    DeckFiles(#[from] DeckFilesError),
    #[error(transparent)]
    Database(#[from] DatabaseError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error(transparent)]
    Scheduler(#[from] SchedulerError),
    #[error("no card loads from this text{}", describe(.0))]
    EmptyDeck(Vec<ParseError>),
    #[error("there is no card {0}")]
    MissingCard(String),
    #[error("there is no deck {0}")]
    MissingDeck(String),
    #[error("a grade is 1 to 4, not {0}")]
    Rating(u8),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StudySettings {
    pub new_cards_per_day: u32,
    pub desired_retention: f64,
}

impl Default for StudySettings {
    fn default() -> Self {
        Self {
            new_cards_per_day: DEFAULT_NEW_CARDS_PER_DAY,
            desired_retention: DEFAULT_RETENTION,
        }
    }
}

fn number(values: &BTreeMap<String, SettingValue>, key: &str) -> Option<i64> {
    match values.get(key) {
        Some(SettingValue::Number(value)) => Some(*value),
        _ => None,
    }
}

impl StudySettings {
    #[must_use]
    pub fn from_values(values: &BTreeMap<String, SettingValue>) -> Self {
        let defaults = Self::default();
        Self {
            new_cards_per_day: number(values, NEW_CARDS_PER_DAY)
                .and_then(|value| u32::try_from(value).ok())
                .unwrap_or(defaults.new_cards_per_day),
            desired_retention: number(values, RETENTION)
                .filter(|percent| (1..100).contains(percent))
                .and_then(|percent| i32::try_from(percent).ok())
                .map_or(defaults.desired_retention, |percent| {
                    f64::from(percent) / 100.0
                }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Today {
    pub start: i64,
    pub end: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckSummary {
    pub name: String,
    pub files: Vec<String>,
    pub cards: u32,
    pub due: u32,
    pub new_cards: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub decks: Vec<DeckSummary>,
    pub new_today: u32,
    pub new_limit: u32,
    pub due_tomorrow: u32,
    pub orphaned: u32,
    pub errors: Vec<ParseError>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub file: String,
    pub deck: String,
    pub cards: u32,
    pub errors: Vec<ParseError>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardView {
    pub id: String,
    pub deck: String,
    pub kind: String,
    pub prompt: String,
    pub is_new: bool,
    pub intervals: [i64; 4],
    pub left: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Revealed {
    pub answer: String,
    pub full: String,
    pub correct: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Graded {
    pub log: i64,
    pub state: String,
    pub due: i64,
    pub interval: i64,
}

pub struct Study {
    store: ModuleStore,
    files: DeckFiles,
}

fn count(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}

fn scheduler(settings: &StudySettings) -> Result<Scheduler, SchedulerError> {
    Scheduler::new(Config {
        desired_retention: settings.desired_retention,
        ..Config::default()
    })
}

fn prompt(card: &CardRecord) -> String {
    match card.kind {
        CardKind::Cloze => render_cloze(&card.front, card.cloze_index, GAP_PLACEHOLDER),
        CardKind::Question
        | CardKind::TypeIn
        | CardKind::FrenchRead
        | CardKind::FrenchListen
        | CardKind::FrenchShadow => card.front.clone(),
    }
}

fn stored_card(database: &Database, id: &str) -> Result<CardRecord, StudyError> {
    Repository::new(database)
        .card(id)?
        .ok_or_else(|| StudyError::MissingCard(id.to_owned()))
}

impl Study {
    #[must_use]
    pub fn new(store: ModuleStore) -> Self {
        Self {
            files: DeckFiles::new(store.clone()),
            store,
        }
    }

    fn database(&self) -> Result<Database, StudyError> {
        if !self.store.exists(DATABASE)? {
            self.store.write(DATABASE, b"")?;
        }
        Ok(Database::open(&self.store.root().join(DATABASE))?)
    }

    fn sync(&self, database: &Database, now: i64) -> Result<ScanResult, StudyError> {
        let scan = self.files.scan()?;
        Repository::new(database).sync_cards(&scan.cards, now)?;
        Ok(scan)
    }

    pub fn overview(
        &self,
        settings: &StudySettings,
        today: Today,
        now: i64,
    ) -> Result<Overview, StudyError> {
        let database = self.database()?;
        let scan = self.sync(&database, now)?;
        let repository = Repository::new(&database);
        let new_today = repository.new_cards_introduced(today.start, today.end)?;
        let allowance = settings.new_cards_per_day.saturating_sub(new_today);
        let counts: BTreeMap<String, _> = repository
            .deck_counts(today.end)?
            .into_iter()
            .map(|counts| (counts.deck.clone(), counts))
            .collect();
        let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for file in scan.files {
            files.entry(file.deck).or_default().push(file.file);
        }
        let decks = files
            .into_iter()
            .map(|(name, files)| {
                let counts = counts.get(&name);
                DeckSummary {
                    cards: counts.map_or(0, |counts| counts.cards),
                    due: counts.map_or(0, |counts| counts.due),
                    new_cards: counts.map_or(0, |counts| counts.new_cards.min(allowance)),
                    name,
                    files,
                }
            })
            .collect();
        Ok(Overview {
            decks,
            new_today,
            new_limit: settings.new_cards_per_day,
            due_tomorrow: repository.due_between(today.end, today.end + SECONDS_PER_DAY)?,
            orphaned: repository.counts(today.end)?.orphaned,
            errors: scan.errors,
        })
    }

    pub fn import(
        &self,
        file_name: &str,
        text: &str,
        now: i64,
    ) -> Result<ImportReport, StudyError> {
        let file = deck_file_name(file_name)?;
        let parsed = parse_deck(text, &file);
        if parsed.cards.is_empty() {
            return Err(StudyError::EmptyDeck(parsed.errors));
        }
        self.files.write(&file, text)?;
        self.sync(&self.database()?, now)?;
        Ok(ImportReport {
            file,
            deck: parsed.deck,
            cards: count(parsed.cards.len()),
            errors: parsed.errors,
        })
    }

    pub fn delete(&self, deck: &str, now: i64) -> Result<(), StudyError> {
        let files: Vec<String> = self
            .files
            .scan()?
            .files
            .into_iter()
            .filter(|file| file.deck == deck)
            .map(|file| file.file)
            .collect();
        if files.is_empty() {
            return Err(StudyError::MissingDeck(deck.to_owned()));
        }
        for file in &files {
            self.files.remove(file)?;
        }
        self.sync(&self.database()?, now)?;
        Ok(())
    }

    pub fn next(
        &self,
        deck: Option<&str>,
        settings: &StudySettings,
        today: Today,
        now: i64,
    ) -> Result<Option<CardView>, StudyError> {
        let database = self.database()?;
        let repository = Repository::new(&database);
        let introduced = repository.new_cards_introduced(today.start, today.end)?;
        let allowance = settings.new_cards_per_day.saturating_sub(introduced);
        let fresh = repository.new_cards(allowance, deck)?;
        let later = repository.due_cards(today.end, deck)?;
        let left = count(later.len() + fresh.len());
        let mut ready: Vec<CardRecord> = later
            .iter()
            .filter(|card| card.memory.due.is_some_and(|due| due <= now))
            .cloned()
            .collect();
        ready.extend(fresh);
        let decks: Vec<&str> = ready.iter().map(|card| card.deck.as_str()).collect();
        let first = interleave_by_deck(&decks)
            .first()
            .and_then(|index| ready.get(*index))
            .or_else(|| later.first());
        let Some(card) = first else {
            return Ok(None);
        };
        Ok(Some(CardView {
            id: card.id.clone(),
            deck: card.deck.clone(),
            kind: card.kind.name().to_owned(),
            prompt: prompt(card),
            is_new: card.memory.state == CardState::New,
            intervals: scheduler(settings)?.intervals(&card.memory, now)?,
            left,
        }))
    }

    pub fn reveal(&self, id: &str, typed: Option<&str>) -> Result<Revealed, StudyError> {
        let card = stored_card(&self.database()?, id)?;
        Ok(Revealed {
            full: match card.kind {
                CardKind::Cloze => render_cloze(&card.front, 0, GAP_PLACEHOLDER),
                CardKind::Question
                | CardKind::TypeIn
                | CardKind::FrenchRead
                | CardKind::FrenchListen
                | CardKind::FrenchShadow => card.front.clone(),
            },
            correct: (card.kind == CardKind::TypeIn)
                .then(|| typed.map(|typed| answer_matches(typed, &card.back)))
                .flatten(),
            answer: card.back,
        })
    }

    pub fn grade(
        &self,
        id: &str,
        grade: u8,
        settings: &StudySettings,
        elapsed_ms: i64,
        now: i64,
    ) -> Result<Graded, StudyError> {
        let rating = Rating::from_grade(grade).ok_or(StudyError::Rating(grade))?;
        let database = self.database()?;
        let card = stored_card(&database, id)?;
        let after = scheduler(settings)?.review(&card.memory, rating, now)?;
        let log =
            Repository::new(&database).record_review(&card, &after, rating, elapsed_ms, now)?;
        let due = after.due.unwrap_or(now);
        Ok(Graded {
            log,
            state: after.state.name().to_owned(),
            due,
            interval: due - now,
        })
    }

    pub fn undo(&self, log: i64) -> Result<(), StudyError> {
        Repository::new(&self.database()?).undo_review(log)?;
        Ok(())
    }
}
