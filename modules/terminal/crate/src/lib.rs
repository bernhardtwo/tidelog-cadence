mod activity;
mod sessions;

use cadence_host::ModuleContext;
use serde::Serialize;
use tauri::ipc::Channel;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime, State};

pub use activity::{Activity, ActivityState, ECHO_MS, QUIET_MS, WORK_AFTER_MS};
pub use sessions::{MAX_CELLS, SessionInfo, SessionMessage, Sessions, TerminalError};

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct CommandError(#[from] TerminalError);

impl Serialize for CommandError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

#[tauri::command]
fn open_session(
    sessions: State<'_, Sessions>,
    cols: u16,
    rows: u16,
    channel: Channel<SessionMessage>,
) -> Result<u64, CommandError> {
    Ok(sessions.open(cols, rows, move |message| {
        let _ = channel.send(message);
    })?)
}

#[tauri::command]
fn write(sessions: State<'_, Sessions>, id: u64, data: String) -> Result<(), CommandError> {
    Ok(sessions.write(id, &data)?)
}

#[tauri::command]
fn resize(
    sessions: State<'_, Sessions>,
    id: u64,
    cols: u16,
    rows: u16,
) -> Result<(), CommandError> {
    Ok(sessions.resize(id, cols, rows)?)
}

#[tauri::command]
fn close(sessions: State<'_, Sessions>, id: u64) -> Result<(), CommandError> {
    Ok(sessions.close(id)?)
}

#[tauri::command]
fn list(sessions: State<'_, Sessions>) -> Result<Vec<SessionInfo>, CommandError> {
    Ok(sessions.list()?)
}

#[must_use]
pub fn plugin<R: Runtime>(context: ModuleContext) -> TauriPlugin<R> {
    let handler = context.gated(tauri::generate_handler![
        open_session,
        write,
        resize,
        close,
        list
    ]);
    Builder::new("terminal")
        .invoke_handler(handler)
        .setup(move |app, _api| {
            let launcher = context.clone();
            app.manage(Sessions::new(move || launcher.sidecar()));
            Ok(())
        })
        .build()
}
