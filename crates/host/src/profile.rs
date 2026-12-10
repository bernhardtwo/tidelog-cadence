pub use cadence_profile::{BUNDLE_ID, Profile, ProfileError};

use crate::store::ModuleStore;

pub trait ProfileStores {
    fn core_store(&self) -> ModuleStore;
    fn module_store(&self, id: &str) -> ModuleStore;
}

impl ProfileStores for Profile {
    fn core_store(&self) -> ModuleStore {
        ModuleStore::new(self.core_dir())
    }

    fn module_store(&self, id: &str) -> ModuleStore {
        ModuleStore::new(self.root().join("modules").join(id))
    }
}
