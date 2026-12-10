use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use cadence_core::routine::{RoutineError, RoutineFile, import_routines, serialize_routines};
use cadence_core::template_json::{
    DEFAULT_TEMPLATE, TemplateDocument, TemplateError, parse_template, serialize_template,
};
use cadence_profile::{InstanceError, Problem, Profile, ProfileError, Reply, Request, send};

const TEMPLATE_FILE: &str = "template.json";
const TEMPLATE_LOCK: &str = "template";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    SavedByApp,
    Saved,
    Rejected(Vec<Problem>),
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("could not read {path}: {source}")]
    Read { path: PathBuf, source: io::Error },
    #[error("could not write {path}: {source}")]
    Write { path: PathBuf, source: io::Error },
    #[error("{path} is not UTF-8")]
    Encoding { path: PathBuf },
    #[error(transparent)]
    Template(#[from] TemplateError),
    #[error(transparent)]
    Routine(#[from] RoutineError),
    #[error(transparent)]
    Profile(#[from] ProfileError),
    #[error(transparent)]
    Instance(#[from] InstanceError),
    #[error("the running app could not save the routine: {0}")]
    App(String),
    #[error("could not write the template: {0}")]
    Serialize(String),
}

pub struct Store {
    profile: Profile,
}

pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    let write_error = |source| StoreError::Write {
        path: path.to_owned(),
        source,
    };
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(write_error)?;
    let name = path
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let staging = parent.join(format!(".{name}.tmp"));
    fs::write(&staging, bytes).map_err(write_error)?;
    fs::rename(&staging, path).map_err(write_error)
}

fn problems(error: RoutineError) -> Result<Vec<Problem>, StoreError> {
    match error {
        RoutineError::Invalid(issues) => Ok(issues
            .into_iter()
            .map(|issue| Problem {
                location: issue.location,
                message: issue.problem.to_string(),
            })
            .collect()),
        other => Err(other.into()),
    }
}

impl Store {
    #[must_use]
    pub const fn new(profile: Profile) -> Self {
        Self { profile }
    }

    fn template_path(&self) -> PathBuf {
        self.profile.core_dir().join(TEMPLATE_FILE)
    }

    pub fn template(&self) -> Result<TemplateDocument, StoreError> {
        let path = self.template_path();
        let text = match fs::read(&path) {
            Ok(bytes) => {
                String::from_utf8(bytes).map_err(|_| StoreError::Encoding { path: path.clone() })?
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => DEFAULT_TEMPLATE.to_owned(),
            Err(source) => return Err(StoreError::Read { path, source }),
        };
        Ok(parse_template(&text)?)
    }

    pub fn import(&self, file: &RoutineFile) -> Result<Outcome, StoreError> {
        let request = Request::ImportRoutines {
            routines: serialize_routines(file)?,
        };
        match send(&self.profile, &request)? {
            Some(Reply::Imported { .. } | Reply::Done) => return Ok(Outcome::SavedByApp),
            Some(Reply::Rejected { issues }) => return Ok(Outcome::Rejected(issues)),
            Some(Reply::Failed { message }) => return Err(StoreError::App(message)),
            None => {}
        }
        let _lock = self.profile.lock(TEMPLATE_LOCK)?;
        let imported = match import_routines(&self.template()?, file) {
            Ok(imported) => imported,
            Err(error) => return Ok(Outcome::Rejected(problems(error)?)),
        };
        let text = serialize_template(&imported)
            .map_err(|error| StoreError::Serialize(error.to_string()))?;
        write_atomic(&self.template_path(), text.as_bytes())?;
        Ok(Outcome::Saved)
    }
}
