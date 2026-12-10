use cadence_host::{HostError, InstanceError, OpenError, ProfileError};
use cadence_manifest::ManifestError;

use crate::documents::DocumentsError;
use crate::platform::PlatformError;
use crate::routines::RoutineFileError;
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Manifest(#[from] ManifestError),
    #[error(transparent)]
    Host(#[from] HostError),
    #[error(transparent)]
    Profile(#[from] ProfileError),
    #[error(transparent)]
    Instance(#[from] InstanceError),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
    #[error(transparent)]
    Documents(#[from] DocumentsError),
    #[error(transparent)]
    Platform(#[from] PlatformError),
    #[error(transparent)]
    Open(#[from] OpenError),
    #[error(transparent)]
    Routines(#[from] RoutineFileError),
}

impl Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
