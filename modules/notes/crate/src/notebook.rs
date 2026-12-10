use cadence_host::{ModuleStore, StoreError};
use serde::{Deserialize, Serialize};

const FILE: &str = "notes.json";
const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub id: u64,
    pub text: String,
    pub created: i64,
    pub updated: i64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    next: u64,
    notes: Vec<Note>,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            version: VERSION,
            next: 1,
            notes: Vec::new(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum NotesError {
    #[error("a note needs some text")]
    Empty,
    #[error("there is no note {0}")]
    Missing(u64),
    #[error("notes were saved by a newer version ({0})")]
    Version(u32),
    #[error(transparent)]
    Store(#[from] StoreError),
}

pub struct Notebook {
    store: ModuleStore,
}

fn clean(text: &str) -> Result<String, NotesError> {
    let text = text.trim();
    if text.is_empty() {
        Err(NotesError::Empty)
    } else {
        Ok(text.to_owned())
    }
}

impl Notebook {
    #[must_use]
    pub fn new(store: ModuleStore) -> Self {
        Self { store }
    }

    fn load(&self) -> Result<Document, NotesError> {
        let document: Document = self.store.read_json(FILE)?.unwrap_or_default();
        if document.version != VERSION {
            return Err(NotesError::Version(document.version));
        }
        Ok(document)
    }

    fn save(&self, document: &Document) -> Result<(), NotesError> {
        self.store.write_json(FILE, document)?;
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<Note>, NotesError> {
        let mut notes = self.load()?.notes;
        notes.sort_by(|left, right| {
            right
                .created
                .cmp(&left.created)
                .then(right.id.cmp(&left.id))
        });
        Ok(notes)
    }

    pub fn add(&self, text: &str, now: i64) -> Result<Note, NotesError> {
        let text = clean(text)?;
        let mut document = self.load()?;
        let note = Note {
            id: document.next,
            text,
            created: now,
            updated: now,
        };
        document.next += 1;
        document.notes.push(note.clone());
        self.save(&document)?;
        Ok(note)
    }

    pub fn update(&self, id: u64, text: &str, now: i64) -> Result<Note, NotesError> {
        let text = clean(text)?;
        let mut document = self.load()?;
        let note = document
            .notes
            .iter_mut()
            .find(|note| note.id == id)
            .ok_or(NotesError::Missing(id))?;
        note.text = text;
        note.updated = now;
        let note = note.clone();
        self.save(&document)?;
        Ok(note)
    }

    pub fn remove(&self, id: u64) -> Result<(), NotesError> {
        let mut document = self.load()?;
        let before = document.notes.len();
        document.notes.retain(|note| note.id != id);
        if document.notes.len() == before {
            return Err(NotesError::Missing(id));
        }
        self.save(&document)
    }
}
