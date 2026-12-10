use std::sync::Arc;

use cadence_core::settings_json::AppSettings;
use cadence_host::Opener;
use serde::Serialize;
use tauri::State;

use crate::day::{Day, apply_settings};
use crate::documents::{Documents, EditableTemplate, TemplateIssue};
use crate::error::AppError;

pub const SPONSORS_URL: &str = "https://github.com/sponsors/bernhardtwo";

pub struct CoreOpener(pub Arc<dyn Opener>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: &'static str,
    sponsors_url: &'static str,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        sponsors_url: SPONSORS_URL,
    }
}

#[tauri::command]
pub fn open_sponsors(opener: State<'_, CoreOpener>) -> Result<(), AppError> {
    Ok(opener.0.open(SPONSORS_URL)?)
}

#[tauri::command]
pub fn settings_get(documents: State<'_, Documents>) -> Result<AppSettings, AppError> {
    Ok(documents.settings()?)
}

#[tauri::command]
pub fn settings_save(
    documents: State<'_, Documents>,
    day: State<'_, Day>,
    settings: AppSettings,
) -> Result<AppSettings, AppError> {
    documents.save_settings(&settings)?;
    day.with(|controller| apply_settings(controller, &settings));
    Ok(settings)
}

#[tauri::command]
pub fn template_get(documents: State<'_, Documents>) -> Result<EditableTemplate, AppError> {
    Ok(EditableTemplate::from(documents.template()?))
}

#[tauri::command]
pub fn template_save(
    documents: State<'_, Documents>,
    day: State<'_, Day>,
    template: EditableTemplate,
) -> Result<Vec<TemplateIssue>, AppError> {
    let issues = documents.save_template(template)?;
    if issues.is_empty() {
        let document = documents.template()?;
        day.with(|controller| controller.set_document(Some(document), None));
    }
    Ok(issues)
}
