use std::collections::BTreeMap;

use cadence_host::ModuleHost;
use cadence_manifest::{Permission, Setting, SettingValue};
use serde::Serialize;
use tauri::{AppHandle, Runtime, State};

use crate::AppError;

#[derive(Debug, Clone, Serialize)]
pub struct ModuleInfo {
    pub id: String,
    pub title: String,
    pub version: String,
    pub author: String,
    pub license: String,
    pub route: String,
    pub shortcut: Option<String>,
    pub enabled: bool,
    pub network: Vec<String>,
    pub permissions: Vec<Permission>,
    pub settings: Vec<Setting>,
    pub values: BTreeMap<String, SettingValue>,
}

pub fn module_infos(host: &ModuleHost) -> Result<Vec<ModuleInfo>, AppError> {
    host.manifests()
        .into_iter()
        .map(|manifest| {
            Ok(ModuleInfo {
                id: manifest.id.clone(),
                title: manifest.title.clone(),
                version: manifest.version.clone(),
                author: manifest.author.clone(),
                license: manifest.license.clone(),
                route: manifest.route.clone(),
                shortcut: manifest.shortcut.clone(),
                enabled: host.is_enabled(&manifest.id),
                network: manifest.network.clone(),
                permissions: manifest.permissions.clone(),
                settings: manifest.settings.clone(),
                values: host.context(&manifest.id)?.settings()?,
            })
        })
        .collect()
}

#[tauri::command]
pub fn list_modules(host: State<'_, ModuleHost>) -> Result<Vec<ModuleInfo>, AppError> {
    module_infos(&host)
}

#[tauri::command]
pub fn set_module_enabled<R: Runtime>(
    app: AppHandle<R>,
    host: State<'_, ModuleHost>,
    id: String,
    enabled: bool,
) -> Result<(), AppError> {
    if enabled {
        host.activate(&app, &id)?;
    } else {
        host.disable(&id)?;
    }
    Ok(())
}

#[tauri::command]
pub fn set_module_setting(
    host: State<'_, ModuleHost>,
    id: String,
    key: String,
    value: SettingValue,
) -> Result<(), AppError> {
    host.set_setting(&id, &key, value)?;
    Ok(())
}
