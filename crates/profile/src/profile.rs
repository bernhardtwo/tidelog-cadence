use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

pub const BUNDLE_ID: &str = "app.tidelog.cadence";

#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("--profile needs a directory")]
    MissingProfileValue,
    #[error("this platform has no data directory; pass --profile <dir>")]
    NoDataDirectory,
    #[error("could not lock {path}: {source}")]
    Lock { path: PathBuf, source: io::Error },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    root: PathBuf,
}

#[derive(Debug)]
pub struct FileLock {
    _file: File,
}

impl Profile {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn default_root() -> Result<PathBuf, ProfileError> {
        dirs::data_dir()
            .map(|dir| dir.join(BUNDLE_ID))
            .ok_or(ProfileError::NoDataDirectory)
    }

    pub fn from_args<I, F>(args: I, default: F) -> Result<Self, ProfileError>
    where
        I: IntoIterator<Item = String>,
        F: FnOnce() -> Result<PathBuf, ProfileError>,
    {
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let value = if arg == "--profile" {
                args.next()
            } else if let Some(value) = arg.strip_prefix("--profile=") {
                Some(value.to_owned())
            } else {
                continue;
            };
            return value
                .filter(|value| !value.is_empty())
                .map(Self::new)
                .ok_or(ProfileError::MissingProfileValue);
        }
        default().map(Self::new)
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    #[must_use]
    pub fn core_dir(&self) -> PathBuf {
        self.root.join("core")
    }

    pub fn lock(&self, name: &str) -> Result<FileLock, ProfileError> {
        let dir = self.core_dir();
        let path = dir.join(format!("{name}.lock"));
        let error = |source| ProfileError::Lock {
            path: path.clone(),
            source,
        };
        fs::create_dir_all(&dir).map_err(error)?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(error)?;
        file.lock().map_err(error)?;
        Ok(FileLock { _file: file })
    }
}
