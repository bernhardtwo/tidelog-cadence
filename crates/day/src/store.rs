use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use cadence_core::document::DocumentError;
use cadence_core::planner::DayProgress;
use cadence_core::progress_json::{parse_progress, serialize_progress};
use cadence_core::time::Date;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("cannot read {}: {source}", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("cannot write {}: {source}", path.display())]
    Write { path: PathBuf, source: io::Error },
    #[error("{}: {source}", path.display())]
    Corrupt {
        path: PathBuf,
        source: DocumentError,
    },
    #[error("cannot encode the progress of {date}: {source}")]
    Encode { date: Date, source: DocumentError },
}

pub trait ProgressStore: Send {
    fn load(&self, date: Date) -> Result<Option<DayProgress>, StoreError>;
    fn save(&mut self, date: Date, progress: &DayProgress) -> Result<(), StoreError>;
}

#[derive(Debug, Clone)]
pub struct FileProgressStore {
    directory: PathBuf,
}

impl FileProgressStore {
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    #[must_use]
    pub fn path_for(&self, date: Date) -> PathBuf {
        self.directory.join(format!("{date}.json"))
    }

    fn write_atomically(path: &Path, text: &str) -> io::Result<()> {
        let mut temporary = path.as_os_str().to_owned();
        temporary.push(".tmp");
        let temporary = PathBuf::from(temporary);
        fs::write(&temporary, text)?;
        fs::File::open(&temporary)?.sync_all()?;
        fs::rename(&temporary, path).inspect_err(|_| {
            let _ = fs::remove_file(&temporary);
        })
    }
}

impl ProgressStore for FileProgressStore {
    fn load(&self, date: Date) -> Result<Option<DayProgress>, StoreError> {
        let path = self.path_for(date);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(StoreError::Read { path, source }),
        };
        parse_progress(&text)
            .map(Some)
            .map_err(|source| StoreError::Corrupt { path, source })
    }

    fn save(&mut self, date: Date, progress: &DayProgress) -> Result<(), StoreError> {
        let text =
            serialize_progress(progress).map_err(|source| StoreError::Encode { date, source })?;
        let path = self.path_for(date);
        fs::create_dir_all(&self.directory)
            .and_then(|()| Self::write_atomically(&path, &text))
            .map_err(|source| StoreError::Write { path, source })
    }
}

#[derive(Debug, Clone, Default)]
pub struct MemoryProgressStore {
    days: Arc<Mutex<BTreeMap<Date, DayProgress>>>,
}

impl ProgressStore for MemoryProgressStore {
    fn load(&self, date: Date) -> Result<Option<DayProgress>, StoreError> {
        let days = self.days.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(days.get(&date).cloned())
    }

    fn save(&mut self, date: Date, progress: &DayProgress) -> Result<(), StoreError> {
        let mut days = self.days.lock().unwrap_or_else(PoisonError::into_inner);
        days.insert(date, progress.clone());
        Ok(())
    }
}
