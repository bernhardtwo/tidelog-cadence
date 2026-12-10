use std::collections::BTreeSet;
use std::sync::{Arc, PoisonError, RwLock};

#[derive(Debug, Clone, Default)]
pub struct ModuleGate(Arc<RwLock<BTreeSet<String>>>);

#[derive(Debug, thiserror::Error)]
#[error("module gate lock poisoned")]
pub struct GatePoisoned;

impl<T> From<PoisonError<T>> for GatePoisoned {
    fn from(_: PoisonError<T>) -> Self {
        Self
    }
}

impl ModuleGate {
    #[must_use]
    pub fn is_enabled(&self, id: &str) -> bool {
        self.0.read().is_ok_and(|set| set.contains(id))
    }

    pub fn set(&self, id: &str, enabled: bool) -> Result<(), GatePoisoned> {
        let mut set = self.0.write()?;
        if enabled {
            set.insert(id.to_owned());
        } else {
            set.remove(id);
        }
        Ok(())
    }

    pub fn snapshot(&self) -> Result<Vec<String>, GatePoisoned> {
        Ok(self.0.read()?.iter().cloned().collect())
    }
}
