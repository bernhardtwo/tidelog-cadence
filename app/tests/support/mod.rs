#![allow(
    deprecated,
    dead_code,
    reason = "run_iteration is the only way to run setup once under the mock runtime"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use std::sync::{Arc, Mutex};

use cadence_host::{HostBackends, Profile};
use serde_json::{Value, json};
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;
use tauri::{App, Manager, WebviewWindow, WebviewWindowBuilder};
use tidelog_cadence_lib::platform::{FilePicker, LoginItem, Notifier, Platform, PlatformError};

pub const LOCAL: &str = "tauri://localhost";

#[derive(Default)]
pub struct FakeLoginItem {
    pub enabled: Mutex<bool>,
}

impl LoginItem for FakeLoginItem {
    fn is_enabled(&self) -> Result<bool, PlatformError> {
        Ok(*self.enabled.lock().unwrap())
    }

    fn set_enabled(&self, enabled: bool) -> Result<(), PlatformError> {
        *self.enabled.lock().unwrap() = enabled;
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeNotifier {
    pub sent: Mutex<Vec<(String, String)>>,
}

impl Notifier for FakeNotifier {
    fn notify(&self, title: &str, body: &str) -> Result<(), PlatformError> {
        self.sent
            .lock()
            .unwrap()
            .push((title.to_owned(), body.to_owned()));
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeFiles {
    pub open: Mutex<Option<PathBuf>>,
    pub save: Mutex<Option<PathBuf>>,
    pub suggested: Mutex<Vec<String>>,
}

impl FilePicker for FakeFiles {
    fn pick_open(&self) -> Option<PathBuf> {
        self.open.lock().unwrap().clone()
    }

    fn pick_save(&self, suggested: &str) -> Option<PathBuf> {
        self.suggested.lock().unwrap().push(suggested.to_owned());
        self.save.lock().unwrap().clone()
    }
}

#[derive(Clone)]
pub struct Fakes {
    pub login: Arc<FakeLoginItem>,
    pub notifier: Arc<FakeNotifier>,
    pub files: Arc<FakeFiles>,
    pub backends: HostBackends,
}

impl Default for Fakes {
    fn default() -> Self {
        Self {
            login: Arc::default(),
            notifier: Arc::default(),
            files: Arc::default(),
            backends: HostBackends::fake(),
        }
    }
}

impl Fakes {
    pub fn platform(&self) -> Platform {
        Platform {
            login: self.login.clone(),
            notifier: self.notifier.clone(),
            files: self.files.clone(),
        }
    }
}

pub fn app(profile: &Path) -> App<MockRuntime> {
    app_with(profile, &Fakes::default())
}

pub fn app_with(profile: &Path, fakes: &Fakes) -> App<MockRuntime> {
    let platform = fakes.platform();
    let mut app = tidelog_cadence_lib::builder(
        mock_builder(),
        Profile::new(profile),
        move |_| platform,
        fakes.backends.clone(),
    )
    .unwrap()
    .build(tauri::generate_context!(test = true))
    .unwrap();
    app.run_iteration(|_, _| {});
    app
}

pub fn window(app: &App<MockRuntime>) -> WebviewWindow<MockRuntime> {
    app.get_webview_window("main").unwrap_or_else(|| {
        WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::default())
            .build()
            .unwrap()
    })
}

pub fn invoke_from(
    window: &WebviewWindow<MockRuntime>,
    url: &str,
    cmd: &str,
    body: Value,
) -> Result<Value, String> {
    get_ipc_response(
        window,
        InvokeRequest {
            cmd: cmd.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: url.parse().unwrap(),
            body: InvokeBody::Json(body),
            headers: tauri::http::HeaderMap::default(),
            invoke_key: INVOKE_KEY.to_string(),
        },
    )
    .map(|body| body.deserialize::<Value>().unwrap())
    .map_err(|error| error.to_string())
}

pub fn invoke(
    window: &WebviewWindow<MockRuntime>,
    cmd: &str,
    body: Value,
) -> Result<Value, String> {
    invoke_from(window, LOCAL, cmd, body)
}

pub fn set_enabled(window: &WebviewWindow<MockRuntime>, id: &str, enabled: bool) {
    invoke(
        window,
        "set_module_enabled",
        json!({ "id": id, "enabled": enabled }),
    )
    .unwrap();
}

pub fn wait_for(path: &Path, needle: &str) -> String {
    let start = Instant::now();
    loop {
        let text = fs::read_to_string(path).unwrap_or_default();
        if text.contains(needle) || start.elapsed() > Duration::from_secs(5) {
            return text;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

pub fn files_under(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                files.push(path.strip_prefix(root).unwrap().to_path_buf());
            }
        }
    }
    files.sort();
    files
}
