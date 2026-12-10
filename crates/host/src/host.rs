use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};

use cadence_manifest::{ModuleManifest, Permission, SettingValue};
use serde::{Deserialize, Serialize};
use tauri::ipc::{CapabilityBuilder, Invoke};
use tauri::{Manager, Runtime};

use crate::events::{CoreEvent, EventBus, EventSubscriber, ModuleEvents};
use crate::gate::{GatePoisoned, ModuleGate};
use crate::http::{HttpError, ScopedHttp};
use crate::loopback::{LoopbackError, OAuthRedirect};
use crate::opener::{HostBackends, OpenError, Opener};
use crate::profile::{Profile, ProfileStores as _};
use crate::secrets::{SecretError, SecretStore};
use crate::sidecar::{Sidecar, SidecarError, SidecarLauncher};
use crate::store::{ModuleStore, StoreError};

pub const MAIN_WINDOW: &str = "main";
const STATE_VERSION: u32 = 1;
const STATE_FILE: &str = "modules.json";

#[derive(Debug, thiserror::Error)]
pub enum HostError {
    #[error("unknown module {0}")]
    UnknownModule(String),
    #[error("tauri refused the capability: {0}")]
    Tauri(#[from] tauri::Error),
    #[error(transparent)]
    Store(StoreError),
    #[error("corrupt module state: {0}")]
    Corrupt(String),
    #[error("module state version {0} is newer than this app")]
    UnsupportedVersion(u32),
    #[error("module {id} has no setting {key} that accepts this value")]
    InvalidSetting { id: String, key: String },
    #[error(transparent)]
    Http(#[from] HttpError),
    #[error(transparent)]
    Secret(#[from] SecretError),
    #[error(transparent)]
    Open(#[from] OpenError),
    #[error(transparent)]
    Loopback(#[from] LoopbackError),
    #[error("module {0} has no sidecar permission")]
    SidecarNotAllowed(String),
    #[error(transparent)]
    Sidecar(#[from] SidecarError),
    #[error("module state lock poisoned")]
    Poisoned,
}

impl From<StoreError> for HostError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::Json { source, .. } => Self::Corrupt(source.to_string()),
            other => Self::Store(other),
        }
    }
}

impl From<GatePoisoned> for HostError {
    fn from(_: GatePoisoned) -> Self {
        Self::Poisoned
    }
}

impl<T> From<PoisonError<T>> for HostError {
    fn from(_: PoisonError<T>) -> Self {
        Self::Poisoned
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EnabledState {
    version: u32,
    enabled: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SettingsState {
    version: u32,
    values: BTreeMap<String, SettingValue>,
}

type DisableHandler = Arc<dyn Fn() + Send + Sync>;

#[derive(Clone, Default)]
struct DisableHandlers(Arc<Mutex<BTreeMap<String, Vec<DisableHandler>>>>);

impl std::fmt::Debug for DisableHandlers {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("DisableHandlers")
    }
}

impl DisableHandlers {
    fn add(&self, id: &str, handler: DisableHandler) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(id.to_owned())
            .or_default()
            .push(handler);
    }

    fn run(&self, id: &str) {
        let handlers = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(id)
            .cloned()
            .unwrap_or_default();
        for handler in handlers {
            handler();
        }
    }
}

#[derive(Debug, Clone)]
pub struct ModuleContext {
    manifest: Arc<ModuleManifest>,
    store: ModuleStore,
    http: ScopedHttp,
    gate: ModuleGate,
    events: EventSubscriber,
    core: ModuleStore,
    secrets: SecretStore,
    opener: Arc<dyn Opener>,
    sidecars: Arc<dyn SidecarLauncher>,
    disable_handlers: DisableHandlers,
}

impl ModuleContext {
    #[must_use]
    pub fn id(&self) -> &str {
        &self.manifest.id
    }

    #[must_use]
    pub fn manifest(&self) -> &ModuleManifest {
        &self.manifest
    }

    #[must_use]
    pub fn store(&self) -> &ModuleStore {
        &self.store
    }

    #[must_use]
    pub fn http(&self) -> &ScopedHttp {
        &self.http
    }

    #[must_use]
    pub fn secrets(&self) -> &SecretStore {
        &self.secrets
    }

    pub fn open_external(&self, url: &str) -> Result<(), HostError> {
        let url = self.http.check(url)?;
        self.opener.open(url.as_str())?;
        Ok(())
    }

    pub fn sidecar(&self) -> Result<Sidecar, HostError> {
        match &self.manifest.sidecar {
            Some(binary) if self.manifest.has_permission(Permission::Sidecar) => {
                Ok(self.sidecars.launch(binary)?)
            }
            _ => Err(HostError::SidecarNotAllowed(self.manifest.id.clone())),
        }
    }

    pub async fn oauth_loopback(&self, port: u16, path: &str) -> Result<OAuthRedirect, HostError> {
        Ok(OAuthRedirect::bind(port, path).await?)
    }

    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.gate.is_enabled(&self.manifest.id)
    }

    pub fn settings(&self) -> Result<BTreeMap<String, SettingValue>, HostError> {
        let mut values = self.manifest.default_settings();
        let stored = read_settings(&self.core, &self.manifest.id)?;
        for (key, value) in stored.values {
            if self
                .manifest
                .setting(&key)
                .is_some_and(|setting| setting.accepts(&value))
            {
                values.insert(key, value);
            }
        }
        Ok(values)
    }

    #[must_use]
    pub fn events(&self) -> ModuleEvents {
        self.events.subscribe(&self.manifest.id)
    }

    pub fn on_event<F>(&self, handler: F)
    where
        F: Fn(CoreEvent) + Send + 'static,
    {
        let mut events = self.events();
        tauri::async_runtime::spawn(async move {
            while let Some(event) = events.next().await {
                handler(event);
            }
        });
    }

    pub fn on_disable<F>(&self, handler: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        self.disable_handlers
            .add(&self.manifest.id, Arc::new(handler));
    }

    pub fn gated<R, H>(&self, handler: H) -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static
    where
        R: Runtime,
        H: Fn(Invoke<R>) -> bool + Send + Sync + 'static,
    {
        let gate = self.gate.clone();
        let id = self.manifest.id.clone();
        move |invoke| {
            if gate.is_enabled(&id) {
                handler(invoke)
            } else {
                invoke.resolver.reject(format!("module {id} is disabled"));
                true
            }
        }
    }
}

fn settings_path(id: &str) -> String {
    format!("settings/{id}.json")
}

fn read_settings(core: &ModuleStore, id: &str) -> Result<SettingsState, HostError> {
    let state: SettingsState = core.read_json(settings_path(id))?.unwrap_or(SettingsState {
        version: STATE_VERSION,
        values: BTreeMap::new(),
    });
    if state.version > STATE_VERSION {
        return Err(HostError::UnsupportedVersion(state.version));
    }
    Ok(state)
}

#[derive(Debug)]
pub struct ModuleHost {
    profile: Profile,
    manifests: Vec<Arc<ModuleManifest>>,
    gate: ModuleGate,
    granted: Mutex<BTreeSet<String>>,
    bus: EventBus,
    backends: HostBackends,
    disable_handlers: DisableHandlers,
}

impl ModuleHost {
    #[must_use]
    pub fn new(profile: Profile, manifests: Vec<ModuleManifest>, backends: HostBackends) -> Self {
        let gate = ModuleGate::default();
        Self {
            profile,
            manifests: manifests.into_iter().map(Arc::new).collect(),
            bus: EventBus::new(gate.clone()),
            gate,
            granted: Mutex::new(BTreeSet::new()),
            backends,
            disable_handlers: DisableHandlers::default(),
        }
    }

    #[must_use]
    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    #[must_use]
    pub fn manifests(&self) -> Vec<&ModuleManifest> {
        self.manifests.iter().map(AsRef::as_ref).collect()
    }

    pub fn publish(&self, event: CoreEvent) {
        self.bus.publish(event);
    }

    fn manifest(&self, id: &str) -> Result<&Arc<ModuleManifest>, HostError> {
        self.manifests
            .iter()
            .find(|manifest| manifest.id == id)
            .ok_or_else(|| HostError::UnknownModule(id.to_owned()))
    }

    pub fn context(&self, id: &str) -> Result<ModuleContext, HostError> {
        let manifest = Arc::clone(self.manifest(id)?);
        Ok(ModuleContext {
            store: self.profile.module_store(id),
            http: ScopedHttp::new(id, &manifest.network)?,
            gate: self.gate.clone(),
            events: self.bus.subscriber(),
            core: self.profile.core_store(),
            secrets: SecretStore::new(id, Arc::clone(&self.backends.secrets)),
            opener: Arc::clone(&self.backends.opener),
            sidecars: Arc::clone(&self.backends.sidecars),
            disable_handlers: self.disable_handlers.clone(),
            manifest,
        })
    }

    #[must_use]
    pub fn is_enabled(&self, id: &str) -> bool {
        self.gate.is_enabled(id)
    }

    pub fn persisted(&self) -> Result<Vec<String>, HostError> {
        let Some(state) = self
            .profile
            .core_store()
            .read_json::<EnabledState>(STATE_FILE)?
        else {
            return Ok(Vec::new());
        };
        if state.version > STATE_VERSION {
            return Err(HostError::UnsupportedVersion(state.version));
        }
        Ok(state.enabled)
    }

    pub fn restorable(&self) -> Result<Vec<String>, HostError> {
        Ok(self
            .persisted()?
            .into_iter()
            .filter(|id| self.manifest(id).is_ok())
            .collect())
    }

    fn persist(&self) -> Result<(), HostError> {
        let state = EnabledState {
            version: STATE_VERSION,
            enabled: self.gate.snapshot()?,
        };
        self.profile.core_store().write_json(STATE_FILE, &state)?;
        Ok(())
    }

    pub fn enable(&self, id: &str) -> Result<(), HostError> {
        self.manifest(id)?;
        self.gate.set(id, true)?;
        self.persist()
    }

    pub fn disable(&self, id: &str) -> Result<(), HostError> {
        self.manifest(id)?;
        let was_enabled = self.gate.is_enabled(id);
        self.gate.set(id, false)?;
        let persisted = self.persist();
        if was_enabled {
            self.disable_handlers.run(id);
        }
        persisted
    }

    pub fn activate<R: Runtime, M: Manager<R>>(&self, app: &M, id: &str) -> Result<(), HostError> {
        let manifest = Arc::clone(self.manifest(id)?);
        let mut granted = self.granted.lock()?;
        if !granted.contains(&manifest.id) {
            app.add_capability(
                CapabilityBuilder::new(format!("module-{}", manifest.id))
                    .window(MAIN_WINDOW)
                    .permission(format!("{}:default", manifest.id)),
            )?;
            granted.insert(manifest.id.clone());
        }
        drop(granted);
        self.enable(&manifest.id)
    }

    pub fn restore<R: Runtime, M: Manager<R>>(&self, app: &M) -> Result<(), HostError> {
        for id in self.restorable()? {
            self.activate(app, &id)?;
        }
        Ok(())
    }

    pub fn set_setting(&self, id: &str, key: &str, value: SettingValue) -> Result<(), HostError> {
        let manifest = self.manifest(id)?;
        if !manifest
            .setting(key)
            .is_some_and(|setting| setting.accepts(&value))
        {
            return Err(HostError::InvalidSetting {
                id: id.to_owned(),
                key: key.to_owned(),
            });
        }
        let core = self.profile.core_store();
        let mut state = read_settings(&core, id)?;
        state.version = STATE_VERSION;
        state.values.insert(key.to_owned(), value);
        core.write_json(settings_path(id), &state)?;
        Ok(())
    }
}
