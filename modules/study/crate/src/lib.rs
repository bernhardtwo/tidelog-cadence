pub mod card;
pub mod database;
pub mod deck_files;
pub mod deck_parser;
pub mod fsrs;
pub mod queue;
pub mod repository;
mod study;

use std::time::{SystemTime, UNIX_EPOCH};

use cadence_host::{HostError, ModuleContext};
use serde::Serialize;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime, State};

pub use study::{
    CardView, DATABASE, DeckSummary, Graded, ImportReport, Overview, Revealed, Study, StudyError,
    StudySettings, Today,
};

#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error(transparent)]
    Study(#[from] StudyError),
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
    study: Study,
}

impl Module {
    fn settings(&self) -> Result<StudySettings, CommandError> {
        Ok(StudySettings::from_values(&self.context.settings()?))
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
    Ok(module.study.overview(&module.settings()?, today, now())?)
}

#[tauri::command]
fn import_deck(
    module: State<'_, Module>,
    file_name: String,
    text: String,
) -> Result<ImportReport, CommandError> {
    Ok(module.study.import(&file_name, &text, now())?)
}

#[tauri::command]
fn delete_deck(module: State<'_, Module>, deck: String) -> Result<(), CommandError> {
    Ok(module.study.delete(&deck, now())?)
}

#[tauri::command]
fn next_card(
    module: State<'_, Module>,
    deck: Option<String>,
    today: Today,
) -> Result<Option<CardView>, CommandError> {
    Ok(module
        .study
        .next(deck.as_deref(), &module.settings()?, today, now())?)
}

#[tauri::command]
fn reveal_card(
    module: State<'_, Module>,
    id: String,
    typed: Option<String>,
) -> Result<Revealed, CommandError> {
    Ok(module.study.reveal(&id, typed.as_deref())?)
}

#[tauri::command]
fn grade_card(
    module: State<'_, Module>,
    id: String,
    rating: u8,
    elapsed_ms: i64,
) -> Result<Graded, CommandError> {
    Ok(module
        .study
        .grade(&id, rating, &module.settings()?, elapsed_ms, now())?)
}

#[tauri::command]
fn undo_grade(module: State<'_, Module>, log: i64) -> Result<(), CommandError> {
    Ok(module.study.undo(log)?)
}

#[must_use]
pub fn plugin<R: Runtime>(context: ModuleContext) -> TauriPlugin<R> {
    let handler = context.gated(tauri::generate_handler![
        list_decks,
        import_deck,
        delete_deck,
        next_card,
        reveal_card,
        grade_card,
        undo_grade
    ]);
    Builder::new("study")
        .invoke_handler(handler)
        .setup(move |app, _api| {
            let study = Study::new(context.store().clone());
            app.manage(Module { context, study });
            Ok(())
        })
        .build()
}
