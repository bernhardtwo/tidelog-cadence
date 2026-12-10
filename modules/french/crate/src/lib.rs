pub mod deck;
pub mod dictation;
mod french;
pub mod markup;
pub mod note;
pub mod session;
pub mod text;
pub mod view;

use std::time::{SystemTime, UNIX_EPOCH};

use cadence_host::{HostError, ModuleContext};
use serde::Serialize;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime, State};

pub use french::{
    CardView, DATABASE, DeckSummary, French, FrenchError, Graded, ImportReport, Overview,
    Preferences, SOUNDS, Session, Today,
};

use crate::view::DictationView;

#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error(transparent)]
    French(#[from] FrenchError),
    #[error(transparent)]
    Host(#[from] HostError),
}

impl Serialize for CommandError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

struct Module {
    context: ModuleContext,
    french: French,
}

impl Module {
    fn preferences(&self) -> Result<Preferences, CommandError> {
        Ok(Preferences::from_values(&self.context.settings()?))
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
fn list_decks(module: State<'_, Module>, today: Today) -> Result<Overview, CommandError> {
    Ok(module
        .french
        .overview(&module.preferences()?, today, now())?)
}

#[tauri::command]
fn import_deck(
    module: State<'_, Module>,
    file_name: String,
    text: String,
) -> Result<ImportReport, CommandError> {
    Ok(module.french.import(&file_name, &text, now())?)
}

#[tauri::command]
fn delete_deck(module: State<'_, Module>, deck: String) -> Result<(), CommandError> {
    Ok(module.french.delete(&deck, now())?)
}

#[tauri::command]
fn preferences(module: State<'_, Module>) -> Result<Preferences, CommandError> {
    module.preferences()
}

#[tauri::command]
fn next_card(
    module: State<'_, Module>,
    deck: Option<String>,
    mode: String,
    sound: Option<String>,
    practiced: Vec<String>,
    today: Today,
) -> Result<Option<CardView>, CommandError> {
    let session = Session {
        deck: deck.as_deref(),
        mode: &mode,
        sound: sound.as_deref(),
        practiced: &practiced,
    };
    Ok(module
        .french
        .next(session, &module.preferences()?, today, now())?)
}

#[tauri::command]
fn check_dictation(
    module: State<'_, Module>,
    id: String,
    typed: String,
) -> Result<DictationView, CommandError> {
    Ok(module.french.check(&id, &typed, &module.preferences()?)?)
}

#[tauri::command]
fn grade_card(
    module: State<'_, Module>,
    id: String,
    rating: u8,
    elapsed_ms: i64,
) -> Result<Graded, CommandError> {
    Ok(module.french.grade(&id, rating, elapsed_ms, now())?)
}

#[tauri::command]
fn undo_grade(module: State<'_, Module>, log: i64) -> Result<(), CommandError> {
    Ok(module.french.undo(log)?)
}

#[must_use]
pub fn plugin<R: Runtime>(context: ModuleContext) -> TauriPlugin<R> {
    let handler = context.gated(tauri::generate_handler![
        list_decks,
        import_deck,
        delete_deck,
        preferences,
        next_card,
        check_dictation,
        grade_card,
        undo_grade
    ]);
    Builder::new("french")
        .invoke_handler(handler)
        .setup(move |app, _api| {
            let french = French::new(context.store().clone());
            app.manage(Module { context, french });
            Ok(())
        })
        .build()
}
