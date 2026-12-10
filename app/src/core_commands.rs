use cadence_core::settings_json::AppSettings;
use serde::Serialize;
use tauri::State;

use crate::documents::{Documents, EditableTemplate, TemplateIssue};
use crate::error::AppError;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: &'static str,
    sponsors_url: Option<&'static str>,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        sponsors_url: None,
    }
}

#[tauri::command]
pub fn settings_get(documents: State<'_, Documents>) -> Result<AppSettings, AppError> {
    Ok(documents.settings()?)
}

#[tauri::command]
pub fn settings_save(
    documents: State<'_, Documents>,
    settings: AppSettings,
) -> Result<AppSettings, AppError> {
    documents.save_settings(&settings)?;
    Ok(settings)
}

#[tauri::command]
pub fn template_get(documents: State<'_, Documents>) -> Result<EditableTemplate, AppError> {
    Ok(EditableTemplate::from(documents.template()?))
}

#[tauri::command]
pub fn template_save(
    documents: State<'_, Documents>,
    template: EditableTemplate,
) -> Result<Vec<TemplateIssue>, AppError> {
    Ok(documents.save_template(template)?)
}
