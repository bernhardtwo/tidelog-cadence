mod notebook;

use std::time::{SystemTime, UNIX_EPOCH};

use cadence_host::ModuleContext;
use serde::Serialize;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime, State};

pub use notebook::{Note, Notebook, NotesError};

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct CommandError(#[from] NotesError);

impl Serialize for CommandError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
        })
}

#[tauri::command]
fn list_notes(notebook: State<'_, Notebook>) -> Result<Vec<Note>, CommandError> {
    Ok(notebook.list()?)
}

#[tauri::command]
fn add_note(notebook: State<'_, Notebook>, text: String) -> Result<Note, CommandError> {
    Ok(notebook.add(&text, now())?)
}

#[tauri::command]
fn update_note(notebook: State<'_, Notebook>, id: u64, text: String) -> Result<Note, CommandError> {
    Ok(notebook.update(id, &text, now())?)
}

#[tauri::command]
fn remove_note(notebook: State<'_, Notebook>, id: u64) -> Result<(), CommandError> {
    Ok(notebook.remove(id)?)
}

#[must_use]
pub fn plugin<R: Runtime>(context: ModuleContext) -> TauriPlugin<R> {
    let handler = context.gated(tauri::generate_handler![
        list_notes,
        add_note,
        update_note,
        remove_note
    ]);
    Builder::new("notes")
        .invoke_handler(handler)
        .setup(move |app, _api| {
            app.manage(Notebook::new(context.store().clone()));
            Ok(())
        })
        .build()
}
