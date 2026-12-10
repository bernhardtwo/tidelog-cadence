use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("path {0} escapes the store")]
    Escape(PathBuf),
    #[error("io error on {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("invalid json in {path}: {source}")]
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleStore {
    root: PathBuf,
}

fn io_error(path: &Path) -> impl FnOnce(std::io::Error) -> StoreError + '_ {
    move |source| StoreError::Io {
        path: path.to_path_buf(),
        source,
    }
}

impl ModuleStore {
    pub(crate) fn new(root: PathBuf) -> Self {
        Self { root }
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn resolve(&self, relative: &Path) -> Result<PathBuf, StoreError> {
        let clean = relative
            .components()
            .all(|component| matches!(component, Component::Normal(_)));
        if !clean || relative.as_os_str().is_empty() {
            return Err(StoreError::Escape(relative.to_path_buf()));
        }
        Ok(self.root.join(relative))
    }

    fn ensure_inside(&self, relative: &Path, existing: &Path) -> Result<(), StoreError> {
        let real_root = fs::canonicalize(&self.root).map_err(io_error(&self.root))?;
        let real = fs::canonicalize(existing).map_err(io_error(existing))?;
        if real.starts_with(real_root) {
            Ok(())
        } else {
            Err(StoreError::Escape(relative.to_path_buf()))
        }
    }

    fn existing_target(&self, relative: &Path) -> Result<Option<PathBuf>, StoreError> {
        let target = self.resolve(relative)?;
        match fs::symlink_metadata(&target) {
            Ok(_) => {
                self.ensure_inside(relative, &target)?;
                Ok(Some(target))
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                if let Some(parent) = target.parent().filter(|parent| parent.exists())
                    && self.root.exists()
                {
                    self.ensure_inside(relative, parent)?;
                }
                Ok(None)
            }
            Err(source) => Err(StoreError::Io {
                path: target,
                source,
            }),
        }
    }

    pub fn write(&self, relative: impl AsRef<Path>, bytes: &[u8]) -> Result<PathBuf, StoreError> {
        let relative = relative.as_ref();
        let target = self.resolve(relative)?;
        let parent = target.parent().unwrap_or(&self.root).to_path_buf();
        fs::create_dir_all(&parent).map_err(io_error(&parent))?;
        self.ensure_inside(relative, &parent)?;
        let file_name = target
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        let staging = parent.join(format!(".{file_name}.tmp"));
        fs::write(&staging, bytes).map_err(io_error(&staging))?;
        fs::rename(&staging, &target).map_err(io_error(&target))?;
        Ok(target)
    }

    pub fn read(&self, relative: impl AsRef<Path>) -> Result<Vec<u8>, StoreError> {
        let relative = relative.as_ref();
        let target = self.resolve(relative)?;
        match self.existing_target(relative)? {
            Some(path) => fs::read(&path).map_err(io_error(&path)),
            None => Err(StoreError::Io {
                path: target,
                source: std::io::Error::from(ErrorKind::NotFound),
            }),
        }
    }

    pub fn read_optional(&self, relative: impl AsRef<Path>) -> Result<Option<Vec<u8>>, StoreError> {
        match self.existing_target(relative.as_ref())? {
            Some(path) => fs::read(&path).map(Some).map_err(io_error(&path)),
            None => Ok(None),
        }
    }

    pub fn exists(&self, relative: impl AsRef<Path>) -> Result<bool, StoreError> {
        Ok(self.existing_target(relative.as_ref())?.is_some())
    }

    pub fn remove(&self, relative: impl AsRef<Path>) -> Result<(), StoreError> {
        match self.existing_target(relative.as_ref())? {
            Some(path) => fs::remove_file(&path).map_err(io_error(&path)),
            None => Ok(()),
        }
    }

    pub fn list(&self, relative: impl AsRef<Path>) -> Result<Vec<String>, StoreError> {
        let Some(dir) = self.existing_target(relative.as_ref())? else {
            return Ok(Vec::new());
        };
        let mut names = Vec::new();
        for entry in fs::read_dir(&dir).map_err(io_error(&dir))? {
            let entry = entry.map_err(io_error(&dir))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with('.') {
                names.push(name);
            }
        }
        names.sort();
        Ok(names)
    }

    pub fn write_json<T: Serialize>(
        &self,
        relative: impl AsRef<Path>,
        value: &T,
    ) -> Result<PathBuf, StoreError> {
        let relative = relative.as_ref();
        let bytes = serde_json::to_vec(value).map_err(|source| StoreError::Json {
            path: relative.to_path_buf(),
            source,
        })?;
        self.write(relative, &bytes)
    }

    pub fn read_json<T: DeserializeOwned>(
        &self,
        relative: impl AsRef<Path>,
    ) -> Result<Option<T>, StoreError> {
        let relative = relative.as_ref();
        self.read_optional(relative)?
            .map(|bytes| {
                serde_json::from_slice(&bytes).map_err(|source| StoreError::Json {
                    path: relative.to_path_buf(),
                    source,
                })
            })
            .transpose()
    }
}
