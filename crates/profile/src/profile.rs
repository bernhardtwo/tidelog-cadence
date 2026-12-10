use std::fs::{self, DirBuilder, File, OpenOptions, Permissions};
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

const PRIVATE_DIR: u32 = 0o700;
const PRIVATE_FILE: u32 = 0o600;

pub(crate) fn private_core_dir(profile: &Profile) -> io::Result<PathBuf> {
    let dir = profile.core_dir();
    DirBuilder::new()
        .recursive(true)
        .mode(PRIVATE_DIR)
        .create(&dir)?;
    fs::set_permissions(&dir, Permissions::from_mode(PRIVATE_DIR))?;
    Ok(dir)
}

pub(crate) fn private_file(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(PRIVATE_FILE)
        .open(path)?;
    file.set_permissions(Permissions::from_mode(PRIVATE_FILE))?;
    Ok(file)
}

pub(crate) fn make_private(path: &Path) -> io::Result<()> {
    fs::set_permissions(path, Permissions::from_mode(PRIVATE_FILE))
}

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
        let path = self.core_dir().join(format!("{name}.lock"));
        let error = |source| ProfileError::Lock {
            path: path.clone(),
            source,
        };
        private_core_dir(self).map_err(error)?;
        let file = private_file(&path).map_err(error)?;
        file.lock().map_err(error)?;
        Ok(FileLock { _file: file })
    }
}
