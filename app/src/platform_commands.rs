use tauri::State;

use crate::error::AppError;
use crate::platform::Platform;

#[tauri::command]
pub fn autostart_get(platform: State<'_, Platform>) -> Result<bool, AppError> {
    Ok(platform.login.is_enabled()?)
}

#[tauri::command]
pub fn autostart_set(platform: State<'_, Platform>, enabled: bool) -> Result<(), AppError> {
    Ok(platform.login.set_enabled(enabled)?)
}
