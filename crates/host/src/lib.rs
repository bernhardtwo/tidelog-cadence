mod events;
mod gate;
mod host;
mod http;
mod loopback;
#[cfg(feature = "test-support")]
mod mock;
mod opener;
mod profile;
mod secrets;
mod sidecar;
mod store;

pub use cadence_profile::{Instance, InstanceError, PrimaryInstance};
pub use events::{
    BlockEvent, CoreEvent, EventBus, EventSubscriber, ModuleEvents, Phase, PomodoroEvent,
};
pub use gate::ModuleGate;
pub use host::{HostError, MAIN_WINDOW, ModuleContext, ModuleHost};
pub use http::{HttpError, HttpRequest, HttpResponse, Method, ScopedHttp};
pub use loopback::{LOOPBACK_TIMEOUT, LoopbackError, OAuthRedirect};
#[cfg(feature = "test-support")]
pub use mock::{MockResponse, MockServer, RecordedRequest};
#[cfg(feature = "test-support")]
pub use opener::RecordingOpener;
pub use opener::{HostBackends, OpenError, Opener, SystemOpener};
pub use profile::{BUNDLE_ID, Profile, ProfileError, ProfileStores};
#[cfg(feature = "test-support")]
pub use secrets::MemorySecrets;
pub use secrets::{KeyringSecrets, SECRET_SERVICE, SecretBackend, SecretError, SecretStore};
#[cfg(feature = "test-support")]
pub use sidecar::RecordingSidecars;
pub use sidecar::{Sidecar, SidecarError, SidecarLauncher, SidecarProcess, SystemSidecars};
pub use store::{ModuleStore, StoreError};
