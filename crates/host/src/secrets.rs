use std::fmt::Debug;
use std::sync::Arc;

use crate::profile::BUNDLE_ID;

pub const SECRET_SERVICE: &str = BUNDLE_ID;
const MAX_KEY: usize = 64;

#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    #[error("invalid secret key {0:?}")]
    InvalidKey(String),
    #[error("the credential store failed: {0}")]
    Backend(String),
}

pub trait SecretBackend: Send + Sync + Debug {
    fn get(&self, service: &str, account: &str) -> Result<Option<String>, SecretError>;
    fn set(&self, service: &str, account: &str, secret: &str) -> Result<(), SecretError>;
    fn delete(&self, service: &str, account: &str) -> Result<(), SecretError>;
}

#[derive(Debug, Default)]
pub struct KeyringSecrets;

fn keyring_entry(service: &str, account: &str) -> Result<keyring::Entry, SecretError> {
    keyring::Entry::new(service, account).map_err(|error| SecretError::Backend(error.to_string()))
}

impl SecretBackend for KeyringSecrets {
    fn get(&self, service: &str, account: &str) -> Result<Option<String>, SecretError> {
        match keyring_entry(service, account)?.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(SecretError::Backend(error.to_string())),
        }
    }

    fn set(&self, service: &str, account: &str, secret: &str) -> Result<(), SecretError> {
        keyring_entry(service, account)?
            .set_password(secret)
            .map_err(|error| SecretError::Backend(error.to_string()))
    }

    fn delete(&self, service: &str, account: &str) -> Result<(), SecretError> {
        match keyring_entry(service, account)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(SecretError::Backend(error.to_string())),
        }
    }
}

#[cfg(feature = "test-support")]
type Entries = std::collections::BTreeMap<(String, String), String>;

#[cfg(feature = "test-support")]
#[derive(Debug, Default)]
pub struct MemorySecrets {
    entries: std::sync::Mutex<Entries>,
}

#[cfg(feature = "test-support")]
impl MemorySecrets {
    fn entries(&self) -> std::sync::MutexGuard<'_, Entries> {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    #[must_use]
    pub fn accounts(&self) -> Vec<(String, String)> {
        self.entries().keys().cloned().collect()
    }
}

#[cfg(feature = "test-support")]
impl SecretBackend for MemorySecrets {
    fn get(&self, service: &str, account: &str) -> Result<Option<String>, SecretError> {
        Ok(self
            .entries()
            .get(&(service.to_owned(), account.to_owned()))
            .cloned())
    }

    fn set(&self, service: &str, account: &str, secret: &str) -> Result<(), SecretError> {
        self.entries()
            .insert((service.to_owned(), account.to_owned()), secret.to_owned());
        Ok(())
    }

    fn delete(&self, service: &str, account: &str) -> Result<(), SecretError> {
        self.entries()
            .remove(&(service.to_owned(), account.to_owned()));
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct SecretStore {
    module: String,
    backend: Arc<dyn SecretBackend>,
}

fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= MAX_KEY
        && key.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'-'
        })
}

impl SecretStore {
    pub(crate) fn new(module: &str, backend: Arc<dyn SecretBackend>) -> Self {
        Self {
            module: module.to_owned(),
            backend,
        }
    }

    #[cfg(feature = "test-support")]
    #[must_use]
    pub fn in_memory(module: &str) -> Self {
        Self::new(module, Arc::new(MemorySecrets::default()))
    }

    fn account(&self, key: &str) -> Result<String, SecretError> {
        if valid_key(key) {
            Ok(format!("{}/{key}", self.module))
        } else {
            Err(SecretError::InvalidKey(key.to_owned()))
        }
    }

    pub fn get(&self, key: &str) -> Result<Option<String>, SecretError> {
        self.backend.get(SECRET_SERVICE, &self.account(key)?)
    }

    pub fn set(&self, key: &str, secret: &str) -> Result<(), SecretError> {
        self.backend
            .set(SECRET_SERVICE, &self.account(key)?, secret)
    }

    pub fn delete(&self, key: &str) -> Result<(), SecretError> {
        self.backend.delete(SECRET_SERVICE, &self.account(key)?)
    }
}
