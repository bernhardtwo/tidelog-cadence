use std::collections::BTreeSet;
use std::fs;
use std::io::Read as _;
use std::path::PathBuf;

use cadence_core::routine::{
    Day, ROUTINE_FORMAT, ROUTINE_VERSION, RoutineError, RoutineFile, export_routines,
    parse_routines, serialize_routines,
};
use cadence_core::time::format_time_of_day;
use cadence_profile::{Problem, Profile};
use serde_json::{Value, json};

use crate::store::{Outcome, Store, StoreError, write_atomic};

pub const MAX_FILE_BYTES: u64 = 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum ToolError {
    #[error("{}", describe(.0))]
    Rejected(Vec<Problem>),
    #[error(transparent)]
    Routine(#[from] RoutineError),
    #[error("there is no routine with the id \"{id}\"")]
    UnknownRoutine { id: String },
    #[error("give either content or path, not both and not neither")]
    NeedsOneSource,
    #[error("could not read {path}: {message}")]
    Read { path: PathBuf, message: String },
    #[error("{path} is larger than {MAX_FILE_BYTES} bytes")]
    TooLarge { path: PathBuf },
    #[error("{path} is not UTF-8 text")]
    Encoding { path: PathBuf },
    #[error("{0}")]
    Store(String),
}

impl PartialEq for ToolError {
    fn eq(&self, other: &Self) -> bool {
        self.to_string() == other.to_string()
    }
}

impl From<StoreError> for ToolError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::Routine(error) => Self::Routine(error),
            other => Self::Store(other.to_string()),
        }
    }
}

fn describe(problems: &[Problem]) -> String {
    let mut message = "the routine was not saved:".to_owned();
    for problem in problems {
        message.push_str("\n  ");
        message.push_str(&problem.location);
        message.push_str(": ");
        message.push_str(&problem.message);
    }
    message
}

fn plural(count: usize, word: &str) -> String {
    if count == 1 {
        format!("{count} {word}")
    } else {
        format!("{count} {word}s")
    }
}

fn days_of(file: &RoutineFile) -> String {
    let days: BTreeSet<Day> = file
        .routines
        .iter()
        .flat_map(|routine| routine.days.iter().copied())
        .collect();
    if days.is_empty() {
        "no day".to_owned()
    } else {
        days.iter()
            .map(|day| day.key())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

pub struct Tools {
    store: Store,
}

impl Tools {
    #[must_use]
    pub const fn new(profile: Profile) -> Self {
        Self {
            store: Store::new(profile),
        }
    }

    pub fn list_routines(&self) -> Result<String, ToolError> {
        let file = export_routines(&self.store.template()?);
        let routines: Vec<Value> = file
            .routines
            .iter()
            .map(|routine| {
                json!({
                    "id": routine.id,
                    "name": routine.name,
                    "days": routine.days,
                    "blocks": routine.blocks.iter().map(|block| {
                        let mut line = block.name.clone();
                        if let Some(start) = block.start {
                            line.push(' ');
                            line.push_str(&format_time_of_day(start));
                        }
                        if let Some(minutes) = block.minutes {
                            line.push(' ');
                            line.push_str(&minutes.to_string());
                            line.push_str(" min");
                        }
                        line
                    }).collect::<Vec<_>>(),
                })
            })
            .collect();
        Ok(json!({ "routines": routines }).to_string())
    }

    pub fn create_routine(&self, routine: Value) -> Result<String, ToolError> {
        let name = routine
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let text = json!({
            "format": ROUTINE_FORMAT,
            "version": ROUTINE_VERSION,
            "routines": [routine],
        })
        .to_string();
        let file = parse_routines(&text)?;
        let app = self.save(&file)?;
        Ok(format!(
            "Saved routine \"{name}\" for {}{app}.",
            days_of(&file)
        ))
    }

    pub fn import_routine(
        &self,
        content: Option<String>,
        path: Option<String>,
    ) -> Result<String, ToolError> {
        let text = match (content, path) {
            (Some(content), None) => content,
            (None, Some(path)) => read_limited(PathBuf::from(path))?,
            _ => return Err(ToolError::NeedsOneSource),
        };
        let file = parse_routines(&text)?;
        let app = self.save(&file)?;
        Ok(format!(
            "Imported {} for {}{app}.",
            plural(file.routines.len(), "routine"),
            days_of(&file)
        ))
    }

    pub fn export_routine(
        &self,
        id: Option<String>,
        path: Option<String>,
    ) -> Result<String, ToolError> {
        let mut file = export_routines(&self.store.template()?);
        if let Some(id) = id {
            file.routines.retain(|routine| routine.id == id);
            if file.routines.is_empty() {
                return Err(ToolError::UnknownRoutine { id });
            }
        }
        let text = serialize_routines(&file)?;
        let Some(path) = path else {
            return Ok(text);
        };
        let target = PathBuf::from(path);
        write_atomic(&target, text.as_bytes())?;
        Ok(format!(
            "Wrote {} to {}.",
            plural(file.routines.len(), "routine"),
            target.display()
        ))
    }

    fn save(&self, file: &RoutineFile) -> Result<&'static str, ToolError> {
        match self.store.import(file)? {
            Outcome::SavedByApp => Ok(" in the running app"),
            Outcome::Saved => Ok(""),
            Outcome::Rejected(problems) => Err(ToolError::Rejected(problems)),
        }
    }
}

fn read_limited(path: PathBuf) -> Result<String, ToolError> {
    let read_error = |error: std::io::Error| ToolError::Read {
        path: path.clone(),
        message: error.to_string(),
    };
    let mut bytes = Vec::new();
    fs::File::open(&path)
        .map_err(read_error)?
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(read_error)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_FILE_BYTES {
        return Err(ToolError::TooLarge { path });
    }
    String::from_utf8(bytes).map_err(|_| ToolError::Encoding { path })
}
