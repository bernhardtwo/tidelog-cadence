use std::collections::BTreeSet;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use cadence_core::routine::{
    Day, RoutineError, RoutineFile, export_routines, import_routines, parse_routines,
    serialize_routines,
};
use cadence_core::template_json::TemplateDocument;
use cadence_profile::{Problem, Reply};
use serde::Serialize;
use tauri::{AppHandle, Emitter as _, Manager as _, Runtime, State};

use crate::day::Day as DayState;
use crate::documents::{Documents, TemplateIssue, Updated};
use crate::error::AppError;
use crate::platform::Platform;

pub const MAX_ROUTINE_FILE_BYTES: u64 = 1024 * 1024;
pub const SUGGESTED_FILE_NAME: &str = "routines.tidelog-routine.json";
pub const TEMPLATE_CHANGED: &str = "template-changed";

#[derive(Debug, thiserror::Error)]
pub enum RoutineFileError {
    #[error("could not read {path}: {message}")]
    Read { path: PathBuf, message: String },
    #[error("{path} is larger than {MAX_ROUTINE_FILE_BYTES} bytes")]
    TooLarge { path: PathBuf },
    #[error("{path} is not UTF-8 text")]
    Encoding { path: PathBuf },
    #[error("could not write {path}: {message}")]
    Write { path: PathBuf, message: String },
    #[error("there is no routine file waiting to be imported")]
    NothingPending,
    #[error(transparent)]
    Routine(#[from] RoutineError),
}

#[derive(Default)]
pub struct PendingImport(Mutex<Option<RoutineFile>>);

impl PendingImport {
    fn replace(&self, file: Option<RoutineFile>) -> Option<RoutineFile> {
        std::mem::replace(
            &mut *self.0.lock().unwrap_or_else(PoisonError::into_inner),
            file,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutineSummary {
    pub id: String,
    pub name: String,
    pub days: Vec<Day>,
    pub blocks: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    pub file_name: String,
    pub routines: Vec<RoutineSummary>,
    pub replaced_days: Vec<Day>,
    pub new_activities: Vec<String>,
    pub issues: Vec<TemplateIssue>,
}

pub fn read_routine_file(path: &Path) -> Result<RoutineFile, RoutineFileError> {
    let read_error = |error: std::io::Error| RoutineFileError::Read {
        path: path.to_owned(),
        message: error.to_string(),
    };
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(read_error)?
        .take(MAX_ROUTINE_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(read_error)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_ROUTINE_FILE_BYTES {
        return Err(RoutineFileError::TooLarge {
            path: path.to_owned(),
        });
    }
    let text = String::from_utf8(bytes).map_err(|_| RoutineFileError::Encoding {
        path: path.to_owned(),
    })?;
    Ok(parse_routines(&text)?)
}

fn issues_of(error: RoutineError) -> Result<Vec<TemplateIssue>, RoutineError> {
    match error {
        RoutineError::Invalid(issues) => Ok(issues
            .into_iter()
            .map(|issue| TemplateIssue {
                location: issue.location,
                message: issue.problem.to_string(),
            })
            .collect()),
        other => Err(other),
    }
}

pub fn preview(
    template: &TemplateDocument,
    file: &RoutineFile,
    file_name: String,
) -> Result<ImportPreview, RoutineError> {
    let (issues, imported) = match import_routines(template, file) {
        Ok(imported) => (Vec::new(), Some(imported)),
        Err(error) => (issues_of(error)?, None),
    };
    let days: BTreeSet<Day> = file
        .routines
        .iter()
        .flat_map(|routine| routine.days.iter().copied())
        .collect();
    let known: BTreeSet<&str> = template
        .activities
        .iter()
        .map(|activity| activity.id.as_str())
        .collect();
    Ok(ImportPreview {
        file_name,
        routines: file
            .routines
            .iter()
            .map(|routine| RoutineSummary {
                id: routine.id.clone(),
                name: routine.name.clone(),
                days: routine.days.clone(),
                blocks: routine.blocks.len(),
            })
            .collect(),
        replaced_days: days
            .into_iter()
            .filter(|day| template.week.days[day.index()].is_some())
            .collect(),
        new_activities: imported.map_or_else(Vec::new, |imported| {
            imported
                .activities
                .into_iter()
                .filter(|activity| !known.contains(activity.id.as_str()))
                .map(|activity| activity.name)
                .collect()
        }),
        issues,
    })
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

#[tauri::command]
pub async fn routine_import_pick(
    documents: State<'_, Documents>,
    platform: State<'_, Platform>,
    pending: State<'_, PendingImport>,
) -> Result<Option<ImportPreview>, AppError> {
    let files = Arc::clone(&platform.files);
    let picked = tauri::async_runtime::spawn_blocking(move || files.pick_open()).await?;
    pending.replace(None);
    let Some(path) = picked else {
        return Ok(None);
    };
    let file = read_routine_file(&path)?;
    let shown =
        preview(&documents.template()?, &file, file_name(&path)).map_err(RoutineFileError::from)?;
    pending.replace(Some(file));
    Ok(Some(shown))
}

pub enum Applied {
    Done,
    Rejected(Vec<TemplateIssue>),
}

pub fn apply_import(
    documents: &Documents,
    day: &DayState,
    file: &RoutineFile,
) -> Result<Applied, AppError> {
    match documents.update_template(|template| import_routines(template, file))? {
        Ok(imported) => {
            day.with(|controller| controller.set_document(Some(imported), None));
            Ok(Applied::Done)
        }
        Err(Updated::Invalid(issues)) => Ok(Applied::Rejected(issues)),
        Err(Updated::Refused(error)) => Ok(Applied::Rejected(
            issues_of(error).map_err(RoutineFileError::from)?,
        )),
    }
}

#[tauri::command]
pub fn routine_import_confirm<R: Runtime>(
    app: AppHandle<R>,
    documents: State<'_, Documents>,
    day: State<'_, DayState>,
    pending: State<'_, PendingImport>,
) -> Result<Vec<TemplateIssue>, AppError> {
    let Some(file) = pending.replace(None) else {
        return Err(RoutineFileError::NothingPending.into());
    };
    match apply_import(&documents, &day, &file)? {
        Applied::Done => {
            let _ = app.emit(TEMPLATE_CHANGED, ());
            Ok(Vec::new())
        }
        Applied::Rejected(issues) => {
            pending.replace(Some(file));
            Ok(issues)
        }
    }
}

pub fn remote_import<R: Runtime>(app: &AppHandle<R>, text: &str) -> Reply {
    let failed = |message: String| Reply::Failed { message };
    let file = match parse_routines(text) {
        Ok(file) => file,
        Err(error) => return failed(error.to_string()),
    };
    let documents = app.state::<Documents>();
    let day = app.state::<DayState>();
    match apply_import(&documents, &day, &file) {
        Ok(Applied::Done) => {
            let _ = app.emit(TEMPLATE_CHANGED, ());
            let mut days: Vec<Day> = file
                .routines
                .iter()
                .flat_map(|routine| routine.days.iter().copied())
                .collect();
            days.sort_unstable();
            Reply::Imported {
                days: days.iter().map(|day| day.key().to_owned()).collect(),
            }
        }
        Ok(Applied::Rejected(issues)) => Reply::Rejected {
            issues: issues
                .into_iter()
                .map(|issue| Problem {
                    location: issue.location,
                    message: issue.message,
                })
                .collect(),
        },
        Err(error) => failed(error.to_string()),
    }
}

#[tauri::command]
pub fn routine_import_cancel(pending: State<'_, PendingImport>) {
    pending.replace(None);
}

#[tauri::command]
pub async fn routine_export(
    documents: State<'_, Documents>,
    platform: State<'_, Platform>,
) -> Result<Option<String>, AppError> {
    let text = serialize_routines(&export_routines(&documents.template()?))
        .map_err(RoutineFileError::from)?;
    let files = Arc::clone(&platform.files);
    let picked =
        tauri::async_runtime::spawn_blocking(move || files.pick_save(SUGGESTED_FILE_NAME)).await?;
    let Some(path) = picked else {
        return Ok(None);
    };
    fs::write(&path, text).map_err(|error| RoutineFileError::Write {
        path: path.clone(),
        message: error.to_string(),
    })?;
    Ok(Some(file_name(&path)))
}
