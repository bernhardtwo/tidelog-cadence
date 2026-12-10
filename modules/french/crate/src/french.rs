use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use cadence_host::{ModuleStore, StoreError};
use cadence_manifest::SettingValue;
use cadence_module_study::card::ParseError;
use cadence_module_study::database::{Database, DatabaseError};
use cadence_module_study::deck_files::{DeckFiles, DeckFilesError, deck_file_name};
use cadence_module_study::fsrs::{
    CardState, Config, Memory, Rating, SECONDS_PER_DAY, Scheduler, SchedulerError,
};
use cadence_module_study::repository::{CardRecord, Repository, RepositoryError};
use serde::{Deserialize, Serialize};

use crate::deck::{ParsedCard, parse_french_deck};
use crate::dictation::compare_dictation;
use crate::note::{CardKind, NoteType};
use crate::session::{
    Mode, Plan, SessionCard, SessionInput, SessionItem, build_session, estimate_minutes,
    note_exercises,
};
use crate::view::{DictationView, NoteView, dictation_view, note_view};

pub const DATABASE: &str = "french.sqlite3";
pub const SOUNDS: [&str; 4] = ["liaison", "nasal", "u_ou", "schwa"];

fn describe(errors: &[ParseError]) -> String {
    errors.iter().fold(String::new(), |mut out, error| {
        let _ = write!(out, "; line {}: {}", error.line, error.message);
        out
    })
}

#[derive(Debug, thiserror::Error)]
pub enum FrenchError {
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
    #[error("no French note loads from this text{}", describe(.0))]
    EmptyDeck(Vec<ParseError>),
    #[error("there is no card {0}")]
    MissingCard(String),
    #[error("there is no deck {0}")]
    MissingDeck(String),
    #[error("a grade is 1 to 4, not {0}")]
    Rating(u8),
    #[error("a session is full or listen, not {0}")]
    Mode(String),
    #[error("a sound is liaison, nasal, u_ou or schwa, not {0}")]
    Sound(String),
}

#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is one toggle of the manifest"
)]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    pub new_cards_per_day: u32,
    pub variant: String,
    pub slow_rate: f64,
    pub autoplay: bool,
    pub show_ipa: String,
    pub hints: bool,
    pub mark_liaisons: bool,
    pub ignore_punctuation: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            new_cards_per_day: 10,
            variant: "fr-FR".to_owned(),
            slow_rate: 0.75,
            autoplay: true,
            show_ipa: "flip".to_owned(),
            hints: true,
            mark_liaisons: true,
            ignore_punctuation: true,
        }
    }
}

impl Preferences {
    #[must_use]
    pub fn from_values(values: &BTreeMap<String, SettingValue>) -> Self {
        let defaults = Self::default();
        let number = |key: &str| match values.get(key) {
            Some(SettingValue::Number(value)) => Some(*value),
            _ => None,
        };
        let toggle = |key: &str, fallback: bool| match values.get(key) {
            Some(SettingValue::Toggle(value)) => *value,
            _ => fallback,
        };
        let choice = |key: &str, options: &[&str], fallback: String| match values.get(key) {
            Some(SettingValue::Text(value)) if options.contains(&value.as_str()) => value.clone(),
            _ => fallback,
        };
        Self {
            new_cards_per_day: number("new_cards_per_day")
                .and_then(|value| u32::try_from(value).ok())
                .unwrap_or(defaults.new_cards_per_day),
            variant: choice("variant", &["fr-FR", "fr-CA"], defaults.variant),
            slow_rate: number("slow_rate")
                .filter(|percent| (50..=90).contains(percent))
                .and_then(|percent| i32::try_from(percent).ok())
                .map_or(defaults.slow_rate, |percent| f64::from(percent) / 100.0),
            autoplay: toggle("autoplay", defaults.autoplay),
            show_ipa: choice("show_ipa", &["always", "flip", "never"], defaults.show_ipa),
            hints: toggle("hints", defaults.hints),
            mark_liaisons: toggle("mark_liaisons", defaults.mark_liaisons),
            ignore_punctuation: toggle("ignore_punctuation", defaults.ignore_punctuation),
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
    pub words: u32,
    pub phrases: u32,
    pub cards: u32,
    pub due: u32,
    pub new_cards: u32,
    pub listen: u32,
    pub minutes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub decks: Vec<DeckSummary>,
    pub new_today: u32,
    pub new_limit: u32,
    pub due_tomorrow: u32,
    pub unplayable: u32,
    pub errors: Vec<ParseError>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub file: String,
    pub deck: String,
    pub notes: u32,
    pub cards: u32,
    pub errors: Vec<ParseError>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardView {
    pub id: String,
    pub deck: String,
    pub note_key: String,
    pub kind: &'static str,
    pub practice: bool,
    pub is_new: bool,
    pub intervals: [i64; 4],
    pub left: u32,
    pub note: NoteView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Graded {
    pub log: i64,
    pub state: String,
    pub due: i64,
    pub interval: i64,
}

#[derive(Debug, Clone, Copy)]
pub struct Session<'a> {
    pub deck: Option<&'a str>,
    pub mode: &'a str,
    pub sound: Option<&'a str>,
    pub practiced: &'a [String],
}

struct Entry {
    card: ParsedCard,
    deck: String,
    file: String,
    tags: Vec<String>,
}

impl Entry {
    fn note_key(&self) -> String {
        format!("{}\n{}", self.deck, self.card.note.french)
    }

    fn record(&self) -> CardRecord {
        CardRecord {
            id: self.card.id.clone(),
            deck: self.deck.clone(),
            kind: self.card.kind.stored(),
            front: self.card.note.french.clone(),
            back: self.card.note.spanish.clone(),
            cloze_index: 0,
            tags: self.tags.clone(),
            source_file: self.file.clone(),
            source_line: self.card.line,
            orphaned: false,
            memory: Memory::default(),
        }
    }
}

#[derive(Default)]
struct Scan {
    entries: Vec<Entry>,
    errors: Vec<ParseError>,
    files: BTreeMap<String, Vec<String>>,
}

pub struct French {
    store: ModuleStore,
    files: DeckFiles,
}

fn count(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}

fn scheduler() -> Result<Scheduler, SchedulerError> {
    Scheduler::new(Config::default())
}

struct Context<'a> {
    scan: &'a Scan,
    memory: BTreeMap<String, CardRecord>,
    seen_today: BTreeMap<String, BTreeSet<String>>,
    new_cards_left: u32,
    today: Today,
}

impl Context<'_> {
    fn input(&self, deck: Option<&str>, sound: Option<&str>) -> SessionInput {
        let cards = self
            .scan
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| deck.is_none_or(|deck| entry.deck == deck))
            .filter(|(_, entry)| sound.is_none_or(|sound| note_exercises(&entry.card.note, sound)))
            .filter_map(|(order, entry)| {
                let stored = self.memory.get(&entry.card.id)?;
                Some(SessionCard {
                    id: entry.card.id.clone(),
                    note: entry.note_key(),
                    kind: entry.card.kind,
                    note_type: entry.card.note.note_type,
                    is_new: stored.memory.state == CardState::New,
                    due: stored.memory.due,
                    playable: entry.card.kind != CardKind::Shadow,
                    order,
                })
            })
            .collect();
        SessionInput {
            cards,
            end_of_today: self.today.end,
            new_cards_left: self.new_cards_left,
            seen_today: self.seen_today.clone(),
        }
    }
}

fn mode_of(name: &str) -> Result<Mode, FrenchError> {
    Mode::parse(name).ok_or_else(|| FrenchError::Mode(name.to_owned()))
}

fn pick<'a>(
    plan: &'a Plan,
    memory: &BTreeMap<String, CardRecord>,
    practiced: &[String],
    now: i64,
) -> (Option<&'a SessionItem>, u32) {
    let scheduled: Vec<&SessionItem> = plan.items.iter().filter(|item| !item.practice).collect();
    let practice: Vec<&SessionItem> = plan
        .items
        .iter()
        .filter(|item| item.practice && !practiced.contains(&item.note))
        .collect();
    let ready = scheduled.iter().copied().find(|item| {
        item.is_new
            || memory
                .get(&item.id)
                .and_then(|card| card.memory.due)
                .is_some_and(|due| due <= now)
    });
    let first = ready
        .or_else(|| practice.first().copied())
        .or_else(|| scheduled.first().copied());
    (first, count(scheduled.len() + practice.len()))
}

impl French {
    #[must_use]
    pub fn new(store: ModuleStore) -> Self {
        Self {
            files: DeckFiles::new(store.clone()),
            store,
        }
    }

    fn database(&self) -> Result<Database, FrenchError> {
        if !self.store.exists(DATABASE)? {
            self.store.write(DATABASE, b"")?;
        }
        Ok(Database::open(&self.store.root().join(DATABASE))?)
    }

    fn scan(&self) -> Result<Scan, FrenchError> {
        let mut scan = Scan::default();
        for text in self.files.read_all()? {
            let parsed = parse_french_deck(&text.text, &text.file);
            scan.errors.extend(parsed.errors);
            scan.files
                .entry(parsed.deck.clone())
                .or_default()
                .push(text.file.clone());
            scan.entries
                .extend(parsed.cards.into_iter().map(|card| Entry {
                    card,
                    deck: parsed.deck.clone(),
                    file: text.file.clone(),
                    tags: parsed.tags.clone(),
                }));
        }
        Ok(scan)
    }

    fn sync(&self, database: &Database, now: i64) -> Result<Scan, FrenchError> {
        let scan = self.scan()?;
        let records: Vec<CardRecord> = scan.entries.iter().map(Entry::record).collect();
        Repository::new(database).sync_cards(&records, now)?;
        Ok(scan)
    }

    fn context<'a>(
        database: &Database,
        scan: &'a Scan,
        preferences: &Preferences,
        today: Today,
    ) -> Result<Context<'a>, FrenchError> {
        let repository = Repository::new(database);
        let memory: BTreeMap<String, CardRecord> = repository
            .present_cards()?
            .into_iter()
            .map(|card| (card.id.clone(), card))
            .collect();
        let keys: BTreeMap<&str, String> = scan
            .entries
            .iter()
            .map(|entry| (entry.card.id.as_str(), entry.note_key()))
            .collect();
        let mut seen_today: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for id in repository.reviewed_between(today.start, today.end)? {
            if let Some(key) = keys.get(id.as_str()) {
                seen_today.entry(key.clone()).or_default().insert(id);
            }
        }
        let introduced = repository.new_cards_introduced(today.start, today.end)?;
        Ok(Context {
            scan,
            memory,
            seen_today,
            new_cards_left: preferences.new_cards_per_day.saturating_sub(introduced),
            today,
        })
    }

    pub fn overview(
        &self,
        preferences: &Preferences,
        today: Today,
        now: i64,
    ) -> Result<Overview, FrenchError> {
        let database = self.database()?;
        let scan = self.sync(&database, now)?;
        let context = Self::context(&database, &scan, preferences, today)?;
        let repository = Repository::new(&database);
        let mut unplayable = 0;
        let decks = scan
            .files
            .iter()
            .map(|(name, files)| {
                let input = context.input(Some(name), None);
                let full = build_session(Mode::Full, &input);
                let listen = build_session(Mode::Listen, &input);
                unplayable += full.unplayable;
                let notes: BTreeMap<&str, NoteType> = scan
                    .entries
                    .iter()
                    .filter(|entry| entry.deck == *name)
                    .map(|entry| (entry.card.note.french.as_str(), entry.card.note.note_type))
                    .collect();
                let words = notes
                    .values()
                    .filter(|note_type| **note_type == NoteType::Vocabulary)
                    .count();
                DeckSummary {
                    name: name.clone(),
                    files: files.clone(),
                    words: count(words),
                    phrases: count(notes.len() - words),
                    cards: count(input.cards.len()),
                    due: full.due,
                    new_cards: full.fresh,
                    listen: listen.due + listen.fresh,
                    minutes: estimate_minutes(full.due + full.fresh),
                }
            })
            .collect();
        Ok(Overview {
            decks,
            new_today: repository.new_cards_introduced(today.start, today.end)?,
            new_limit: preferences.new_cards_per_day,
            due_tomorrow: repository.due_between(today.end, today.end + SECONDS_PER_DAY)?,
            unplayable,
            errors: scan.errors,
        })
    }

    pub fn import(
        &self,
        file_name: &str,
        text: &str,
        now: i64,
    ) -> Result<ImportReport, FrenchError> {
        let file = deck_file_name(file_name)?;
        let parsed = parse_french_deck(text, &file);
        if parsed.cards.is_empty() {
            return Err(FrenchError::EmptyDeck(parsed.errors));
        }
        self.files.write(&file, text)?;
        self.sync(&self.database()?, now)?;
        let notes: BTreeSet<&str> = parsed
            .cards
            .iter()
            .map(|card| card.note.french.as_str())
            .collect();
        Ok(ImportReport {
            file,
            deck: parsed.deck.clone(),
            notes: count(notes.len()),
            cards: count(parsed.cards.len()),
            errors: parsed.errors,
        })
    }

    pub fn delete(&self, deck: &str, now: i64) -> Result<(), FrenchError> {
        let scan = self.scan()?;
        let files = scan
            .files
            .get(deck)
            .ok_or_else(|| FrenchError::MissingDeck(deck.to_owned()))?;
        for file in files {
            self.files.remove(file)?;
        }
        self.sync(&self.database()?, now)?;
        Ok(())
    }

    pub fn next(
        &self,
        session: Session<'_>,
        preferences: &Preferences,
        today: Today,
        now: i64,
    ) -> Result<Option<CardView>, FrenchError> {
        let mode = mode_of(session.mode)?;
        if let Some(sound) = session.sound.filter(|sound| !SOUNDS.contains(sound)) {
            return Err(FrenchError::Sound(sound.to_owned()));
        }
        let database = self.database()?;
        let scan = self.scan()?;
        let context = Self::context(&database, &scan, preferences, today)?;
        let plan = build_session(mode, &context.input(session.deck, session.sound));
        let (item, left) = pick(&plan, &context.memory, session.practiced, now);
        let Some(item) = item else {
            return Ok(None);
        };
        let Some(entry) = scan.entries.iter().find(|entry| entry.card.id == item.id) else {
            return Err(FrenchError::MissingCard(item.id.clone()));
        };
        let memory = context
            .memory
            .get(&item.id)
            .map_or_else(Memory::default, |card| card.memory.clone());
        Ok(Some(CardView {
            id: item.id.clone(),
            deck: entry.deck.clone(),
            note_key: item.note.clone(),
            kind: item.kind.name(),
            practice: item.practice,
            is_new: item.is_new,
            intervals: scheduler()?.intervals(&memory, now)?,
            left,
            note: note_view(&entry.card.note),
        }))
    }

    pub fn check(
        &self,
        id: &str,
        typed: &str,
        preferences: &Preferences,
    ) -> Result<DictationView, FrenchError> {
        let scan = self.scan()?;
        let entry = scan
            .entries
            .iter()
            .find(|entry| entry.card.id == id)
            .ok_or_else(|| FrenchError::MissingCard(id.to_owned()))?;
        let outcome = compare_dictation(
            &entry.card.note.markup(),
            typed,
            preferences.ignore_punctuation,
        );
        Ok(dictation_view(
            typed,
            &outcome,
            preferences.ignore_punctuation,
        ))
    }

    pub fn grade(
        &self,
        id: &str,
        grade: u8,
        elapsed_ms: i64,
        now: i64,
    ) -> Result<Graded, FrenchError> {
        let rating = Rating::from_grade(grade).ok_or(FrenchError::Rating(grade))?;
        let database = self.database()?;
        let repository = Repository::new(&database);
        let card = repository
            .card(id)?
            .ok_or_else(|| FrenchError::MissingCard(id.to_owned()))?;
        let after = scheduler()?.review(&card.memory, rating, now)?;
        let log = repository.record_review(&card, &after, rating, elapsed_ms, now)?;
        let due = after.due.unwrap_or(now);
        Ok(Graded {
            log,
            state: after.state.name().to_owned(),
            due,
            interval: due - now,
        })
    }

    pub fn undo(&self, log: i64) -> Result<(), FrenchError> {
        Repository::new(&self.database()?).undo_review(log)?;
        Ok(())
    }
}
