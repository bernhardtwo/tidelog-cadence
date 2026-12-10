use std::fmt::Debug;
use std::sync::Arc;

use crate::secrets::{KeyringSecrets, SecretBackend};
use crate::sidecar::{SidecarLauncher, SystemSidecars};

#[derive(Debug, thiserror::Error)]
#[error("could not open the browser: {0}")]
pub struct OpenError(pub String);

pub trait Opener: Send + Sync + Debug {
    fn open(&self, url: &str) -> Result<(), OpenError>;
}

#[derive(Debug, Default)]
pub struct SystemOpener;

impl Opener for SystemOpener {
    fn open(&self, url: &str) -> Result<(), OpenError> {
        open::that_detached(url).map_err(|error| OpenError(error.to_string()))
    }
}

#[cfg(feature = "test-support")]
#[derive(Debug, Default)]
pub struct RecordingOpener {
    opened: std::sync::Mutex<Vec<String>>,
}

#[cfg(feature = "test-support")]
impl RecordingOpener {
    #[must_use]
    pub fn opened(&self) -> Vec<String> {
        self.opened.lock().map_or_else(
            |poisoned| poisoned.into_inner().clone(),
            |opened| opened.clone(),
        )
    }
}

#[cfg(feature = "test-support")]
impl Opener for RecordingOpener {
    fn open(&self, url: &str) -> Result<(), OpenError> {
        self.opened
            .lock()
            .map_err(|_| OpenError("recording opener lock poisoned".to_owned()))?
            .push(url.to_owned());
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct HostBackends {
    pub secrets: Arc<dyn SecretBackend>,
    pub opener: Arc<dyn Opener>,
    pub sidecars: Arc<dyn SidecarLauncher>,
}

impl HostBackends {
    #[must_use]
    pub fn system() -> Self {
        Self {
            secrets: Arc::new(KeyringSecrets),
            opener: Arc::new(SystemOpener),
            sidecars: Arc::new(SystemSidecars::next_to_executable()),
        }
    }

    #[cfg(feature = "test-support")]
    #[must_use]
    pub fn fake() -> Self {
        Self {
            secrets: Arc::new(crate::secrets::MemorySecrets::default()),
            opener: Arc::new(RecordingOpener::default()),
            sidecars: Arc::new(crate::sidecar::RecordingSidecars::default()),
        }
    }
}
