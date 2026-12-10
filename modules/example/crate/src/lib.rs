mod logic;

use cadence_host::{HostError, ModuleContext, StoreError};
use serde::Serialize;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime, State};

pub use logic::{greeting, log_line};

const LOG: &str = "pomodoro.log";

#[derive(Debug, thiserror::Error)]
pub enum ExampleError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Host(#[from] HostError),
}

impl Serialize for ExampleError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

struct Example(ModuleContext);

#[tauri::command]
fn greet(state: State<'_, Example>, name: String) -> Result<String, ExampleError> {
    Ok(greeting(&state.0.settings()?, &name))
}

#[tauri::command]
fn pomodoro_log(state: State<'_, Example>) -> Result<String, ExampleError> {
    let bytes = state.0.store().read_optional(LOG)?.unwrap_or_default();
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[must_use]
pub fn plugin<R: Runtime>(context: ModuleContext) -> TauriPlugin<R> {
    let handler = context.gated(tauri::generate_handler![greet, pomodoro_log]);
    Builder::new("example")
        .invoke_handler(handler)
        .setup(move |app, _api| {
            let store = context.store().clone();
            context.on_event(move |event| {
                if let Ok(Some(line)) = log_line(&event) {
                    let mut log = store.read_optional(LOG).ok().flatten().unwrap_or_default();
                    log.extend_from_slice(line.as_bytes());
                    let _ = store.write(LOG, &log);
                }
            });
            app.manage(Example(context));
            Ok(())
        })
        .build()
}
