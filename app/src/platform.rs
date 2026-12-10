use std::sync::Arc;

use tauri::{AppHandle, Runtime};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_notification::NotificationExt as _;

#[derive(Debug, thiserror::Error)]
pub enum PlatformError {
    #[error("launch at login failed: {0}")]
    LoginItem(String),
    #[error("notification failed: {0}")]
    Notification(String),
}

pub trait LoginItem: Send + Sync {
    fn is_enabled(&self) -> Result<bool, PlatformError>;
    fn set_enabled(&self, enabled: bool) -> Result<(), PlatformError>;
}

pub trait Notifier: Send + Sync {
    fn notify(&self, title: &str, body: &str) -> Result<(), PlatformError>;
}

#[derive(Clone)]
pub struct Platform {
    pub login: Arc<dyn LoginItem>,
    pub notifier: Arc<dyn Notifier>,
}

struct SystemLoginItem<R: Runtime>(AppHandle<R>);

impl<R: Runtime> LoginItem for SystemLoginItem<R> {
    fn is_enabled(&self) -> Result<bool, PlatformError> {
        self.0
            .autolaunch()
            .is_enabled()
            .map_err(|error| PlatformError::LoginItem(error.to_string()))
    }

    fn set_enabled(&self, enabled: bool) -> Result<(), PlatformError> {
        let manager = self.0.autolaunch();
        let result = if enabled {
            manager.enable()
        } else {
            manager.disable()
        };
        result.map_err(|error| PlatformError::LoginItem(error.to_string()))
    }
}

struct SystemNotifier<R: Runtime>(AppHandle<R>);

impl<R: Runtime> Notifier for SystemNotifier<R> {
    fn notify(&self, title: &str, body: &str) -> Result<(), PlatformError> {
        self.0
            .notification()
            .builder()
            .title(title)
            .body(body)
            .show()
            .map_err(|error| PlatformError::Notification(error.to_string()))
    }
}

#[must_use]
pub fn system<R: Runtime>(app: &AppHandle<R>) -> Platform {
    Platform {
        login: Arc::new(SystemLoginItem(app.clone())),
        notifier: Arc::new(SystemNotifier(app.clone())),
    }
}
